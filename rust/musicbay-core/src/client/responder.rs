// <copyright file="responder.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added listener state and transfer lookup methods, Latin-1 encoding parameters, and
//     socket exception handling around the listener
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported the request half of PeerMessageHandler.cs, SearchResponder.cs and the
//     resolvers of SoulseekClientOptions.cs to Rust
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

//! Answers to what peers ask of us: user info, browse, search, folder contents, downloads and
//! their place in our queue. The answers come from the app's resolvers (ADR-020).
//! shortcut: no search response cache (the app sets none), so a search answer whose peer cannot be reached is dropped

use super::SoulseekClient;
use super::search::{SearchQuery, SearchScope};
use crate::protocol::messages::{self, UserInfo, peer_code};
use crate::protocol::server as sv;
use crate::protocol::types::{BrowseResponse, Directory, SearchResponse};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;

/// What a resolver returns; `Err` is the message of the exception it threw, which C# only logs.
pub type Answer<T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send>>;

/// `EnqueueDownload` refusing: `Rejected` is a `DownloadEnqueueException`, whose message goes
/// to the peer; `Failed` is any other exception, which the peer never sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnqueueError {
    Rejected(String),
    Failed(String),
}

pub type UserInfoResolver = Arc<dyn Fn(String, SocketAddr) -> Answer<UserInfo> + Send + Sync>;
pub type BrowseResolver = Arc<dyn Fn(String, SocketAddr) -> Answer<BrowseResponse> + Send + Sync>;
pub type SearchResolver =
    Arc<dyn Fn(String, i32, SearchQuery) -> Answer<Option<SearchResponse>> + Send + Sync>;
pub type DirectoryResolver =
    Arc<dyn Fn(String, SocketAddr, i32, String) -> Answer<Option<Vec<Directory>>> + Send + Sync>;
pub type EnqueueDownload = Arc<
    dyn Fn(
            String,
            SocketAddr,
            String,
        ) -> Pin<Box<dyn Future<Output = Result<(), EnqueueError>> + Send>>
        + Send
        + Sync,
>;
pub type PlaceInQueueResolver =
    Arc<dyn Fn(String, SocketAddr, String) -> Answer<Option<i32>> + Send + Sync>;

/// The resolvers of `SoulseekClientOptions`, with C#'s defaults: no search or folder answers,
/// an empty browse and user info, every download accepted, no place in queue.
#[derive(Clone)]
pub struct Resolvers {
    pub user_info: UserInfoResolver,
    pub browse: BrowseResolver,
    pub search: Option<SearchResolver>,
    pub directory_contents: Option<DirectoryResolver>,
    pub enqueue_download: EnqueueDownload,
    pub place_in_queue: PlaceInQueueResolver,
}

fn default_user_info() -> UserInfo {
    UserInfo {
        description: String::new(),
        upload_slots: 0,
        queue_length: 0,
        has_free_upload_slot: false,
        picture: None,
    }
}

impl Default for Resolvers {
    fn default() -> Self {
        Self {
            user_info: Arc::new(|_, _| Box::pin(async { Ok(default_user_info()) })),
            browse: Arc::new(|_, _| Box::pin(async { Ok(BrowseResponse::default()) })),
            search: None,
            directory_contents: None,
            enqueue_download: Arc::new(|_, _, _| Box::pin(async { Ok(()) })),
            place_in_queue: Arc::new(|_, _, _| Box::pin(async { Ok(None) })),
        }
    }
}

impl SoulseekClient {
    /// The part of `ReconfigureOptionsAsync` that swaps resolvers, as the app does when sharing
    /// is turned on or off.
    pub fn configure_resolvers(&self, change: impl FnOnce(&mut Resolvers)) {
        let mut resolvers = self
            .inner
            .resolvers
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut next = (**resolvers).clone();
        change(&mut next);
        *resolvers = Arc::new(next);
    }

    fn resolvers(&self) -> Arc<Resolvers> {
        self.inner
            .resolvers
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// `TrySendPlaceInQueueAsync`: our queue position, if the resolver knows one.
    async fn place_in_queue(
        &self,
        r: &Resolvers,
        username: &str,
        remote: SocketAddr,
        file: &str,
    ) -> Option<Vec<u8>> {
        let place = (r.place_in_queue)(username.to_owned(), remote, file.to_owned())
            .await
            .ok()??;
        messages::place_in_queue_response(file, place).ok()
    }

    /// `TryEnqueueDownloadAsync`: the reason to refuse, if any; only a `Rejected` reason
    /// reaches the peer.
    async fn enqueue(
        &self,
        r: &Resolvers,
        username: &str,
        remote: SocketAddr,
        file: &str,
    ) -> Option<String> {
        match (r.enqueue_download)(username.to_owned(), remote, file.to_owned()).await {
            Ok(()) => None,
            Err(EnqueueError::Rejected(message)) => Some(message),
            Err(EnqueueError::Failed(_)) => Some("Enqueue failed due to internal error".into()),
        }
    }

    /// The peer requests of `PeerMessageHandler.HandleMessageRead`. Returns the replies, in
    /// order; a request it does not handle gets none.
    pub(super) async fn answer_peer(
        &self,
        username: &str,
        remote: SocketAddr,
        code: i32,
        m: &[u8],
    ) -> Vec<Vec<u8>> {
        let r = self.resolvers();
        let user = username.to_owned();
        let mut replies = Vec::new();
        match code {
            peer_code::INFO_REQUEST => {
                // a failing resolver answers with the default
                let info = (r.user_info)(user, remote)
                    .await
                    .unwrap_or_else(|_| default_user_info());
                replies.extend(messages::user_info_response(&info).ok());
            }
            peer_code::BROWSE_REQUEST => {
                let browse = (r.browse)(user, remote).await.unwrap_or_default();
                replies.extend(messages::encode_browse_response(&browse).ok());
            }
            peer_code::SEARCH_REQUEST => {
                if let (Ok((token, query)), Some(search)) =
                    (messages::parse_peer_search_request(m), &r.search)
                    && let Ok(Some(response)) =
                        search(user, token, SearchQuery::from_text(&query)).await
                    && response.files.len() + response.locked_files.len() > 0
                {
                    replies.extend(messages::encode_search_response(&response).ok());
                }
            }
            peer_code::FOLDER_CONTENTS_REQUEST => {
                if let (Ok((token, directory)), Some(resolve)) = (
                    messages::parse_folder_contents_request(m),
                    &r.directory_contents,
                ) && let Ok(Some(directories)) =
                    resolve(user, remote, token, directory.clone()).await
                {
                    replies.extend(
                        messages::folder_contents_response(token, &directory, &directories).ok(),
                    );
                }
            }
            peer_code::QUEUE_DOWNLOAD => {
                if let Ok(file) = messages::parse_queue_download(m) {
                    match self.enqueue(&r, username, remote, &file).await {
                        Some(reason) => {
                            replies.extend(messages::upload_denied(&file, &reason).ok())
                        }
                        None => {
                            replies.extend(self.place_in_queue(&r, username, remote, &file).await)
                        }
                    }
                }
            }
            peer_code::PLACE_IN_QUEUE_REQUEST => {
                if let Ok(file) = messages::parse_place_in_queue_request(m) {
                    replies.extend(self.place_in_queue(&r, username, remote, &file).await);
                }
            }
            peer_code::TRANSFER_REQUEST => {
                match messages::parse_transfer_request(m) {
                    // the peer wants a file of ours
                    Ok((0, token, file, _)) => {
                        match self.enqueue(&r, username, remote, &file).await {
                            Some(reason) => {
                                replies.extend(
                                    messages::transfer_response_denied(token, &reason).ok(),
                                );
                                replies.extend(messages::upload_denied(&file, &reason).ok());
                            }
                            None => {
                                replies.extend(
                                    messages::transfer_response_denied(token, "Queued").ok(),
                                );
                                replies
                                    .extend(self.place_in_queue(&r, username, remote, &file).await);
                            }
                        }
                    }
                    _ => replies.extend(self.download_message(username, code, m)),
                }
            }
            _ => replies.extend(self.download_message(username, code, m)),
        }
        replies
    }

    /// The server's FileSearch: someone searched us or a room we are in. A search from our own
    /// name is answered only if we searched ourselves on purpose.
    pub(super) async fn answer_server_search(&self, request: sv::ServerSearchRequest) {
        let own = self.username();
        if own.as_deref() == Some(request.username.as_str()) {
            let own = own.unwrap_or_default().to_lowercase();
            let searched_ourselves = self.searches_by_token(request.token).is_some_and(|scope| {
                matches!(scope, SearchScope::User(users) if users.iter().any(|u| u.to_lowercase() == own))
            });
            if !searched_ourselves {
                return;
            }
        }
        self.respond_to_search(&request.username, request.token, &request.query)
            .await;
    }

    /// `SearchResponder.TryRespondAsync(username, token, query)`: resolve, then deliver over a
    /// peer connection, solicited with a fresh token if one must be opened.
    pub(super) async fn respond_to_search(&self, username: &str, token: i32, query: &str) {
        let r = self.resolvers();
        let Some(search) = &r.search else {
            return;
        };
        let Ok(Some(response)) =
            search(username.to_owned(), token, SearchQuery::from_text(query)).await
        else {
            return;
        };
        if response.files.is_empty() && response.locked_files.is_empty() {
            return;
        }
        let Ok(end_point) = self.get_user_end_point(username).await else {
            return;
        };
        let solicitation = self.next_token();
        let Ok(connection) = self
            .get_or_add_peer_with(username, end_point, solicitation)
            .await
        else {
            return;
        };
        if let Ok(bytes) = messages::encode_search_response(&response) {
            let _ = connection.write(&bytes).await;
        }
    }
}
