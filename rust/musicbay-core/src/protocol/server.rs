// <copyright file="server.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported the server messages (Messaging/Messages/Server/) to Rust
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

//! Server messages. Outgoing ones are plain field lists; incoming ones return types whose
//! fields carry the C# property names, so they compare directly with the recorded cases.

use super::ProtocolError;
use super::codec::{MessageBuilder, MessageReader};
use serde::Serialize;
use std::net::Ipv4Addr;

/// `MessageCode.Server`.
pub mod code {
    pub const LOGIN: i32 = 1;
    pub const SET_LISTEN_PORT: i32 = 2;
    pub const GET_PEER_ADDRESS: i32 = 3;
    pub const WATCH_USER: i32 = 5;
    pub const UNWATCH_USER: i32 = 6;
    pub const GET_STATUS: i32 = 7;
    pub const SAY_IN_CHAT_ROOM: i32 = 13;
    pub const JOIN_ROOM: i32 = 14;
    pub const LEAVE_ROOM: i32 = 15;
    pub const USER_JOINED_ROOM: i32 = 16;
    pub const USER_LEFT_ROOM: i32 = 17;
    pub const CONNECT_TO_PEER: i32 = 18;
    pub const PRIVATE_MESSAGE: i32 = 22;
    pub const ACKNOWLEDGE_PRIVATE_MESSAGE: i32 = 23;
    pub const FILE_SEARCH: i32 = 26;
    pub const SET_ONLINE_STATUS: i32 = 28;
    pub const PING: i32 = 32;
    pub const SHARED_FOLDERS_AND_FILES: i32 = 35;
    pub const GET_USER_STATS: i32 = 36;
    pub const KICKED_FROM_SERVER: i32 = 41;
    pub const USER_SEARCH: i32 = 42;
    pub const LIKED_INTEREST_ADD: i32 = 51;
    pub const LIKED_INTEREST_REMOVE: i32 = 52;
    pub const ROOM_LIST: i32 = 64;
    pub const GLOBAL_ADMIN_MESSAGE: i32 = 66;
    pub const PRIVILEGED_USERS: i32 = 69;
    pub const HAVE_NO_PARENTS: i32 = 71;
    pub const PARENTS_IP: i32 = 73;
    pub const PARENT_MIN_SPEED: i32 = 83;
    pub const PARENT_SPEED_RATIO: i32 = 84;
    pub const ADD_PRIVILEGED_USER: i32 = 91;
    pub const CHECK_PRIVILEGES: i32 = 92;
    pub const ACCEPT_CHILDREN: i32 = 100;
    pub const NET_INFO: i32 = 102;
    pub const WISHLIST_SEARCH: i32 = 103;
    pub const WISHLIST_INTERVAL: i32 = 104;
    pub const ROOM_TICKERS: i32 = 113;
    pub const ROOM_TICKER_ADD: i32 = 114;
    pub const ROOM_TICKER_REMOVE: i32 = 115;
    pub const SET_ROOM_TICKER: i32 = 116;
    pub const HATED_INTEREST_ADD: i32 = 117;
    pub const HATED_INTEREST_REMOVE: i32 = 118;
    pub const ROOM_SEARCH: i32 = 120;
    pub const SEND_UPLOAD_SPEED: i32 = 121;
    pub const USER_PRIVILEGES: i32 = 122;
    pub const GIVE_PRIVILEGES: i32 = 123;
    pub const NOTIFY_PRIVILEGES: i32 = 124;
    pub const ACKNOWLEDGE_NOTIFY_PRIVILEGES: i32 = 125;
    pub const BRANCH_LEVEL: i32 = 126;
    pub const BRANCH_ROOT: i32 = 127;
    pub const CHILD_DEPTH: i32 = 129;
    pub const DISTRIBUTED_RESET: i32 = 130;
    pub const EMBEDDED_MESSAGE: i32 = 93;
    pub const PRIVATE_ROOM_USERS: i32 = 133;
    pub const PRIVATE_ROOM_ADD_USER: i32 = 134;
    pub const PRIVATE_ROOM_REMOVE_USER: i32 = 135;
    pub const PRIVATE_ROOM_DROP_MEMBERSHIP: i32 = 136;
    pub const PRIVATE_ROOM_DROP_OWNERSHIP: i32 = 137;
    pub const PRIVATE_ROOM_ADDED: i32 = 139;
    pub const PRIVATE_ROOM_REMOVED: i32 = 140;
    pub const PRIVATE_ROOM_TOGGLE: i32 = 141;
    pub const NEW_PASSWORD: i32 = 142;
    pub const PRIVATE_ROOM_ADD_OPERATOR: i32 = 143;
    pub const PRIVATE_ROOM_REMOVE_OPERATOR: i32 = 144;
    pub const PRIVATE_ROOM_OPERATOR_ADDED: i32 = 145;
    pub const PRIVATE_ROOM_OPERATOR_REMOVED: i32 = 146;
    pub const PRIVATE_ROOM_OWNED: i32 = 148;
    pub const ASK_PUBLIC_CHAT: i32 = 150;
    pub const STOP_PUBLIC_CHAT: i32 = 151;
    pub const PUBLIC_CHAT: i32 = 152;
    pub const EXCLUDED_SEARCH_PHRASES: i32 = 160;
    pub const CANNOT_CONNECT: i32 = 1001;
    pub const CANNOT_JOIN_ROOM: i32 = 1003;
}

// ---- outgoing ----

fn msg(code: i32) -> MessageBuilder {
    MessageBuilder::new().code(code)
}

fn one_string(code: i32, value: &str) -> Result<Vec<u8>, ProtocolError> {
    msg(code).string(value).build()
}

fn two_strings(code: i32, a: &str, b: &str) -> Result<Vec<u8>, ProtocolError> {
    msg(code).string(a).string(b).build()
}

fn one_int(code: i32, value: i32) -> Result<Vec<u8>, ProtocolError> {
    msg(code).int(value).build()
}

fn one_bool(code: i32, value: bool) -> Result<Vec<u8>, ProtocolError> {
    msg(code).byte(u8::from(value)).build()
}

fn empty(code: i32) -> Result<Vec<u8>, ProtocolError> {
    msg(code).build()
}

pub fn accept_children(accepted: bool) -> Result<Vec<u8>, ProtocolError> {
    one_bool(code::ACCEPT_CHILDREN, accepted)
}
pub fn acknowledge_private_message(id: i32) -> Result<Vec<u8>, ProtocolError> {
    one_int(code::ACKNOWLEDGE_PRIVATE_MESSAGE, id)
}
pub fn acknowledge_privilege_notification(id: i32) -> Result<Vec<u8>, ProtocolError> {
    one_int(code::ACKNOWLEDGE_NOTIFY_PRIVILEGES, id)
}
pub fn branch_level(level: i32) -> Result<Vec<u8>, ProtocolError> {
    one_int(code::BRANCH_LEVEL, level)
}
pub fn branch_root(username: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::BRANCH_ROOT, username)
}
pub fn check_privileges() -> Result<Vec<u8>, ProtocolError> {
    empty(code::CHECK_PRIVILEGES)
}
pub fn child_depth(depth: i32) -> Result<Vec<u8>, ProtocolError> {
    one_int(code::CHILD_DEPTH, depth)
}
pub fn connect_to_peer(token: i32, username: &str, kind: &str) -> Result<Vec<u8>, ProtocolError> {
    msg(code::CONNECT_TO_PEER)
        .int(token)
        .string(username)
        .string(kind)
        .build()
}
pub fn give_privileges(username: &str, days: i32) -> Result<Vec<u8>, ProtocolError> {
    msg(code::GIVE_PRIVILEGES)
        .string(username)
        .int(days)
        .build()
}
pub fn hated_interest_add(interest: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::HATED_INTEREST_ADD, interest)
}
pub fn hated_interest_remove(interest: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::HATED_INTEREST_REMOVE, interest)
}
pub fn have_no_parents(have_no_parents: bool) -> Result<Vec<u8>, ProtocolError> {
    one_bool(code::HAVE_NO_PARENTS, have_no_parents)
}
pub fn join_room(room: &str, is_private: bool) -> Result<Vec<u8>, ProtocolError> {
    msg(code::JOIN_ROOM)
        .string(room)
        .int(i32::from(is_private))
        .build()
}
pub fn leave_room(room: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::LEAVE_ROOM, room)
}
pub fn liked_interest_add(interest: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::LIKED_INTEREST_ADD, interest)
}
pub fn liked_interest_remove(interest: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::LIKED_INTEREST_REMOVE, interest)
}
/// `ParentsIPCommand`: the address in reverse byte order, or nothing without one.
pub fn parents_ip(ip: Option<Ipv4Addr>) -> Result<Vec<u8>, ProtocolError> {
    let mut b = ip.map(|ip| ip.octets().to_vec()).unwrap_or_default();
    b.reverse();
    msg(code::PARENTS_IP).bytes(&b).build()
}
pub fn private_message(username: &str, message: &str) -> Result<Vec<u8>, ProtocolError> {
    two_strings(code::PRIVATE_MESSAGE, username, message)
}
pub fn private_room_drop_membership(room: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::PRIVATE_ROOM_DROP_MEMBERSHIP, room)
}
pub fn private_room_drop_ownership(room: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::PRIVATE_ROOM_DROP_OWNERSHIP, room)
}
pub fn private_room_add_operator(room: &str, username: &str) -> Result<Vec<u8>, ProtocolError> {
    two_strings(code::PRIVATE_ROOM_ADD_OPERATOR, room, username)
}
pub fn private_room_add_user(room: &str, username: &str) -> Result<Vec<u8>, ProtocolError> {
    two_strings(code::PRIVATE_ROOM_ADD_USER, room, username)
}
pub fn private_room_remove_operator(room: &str, username: &str) -> Result<Vec<u8>, ProtocolError> {
    two_strings(code::PRIVATE_ROOM_REMOVE_OPERATOR, room, username)
}
pub fn private_room_remove_user(room: &str, username: &str) -> Result<Vec<u8>, ProtocolError> {
    two_strings(code::PRIVATE_ROOM_REMOVE_USER, room, username)
}
pub fn private_room_toggle(accept_invitations: bool) -> Result<Vec<u8>, ProtocolError> {
    one_bool(code::PRIVATE_ROOM_TOGGLE, accept_invitations)
}
pub fn new_password(password: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::NEW_PASSWORD, password)
}
pub fn room_list() -> Result<Vec<u8>, ProtocolError> {
    empty(code::ROOM_LIST)
}
pub fn room_message(room: &str, message: &str) -> Result<Vec<u8>, ProtocolError> {
    two_strings(code::SAY_IN_CHAT_ROOM, room, message)
}
pub fn room_search(room: &str, search_text: &str, token: i32) -> Result<Vec<u8>, ProtocolError> {
    msg(code::ROOM_SEARCH)
        .string(room)
        .int(token)
        .string(search_text)
        .build()
}
pub fn search(search_text: &str, token: i32) -> Result<Vec<u8>, ProtocolError> {
    msg(code::FILE_SEARCH)
        .int(token)
        .string(search_text)
        .build()
}
pub fn send_upload_speed(speed: i32) -> Result<Vec<u8>, ProtocolError> {
    one_int(code::SEND_UPLOAD_SPEED, speed)
}
/// `SetListenPortCommand`: the port must be between 1024 and 65535.
pub fn set_listen_port(port: i32) -> Result<Vec<u8>, ProtocolError> {
    if !(1024..=65535).contains(&port) {
        return Err(ProtocolError::ArgumentOutOfRange(format!(
            "The port must be between 1024 and 65535 (was {port})"
        )));
    }
    one_int(code::SET_LISTEN_PORT, port)
}
/// `SetOnlineStatusCommand`; `status` is `UserPresence` (0 offline, 1 away, 2 online).
pub fn set_online_status(status: i32) -> Result<Vec<u8>, ProtocolError> {
    one_int(code::SET_ONLINE_STATUS, status)
}
pub fn set_room_ticker(room: &str, message: &str) -> Result<Vec<u8>, ProtocolError> {
    two_strings(code::SET_ROOM_TICKER, room, message)
}
pub fn set_shared_counts(directory_count: i32, file_count: i32) -> Result<Vec<u8>, ProtocolError> {
    msg(code::SHARED_FOLDERS_AND_FILES)
        .int(directory_count)
        .int(file_count)
        .build()
}
pub fn start_public_chat() -> Result<Vec<u8>, ProtocolError> {
    empty(code::ASK_PUBLIC_CHAT)
}
pub fn stop_public_chat() -> Result<Vec<u8>, ProtocolError> {
    empty(code::STOP_PUBLIC_CHAT)
}
pub fn server_ping() -> Result<Vec<u8>, ProtocolError> {
    empty(code::PING)
}
pub fn unwatch_user(username: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::UNWATCH_USER, username)
}
pub fn user_address(username: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::GET_PEER_ADDRESS, username)
}
pub fn user_privileges(username: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::USER_PRIVILEGES, username)
}
pub fn user_search(
    username: &str,
    search_text: &str,
    token: i32,
) -> Result<Vec<u8>, ProtocolError> {
    msg(code::USER_SEARCH)
        .string(username)
        .int(token)
        .string(search_text)
        .build()
}
pub fn user_statistics(username: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::GET_USER_STATS, username)
}
pub fn user_status(username: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::GET_STATUS, username)
}
pub fn watch_user(username: &str) -> Result<Vec<u8>, ProtocolError> {
    one_string(code::WATCH_USER, username)
}
pub fn wishlist_search(search_text: &str, token: i32) -> Result<Vec<u8>, ProtocolError> {
    msg(code::WISHLIST_SEARCH)
        .int(token)
        .string(search_text)
        .build()
}
/// `CannotConnect`: the username is left out when empty.
pub fn cannot_connect(token: i32, username: Option<&str>) -> Result<Vec<u8>, ProtocolError> {
    let b = msg(code::CANNOT_CONNECT).int(token);
    match username.filter(|u| !u.is_empty()) {
        Some(u) => b.string(u).build(),
        None => b.build(),
    }
}

// ---- incoming ----

fn reader<'a>(
    bytes: &'a [u8],
    expected: i32,
    name: &str,
) -> Result<MessageReader<'a>, ProtocolError> {
    let r = MessageReader::new(bytes, 4)?;
    let received = r.code();
    if received != expected {
        return Err(ProtocolError::Message(format!(
            "Message Code mismatch creating {name} (expected: {expected}, received: {received})"
        )));
    }
    Ok(r)
}

/// An IPv4 address sent in reverse byte order.
fn ip(r: &mut MessageReader<'_>) -> Result<Ipv4Addr, ProtocolError> {
    let b = r.bytes(4)?;
    Ok(Ipv4Addr::new(b[3], b[2], b[1], b[0]))
}

/// `new IPEndPoint(ip, port)`, which refuses a port outside 0..=65535.
fn end_point(ip: Ipv4Addr, port: i32) -> Result<String, ProtocolError> {
    if !(0..=65535).contains(&port) {
        return Err(ProtocolError::ArgumentOutOfRange(format!("port {port}")));
    }
    Ok(format!("{ip}:{port}"))
}

fn strings(r: &mut MessageReader<'_>) -> Result<Vec<String>, ProtocolError> {
    let count = r.int()?;
    (0..count.max(0)).map(|_| r.string()).collect()
}

/// `list[i]` for a list built from the message, which throws when the counts disagree.
fn at<T: Clone>(list: &[T], i: usize) -> Result<T, ProtocolError> {
    list.get(i)
        .cloned()
        .ok_or_else(|| ProtocolError::ArgumentOutOfRange(format!("index {i}")))
}

/// `UserPresence` and the transfer statistics of a user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserData {
    pub username: String,
    pub status: i32,
    pub average_speed: i32,
    pub upload_count: i64,
    pub file_count: i32,
    pub directory_count: i32,
    pub country_code: Option<String>,
    pub slots_free: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct CannotConnect {
    pub token: i32,
    pub username: Option<String>,
}

pub fn parse_cannot_connect(bytes: &[u8]) -> Result<CannotConnect, ProtocolError> {
    let mut r = reader(bytes, code::CANNOT_CONNECT, "CannotConnect")?;
    let token = r.int()?;
    let username = if r.has_more_data() {
        Some(r.string()?)
    } else {
        None
    };
    Ok(CannotConnect { token, username })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomName {
    pub room_name: String,
}

pub fn parse_cannot_join_room(bytes: &[u8]) -> Result<RoomName, ProtocolError> {
    Ok(RoomName {
        room_name: reader(bytes, code::CANNOT_JOIN_ROOM, "CannotJoinRoomNotification")?.string()?,
    })
}

pub fn parse_leave_room(bytes: &[u8]) -> Result<RoomName, ProtocolError> {
    Ok(RoomName {
        room_name: reader(bytes, code::LEAVE_ROOM, "LeaveRoomResponse")?.string()?,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ConnectToPeerResponse {
    pub username: String,
    #[serde(rename = "Type")]
    pub kind: String,
    #[serde(rename = "IPAddress")]
    pub ip_address: Ipv4Addr,
    pub port: i32,
    #[serde(rename = "IPEndPoint")]
    pub ip_end_point: String,
    pub token: i32,
    pub is_privileged: bool,
}

pub fn parse_connect_to_peer(bytes: &[u8]) -> Result<ConnectToPeerResponse, ProtocolError> {
    let mut r = reader(bytes, code::CONNECT_TO_PEER, "ConnectToPeerResponse")?;
    let username = r.string()?;
    let kind = r.string()?;
    let ip_address = ip(&mut r)?;
    let port = r.int()?;
    let token = r.int()?;
    let is_privileged = r.byte()? > 0;
    let ip_end_point = end_point(ip_address, port)?;
    Ok(ConnectToPeerResponse {
        username,
        kind,
        ip_address,
        port,
        ip_end_point,
        token,
        is_privileged,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserAddressResponse {
    pub username: String,
    #[serde(rename = "IPAddress")]
    pub ip_address: Ipv4Addr,
    pub port: i32,
    #[serde(rename = "IPEndPoint")]
    pub ip_end_point: String,
}

pub fn parse_user_address(bytes: &[u8]) -> Result<UserAddressResponse, ProtocolError> {
    let mut r = reader(bytes, code::GET_PEER_ADDRESS, "UserAddressResponse")?;
    let username = r.string()?;
    let ip_address = ip(&mut r)?;
    let port = r.int()?;
    let ip_end_point = end_point(ip_address, port)?;
    Ok(UserAddressResponse {
        username,
        ip_address,
        port,
        ip_end_point,
    })
}

pub fn parse_excluded_search_phrases(bytes: &[u8]) -> Result<Vec<String>, ProtocolError> {
    strings(&mut reader(
        bytes,
        code::EXCLUDED_SEARCH_PHRASES,
        "ExcludedSearchPhrasesNotification",
    )?)
}

pub fn parse_privileged_users(bytes: &[u8]) -> Result<Vec<String>, ProtocolError> {
    strings(&mut reader(
        bytes,
        code::PRIVILEGED_USERS,
        "PrivilegedUserListNotification",
    )?)
}

pub fn parse_global_message(bytes: &[u8]) -> Result<String, ProtocolError> {
    reader(
        bytes,
        code::GLOBAL_ADMIN_MESSAGE,
        "GlobalMessageNotification",
    )?
    .string()
}

pub fn parse_privileged_user(bytes: &[u8]) -> Result<String, ProtocolError> {
    reader(
        bytes,
        code::ADD_PRIVILEGED_USER,
        "PrivilegedUserNotification",
    )?
    .string()
}

/// `IntegerResponse`: any code, an integer payload.
pub fn parse_integer_response(bytes: &[u8]) -> Result<i32, ProtocolError> {
    MessageReader::new(bytes, 4)?.int()
}

/// `StringResponse`: any code, a string payload.
pub fn parse_string_response(bytes: &[u8]) -> Result<String, ProtocolError> {
    MessageReader::new(bytes, 4)?.string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomData {
    pub name: String,
    pub user_count: i32,
    pub users: Vec<UserData>,
    pub is_private: bool,
    pub owner: Option<String>,
    pub operator_count: Option<i32>,
    pub operators: Option<Vec<String>>,
}

/// `JoinRoomResponse`: users come as parallel lists (names, statuses, stats, free slots, countries).
pub fn parse_join_room(bytes: &[u8]) -> Result<RoomData, ProtocolError> {
    let mut r = reader(bytes, code::JOIN_ROOM, "JoinRoomResponse")?;
    let name = r.string()?;
    let names = strings(&mut r)?;
    let status_count = r.int()?;
    let statuses = (0..status_count.max(0))
        .map(|_| r.int())
        .collect::<Result<Vec<_>, _>>()?;
    let data_count = r.int()?;
    let mut data = Vec::new();
    for _ in 0..data_count.max(0) {
        data.push((r.int()?, r.long()?, r.int()?, r.int()?));
    }
    let slot_count = r.int()?;
    let slots = (0..slot_count.max(0))
        .map(|_| r.int())
        .collect::<Result<Vec<_>, _>>()?;
    let countries = strings(&mut r)?;
    let users = names
        .iter()
        .enumerate()
        .map(|(i, username)| {
            let (average_speed, upload_count, file_count, directory_count) = at(&data, i)?;
            let status = at(&statuses, i)?;
            Ok(UserData {
                username: username.clone(),
                status,
                average_speed,
                upload_count,
                file_count,
                directory_count,
                slots_free: Some(at(&slots, i)?),
                country_code: Some(at(&countries, i)?),
            })
        })
        .collect::<Result<Vec<_>, ProtocolError>>()?;
    let (owner, operator_count, operators) = if r.has_more_data() {
        let owner = r.string()?;
        let ops = strings(&mut r)?;
        (
            Some(owner),
            Some(i32::try_from(ops.len()).unwrap_or(i32::MAX)),
            Some(ops),
        )
    } else {
        (None, None, None)
    };
    Ok(RoomData {
        name,
        user_count: i32::try_from(users.len()).unwrap_or(i32::MAX),
        users,
        is_private: owner.is_some(),
        owner,
        operator_count,
        operators,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct NetInfo {
    pub parent_count: i32,
    pub parents: Vec<(String, Ipv4Addr, i32)>,
}

pub fn parse_net_info(bytes: &[u8]) -> Result<NetInfo, ProtocolError> {
    let mut r = reader(bytes, code::NET_INFO, "NetInfoNotification")?;
    let parent_count = r.int()?;
    let mut parents = Vec::new();
    for _ in 0..parent_count.max(0) {
        let username = r.string()?;
        let address = ip(&mut r)?;
        parents.push((username, address, r.int()?));
    }
    Ok(NetInfo {
        parent_count,
        parents,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct NewPassword {
    pub password: String,
}

pub fn parse_new_password(bytes: &[u8]) -> Result<NewPassword, ProtocolError> {
    Ok(NewPassword {
        password: reader(bytes, code::NEW_PASSWORD, "NewPassword")?.string()?,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct PrivateMessage {
    pub id: i32,
    /// UTC, as C# `DateTimeOffset.FromUnixTimeSeconds(..).UtcDateTime` writes it with "o".
    #[serde(serialize_with = "serialize_utc")]
    pub timestamp: i64,
    pub username: String,
    pub message: String,
    /// Only a byte of exactly 1 marks a new message.
    pub replayed: bool,
}

pub fn parse_private_message(bytes: &[u8]) -> Result<PrivateMessage, ProtocolError> {
    let mut r = reader(bytes, code::PRIVATE_MESSAGE, "PrivateMessageNotification")?;
    Ok(PrivateMessage {
        id: r.int()?,
        timestamp: i64::from(r.int()?),
        username: r.string()?,
        message: r.string()?,
        replayed: r.byte()? != 1,
    })
}

/// Unix seconds as `yyyy-MM-ddTHH:mm:ss.fffffffZ`.
pub fn format_utc(seconds: i64) -> String {
    let (days, secs) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    // civil-from-days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.0000000Z",
        secs / 3600,
        secs % 3600 / 60,
        secs % 60
    )
}

fn serialize_utc<S: serde::Serializer>(seconds: &i64, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&format_utc(*seconds))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomUser {
    pub room_name: String,
    pub username: String,
}

fn room_user(bytes: &[u8], expected: i32, name: &str) -> Result<RoomUser, ProtocolError> {
    let mut r = reader(bytes, expected, name)?;
    Ok(RoomUser {
        room_name: r.string()?,
        username: r.string()?,
    })
}

pub fn parse_private_room_add_operator(bytes: &[u8]) -> Result<RoomUser, ProtocolError> {
    room_user(
        bytes,
        code::PRIVATE_ROOM_ADD_OPERATOR,
        "PrivateRoomAddOperator",
    )
}
pub fn parse_private_room_add_user(bytes: &[u8]) -> Result<RoomUser, ProtocolError> {
    room_user(bytes, code::PRIVATE_ROOM_ADD_USER, "PrivateRoomAddUser")
}
pub fn parse_private_room_remove_operator(bytes: &[u8]) -> Result<RoomUser, ProtocolError> {
    room_user(
        bytes,
        code::PRIVATE_ROOM_REMOVE_OPERATOR,
        "PrivateRoomRemoveOperator",
    )
}
pub fn parse_private_room_remove_user(bytes: &[u8]) -> Result<RoomUser, ProtocolError> {
    room_user(
        bytes,
        code::PRIVATE_ROOM_REMOVE_USER,
        "PrivateRoomRemoveUser",
    )
}
pub fn parse_room_ticker_removed(bytes: &[u8]) -> Result<RoomUser, ProtocolError> {
    room_user(
        bytes,
        code::ROOM_TICKER_REMOVE,
        "RoomTickerRemovedNotification",
    )
}
pub fn parse_user_left_room(bytes: &[u8]) -> Result<RoomUser, ProtocolError> {
    room_user(bytes, code::USER_LEFT_ROOM, "UserLeftRoomNotification")
}

/// A room with its user names (`RoomInfo(name, userList)`), or only a count (`RoomInfo(name, userCount)`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomInfo {
    pub name: String,
    pub user_count: i32,
    pub users: Vec<String>,
}

fn room_users(bytes: &[u8], expected: i32, name: &str) -> Result<RoomInfo, ProtocolError> {
    let mut r = reader(bytes, expected, name)?;
    let name = r.string()?;
    let users = strings(&mut r)?;
    Ok(RoomInfo {
        name,
        user_count: i32::try_from(users.len()).unwrap_or(i32::MAX),
        users,
    })
}

pub fn parse_private_room_owned(bytes: &[u8]) -> Result<RoomInfo, ProtocolError> {
    room_users(
        bytes,
        code::PRIVATE_ROOM_OWNED,
        "PrivateRoomOwnedListNotification",
    )
}
pub fn parse_private_room_users(bytes: &[u8]) -> Result<RoomInfo, ProtocolError> {
    room_users(
        bytes,
        code::PRIVATE_ROOM_USERS,
        "PrivateRoomUserListNotification",
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct PrivateRoomToggle {
    pub accept_invitations: bool,
}

pub fn parse_private_room_toggle(bytes: &[u8]) -> Result<PrivateRoomToggle, ProtocolError> {
    Ok(PrivateRoomToggle {
        accept_invitations: reader(bytes, code::PRIVATE_ROOM_TOGGLE, "PrivateRoomToggle")?
            .byte()?
            > 0,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct PrivilegeNotification {
    pub id: i32,
    pub username: String,
}

pub fn parse_privilege_notification(bytes: &[u8]) -> Result<PrivilegeNotification, ProtocolError> {
    let mut r = reader(bytes, code::NOTIFY_PRIVILEGES, "PrivilegeNotification")?;
    Ok(PrivilegeNotification {
        id: r.int()?,
        username: r.string()?,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomChat {
    pub room_name: String,
    pub username: String,
    pub message: String,
}

fn room_chat(bytes: &[u8], expected: i32, name: &str) -> Result<RoomChat, ProtocolError> {
    let mut r = reader(bytes, expected, name)?;
    Ok(RoomChat {
        room_name: r.string()?,
        username: r.string()?,
        message: r.string()?,
    })
}

pub fn parse_public_chat(bytes: &[u8]) -> Result<RoomChat, ProtocolError> {
    room_chat(bytes, code::PUBLIC_CHAT, "PublicChatMessageNotification")
}
pub fn parse_room_message(bytes: &[u8]) -> Result<RoomChat, ProtocolError> {
    room_chat(bytes, code::SAY_IN_CHAT_ROOM, "RoomMessageNotification")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomList {
    pub public: Vec<RoomInfo>,
    pub public_count: i32,
    pub private: Vec<RoomInfo>,
    pub private_count: i32,
    pub owned: Vec<RoomInfo>,
    pub owned_count: i32,
    pub moderated_room_names: Vec<String>,
    pub moderated_room_name_count: i32,
}

/// `RoomListResponseFactory`: public, owned, then private rooms, each as names then counts.
pub fn parse_room_list(bytes: &[u8]) -> Result<RoomList, ProtocolError> {
    let mut r = reader(bytes, code::ROOM_LIST, "RoomListResponseFactory")?;
    let mut rooms = || -> Result<Vec<RoomInfo>, ProtocolError> {
        let names = strings(&mut r)?;
        let count = r.int()?;
        (0..count.max(0))
            .map(|i| {
                let user_count = r.int()?;
                Ok(RoomInfo {
                    name: at(&names, i as usize)?,
                    user_count,
                    users: Vec::new(),
                })
            })
            .collect()
    };
    let public = rooms()?;
    let owned = rooms()?;
    let private = rooms()?;
    let moderated_room_names = strings(&mut r)?;
    let len = |v: usize| i32::try_from(v).unwrap_or(i32::MAX);
    Ok(RoomList {
        public_count: len(public.len()),
        private_count: len(private.len()),
        owned_count: len(owned.len()),
        moderated_room_name_count: len(moderated_room_names.len()),
        public,
        private,
        owned,
        moderated_room_names,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomTicker {
    pub username: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomTickerAdded {
    pub room_name: String,
    pub ticker: RoomTicker,
}

pub fn parse_room_ticker_added(bytes: &[u8]) -> Result<RoomTickerAdded, ProtocolError> {
    let mut r = reader(bytes, code::ROOM_TICKER_ADD, "RoomTickerAddedNotification")?;
    let room_name = r.string()?;
    Ok(RoomTickerAdded {
        room_name,
        ticker: RoomTicker {
            username: r.string()?,
            message: r.string()?,
        },
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RoomTickers {
    pub room_name: String,
    pub ticker_count: i32,
    pub tickers: Vec<RoomTicker>,
}

pub fn parse_room_tickers(bytes: &[u8]) -> Result<RoomTickers, ProtocolError> {
    let mut r = reader(bytes, code::ROOM_TICKERS, "RoomTickerListNotification")?;
    let room_name = r.string()?;
    let ticker_count = r.int()?;
    let tickers = (0..ticker_count.max(0))
        .map(|_| {
            Ok(RoomTicker {
                username: r.string()?,
                message: r.string()?,
            })
        })
        .collect::<Result<_, ProtocolError>>()?;
    Ok(RoomTickers {
        room_name,
        ticker_count,
        tickers,
    })
}

pub fn parse_server_ping(bytes: &[u8]) -> Result<(), ProtocolError> {
    reader(bytes, code::PING, "ServerPing").map(|_| ())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ServerSearchRequest {
    pub username: String,
    pub token: i32,
    pub query: String,
}

pub fn parse_server_search_request(bytes: &[u8]) -> Result<ServerSearchRequest, ProtocolError> {
    let mut r = reader(bytes, code::FILE_SEARCH, "ServerSearchRequest")?;
    Ok(ServerSearchRequest {
        username: r.string()?,
        token: r.int()?,
        query: r.string()?,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserJoinedRoom {
    pub room_name: String,
    pub username: String,
    pub user_data: UserData,
}

pub fn parse_user_joined_room(bytes: &[u8]) -> Result<UserJoinedRoom, ProtocolError> {
    let mut r = reader(bytes, code::USER_JOINED_ROOM, "UserJoinedRoomNotification")?;
    let room_name = r.string()?;
    let username = r.string()?;
    let user_data = UserData {
        username: username.clone(),
        status: r.int()?,
        average_speed: r.int()?,
        upload_count: r.long()?,
        file_count: r.int()?,
        directory_count: r.int()?,
        slots_free: Some(r.int()?),
        country_code: Some(r.string()?),
    };
    Ok(UserJoinedRoom {
        room_name,
        username,
        user_data,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserPrivileged {
    pub username: String,
    pub is_privileged: bool,
}

pub fn parse_user_privileges(bytes: &[u8]) -> Result<UserPrivileged, ProtocolError> {
    let mut r = reader(bytes, code::USER_PRIVILEGES, "UserPrivilegeResponse")?;
    Ok(UserPrivileged {
        username: r.string()?,
        is_privileged: r.byte()? > 0,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserStatistics {
    pub username: String,
    pub average_speed: i32,
    pub upload_count: i64,
    pub file_count: i32,
    pub directory_count: i32,
}

pub fn parse_user_statistics(bytes: &[u8]) -> Result<UserStatistics, ProtocolError> {
    let mut r = reader(bytes, code::GET_USER_STATS, "UserStatistics")?;
    Ok(UserStatistics {
        username: r.string()?,
        average_speed: r.int()?,
        upload_count: r.long()?,
        file_count: r.int()?,
        directory_count: r.int()?,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserStatus {
    pub username: String,
    pub presence: i32,
    pub is_privileged: bool,
}

pub fn parse_user_status(bytes: &[u8]) -> Result<UserStatus, ProtocolError> {
    let mut r = reader(bytes, code::GET_STATUS, "UserStatus")?;
    Ok(UserStatus {
        username: r.string()?,
        presence: r.int()?,
        is_privileged: r.byte()? > 0,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct WatchUserResponse {
    pub username: String,
    pub exists: bool,
    pub user_data: Option<UserData>,
}

/// `WatchUserResponse`: statistics only when the user exists; the country code is optional.
pub fn parse_watch_user(bytes: &[u8]) -> Result<WatchUserResponse, ProtocolError> {
    let mut r = reader(bytes, code::WATCH_USER, "WatchUserResponse")?;
    let username = r.string()?;
    let exists = r.byte()? > 0;
    let user_data = if exists {
        let mut u = UserData {
            username: username.clone(),
            status: r.int()?,
            average_speed: r.int()?,
            upload_count: r.long()?,
            file_count: r.int()?,
            directory_count: r.int()?,
            country_code: None,
            slots_free: None,
        };
        if r.has_more_data() {
            u.country_code = Some(r.string()?);
        }
        Some(u)
    } else {
        None
    };
    Ok(WatchUserResponse {
        username,
        exists,
        user_data,
    })
}
