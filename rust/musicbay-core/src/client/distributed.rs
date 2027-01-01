// <copyright file="distributed.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported DistributedConnectionManager.cs and DistributedMessageHandler.cs to Rust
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

//! The distributed network: the parent that passes searches down to us, the children we pass
//! them on to, and the status the server places us in the tree by.
//! shortcut: no distributed events (ParentAdopted, ChildAdded and the rest) and no ping or child depth waits; the app uses none of them (ADR-023)

use super::connection::MessageConnection;
use super::{ClientError, SoulseekClient, state};
use crate::protocol::messages::{self, distributed as dm};
use crate::protocol::server as sv;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::sync::mpsc;

/// The server code of a wrapped distributed message.
const EMBEDDED_MESSAGE: i32 = 93;
/// `StatusDebounceTime`, `StatusAgeLimit` and `WatchdogTime`.
const STATUS_DEBOUNCE: Duration = Duration::from_secs(5);
const STATUS_AGE_LIMIT: Duration = Duration::from_secs(300);
const WATCHDOG: Duration = Duration::from_secs(900);

type OnMessage = Box<dyn Fn(Vec<u8>) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send>;

struct Parent {
    username: String,
    id: u64,
    _connection: Arc<MessageConnection>,
}

#[derive(Default)]
struct State {
    parent: Option<Parent>,
    parent_branch_level: i32,
    parent_branch_root: String,
    is_branch_root: bool,
    /// `ParentCandidateList`: what NetInfo offered, then the candidates that were not chosen.
    candidates: Vec<(String, SocketAddr)>,
    children: HashMap<String, (u64, Arc<MessageConnection>)>,
    last_status: Option<String>,
    last_status_time: Option<Instant>,
    /// `DeduplicationHash`: the last search, embedded or ping message from the parent.
    last_message: Option<Vec<u8>>,
    /// Bumped by each `UpdateStatusEventually`, so only the last one's debounce sends.
    debounce: u64,
    debounce_armed: bool,
}

/// `DistributedConnectionManager`'s state.
#[derive(Default)]
pub(super) struct Distributed {
    st: Mutex<State>,
    /// `ParentSyncRoot`: one parent search at a time.
    parent_search: tokio::sync::Mutex<()>,
    /// `StatusSyncRoot`.
    status: tokio::sync::Mutex<()>,
    next_id: Mutex<u64>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // INFALLIBLE: the locks guard field updates only, which cannot panic
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The 1-byte code of a distributed message.
fn code_of(m: &[u8]) -> Option<u8> {
    m.get(4).copied()
}

/// `EmbeddedMessage.FromByteArray`: a server message `93` holding a distributed code and its
/// body, unwrapped into the distributed message. Like C#, it reads a 4-byte code, so a
/// distributed message (1-byte code) never parses.
pub(super) fn unwrap_embedded(m: &[u8]) -> Option<(u8, Vec<u8>)> {
    let code = i32::from_le_bytes(m.get(4..8)?.try_into().ok()?);
    if code != EMBEDDED_MESSAGE {
        return None;
    }
    let distributed_code = *m.get(8)?;
    let body = m.get(9..)?;
    let length = i32::try_from(body.len() + 1).ok()?;
    let mut message = length.to_le_bytes().to_vec();
    message.push(distributed_code);
    message.extend_from_slice(body);
    Some((distributed_code, message))
}

impl SoulseekClient {
    fn dist(&self) -> std::sync::MutexGuard<'_, State> {
        lock(&self.inner.distributed.st)
    }

    fn dist_id(&self) -> u64 {
        let mut id = lock(&self.inner.distributed.next_id);
        *id += 1;
        *id
    }

    pub(super) fn logged_in_now(&self) -> bool {
        let s = self.state();
        s & state::CONNECTED != 0 && s & state::LOGGED_IN != 0
    }

    /// `BranchLevel`, `BranchRoot`, `HasParent` and `CanAcceptChildren`.
    fn branch(&self) -> (i32, String, bool, bool, usize) {
        let o = self.options();
        let own = self.username().unwrap_or_default();
        let d = self.dist();
        let has_parent = d.parent.is_some();
        let level = if has_parent {
            d.parent_branch_level + 1
        } else {
            0
        };
        let root = if has_parent {
            d.parent_branch_root.clone()
        } else {
            own
        };
        let children = d.children.len();
        let accept = o.enable_distributed_network
            && o.accept_distributed_children
            && (has_parent || d.is_branch_root)
            && i32::try_from(children).unwrap_or(i32::MAX) < o.distributed_child_limit;
        (level, root, has_parent, accept, children)
    }

    /// `GetBranchInformation`: what we tell a child, and our children when it changes.
    fn branch_information(&self) -> Vec<u8> {
        let (level, root, ..) = self.branch();
        [dm::branch_level(level), dm::branch_root(&root)]
            .into_iter()
            .flatten()
            .flatten()
            .collect()
    }

    /// `UpdateStatusAsync`: tells the server where we sit in the tree, only when that
    /// changed. Failures are only logged in C#.
    pub(super) async fn update_distributed_status(&self) {
        if !self.logged_in_now() {
            return;
        }
        let _one_at_a_time = self.inner.distributed.status.lock().await;
        let o = self.options();
        let (level, root, has_parent, accept, children) = self.branch();
        let have_no_parents = o.enable_distributed_network && !has_parent;
        let status = format!(
            "Requesting parent: {have_no_parents}, Branch level: {level}, Branch root: {root}, Number of children: {children}/{}, Accepting children: {accept}",
            o.distributed_child_limit
        );
        let changed = self
            .dist()
            .last_status
            .as_deref()
            .is_none_or(|l| !l.eq_ignore_ascii_case(&status));
        if !changed {
            return;
        }
        let payload = [
            sv::branch_level(level),
            sv::branch_root(&root),
            sv::accept_children(accept),
            sv::have_no_parents(have_no_parents),
        ]
        .into_iter()
        .collect::<Result<Vec<_>, _>>();
        if let Ok(parts) = payload
            && self.write_server(&parts.concat()).await.is_ok()
        {
            let mut d = self.dist();
            d.last_status = Some(status);
            d.last_status_time = Some(Instant::now());
        }
    }

    /// `UpdateStatusEventuallyAsync`: a status update 5 s after the last change, or at once if
    /// one is already waiting and the last went out over 5 minutes ago.
    fn update_status_eventually(&self) {
        let (overdue, generation) = {
            let mut d = self.dist();
            let overdue = d.debounce_armed
                && d.last_status_time
                    .is_none_or(|t| t.elapsed() >= STATUS_AGE_LIMIT);
            d.debounce += 1;
            d.debounce_armed = true;
            (overdue, d.debounce)
        };
        let me = self.clone();
        tokio::spawn(async move {
            if overdue {
                me.update_distributed_status().await;
            }
            tokio::time::sleep(STATUS_DEBOUNCE).await;
            let current = {
                let mut d = me.dist();
                let current = d.debounce == generation;
                if current {
                    d.debounce_armed = false;
                }
                current
            };
            if current {
                me.update_distributed_status().await;
            }
        });
    }

    /// The watchdog: every 15 minutes without a parent, ask the server again.
    pub(super) fn start_distributed_watchdog(&self) {
        let me = self.clone();
        let task = tokio::spawn(async move {
            loop {
                tokio::time::sleep(WATCHDOG).await;
                let orphan = {
                    let d = me.dist();
                    d.parent.is_none() && !d.is_branch_root
                };
                if me.options().enable_distributed_network && orphan && me.logged_in_now() {
                    me.update_distributed_status().await;
                }
            }
        });
        if let Some(old) = self.with_st(|s| s.watchdog.replace(task)) {
            old.abort();
        }
    }

    /// `RemoveAndDisposeAll` and `ResetStatus`: on disconnect and the server's reset.
    pub(super) fn reset_distributed(&self) {
        let mut d = self.dist();
        d.parent = None;
        d.parent_branch_level = 0;
        d.parent_branch_root.clear();
        d.children.clear();
        d.last_status = None;
        d.last_status_time = None;
        d.is_branch_root = false;
    }

    fn promote_to_branch_root(&self) {
        let mut d = self.dist();
        if !d.is_branch_root && d.parent.is_none() {
            d.is_branch_root = true;
        }
    }

    /// `BroadcastMessageAsync`: to every child; a child we cannot write to is dropped.
    async fn broadcast(&self, bytes: &[u8]) {
        let children: Vec<_> = self
            .dist()
            .children
            .iter()
            .map(|(name, (id, c))| (name.clone(), *id, c.clone()))
            .collect();
        for (name, id, child) in children {
            if child.write(bytes).await.is_err() {
                self.child_closed(&name, id);
            }
        }
    }

    // ---- parents ----

    /// `AddParentConnectionAsync`: connect to every candidate at once, wait for them all, and
    /// adopt the one nearest the root; the others are dropped.
    pub(super) async fn add_parent_connection(&self, candidates: Vec<(String, SocketAddr)>) {
        if !self.options().enable_distributed_network {
            return;
        }
        let s = self.state();
        if s & (state::DISCONNECTED | state::DISCONNECTING) != 0 {
            return;
        }
        let has_parent = {
            let mut d = self.dist();
            d.candidates = candidates.clone();
            d.parent.is_some()
        };
        if has_parent || candidates.is_empty() {
            self.update_distributed_status().await;
            return;
        }
        let Ok(_one_search) = self.inner.distributed.parent_search.try_lock() else {
            return;
        };
        // each candidate's solicitation token, in order, as C# takes them
        // C# starts the candidates in order, each asking the server for an indirect connection
        // as it starts, so the tokens and the requests go out in NetInfo's order
        let mut attempts = Vec::new();
        for (name, end_point) in &candidates {
            let token = self.next_token();
            let solicited = self.solicit(token);
            let asked = match sv::connect_to_peer(token, name, "D") {
                Ok(bytes) => self.write_server(&bytes).await.is_ok(),
                Err(_) => false,
            };
            let me = self.clone();
            let (name, end_point) = (name.clone(), *end_point);
            attempts.push(tokio::spawn(async move {
                me.parent_candidate(&name, end_point, token, solicited, asked)
                    .await
            }));
        }
        let mut connected = Vec::new();
        for attempt in attempts {
            if let Ok(Ok(candidate)) = attempt.await {
                connected.push(candidate);
            }
        }
        // the nearest the root wins; equal levels keep NetInfo's order
        connected.retain(|c: &Candidate| !*lock(&c.closed));
        connected.sort_by_key(|c| c.branch_level);
        let mut connected = connected.into_iter();
        if let Some(chosen) = connected.next() {
            *lock(&chosen.route) = None;
            {
                let mut d = self.dist();
                d.parent = Some(Parent {
                    username: chosen.username.clone(),
                    id: chosen.id,
                    _connection: chosen.connection,
                });
                d.parent_branch_level = chosen.branch_level;
                d.parent_branch_root = chosen.branch_root;
                d.is_branch_root = false;
                // the others are not selected; dropping them closes them
                d.candidates = connected.map(|c| (c.username, c.end_point)).collect();
            }
            self.update_distributed_status().await;
            let information = self.branch_information();
            self.broadcast(&information).await;
        }
        self.update_distributed_status().await;
    }

    /// `GetParentCandidateConnectionAsync`: a direct or indirect connection, then the
    /// candidate's branch level, root (unless it is a root) and a first search.
    async fn parent_candidate(
        &self,
        username: &str,
        end_point: SocketAddr,
        token: i32,
        solicited: tokio::sync::oneshot::Receiver<TcpStream>,
        asked: bool,
    ) -> Result<Candidate, ClientError> {
        let o = self.options();
        let id = self.dist_id();
        let (tx, mut rx) = mpsc::unbounded_channel();
        let route: Route = Arc::new(Mutex::new(Some(tx)));
        let closed = Arc::new(Mutex::new(false));
        let handlers = |route: Route, closed: Arc<Mutex<bool>>| {
            let me = self.clone();
            let user = username.to_owned();
            let on_message: OnMessage = Box::new(move |m: Vec<u8>| {
                let me = me.clone();
                let user = user.clone();
                let route = route.clone();
                Box::pin(async move {
                    let waiting = lock(&route).clone();
                    match waiting {
                        Some(tx) => drop(tx.send(m)),
                        None => me.parent_message(&user, id, m).await,
                    }
                })
            });
            let me = self.clone();
            let user = username.to_owned();
            let on_closed = move |_: ClientError| {
                *lock(&closed) = true;
                me.parent_closed(&user, id);
            };
            (on_message, on_closed)
        };
        let timeout = o.distributed_connect_timeout_ms;
        let idle = o.distributed_inactivity_timeout_ms;
        let (on_message, on_closed) = handlers(route.clone(), closed.clone());
        let direct =
            MessageConnection::connect(end_point, timeout, idle, |_| {}, on_message, on_closed);
        let indirect = async {
            if !asked {
                return None;
            }
            tokio::time::timeout(Duration::from_millis(timeout), solicited)
                .await
                .ok()?
                .ok()
        };
        tokio::pin!(direct, indirect);
        let (mut direct_failed, mut indirect_failed) = (false, false);
        let won = loop {
            tokio::select! {
                c = &mut direct, if !direct_failed => match c {
                    Ok(c) => break Some((c, true)),
                    Err(_) => direct_failed = true,
                },
                s = &mut indirect, if !indirect_failed => match s {
                    Some(stream) => {
                        let (on_message, on_closed) = handlers(route.clone(), closed.clone());
                        let c = MessageConnection::from_stream(stream, idle, |_| {}, on_message, on_closed);
                        break Some((c, false));
                    }
                    None => indirect_failed = true,
                },
            }
            if direct_failed && indirect_failed {
                break None;
            }
        };
        self.unsolicit(token);
        let Some((connection, is_direct)) = won else {
            return Err(ClientError::connection(format!(
                "Failed to establish a direct or indirect parent candidate connection to {username} ({end_point})"
            )));
        };
        // a direct connection introduces us; a pierced one already did
        if is_direct {
            let own = self.username().unwrap_or_default();
            let init = messages::peer_init(&own, "D", self.next_token())?;
            connection.write(&init).await?;
        }
        let failed = || {
            ClientError::connection(format!(
                "Failed to retrieve branch info from parent candidate connection to {username} ({end_point}); one or more required messages was not received. (id: {id})"
            ))
        };
        let deadline = tokio::time::Instant::now() + Duration::from_millis(o.message_timeout_ms);
        let (mut level, mut root, mut searched) = (None, None, false);
        // the branch level and a first search; and the root, unless the candidate is one (level 0)
        while !(searched && level.is_some_and(|l| l == 0 || root.is_some())) {
            let Ok(Some(m)) = tokio::time::timeout_at(deadline, rx.recv()).await else {
                return Err(failed());
            };
            match code_of(&m) {
                Some(dm::BRANCH_LEVEL) if level.is_none() => {
                    level = dm::parse_branch_level(&m).ok()
                }
                Some(dm::BRANCH_ROOT) if root.is_none() => root = dm::parse_branch_root(&m).ok(),
                Some(dm::SEARCH_REQUEST) => searched = true,
                Some(c) if i32::from(c) == EMBEDDED_MESSAGE => {
                    searched |= unwrap_embedded(&m).is_some_and(|(c, _)| c == dm::SEARCH_REQUEST);
                }
                _ => {}
            }
        }
        let branch_level = level.unwrap_or(0);
        Ok(Candidate {
            username: username.to_owned(),
            end_point,
            id,
            connection: Arc::new(connection),
            route,
            closed,
            branch_level,
            branch_root: if branch_level > 0 {
                root.unwrap_or_default()
            } else {
                username.to_owned()
            },
        })
    }

    /// `ParentConnection_Disconnected`: forget the parent and try the other candidates.
    fn parent_closed(&self, username: &str, id: u64) {
        let candidates = {
            let mut d = self.dist();
            if d.parent
                .as_ref()
                .is_none_or(|p| p.id != id || p.username != username)
            {
                return;
            }
            d.parent = None;
            d.parent_branch_level = 0;
            d.parent_branch_root.clear();
            d.candidates.clone()
        };
        let me = self.clone();
        tokio::spawn(async move { me.add_parent_connection(candidates).await });
    }

    /// `DistributedMessageHandler.HandleMessageRead`: what the parent sends.
    async fn parent_message(&self, username: &str, id: u64, m: Vec<u8>) {
        let Some(code) = code_of(&m) else {
            return;
        };
        let is_parent = self
            .dist()
            .parent
            .as_ref()
            .is_some_and(|p| p.id == id && p.username == username);
        let repeatable =
            matches!(code, dm::SEARCH_REQUEST | dm::PING) || i32::from(code) == EMBEDDED_MESSAGE;
        if repeatable && self.options().deduplicate_search_requests {
            let mut d = self.dist();
            if d.last_message.as_deref() == Some(m.as_slice()) {
                return;
            }
            d.last_message = Some(m.clone());
        }
        let own = self.username();
        match code {
            dm::SEARCH_REQUEST => {
                let Ok((user, token, query)) = dm::parse_search_request(&m) else {
                    return;
                };
                self.broadcast(&m).await;
                if own.as_deref() != Some(user.as_str()) {
                    self.spawn_search_answer(user, token, query);
                }
            }
            c if i32::from(c) == EMBEDDED_MESSAGE => {
                // only from clients that wrap by mistake; C#'s parse rejects it (see unwrap_embedded)
                if let Some((dm::SEARCH_REQUEST, inner)) = unwrap_embedded(&m)
                    && let Ok((user, token, query)) = dm::parse_search_request(&inner)
                {
                    self.broadcast(&inner).await;
                    if own.as_deref() != Some(user.as_str()) {
                        self.spawn_search_answer(user, token, query);
                    }
                }
            }
            dm::BRANCH_LEVEL if is_parent => {
                if let Ok(level) = dm::parse_branch_level(&m) {
                    self.dist().parent_branch_level = level;
                    self.update_status_eventually();
                }
            }
            dm::BRANCH_ROOT if is_parent => {
                if let Ok(root) = dm::parse_branch_root(&m) {
                    self.dist().parent_branch_root = root;
                    self.update_status_eventually();
                }
            }
            _ => {}
        }
    }

    fn spawn_search_answer(&self, username: String, token: i32, query: String) {
        let me = self.clone();
        tokio::spawn(async move { me.respond_to_search(&username, token, &query).await });
    }

    /// `HandleEmbeddedMessage`: a search from the server, which makes us a branch root.
    pub(super) async fn embedded_message(&self, m: &[u8]) {
        let Some((dm::SEARCH_REQUEST, inner)) = unwrap_embedded(m) else {
            return;
        };
        self.promote_to_branch_root();
        let Ok((user, token, query)) = dm::parse_search_request(&inner) else {
            return;
        };
        // always pass on only the unwrapped message
        self.broadcast(&inner).await;
        self.spawn_search_answer(user, token, query);
    }

    // ---- children ----

    fn child_handlers(
        &self,
        username: &str,
        id: u64,
    ) -> (OnMessage, impl FnOnce(ClientError) + Send + 'static) {
        let me = self.clone();
        let user = username.to_owned();
        let on_message: OnMessage = Box::new(move |m: Vec<u8>| {
            let me = me.clone();
            let user = user.clone();
            Box::pin(async move { me.child_message(&user, id, &m).await })
        });
        let me = self.clone();
        let user = username.to_owned();
        (on_message, move |_| me.child_closed(&user, id))
    }

    /// `HandleChildMessageRead`: a child's ping gets a pong with a fresh token.
    async fn child_message(&self, username: &str, id: u64, m: &[u8]) {
        if code_of(m) != Some(dm::PING) {
            return;
        }
        let child = self
            .dist()
            .children
            .get(username)
            .filter(|(i, _)| *i == id)
            .map(|(_, c)| c.clone());
        if let (Some(child), Ok(pong)) = (child, dm::ping_response(self.next_token())) {
            let _ = child.write(&pong).await;
        }
    }

    fn child_closed(&self, username: &str, id: u64) {
        let removed = {
            let mut d = self.dist();
            let current = d.children.get(username).is_some_and(|(i, _)| *i == id);
            if current {
                d.children.remove(username);
            }
            current
        };
        if removed {
            self.update_status_eventually();
        }
    }

    fn accepts_children(&self) -> bool {
        self.branch().3
    }

    /// Keeps a child connection that has had its branch information.
    fn add_child(&self, username: &str, id: u64, connection: MessageConnection) {
        self.dist()
            .children
            .insert(username.to_owned(), (id, Arc::new(connection)));
        self.update_status_eventually();
    }

    /// `AddOrUpdateChildConnectionAsync`: a child connected to our listener; it replaces one of
    /// the same name.
    pub(super) async fn incoming_child(&self, username: &str, stream: TcpStream) {
        if !self.accepts_children() {
            drop(stream);
            self.update_distributed_status().await;
            return;
        }
        let id = self.dist_id();
        let (on_message, on_closed) = self.child_handlers(username, id);
        let idle = self.options().distributed_inactivity_timeout_ms;
        let connection =
            MessageConnection::from_stream(stream, idle, |_| {}, on_message, on_closed);
        if connection.write(&self.branch_information()).await.is_ok() {
            self.add_child(username, id, connection);
        }
    }

    /// `GetOrAddChildConnectionAsync`: the server says a child wants us to connect to it.
    pub(super) async fn connect_to_child(&self, r: sv::ConnectToPeerResponse) {
        if !self.accepts_children() {
            self.update_distributed_status().await;
            return;
        }
        if self.dist().children.contains_key(&r.username) {
            return;
        }
        let Ok(port) = u16::try_from(r.port) else {
            return;
        };
        let id = self.dist_id();
        let (on_message, on_closed) = self.child_handlers(&r.username, id);
        let o = self.options();
        let end_point = SocketAddr::from((r.ip_address, port));
        let connected = async {
            let c = MessageConnection::connect(
                end_point,
                o.distributed_connect_timeout_ms,
                o.distributed_inactivity_timeout_ms,
                |_| {},
                on_message,
                on_closed,
            )
            .await?;
            c.write(&messages::pierce_firewall(r.token)?).await?;
            c.write(&self.branch_information()).await?;
            Ok::<_, ClientError>(c)
        }
        .await;
        if let Ok(c) = connected {
            self.add_child(&r.username, id, c);
        }
    }
}

type Route = Arc<Mutex<Option<mpsc::UnboundedSender<Vec<u8>>>>>;

/// A parent candidate that answered with its branch.
struct Candidate {
    username: String,
    end_point: SocketAddr,
    id: u64,
    connection: Arc<MessageConnection>,
    /// Where its messages go until it is adopted; `None` hands them to the parent handler.
    route: Route,
    closed: Arc<Mutex<bool>>,
    branch_level: i32,
    branch_root: String,
}

#[cfg(test)]
mod tests {
    use super::unwrap_embedded;

    #[test]
    fn embedded_messages_unwrap_like_csharp() {
        // server code 93, distributed code 3, then the body
        let wrapped = [7, 0, 0, 0, 93, 0, 0, 0, 3, 1, 2];
        assert_eq!(
            unwrap_embedded(&wrapped),
            Some((3, vec![3, 0, 0, 0, 3, 1, 2]))
        );
        // a distributed message (1-byte code) does not parse
        assert_eq!(unwrap_embedded(&[4, 0, 0, 0, 93, 3, 1, 2]), None);
    }
}
