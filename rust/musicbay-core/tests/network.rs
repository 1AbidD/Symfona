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

//! Replays the server side of each C# transcript in `tests/network/` to the Rust client
//! (ADR-021) and requires the same client bytes, events and result (ADR-022).

use musicbay_core::client::responder::{EnqueueError, Resolvers};
use musicbay_core::client::search::{Search, SearchOptions, SearchQuery, SearchScope};
use musicbay_core::client::transfers::{
    DownloadOptions, Input, InputFactory, Output, OutputFactory, Transfer, UploadOptions,
};
use musicbay_core::client::{ClientError, ClientOptions, Event, OptionsPatch, SoulseekClient};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .filter_map(|i| u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok())
        .collect()
}

fn transfer_json(t: &Transfer) -> Value {
    json!({
        "direction": t.direction, "username": t.username, "filename": t.filename, "token": t.token,
        "state": t.state, "size": t.size, "start_offset": t.start_offset, "bytes": t.bytes_transferred,
        "remote_token": t.remote_token, "exception": t.exception,
    })
}

/// The event as the recorder writes it; progress events are left out, since C# raises one per
/// read and the reads split differently every run.
fn event_json(e: &Event) -> Option<Value> {
    Some(match e {
        Event::TransferStateChanged { previous, transfer } => {
            json!({ "event": "TransferStateChanged", "args": [previous, transfer_json(transfer)] })
        }
        Event::TransferProgressUpdated { .. } => return None,
        Event::StateChanged {
            previous,
            state,
            message,
            error,
        } => {
            json!({ "event": "StateChanged", "args": [previous, state, message, error] })
        }
        Event::Connected => json!({ "event": "Connected", "args": [] }),
        Event::LoggedIn => json!({ "event": "LoggedIn", "args": [] }),
        Event::Disconnected { message, error } => {
            json!({ "event": "Disconnected", "args": [message, error] })
        }
        Event::Server(e) => {
            let v = serde_json::to_value(e).unwrap_or_default();
            let args = v.get("args").map_or_else(Vec::new, |a| vec![a.clone()]);
            json!({ "event": v["event"], "args": args })
        }
    })
}

/// OS socket errors have the operating system's own wording, so an `IOException` "Read error"
/// matches on its type and prefix only (ADR-025).
fn normalize(v: &Value) -> Value {
    let mut s = v.to_string();
    // C# names a cancelled wait's TaskCanceledException, a subclass, where the port says what it is
    if s.contains("TaskCanceledException") {
        s = s.replace("TaskCanceledException", "OperationCanceledException");
        let v: Value = serde_json::from_str(&s).unwrap_or_default();
        return normalize(&v);
    }
    if s.contains("IOException") {
        let mut v = v.clone();
        let fix = |x: &mut Value| {
            if x.as_str().is_some_and(|m| m.starts_with("Read error: ")) {
                *x = Value::String("Read error: <os>".into());
            }
        };
        if let Some(args) = v.get_mut("args").and_then(Value::as_array_mut) {
            args.iter_mut().for_each(fix);
        }
        if let Some(m) = v.get_mut("message") {
            fix(m);
        }
        return v;
    }
    v.clone()
}

fn snap(s: &Search) -> Value {
    json!({
        "token": s.token, "state": s.state, "responses": s.response_count, "files": s.file_count,
        "locked_files": s.locked_file_count, "text": s.query.search_text(),
    })
}

/// The recorder's `Search(text, scopeType, subjects, responseLimit, fileLimit, searchTimeout,
/// minimumResponseFileCount, maximumPeerQueueLength, minimumPeerUploadSpeed,
/// removeSingleCharacterSearchTerms, rejectedUsername, cancelAfter)`.
async fn search(c: &SoulseekClient, a: &Value, log: &Arc<Mutex<Vec<Value>>>) -> Value {
    let n = |i: usize| i32::try_from(a[i].as_i64().unwrap_or_default()).unwrap_or_default();
    let subjects: Vec<String> = a[2]
        .as_str()
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let scope = match SearchScope::new(n(1), &subjects) {
        Ok(s) => s,
        Err(e) => return json!({ "error": e.kind, "message": e.message }),
    };
    let rejected = a[10].as_str().unwrap_or_default().to_owned();
    let sink = log.clone();
    let options = SearchOptions {
        response_limit: n(3),
        file_limit: n(4),
        search_timeout_ms: a[5].as_u64().unwrap_or_default(),
        minimum_response_file_count: n(6),
        maximum_peer_queue_length: n(7),
        minimum_peer_upload_speed: n(8),
        remove_single_character_search_terms: a[9].as_bool().unwrap_or_default(),
        response_filter: Some(Box::new(move |r| r.username != rejected)),
        response_received: Some(Box::new(move |s, r| {
            if let Ok(mut v) = sink.lock() {
                let r = serde_json::to_value(r).unwrap_or_default();
                v.push(json!({ "event": "SearchResponse", "args": [snap(s), r] }));
            }
        })),
        ..SearchOptions::default()
    };
    let cancel_after = a[11].as_u64().unwrap_or_default();
    let cancel = async move {
        if cancel_after > 0 {
            tokio::time::sleep(Duration::from_millis(cancel_after)).await;
        } else {
            std::future::pending::<()>().await;
        }
    };
    let query = SearchQuery::from_text(a[0].as_str().unwrap_or_default());
    match c.search(query, scope, options, cancel).await {
        Ok((s, responses)) => json!({ "ok": {
            "search": snap(&s),
            "responses": serde_json::to_value(responses).unwrap_or_default(),
        }}),
        Err(e) => json!({ "error": e.kind, "message": e.message }),
    }
}

/// C# returns search responses in no set order, so both sides compare them sorted.
fn sort_responses(mut call: Value) -> Value {
    if let Some(list) = call
        .pointer_mut("/result/ok/responses")
        .and_then(Value::as_array_mut)
    {
        list.sort_by_key(Value::to_string);
    }
    call
}

/// Calls the Rust method a transcript names, with its recorded arguments.
/// Ports held open for the rest of a scenario, so the client cannot listen on them.
static OCCUPIED: Mutex<Vec<std::net::TcpListener>> = Mutex::new(Vec::new());

type Background = tokio::sync::Mutex<HashMap<String, tokio::task::JoinHandle<Value>>>;

/// Bytes as hex, with each compressed peer reply (browse 5, search 9, folder contents 37)
/// replaced by its payload unpacked: .NET and flate2 pack the same data differently (ADR-015).
fn uncompressed(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut at = 0;
    while at + 8 <= bytes.len() {
        let len = i32::from_le_bytes(bytes[at..at + 4].try_into().unwrap_or_default());
        let code = i32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap_or_default());
        let Some(end) = usize::try_from(len)
            .ok()
            .map(|l| at + 4 + l)
            .filter(|e| *e <= bytes.len() && len >= 4)
        else {
            break;
        };
        let mut unpacked = Vec::new();
        let packed = &bytes[at + 8..end];
        if matches!(code, 5 | 9 | 37)
            && std::io::Read::read_to_end(
                &mut flate2::read::ZlibDecoder::new(packed),
                &mut unpacked,
            )
            .is_ok()
        {
            out.push_str(&format!("[{code}:{}]", hex(&unpacked)));
        } else {
            out.push_str(&hex(&bytes[at..end]));
        }
        at = end;
    }
    out.push_str(&hex(&bytes[at..]));
    out
}

/// The recorder's resolvers, for a scenario that shares (ADR-020): an answer, none, an empty
/// one, a refusal, and an error.
fn share(r: &mut Resolvers) {
    use musicbay_core::protocol::messages::UserInfo;
    use musicbay_core::protocol::types::{BrowseResponse, Directory, SearchResponse};
    // the recorder's first two `Wave2.Files`; attribute types: 0 bit rate, 1 length, 4 sample rate, 5 bit depth
    let file = |filename: &str, size: i64, extension: &str, attributes: Vec<[i32; 2]>| {
        musicbay_core::protocol::types::File {
            code: 1,
            filename: filename.into(),
            size,
            extension: extension.into(),
            attributes,
            is_latin1: false,
            is_directory_latin1: false,
        }
    };
    let all = [
        file(
            "Music\\Artist\\Album\\01 - Song.mp3",
            5_000_000,
            "mp3",
            vec![[0, 320], [1, 215]],
        ),
        file(
            "Music\\Artist\\Album\\02 - Song.flac",
            30_000_000_000,
            "flac",
            vec![[1, 300], [5, 24], [4, 96000]],
        ),
    ];
    let files = |n: usize| all.iter().take(n).cloned().collect::<Vec<_>>();
    r.user_info = Arc::new(|user, _| {
        Box::pin(async move {
            if user == "crash" {
                return Err("no info".into());
            }
            Ok(UserInfo {
                description: format!("info for {user}"),
                upload_slots: 3,
                queue_length: 2,
                has_free_upload_slot: true,
                picture: Some(vec![9, 8]),
            })
        })
    });
    let shared = files(2);
    r.browse = Arc::new(move |_, _| {
        let directories = vec![Directory {
            name: "Shared\\Album".into(),
            files: shared.clone(),
            is_latin1: false,
        }];
        Box::pin(async move {
            Ok(BrowseResponse {
                directories,
                locked_directories: Vec::new(),
            })
        })
    });
    let found = files(2);
    r.search = Some(Arc::new(move |_, token, query| {
        let text = query.search_text();
        let files = if text.contains("empty") {
            Vec::new()
        } else {
            found.clone()
        };
        let speed = if text.contains("empty") { 100 } else { 1000 };
        Box::pin(async move {
            if text.contains("nothing") {
                return Ok(None);
            }
            Ok(Some(SearchResponse {
                username: "user".into(),
                token,
                has_free_upload_slot: true,
                upload_speed: speed,
                queue_length: 0,
                files,
                locked_files: Vec::new(),
            }))
        })
    }));
    let one = files(1);
    r.directory_contents = Some(Arc::new(move |_, _, _, directory| {
        let files = one.clone();
        Box::pin(async move {
            match directory.as_str() {
                "boom" => Err("boom".into()),
                "missing" => Ok(None),
                _ => Ok(Some(vec![Directory {
                    name: directory,
                    files,
                    is_latin1: false,
                }])),
            }
        })
    }));
    r.enqueue_download = Arc::new(|_, _, file| {
        Box::pin(async move {
            match file.as_str() {
                "denied.mp3" => Err(EnqueueError::Rejected("Not shared.".into())),
                "crash.mp3" => Err(EnqueueError::Failed("disk full".into())),
                _ => Ok(()),
            }
        })
    });
    r.place_in_queue = Arc::new(|_, _, file| {
        Box::pin(async move {
            match file.as_str() {
                "crash.mp3" => Err("no queue".into()),
                "unknown.mp3" => Ok(None),
                _ => Ok(Some(3)),
            }
        })
    });
}

/// The download's output, kept in memory.
struct Sink(Arc<Mutex<Vec<u8>>>);

impl tokio::io::AsyncWrite for Sink {
    fn poll_write(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        if let Ok(mut v) = self.0.lock() {
            v.extend_from_slice(buf);
        }
        std::task::Poll::Ready(Ok(buf.len()))
    }

    fn poll_flush(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }

    fn poll_shutdown(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }
}

/// The recorder's `Upload(username, filename, size, cancelAfter, slotWait, slotFails,
/// lingerTime)` of the song, with the app's slot callbacks.
async fn upload(c: &SoulseekClient, a: &Value, log: &Arc<Mutex<Vec<Value>>>) -> Value {
    let data: Vec<u8> = (0..1000u32).map(|i| (i * 7 + 3) as u8).collect();
    let input: InputFactory = Box::new(move |offset| {
        let start = usize::try_from(offset).unwrap_or(0).min(data.len());
        let rest = data[start..].to_vec();
        Box::pin(async move { Ok(Box::new(std::io::Cursor::new(rest)) as Input) })
    });
    let n = |i: usize| a[i].as_u64().unwrap_or_default();
    let (slot_wait, slot_fails) = (n(4), a[5].as_bool().unwrap_or(false));
    let sink = log.clone();
    let options = UploadOptions {
        maximum_linger_ms: n(6),
        slot_awaiter: Some(Box::new(move |_| {
            Box::pin(async move {
                if slot_fails {
                    return Err("no slot".to_owned());
                }
                tokio::time::sleep(Duration::from_millis(slot_wait)).await;
                Ok(())
            })
        })),
        slot_released: Some(Box::new(move |t| {
            if let Ok(mut v) = sink.lock() {
                v.push(json!({ "event": "SlotReleased", "args": [t.filename] }));
            }
        })),
        ..UploadOptions::default()
    };
    let cancel_after = n(3);
    let cancel = async move {
        if cancel_after > 0 {
            tokio::time::sleep(Duration::from_millis(cancel_after)).await;
        } else {
            std::future::pending::<()>().await;
        }
    };
    let s = |i: usize| a[i].as_str().unwrap_or_default().to_owned();
    let size = a[2].as_i64().unwrap_or_default();
    match c.upload(&s(0), &s(1), size, input, options, cancel).await {
        Ok(t) => json!({ "ok": { "transfer": transfer_json(&t) } }),
        Err(e) => json!({ "error": e.kind, "message": e.message }),
    }
}

/// The recorder's `Download(username, filename, size (-1: none), startOffset, cancelAfter)`.
async fn download(c: SoulseekClient, a: Value) -> Value {
    let out = Arc::new(Mutex::new(Vec::new()));
    let sink = out.clone();
    let output: OutputFactory =
        Box::new(move || Box::pin(async move { Ok(Box::new(Sink(sink)) as Output) }));
    let size = a[2].as_i64().filter(|s| *s != -1);
    let cancel_after = a[4].as_u64().unwrap_or_default();
    let cancel = async move {
        if cancel_after > 0 {
            tokio::time::sleep(Duration::from_millis(cancel_after)).await;
        } else {
            std::future::pending::<()>().await;
        }
    };
    let s = |i: usize| a[i].as_str().unwrap_or_default().to_owned();
    let offset = a[3].as_i64().unwrap_or_default();
    match c
        .download(
            &s(0),
            &s(1),
            output,
            size,
            offset,
            DownloadOptions::default(),
            cancel,
        )
        .await
    {
        Ok(t) => {
            let bytes = out.lock().map(|v| hex(&v)).unwrap_or_default();
            json!({ "ok": { "transfer": transfer_json(&t), "output": bytes } })
        }
        Err(e) => json!({ "error": e.kind, "message": e.message }),
    }
}

async fn call(
    c: &SoulseekClient,
    method: &str,
    a: &Value,
    log: &Arc<Mutex<Vec<Value>>>,
    background: &Background,
) -> Value {
    fn ok<T: serde::Serialize>(r: Result<T, ClientError>) -> Value {
        match r {
            Ok(v) => json!({ "ok": serde_json::to_value(v).unwrap_or_default() }),
            Err(e) => json!({ "error": e.kind, "message": e.message }),
        }
    }
    let s = |i: usize| a[i].as_str().unwrap_or_default().to_owned();
    let n = |i: usize| i32::try_from(a[i].as_i64().unwrap_or_default()).unwrap_or_default();
    match method {
        "WatchUser" => ok(c.watch_user(&s(0)).await),
        "GetUserStatistics" => ok(c.get_user_statistics(&s(0)).await),
        "SetStatus" => ok(c.set_status(n(0)).await),
        "SetSharedCounts" => ok(c.set_shared_counts(n(0), n(1)).await),
        "SetRoomTicker" => ok(c.set_room_ticker(&s(0), &s(1)).await),
        "SendUploadSpeed" => ok(c.send_upload_speed(n(0)).await),
        "SendRoomMessage" => ok(c.send_room_message(&s(0), &s(1)).await),
        "SendPrivateMessage" => ok(c.send_private_message(&s(0), &s(1)).await),
        "RemovePrivateRoomModerator" => ok(c.remove_private_room_moderator(&s(0), &s(1)).await),
        "RemovePrivateRoomMember" => ok(c.remove_private_room_member(&s(0), &s(1)).await),
        "LeaveRoom" => ok(c.leave_room(&s(0)).await),
        "JoinRoom" => ok(c.join_room(&s(0), a[1].as_bool().unwrap_or_default()).await),
        "GrantUserPrivileges" => ok(c.grant_user_privileges(&s(0), n(1)).await),
        "GetRoomList" => ok(c.get_room_list().await),
        "GetPrivileges" => ok(c.get_privileges().await),
        "DropPrivateRoomOwnership" => ok(c.drop_private_room_ownership(&s(0)).await),
        "DropPrivateRoomMembership" => ok(c.drop_private_room_membership(&s(0)).await),
        "ChangePassword" => ok(c.change_password(&s(0)).await),
        "AddPrivateRoomModerator" => ok(c.add_private_room_moderator(&s(0), &s(1)).await),
        "AddPrivateRoomMember" => ok(c.add_private_room_member(&s(0), &s(1)).await),
        "AcknowledgePrivateMessage" => ok(c.acknowledge_private_message(n(0)).await),
        "GetUserInfo" => ok(c.get_user_info(&s(0)).await.map(|i| {
            json!({
                "Description": i.description,
                "HasFreeUploadSlot": i.has_free_upload_slot,
                "HasPicture": i.picture.is_some(),
                "Picture": i.picture.as_deref().map(hex),
                "QueueLength": i.queue_length,
                "UploadSlots": i.upload_slots,
            })
        })),
        "Browse" => ok(c.browse(&s(0), 60000).await),
        "BrowseWithTimeout" => ok(c.browse(&s(0), a[1].as_u64().unwrap_or_default()).await),
        "GetDirectoryContents" => ok(c
            .get_directory_contents(&s(0), &s(1), a[2].as_bool().unwrap_or_default())
            .await),
        "Search" => search(c, a, log).await,
        "Download" => download(c.clone(), a.clone()).await,
        "DownloadInBackground" => {
            let task = tokio::spawn(download(c.clone(), a.clone()));
            let key = a[1].as_str().unwrap_or_default().to_owned();
            background.lock().await.insert(key, task);
            json!({ "ok": null })
        }
        "AwaitDownload" => {
            let task = background
                .lock()
                .await
                .remove(a[0].as_str().unwrap_or_default());
            match task {
                Some(t) => t.await.unwrap_or_default(),
                None => json!({ "error": "no such download" }),
            }
        }
        "GetDownloadPlaceInQueue" => ok(c
            .get_download_place_in_queue(&s(0), &s(1), false, false)
            .await),
        "Upload" => upload(c, a, log).await,
        "Reconfigure" => {
            let b = |i: usize| a[i].as_bool();
            let patch = OptionsPatch {
                accept_private_room_invitations: b(0),
                enable_listener: b(1),
                listen_port: a[2].as_i64().and_then(|p| i32::try_from(p).ok()),
                enable_distributed_network: b(3),
                accept_distributed_children: b(4),
                ..OptionsPatch::default()
            };
            ok(c.reconfigure_options(patch).await)
        }
        "CanConnect" => {
            let port = u16::try_from(n(0)).unwrap_or_default();
            json!({ "ok": TcpStream::connect(("127.0.0.1", port)).await.is_ok() })
        }
        "OccupyPort" => {
            let port = u16::try_from(n(0)).unwrap_or_default();
            match std::net::TcpListener::bind(("127.0.0.1", port)) {
                Ok(l) => {
                    if let Ok(mut held) = OCCUPIED.lock() {
                        held.push(l);
                    }
                    json!({ "ok": null })
                }
                Err(e) => json!({ "error": e.to_string() }),
            }
        }
        "Delay" => {
            tokio::time::sleep(Duration::from_millis(a[0].as_u64().unwrap_or_default())).await;
            json!({ "ok": null })
        }
        other => json!({ "error": "not ported", "message": other }),
    }
}

/// A fake peer waits this long before it acts, as a real one is never faster: a search response
/// must not arrive before the client has marked the search in progress, which neither client
/// guarantees.
const PEER_DELAY: Duration = Duration::from_millis(100);

// port values that stand for the fake peer's port and for a port nothing listens on
const PEER_PORT_MARKER: &str = "eeeeee7e";
const CLOSED_PORT_MARKER: &str = "dddddd7d";

/// The fake server, its fake peers, and the ports this run picked.
struct World {
    listen_port: u16,
    peer_port: u16,
    closed_port: u16,
    peer_rules: Vec<Value>,
    /// What the fake peer sends on a connection the client opened, after the client's first
    /// message.
    peer_on_connect: Option<String>,
    /// What the client sent, per connection: `server`, `peer_in:N` (it dialed a fake peer),
    /// `peer_out:N` (a fake peer dialed its listener).
    sent: Mutex<BTreeMap<String, Vec<u8>>>,
    peer_in: Mutex<usize>,
    peer_out: Mutex<usize>,
    /// The file a fake peer sends on a transfer connection, and how many bytes before it hangs
    /// up (-1: all).
    transfer_data: Vec<u8>,
    transfer_cut: i64,
    /// The token an uploading fake peer names its transfer connection with.
    remote_token: i32,
    /// A PierceFirewall with this token opens a transfer connection, not a message one.
    transfer_pierce_token: i64,
    /// The server connection, for a peer rule that makes the server speak.
    server: Mutex<Option<Writer>>,
    /// For uploads, the fake peer receives: it asks from this offset (-1: it sends instead),
    /// reads the rest of the 1000-byte file, then hangs up, unless it lingers.
    receive_offset: i64,
    receive_linger: bool,
    /// Greet only connections the client opens with a PeerInit of this type (None: every one),
    /// and send `peer_later` on them some time after the greeting.
    greet_only: Option<String>,
    peer_later: Option<String>,
}

/// How long after its greeting a fake parent sends `peer_later`.
const LATER_DELAY: Duration = Duration::from_millis(600);

/// The connection type of a PeerInit.
fn init_type(body: &[u8]) -> Option<String> {
    let int = |at: usize| {
        body.get(at..at + 4)
            .and_then(|b| usize::try_from(i32::from_le_bytes([b[0], b[1], b[2], b[3]])).ok())
    };
    if body.first() != Some(&1) {
        return None;
    }
    let at = 5 + int(1)?;
    let len = int(at)?;
    body.get(at + 4..at + 4 + len)
        .map(|t| String::from_utf8_lossy(t).into_owned())
}

type Writer = Arc<tokio::sync::Mutex<OwnedWriteHalf>>;

fn record(w: &World, conn: &str, bytes: &[u8]) {
    if let Ok(mut sent) = w.sent.lock() {
        sent.entry(conn.to_owned())
            .or_default()
            .extend_from_slice(bytes);
    }
}

/// The downloading side of a transfer connection the client opened to upload: the client's
/// 4-byte token, then the 8-byte offset to send from, then the file.
async fn receive_file(rd: &mut OwnedReadHalf, wr: &Writer, conn: &str, w: &World) {
    let mut token = [0u8; 4];
    if rd.read_exact(&mut token).await.is_err() {
        return;
    }
    record(w, conn, &token);
    tokio::time::sleep(PEER_DELAY).await;
    if wr
        .lock()
        .await
        .write_all(&w.receive_offset.to_le_bytes())
        .await
        .is_err()
    {
        return;
    }
    let mut file = vec![0u8; usize::try_from(1000 - w.receive_offset).unwrap_or(0)];
    if rd.read_exact(&mut file).await.is_err() {
        return;
    }
    record(w, conn, &file);
    if !w.receive_linger {
        return; // a downloader hangs up once it has the file
    }
    let mut rest = [0u8; 1];
    while matches!(rd.read(&mut rest).await, Ok(n) if n > 0) {}
}

/// A PeerInit of type F.
fn transfer_init(body: &[u8]) -> bool {
    let int = |at: usize| {
        body.get(at..at + 4)
            .map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let Some(name) = int(1).and_then(|n| usize::try_from(n).ok()) else {
        return false;
    };
    body.first() == Some(&1) && int(5 + name) == Some(1) && body.get(9 + name) == Some(&b'F')
}

/// The uploading side of a transfer connection: the remote token if this side names the
/// transfer, then the 8-byte offset the client asks from (after its own 4-byte token, if it
/// opened the connection), then the file from there.
async fn serve_file(
    rd: &mut OwnedReadHalf,
    wr: &Writer,
    conn: &str,
    w: &World,
    send_token: bool,
    read_token: bool,
) {
    if send_token {
        tokio::time::sleep(PEER_DELAY).await;
        if wr
            .lock()
            .await
            .write_all(&w.remote_token.to_le_bytes())
            .await
            .is_err()
        {
            return;
        }
    }
    let mut asked = vec![0u8; if read_token { 12 } else { 8 }];
    if rd.read_exact(&mut asked).await.is_err() {
        return;
    }
    record(w, conn, &asked);
    let at = asked.len() - 8;
    let offset = i64::from_le_bytes(asked[at..].try_into().unwrap_or_default());
    let start = usize::try_from(offset)
        .unwrap_or(0)
        .min(w.transfer_data.len());
    let mut data = &w.transfer_data[start..];
    if let Ok(cut) = usize::try_from(w.transfer_cut) {
        data = &data[..cut.min(data.len())];
    }
    if wr.lock().await.write_all(data).await.is_err() {
        return;
    }
    if w.transfer_cut >= 0 {
        tokio::time::sleep(PEER_DELAY).await;
        return; // dropping both halves closes the connection
    }
    let mut rest = [0u8; 1];
    while matches!(rd.read(&mut rest).await, Ok(n) if n > 0) {}
}

impl World {
    fn fill(&self, hex_text: &str) -> Vec<u8> {
        let port = |p: u16| hex(&i32::from(p).to_le_bytes());
        unhex(
            &hex_text
                .replace(PEER_PORT_MARKER, &port(self.peer_port))
                .replace(CLOSED_PORT_MARKER, &port(self.closed_port)),
        )
    }

    fn mark(&self, text: &str) -> String {
        text.replace(&self.peer_port.to_string(), "{peer}")
            .replace(&self.closed_port.to_string(), "{closed}")
    }

    fn next(counter: &Mutex<usize>, prefix: &str) -> String {
        let mut n = counter
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *n += 1;
        format!("{prefix}:{}", *n - 1)
    }
}

/// Reads framed messages on one connection and answers by `rules`; `expect_init` skips the
/// PeerInit the client opens a connection to a peer with.
async fn talk(
    socket: TcpStream,
    conn: String,
    rules: Vec<Value>,
    w: Arc<World>,
    expect_init: bool,
) {
    let (rd, wr) = socket.into_split();
    let wr: Writer = Arc::new(tokio::sync::Mutex::new(wr));
    if conn == "server"
        && let Ok(mut server) = w.server.lock()
    {
        *server = Some(wr.clone());
    }
    let mut rd = rd;
    talk_on(&mut rd, &wr, &conn, rules, w.clone(), expect_init).await;
    if conn == "server"
        && let Ok(mut server) = w.server.lock()
    {
        server.take();
    }
    // close the whole socket at once, as the recorder does: unread data then resets it, where
    // dropping the halves apart would end it cleanly
    if let Ok(wr) = Arc::try_unwrap(wr)
        && let Ok(socket) = rd.reunite(wr.into_inner())
    {
        drop(socket);
    }
}

async fn talk_on(
    rd: &mut OwnedReadHalf,
    wr: &Writer,
    conn: &str,
    rules: Vec<Value>,
    w: Arc<World>,
    expect_init: bool,
) {
    let mut used = HashMap::<i64, usize>::new();
    let mut init = expect_init;
    loop {
        let mut header = [0u8; 4];
        if rd.read_exact(&mut header).await.is_err() {
            return;
        }
        let len = usize::try_from(i32::from_le_bytes(header)).unwrap_or(0);
        let mut body = vec![0u8; len];
        if rd.read_exact(&mut body).await.is_err() {
            return;
        }
        record(&w, conn, &[&header[..], &body].concat());
        if std::mem::take(&mut init) {
            let pierce_token = body
                .get(1..5)
                .map(|b| i64::from(i32::from_le_bytes([b[0], b[1], b[2], b[3]])));
            let pierced = body.first() == Some(&0) && pierce_token == Some(w.transfer_pierce_token);
            if transfer_init(&body) || pierced {
                // a transfer connection: raw bytes from here on
                if w.receive_offset >= 0 {
                    receive_file(rd, wr, conn, &w).await;
                } else {
                    serve_file(rd, wr, conn, &w, pierced, !pierced).await;
                }
                return;
            }
            // the PeerInit or PierceFirewall the client opens a connection to a peer with
            let greet = w.greet_only.is_none() || init_type(&body) == w.greet_only;
            if let Some(greeting) = w.peer_on_connect.as_ref().filter(|_| greet) {
                tokio::time::sleep(PEER_DELAY).await;
                if wr.lock().await.write_all(&unhex(greeting)).await.is_err() {
                    return;
                }
                if let Some(later) = w.peer_later.clone() {
                    let wr = wr.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(LATER_DELAY).await;
                        let _ = wr.lock().await.write_all(&unhex(&later)).await;
                    });
                }
            }
            continue;
        }
        if body.len() < 4 {
            continue;
        }
        let code = i64::from(i32::from_le_bytes([body[0], body[1], body[2], body[3]]));
        // rules with the same code answer in turn; the last one keeps answering
        let matching: Vec<_> = rules
            .iter()
            .filter(|r| r["code"].as_i64() == Some(code))
            .collect();
        let turn = used.entry(code).or_default();
        let Some(rule) = matching.get((*turn).min(matching.len().saturating_sub(1))) else {
            continue;
        };
        *turn += 1;
        if let Some(reply) = rule["reply"].as_str()
            && wr.lock().await.write_all(&w.fill(reply)).await.is_err()
        {
            return;
        }
        if rule["close"].as_bool().unwrap_or(false) {
            if rule["reply"].is_string() {
                // a reply cut short by a dying connection: C# watches for the close only once
                // the reply has started
                tokio::time::sleep(PEER_DELAY).await;
            }
            return; // after the reply, if there is one; dropping the socket closes it
        }
        if let Some(action) = rule["peer"].as_str() {
            let sends = rule["peer_sends"].as_str().map(unhex).unwrap_or_default();
            tokio::spawn(peer_connects(action.to_owned(), sends, body, w.clone()));
        }
    }
}

/// A fake peer connects to the client's listener: `pierce` answers the ConnectToPeer just
/// received with its token; `init:name:token` opens an unsolicited message connection.
// boxed with Send spelled out: it and `talk` call each other, which defeats the inference
fn peer_connects(
    action: String,
    sends: Vec<u8>,
    body: Vec<u8>,
    w: Arc<World>,
) -> std::pin::Pin<Box<dyn Future<Output = ()> + Send>> {
    Box::pin(async move {
        tokio::time::sleep(PEER_DELAY).await;
        let parts: Vec<&str> = action.split(':').collect();
        if parts[0] == "via_server" {
            // the server relays a message, as when a peer asks the server to have us connect to it
            let server = w.server.lock().ok().and_then(|s| s.clone());
            if let Some(server) = server {
                let _ = server.lock().await.write_all(&w.fill(parts[1])).await;
            }
            return;
        }
        let s = |t: &str| [&(t.len() as i32).to_le_bytes()[..], t.as_bytes()].concat();
        let first = match parts[0] {
            "pierce" => [&[0u8][..], body.get(4..8).unwrap_or_default()].concat(),
            "init" | "transfer" => {
                let token: i32 = parts
                    .get(2)
                    .and_then(|t| t.parse().ok())
                    .unwrap_or_default();
                let kind = match parts[0] {
                    "init" => parts.get(3).copied().unwrap_or("P"),
                    _ => "F",
                };
                [&[1u8][..], &s(parts[1]), &s(kind), &token.to_le_bytes()].concat()
            }
            _ => return,
        };
        let Ok(mut socket) = TcpStream::connect(("127.0.0.1", w.listen_port)).await else {
            return;
        };
        let conn = World::next(&w.peer_out, "peer_out");
        let framed = [&(first.len() as i32).to_le_bytes()[..], &first, &sends].concat();
        if parts[0] == "transfer" {
            // the uploader names the transfer with its token, then serves the file
            let opening = [&framed[..], &w.remote_token.to_le_bytes()].concat();
            if socket.write_all(&opening).await.is_ok() {
                let (mut rd, wr) = socket.into_split();
                let wr = Arc::new(tokio::sync::Mutex::new(wr));
                serve_file(&mut rd, &wr, &conn, &w, false, false).await;
            }
            return;
        }
        if socket.write_all(&framed).await.is_ok() {
            let rules = w.peer_rules.clone();
            talk(socket, conn, rules, w, false).await;
        }
    })
}

async fn peer_listen(listener: TcpListener, w: Arc<World>) {
    while let Ok((socket, _)) = listener.accept().await {
        let conn = World::next(&w.peer_in, "peer_in");
        tokio::spawn(talk(socket, conn, w.peer_rules.clone(), w.clone(), true));
    }
}

async fn replay(t: &Value) -> Result<(), String> {
    let e = |e: std::io::Error| e.to_string();
    let listener = TcpListener::bind("127.0.0.1:0").await.map_err(e)?;
    let port = listener.local_addr().map_err(e)?.port();
    let peer_listener = TcpListener::bind("127.0.0.1:0").await.map_err(e)?;
    let closed_port = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(e)?
        .local_addr()
        .map_err(e)?
        .port();
    let listen_port = t["listen_port"]
        .as_u64()
        .and_then(|p| u16::try_from(p).ok());
    let w = Arc::new(World {
        listen_port: listen_port.unwrap_or_default(),
        peer_port: peer_listener.local_addr().map_err(e)?.port(),
        closed_port,
        peer_rules: t["peer_rules"].as_array().cloned().unwrap_or_default(),
        peer_on_connect: t["peer_on_connect"].as_str().map(str::to_owned),
        sent: Mutex::default(),
        peer_in: Mutex::default(),
        peer_out: Mutex::default(),
        transfer_data: unhex(t["transfer_data"].as_str().unwrap_or_default()),
        transfer_cut: t["transfer_cut"].as_i64().unwrap_or(-1),
        remote_token: i32::try_from(t["remote_token"].as_i64().unwrap_or_default())
            .unwrap_or_default(),
        transfer_pierce_token: t["transfer_pierce_token"].as_i64().unwrap_or(-1),
        server: Mutex::default(),
        receive_offset: t["receive_offset"].as_i64().unwrap_or(-1),
        receive_linger: t["receive_linger"].as_bool().unwrap_or(false),
        greet_only: t["greet_only"].as_str().map(str::to_owned),
        peer_later: t["peer_later"].as_str().map(str::to_owned),
    });
    let rules = t["rules"].as_array().cloned().unwrap_or_default();
    let server = {
        let w = w.clone();
        tokio::spawn(async move {
            if let Ok((socket, _)) = listener.accept().await {
                talk(socket, "server".into(), rules, w, false).await;
            }
        })
    };
    let peers = tokio::spawn(peer_listen(peer_listener, w.clone()));

    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    // the last progress per file: the comparison leaves progress out, so check it apart
    let progress = Arc::new(Mutex::new(HashMap::<String, i64>::new()));
    let progress_sink = progress.clone();
    let ack = t["auto_acknowledge"].as_bool().unwrap_or(true);
    let options = ClientOptions {
        enable_listener: listen_port.is_some(),
        // loopback only, so the test needs no firewall permission
        listen_ip: std::net::Ipv4Addr::LOCALHOST,
        listen_port: listen_port.map_or(50000, i32::from),
        peer_connect_timeout_ms: t["peer_connect_timeout"].as_u64().unwrap_or(10000),
        peer_inactivity_timeout_ms: t["peer_inactivity_timeout"].as_u64().unwrap_or(15000),
        distributed_connect_timeout_ms: t["distributed_connect_timeout"].as_u64().unwrap_or(10000),
        message_timeout_ms: t["message_timeout"].as_u64().unwrap_or(5000),
        auto_acknowledge_private_messages: ack,
        auto_acknowledge_privilege_notifications: ack,
        ..ClientOptions::default()
    };
    let client = SoulseekClient::new(7319, options, move |e| {
        if let Event::TransferProgressUpdated { transfer, .. } = &e
            && let Ok(mut p) = progress_sink.lock()
        {
            p.insert(transfer.filename.clone(), transfer.bytes_transferred);
        }
        if let Ok(mut v) = sink.lock() {
            v.extend(event_json(&e));
        }
    });
    if t["sharing"].as_bool().unwrap_or(false) {
        client.configure_resolvers(share);
    }
    let s = |k: &str| t[k].as_str().unwrap_or_default().to_owned();
    let result = match client
        .connect("127.0.0.1", port, &s("username"), &s("password"))
        .await
    {
        Ok(()) => json!("ok"),
        Err(e) => json!({ "error": e.kind, "message": e.message }),
    };
    let background = Background::default();
    if let Ok(mut held) = OCCUPIED.lock() {
        held.clear();
    }
    let mut calls = Vec::new();
    for c in t["calls"].as_array().cloned().unwrap_or_default() {
        let mut result = call(
            &client,
            c["method"].as_str().unwrap_or_default(),
            &c["args"],
            &events,
            &background,
        )
        .await;
        if let Some(m) = result["message"].as_str() {
            result["message"] = Value::String(w.mark(m));
        }
        calls.push(json!({ "method": c["method"], "args": c["args"], "result": result }));
    }
    tokio::time::sleep(Duration::from_millis(400)).await;
    if t["disconnect_at_end"].as_bool().unwrap_or(true) {
        client.disconnect(Some("test done".into()), None);
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    server.abort();
    peers.abort();
    let got_sent: BTreeMap<String, String> = w
        .sent
        .lock()
        .map_err(|e| e.to_string())?
        .iter()
        .map(|(k, v)| (k.clone(), uncompressed(v)))
        .collect();

    let log = t["log"].as_array().cloned().unwrap_or_default();
    let mut want_sent = BTreeMap::<String, String>::new();
    for entry in log.iter().filter(|e| e["dir"] == "c2s") {
        let conn = entry["conn"].as_str().unwrap_or("server").to_owned();
        want_sent
            .entry(conn)
            .or_default()
            .push_str(entry["hex"].as_str().unwrap_or_default());
    }
    for bytes in want_sent.values_mut() {
        *bytes = uncompressed(&unhex(bytes));
    }
    let want_events: Vec<Value> = log
        .iter()
        .filter(|e| e.get("event").is_some())
        .map(normalize)
        .collect();
    let got_events: Vec<Value> = events
        .lock()
        .map_err(|e| e.to_string())?
        .iter()
        .map(normalize)
        .collect();

    let mut problems = Vec::new();
    for conn in want_sent
        .keys()
        .chain(got_sent.keys())
        .collect::<std::collections::BTreeSet<_>>()
    {
        let (want, got) = (want_sent.get(conn), got_sent.get(conn));
        if want != got {
            problems.push(format!(
                "client bytes on {conn} differ\n  want {}\n  got  {}",
                want.map_or("nothing", String::as_str),
                got.map_or("nothing", String::as_str)
            ));
        }
    }
    if got_events != want_events {
        problems.push(format!(
            "events differ\n  want {}\n  got  {}",
            json!(want_events),
            json!(got_events)
        ));
    }
    let want_calls = t["calls"].as_array().cloned().unwrap_or_default();
    for (want, got) in want_calls.iter().zip(&calls) {
        let (want, got) = (sort_responses(want.clone()), sort_responses(got.clone()));
        if want != got {
            problems.push(format!("call differs\n  want {want}\n  got  {got}"));
        }
    }
    for c in &calls {
        if let Some(t) = c.pointer("/result/ok/transfer") {
            let file = t["filename"].as_str().unwrap_or_default();
            let last = progress.lock().ok().and_then(|p| p.get(file).copied());
            if last != t["bytes"].as_i64() {
                problems.push(format!(
                    "last progress of {file} is {last:?}, not {}",
                    t["bytes"]
                ));
            }
        }
    }
    if want_calls.len() != calls.len() {
        problems.push(format!("{} calls, want {}", calls.len(), want_calls.len()));
    }
    if normalize(&result) != normalize(&t["result"]) {
        problems.push(format!(
            "result differs\n  want {}\n  got  {result}",
            t["result"]
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn client_matches_csharp_transcripts() {
    let dir = format!("{}/tests/network", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    names.sort();
    assert!(names.len() >= 68, "only {} transcripts", names.len());
    let mut failures = Vec::new();
    for path in &names {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let t: Value = serde_json::from_str(&text).unwrap_or_default();
        if let Err(e) = replay(&t).await {
            failures.push(format!("{}: {e}", t["scenario"]));
        }
    }
    assert!(
        failures.is_empty(),
        "{}/{} transcripts differ:\n{}",
        failures.len(),
        names.len(),
        failures.join("\n\n")
    );
}
