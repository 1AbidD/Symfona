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

//! The network client over the C ABI (ADR-034): handles, calls, and notes back through one
//! callback. `Common/Native/RustSoulseekClient.cs` is the other side.
//! shortcut: the members the app does not call (interests, public chat, enqueue-only transfers, the distributed events) are not here

mod asks;
mod calls;

use crate::client::connection::Keepalive;
use crate::client::{ClientError, ClientOptions, Event, SoulseekClient};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub const MB_OK: i32 = 0;
pub const MB_ERROR: i32 = -1;

/// Where notes go: C#'s callback and the context it gave, both plain values.
pub type Callback = extern "C" fn(context: usize, data: *const u8, len: usize);

#[derive(Clone, Copy)]
struct Sink {
    callback: Callback,
    context: usize,
    /// The client's handle, so its unanswered asks end when it is freed.
    handle: u64,
}

impl Sink {
    /// One MessagePack note; the bytes are valid only during the call, so C# copies them.
    fn send<T: Serialize>(&self, note: &T) {
        if let Ok(bytes) = rmp_serde::to_vec_named(note) {
            (self.callback)(self.context, bytes.as_ptr(), bytes.len());
        }
    }
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        // INFALLIBLE: building a multi-thread runtime only fails if the OS refuses threads
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("musicbay-core")
            .build()
            .unwrap_or_else(|e| panic!("musicbay-core runtime: {e}"))
    })
}

struct Entry {
    client: SoulseekClient,
    sink: Sink,
}

fn clients() -> &'static Mutex<HashMap<u64, Arc<Entry>>> {
    static CLIENTS: OnceLock<Mutex<HashMap<u64, Arc<Entry>>>> = OnceLock::new();
    CLIENTS.get_or_init(Mutex::default)
}

fn entry(handle: u64) -> Option<Arc<Entry>> {
    clients()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&handle)
        .cloned()
}

/// The parts of `SoulseekClientOptions` C# sends; what it leaves out keeps the default.
#[derive(Deserialize, Default)]
#[serde(default)]
struct OptionsDto {
    enable_listener: Option<bool>,
    listen_ip: Option<String>,
    listen_port: Option<i32>,
    message_timeout_ms: Option<u64>,
    connect_timeout_ms: Option<u64>,
    accept_private_room_invitations: Option<bool>,
    enable_distributed_network: Option<bool>,
    accept_distributed_children: Option<bool>,
    distributed_child_limit: Option<i32>,
    auto_acknowledge_private_messages: Option<bool>,
    auto_acknowledge_privilege_notifications: Option<bool>,
    peer_connect_timeout_ms: Option<u64>,
    peer_inactivity_timeout_ms: Option<u64>,
    maximum_concurrent_searches: Option<usize>,
    maximum_concurrent_downloads: Option<usize>,
    maximum_concurrent_uploads: Option<usize>,
    deduplicate_search_requests: Option<bool>,
    distributed_connect_timeout_ms: Option<u64>,
    distributed_inactivity_timeout_ms: Option<u64>,
    starting_token: Option<i32>,
    /// `[idle_secs, interval_secs, retries, user_timeout_ms]`, as the app's keepalive.
    server_keepalive: Option<(u64, u64, u32, Option<u64>)>,
}

impl OptionsDto {
    fn into_options(self) -> Result<ClientOptions, ()> {
        let mut o = ClientOptions::default();
        macro_rules! take {
            ($($field:ident),*) => { $( if let Some(v) = self.$field { o.$field = v; } )* };
        }
        take!(
            enable_listener,
            listen_port,
            message_timeout_ms,
            connect_timeout_ms,
            accept_private_room_invitations,
            enable_distributed_network,
            accept_distributed_children,
            distributed_child_limit,
            auto_acknowledge_private_messages,
            auto_acknowledge_privilege_notifications,
            peer_connect_timeout_ms,
            peer_inactivity_timeout_ms,
            maximum_concurrent_searches,
            maximum_concurrent_downloads,
            maximum_concurrent_uploads,
            deduplicate_search_requests,
            distributed_connect_timeout_ms,
            distributed_inactivity_timeout_ms,
            starting_token
        );
        if let Some(ip) = self.listen_ip {
            o.listen_ip = ip.parse().map_err(|_| ())?;
        }
        o.server_keepalive =
            self.server_keepalive
                .map(
                    |(idle_secs, interval_secs, retries, user_timeout_ms)| Keepalive {
                        idle_secs,
                        interval_secs,
                        retries,
                        user_timeout_ms,
                    },
                );
        Ok(o)
    }
}

/// What C# asks for: `{method, args}`, the arguments in order.
#[derive(Deserialize)]
#[serde(tag = "method", content = "args", rename_all = "snake_case")]
enum Request {
    /// address, port, username, password
    Connect(Text, i32, Text, Text),
    /// message, the C# exception type
    Disconnect(Text, Text),
    // the server requests the app makes (client/requests.rs), as SoulseekClient names them; one
    // argument is a one-tuple, as C# sends every argument list as an array
    WatchUser((Text,)),
    GetUserStatistics((Text,)),
    /// a `UserPresence` value
    SetStatus((i32,)),
    SetSharedCounts(i32, i32),
    SetRoomTicker(Text, Text),
    SendUploadSpeed((i32,)),
    SendRoomMessage(Text, Text),
    SendPrivateMessage(Text, Text),
    AddPrivateRoomMember(Text, Text),
    RemovePrivateRoomMember(Text, Text),
    AddPrivateRoomModerator(Text, Text),
    RemovePrivateRoomModerator(Text, Text),
    LeaveRoom((Text,)),
    JoinRoom(Text, bool),
    GrantUserPrivileges(Text, i32),
    GetRoomList,
    GetPrivileges,
    DropPrivateRoomOwnership((Text,)),
    DropPrivateRoomMembership((Text,)),
    ChangePassword((Text,)),
    AcknowledgePrivateMessage((i32,)),
    // peers, search, transfers (calls.rs)
    /// the id of the call whose CancellationToken fired
    Cancel((u64,)),
    GetUserInfo((Text,)),
    GetUserEndPoint((Text,)),
    /// username, BrowseOptions.ResponseTimeout
    Browse(Text, u64),
    /// username, directory, isLegacy
    GetDirectoryContents(Text, Text, bool),
    /// username, filename, wasFileLatin1Decoded, wasFolderLatin1Decoded
    GetDownloadPlaceInQueue(Text, Text, bool, bool),
    Search((calls::SearchCall,)),
    /// username, remote filename, size, start offset, options
    Download(Text, Text, Option<i64>, i64, calls::DownloadCall),
    /// username, remote filename, size, options
    Upload(Text, Text, i64, calls::UploadCall),
    ReconfigureOptions((calls::PatchCall,)),
    GetListeningState,
}

/// A C# string, which may be null; Soulseek.NET checks null and empty alike.
type Text = Option<String>;

fn text(s: Text) -> String {
    s.unwrap_or_default()
}

#[derive(Serialize)]
struct ErrorNote<'a> {
    kind: &'a str,
    message: &'a str,
}

#[derive(Serialize)]
struct ReplyNote<'a, T> {
    t: &'static str,
    id: u64,
    ok: Option<T>,
    error: Option<ErrorNote<'a>>,
}

fn reply<T: Serialize>(sink: Sink, id: u64, result: Result<T, ClientError>) {
    let (ok, error) = match &result {
        Ok(v) => (Some(v), None),
        Err(e) => (
            None,
            Some(ErrorNote {
                kind: e.kind,
                message: &e.message,
            }),
        ),
    };
    sink.send(&ReplyNote {
        t: "reply",
        id,
        ok,
        error,
    });
}

/// An event, named as the C# event; `args` as `tests/network.rs` writes them.
#[derive(Serialize)]
struct EventNote<'a, A> {
    t: &'static str,
    event: &'a str,
    args: A,
}

fn event_note<A>(event: &str, args: A) -> EventNote<'_, A> {
    EventNote {
        t: "event",
        event,
        args,
    }
}

fn send_event(sink: Sink, e: &Event) {
    match e {
        Event::StateChanged {
            previous,
            state,
            message,
            error,
        } => sink.send(&event_note(
            "StateChanged",
            (previous, state, message.as_deref(), error),
        )),
        Event::Connected => sink.send(&event_note("Connected", ())),
        Event::LoggedIn => sink.send(&event_note("LoggedIn", ())),
        Event::Disconnected { message, error } => {
            sink.send(&event_note("Disconnected", (message.as_str(), error)));
        }
        Event::Server(server) => sink.send(&ServerNote { t: "event", server }),
        Event::TransferStateChanged { previous, transfer } => sink.send(&event_note(
            "TransferStateChanged",
            (previous, calls::TransferDto::of(transfer)),
        )),
        Event::TransferProgressUpdated {
            previous_bytes,
            transfer,
        } => sink.send(&event_note(
            "TransferProgressUpdated",
            (previous_bytes, calls::TransferDto::of(transfer)),
        )),
    }
}

/// A server event, as `ServerEvent` serializes itself (`{event, args}`).
#[derive(Serialize)]
struct ServerNote<'a> {
    t: &'static str,
    #[serde(flatten)]
    server: &'a crate::client::ServerEvent,
}

/// The C# exception types `Disconnect` is given, as the Rust client names them.
fn known_kind(kind: &str) -> &'static str {
    const KINDS: [&str; 6] = [
        "ConnectionException",
        "KickedFromServerException",
        "LoginRejectedException",
        "SoulseekClientException",
        "TimeoutException",
        "OperationCanceledException",
    ];
    KINDS
        .into_iter()
        .find(|k| *k == kind)
        .unwrap_or("Exception")
}

fn guard(f: impl FnOnce() -> Result<i32, ()>) -> i32 {
    catch_unwind(AssertUnwindSafe(f))
        .ok()
        .and_then(Result::ok)
        .unwrap_or(MB_ERROR)
}

/// # Safety
/// `ptr` points to `len` readable bytes for the call.
unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> Result<&'a [u8], ()> {
    if ptr.is_null() {
        return Err(());
    }
    // SAFETY: the caller guarantees `ptr` points to `len` readable bytes for this call.
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

/// Creates a client; returns its handle, or 0 if the options do not parse.
///
/// # Safety
/// `options` points to `options_len` readable bytes (MessagePack). `callback` stays callable
/// with `context` until [`mb_client_free`] returns.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mb_client_new(
    minor_version: i32,
    options: *const u8,
    options_len: usize,
    callback: Callback,
    context: usize,
) -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let made = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: forwarded from this function's contract.
        let raw = unsafe { bytes(options, options_len) }?;
        let dto: OptionsDto = rmp_serde::from_slice(raw).map_err(|_| ())?;
        let options = dto.into_options()?;
        let handle = NEXT.fetch_add(1, Ordering::Relaxed);
        let sink = Sink {
            callback,
            context,
            handle,
        };
        let _runtime = runtime().enter();
        let client = SoulseekClient::new(minor_version, options, move |e| send_event(sink, &e));
        asks::install_resolvers(&client, sink);
        clients()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(handle, Arc::new(Entry { client, sink }));
        Ok::<_, ()>(handle)
    }));
    made.ok().and_then(Result::ok).unwrap_or(0)
}

/// Starts a call; its reply comes as a note with `id`. [`MB_ERROR`] for an unknown handle or a
/// request that does not parse.
///
/// # Safety
/// `request` points to `request_len` readable bytes (MessagePack).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mb_client_call(
    handle: u64,
    id: u64,
    request: *const u8,
    request_len: usize,
) -> i32 {
    guard(|| {
        let entry = entry(handle).ok_or(())?;
        // SAFETY: forwarded from this function's contract.
        let raw = unsafe { bytes(request, request_len) }?;
        let request: Request = rmp_serde::from_slice(raw).map_err(|_| ())?;
        let (client, sink) = (entry.client.clone(), entry.sink);
        match request {
            Request::Connect(address, port, username, password) => {
                let (address, username, password) = (text(address), text(username), text(password));
                let Ok(port) = u16::try_from(port) else {
                    let message = format!(
                        "The port must be within the range 0-65535 (specified: {port}) (Parameter 'port')"
                    );
                    reply::<()>(
                        sink,
                        id,
                        Err(ClientError::new("ArgumentOutOfRangeException", message)),
                    );
                    return Ok(MB_OK);
                };
                runtime().spawn(async move {
                    let result = client.connect(&address, port, &username, &password).await;
                    reply(sink, id, result);
                });
            }
            // synchronous in C#, so its events arrive before this returns
            Request::Disconnect(message, error) => {
                let _runtime = runtime().enter();
                client.disconnect(message, error.as_deref().map(known_kind));
                reply(sink, id, Ok(()));
            }
            Request::Cancel((call,)) => {
                calls::cancel(call);
                reply(sink, id, Ok(()));
            }
            Request::GetListeningState => reply(sink, id, Ok(client.is_listening())),
            other => {
                // registered before the task runs, so a cancel that comes at once is kept
                let cancel = calls::cancellable(id);
                runtime().spawn(async move {
                    server_request(&client, sink, id, &cancel, other).await;
                    calls::finished(id);
                });
            }
        }
        Ok(MB_OK)
    })
}

/// The server requests, each replying with what its C# method returns.
async fn server_request(
    c: &SoulseekClient,
    sink: Sink,
    id: u64,
    cancel: &tokio::sync::Notify,
    request: Request,
) {
    use Request as R;
    match request {
        R::WatchUser((u,)) => reply(sink, id, c.watch_user(&text(u)).await),
        R::GetUserStatistics((u,)) => reply(sink, id, c.get_user_statistics(&text(u)).await),
        R::SetStatus((p,)) => reply(sink, id, c.set_status(p).await),
        R::SetSharedCounts(d, f) => reply(sink, id, c.set_shared_counts(d, f).await),
        R::SetRoomTicker(r, m) => reply(sink, id, c.set_room_ticker(&text(r), &text(m)).await),
        R::SendUploadSpeed((s,)) => reply(sink, id, c.send_upload_speed(s).await),
        R::SendRoomMessage(r, m) => reply(sink, id, c.send_room_message(&text(r), &text(m)).await),
        R::SendPrivateMessage(u, m) => {
            reply(sink, id, c.send_private_message(&text(u), &text(m)).await);
        }
        R::AddPrivateRoomMember(r, u) => {
            reply(
                sink,
                id,
                c.add_private_room_member(&text(r), &text(u)).await,
            );
        }
        R::RemovePrivateRoomMember(r, u) => {
            reply(
                sink,
                id,
                c.remove_private_room_member(&text(r), &text(u)).await,
            );
        }
        R::AddPrivateRoomModerator(r, u) => {
            reply(
                sink,
                id,
                c.add_private_room_moderator(&text(r), &text(u)).await,
            );
        }
        R::RemovePrivateRoomModerator(r, u) => {
            reply(
                sink,
                id,
                c.remove_private_room_moderator(&text(r), &text(u)).await,
            );
        }
        R::LeaveRoom((r,)) => reply(sink, id, c.leave_room(&text(r)).await),
        R::JoinRoom(r, private) => reply(sink, id, c.join_room(&text(r), private).await),
        R::GrantUserPrivileges(u, d) => reply(sink, id, c.grant_user_privileges(&text(u), d).await),
        R::GetRoomList => reply(sink, id, c.get_room_list().await),
        R::GetPrivileges => reply(sink, id, c.get_privileges().await),
        R::DropPrivateRoomOwnership((r,)) => {
            reply(sink, id, c.drop_private_room_ownership(&text(r)).await)
        }
        R::DropPrivateRoomMembership((r,)) => {
            reply(sink, id, c.drop_private_room_membership(&text(r)).await);
        }
        R::ChangePassword((p,)) => reply(sink, id, c.change_password(&text(p)).await),
        R::AcknowledgePrivateMessage((m,)) => {
            reply(sink, id, c.acknowledge_private_message(m).await)
        }
        R::GetUserInfo((u,)) => calls::get_user_info(c, sink, id, text(u)).await,
        R::GetUserEndPoint((u,)) => calls::get_user_end_point(c, sink, id, text(u)).await,
        R::Browse(u, timeout) => reply(sink, id, c.browse(&text(u), timeout).await),
        R::GetDirectoryContents(u, d, legacy) => {
            reply(
                sink,
                id,
                c.get_directory_contents(&text(u), &text(d), legacy).await,
            );
        }
        R::GetDownloadPlaceInQueue(u, f, file_latin1, folder_latin1) => {
            reply(
                sink,
                id,
                c.get_download_place_in_queue(&text(u), &text(f), file_latin1, folder_latin1)
                    .await,
            );
        }
        R::Search((s,)) => calls::search(c, sink, id, cancel, s).await,
        R::Download(u, f, size, offset, o) => {
            calls::download(c, sink, id, cancel, text(u), text(f), size, offset, o).await;
        }
        R::Upload(u, f, size, o) => {
            calls::upload(c, sink, id, cancel, text(u), text(f), size, o).await;
        }
        R::ReconfigureOptions((p,)) => calls::reconfigure(c, sink, id, p).await,
        R::Connect(..) | R::Disconnect(..) | R::Cancel(..) | R::GetListeningState => {}
    }
}

/// C#'s answer to an ask: MessagePack `[error kind, error message, value]`. [`MB_ERROR`] if no
/// ask of this client waits for it.
///
/// # Safety
/// `answer` points to `answer_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mb_client_answer(
    handle: u64,
    id: u64,
    answer: *const u8,
    answer_len: usize,
) -> i32 {
    guard(|| {
        // SAFETY: forwarded from this function's contract.
        let raw = unsafe { bytes(answer, answer_len) }?;
        if asks::answer(handle, id, raw.to_vec()) {
            Ok(MB_OK)
        } else {
            Err(())
        }
    })
}

/// Disconnects and drops the client. The handle is invalid afterwards.
#[unsafe(no_mangle)]
pub extern "C" fn mb_client_free(handle: u64) {
    let _ = catch_unwind(|| {
        let removed = clients()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&handle);
        asks::drop_asks(handle);
        if let Some(entry) = removed {
            let _runtime = runtime().enter();
            entry
                .client
                .disconnect(Some("Client disposed".into()), None);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    static NOTES: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

    extern "C" fn collect(_: usize, data: *const u8, len: usize) {
        // SAFETY: the library passes `len` readable bytes for the call.
        let note = unsafe { std::slice::from_raw_parts(data, len) }.to_vec();
        NOTES
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(note);
    }

    fn named<T: Serialize>(v: &T) -> Vec<u8> {
        rmp_serde::to_vec_named(v).unwrap_or_default()
    }

    #[test]
    fn requests_decode_as_csharp_sends_them() {
        // C# sends every argument list as an array, and none at all for a method without arguments
        let decode = |v: serde_json::Value| rmp_serde::from_slice::<Request>(&named(&v)).ok();
        let one = decode(serde_json::json!({"method": "watch_user", "args": ["bob"]}));
        assert!(matches!(one, Some(Request::WatchUser((Some(u),))) if u == "bob"));
        let two = decode(serde_json::json!({"method": "join_room", "args": ["room", true]}));
        assert!(matches!(two, Some(Request::JoinRoom(Some(_), true))));
        let null = decode(serde_json::json!({"method": "leave_room", "args": [null]}));
        assert!(matches!(null, Some(Request::LeaveRoom((None,)))));
        assert!(matches!(
            decode(serde_json::json!({"method": "get_room_list"})),
            Some(Request::GetRoomList)
        ));
    }

    #[test]
    fn a_failed_connect_replies_with_its_error() {
        #[derive(Serialize)]
        struct Options {
            enable_listener: bool,
            connect_timeout_ms: u64,
        }
        let options = named(&Options {
            enable_listener: false,
            connect_timeout_ms: 300,
        });
        // SAFETY: the buffers live for the calls; `collect` lives for the process.
        let handle = unsafe { mb_client_new(7319, options.as_ptr(), options.len(), collect, 0) };
        assert_ne!(handle, 0);
        #[derive(Serialize)]
        struct Connect<'a> {
            method: &'a str,
            args: (&'a str, u16, &'a str, &'a str),
        }
        let request = named(&Connect {
            method: "connect",
            args: ("127.0.0.1", 1, "user", "pass"),
        });
        // SAFETY: as above.
        assert_eq!(
            unsafe { mb_client_call(handle, 42, request.as_ptr(), request.len()) },
            MB_OK
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let reply = loop {
            let found = NOTES
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .iter()
                .filter_map(|n| rmp_serde::from_slice::<serde_json::Value>(n).ok())
                .find(|n| n["t"] == "reply");
            if let Some(r) = found {
                break r;
            }
            assert!(std::time::Instant::now() < deadline, "no reply");
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert_eq!(reply["id"], 42);
        assert_eq!(reply["error"]["kind"], "SoulseekClientException");
        mb_client_free(handle);
        // SAFETY: a freed handle is refused, never used
        assert_eq!(
            unsafe { mb_client_call(handle, 43, request.as_ptr(), request.len()) },
            MB_ERROR
        );
    }
}
