/*
 * Copyright (c) 2026 MusicBay contributors
 *
 * This file is part of MusicBay
 *
 * MusicBay is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * MusicBay is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with MusicBay. If not, see <http://www.gnu.org/licenses/>.
 */

//! The peer, search and transfer calls over the C ABI (ADR-034), and the C# parts they take:
//! streams, governors, slot callbacks and search filters cross as asks; the callbacks C# runs
//! inline (`StateChanged`, `SlotReleased`, `ResponseReceived`) cross as notes.

use super::asks::{AskError, Bytes, ask, ask_now};
use super::{Sink, reply};
use crate::client::search::{Search, SearchOptions, SearchQuery, SearchScope};
use crate::client::transfers::{
    DownloadOptions, Governor, Input, InputFactory, Output, OutputFactory, Transfer, UploadOptions,
};
use crate::client::{ClientError, OptionsPatch, SoulseekClient};
use crate::protocol::messages::UserInfo;
use crate::protocol::types::SearchResponse;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, ready};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::Notify;

/// `Transfer` as C# builds it; times are Unix milliseconds (UTC).
#[derive(Serialize)]
pub(super) struct TransferDto {
    direction: i32,
    username: String,
    filename: String,
    token: i32,
    state: u32,
    size: i64,
    start_offset: i64,
    bytes_transferred: i64,
    average_speed: f64,
    start_time: Option<f64>,
    end_time: Option<f64>,
    remote_token: Option<i32>,
    exception: Option<&'static str>,
}

fn unix_ms(at: Option<Instant>) -> Option<f64> {
    let at = SystemTime::now().checked_sub(at?.elapsed())?;
    Some(at.duration_since(UNIX_EPOCH).ok()?.as_secs_f64() * 1000.0)
}

impl TransferDto {
    pub(super) fn of(t: &Transfer) -> Self {
        Self {
            direction: t.direction,
            username: t.username.clone(),
            filename: t.filename.clone(),
            token: t.token,
            state: t.state,
            size: t.size,
            start_offset: t.start_offset,
            bytes_transferred: t.bytes_transferred,
            average_speed: t.average_speed,
            start_time: unix_ms(t.start_time),
            end_time: unix_ms(t.end_time),
            remote_token: t.remote_token,
            exception: t.exception,
        }
    }
}

/// `Search` as C# builds it, with the query as searched (single-letter terms removed); C#
/// keeps the scope it passed.
#[derive(Serialize)]
struct SearchDto {
    terms: Vec<String>,
    exclusions: Vec<String>,
    token: i32,
    state: u32,
    response_count: i32,
    file_count: i32,
    locked_file_count: i32,
}

impl SearchDto {
    fn of(s: &Search) -> Self {
        Self {
            terms: s.query.terms.clone(),
            exclusions: s.query.exclusions.clone(),
            token: s.token,
            state: s.state,
            response_count: s.response_count,
            file_count: s.file_count,
            locked_file_count: s.locked_file_count,
        }
    }
}

#[derive(Serialize)]
struct UserInfoDto {
    description: String,
    upload_slots: i32,
    queue_length: i32,
    has_free_upload_slot: bool,
    picture: Option<Bytes>,
}

impl From<UserInfo> for UserInfoDto {
    fn from(i: UserInfo) -> Self {
        Self {
            description: i.description,
            upload_slots: i.upload_slots,
            queue_length: i.queue_length,
            has_free_upload_slot: i.has_free_upload_slot,
            picture: i.picture.map(Bytes),
        }
    }
}

/// A callback C# runs inline for the call `id`.
#[derive(Serialize)]
struct CallbackNote<'a, A> {
    t: &'static str,
    id: u64,
    callback: &'a str,
    args: A,
}

fn callback<A: Serialize>(sink: Sink, id: u64, name: &str, args: A) {
    sink.send(&CallbackNote {
        t: "callback",
        id,
        callback: name,
        args,
    });
}

/// `SearchOptions` and the C# callbacks it has.
#[derive(Deserialize)]
pub(super) struct SearchCall {
    terms: Vec<String>,
    exclusions: Vec<String>,
    scope: i32,
    subjects: Vec<String>,
    search_timeout_ms: u64,
    response_limit: i32,
    filter_responses: bool,
    minimum_response_file_count: i32,
    maximum_peer_queue_length: i32,
    minimum_peer_upload_speed: i32,
    file_limit: i32,
    remove_single_character_search_terms: bool,
    response_filter: bool,
    response_received: bool,
}

/// The `TransferOptions` of a download that cross: which C# callbacks it has.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(super) struct DownloadCall {
    governor: bool,
    state_changed: bool,
    dispose_output: bool,
}

/// The `TransferOptions` of an upload that cross.
#[derive(Deserialize, Default)]
#[serde(default)]
pub(super) struct UploadCall {
    governor: bool,
    state_changed: bool,
    slot_awaiter: bool,
    slot_released: bool,
    maximum_linger_ms: u64,
}

/// `SoulseekClientOptionsPatch`, the fields that are not resolvers (C# keeps those).
#[derive(Deserialize, Default)]
#[serde(default)]
pub(super) struct PatchCall {
    enable_listener: Option<bool>,
    listen_ip: Option<String>,
    listen_port: Option<i32>,
    enable_distributed_network: Option<bool>,
    accept_distributed_children: Option<bool>,
    distributed_child_limit: Option<i32>,
    accept_private_room_invitations: Option<bool>,
    deduplicate_search_requests: Option<bool>,
    auto_acknowledge_private_messages: Option<bool>,
    auto_acknowledge_privilege_notifications: Option<bool>,
    distributed_connect_timeout_ms: Option<u64>,
    distributed_inactivity_timeout_ms: Option<u64>,
}

type Cancels = Mutex<HashMap<u64, Arc<Notify>>>;

/// The cancellable calls in progress, by call id.
fn cancels() -> &'static Cancels {
    static CANCELS: OnceLock<Cancels> = OnceLock::new();
    CANCELS.get_or_init(Mutex::default)
}

/// A cancellable call's cancel signal, registered before the call starts so a cancel that
/// arrives at once is kept.
pub(super) fn cancellable(id: u64) -> Arc<Notify> {
    let notify = Arc::new(Notify::new());
    cancels()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(id, notify.clone());
    notify
}

/// `CancellationToken` fired for the call `id`.
pub(super) fn cancel(id: u64) {
    if let Some(n) = cancels()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&id)
    {
        n.notify_one();
    }
}

pub(super) fn finished(id: u64) {
    cancels()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .remove(&id);
}

fn io_error(e: AskError) -> std::io::Error {
    std::io::Error::other(format!("{}: {}", e.kind, e.message))
}

type IoFuture = Pin<Box<dyn Future<Output = std::io::Result<usize>> + Send>>;
type ReadFuture = Pin<Box<dyn Future<Output = std::io::Result<Vec<u8>>> + Send>>;
type StateCallback = Box<dyn Fn(u32, &Transfer) + Send + Sync>;

/// A download's output stream, kept by C# under the call's id.
struct AskWriter {
    sink: Sink,
    id: u64,
    pending: Option<IoFuture>,
}

impl AskWriter {
    fn poll_ask(
        &mut self,
        cx: &mut Context<'_>,
        start: impl FnOnce() -> IoFuture,
    ) -> Poll<std::io::Result<usize>> {
        let pending = self.pending.get_or_insert_with(start);
        let done = ready!(pending.as_mut().poll(cx));
        self.pending = None;
        Poll::Ready(done)
    }
}

impl AsyncWrite for AskWriter {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        let this = self.get_mut();
        let (sink, id, data) = (this.sink, this.id, buf.to_vec());
        this.poll_ask(cx, || {
            Box::pin(async move {
                let n = data.len();
                ask::<(), _>(sink, "write", (id, Bytes(data)))
                    .await
                    .map(|()| n)
                    .map_err(io_error)
            })
        })
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        let this = self.get_mut();
        let (sink, id) = (this.sink, this.id);
        this.poll_ask(cx, || {
            Box::pin(async move {
                ask::<(), _>(sink, "close_output", (id,))
                    .await
                    .map(|()| 0)
                    .map_err(io_error)
            })
        })
        .map_ok(|_| ())
    }
}

/// An upload's input stream, kept by C# under the call's id.
struct AskReader {
    sink: Sink,
    id: u64,
    pending: Option<ReadFuture>,
}

impl AsyncRead for AskReader {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let this = self.get_mut();
        let (sink, id, max) = (this.sink, this.id, buf.remaining());
        let pending = this.pending.get_or_insert_with(|| {
            Box::pin(async move {
                ask::<Bytes, _>(sink, "read", (id, max))
                    .await
                    .map(|b| b.0)
                    .map_err(io_error)
            })
        });
        let data = ready!(pending.as_mut().poll(cx));
        this.pending = None;
        let data = data?;
        // C# reads at most `max`
        buf.put_slice(&data[..data.len().min(buf.remaining())]);
        Poll::Ready(Ok(()))
    }
}

fn governor(sink: Sink, id: u64) -> Governor {
    Arc::new(move |t: &Transfer, requested: usize| {
        let t = TransferDto::of(t);
        Box::pin(async move {
            // shortcut: a governor that throws lets the read take what it asked; C# fails the transfer
            ask::<i64, _>(sink, "governor", (id, t, requested))
                .await
                .map_or(requested, |n| usize::try_from(n).unwrap_or(0))
        })
    })
}

fn state_changed(sink: Sink, id: u64) -> StateCallback {
    Box::new(move |previous, t| callback(sink, id, "state_changed", (previous, TransferDto::of(t))))
}

#[expect(
    clippy::too_many_arguments,
    reason = "the parameters of C#'s DownloadAsync"
)]
pub(super) async fn download(
    c: &SoulseekClient,
    sink: Sink,
    id: u64,
    cancel: &Notify,
    username: String,
    filename: String,
    size: Option<i64>,
    start_offset: i64,
    o: DownloadCall,
) {
    let output: OutputFactory = Box::new(move || {
        Box::pin(async move {
            ask::<(), _>(sink, "open_output", (id,))
                .await
                .map_err(io_error)?;
            Ok(Box::new(AskWriter {
                sink,
                id,
                pending: None,
            }) as Output)
        })
    });
    let options = DownloadOptions {
        governor: o.governor.then(|| governor(sink, id)),
        state_changed: o.state_changed.then(|| state_changed(sink, id)),
        dispose_output_on_completion: o.dispose_output,
    };
    let done = c
        .download(
            &username,
            &filename,
            output,
            size,
            start_offset,
            options,
            cancel.notified(),
        )
        .await;
    reply(sink, id, done.map(|t| TransferDto::of(&t)));
}

#[expect(
    clippy::too_many_arguments,
    reason = "the parameters of C#'s UploadAsync"
)]
pub(super) async fn upload(
    c: &SoulseekClient,
    sink: Sink,
    id: u64,
    cancel: &Notify,
    username: String,
    filename: String,
    size: i64,
    o: UploadCall,
) {
    let input: InputFactory = Box::new(move |offset| {
        Box::pin(async move {
            ask::<(), _>(sink, "open_input", (id, offset))
                .await
                .map_err(io_error)?;
            Ok(Box::new(AskReader {
                sink,
                id,
                pending: None,
            }) as Input)
        })
    });
    let options = UploadOptions {
        governor: o.governor.then(|| governor(sink, id)),
        state_changed: o.state_changed.then(|| state_changed(sink, id)),
        slot_awaiter: o.slot_awaiter.then(|| {
            Box::new(move |t: &Transfer| {
                let t = TransferDto::of(t);
                Box::pin(async move {
                    ask::<(), _>(sink, "slot", (id, t))
                        .await
                        .map_err(|e| e.message)
                }) as Pin<Box<dyn Future<Output = Result<(), String>> + Send>>
            }) as crate::client::transfers::SlotAwaiter
        }),
        slot_released: o.slot_released.then(|| {
            Box::new(move |t: &Transfer| callback(sink, id, "slot_released", (TransferDto::of(t),)))
                as crate::client::transfers::SlotReleased
        }),
        maximum_linger_ms: o.maximum_linger_ms,
    };
    let done = c
        .upload(
            &username,
            &filename,
            size,
            input,
            options,
            cancel.notified(),
        )
        .await;
    reply(sink, id, done.map(|t| TransferDto::of(&t)));
}

pub(super) async fn search(
    c: &SoulseekClient,
    sink: Sink,
    id: u64,
    cancel: &Notify,
    s: SearchCall,
) {
    let scope = match SearchScope::new(s.scope, &s.subjects) {
        Ok(scope) => scope,
        Err(e) => return reply::<()>(sink, id, Err(e)),
    };
    let options = SearchOptions {
        search_timeout_ms: s.search_timeout_ms,
        response_limit: s.response_limit,
        filter_responses: s.filter_responses,
        minimum_response_file_count: s.minimum_response_file_count,
        maximum_peer_queue_length: s.maximum_peer_queue_length,
        minimum_peer_upload_speed: s.minimum_peer_upload_speed,
        file_limit: s.file_limit,
        remove_single_character_search_terms: s.remove_single_character_search_terms,
        // a filter that throws, or no answer, drops the response
        response_filter: s.response_filter.then(|| {
            Box::new(move |r: &SearchResponse| {
                ask_now::<bool, _>(sink, "search_filter", (id, r)).unwrap_or(false)
            }) as Box<dyn Fn(&SearchResponse) -> bool + Send + Sync>
        }),
        response_received: s.response_received.then(|| {
            Box::new(move |search: &Search, r: &SearchResponse| {
                callback(sink, id, "search_response", (SearchDto::of(search), r));
            }) as Box<dyn Fn(&Search, &SearchResponse) + Send + Sync>
        }),
    };
    let query = SearchQuery {
        terms: s.terms,
        exclusions: s.exclusions,
    };
    let done = c.search(query, scope, options, cancel.notified()).await;
    reply(
        sink,
        id,
        done.map(|(search, responses)| (SearchDto::of(&search), responses)),
    );
}

pub(super) async fn get_user_info(c: &SoulseekClient, sink: Sink, id: u64, username: String) {
    reply(
        sink,
        id,
        c.get_user_info(&username).await.map(UserInfoDto::from),
    );
}

pub(super) async fn get_user_end_point(c: &SoulseekClient, sink: Sink, id: u64, username: String) {
    reply(
        sink,
        id,
        c.get_user_end_point(&username).await.map(|e| e.to_string()),
    );
}

pub(super) async fn reconfigure(c: &SoulseekClient, sink: Sink, id: u64, p: PatchCall) {
    let listen_ip = match p.listen_ip.map(|ip| ip.parse()).transpose() {
        Ok(ip) => ip,
        Err(_) => {
            return reply::<()>(
                sink,
                id,
                Err(ClientError::new(
                    "ArgumentException",
                    "The listen IP address is not an IPv4 address",
                )),
            );
        }
    };
    let patch = OptionsPatch {
        enable_listener: p.enable_listener,
        listen_ip,
        listen_port: p.listen_port,
        enable_distributed_network: p.enable_distributed_network,
        accept_distributed_children: p.accept_distributed_children,
        distributed_child_limit: p.distributed_child_limit,
        accept_private_room_invitations: p.accept_private_room_invitations,
        deduplicate_search_requests: p.deduplicate_search_requests,
        auto_acknowledge_private_messages: p.auto_acknowledge_private_messages,
        auto_acknowledge_privilege_notifications: p.auto_acknowledge_privilege_notifications,
        distributed_connect_timeout_ms: p.distributed_connect_timeout_ms,
        distributed_inactivity_timeout_ms: p.distributed_inactivity_timeout_ms,
    };
    reply(sink, id, c.reconfigure_options(patch).await);
}
