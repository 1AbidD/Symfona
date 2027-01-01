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

//! Asks (ADR-034): what the client needs from C# code (the app's resolvers, streams, governors,
//! slot callbacks, search filters). An ask goes out as a note `{t: "ask", id, ask, args}`; C#
//! answers with `mb_client_answer(handle, id, [error kind, error message, value])`.

use super::Sink;
use crate::client::SoulseekClient;
use crate::client::responder::EnqueueError;
use crate::protocol::messages::UserInfo;
use crate::protocol::types::{BrowseResponse, Directory, SearchResponse};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use tokio::sync::oneshot;

type Pending = HashMap<u64, (u64, oneshot::Sender<Vec<u8>>)>;
type Waiting = Mutex<Pending>;

/// The asks C# has not answered yet, by id, with their client's handle.
fn waiting() -> &'static Waiting {
    static WAITING: OnceLock<Waiting> = OnceLock::new();
    WAITING.get_or_init(Mutex::default)
}

fn lock() -> std::sync::MutexGuard<'static, Pending> {
    waiting()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// What a C# answer failed with: the exception's type name and message.
#[derive(Debug)]
pub(super) struct AskError {
    pub kind: String,
    pub message: String,
}

impl AskError {
    fn gone() -> Self {
        Self {
            kind: "ObjectDisposedException".into(),
            message: "The client was disposed before C# answered".into(),
        }
    }
}

#[derive(Serialize)]
struct AskNote<'a, A> {
    t: &'static str,
    id: u64,
    ask: &'a str,
    args: A,
}

fn start<A: Serialize>(sink: Sink, ask: &str, args: A) -> oneshot::Receiver<Vec<u8>> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = oneshot::channel();
    lock().insert(id, (sink.handle, tx));
    sink.send(&AskNote {
        t: "ask",
        id,
        ask,
        args,
    });
    rx
}

fn decode<T: DeserializeOwned>(answer: Option<Vec<u8>>) -> Result<T, AskError> {
    let bytes = answer.ok_or_else(AskError::gone)?;
    let bad = |e: rmp_serde::decode::Error| AskError {
        kind: "MessagePackSerializationException".into(),
        message: format!("C# answered with something the client cannot read: {e}"),
    };
    let (kind, message, IgnoredAny): (Option<String>, Option<String>, IgnoredAny) =
        rmp_serde::from_slice(&bytes).map_err(bad)?;
    if let Some(kind) = kind {
        return Err(AskError {
            kind,
            message: message.unwrap_or_default(),
        });
    }
    let (IgnoredAny, IgnoredAny, value): (IgnoredAny, IgnoredAny, T) =
        rmp_serde::from_slice(&bytes).map_err(bad)?;
    Ok(value)
}

/// Asks and waits for the answer.
pub(super) async fn ask<T: DeserializeOwned, A: Serialize>(
    sink: Sink,
    ask: &str,
    args: A,
) -> Result<T, AskError> {
    decode(start(sink, ask, args).await.ok())
}

/// Asks something C# answers before the callback returns (a search filter, which the client
/// runs inline as C# does).
pub(super) fn ask_now<T: DeserializeOwned, A: Serialize>(
    sink: Sink,
    ask: &str,
    args: A,
) -> Result<T, AskError> {
    decode(start(sink, ask, args).try_recv().ok())
}

/// C#'s answer; false if no ask of this client waits for it.
pub(super) fn answer(handle: u64, id: u64, bytes: Vec<u8>) -> bool {
    let mut waiting = lock();
    match waiting.get(&id) {
        Some((h, _)) if *h == handle => waiting
            .remove(&id)
            .is_some_and(|(_, tx)| tx.send(bytes).is_ok()),
        _ => false,
    }
}

/// A freed client's asks end, as if C# had gone away.
pub(super) fn drop_asks(handle: u64) {
    lock().retain(|_, (h, _)| *h != handle);
}

/// Bytes as MessagePack bin (C#'s `byte[]`), not as an array of numbers.
#[derive(Debug, Default)]
pub(super) struct Bytes(pub Vec<u8>);

impl Serialize for Bytes {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bytes(&self.0)
    }
}

impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Bytes;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("bytes")
            }
            fn visit_bytes<E: serde::de::Error>(self, v: &[u8]) -> Result<Bytes, E> {
                Ok(Bytes(v.to_vec()))
            }
            fn visit_byte_buf<E: serde::de::Error>(self, v: Vec<u8>) -> Result<Bytes, E> {
                Ok(Bytes(v))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<Bytes, A::Error> {
                let mut v = Vec::new();
                while let Some(b) = a.next_element()? {
                    v.push(b);
                }
                Ok(Bytes(v))
            }
        }
        d.deserialize_bytes(V)
    }
}

/// `UserInfo` as C# answers it.
#[derive(Deserialize)]
struct UserInfoDto {
    description: Option<String>,
    upload_slots: i32,
    queue_length: i32,
    has_free_upload_slot: bool,
    picture: Option<Bytes>,
}

/// The app's resolvers (`SoulseekClientOptions` and `ReconfigureOptionsAsync`), asked of C#,
/// which keeps the ones in effect and answers with its defaults where the app set none.
pub(super) fn install_resolvers(client: &SoulseekClient, sink: Sink) {
    client.configure_resolvers(|r| {
        r.user_info = Arc::new(move |user, remote| {
            Box::pin(async move {
                let info: UserInfoDto = ask(sink, "user_info", (user, remote.to_string()))
                    .await
                    .map_err(|e| e.message)?;
                Ok(UserInfo {
                    description: info.description.unwrap_or_default(),
                    upload_slots: info.upload_slots,
                    queue_length: info.queue_length,
                    has_free_upload_slot: info.has_free_upload_slot,
                    picture: info.picture.map(|p| p.0),
                })
            })
        });
        r.browse = Arc::new(move |user, remote| {
            Box::pin(async move {
                ask::<BrowseResponse, _>(sink, "browse", (user, remote.to_string()))
                    .await
                    .map_err(|e| e.message)
            })
        });
        r.search = Some(Arc::new(move |user, token, query| {
            Box::pin(async move {
                ask::<Option<SearchResponse>, _>(
                    sink,
                    "search",
                    (user, token, query.terms, query.exclusions),
                )
                .await
                .map_err(|e| e.message)
            })
        }));
        r.directory_contents = Some(Arc::new(move |user, remote, token, directory| {
            Box::pin(async move {
                ask::<Option<Vec<Directory>>, _>(
                    sink,
                    "directory_contents",
                    (user, remote.to_string(), token, directory),
                )
                .await
                .map_err(|e| e.message)
            })
        }));
        r.enqueue_download = Arc::new(move |user, remote, file| {
            Box::pin(async move {
                ask::<(), _>(sink, "enqueue_download", (user, remote.to_string(), file))
                    .await
                    .map_err(|e| {
                        if e.kind == "DownloadEnqueueException" {
                            EnqueueError::Rejected(e.message)
                        } else {
                            EnqueueError::Failed(e.message)
                        }
                    })
            })
        });
        r.place_in_queue = Arc::new(move |user, remote, file| {
            Box::pin(async move {
                ask::<Option<i32>, _>(sink, "place_in_queue", (user, remote.to_string(), file))
                    .await
                    .map_err(|e| e.message)
            })
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_decode_to_values_or_errors() {
        let ok = rmp_serde::to_vec(&(None::<String>, None::<String>, Some(3))).unwrap_or_default();
        assert_eq!(decode::<Option<i32>>(Some(ok)).ok(), Some(Some(3)));
        let null = rmp_serde::to_vec(&(None::<String>, None::<String>, ())).unwrap_or_default();
        assert_eq!(decode::<Option<i32>>(Some(null)).ok(), Some(None));
        let failed =
            rmp_serde::to_vec(&(Some("DownloadEnqueueException"), Some("Not shared."), ()))
                .unwrap_or_default();
        let e = decode::<()>(Some(failed)).err();
        assert_eq!(
            e.map(|e| (e.kind, e.message)),
            Some(("DownloadEnqueueException".into(), "Not shared.".into()))
        );
        assert_eq!(
            decode::<()>(None).err().map(|e| e.kind),
            Some("ObjectDisposedException".into())
        );
    }

    #[test]
    fn bytes_cross_as_bin() {
        let packed = rmp_serde::to_vec(&Bytes(vec![1, 2, 3])).unwrap_or_default();
        assert_eq!(packed, [0xc4, 3, 1, 2, 3]);
        let back: Bytes = rmp_serde::from_slice(&packed).unwrap_or_default();
        assert_eq!(back.0, [1, 2, 3]);
    }
}
