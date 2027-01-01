// <copyright file="mod.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added listener state and transfer lookup methods, Latin-1 encoding parameters, and
//     socket exception handling around the listener
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported the connect, login and disconnect parts of SoulseekClient.cs to Rust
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

//! The Soulseek client (wave 3): connecting, logging in, the configuration messages after
//! login, disconnecting, and the messages the server sends on its own (`server_handler`), with
//! the same states and events as Soulseek.NET's `SoulseekClient`.

pub mod connection;
pub mod distributed;
pub mod peers;
pub mod requests;
pub mod responder;
pub mod search;
pub mod server_handler;
pub mod transfers;
pub mod waiter;

use crate::protocol::{messages, server};
use connection::MessageConnection;
pub use server_handler::{ServerEvent, ServerInfo};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use waiter::Waiter;

/// `SoulseekClientStates` flags.
pub mod state {
    pub const DISCONNECTED: u32 = 1;
    pub const CONNECTED: u32 = 2;
    pub const LOGGED_IN: u32 = 4;
    pub const CONNECTING: u32 = 8;
    pub const LOGGING_IN: u32 = 16;
    pub const DISCONNECTING: u32 = 32;
}

/// The C# exception a failure stands for (`kind`), and its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientError {
    pub kind: &'static str,
    pub message: String,
}

impl ClientError {
    pub fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
    pub fn timeout(m: impl Into<String>) -> Self {
        Self::new("TimeoutException", m)
    }
    pub fn cancelled(m: impl Into<String>) -> Self {
        Self::new("OperationCanceledException", m)
    }
    pub fn connection(m: impl Into<String>) -> Self {
        Self::new("ConnectionException", m)
    }
    pub fn io(m: impl Into<String>) -> Self {
        Self::new("IOException", m)
    }
    pub fn login_rejected(m: impl Into<String>) -> Self {
        Self::new("LoginRejectedException", m)
    }
    pub fn soulseek(m: impl Into<String>) -> Self {
        Self::new("SoulseekClientException", m)
    }
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}

impl std::error::Error for ClientError {}

impl From<crate::protocol::ProtocolError> for ClientError {
    fn from(e: crate::protocol::ProtocolError) -> Self {
        Self::new(e.kind(), e.to_string())
    }
}

/// The events of `ISoulseekClient` this unit raises. `error` is the C# exception type, if any.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    StateChanged {
        previous: u32,
        state: u32,
        message: Option<String>,
        error: Option<&'static str>,
    },
    Connected,
    LoggedIn,
    Disconnected {
        message: String,
        error: Option<&'static str>,
    },
    /// The events server messages raise (`server_handler`), `ServerInfoReceived` included.
    Server(ServerEvent),
    TransferStateChanged {
        previous: u32,
        transfer: transfers::Transfer,
    },
    TransferProgressUpdated {
        previous_bytes: i64,
        transfer: transfers::Transfer,
    },
}

/// A patch field: `Some` replaces the value.
fn set<T>(field: &mut T, value: Option<T>) {
    if let Some(v) = value {
        *field = v;
    }
}

/// `SoulseekClientOptionsPatch`: what `reconfigure_options` changes; `None` keeps the value.
/// The resolvers change through `configure_resolvers`.
#[derive(Debug, Clone, Default)]
pub struct OptionsPatch {
    pub enable_listener: Option<bool>,
    pub listen_ip: Option<std::net::Ipv4Addr>,
    pub listen_port: Option<i32>,
    pub enable_distributed_network: Option<bool>,
    pub accept_distributed_children: Option<bool>,
    pub distributed_child_limit: Option<i32>,
    pub accept_private_room_invitations: Option<bool>,
    pub deduplicate_search_requests: Option<bool>,
    pub auto_acknowledge_private_messages: Option<bool>,
    pub auto_acknowledge_privilege_notifications: Option<bool>,
    pub distributed_connect_timeout_ms: Option<u64>,
    pub distributed_inactivity_timeout_ms: Option<u64>,
}

/// `SoulseekClientOptions`, the parts this unit uses, with the same defaults.
#[derive(Debug, Clone)]
pub struct ClientOptions {
    pub enable_listener: bool,
    /// `ListenIPAddress`: all interfaces unless set.
    pub listen_ip: std::net::Ipv4Addr,
    pub listen_port: i32,
    pub message_timeout_ms: u64,
    pub connect_timeout_ms: u64,
    pub accept_private_room_invitations: bool,
    pub enable_distributed_network: bool,
    pub accept_distributed_children: bool,
    pub distributed_child_limit: i32,
    pub auto_acknowledge_private_messages: bool,
    pub auto_acknowledge_privilege_notifications: bool,
    /// `PeerConnectionOptions.ConnectTimeout`, for each side of the direct-or-indirect race.
    pub peer_connect_timeout_ms: u64,
    /// `PeerConnectionOptions.InactivityTimeout`; 0 for none.
    pub peer_inactivity_timeout_ms: u64,
    pub starting_token: i32,
    /// `MaximumConcurrentSearches`.
    pub maximum_concurrent_searches: usize,
    /// What the app's `ServerConnectionOptions(configureSocket: ConfigureTcpKeepAlive)` sets on
    /// the server connection; none by default, as in C#.
    pub server_keepalive: Option<connection::Keepalive>,
    /// `MaximumConcurrentDownloads`: no limit unless set.
    pub maximum_concurrent_downloads: usize,
    /// `MaximumConcurrentUploads`.
    pub maximum_concurrent_uploads: usize,
    /// `DeduplicateSearchRequests`: drop a parent's message that repeats the one before.
    pub deduplicate_search_requests: bool,
    /// `DistributedConnectionOptions.ConnectTimeout` and `InactivityTimeout`.
    pub distributed_connect_timeout_ms: u64,
    pub distributed_inactivity_timeout_ms: u64,
    /// `TransferConnectionOptions.ConnectTimeout` and `InactivityTimeout`.
    pub transfer_connect_timeout_ms: u64,
    pub transfer_inactivity_timeout_ms: u64,
}

impl Default for ClientOptions {
    fn default() -> Self {
        Self {
            enable_listener: true,
            listen_ip: std::net::Ipv4Addr::UNSPECIFIED,
            listen_port: 50000,
            message_timeout_ms: 5000,
            connect_timeout_ms: 10000,
            accept_private_room_invitations: false,
            enable_distributed_network: true,
            accept_distributed_children: true,
            distributed_child_limit: 25,
            auto_acknowledge_private_messages: true,
            auto_acknowledge_privilege_notifications: true,
            peer_connect_timeout_ms: 10000,
            peer_inactivity_timeout_ms: 15000,
            starting_token: 0,
            maximum_concurrent_searches: 2,
            server_keepalive: None,
            maximum_concurrent_downloads: usize::MAX,
            maximum_concurrent_uploads: 10,
            deduplicate_search_requests: true,
            distributed_connect_timeout_ms: 10000,
            distributed_inactivity_timeout_ms: 15000,
            transfer_connect_timeout_ms: 10000,
            transfer_inactivity_timeout_ms: 15000,
        }
    }
}

#[derive(Default)]
struct St {
    state: u32,
    username: Option<String>,
    ip_end_point: Option<SocketAddr>,
    server: Option<Arc<MessageConnection>>,
    /// Bumped per server connection, so a closed connection's late report is ignored.
    generation: u64,
    /// The distributed network's watchdog, started at the first login.
    watchdog: Option<tokio::task::JoinHandle<()>>,
    /// Kept across connections, as in C#.
    server_info: ServerInfo,
    /// The next `GetNextToken` value.
    token: i32,
    listener: Option<tokio::task::JoinHandle<()>>,
}

struct Inner {
    minor_version: i32,
    /// Changed only by `reconfigure_options`.
    options: std::sync::RwLock<ClientOptions>,
    events: Box<dyn Fn(Event) + Send + Sync>,
    st: Mutex<St>,
    /// `StateSyncRoot`: one connect at a time.
    connect_lock: tokio::sync::Mutex<()>,
    waiter: Waiter,
    peers: peers::Peers,
    searches: search::Searches,
    search_slots: tokio::sync::Semaphore,
    downloads: transfers::Downloads,
    download_slots: tokio::sync::Semaphore,
    uploads: transfers::Uploads,
    upload_slots: tokio::sync::Semaphore,
    resolvers: std::sync::RwLock<Arc<responder::Resolvers>>,
    distributed: distributed::Distributed,
}

/// A Soulseek client. Cheap to clone; clones share one connection.
#[derive(Clone)]
pub struct SoulseekClient {
    inner: Arc<Inner>,
}

const LOGIN_WAIT: &str = "Login";

impl SoulseekClient {
    /// `minor_version` is the client identifier, which must stay unique to MusicBay (LICENSE,
    /// Additional Terms 5). Events are raised on the thread that causes them.
    pub fn new(
        minor_version: i32,
        options: ClientOptions,
        events: impl Fn(Event) + Send + Sync + 'static,
    ) -> Self {
        let st = St {
            state: state::DISCONNECTED,
            token: options.starting_token,
            ..St::default()
        };
        // C#'s options refuse fewer than one; this client takes it as one
        let search_slots = options.maximum_concurrent_searches.max(1);
        let upload_slots = options
            .maximum_concurrent_uploads
            .clamp(1, tokio::sync::Semaphore::MAX_PERMITS);
        let download_slots = options
            .maximum_concurrent_downloads
            .clamp(1, tokio::sync::Semaphore::MAX_PERMITS);
        Self {
            inner: Arc::new(Inner {
                minor_version,
                options: std::sync::RwLock::new(options),
                events: Box::new(events),
                st: Mutex::new(st),
                connect_lock: tokio::sync::Mutex::new(()),
                waiter: Waiter::default(),
                peers: peers::Peers::default(),
                searches: search::Searches::default(),
                search_slots: tokio::sync::Semaphore::new(search_slots),
                downloads: transfers::Downloads::default(),
                uploads: transfers::Uploads::default(),
                upload_slots: tokio::sync::Semaphore::new(upload_slots),
                resolvers: std::sync::RwLock::default(),
                distributed: distributed::Distributed::default(),
                download_slots: tokio::sync::Semaphore::new(download_slots),
            }),
        }
    }

    /// `GetListeningState`: whether the listener is running.
    pub fn is_listening(&self) -> bool {
        self.with_st(|s| s.listener.is_some())
    }

    /// The options now in effect.
    pub fn options(&self) -> ClientOptions {
        self.inner
            .options
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub fn state(&self) -> u32 {
        self.with_st(|s| s.state)
    }

    pub fn username(&self) -> Option<String> {
        self.with_st(|s| s.username.clone())
    }

    fn with_st<R>(&self, f: impl FnOnce(&mut St) -> R) -> R {
        // INFALLIBLE: the lock is only held for field reads and writes, which cannot panic
        let mut st = self
            .inner
            .st
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&mut st)
    }

    fn emit(&self, e: Event) {
        (self.inner.events)(e);
    }

    fn change_state(&self, new: u32, message: Option<String>, error: Option<&'static str>) {
        let previous = self.with_st(|s| std::mem::replace(&mut s.state, new));
        self.emit(Event::StateChanged {
            previous,
            state: new,
            message: message.clone(),
            error,
        });
        if new == state::CONNECTED {
            self.emit(Event::Connected);
        } else if new == state::CONNECTED | state::LOGGED_IN {
            self.emit(Event::LoggedIn);
        } else if new == state::DISCONNECTED {
            self.emit(Event::Disconnected {
                message: message.unwrap_or_default(),
                error,
            });
        }
    }

    /// `ConnectAsync(address, port, username, password)`.
    pub async fn connect(
        &self,
        address: &str,
        port: u16,
        username: &str,
        password: &str,
    ) -> Result<(), ClientError> {
        // checked before anything changes, so a refusal disconnects nothing, as in C#
        let argument = |m: &str, p: &str| {
            ClientError::new("ArgumentException", format!("{m} (Parameter '{p}')"))
        };
        if address.chars().all(char::is_whitespace) {
            return Err(argument(
                "Address must not be a null or empty string, or one consisting only of whitespace",
                "address",
            ));
        }
        if username.is_empty() {
            return Err(argument(
                "Username may not be null or an empty string",
                "username",
            ));
        }
        if password.is_empty() {
            return Err(argument(
                "Password may not be null or an empty string",
                "password",
            ));
        }
        let s = self.state();
        let busy = |m: &str| ClientError::new("InvalidOperationException", m);
        if s & (state::CONNECTING | state::LOGGING_IN) != 0 {
            return Err(busy(
                "A connection is already in the process of being established",
            ));
        }
        if s & state::CONNECTED != 0 {
            return Err(busy("The client is already connected"));
        }
        let end_point = match address.parse::<std::net::IpAddr>() {
            Ok(ip) => SocketAddr::new(ip, port),
            Err(_) => tokio::net::lookup_host((address, port))
                .await
                .map_err(|e| e.to_string())
                .and_then(|mut found| found.next().ok_or_else(|| "no address found".to_owned()))
                .map_err(|e| {
                    ClientError::new(
                        "AddressException",
                        format!("Failed to resolve address '{address}': {e}"),
                    )
                })?,
        };
        let result = {
            let _guard = self.inner.connect_lock.lock().await;
            match self.connect_internal(end_point, username, password).await {
                Err(e)
                    if !matches!(
                        e.kind,
                        "LoginRejectedException"
                            | "OperationCanceledException"
                            | "TimeoutException"
                    ) =>
                {
                    Err(ClientError::soulseek(format!(
                        "Failed to connect: {}",
                        e.message
                    )))
                }
                other => other,
            }
        };
        if let Err(e) = &result {
            self.disconnect(Some(e.message.clone()), Some(e.kind));
        }
        result
    }

    async fn connect_internal(
        &self,
        end_point: SocketAddr,
        username: &str,
        password: &str,
    ) -> Result<(), ClientError> {
        let s = self.state();
        if s & state::CONNECTED != 0 && s & state::LOGGED_IN != 0 {
            return Ok(());
        }
        self.change_state(state::CONNECTING, Some("Connecting".into()), None);
        if self.options().enable_listener {
            self.start_listener().await;
        }

        let generation = self.with_st(|s| {
            s.generation += 1;
            s.generation
        });
        let on_message = {
            let me = self.clone();
            move |m: Vec<u8>| {
                let me = me.clone();
                async move { me.server_message(m).await }
            }
        };
        let on_closed = {
            let me = self.clone();
            move |e: ClientError| me.server_closed(generation, e)
        };
        let connection = MessageConnection::connect(
            end_point,
            self.options().connect_timeout_ms,
            0, // the server connection has no inactivity timeout (WithoutInactivityTimeout)
            |_| {},
            on_message,
            on_closed,
        )
        .await?;
        if let Some(k) = &self.options().server_keepalive {
            // the app only logs a keepalive it cannot set
            let _ = connection.set_keepalive(k).await;
        }
        self.with_st(|s| s.server = Some(Arc::new(connection)));
        // Soulseek.NET raises this before it stores the end point, so a first connect says "Connected to "
        let previous_end_point =
            self.with_st(|s| s.ip_end_point.map(|e| e.to_string()).unwrap_or_default());
        self.change_state(
            state::CONNECTED,
            Some(format!("Connected to {previous_end_point}")),
            None,
        );
        self.with_st(|s| s.ip_end_point = Some(end_point));
        self.change_state(
            state::CONNECTED | state::LOGGING_IN,
            Some("Logging in".into()),
            None,
        );

        let login = self
            .inner
            .waiter
            .wait(LOGIN_WAIT, self.options().message_timeout_ms);
        // the login and the listen port go together, so peers told of the login can already reach us
        let mut bytes = messages::login_request(self.inner.minor_version, username, password)?;
        bytes.extend(server::set_listen_port(self.options().listen_port)?);
        self.write_server(&bytes).await?;
        let response = messages::login_response(&login.await?)?;
        if !response.succeeded {
            return Err(ClientError::login_rejected(format!(
                "The server rejected login attempt: {}",
                response.message
            )));
        }
        let info = self.with_st(|s| {
            s.server_info.is_supporter = Some(response.is_supporter);
            s.server_info.clone()
        });
        self.emit(Event::Server(ServerEvent::ServerInfoReceived(info)));
        self.with_st(|s| s.username = Some(username.to_owned()));
        self.change_state(
            state::CONNECTED | state::LOGGED_IN,
            Some("Logged in".into()),
            None,
        );
        if self.with_st(|st| st.watchdog.is_none()) {
            self.start_distributed_watchdog();
        }
        self.send_configuration().await
    }

    /// `ReconfigureOptionsAsync`: applies the patch while running. A new listen address or port
    /// is tried first and refused if it cannot be bound. A listener that was running restarts
    /// with the new settings (one that was off stays off until the next connect, as in C#).
    /// Returns whether a reconnect is needed for the change to take full effect.
    pub async fn reconfigure_options(&self, patch: OptionsPatch) -> Result<bool, ClientError> {
        let o = self.options();
        let ip = patch.listen_ip.unwrap_or(o.listen_ip);
        let port = patch.listen_port.unwrap_or(o.listen_port);
        let ip_changed = patch.listen_ip.is_some_and(|i| i != o.listen_ip);
        let port_changed = patch.listen_port.is_some_and(|p| p != o.listen_port);
        if ip_changed || port_changed {
            let refused = || {
                ClientError::new(
                    "ListenException",
                    format!(
                        "Failed to start listening on {ip}:{port}; the IP and/or port may be in use or are otherwise unavailable"
                    ),
                )
            };
            let probe = u16::try_from(port).map_err(|_| refused())?;
            drop(
                tokio::net::TcpListener::bind((ip, probe))
                    .await
                    .map_err(|_| refused())?,
            );
        }
        let _one_at_a_time = self.inner.connect_lock.lock().await;
        let connected = {
            let s = self.state();
            s & state::CONNECTED != 0 && s & state::LOGGED_IN != 0
        };
        let turned_off = |now: Option<bool>, was: bool| now.is_some_and(|n| n != was && !n);
        let timeouts_changed = patch
            .distributed_connect_timeout_ms
            .is_some_and(|t| t != o.distributed_connect_timeout_ms)
            || patch
                .distributed_inactivity_timeout_ms
                .is_some_and(|t| t != o.distributed_inactivity_timeout_ms);
        let reconnect = connected
            && (turned_off(
                patch.enable_distributed_network,
                o.enable_distributed_network,
            ) || turned_off(
                patch.accept_distributed_children,
                o.accept_distributed_children,
            ) || timeouts_changed);
        let listener_changed = patch
            .enable_listener
            .is_some_and(|e| e != o.enable_listener)
            || ip_changed
            || port_changed;
        {
            let mut options = self
                .inner
                .options
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let p = patch.clone();
            set(&mut options.enable_listener, p.enable_listener);
            set(&mut options.listen_ip, p.listen_ip);
            set(&mut options.listen_port, p.listen_port);
            set(
                &mut options.enable_distributed_network,
                p.enable_distributed_network,
            );
            set(
                &mut options.accept_distributed_children,
                p.accept_distributed_children,
            );
            set(
                &mut options.distributed_child_limit,
                p.distributed_child_limit,
            );
            set(
                &mut options.accept_private_room_invitations,
                p.accept_private_room_invitations,
            );
            set(
                &mut options.deduplicate_search_requests,
                p.deduplicate_search_requests,
            );
            set(
                &mut options.auto_acknowledge_private_messages,
                p.auto_acknowledge_private_messages,
            );
            set(
                &mut options.auto_acknowledge_privilege_notifications,
                p.auto_acknowledge_privilege_notifications,
            );
            set(
                &mut options.distributed_connect_timeout_ms,
                p.distributed_connect_timeout_ms,
            );
            set(
                &mut options.distributed_inactivity_timeout_ms,
                p.distributed_inactivity_timeout_ms,
            );
        }
        if listener_changed {
            let running = self.with_st(|s| s.listener.take());
            let was_listening = running.is_some();
            if let Some(listener) = running {
                listener.abort();
                // wait until it is gone, so its port is free before anything else binds
                let _ = listener.await;
            }
            if was_listening && self.options().enable_listener {
                self.start_listener().await;
            }
        }
        if !self.logged_in_now() {
            return Ok(false);
        }
        match self.send_configuration().await {
            Ok(()) => Ok(reconnect),
            Err(e) if matches!(e.kind, "TimeoutException" | "OperationCanceledException") => Err(e),
            Err(e) => Err(ClientError::soulseek(format!(
                "Failed to reconfigure options: {}.  Any successful reconfiguration has not been rolled back; retry with the same patch until successful or consider this as a fatal Exception",
                e.message
            ))),
        }
    }

    async fn send_configuration(&self) -> Result<(), ClientError> {
        let o = self.options();
        self.write_server(&server::set_listen_port(o.listen_port)?)
            .await?;
        self.write_server(&server::private_room_toggle(
            o.accept_private_room_invitations,
        )?)
        .await?;
        self.update_distributed_status().await;
        Ok(())
    }

    async fn write_server(&self, bytes: &[u8]) -> Result<(), ClientError> {
        let connection = self.with_st(|s| s.server.clone());
        match connection {
            Some(c) => c.write(bytes).await,
            None => Err(ClientError::connection("The server connection is closed")),
        }
    }

    fn server_closed(&self, generation: u64, error: ClientError) {
        if self.with_st(|s| s.generation == generation && s.server.is_some()) {
            self.disconnect(Some(error.message), Some(error.kind));
        }
    }

    /// `Disconnect(message, exception)`.
    pub fn disconnect(&self, message: Option<String>, error: Option<&'static str>) {
        let s = self.state();
        if s == state::DISCONNECTED || s == state::DISCONNECTING {
            return;
        }
        self.change_state(state::DISCONNECTING, message.clone(), error);
        let message = message.unwrap_or_else(|| "Client disconnected".into());
        // peer connections stay cached, as in C#; only the listener stops
        if let Some(listener) = self.with_st(|s| s.listener.take()) {
            listener.abort();
        }
        self.with_st(|s| {
            s.server = None; // closes the socket and stops its read loop
            s.username = None;
        });
        self.reset_distributed();
        self.change_state(state::DISCONNECTED, Some(message), error);
    }
}
