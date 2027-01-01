// <copyright file="search.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added listener state and transfer lookup methods, Latin-1 encoding parameters, and
//     socket exception handling around the listener
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported SearchQuery.cs, SearchScope.cs, SearchOptions.cs, SearchInternal.cs and the
//     search methods of SoulseekClient.cs to Rust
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

//! Searches: the request to the server, the responses peers send back, and the options that
//! end a search (timeout, response and file limits) or drop responses (filters).
//! shortcut: no `SearchStateChanged`, `SearchResponseReceived` or `FileFilter`; the app uses only the per-search response callback and response filter (ADR-023)

use super::{ClientError, SoulseekClient};
use crate::dotnet::{culture_starts_with, utf16_len};
use crate::protocol::server as sv;
use crate::protocol::types::SearchResponse;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Notify;
use tokio::time::Instant;

/// `SearchStates` flags.
pub mod search_state {
    pub const NONE: u32 = 0;
    pub const REQUESTED: u32 = 1;
    pub const IN_PROGRESS: u32 = 2;
    pub const COMPLETED: u32 = 4;
    pub const CANCELLED: u32 = 8;
    pub const TIMED_OUT: u32 = 16;
    pub const RESPONSE_LIMIT_REACHED: u32 = 32;
    pub const FILE_LIMIT_REACHED: u32 = 64;
    pub const ERRORED: u32 = 128;
    pub const QUEUED: u32 = 256;
}
use search_state as ss;

/// `SearchQuery`: terms, and the words to exclude.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchQuery {
    pub terms: Vec<String>,
    pub exclusions: Vec<String>,
}

impl SearchQuery {
    /// `SearchQuery.FromText`: words split on single spaces (so empty words stay), and a word
    /// that starts with `-` and is longer than that is an exclusion.
    pub fn from_text(text: &str) -> Self {
        let tokens: Vec<&str> = text.split(' ').collect();
        let excluded: Vec<&str> = tokens
            .iter()
            .copied()
            .filter(|t| culture_starts_with(t, "-") && utf16_len(t) > 1)
            .collect();
        let mut exclusions: Vec<String> = Vec::new();
        for e in &excluded {
            let e = e.trim_start_matches('-').to_owned();
            if !exclusions.contains(&e) {
                exclusions.push(e);
            }
        }
        let terms = tokens
            .iter()
            .filter(|t| !excluded.contains(t))
            .map(|t| (*t).to_owned())
            .collect();
        Self { terms, exclusions }
    }

    /// `SearchText`: the terms, then each exclusion with its `-`.
    pub fn search_text(&self) -> String {
        let mut text = self.terms.join(" ");
        if !self.exclusions.is_empty() {
            text.push(' ');
            let excluded: Vec<String> = self.exclusions.iter().map(|e| format!("-{e}")).collect();
            text.push_str(&excluded.join(" "));
        }
        text
    }
}

/// `SearchScope`: who is searched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchScope {
    Network,
    User(Vec<String>),
    Room(String),
    Wishlist,
}

impl SearchScope {
    /// `new SearchScope(type, subjects)` with its checks; `kind` is `SearchScopeType`
    /// (0 network, 1 user, 2 room, 3 wishlist).
    pub fn new(kind: i32, subjects: &[String]) -> Result<Self, ClientError> {
        let bad = |m: String| {
            ClientError::new("ArgumentException", format!("{m} (Parameter 'subjects')"))
        };
        match kind {
            0 | 3 if !subjects.is_empty() => Err(bad(format!(
                "The {} search scope can not be used with subjects",
                if kind == 0 { "Network" } else { "Wishlist" }
            ))),
            0 => Ok(Self::Network),
            3 => Ok(Self::Wishlist),
            2 if subjects.len() != 1 || subjects[0].is_empty() => Err(bad(
                "The Room search scope requires a single, non null and non empty subject".into(),
            )),
            2 => Ok(Self::Room(subjects[0].clone())),
            1 if subjects.is_empty() => Err(bad(
                "The User search scope requires at least one subject".into(),
            )),
            1 if subjects.iter().any(String::is_empty) => Err(bad(
                "One or more of the supplied User scope subjects is null or empty".into(),
            )),
            1 => Ok(Self::User(subjects.to_vec())),
            other => Err(bad(format!("Unknown search scope type {other}"))),
        }
    }
}

/// A snapshot of a search (`Search`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    pub token: i32,
    pub state: u32,
    pub response_count: i32,
    pub file_count: i32,
    pub locked_file_count: i32,
    pub query: SearchQuery,
    pub scope: SearchScope,
}

type ResponseFilter = Box<dyn Fn(&SearchResponse) -> bool + Send + Sync>;
type ResponseCallback = Box<dyn Fn(&Search, &SearchResponse) + Send + Sync>;

/// `SearchOptions`, with the same defaults.
pub struct SearchOptions {
    pub search_timeout_ms: u64,
    pub response_limit: i32,
    pub filter_responses: bool,
    pub minimum_response_file_count: i32,
    pub maximum_peer_queue_length: i32,
    pub minimum_peer_upload_speed: i32,
    pub file_limit: i32,
    pub remove_single_character_search_terms: bool,
    pub response_filter: Option<ResponseFilter>,
    pub response_received: Option<ResponseCallback>,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            search_timeout_ms: 15000,
            response_limit: 250,
            filter_responses: true,
            minimum_response_file_count: 1,
            maximum_peer_queue_length: i32::MAX,
            minimum_peer_upload_speed: 0,
            file_limit: 25000,
            remove_single_character_search_terms: true,
            response_filter: None,
            response_received: None,
        }
    }
}

/// `SearchInternal`: a search in progress.
pub(super) struct ActiveSearch {
    snapshot: Mutex<Search>,
    options: SearchOptions,
    responses: Mutex<Vec<SearchResponse>>,
    /// When the inactivity timeout started over: the request, then each accepted response.
    last_activity: Mutex<Instant>,
    done: Notify,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // INFALLIBLE: the locks guard field updates and the caller's callbacks, which C# also runs inline
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl ActiveSearch {
    fn set_state(&self, s: u32) {
        lock(&self.snapshot).state = s;
    }

    fn complete(&self, s: u32) {
        self.set_state(ss::COMPLETED | s);
        self.done.notify_one();
    }

    /// `TryAddResponse`: drops responses that miss the options, counts the rest, and ends the
    /// search at a limit.
    pub(super) fn try_add(&self, response: SearchResponse) {
        let o = &self.options;
        let mut snap = lock(&self.snapshot);
        if snap.state & ss::IN_PROGRESS == 0 {
            return;
        }
        let file_count = |r: &SearchResponse| {
            i32::try_from(r.files.len() + r.locked_files.len()).unwrap_or(i32::MAX)
        };
        if o.filter_responses
            && (file_count(&response) < o.minimum_response_file_count
                || response.upload_speed < o.minimum_peer_upload_speed
                || response.queue_length >= o.maximum_peer_queue_length)
        {
            return;
        }
        if o.filter_responses && !o.response_filter.as_ref().is_none_or(|f| f(&response)) {
            return;
        }
        let count = |v: &[_]| i32::try_from(v.len()).unwrap_or(i32::MAX);
        snap.response_count += 1;
        snap.file_count += count(&response.files);
        snap.locked_file_count += count(&response.locked_files);
        if let Some(callback) = &o.response_received {
            callback(&snap, &response);
        }
        *lock(&self.last_activity) = Instant::now();
        let (responses, files) = (snap.response_count, snap.file_count);
        drop(snap);
        lock(&self.responses).push(response);
        if responses >= o.response_limit {
            self.complete(ss::RESPONSE_LIMIT_REACHED);
        } else if files >= o.file_limit {
            self.complete(ss::FILE_LIMIT_REACHED);
        }
    }

    /// `WaitForCompletion`, with the inactivity timer that ends it as timed out.
    async fn wait(
        &self,
        cancel: &mut (impl Future<Output = ()> + Unpin),
    ) -> Result<(), ClientError> {
        let timeout = Duration::from_millis(self.options.search_timeout_ms);
        loop {
            if lock(&self.snapshot).state & ss::COMPLETED != 0 {
                return Ok(());
            }
            let deadline = *lock(&self.last_activity) + timeout;
            tokio::select! {
                () = self.done.notified() => {}
                () = tokio::time::sleep_until(deadline) => {
                    if Instant::now() >= *lock(&self.last_activity) + timeout {
                        self.complete(ss::TIMED_OUT);
                    }
                }
                () = &mut *cancel => {
                    return Err(ClientError::cancelled("Operation cancelled"));
                }
            }
        }
    }
}

/// The searches in progress, by token.
pub(super) type Searches = Mutex<HashMap<i32, Arc<ActiveSearch>>>;

impl SoulseekClient {
    /// The scope of the search with `token`, if one is running.
    pub(super) fn searches_by_token(&self, token: i32) -> Option<SearchScope> {
        let search = lock(&self.inner.searches).get(&token).cloned()?;
        Some(lock(&search.snapshot).scope.clone())
    }

    /// A search response from a peer goes to its search, if that is still running.
    pub(super) fn search_response(&self, response: SearchResponse) {
        let search = lock(&self.inner.searches).get(&response.token).cloned();
        if let Some(search) = search {
            search.try_add(response);
        }
    }

    /// `SearchAsync(query, scope, token: null, options, cancellationToken)`: runs until the
    /// search times out, reaches a limit, or `cancel` finishes. Returns the final snapshot and
    /// every accepted response, in the order they arrived.
    pub async fn search(
        &self,
        query: SearchQuery,
        scope: SearchScope,
        options: SearchOptions,
        cancel: impl Future<Output = ()>,
    ) -> Result<(Search, Vec<SearchResponse>), ClientError> {
        let argument =
            |m: &str| ClientError::new("ArgumentException", format!("{m} (Parameter 'query')"));
        if query.search_text().chars().all(char::is_whitespace) {
            return Err(argument(
                "Search text must not be a null or empty string, or one consisting only of whitespace",
            ));
        }
        if query.terms.is_empty() {
            return Err(argument(
                "Search query must contain at least one non-exclusion term",
            ));
        }
        self.logged_in("perform a search")?;
        let token = self.next_token();
        let query = if options.remove_single_character_search_terms {
            SearchQuery {
                terms: query
                    .terms
                    .into_iter()
                    .filter(|t| utf16_len(t) > 1)
                    .collect(),
                exclusions: query.exclusions,
            }
        } else {
            query
        };
        if query.terms.is_empty() {
            return Err(argument(
                "Search query must contain at least one non-exclusion term with length greater than 1",
            ));
        }
        let text = query.search_text();
        let search = Arc::new(ActiveSearch {
            snapshot: Mutex::new(Search {
                token,
                state: ss::NONE,
                response_count: 0,
                file_count: 0,
                locked_file_count: 0,
                query,
                scope: scope.clone(),
            }),
            options,
            responses: Mutex::default(),
            last_activity: Mutex::new(Instant::now()),
            done: Notify::new(),
        });
        lock(&self.inner.searches).insert(token, search.clone());
        let result = self.run_search(&search, &scope, &text, token, cancel).await;
        lock(&self.inner.searches).remove(&token);
        result?;
        let snapshot = lock(&search.snapshot).clone();
        let responses = std::mem::take(&mut *lock(&search.responses));
        Ok((snapshot, responses))
    }

    async fn run_search(
        &self,
        search: &ActiveSearch,
        scope: &SearchScope,
        text: &str,
        token: i32,
        cancel: impl Future<Output = ()>,
    ) -> Result<(), ClientError> {
        let mut cancel = std::pin::pin!(cancel);
        search.set_state(ss::REQUESTED);
        search.set_state(ss::QUEUED);
        let outcome = async {
            // at most `maximum_concurrent_searches` at once, as C# guards the server
            let _slot = tokio::select! {
                slot = self.inner.search_slots.acquire() => {
                    slot.map_err(|_| ClientError::cancelled("The operation was canceled."))?
                }
                () = &mut cancel => return Err(ClientError::cancelled("The operation was canceled.")),
            };
            let message = match scope {
                SearchScope::Room(room) => sv::room_search(room, text, token)?,
                SearchScope::User(users) => users
                    .iter()
                    .map(|u| sv::user_search(u, text, token))
                    .collect::<Result<Vec<_>, _>>()?
                    .concat(),
                SearchScope::Wishlist => sv::wishlist_search(text, token)?,
                SearchScope::Network => sv::search(text, token)?,
            };
            self.write_server(&message).await?;
            search.set_state(ss::IN_PROGRESS);
            *lock(&search.last_activity) = Instant::now();
            search.wait(&mut cancel).await?;
            let s = lock(&search.snapshot).state;
            search.set_state(ss::COMPLETED | s);
            Ok(())
        }
        .await;
        match outcome {
            Ok(()) => Ok(()),
            Err(e) if e.kind == "OperationCanceledException" => {
                search.complete(ss::CANCELLED);
                Err(e)
            }
            Err(e) if e.kind == "TimeoutException" => {
                search.complete(ss::ERRORED);
                Err(e)
            }
            Err(e) => {
                search.complete(ss::ERRORED);
                Err(ClientError::soulseek(format!(
                    "Failed to search for {text} ({token}): {}",
                    e.message
                )))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_split_like_csharp() {
        let q = SearchQuery::from_text("my song x -live -live --x -");
        assert_eq!(q.terms, ["my", "song", "x", "-"]);
        assert_eq!(q.exclusions, ["live", "x"]);
        assert_eq!(q.search_text(), "my song x - -live -x");
        assert_eq!(SearchQuery::from_text("a  b").terms, ["a", "", "b"]);
    }

    #[test]
    fn scopes_check_their_subjects() {
        assert_eq!(SearchScope::new(0, &[]), Ok(SearchScope::Network));
        assert!(SearchScope::new(2, &[String::new()]).is_err());
        assert!(SearchScope::new(1, &["a".into(), String::new()]).is_err());
    }
}
