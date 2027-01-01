// <copyright file="messages.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported LoginRequest, LoginResponse, PeerInit, PierceFirewall and the peer
//     messages (search, browse, folder contents, transfers, queue, user info) to Rust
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

//! Initialization, login and peer messages.

use super::ProtocolError;
use super::codec::{MessageBuilder, MessageReader};
use super::types::{BrowseResponse, Directory, SearchResponse};
use md5::{Digest, Md5};
use std::net::Ipv4Addr;

/// The major version Soulseek.NET sends (`Constants.MajorVersion`).
pub const MAJOR_VERSION: i32 = 170;

pub mod code {
    pub const INIT_PIERCE_FIREWALL: u8 = 0;
    pub const INIT_PEER_INIT: u8 = 1;
    pub const SERVER_LOGIN: i32 = 1;
    pub const PEER_BROWSE_RESPONSE: i32 = 5;
    pub const PEER_SEARCH_RESPONSE: i32 = 9;
}

fn expect_code(reader: &MessageReader<'_>, expected: i32, name: &str) -> Result<(), ProtocolError> {
    let received = reader.code();
    if received == expected {
        Ok(())
    } else {
        Err(ProtocolError::Message(format!(
            "Message Code mismatch creating {name} (expected: {expected}, received: {received}"
        )))
    }
}

/// `LoginRequest`: the hash is the lowercase hex MD5 of username and password together.
pub fn login_request(
    minor_version: i32,
    username: &str,
    password: &str,
) -> Result<Vec<u8>, ProtocolError> {
    let digest = Md5::digest(format!("{username}{password}").as_bytes());
    let hash: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    MessageBuilder::new()
        .code(code::SERVER_LOGIN)
        .string(username)
        .string(password)
        .int(MAJOR_VERSION)
        .string(&hash)
        .int(minor_version)
        .build()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginResponse {
    pub succeeded: bool,
    pub message: String,
    pub ip_address: Option<Ipv4Addr>,
    pub hash: Option<String>,
    pub is_supporter: bool,
}

pub fn login_response(bytes: &[u8]) -> Result<LoginResponse, ProtocolError> {
    let mut r = MessageReader::new(bytes, 4)?;
    expect_code(&r, code::SERVER_LOGIN, "LoginResponse")?;
    let succeeded = r.byte()? == 1;
    let mut message = r.string()?;
    if succeeded {
        let ip = r.bytes(4)?;
        // sent in reverse byte order
        let ip_address = Some(Ipv4Addr::new(ip[3], ip[2], ip[1], ip[0]));
        let hash = Some(r.string()?);
        let is_supporter = r.byte()? == 1;
        return Ok(LoginResponse {
            succeeded,
            message,
            ip_address,
            hash,
            is_supporter,
        });
    }
    if r.has_more_data() {
        let detail = r.string()?;
        if !detail.chars().all(char::is_whitespace) {
            message = format!("{message}: {detail}");
        }
    }
    Ok(LoginResponse {
        succeeded,
        message,
        ip_address: None,
        hash: None,
        is_supporter: false,
    })
}

pub fn peer_init(
    username: &str,
    connection_type: &str,
    token: i32,
) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code_byte(code::INIT_PEER_INIT)
        .string(username)
        .string(connection_type)
        .int(token)
        .build()
}

/// `PeerInit.TryFromByteArray`: `(username, connection_type, token)`, or `None` for anything else.
pub fn try_parse_peer_init(bytes: &[u8]) -> Option<(String, String, i32)> {
    let mut r = MessageReader::new(bytes, 1).ok()?;
    if r.code() != i32::from(code::INIT_PEER_INIT) {
        return None;
    }
    Some((r.string().ok()?, r.string().ok()?, r.int().ok()?))
}

pub fn pierce_firewall(token: i32) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code_byte(code::INIT_PIERCE_FIREWALL)
        .int(token)
        .build()
}

pub fn try_parse_pierce_firewall(bytes: &[u8]) -> Option<i32> {
    let mut r = MessageReader::new(bytes, 1).ok()?;
    if r.code() != i32::from(code::INIT_PIERCE_FIREWALL) {
        return None;
    }
    r.int().ok()
}

/// `SearchResponseFactory.ToByteArray`.
pub fn encode_search_response(s: &SearchResponse) -> Result<Vec<u8>, ProtocolError> {
    let count = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    let mut b = MessageBuilder::new()
        .code(code::PEER_SEARCH_RESPONSE)
        .string(&s.username)
        .int(s.token)
        .int(count(s.files.len()));
    for f in &s.files {
        b = b.file(f);
    }
    b = b
        .byte(u8::from(s.has_free_upload_slot))
        .int(s.upload_speed)
        .int(s.queue_length)
        .int(0) // unknown value included for compatibility
        .int(count(s.locked_files.len()));
    for f in &s.locked_files {
        b = b.file(f);
    }
    b.compress()?.build()
}

/// `SearchResponseFactory.FromByteArray`. Older clients leave out the unknown integer and
/// the locked files.
pub fn parse_search_response(bytes: &[u8]) -> Result<SearchResponse, ProtocolError> {
    let mut r = MessageReader::new(bytes, 4)?;
    expect_code(&r, code::PEER_SEARCH_RESPONSE, "SearchResponse")?;
    r.decompress()?;
    let username = r.string()?;
    let token = r.int()?;
    let count = r.int()?;
    let files = r.files(count, true)?;
    let has_free_upload_slot = r.byte()? > 0;
    let upload_speed = r.int()?;
    let queue_length = r.int()?;
    if r.has_more_data() {
        r.int()?; // most clients send an unknown integer between queue length and the locked files
    }
    let locked_files = if r.has_more_data() {
        let count = r.int()?;
        r.files(count, false)?
    } else {
        Vec::new()
    };
    Ok(SearchResponse {
        username,
        token,
        has_free_upload_slot,
        upload_speed,
        queue_length,
        files,
        locked_files,
    })
}

/// `BrowseResponseFactory.ToByteArray`.
pub fn encode_browse_response(b: &BrowseResponse) -> Result<Vec<u8>, ProtocolError> {
    let count = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    let mut m = MessageBuilder::new()
        .code(code::PEER_BROWSE_RESPONSE)
        .int(count(b.directories.len()));
    for d in &b.directories {
        m = m.directory(d);
    }
    m = m.int(0).int(count(b.locked_directories.len()));
    for d in &b.locked_directories {
        m = m.directory(d);
    }
    m.compress()?.build()
}

/// `BrowseResponseFactory.FromByteArray`.
pub fn parse_browse_response(bytes: &[u8]) -> Result<BrowseResponse, ProtocolError> {
    let mut r = MessageReader::new(bytes, 4)?;
    expect_code(&r, code::PEER_BROWSE_RESPONSE, "BrowseResponse")?;
    r.decompress()?;
    let count = r.int()?;
    let directories = (0..count.max(0))
        .map(|_| r.directory())
        .collect::<Result<_, _>>()?;
    let mut locked_directories = Vec::new();
    if r.has_more_data() {
        r.int()?;
        if r.has_more_data() {
            let count = r.int()?;
            for _ in 0..count.max(0) {
                locked_directories.push(r.directory()?);
            }
        }
    }
    Ok(BrowseResponse {
        directories,
        locked_directories,
    })
}

pub mod peer_code {
    pub const BROWSE_REQUEST: i32 = 4;
    pub const SEARCH_REQUEST: i32 = 8;
    pub const INFO_REQUEST: i32 = 15;
    pub const INFO_RESPONSE: i32 = 16;
    pub const FOLDER_CONTENTS_REQUEST: i32 = 36;
    pub const FOLDER_CONTENTS_RESPONSE: i32 = 37;
    pub const TRANSFER_REQUEST: i32 = 40;
    pub const TRANSFER_RESPONSE: i32 = 41;
    pub const QUEUE_DOWNLOAD: i32 = 43;
    pub const PLACE_IN_QUEUE_RESPONSE: i32 = 44;
    pub const UPLOAD_FAILED: i32 = 46;
    pub const UPLOAD_DENIED: i32 = 50;
    pub const PLACE_IN_QUEUE_REQUEST: i32 = 51;
}

/// A peer message reader positioned after a code check.
fn peer_reader<'a>(
    bytes: &'a [u8],
    expected: i32,
    name: &str,
) -> Result<MessageReader<'a>, ProtocolError> {
    let r = MessageReader::new(bytes, 4)?;
    expect_code(&r, expected, name)?;
    Ok(r)
}

pub fn browse_request() -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::BROWSE_REQUEST)
        .build()
}

pub fn user_info_request() -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new().code(peer_code::INFO_REQUEST).build()
}

/// `TransferRequest`. `direction` is `TransferDirection` (0 download, 1 upload).
pub fn transfer_request(
    direction: i32,
    token: i32,
    filename: &str,
    file_size: i64,
    latin1_file: bool,
    latin1_folder: bool,
) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::TRANSFER_REQUEST)
        .int(direction)
        .int(token)
        .string_latin1(filename, latin1_file, latin1_folder)
        .long(file_size)
        .build()
}

/// `TransferRequest.FromByteArray`: `(direction, token, filename, file_size)`; the size is optional.
pub fn parse_transfer_request(bytes: &[u8]) -> Result<(i32, i32, String, i64), ProtocolError> {
    let mut r = peer_reader(bytes, peer_code::TRANSFER_REQUEST, "TransferRequest")?;
    let direction = r.int()?;
    let token = r.int()?;
    let filename = r.string()?;
    let size = if r.has_more_data() { r.long()? } else { 0 };
    Ok((direction, token, filename, size))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferResponse {
    pub token: i32,
    pub is_allowed: bool,
    pub file_size: i64,
    pub message: Option<String>,
}

pub fn transfer_response_allowed(token: i32, file_size: i64) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::TRANSFER_RESPONSE)
        .int(token)
        .byte(1)
        .long(file_size)
        .build()
}

pub fn transfer_response_denied(token: i32, message: &str) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::TRANSFER_RESPONSE)
        .int(token)
        .byte(0)
        .string(message)
        .build()
}

/// `TransferResponse.FromByteArray`: only a byte of exactly 1 means allowed; a denial carries a reason.
pub fn parse_transfer_response(bytes: &[u8]) -> Result<TransferResponse, ProtocolError> {
    let mut r = peer_reader(bytes, peer_code::TRANSFER_RESPONSE, "TransferResponse")?;
    let token = r.int()?;
    let is_allowed = r.byte()? == 1;
    let (file_size, message) = match (is_allowed, r.has_more_data()) {
        (true, true) => (r.long()?, None),
        (false, _) => (0, Some(r.string()?)),
        (true, false) => (0, None),
    };
    Ok(TransferResponse {
        token,
        is_allowed,
        file_size,
        message,
    })
}

pub fn queue_download(filename: &str) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::QUEUE_DOWNLOAD)
        .string(filename)
        .build()
}

pub fn parse_queue_download(bytes: &[u8]) -> Result<String, ProtocolError> {
    peer_reader(bytes, peer_code::QUEUE_DOWNLOAD, "QueueDownloadRequest")?.string()
}

/// `PlaceInQueueRequest`: `is_legacy` sends the file part as ISO-8859-1, `folder_latin1` the folder part.
pub fn place_in_queue_request(
    filename: &str,
    is_legacy: bool,
    folder_latin1: bool,
) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::PLACE_IN_QUEUE_REQUEST)
        .string_latin1(filename, is_legacy, folder_latin1)
        .build()
}

pub fn parse_place_in_queue_request(bytes: &[u8]) -> Result<String, ProtocolError> {
    peer_reader(
        bytes,
        peer_code::PLACE_IN_QUEUE_REQUEST,
        "PlaceInQueueRequest",
    )?
    .string()
}

pub fn place_in_queue_response(filename: &str, place: i32) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::PLACE_IN_QUEUE_RESPONSE)
        .string(filename)
        .int(place)
        .build()
}

pub fn parse_place_in_queue_response(bytes: &[u8]) -> Result<(String, i32), ProtocolError> {
    let mut r = peer_reader(
        bytes,
        peer_code::PLACE_IN_QUEUE_RESPONSE,
        "PlaceInQueueResponse",
    )?;
    Ok((r.string()?, r.int()?))
}

pub fn upload_denied(filename: &str, message: &str) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::UPLOAD_DENIED)
        .string(filename)
        .string(message)
        .build()
}

pub fn parse_upload_denied(bytes: &[u8]) -> Result<(String, String), ProtocolError> {
    let mut r = peer_reader(bytes, peer_code::UPLOAD_DENIED, "UploadDenied")?;
    Ok((r.string()?, r.string()?))
}

pub fn upload_failed(filename: &str) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::UPLOAD_FAILED)
        .string(filename)
        .build()
}

pub fn parse_upload_failed(bytes: &[u8]) -> Result<String, ProtocolError> {
    peer_reader(bytes, peer_code::UPLOAD_FAILED, "UploadFailed")?.string()
}

/// `PeerSearchRequest.FromByteArray`: `(token, query)`.
pub fn parse_peer_search_request(bytes: &[u8]) -> Result<(i32, String), ProtocolError> {
    let mut r = peer_reader(bytes, peer_code::SEARCH_REQUEST, "PeerSearchRequest")?;
    Ok((r.int()?, r.string()?))
}

/// `FolderContentsRequest`: a legacy name goes wholly as ISO-8859-1, never split.
pub fn folder_contents_request(
    token: i32,
    directory: &str,
    is_legacy: bool,
) -> Result<Vec<u8>, ProtocolError> {
    MessageBuilder::new()
        .code(peer_code::FOLDER_CONTENTS_REQUEST)
        .int(token)
        .string_latin1(directory, is_legacy, is_legacy)
        .build()
}

pub fn parse_folder_contents_request(bytes: &[u8]) -> Result<(i32, String), ProtocolError> {
    let mut r = peer_reader(
        bytes,
        peer_code::FOLDER_CONTENTS_REQUEST,
        "FolderContentsRequest",
    )?;
    Ok((r.int()?, r.string()?))
}

pub fn folder_contents_response(
    token: i32,
    directory: &str,
    directories: &[Directory],
) -> Result<Vec<u8>, ProtocolError> {
    let mut b = MessageBuilder::new()
        .code(peer_code::FOLDER_CONTENTS_RESPONSE)
        .int(token)
        .string(directory)
        .int(i32::try_from(directories.len()).unwrap_or(i32::MAX));
    for d in directories {
        b = b.directory(d);
    }
    b.compress()?.build()
}

/// `FolderContentsResponse.FromByteArray`: `(token, directory_name, directories)`.
pub fn parse_folder_contents_response(
    bytes: &[u8],
) -> Result<(i32, String, Vec<Directory>), ProtocolError> {
    let mut r = peer_reader(
        bytes,
        peer_code::FOLDER_CONTENTS_RESPONSE,
        "FolderContentsResponse",
    )?;
    r.decompress()?;
    let token = r.int()?;
    let name = r.string()?; // should match the first directory
    let count = r.int()?; // should always be 1
    let directories = (0..count.max(0))
        .map(|_| r.directory())
        .collect::<Result<_, _>>()?;
    Ok((token, name, directories))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserInfo {
    pub description: String,
    pub upload_slots: i32,
    pub queue_length: i32,
    pub has_free_upload_slot: bool,
    /// Present (possibly empty) when the user has a picture.
    pub picture: Option<Vec<u8>>,
}

pub fn user_info_response(info: &UserInfo) -> Result<Vec<u8>, ProtocolError> {
    let mut b = MessageBuilder::new()
        .code(peer_code::INFO_RESPONSE)
        .string(&info.description)
        .byte(u8::from(info.picture.is_some()));
    if let Some(p) = &info.picture {
        b = b.int(i32::try_from(p.len()).unwrap_or(i32::MAX)).bytes(p);
    }
    b.int(info.upload_slots)
        .int(info.queue_length)
        .byte(u8::from(info.has_free_upload_slot))
        .build()
}

pub fn parse_user_info_response(bytes: &[u8]) -> Result<UserInfo, ProtocolError> {
    let mut r = peer_reader(bytes, peer_code::INFO_RESPONSE, "UserInfo")?;
    let description = r.string()?;
    let picture = if r.byte()? > 0 {
        let len = r.int()?;
        Some(r.bytes(len)?)
    } else {
        None
    };
    Ok(UserInfo {
        description,
        upload_slots: r.int()?,
        queue_length: r.int()?,
        has_free_upload_slot: r.byte()? > 0,
        picture,
    })
}

/// Distributed network messages (one-byte codes): branch level, root and child depth tell
/// parents and children where they sit in the search tree.
pub mod distributed {
    use super::super::ProtocolError;
    use super::super::codec::{MessageBuilder, MessageReader};
    use super::expect_code;

    pub const PING: u8 = 0;
    pub const SEARCH_REQUEST: u8 = 3;
    pub const BRANCH_LEVEL: u8 = 4;
    pub const BRANCH_ROOT: u8 = 5;
    pub const CHILD_DEPTH: u8 = 7;

    fn reader<'a>(
        bytes: &'a [u8],
        code: u8,
        name: &str,
    ) -> Result<MessageReader<'a>, ProtocolError> {
        let r = MessageReader::new(bytes, 1)?;
        expect_code(&r, i32::from(code), name)?;
        Ok(r)
    }

    fn with_int(code: u8, value: i32) -> Result<Vec<u8>, ProtocolError> {
        MessageBuilder::new().code_byte(code).int(value).build()
    }

    pub fn branch_level(level: i32) -> Result<Vec<u8>, ProtocolError> {
        with_int(BRANCH_LEVEL, level)
    }

    pub fn parse_branch_level(bytes: &[u8]) -> Result<i32, ProtocolError> {
        reader(bytes, BRANCH_LEVEL, "DistributedBranchLevel")?.int()
    }

    pub fn branch_root(username: &str) -> Result<Vec<u8>, ProtocolError> {
        MessageBuilder::new()
            .code_byte(BRANCH_ROOT)
            .string(username)
            .build()
    }

    pub fn parse_branch_root(bytes: &[u8]) -> Result<String, ProtocolError> {
        reader(bytes, BRANCH_ROOT, "DistributedBranchRoot")?.string()
    }

    pub fn child_depth(depth: i32) -> Result<Vec<u8>, ProtocolError> {
        with_int(CHILD_DEPTH, depth)
    }

    pub fn parse_child_depth(bytes: &[u8]) -> Result<i32, ProtocolError> {
        reader(bytes, CHILD_DEPTH, "DistributedChildDepth")?.int()
    }

    pub fn ping_request() -> Result<Vec<u8>, ProtocolError> {
        MessageBuilder::new().code_byte(PING).build()
    }

    pub fn parse_ping_request(bytes: &[u8]) -> Result<(), ProtocolError> {
        reader(bytes, PING, "DistributedPingRequest").map(|_| ())
    }

    pub fn ping_response(token: i32) -> Result<Vec<u8>, ProtocolError> {
        with_int(PING, token)
    }

    /// The token is optional.
    pub fn parse_ping_response(bytes: &[u8]) -> Result<i32, ProtocolError> {
        let mut r = reader(bytes, PING, "DistributedPingResponse")?;
        if r.has_more_data() { r.int() } else { Ok(0) }
    }

    pub fn search_request(
        username: &str,
        token: i32,
        query: &str,
    ) -> Result<Vec<u8>, ProtocolError> {
        // the leading integer is unknown; Soulseek.NET sends 0
        MessageBuilder::new()
            .code_byte(SEARCH_REQUEST)
            .int(0)
            .string(username)
            .int(token)
            .string(query)
            .build()
    }

    /// `(username, token, query)`.
    pub fn parse_search_request(bytes: &[u8]) -> Result<(String, i32, String), ProtocolError> {
        let mut r = reader(bytes, SEARCH_REQUEST, "DistributedSearchRequest")?;
        r.int()?; // nobody knows what this is
        Ok((r.string()?, r.int()?, r.string()?))
    }
}
