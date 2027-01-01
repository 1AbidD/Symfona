// <copyright file="transfers.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added listener state and transfer lookup methods, Latin-1 encoding parameters, and
//     socket exception handling around the listener
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported DownloadToStreamAsync and GetDownloadPlaceInQueueAsync of SoulseekClient.cs,
//     TransferInternal.cs, and the transfer half of PeerConnectionManager.cs to Rust
//
//     This program is free software: you can redistribute it and/or modify
//     it under the terms of the GNU General Public License as published by
//     the Free Software Foundation, version 3.
//
//     This program is distributed in the hope that it will be useful,
//     but WITHOUT ANY WARRANTY; without even the implied warranty of
//     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//     GNU General Public License for more details.
//
//     You should have received a copy of the GNU General Public License
//     along with this program.  If not, see https://www.gnu.org/licenses/.
//
//     This program is distributed with Additional Terms pursuant to Section 7
//     of the GPLv3.  See the LICENSE file in the root directory of this
//     project for the complete terms and conditions.
//
//     SPDX-FileCopyrightText: JP Dillingham
//     SPDX-License-Identifier: GPL-3.0-only
// </copyright>

//! Downloads: the request, the peer's queue, the transfer connection (ours, or the peer's
//! directly or through the server), and the file read into the caller's output.
//! shortcut: no download token bucket (`MaximumDownloadSpeed`, unlimited by default and never set by the app); the caller's governor still limits each read

use super::requests::{USERNAME_ONLY, not_blank, wrap};
use super::{ClientError, Event, SoulseekClient};
use crate::protocol::messages::{self, peer_code};
use crate::protocol::server as sv;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{Notify, oneshot};

/// `TransferStates` flags.
pub mod transfer_state {
    pub const NONE: u32 = 0;
    pub const REQUESTED: u32 = 1;
    pub const QUEUED: u32 = 2;
    pub const INITIALIZING: u32 = 4;
    pub const IN_PROGRESS: u32 = 8;
    pub const COMPLETED: u32 = 16;
    pub const SUCCEEDED: u32 = 32;
    pub const CANCELLED: u32 = 64;
    pub const TIMED_OUT: u32 = 128;
    pub const ERRORED: u32 = 256;
    pub const REJECTED: u32 = 512;
    pub const ABORTED: u32 = 1024;
    pub const LOCALLY: u32 = 2048;
    pub const REMOTELY: u32 = 4096;
}
use transfer_state as ts;

/// A snapshot of a transfer (`Transfer`). `size` is 0 while unknown, as in C#.
#[derive(Debug, Clone, PartialEq)]
pub struct Transfer {
    /// `TransferDirection`: 0 download, 1 upload.
    pub direction: i32,
    pub username: String,
    pub filename: String,
    pub token: i32,
    pub state: u32,
    pub size: i64,
    pub start_offset: i64,
    pub bytes_transferred: i64,
    pub remote_token: Option<i32>,
    /// The C# exception type that ended it, if any.
    pub exception: Option<&'static str>,
    pub start_time: Option<Instant>,
    pub end_time: Option<Instant>,
    /// Bytes per second, as `TransferInternal.UpdateProgress` computes it.
    pub average_speed: f64,
}

/// The output a download writes to, opened only once the transfer connection is up.
pub type Output = Box<dyn AsyncWrite + Send + Unpin>;
pub type OutputFactory =
    Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = std::io::Result<Output>> + Send>> + Send>;
/// `TransferOptions.Governor`: how many of the requested bytes the next read may take.
pub type Governor =
    Arc<dyn Fn(&Transfer, usize) -> Pin<Box<dyn Future<Output = usize> + Send>> + Send + Sync>;
type StateCallback = Box<dyn Fn(u32, &Transfer) + Send + Sync>;

/// The `TransferOptions` the app sets.
#[derive(Default)]
pub struct DownloadOptions {
    pub governor: Option<Governor>,
    /// `StateChanged`: the previous state and the transfer, before the client's event.
    pub state_changed: Option<StateCallback>,
    /// `DisposeOutputStreamOnCompletion`: shut the output down once done.
    pub dispose_output_on_completion: bool,
}

/// A download in progress, as the peer handler sees it.
pub(super) struct ActiveDownload {
    username: String,
    filename: String,
    remote_token: Mutex<Option<i32>>,
    /// UploadFailed or UploadDenied from the peer, which ends the read at once.
    remote_failure: Mutex<Option<ClientError>>,
    remote_failed: Notify,
}

/// The downloads in progress by token, and the transfer connections they wait for.
#[derive(Default)]
pub(super) struct Downloads {
    active: Mutex<HashMap<i32, Arc<ActiveDownload>>>,
    /// `DirectTransfer` and `IndirectTransfer` waits: an incoming connection by its key.
    connections: Mutex<HashMap<String, oneshot::Sender<TcpStream>>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // INFALLIBLE: the locks guard map and field updates only, which cannot panic
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn direct_key(username: &str, remote_token: i32) -> String {
    format!("DirectTransfer:{username}:{remote_token}")
}

fn indirect_key(username: &str, filename: &str, remote_token: i32) -> String {
    format!("IndirectTransfer:{username}:{filename}:{remote_token}")
}

fn peer_key(code: i32, parts: &[&str]) -> String {
    format!("peer{}", super::server_handler::wait_key(code, parts))
}

/// `future`, unless `cancel` finishes first.
async fn or_cancel<T>(
    future: impl Future<Output = Result<T, ClientError>>,
    cancel: &mut (impl Future<Output = ()> + Unpin),
) -> Result<T, ClientError> {
    tokio::select! {
        r = future => r,
        () = cancel => Err(ClientError::cancelled("The operation was canceled.")),
    }
}

/// A raw transfer connection with the inactivity timeout of `TransferConnectionOptions`.
struct TransferConnection {
    stream: TcpStream,
    idle: Duration,
}

impl TransferConnection {
    fn idle_error(&self) -> ClientError {
        ClientError::timeout(format!(
            "Inactivity timeout of {} milliseconds was reached",
            self.idle.as_millis()
        ))
    }

    async fn write(&mut self, bytes: &[u8]) -> Result<(), ClientError> {
        match tokio::time::timeout(self.idle, self.stream.write_all(bytes)).await {
            Ok(r) => r.map_err(|e| ClientError::connection(format!("Write error: {e}"))),
            Err(_) => Err(self.idle_error()),
        }
    }

    /// One read of at most `buf.len()` bytes; the stream ending is "Remote connection closed".
    async fn read_some(&mut self, buf: &mut [u8]) -> Result<usize, ClientError> {
        match tokio::time::timeout(self.idle, self.stream.read(buf)).await {
            Ok(Ok(0)) => Err(ClientError::connection("Remote connection closed")),
            Ok(Ok(n)) => Ok(n),
            Ok(Err(e)) => Err(ClientError::io(e.to_string())),
            Err(_) => Err(self.idle_error()),
        }
    }
}

/// Reads the 4-byte token a peer names a transfer connection with.
async fn read_token(stream: &mut TcpStream, timeout: Duration) -> Option<i32> {
    let mut token = [0u8; 4];
    tokio::time::timeout(timeout, stream.read_exact(&mut token))
        .await
        .ok()?
        .ok()?;
    Some(i32::from_le_bytes(token))
}

impl Transfer {
    /// `TransferInternal.State`'s setter: the times come with the states.
    fn set_state(&mut self, state: u32) {
        let now = Instant::now();
        if state & ts::IN_PROGRESS != 0 && self.start_time.is_none() {
            self.start_time = Some(now);
        } else if state & ts::COMPLETED != 0 && self.end_time.is_none() {
            self.end_time = Some(now);
            self.start_time.get_or_insert(now);
        }
        self.state = state;
    }
}

/// `TransferInternal.UpdateProgress`'s speed: the overall rate once done, else a moving
/// average updated at most once a second.
struct Speed {
    last_time: Option<Instant>,
    last_bytes: i64,
    initialized: bool,
}

impl Speed {
    fn update(&mut self, t: &mut Transfer, known_size: Option<i64>) {
        let Some(start) = t.start_time else {
            return;
        };
        let seconds = |d: Duration| (d.as_secs_f64() * 1000.0).max(1.0) / 1000.0;
        if t.state & ts::COMPLETED != 0 {
            let end = t.end_time.unwrap_or(start);
            t.average_speed = (t.bytes_transferred - t.start_offset) as f64 / seconds(end - start);
            return;
        }
        if known_size.is_some_and(|s| t.bytes_transferred >= s) {
            t.average_speed =
                (t.bytes_transferred - t.start_offset) as f64 / seconds(start.elapsed());
            return;
        }
        let since = self.last_time.unwrap_or(start).elapsed();
        if since >= Duration::from_secs(1) {
            let current = (t.bytes_transferred - self.last_bytes) as f64 / since.as_secs_f64();
            t.average_speed = if self.initialized {
                (current - t.average_speed) * 0.2 + t.average_speed
            } else {
                current
            };
            self.initialized = true;
            self.last_time = Some(Instant::now());
            self.last_bytes = t.bytes_transferred;
        }
    }
}

/// One download's state and the events it raises.
struct Progress<'a> {
    client: &'a SoulseekClient,
    transfer: Transfer,
    known_size: Option<i64>,
    last_state: u32,
    speed: Speed,
    state_changed: Option<&'a StateCallback>,
}

impl Progress<'_> {
    fn state(&mut self, state: u32) {
        self.transfer.set_state(state);
        let previous = std::mem::replace(&mut self.last_state, state);
        if let Some(callback) = self.state_changed {
            callback(previous, &self.transfer);
        }
        self.client.emit(Event::TransferStateChanged {
            previous,
            transfer: self.transfer.clone(),
        });
    }

    fn bytes(&mut self, bytes: i64) {
        let previous = self.transfer.bytes_transferred;
        self.transfer.bytes_transferred = bytes;
        self.speed.update(&mut self.transfer, self.known_size);
        self.client.emit(Event::TransferProgressUpdated {
            previous_bytes: previous,
            transfer: self.transfer.clone(),
        });
    }
}

impl SoulseekClient {
    fn download_of(&self, username: &str, filename: &str) -> Option<Arc<ActiveDownload>> {
        lock(&self.inner.downloads.active)
            .values()
            .find(|d| d.username == username && d.filename == filename)
            .cloned()
    }

    /// The listener's PeerInit of type `F`: the peer names the transfer with its token.
    pub(super) async fn incoming_transfer(&self, username: &str, mut stream: TcpStream) {
        let timeout = Duration::from_millis(self.options().transfer_inactivity_timeout_ms);
        let Some(remote_token) = read_token(&mut stream, timeout).await else {
            return;
        };
        // an unexpected token closes the connection ("Transfer connection rejected: unknown token")
        let waiting =
            lock(&self.inner.downloads.connections).remove(&direct_key(username, remote_token));
        if let Some(tx) = waiting {
            let _ = tx.send(stream);
        }
    }

    /// The server's ConnectToPeer of type `F`: the peer cannot reach us, so we connect to it,
    /// introduce ourselves with its token, and it names the transfer. Failures are only logged
    /// in C#.
    pub(super) async fn connect_to_peer_transfer(&self, r: sv::ConnectToPeerResponse) {
        let expected = lock(&self.inner.downloads.active)
            .values()
            .any(|d| d.username == r.username);
        let Ok(port) = u16::try_from(r.port) else {
            return;
        };
        if !expected {
            return; // "Unexpected transfer request ... Ignored"
        }
        let o = self.options();
        let connect = Duration::from_millis(o.transfer_connect_timeout_ms);
        let idle = Duration::from_millis(o.transfer_inactivity_timeout_ms);
        let end_point = SocketAddr::from((r.ip_address, port));
        let Ok(Ok(mut stream)) = tokio::time::timeout(connect, TcpStream::connect(end_point)).await
        else {
            return;
        };
        let Ok(pierce) = messages::pierce_firewall(r.token) else {
            return;
        };
        if stream.write_all(&pierce).await.is_err() {
            return;
        }
        let Some(remote_token) = read_token(&mut stream, idle).await else {
            return;
        };
        let filename = lock(&self.inner.downloads.active)
            .values()
            .find(|d| d.username == r.username && *lock(&d.remote_token) == Some(remote_token))
            .map(|d| d.filename.clone());
        let Some(filename) = filename else {
            return; // "does not match any waiting downloads, discarding"
        };
        let waiting = lock(&self.inner.downloads.connections).remove(&indirect_key(
            &r.username,
            &filename,
            remote_token,
        ));
        if let Some(tx) = waiting {
            let _ = tx.send(stream);
        }
    }

    /// The peer replies that concern downloads. Returns the reply to write, if any.
    pub(super) fn download_message(&self, username: &str, code: i32, m: &[u8]) -> Option<Vec<u8>> {
        let waiter = &self.inner.waiter;
        match code {
            peer_code::TRANSFER_RESPONSE => {
                let r = messages::parse_transfer_response(m).ok()?;
                waiter.complete(
                    &peer_key(code, &[username, &r.token.to_string()]),
                    m.to_vec(),
                );
                None
            }
            peer_code::TRANSFER_REQUEST => {
                let (direction, token, filename, _) = messages::parse_transfer_request(m).ok()?;
                // direction 0, a peer asking to download from us, is answered in responder.rs
                if direction != 1 {
                    return None;
                }
                if self.download_of(username, &filename).is_some() {
                    waiter.complete(&peer_key(code, &[username, &filename]), m.to_vec());
                    None
                } else {
                    // probably cancelled; refuse with C#'s reason
                    messages::transfer_response_denied(token, "Cancelled").ok()
                }
            }
            peer_code::PLACE_IN_QUEUE_RESPONSE => {
                let (filename, _) = messages::parse_place_in_queue_response(m).ok()?;
                waiter.complete(&peer_key(code, &[username, &filename]), m.to_vec());
                None
            }
            peer_code::UPLOAD_DENIED | peer_code::UPLOAD_FAILED => {
                let (filename, error) = if code == peer_code::UPLOAD_DENIED {
                    let (filename, message) = messages::parse_upload_denied(m).ok()?;
                    (
                        filename,
                        ClientError::new("TransferRejectedException", message),
                    )
                } else {
                    let filename = messages::parse_upload_failed(m).ok()?;
                    let error = ClientError::new(
                        "TransferReportedFailedException",
                        "Download reported as failed by remote client",
                    );
                    (filename, error)
                };
                waiter.throw(
                    &peer_key(peer_code::TRANSFER_REQUEST, &[username, &filename]),
                    error.clone(),
                );
                // also end a read in progress, so no download outlives the peer's verdict
                if let Some(d) = self.download_of(username, &filename) {
                    lock(&d.remote_failure).get_or_insert(error);
                    d.remote_failed.notify_one();
                }
                None
            }
            _ => None,
        }
    }

    /// `GetTransferConnectionAsync(username, endpoint, token)`: a direct connection, or the
    /// peer connecting to our listener when the server asks it; the first wins.
    async fn outbound_transfer(
        &self,
        username: &str,
        end_point: SocketAddr,
        token: i32,
    ) -> Result<TransferConnection, ClientError> {
        let o = self.options();
        let timeout = Duration::from_millis(o.transfer_connect_timeout_ms);
        let idle = Duration::from_millis(o.transfer_inactivity_timeout_ms);
        let solicitation = self.next_token();
        let rx = self.solicit(solicitation);
        let asked = match sv::connect_to_peer(solicitation, username, "F") {
            Ok(bytes) => self.write_server(&bytes).await.is_ok(),
            Err(_) => false,
        };
        let direct = async {
            tokio::time::timeout(timeout, TcpStream::connect(end_point))
                .await
                .ok()?
                .ok()
        };
        let indirect = async {
            if !asked {
                return None;
            }
            tokio::time::timeout(timeout, rx).await.ok()?.ok()
        };
        tokio::pin!(direct, indirect);
        let (mut direct_failed, mut indirect_failed) = (false, false);
        let won = loop {
            tokio::select! {
                s = &mut direct, if !direct_failed => match s {
                    Some(s) => break Some((s, true)),
                    None => direct_failed = true,
                },
                s = &mut indirect, if !indirect_failed => match s {
                    Some(s) => break Some((s, false)),
                    None => indirect_failed = true,
                },
            }
            if direct_failed && indirect_failed {
                break None;
            }
        };
        self.unsolicit(solicitation);
        let Some((stream, is_direct)) = won else {
            return Err(ClientError::connection(format!(
                "Failed to establish a direct or indirect transfer connection to {username} ({end_point})"
            )));
        };
        let mut c = TransferConnection { stream, idle };
        let negotiated = async {
            if is_direct {
                let own = self.username().unwrap_or_default();
                c.write(&messages::peer_init(&own, "F", token)?).await?;
            }
            c.write(&token.to_le_bytes()).await
        }
        .await;
        negotiated.map_err(|e| {
            ClientError::connection(format!(
                "Failed to negotiate transfer connection to {username} ({end_point}): {}",
                e.message
            ))
        })?;
        Ok(c)
    }

    /// `AwaitTransferConnectionAsync`: the peer connects to our listener, or asks the server to
    /// have us connect to it; the first wins.
    async fn await_transfer(
        &self,
        direct: oneshot::Receiver<TcpStream>,
        indirect: oneshot::Receiver<TcpStream>,
        what: &str,
    ) -> Result<TransferConnection, ClientError> {
        let o = self.options();
        let timeout = Duration::from_millis(o.transfer_connect_timeout_ms);
        let idle = Duration::from_millis(o.transfer_inactivity_timeout_ms);
        let direct = async { tokio::time::timeout(timeout, direct).await.ok()?.ok() };
        let indirect = async { tokio::time::timeout(timeout, indirect).await.ok()?.ok() };
        tokio::pin!(direct, indirect);
        let (mut direct_failed, mut indirect_failed) = (false, false);
        loop {
            tokio::select! {
                s = &mut direct, if !direct_failed => match s {
                    Some(stream) => return Ok(TransferConnection { stream, idle }),
                    None => direct_failed = true,
                },
                s = &mut indirect, if !indirect_failed => match s {
                    Some(stream) => return Ok(TransferConnection { stream, idle }),
                    None => indirect_failed = true,
                },
            }
            if direct_failed && indirect_failed {
                return Err(ClientError::connection(format!(
                    "Failed to establish a direct or indirect transfer connection to {what}"
                )));
            }
        }
    }

    /// `DownloadAsync(username, remoteFilename, outputStreamFactory, size, startOffset, token:
    /// null, options, cancellationToken)`. The output is opened once the transfer connection
    /// is up, and written from its start: like the app, the caller positions it.
    #[expect(
        clippy::too_many_arguments,
        reason = "the parameters of C#'s DownloadAsync"
    )]
    pub async fn download(
        &self,
        username: &str,
        filename: &str,
        output: OutputFactory,
        size: Option<i64>,
        start_offset: i64,
        options: DownloadOptions,
        cancel: impl Future<Output = ()>,
    ) -> Result<Transfer, ClientError> {
        not_blank(username, USERNAME_ONLY, "username")?;
        not_blank(
            filename,
            "The remote filename must not be a null or empty string, or one consisting only of whitespace",
            "remoteFilename",
        )?;
        if size.is_some_and(|s| s < 0) {
            return Err(ClientError::new(
                "ArgumentOutOfRangeException",
                "The size, if supplied, must be greater than or equal to zero (Parameter 'size')",
            ));
        }
        if start_offset < 0 {
            return Err(ClientError::new(
                "ArgumentOutOfRangeException",
                "The start offset must be greater than or equal to zero (Parameter 'startOffset')",
            ));
        }
        if start_offset > 0 && size.is_none() {
            return Err(ClientError::new(
                "ArgumentNullException",
                "The size must be specified if the start offset is not zero (Parameter 'size')",
            ));
        }
        self.logged_in("download files")?;
        let token = self.next_token();
        let entry = Arc::new(ActiveDownload {
            username: username.to_owned(),
            filename: filename.to_owned(),
            remote_token: Mutex::new(None),
            remote_failure: Mutex::new(None),
            remote_failed: Notify::new(),
        });
        {
            let mut active = lock(&self.inner.downloads.active);
            if active.contains_key(&token) {
                return Err(ClientError::new(
                    "DuplicateTokenException",
                    format!("The specified or generated token {token} is already in progress"),
                ));
            }
            if active
                .values()
                .any(|d| d.username == username && d.filename == filename)
            {
                return Err(ClientError::new(
                    "DuplicateTransferException",
                    format!(
                        "An active or queued download of {filename} from {username} is already in progress"
                    ),
                ));
            }
            active.insert(token, entry.clone());
        }
        let mut p = Progress {
            client: self,
            transfer: Transfer {
                direction: 0,
                username: username.to_owned(),
                filename: filename.to_owned(),
                token,
                state: ts::NONE,
                size: size.unwrap_or(0),
                start_offset,
                // C#'s transfer counts the bytes before the offset as already transferred
                bytes_transferred: start_offset,
                remote_token: None,
                exception: None,
                start_time: None,
                end_time: None,
                average_speed: 0.0,
            },
            known_size: size,
            last_state: ts::NONE,
            speed: Speed {
                last_time: None,
                last_bytes: 0,
                initialized: false,
            },
            state_changed: options.state_changed.as_ref(),
        };
        let mut written = 0i64;
        let mut cancel = std::pin::pin!(cancel);
        let outcome = self
            .download_steps(&mut p, &entry, &options, output, &mut written, &mut cancel)
            .await;
        lock(&self.inner.downloads.active).remove(&token);
        match outcome {
            Ok(()) => Ok(p.transfer),
            Err(e) => {
                p.transfer.exception = Some(e.kind);
                match e.kind {
                    "TransferRejectedException" => {
                        p.state(ts::COMPLETED | ts::REJECTED);
                        Err(e)
                    }
                    "TransferSizeMismatchException" => {
                        p.state(ts::COMPLETED | ts::ABORTED);
                        Err(e)
                    }
                    "OperationCanceledException" => {
                        p.bytes(written);
                        p.state(ts::COMPLETED | ts::CANCELLED);
                        Err(ClientError::cancelled("Operation cancelled"))
                    }
                    "TimeoutException" => {
                        p.bytes(written);
                        p.state(ts::COMPLETED | ts::TIMED_OUT);
                        Err(e)
                    }
                    _ => {
                        p.bytes(written);
                        p.state(ts::COMPLETED | ts::ERRORED);
                        if e.kind == "UserOfflineException" {
                            Err(e)
                        } else {
                            Err(ClientError::soulseek(format!(
                                "Failed to download file {filename} from user {username}: {}",
                                e.message
                            )))
                        }
                    }
                }
            }
        }
    }

    async fn download_steps(
        &self,
        p: &mut Progress<'_>,
        entry: &ActiveDownload,
        options: &DownloadOptions,
        output: OutputFactory,
        written: &mut i64,
        cancel: &mut (impl Future<Output = ()> + Unpin),
    ) -> Result<(), ClientError> {
        let (username, filename) = (p.transfer.username.clone(), p.transfer.filename.clone());
        let token = p.transfer.token;
        p.state(ts::QUEUED | ts::LOCALLY);
        let _slot = tokio::select! {
            slot = self.inner.download_slots.acquire() => {
                slot.map_err(|_| ClientError::cancelled("The operation was canceled."))?
            }
            () = &mut *cancel => return Err(ClientError::cancelled("The operation was canceled.")),
        };
        let end_point = or_cancel(self.get_user_end_point(&username), cancel).await?;
        let connection = or_cancel(self.get_or_add_peer(&username, end_point), cancel).await?;
        let waiter = &self.inner.waiter;
        let acknowledged = waiter.wait(
            &peer_key(
                peer_code::TRANSFER_RESPONSE,
                &[&username, &token.to_string()],
            ),
            self.options().peer_inactivity_timeout_ms,
        );
        let start_requested = waiter.wait_indefinitely(&peer_key(
            peer_code::TRANSFER_REQUEST,
            &[&username, &filename],
        ));
        connection
            .write(&messages::transfer_request(
                0, token, &filename, 0, false, false,
            )?)
            .await?;
        p.state(ts::REQUESTED);
        let ack = messages::parse_transfer_response(&or_cancel(acknowledged, cancel).await?)?;
        let mismatch = |remote: i64, expected: i64| {
            ClientError::new(
                "TransferSizeMismatchException",
                format!(
                    "Transfer aborted: the remote size of {remote} does not match expected size {expected}"
                ),
            )
        };
        let mut transfer = if ack.is_allowed {
            if let Some(expected) = p.known_size
                && expected != ack.file_size
                && ack.file_size > 0
            {
                return Err(mismatch(ack.file_size, expected));
            }
            // the peer skips its queue; pass through Queued for consistency, as C# does
            p.state(ts::QUEUED | ts::REMOTELY);
            p.known_size.get_or_insert(ack.file_size);
            p.transfer.size = p.known_size.unwrap_or(0);
            p.state(ts::INITIALIZING);
            or_cancel(
                self.outbound_transfer(&username, end_point, ack.token),
                cancel,
            )
            .await?
        } else {
            let message = ack.message.unwrap_or_default();
            if !message.trim_end_matches('.').eq_ignore_ascii_case("Queued") {
                return Err(ClientError::new(
                    "TransferRejectedException",
                    format!("Transfer rejected: {message}"),
                ));
            }
            p.state(ts::QUEUED | ts::REMOTELY);
            let (_, remote_token, _, remote_size) =
                messages::parse_transfer_request(&or_cancel(start_requested, cancel).await?)?;
            if let Some(expected) = p.known_size
                && expected != remote_size
            {
                return Err(mismatch(remote_size, expected));
            }
            p.known_size.get_or_insert(remote_size);
            p.transfer.size = p.known_size.unwrap_or(0);
            p.transfer.remote_token = Some(remote_token);
            *lock(&entry.remote_token) = Some(remote_token);
            p.state(ts::INITIALIZING);
            // a fresh connection, in case the old one was dropped while we waited in the queue
            let connection = or_cancel(self.get_or_add_peer(&username, end_point), cancel).await?;
            let (direct_tx, direct_rx) = oneshot::channel();
            let (indirect_tx, indirect_rx) = oneshot::channel();
            {
                let mut waits = lock(&self.inner.downloads.connections);
                waits.insert(direct_key(&username, remote_token), direct_tx);
                waits.insert(
                    indirect_key(&username, &filename, remote_token),
                    indirect_tx,
                );
            }
            let size = p.known_size.unwrap_or(0);
            connection
                .write(&messages::transfer_response_allowed(remote_token, size)?)
                .await?;
            let what = format!("{username} with remote token {remote_token} for {filename}");
            let awaited =
                or_cancel(self.await_transfer(direct_rx, indirect_rx, &what), cancel).await;
            {
                let mut waits = lock(&self.inner.downloads.connections);
                waits.remove(&direct_key(&username, remote_token));
                waits.remove(&indirect_key(&username, &filename, remote_token));
            }
            match awaited {
                Ok(c) => c,
                // the peer did not connect (most likely Nicotine+): try from this end
                Err(e) if e.kind == "ConnectionException" => {
                    or_cancel(
                        self.outbound_transfer(&username, end_point, remote_token),
                        cancel,
                    )
                    .await?
                }
                Err(e) => return Err(e),
            }
        };

        let mut out = output()
            .await
            .map_err(|e| ClientError::new("IOException", e.to_string()))?;
        let start_offset = p.transfer.start_offset;
        transfer.write(&start_offset.to_le_bytes()).await?;
        p.state(ts::IN_PROGRESS);
        p.bytes(start_offset);
        let total = p.known_size.unwrap_or(0) - start_offset;
        let read = async {
            let mut buf = vec![0u8; 16384];
            let mut done = 0i64;
            while done < total {
                let wanted = usize::try_from((total - done).min(16384)).unwrap_or(16384);
                let granted = match &options.governor {
                    Some(g) => g(&p.transfer, wanted).await.clamp(1, wanted),
                    None => wanted,
                };
                let n = transfer.read_some(&mut buf[..granted]).await.map_err(|e| {
                    if e.kind == "TimeoutException" {
                        e
                    } else {
                        // the transfer connection reports its read error, and the download says it failed
                        ClientError::connection(format!(
                            "Transfer failed: Read error: {}",
                            e.message
                        ))
                    }
                })?;
                out.write_all(&buf[..n])
                    .await
                    .map_err(|e| ClientError::new("IOException", e.to_string()))?;
                done += n as i64;
                *written += n as i64;
                p.bytes(start_offset + done);
            }
            out.flush()
                .await
                .map_err(|e| ClientError::new("IOException", e.to_string()))
        };
        let remote = async {
            loop {
                if let Some(e) = lock(&entry.remote_failure).clone() {
                    return e;
                }
                entry.remote_failed.notified().await;
            }
        };
        tokio::select! {
            r = read => r?,
            e = remote => return Err(e),
            () = &mut *cancel => return Err(ClientError::cancelled("The operation was canceled.")),
        }
        if options.dispose_output_on_completion {
            let _ = out.shutdown().await;
        }
        // like C#, the final progress is the output's position: what this download wrote
        p.bytes(*written);
        p.state(ts::COMPLETED | ts::SUCCEEDED);
        Ok(())
    }

    /// `GetDownloadPlaceInQueueAsync`: where an active download stands in the peer's queue.
    /// `file_latin1` and `folder_latin1` send the name as the peer's listing was decoded.
    pub async fn get_download_place_in_queue(
        &self,
        username: &str,
        filename: &str,
        file_latin1: bool,
        folder_latin1: bool,
    ) -> Result<i32, ClientError> {
        not_blank(username, USERNAME_ONLY, "username")?;
        not_blank(
            filename,
            "The filename must not be a null or empty string, or one consisting only of whitespace",
            "filename",
        )?;
        self.require(
            false,
            "Connected and LoggedIn to check download queue position",
        )?;
        if self.download_of(username, filename).is_none() {
            return Err(ClientError::new(
                "TransferNotFoundException",
                format!("A download of {filename} from user {username} is not active"),
            ));
        }
        async {
            let key = peer_key(peer_code::PLACE_IN_QUEUE_RESPONSE, &[username, filename]);
            let wait = self
                .inner
                .waiter
                .wait(&key, self.options().message_timeout_ms);
            let end_point = self.get_user_end_point(username).await?;
            let connection = self.get_or_add_peer(username, end_point).await?;
            connection
                .write(&messages::place_in_queue_request(
                    filename,
                    file_latin1,
                    folder_latin1,
                )?)
                .await?;
            Ok(messages::parse_place_in_queue_response(&wait.await?)?.1)
        }
        .await
        .map_err(wrap(|| {
            format!("Failed to fetch place in queue for download of {filename} from {username}")
        }))
    }
}

/// The input an upload reads from, already at the start offset the peer asked for.
pub type Input = Box<dyn tokio::io::AsyncRead + Send + Unpin>;
pub type InputFactory =
    Box<dyn FnOnce(i64) -> Pin<Box<dyn Future<Output = std::io::Result<Input>> + Send>> + Send>;
/// `TransferOptions.SlotAwaiter`: resolves when the app's queue gives the upload a slot;
/// `Err` is the message of the exception it threw.
pub type SlotAwaiter =
    Box<dyn FnOnce(&Transfer) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>> + Send>;

/// `TransferOptions.SlotReleased`.
pub type SlotReleased = Box<dyn FnOnce(&Transfer) + Send>;

/// The `TransferOptions` the app sets on uploads.
pub struct UploadOptions {
    pub governor: Option<Governor>,
    pub state_changed: Option<StateCallback>,
    pub slot_awaiter: Option<SlotAwaiter>,
    /// `SlotReleased`: once an upload that got its slot is over.
    pub slot_released: Option<SlotReleased>,
    /// `MaximumLingerTime`: how long to wait for the receiver to hang up first.
    pub maximum_linger_ms: u64,
}

impl Default for UploadOptions {
    fn default() -> Self {
        Self {
            governor: None,
            state_changed: None,
            slot_awaiter: None,
            slot_released: None,
            maximum_linger_ms: 3000,
        }
    }
}

/// The uploads in progress by token, and each user's upload semaphore.
#[derive(Default)]
pub(super) struct Uploads {
    active: Mutex<HashMap<i32, (String, String)>>,
    per_user: Mutex<HashMap<String, Arc<tokio::sync::Semaphore>>>,
}

/// `Path.GetFileName`, which splits on `\` and `:` too on Windows, where C# runs then.
fn file_name(path: &str) -> &str {
    let separators: &[char] = if cfg!(windows) {
        &['/', '\\', ':']
    } else {
        &['/']
    };
    path.rsplit(separators).next().unwrap_or(path)
}

impl SoulseekClient {
    /// `UploadAsync(username, remoteFilename, size, inputStreamFactory, token: null, options,
    /// cancellationToken)`, once the app has accepted the peer's request. The input factory gets
    /// the start offset and returns the input already there (C# seeks it for the caller).
    pub async fn upload(
        &self,
        username: &str,
        filename: &str,
        size: i64,
        input: InputFactory,
        options: UploadOptions,
        cancel: impl Future<Output = ()>,
    ) -> Result<Transfer, ClientError> {
        not_blank(username, USERNAME_ONLY, "username")?;
        not_blank(
            filename,
            "The remote filename must not be a null or empty string, or one consisting only of whitespace",
            "remoteFilename",
        )?;
        if size < 0 {
            return Err(ClientError::new(
                "ArgumentException",
                "The requested size must be greater than or equal to zero (Parameter 'size')",
            ));
        }
        self.logged_in("upload files")?;
        let token = self.next_token();
        {
            let mut active = lock(&self.inner.uploads.active);
            if active.contains_key(&token)
                || lock(&self.inner.downloads.active).contains_key(&token)
            {
                return Err(ClientError::new(
                    "DuplicateTokenException",
                    format!("The specified or generated token {token} is already in progress"),
                ));
            }
            if active.values().any(|(u, f)| u == username && f == filename) {
                return Err(ClientError::new(
                    "DuplicateTransferException",
                    format!(
                        "An active or queued upload of {filename} to {username} is already in progress"
                    ),
                ));
            }
            active.insert(token, (username.to_owned(), filename.to_owned()));
        }
        let UploadOptions {
            governor,
            state_changed,
            slot_awaiter,
            slot_released,
            maximum_linger_ms,
        } = options;
        let mut p = Progress {
            client: self,
            transfer: Transfer {
                direction: 1,
                username: username.to_owned(),
                filename: filename.to_owned(),
                token,
                state: ts::NONE,
                size,
                start_offset: 0,
                bytes_transferred: 0,
                remote_token: None,
                exception: None,
                start_time: None,
                end_time: None,
                average_speed: 0.0,
            },
            known_size: Some(size),
            last_state: ts::NONE,
            speed: Speed {
                last_time: None,
                last_bytes: 0,
                initialized: false,
            },
            state_changed: state_changed.as_ref(),
        };
        let mut slot_acquired = false;
        // the input's position: None until it is opened, as C#'s `inputStream?.Position ?? 0`
        let mut position: Option<i64> = None;
        let mut cancel = std::pin::pin!(cancel);
        let outcome = self
            .upload_steps(
                &mut p,
                input,
                slot_awaiter,
                governor.as_ref(),
                maximum_linger_ms,
                &mut slot_acquired,
                &mut position,
                &mut cancel,
            )
            .await;
        let result = match outcome {
            Ok(()) => Ok(p.transfer.clone()),
            Err(e) => {
                p.transfer.exception = Some(e.kind);
                let at = position.unwrap_or(0);
                match e.kind {
                    "TransferRejectedException" => {
                        p.state(ts::COMPLETED | ts::REJECTED);
                        Err(e)
                    }
                    "OperationCanceledException" => {
                        p.bytes(at);
                        p.state(ts::COMPLETED | ts::CANCELLED);
                        Err(ClientError::cancelled("Operation cancelled"))
                    }
                    "TimeoutException" => {
                        p.bytes(at);
                        p.state(ts::COMPLETED | ts::TIMED_OUT);
                        Err(e)
                    }
                    _ => {
                        p.bytes(at);
                        p.state(ts::COMPLETED | ts::ERRORED);
                        if e.kind == "UserOfflineException" {
                            Err(e)
                        } else {
                            Err(ClientError::soulseek(format!(
                                "Failed to upload file {filename} to user {username}: {}",
                                e.message
                            )))
                        }
                    }
                }
            }
        };
        if p.transfer.state & ts::SUCCEEDED == 0 {
            // tell the peer, so it does not queue the file again; failures here are swallowed
            let notice = if p.transfer.state & ts::CANCELLED != 0 {
                messages::upload_denied(filename, "Cancelled")
            } else {
                messages::upload_failed(filename)
            };
            if let (Ok(end_point), Ok(notice)) = (self.get_user_end_point(username).await, notice)
                && let Ok(connection) = self.get_or_add_peer(username, end_point).await
            {
                let _ = connection.write(&notice).await;
            }
        }
        if slot_acquired && let Some(released) = slot_released {
            // C# gives a waiting upload 10 ms to reach the app's queue before the slot goes back
            tokio::time::sleep(Duration::from_millis(10)).await;
            released(&p.transfer);
        }
        lock(&self.inner.uploads.active).remove(&token);
        result
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the upload's state, shared with its caller"
    )]
    async fn upload_steps(
        &self,
        p: &mut Progress<'_>,
        input: InputFactory,
        slot_awaiter: Option<SlotAwaiter>,
        governor: Option<&Governor>,
        maximum_linger_ms: u64,
        slot_acquired: &mut bool,
        position: &mut Option<i64>,
        cancel: &mut (impl Future<Output = ()> + Unpin),
    ) -> Result<(), ClientError> {
        let (username, filename) = (p.transfer.username.clone(), p.transfer.filename.clone());
        let (token, size) = (p.transfer.token, p.transfer.size);
        let per_user = lock(&self.inner.uploads.per_user)
            .entry(username.clone())
            .or_insert_with(|| Arc::new(tokio::sync::Semaphore::new(1)))
            .clone();
        p.state(ts::QUEUED | ts::LOCALLY);
        let canceled = || ClientError::cancelled("The operation was canceled.");
        // the peer's clients cannot take two uploads from one user at once
        let _user_slot = tokio::select! {
            slot = per_user.acquire() => slot.map_err(|_| canceled())?,
            () = &mut *cancel => return Err(canceled()),
        };
        if let Some(awaiter) = slot_awaiter {
            or_cancel(
                async {
                    awaiter(&p.transfer)
                        .await
                        .map_err(|m| ClientError::new("", m))
                },
                cancel,
            )
            .await
            .map_err(|e| {
                if e.kind == "OperationCanceledException" {
                    e
                } else {
                    ClientError::new(
                        "TransferException",
                        format!(
                            "Failed to acquire an upload slot for file {} to {username}: {}",
                            file_name(&filename),
                            e.message
                        ),
                    )
                }
            })?;
        }
        *slot_acquired = true;
        let _global_slot = tokio::select! {
            slot = self.inner.upload_slots.acquire() => slot.map_err(|_| canceled())?,
            () = &mut *cancel => return Err(canceled()),
        };
        let end_point = or_cancel(self.get_user_end_point(&username), cancel).await?;
        let connection = or_cancel(self.get_or_add_peer(&username, end_point), cancel).await?;
        let acknowledged = self.inner.waiter.wait(
            &peer_key(
                peer_code::TRANSFER_RESPONSE,
                &[&username, &token.to_string()],
            ),
            self.options().peer_inactivity_timeout_ms,
        );
        connection
            .write(&messages::transfer_request(
                1, token, &filename, size, false, false,
            )?)
            .await?;
        p.state(ts::REQUESTED);
        let ack = messages::parse_transfer_response(&or_cancel(acknowledged, cancel).await?)?;
        if !ack.is_allowed {
            return Err(ClientError::new(
                "TransferRejectedException",
                format!("Transfer rejected: {}", ack.message.unwrap_or_default()),
            ));
        }
        p.state(ts::INITIALIZING);
        let mut transfer =
            or_cancel(self.outbound_transfer(&username, end_point, token), cancel).await?;
        let mut asked = [0u8; 8];
        let mut filled = 0;
        while filled < 8 {
            let n = or_cancel(transfer.read_some(&mut asked[filled..]), cancel)
                .await
                .map_err(|e| match e.kind {
                    "OperationCanceledException" | "TimeoutException" => e,
                    _ => ClientError::new(
                        "MessageReadException",
                        format!("Failed to read transfer start offset: {}", e.message),
                    ),
                })?;
            filled += n;
        }
        let start_offset = i64::from_le_bytes(asked);
        p.transfer.start_offset = start_offset;
        // C#'s StartOffset setter moves the byte count with it
        p.transfer.bytes_transferred = start_offset;
        if start_offset > size {
            return Err(ClientError::new(
                "TransferException",
                format!(
                    "Requested start offset of {start_offset} bytes exceeds file length of {size} bytes"
                ),
            ));
        }
        let mut reader = input(start_offset)
            .await
            .map_err(|e| ClientError::new("IOException", e.to_string()))?;
        *position = Some(start_offset);
        p.state(ts::IN_PROGRESS);
        p.bytes(start_offset);
        let total = size - start_offset;
        let write = async {
            let mut buf = vec![0u8; 16384];
            let mut done = 0i64;
            while done < total {
                let wanted = usize::try_from((total - done).min(16384)).unwrap_or(16384);
                let granted = match governor {
                    Some(g) => g(&p.transfer, wanted).await.clamp(1, wanted),
                    None => wanted,
                };
                let n = reader
                    .read(&mut buf[..granted])
                    .await
                    .map_err(|e| ClientError::new("IOException", e.to_string()))?;
                if n == 0 {
                    // C# would loop forever on an input shorter than the size; fail instead
                    return Err(ClientError::new(
                        "IOException",
                        "The input ended before the size of the upload",
                    ));
                }
                transfer.write(&buf[..n]).await.map_err(|e| {
                    if e.kind == "TimeoutException" {
                        e
                    } else {
                        ClientError::connection(format!("Transfer failed: {}", e.message))
                    }
                })?;
                done += n as i64;
                *position = Some(start_offset + done);
                p.bytes(start_offset + done);
            }
            Ok(())
        };
        tokio::select! {
            r = write => r?,
            () = &mut *cancel => return Err(canceled()),
        }
        // let the receiver hang up first, so we know it has everything; after the linger time
        // we close it ourselves
        let deadline = tokio::time::Instant::now() + Duration::from_millis(maximum_linger_ms);
        let mut probe = [0u8; 1];
        loop {
            let read = tokio::time::timeout_at(deadline, transfer.stream.read(&mut probe));
            let lingered = tokio::select! {
                r = read => r,
                () = &mut *cancel => return Err(canceled()),
            };
            match lingered {
                Ok(Ok(n)) if n > 0 => tokio::time::sleep(Duration::from_millis(100)).await,
                _ => break,
            }
        }
        p.bytes(position.unwrap_or(0));
        p.state(ts::COMPLETED | ts::SUCCEEDED);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::file_name;

    #[test]
    fn file_names_split_like_dotnet() {
        assert_eq!(file_name("a/b.mp3"), "b.mp3");
        let expected = if cfg!(windows) {
            "01 - Song.mp3"
        } else {
            "Music\\Album\\01 - Song.mp3"
        };
        assert_eq!(file_name("Music\\Album\\01 - Song.mp3"), expected);
    }
}
