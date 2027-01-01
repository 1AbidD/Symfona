// <copyright file="server_handler.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added private room operator added/removed event and raised it from the operator message handlers
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported ServerMessageHandler.cs to Rust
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

//! The messages the server sends on its own, and the events they raise.

use super::{ClientError, Event, SoulseekClient, state};
use crate::protocol::ProtocolError;
use crate::protocol::server::{self as sv, code};
use serde::Serialize;
use std::net::SocketAddr;

/// `ServerInfo`: what the server has told us so far; each message fills in one field.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ServerInfo {
    pub is_supporter: Option<bool>,
    pub parent_min_speed: Option<i32>,
    pub parent_speed_ratio: Option<i32>,
    pub wishlist_interval: Option<i32>,
}

/// `OperatorAddedRemovedEventArgs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct OperatorAddedRemoved {
    pub room_name: String,
    pub username: String,
    pub added: bool,
}

/// `PrivilegeNotificationReceivedEventArgs` (the property name's typo is Soulseek.NET's).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct PrivilegeNotificationReceived {
    pub username: String,
    pub id: Option<i32>,
    pub requires_acknowlegement: bool,
}

/// The `ISoulseekClient` events raised by server messages, named as in C#; `args` holds the
/// event argument's public properties.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "event", content = "args")]
pub enum ServerEvent {
    ServerInfoReceived(ServerInfo),
    PrivateRoomMembershipAdded(String),
    PrivateRoomMembershipRemoved(String),
    PrivateRoomModerationAdded(String),
    PrivateRoomModerationRemoved(String),
    PrivateRoomModeratedUserListReceived(sv::RoomInfo),
    PrivateRoomUserListReceived(sv::RoomInfo),
    OperatorInPrivateRoomAddedRemoved(OperatorAddedRemoved),
    ExcludedSearchPhrasesReceived(Vec<String>),
    GlobalMessageReceived(String),
    RoomListReceived(sv::RoomList),
    PrivilegedUserListReceived(Vec<String>),
    PrivilegeNotificationReceived(PrivilegeNotificationReceived),
    UserStatusChanged(sv::UserStatus),
    UserStatisticsChanged(sv::UserStatistics),
    PrivateMessageReceived(sv::PrivateMessage),
    RoomJoined(sv::UserJoinedRoom),
    RoomLeft(sv::RoomUser),
    RoomMessageReceived(sv::RoomChat),
    PublicChatMessageReceived(sv::RoomChat),
    RoomTickerListReceived(sv::RoomTickers),
    RoomTickerAdded(sv::RoomTickerAdded),
    RoomTickerRemoved(sv::RoomUser),
    UserCannotConnect(sv::CannotConnect),
    DistributedNetworkReset,
    KickedFromServer,
}

/// What to do after the event: the auto-acknowledgements and the reactions of the client.
enum Then {
    Nothing,
    AcknowledgePrivilege(i32),
    AcknowledgeMessage(i32),
    ResetDistributed,
    Kicked,
}

impl SoulseekClient {
    /// `ServerMessageHandler.HandleMessageRead`. A message that does not parse is dropped, as C#
    /// only logs it.
    pub(super) async fn server_message(&self, message: Vec<u8>) {
        let code = message
            .get(4..8)
            .map_or(-1, |c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]));
        if code == code::LOGIN {
            self.inner.waiter.complete(super::LOGIN_WAIT, message);
            return;
        }
        let Ok(Some((event, then))) = self.parse_server_message(code, &message) else {
            return;
        };
        self.emit(Event::Server(event));
        let o = self.options();
        let s = self.state();
        let connected = s & state::CONNECTED != 0;
        match then {
            Then::Nothing => {}
            Then::AcknowledgePrivilege(id) => {
                if o.auto_acknowledge_privilege_notifications
                    && id >= 0
                    && connected
                    && s & state::LOGGED_IN != 0
                    && let Ok(bytes) = sv::acknowledge_privilege_notification(id)
                {
                    let _ = self.write_server(&bytes).await;
                }
            }
            Then::AcknowledgeMessage(id) => {
                if o.auto_acknowledge_private_messages
                    && id >= 0
                    && connected
                    && s & (state::LOGGED_IN | state::LOGGING_IN) != 0
                    && let Ok(bytes) = sv::acknowledge_private_message(id)
                {
                    let _ = self.write_server(&bytes).await;
                }
            }
            Then::ResetDistributed => self.reset_distributed(),
            Then::Kicked => self.disconnect(
                Some("Kicked from server".into()),
                Some("KickedFromServerException"),
            ),
        }
    }

    fn parse_server_message(
        &self,
        code: i32,
        m: &[u8],
    ) -> Result<Option<(ServerEvent, Then)>, ProtocolError> {
        use ServerEvent as E;
        let event = |e| Ok(Some((e, Then::Nothing)));
        // a reply completes its request's wait only once it parses, as in C#
        let done = |parts: &[&str]| {
            self.inner
                .waiter
                .complete(&wait_key(code, parts), m.to_vec())
        };
        match code {
            code::CONNECT_TO_PEER => {
                let r = sv::parse_connect_to_peer(m)?;
                let me = self.clone();
                match r.kind.as_str() {
                    "P" => drop(tokio::spawn(
                        async move { me.connect_to_peer_inbound(r).await },
                    )),
                    "F" => drop(tokio::spawn(
                        async move { me.connect_to_peer_transfer(r).await },
                    )),
                    "D" => drop(tokio::spawn(async move { me.connect_to_child(r).await })),
                    _ => {}
                }
                Ok(None)
            }
            code::NET_INFO => {
                let candidates = sv::parse_net_info(m)?
                    .parents
                    .into_iter()
                    .filter_map(|(user, ip, port)| {
                        Some((user, SocketAddr::from((ip, u16::try_from(port).ok()?))))
                    })
                    .collect();
                let me = self.clone();
                tokio::spawn(async move { me.add_parent_connection(candidates).await });
                Ok(None)
            }
            code::EMBEDDED_MESSAGE => {
                let m = m.to_vec();
                let me = self.clone();
                tokio::spawn(async move { me.embedded_message(&m).await });
                Ok(None)
            }
            code::FILE_SEARCH => {
                let request = sv::parse_server_search_request(m)?;
                let me = self.clone();
                tokio::spawn(async move { me.answer_server_search(request).await });
                Ok(None)
            }
            code::GET_PEER_ADDRESS => {
                done(&[&sv::parse_user_address(m)?.username]);
                Ok(None)
            }
            code::WATCH_USER => {
                done(&[&sv::parse_watch_user(m)?.username]);
                Ok(None)
            }
            code::JOIN_ROOM => {
                done(&[&sv::parse_join_room(m)?.name]);
                Ok(None)
            }
            code::CHECK_PRIVILEGES => {
                sv::parse_integer_response(m)?;
                done(&[]);
                Ok(None)
            }
            code::NEW_PASSWORD => {
                sv::parse_new_password(m)?;
                done(&[]);
                Ok(None)
            }
            code::PRIVATE_ROOM_ADD_USER | code::PRIVATE_ROOM_REMOVE_USER => {
                let u = if code == code::PRIVATE_ROOM_ADD_USER {
                    sv::parse_private_room_add_user(m)?
                } else {
                    sv::parse_private_room_remove_user(m)?
                };
                done(&[&u.room_name, &u.username]);
                Ok(None)
            }
            code::CANNOT_JOIN_ROOM => {
                let room = sv::parse_cannot_join_room(m)?.room_name;
                self.inner.waiter.throw(
                    &wait_key(code::JOIN_ROOM, &[&room]),
                    ClientError::new(
                        "RoomJoinForbiddenException",
                        format!("The server rejected the request to join room {room}"),
                    ),
                );
                Ok(None)
            }
            code::PARENT_MIN_SPEED | code::PARENT_SPEED_RATIO | code::WISHLIST_INTERVAL => {
                let v = Some(sv::parse_integer_response(m)?);
                let info = self.with_st(|s| {
                    let i = &mut s.server_info;
                    match code {
                        code::PARENT_MIN_SPEED => i.parent_min_speed = v,
                        code::PARENT_SPEED_RATIO => i.parent_speed_ratio = v,
                        _ => i.wishlist_interval = v,
                    }
                    i.clone()
                });
                event(E::ServerInfoReceived(info))
            }
            code::PRIVATE_ROOM_ADDED => {
                event(E::PrivateRoomMembershipAdded(sv::parse_string_response(m)?))
            }
            code::PRIVATE_ROOM_REMOVED => {
                let room = sv::parse_string_response(m)?;
                done(&[&room]);
                event(E::PrivateRoomMembershipRemoved(room))
            }
            code::PRIVATE_ROOM_OPERATOR_ADDED => {
                event(E::PrivateRoomModerationAdded(sv::parse_string_response(m)?))
            }
            code::PRIVATE_ROOM_OPERATOR_REMOVED => {
                let room = sv::parse_string_response(m)?;
                done(&[&room]);
                event(E::PrivateRoomModerationRemoved(room))
            }
            code::EXCLUDED_SEARCH_PHRASES => event(E::ExcludedSearchPhrasesReceived(
                sv::parse_excluded_search_phrases(m)?,
            )),
            code::GLOBAL_ADMIN_MESSAGE => {
                event(E::GlobalMessageReceived(sv::parse_global_message(m)?))
            }
            code::ROOM_LIST => {
                let list = sv::parse_room_list(m)?;
                done(&[]);
                event(E::RoomListReceived(list))
            }
            code::PRIVATE_ROOM_OWNED => event(E::PrivateRoomModeratedUserListReceived(
                sv::parse_private_room_owned(m)?,
            )),
            code::PRIVATE_ROOM_USERS => event(E::PrivateRoomUserListReceived(
                sv::parse_private_room_users(m)?,
            )),
            code::PRIVILEGED_USERS => event(E::PrivilegedUserListReceived(
                sv::parse_privileged_users(m)?,
            )),
            code::ADD_PRIVILEGED_USER => event(E::PrivilegeNotificationReceived(
                PrivilegeNotificationReceived {
                    username: sv::parse_privileged_user(m)?,
                    id: None,
                    requires_acknowlegement: false,
                },
            )),
            code::NOTIFY_PRIVILEGES => {
                let n = sv::parse_privilege_notification(m)?;
                Ok(Some((
                    E::PrivilegeNotificationReceived(PrivilegeNotificationReceived {
                        username: n.username,
                        id: Some(n.id),
                        requires_acknowlegement: true,
                    }),
                    Then::AcknowledgePrivilege(n.id),
                )))
            }
            code::DISTRIBUTED_RESET => {
                Ok(Some((E::DistributedNetworkReset, Then::ResetDistributed)))
            }
            code::CANNOT_CONNECT => {
                // shortcut: the search responder's pending response for this token is not discarded yet (searches are a later wave-3 unit)
                let c = sv::parse_cannot_connect(m)?;
                if c.username.as_deref().is_some_and(|u| !u.is_empty()) {
                    event(E::UserCannotConnect(c))
                } else {
                    Ok(None)
                }
            }
            code::GET_STATUS => {
                let status = sv::parse_user_status(m)?;
                done(&[&status.username]);
                event(E::UserStatusChanged(status))
            }
            code::GET_USER_STATS => {
                let stats = sv::parse_user_statistics(m)?;
                done(&[&stats.username]);
                event(E::UserStatisticsChanged(stats))
            }
            code::PRIVATE_MESSAGE => {
                let pm = sv::parse_private_message(m)?;
                let id = pm.id;
                Ok(Some((
                    E::PrivateMessageReceived(pm),
                    Then::AcknowledgeMessage(id),
                )))
            }
            code::LEAVE_ROOM => {
                // the server sends no UserLeftRoom for ourselves, so C# raises RoomLeft itself
                let room = sv::parse_leave_room(m)?;
                done(&[&room.room_name]);
                event(E::RoomLeft(sv::RoomUser {
                    room_name: room.room_name,
                    username: self.username().unwrap_or_default(),
                }))
            }
            code::SAY_IN_CHAT_ROOM => event(E::RoomMessageReceived(sv::parse_room_message(m)?)),
            code::PUBLIC_CHAT => event(E::PublicChatMessageReceived(sv::parse_public_chat(m)?)),
            code::USER_JOINED_ROOM => event(E::RoomJoined(sv::parse_user_joined_room(m)?)),
            code::USER_LEFT_ROOM => event(E::RoomLeft(sv::parse_user_left_room(m)?)),
            code::ROOM_TICKERS => event(E::RoomTickerListReceived(sv::parse_room_tickers(m)?)),
            code::ROOM_TICKER_ADD => event(E::RoomTickerAdded(sv::parse_room_ticker_added(m)?)),
            code::ROOM_TICKER_REMOVE => {
                event(E::RoomTickerRemoved(sv::parse_room_ticker_removed(m)?))
            }
            code::PRIVATE_ROOM_ADD_OPERATOR | code::PRIVATE_ROOM_REMOVE_OPERATOR => {
                let added = code == code::PRIVATE_ROOM_ADD_OPERATOR;
                let u = if added {
                    sv::parse_private_room_add_operator(m)?
                } else {
                    sv::parse_private_room_remove_operator(m)?
                };
                done(&[&u.room_name, &u.username]);
                event(E::OperatorInPrivateRoomAddedRemoved(OperatorAddedRemoved {
                    room_name: u.room_name,
                    username: u.username,
                    added,
                }))
            }
            code::KICKED_FROM_SERVER => Ok(Some((E::KickedFromServer, Then::Kicked))),
            // shortcut: Ping, UserPrivileges and PrivateRoomToggle replies are dropped because the app never calls their requests
            _ => Ok(None),
        }
    }
}

/// `WaitKey`: the message code and the parts that tell one request from another.
pub(super) fn wait_key(code: i32, parts: &[&str]) -> String {
    std::iter::once(code.to_string())
        .chain(parts.iter().map(|p| (*p).to_owned()))
        .collect::<Vec<_>>()
        .join(":")
}
