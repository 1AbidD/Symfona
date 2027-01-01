// <copyright file="peers.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added listener state and transfer lookup methods, Latin-1 encoding parameters, and
//     socket exception handling around the listener
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported the message connection parts of PeerConnectionManager.cs, ListenerHandler.cs
//     and PeerMessageHandler.cs, and GetUserEndPointAsync and GetUserInfoAsync, to Rust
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

//! Peer message connections: the listener, the cache of one connection per user, and the
//! direct-or-indirect race Soulseek.NET runs to open one.

use super::connection::MessageConnection;
use super::requests::{USERNAME, USERNAME_ONLY, not_blank, wrap};
use super::server_handler::wait_key;
use super::{ClientError, SoulseekClient};
use crate::protocol::messages::{self, UserInfo, peer_code};
use crate::protocol::server::{self as sv, code};
use crate::protocol::types::{BrowseResponse, Directory};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

/// A cached connection and the id that tells it from the one that replaces it.
type Slot = Arc<tokio::sync::Mutex<Option<(u64, Arc<MessageConnection>)>>>;

type OnMessage = Box<dyn Fn(Vec<u8>) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send>;

/// `PeerConnectionManager`'s message connection state.
#[derive(Default)]
pub(super) struct Peers {
    /// One slot per user; connecting holds the slot's lock, so callers share one attempt.
    connections: Mutex<HashMap<String, Slot>>,
    /// `PendingSolicitations`: ConnectToPeer tokens we wait on a PierceFirewall for.
    solicitations: Mutex<HashMap<i32, oneshot::Sender<TcpStream>>>,
    next_id: Mutex<u64>,
    /// Connections a browse reply is arriving on.
    browsing: Mutex<HashSet<u64>>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // INFALLIBLE: the locks guard map operations only, which cannot panic
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// `MessageCode.Peer.BrowseResponse`.
const PEER_BROWSE_RESPONSE: i32 = 5;

/// `MessageCode.Peer.SearchResponse`.
const PEER_SEARCH_RESPONSE: i32 = 9;

/// `Constants.WaitKey.BrowseResponseConnection`: the browse reply has started.
fn browse_started_key(username: &str) -> String {
    format!("peerBrowseResponseConnection:{username}")
}

/// Peer waits share the waiter with the server's; Soulseek.NET keeps them apart by enum type.
fn peer_wait_key(code: i32, parts: &[&str]) -> String {
    format!("peer{}", wait_key(code, parts))
}

/// One length-prefixed message, length included; `None` if the stream ends or lies about it.
async fn read_frame(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let mut length = [0u8; 4];
    stream.read_exact(&mut length).await.ok()?;
    let len = usize::try_from(i32::from_le_bytes(length)).ok()?;
    let mut message = vec![0u8; 4 + len];
    message[..4].copy_from_slice(&length);
    stream.read_exact(&mut message[4..]).await.ok()?;
    Some(message)
}

impl Peers {
    fn slot(&self, username: &str) -> Slot {
        lock(&self.connections)
            .entry(username.to_owned())
            .or_default()
            .clone()
    }

    fn new_id(&self) -> u64 {
        let mut id = lock(&self.next_id);
        *id += 1;
        *id
    }
}

impl SoulseekClient {
    fn idle_ms(&self) -> u64 {
        self.options().peer_inactivity_timeout_ms
    }

    /// `TokenFactory.NextToken`: counts up from `starting_token`, wrapping to 0.
    pub(super) fn next_token(&self) -> i32 {
        self.with_st(|s| {
            let t = s.token;
            s.token = if t == i32::MAX { 0 } else { t + 1 };
            t
        })
    }

    /// Starts the listener; like Soulseek.NET, a port that cannot be bound is not an error.
    pub(super) async fn start_listener(&self) {
        let port = u16::try_from(self.options().listen_port).unwrap_or_default();
        let Ok(listener) = TcpListener::bind((self.options().listen_ip, port)).await else {
            return;
        };
        let me = self.clone();
        let task = tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let me = me.clone();
                tokio::spawn(async move { me.incoming(stream).await });
            }
        });
        if let Some(old) = self.with_st(|s| s.listener.replace(task)) {
            old.abort();
        }
    }

    /// `ListenerHandler.HandleConnection`: the first message says what the connection is for.
    /// Anything unexpected closes it.
    async fn incoming(&self, mut stream: TcpStream) {
        // shortcut: a fixed 15 s for the first message, Soulseek.NET's default inactivity timeout; use IncomingConnectionOptions once options come from C#
        let first = tokio::time::timeout(Duration::from_secs(15), read_frame(&mut stream)).await;
        let Ok(Some(message)) = first else {
            return;
        };
        if let Some((username, kind, _token)) = messages::try_parse_peer_init(&message) {
            match kind.as_str() {
                "P" => self.add_or_update_peer(&username, stream),
                "F" => self.incoming_transfer(&username, stream).await,
                "D" => self.incoming_child(&username, stream).await,
                _ => {}
            }
        } else if let Some(token) = messages::try_parse_pierce_firewall(&message) {
            // shortcut: the app sets no search response cache, so an unknown token closes the connection, as in C# without one
            let waiting = lock(&self.inner.peers.solicitations).remove(&token);
            if let Some(tx) = waiting {
                let _ = tx.send(stream);
            }
        }
    }

    /// The read callbacks of a peer connection: messages go to `peer_message`, and a closed
    /// connection leaves the cache.
    /// `remote` is where the peer is, which the app's resolvers are told.
    fn peer_handlers(
        &self,
        username: &str,
        id: u64,
        remote: SocketAddr,
    ) -> (
        impl Fn(i32) + Send + Sync + 'static,
        OnMessage,
        impl FnOnce(ClientError) + Send + 'static,
    ) {
        let me = self.clone();
        let user = username.to_owned();
        let on_header = move |code: i32| me.peer_header(&user, id, code);
        let me = self.clone();
        let user = username.to_owned();
        let on_message: OnMessage = Box::new(move |m: Vec<u8>| {
            let me = me.clone();
            let user = user.clone();
            Box::pin(async move { me.peer_message(&user, id, remote, &m).await })
        });
        let me = self.clone();
        let user = username.to_owned();
        (on_header, on_message, move |e| {
            me.peer_closed(&user, id, &e)
        })
    }

    /// `MessageReceived`: a browse reply has started to arrive, so its response timeout is over
    /// and a disconnect from now on fails the browse.
    fn peer_header(&self, username: &str, id: u64, code: i32) {
        if code == PEER_BROWSE_RESPONSE {
            lock(&self.inner.peers.browsing).insert(id);
            self.inner
                .waiter
                .complete(&browse_started_key(username), Vec::new());
        }
    }

    /// `AddOrUpdateMessageConnectionAsync`: an inbound connection replaces the cached one.
    fn add_or_update_peer(&self, username: &str, stream: TcpStream) {
        let id = self.inner.peers.new_id();
        let remote = stream
            .peer_addr()
            .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 0)));
        let (on_header, on_message, on_closed) = self.peer_handlers(username, id, remote);
        let connection = MessageConnection::from_stream(
            stream,
            self.idle_ms(),
            on_header,
            on_message,
            on_closed,
        );
        let slot: Slot = Arc::new(tokio::sync::Mutex::new(Some((id, Arc::new(connection)))));
        lock(&self.inner.peers.connections).insert(username.to_owned(), slot);
    }

    /// `MessageConnection_Disconnected`: forget the connection, unless another replaced it.
    fn peer_closed(&self, username: &str, id: u64, error: &ClientError) {
        if lock(&self.inner.peers.browsing).remove(&id) {
            self.inner.waiter.throw(
                &peer_wait_key(PEER_BROWSE_RESPONSE, &[username]),
                ClientError::connection(format!(
                    "Peer connection disconnected unexpectedly: {}",
                    error.message
                )),
            );
        }
        let mut connections = lock(&self.inner.peers.connections);
        let current = connections
            .get(username)
            .and_then(|slot| slot.try_lock().ok().map(|c| c.as_ref().map(|(i, _)| *i)));
        if current == Some(Some(id)) {
            connections.remove(username);
        }
    }

    /// `GetOrAddMessageConnectionAsync(username, ipEndPoint)`: the cached connection, or a new
    /// one; a failed attempt is not cached.
    pub(super) async fn get_or_add_peer(
        &self,
        username: &str,
        end_point: SocketAddr,
    ) -> Result<Arc<MessageConnection>, ClientError> {
        let solicitation = self.next_token();
        self.get_or_add_peer_with(username, end_point, solicitation)
            .await
    }

    /// The same, with the token a ConnectToPeer would carry chosen by the caller.
    pub(super) async fn get_or_add_peer_with(
        &self,
        username: &str,
        end_point: SocketAddr,
        solicitation: i32,
    ) -> Result<Arc<MessageConnection>, ClientError> {
        let slot = self.inner.peers.slot(username);
        let mut cached = slot.lock().await;
        if let Some((_, c)) = cached.as_ref() {
            return Ok(c.clone());
        }
        match self.connect_peer(username, end_point, solicitation).await {
            Ok((id, c)) => {
                *cached = Some((id, c.clone()));
                Ok(c)
            }
            Err(e) => {
                let mut connections = lock(&self.inner.peers.connections);
                if connections
                    .get(username)
                    .is_some_and(|s| Arc::ptr_eq(s, &slot))
                {
                    connections.remove(username);
                }
                Err(e)
            }
        }
    }

    /// Tries a direct connection and, at once, an indirect one: the server asks the peer to
    /// connect to our listener. The first to succeed wins and the other is dropped.
    async fn connect_peer(
        &self,
        username: &str,
        end_point: SocketAddr,
        token: i32,
    ) -> Result<(u64, Arc<MessageConnection>), ClientError> {
        let timeout = self.options().peer_connect_timeout_ms;
        let id = self.inner.peers.new_id();
        let rx = self.solicit(token);
        // the request goes out before the race, so dropping the losing side never cuts it short
        let asked = match sv::connect_to_peer(token, username, "P") {
            Ok(bytes) => self.write_server(&bytes).await.is_ok(),
            Err(_) => false,
        };
        let indirect = async {
            if !asked {
                return None;
            }
            tokio::time::timeout(Duration::from_millis(timeout), rx)
                .await
                .ok()?
                .ok()
        };
        let (on_header, on_message, on_closed) = self.peer_handlers(username, id, end_point);
        let direct = MessageConnection::connect(
            end_point,
            timeout,
            self.idle_ms(),
            on_header,
            on_message,
            on_closed,
        );
        tokio::pin!(direct, indirect);
        let (mut direct_failed, mut indirect_failed) = (false, false);
        let won = loop {
            tokio::select! {
                r = &mut direct, if !direct_failed => match r {
                    Ok(c) => break Some(Ok(c)),
                    Err(_) => direct_failed = true,
                },
                r = &mut indirect, if !indirect_failed => match r {
                    Some(stream) => break Some(Err(stream)),
                    None => indirect_failed = true,
                },
            }
            if direct_failed && indirect_failed {
                break None;
            }
        };
        self.unsolicit(token);
        match won {
            Some(Ok(c)) => {
                // a direct connection introduces us; an indirect one already did (PierceFirewall)
                let own = self.username().unwrap_or_default();
                let init = messages::peer_init(&own, "P", self.next_token())?;
                c.write(&init).await.map_err(|e| {
                    ClientError::connection(format!(
                        "Failed to negotiate message connection to {username} ({end_point}): {}",
                        e.message
                    ))
                })?;
                Ok((id, Arc::new(c)))
            }
            Some(Err(stream)) => {
                let remote = stream.peer_addr().unwrap_or(end_point);
                let (on_header, on_message, on_closed) = self.peer_handlers(username, id, remote);
                let c = MessageConnection::from_stream(
                    stream,
                    self.idle_ms(),
                    on_header,
                    on_message,
                    on_closed,
                );
                Ok((id, Arc::new(c)))
            }
            None => Err(ClientError::connection(format!(
                "Failed to establish a direct or indirect message connection to {username} ({end_point})"
            ))),
        }
    }

    /// `PeerMessageHandler.HandleMessageRead`, the replies to our own requests. A reply that
    /// does not parse completes nothing, so its request times out, except a browse reply,
    /// which `browse` parses and fails on.
    async fn peer_message(&self, username: &str, id: u64, remote: SocketAddr, m: &[u8]) {
        let code = m
            .get(4..8)
            .map_or(-1, |c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]));
        let key = match code {
            peer_code::INFO_RESPONSE => messages::parse_user_info_response(m)
                .ok()
                .map(|_| peer_wait_key(code, &[username])),
            peer_code::FOLDER_CONTENTS_RESPONSE => messages::parse_folder_contents_response(m)
                .ok()
                .map(|(token, _, _)| peer_wait_key(code, &[username, &token.to_string()])),
            PEER_SEARCH_RESPONSE => {
                // a response nobody waits for is dropped, as C# does
                if let Ok(response) = messages::parse_search_response(m) {
                    self.search_response(response);
                }
                None
            }
            PEER_BROWSE_RESPONSE => {
                lock(&self.inner.peers.browsing).remove(&id);
                Some(peer_wait_key(code, &[username]))
            }
            _ => {
                // requests, and the download replies; the answers go back in order
                for reply in self.answer_peer(username, remote, code, m).await {
                    self.peer_write(username, &reply).await;
                }
                None
            }
        };
        if let Some(key) = key {
            self.inner.waiter.complete(&key, m.to_vec());
        }
    }

    /// Writes to the cached connection of `username`, if there is one; failures are only
    /// logged in C#.
    async fn peer_write(&self, username: &str, bytes: &[u8]) {
        let slot = lock(&self.inner.peers.connections).get(username).cloned();
        let Some(slot) = slot else {
            return;
        };
        let connection = slot.lock().await.as_ref().map(|(_, c)| c.clone());
        if let Some(c) = connection {
            let _ = c.write(bytes).await;
        }
    }

    /// `PendingSolicitations`: a PierceFirewall with `token` on the listener hands its
    /// connection to the receiver.
    pub(super) fn solicit(&self, token: i32) -> oneshot::Receiver<TcpStream> {
        let (tx, rx) = oneshot::channel();
        lock(&self.inner.peers.solicitations).insert(token, tx);
        rx
    }

    pub(super) fn unsolicit(&self, token: i32) {
        lock(&self.inner.peers.solicitations).remove(&token);
    }

    /// `GetOrAddMessageConnectionAsync(ConnectToPeerResponse)`: the server says a peer wants a
    /// message connection it cannot open itself, so we connect and introduce ourselves with
    /// its token. A cached connection is kept instead; failures are only logged in C#.
    pub(super) async fn connect_to_peer_inbound(&self, r: sv::ConnectToPeerResponse) {
        let Ok(port) = u16::try_from(r.port) else {
            return;
        };
        let end_point = SocketAddr::from((r.ip_address, port));
        let slot = self.inner.peers.slot(&r.username);
        let mut cached = slot.lock().await;
        if cached.is_some() {
            return;
        }
        let id = self.inner.peers.new_id();
        let (on_header, on_message, on_closed) = self.peer_handlers(&r.username, id, end_point);
        let timeout = self.options().peer_connect_timeout_ms;
        let connected = async {
            let c = MessageConnection::connect(
                end_point,
                timeout,
                self.idle_ms(),
                on_header,
                on_message,
                on_closed,
            )
            .await?;
            c.write(&messages::pierce_firewall(r.token)?).await?;
            Ok::<_, ClientError>(c)
        }
        .await;
        match connected {
            Ok(c) => *cached = Some((id, Arc::new(c))),
            Err(_) => {
                let mut connections = lock(&self.inner.peers.connections);
                if connections
                    .get(&r.username)
                    .is_some_and(|s| Arc::ptr_eq(s, &slot))
                {
                    connections.remove(&r.username);
                }
            }
        }
    }

    /// `GetUserEndPointAsync`: the server tells where a user listens.
    pub async fn get_user_end_point(&self, username: &str) -> Result<SocketAddr, ClientError> {
        not_blank(username, USERNAME, "username")?;
        self.logged_in("fetch user endpoint")?;
        // shortcut: no user end point cache (the app sets none)
        let response = async {
            let key = wait_key(code::GET_PEER_ADDRESS, &[username]);
            let bytes = self.request(Some(key), sv::user_address(username)).await?;
            Ok(sv::parse_user_address(&bytes)?)
        }
        .await
        .map_err(|e: ClientError| match e.kind {
            "TimeoutException" | "OperationCanceledException" => e,
            _ => ClientError::new(
                "UserEndPointException",
                format!(
                    "Failed to retrieve endpoint for user {username}: {}",
                    e.message
                ),
            ),
        })?;
        if response.ip_address.is_unspecified() {
            return Err(ClientError::new(
                "UserOfflineException",
                format!("User {username} appears to be offline"),
            ));
        }
        // INFALLIBLE: parse_user_address already refused a port outside 0..=65535
        let port = u16::try_from(response.port).unwrap_or_default();
        Ok(SocketAddr::from((response.ip_address, port)))
    }

    /// `GetUserInfoAsync`: asks the user over a peer connection.
    pub async fn get_user_info(&self, username: &str) -> Result<UserInfo, ClientError> {
        not_blank(username, USERNAME, "username")?;
        self.logged_in("fetch user information")?;
        async {
            let timeout = self.options().message_timeout_ms;
            let info = self.inner.waiter.wait(
                &peer_wait_key(peer_code::INFO_RESPONSE, &[username]),
                timeout,
            );
            let end_point = self.get_user_end_point(username).await?;
            let connection = self.get_or_add_peer(username, end_point).await?;
            connection.write(&messages::user_info_request()?).await?;
            Ok(messages::parse_user_info_response(&info.await?)?)
        }
        .await
        .map_err(wrap(|| {
            format!("Failed to retrieve information for user {username}")
        }))
    }

    /// `BrowseAsync`: every shared directory of a user. `response_timeout_ms` is
    /// `BrowseOptions.ResponseTimeout` (60000 by default): the time for the reply to start;
    /// once it does, it may take as long as it needs.
    pub async fn browse(
        &self,
        username: &str,
        response_timeout_ms: u64,
    ) -> Result<BrowseResponse, ClientError> {
        not_blank(username, USERNAME_ONLY, "username")?;
        self.logged_in("browse")?;
        async {
            let done = self
                .inner
                .waiter
                .wait_indefinitely(&peer_wait_key(PEER_BROWSE_RESPONSE, &[username]));
            let started = self
                .inner
                .waiter
                .wait(&browse_started_key(username), response_timeout_ms);
            let end_point = self.get_user_end_point(username).await?;
            let connection = self.get_or_add_peer(username, end_point).await?;
            connection.write(&messages::browse_request()?).await?;
            started.await?;
            messages::parse_browse_response(&done.await?).map_err(|_| {
                ClientError::new(
                    "MessageReadException",
                    "The peer returned an invalid browse response",
                )
            })
        }
        .await
        .map_err(wrap(|| format!("Failed to browse user {username}")))
    }

    /// `GetDirectoryContentsAsync` with a new token; `is_legacy` sends the name in Latin-1.
    pub async fn get_directory_contents(
        &self,
        username: &str,
        directory: &str,
        is_legacy: bool,
    ) -> Result<Vec<Directory>, ClientError> {
        not_blank(username, USERNAME_ONLY, "username")?;
        not_blank(
            directory,
            "The directory name must not be a null or empty string, or one consisting only of whitespace",
            "directoryName",
        )?;
        self.logged_in("fetch directory contents")?;
        let token = self.next_token();
        async {
            let key = peer_wait_key(
                peer_code::FOLDER_CONTENTS_RESPONSE,
                &[username, &token.to_string()],
            );
            let contents = self
                .inner
                .waiter
                .wait(&key, self.options().message_timeout_ms);
            let end_point = self.get_user_end_point(username).await?;
            let connection = self.get_or_add_peer(username, end_point).await?;
            let request = messages::folder_contents_request(token, directory, is_legacy)?;
            connection.write(&request).await?;
            Ok(messages::parse_folder_contents_response(&contents.await?)?.2)
        }
        .await
        .map_err(wrap(|| {
            format!("Failed to retrieve directory contents for {directory} from {username}")
        }))
    }
}
