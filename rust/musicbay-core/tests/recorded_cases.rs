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

//! Holds the port to what the original C# returned. The cases come from `rust/recorder`;
//! never edit them by hand: a mismatch is a bug in the port.

use musicbay_core::{
    browse, filter::parse_filter_string, keywords, protocol, version_compare::is_newer,
};
use serde_json::Value;

fn cases(name: &str) -> Vec<Value> {
    let path = format!("{}/tests/cases/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{l}: {e}")))
        .collect()
}

fn check(name: &str, run: impl Fn(&[Value]) -> Value) {
    let all = cases(name);
    let failed: Vec<String> = all
        .iter()
        .filter_map(|case| {
            let got = run(case["args"].as_array()?);
            (got != case["out"])
                .then(|| format!("{}\n  want {}\n  got  {got}", case["args"], case["out"]))
        })
        .collect();
    assert!(all.len() > 50, "{name}: only {} cases", all.len());
    assert!(
        failed.is_empty(),
        "{name}: {}/{} differ:\n{}",
        failed.len(),
        all.len(),
        failed.join("\n")
    );
}

#[test]
fn version_compare_matches_csharp() {
    check("version_compare.jsonl", |args| {
        Value::Bool(is_newer(args[0].as_str(), args[1].as_str()))
    });
}

#[test]
fn parse_filter_matches_csharp() {
    check("parse_filter.jsonl", |args| {
        let parsed = parse_filter_string(
            args[0].as_str().unwrap_or_default(),
            args[1].as_bool().unwrap_or_default(),
        );
        serde_json::to_value(parsed).unwrap_or_default()
    });
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn invariant_key_matches_csharp() {
    check("invariant_key.jsonl", |args| {
        Value::String(keywords::get_invariant_key(
            args[0].as_str().unwrap_or_default(),
        ))
    });
}

#[test]
fn single_file_attribute_matches_csharp() {
    check("single_file_attribute.jsonl", |args| {
        Value::Bool(keywords::is_single_file_attribute_type(
            args[0].as_str().unwrap_or_default(),
        ))
    });
}

#[test]
fn year_or_date_matches_csharp() {
    check("year_or_date.jsonl", |args| {
        let len = keywords::starts_with_year_or_date(args[0].as_str().unwrap_or_default());
        serde_json::json!([len.is_some(), len.unwrap_or(0)])
    });
}

#[test]
fn folder_keys_matches_csharp() {
    check("folder_keys.jsonl", |args| {
        let mut out = Vec::new();
        keywords::add_keywords_from_folder_name(
            &mut |t| out.push(t.to_owned()),
            args[0].as_str().unwrap_or_default(),
            args[1].as_bool().unwrap_or_default(),
        );
        serde_json::to_value(out).unwrap_or_default()
    });
}

#[test]
fn keywords_matches_csharp() {
    check("keywords.jsonl", |args| {
        let k = keywords::get_keywords(
            &strings(&args[0]),
            &strings(&args[1]),
            args[2].as_str().unwrap_or_default(),
        );
        serde_json::to_value(k).unwrap_or_default()
    });
}

#[test]
fn more_restrictive_matches_csharp() {
    check("more_restrictive.jsonl", |args| {
        Value::Bool(browse::is_current_search_more_restrictive(
            args[0].as_str().unwrap_or_default(),
            args[1].as_str().unwrap_or_default(),
        ))
    });
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .filter_map(|i| u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok())
        .collect()
}

fn error(e: &protocol::ProtocolError) -> Value {
    serde_json::json!({ "error": e.kind() })
}

/// The payload of a compressed message after Rust decompresses it (ADR-015).
fn decompressed(message: &[u8]) -> Value {
    let mut r = match protocol::codec::MessageReader::new(message, 4) {
        Ok(r) => r,
        Err(e) => return error(&e),
    };
    match r
        .decompress()
        .and_then(|()| r.bytes(i32::try_from(r.remaining()).unwrap_or(0)))
    {
        Ok(payload) => Value::String(hex(&payload)),
        Err(e) => error(&e),
    }
}

fn json_or_error<T: serde::Serialize>(r: Result<T, protocol::ProtocolError>) -> Value {
    match r {
        Ok(v) => serde_json::to_value(v).unwrap_or_default(),
        Err(e) => error(&e),
    }
}

/// Like `check`, for a file that mixes functions: `run` gets each case's `fn` too.
fn check_fn(name: &str, run: impl Fn(&str, &[Value]) -> Value) {
    let all = cases(name);
    let failed: Vec<String> = all
        .iter()
        .filter_map(|case| {
            let f = case["fn"].as_str()?;
            let got = run(f, case["args"].as_array()?);
            (got != case["out"]).then(|| {
                format!(
                    "{f} {}
  want {}
  got  {got}",
                    case["args"], case["out"]
                )
            })
        })
        .collect();
    assert!(all.len() > 50, "{name}: only {} cases", all.len());
    assert!(
        failed.is_empty(),
        "{name}: {}/{} differ:
{}",
        failed.len(),
        all.len(),
        failed.join(
            "
"
        )
    );
}

#[test]
fn protocol_matches_csharp() {
    use protocol::messages as m;
    use protocol::server as sv;
    check_fn("protocol.jsonl", |f, args| {
        let s = |i: usize| args[i].as_str().unwrap_or_default();
        let int =
            |i: usize| i32::try_from(args[i].as_i64().unwrap_or_default()).unwrap_or_default();
        let b = |i: usize| args[i].as_bool().unwrap_or_default();
        let bytes = |r: Result<Vec<u8>, protocol::ProtocolError>| match r {
            Ok(b) => Value::String(hex(&b)),
            Err(e) => error(&e),
        };
        match f {
            "login_request" => bytes(m::login_request(int(0), s(1), s(2))),
            "peer_init" => bytes(m::peer_init(s(0), s(1), int(2))),
            "pierce_firewall" => bytes(m::pierce_firewall(int(0))),
            "peer_init_parse" => {
                serde_json::to_value(m::try_parse_peer_init(&unhex(s(0)))).unwrap_or_default()
            }
            "login_response" => match m::login_response(&unhex(s(0))) {
                Ok(r) => serde_json::json!([
                    r.succeeded,
                    r.message,
                    r.ip_address.map(|ip| ip.to_string()),
                    r.hash,
                    r.is_supporter
                ]),
                Err(e) => error(&e),
            },
            "search_response_encode" => match serde_json::from_value(args[0].clone()) {
                Ok(r) => match m::encode_search_response(&r) {
                    Ok(b) => decompressed(&b),
                    Err(e) => error(&e),
                },
                Err(e) => Value::String(format!("bad case: {e}")),
            },
            "browse_response_encode" => match serde_json::from_value(args[0].clone()) {
                Ok(r) => match m::encode_browse_response(&r) {
                    Ok(b) => decompressed(&b),
                    Err(e) => error(&e),
                },
                Err(e) => Value::String(format!("bad case: {e}")),
            },
            "search_response_parse" => json_or_error(m::parse_search_response(&unhex(s(0)))),
            "browse_response_parse" => json_or_error(m::parse_browse_response(&unhex(s(0)))),
            "transfer_request" => bytes(m::transfer_request(
                int(0),
                int(1),
                s(2),
                args[3].as_i64().unwrap_or_default(),
                b(4),
                b(5),
            )),
            "transfer_request_parse" => json_or_error(m::parse_transfer_request(&unhex(s(0)))),
            "transfer_response_allowed" => bytes(m::transfer_response_allowed(
                int(0),
                args[1].as_i64().unwrap_or_default(),
            )),
            "transfer_response_denied" => bytes(m::transfer_response_denied(int(0), s(1))),
            "transfer_response_parse" => match m::parse_transfer_response(&unhex(s(0))) {
                Ok(t) => serde_json::json!([t.token, t.is_allowed, t.file_size, t.message]),
                Err(e) => error(&e),
            },
            "queue_download" => bytes(m::queue_download(s(0))),
            "queue_download_parse" => {
                json_or_error(m::parse_queue_download(&unhex(s(0))).map(|f| [f]))
            }
            "place_in_queue_request" => bytes(m::place_in_queue_request(s(0), b(1), b(2))),
            "place_in_queue_request_parse" => json_or_error(
                m::parse_place_in_queue_request(&unhex(s(0)))
                    .map(|f| serde_json::json!([f, false, false])),
            ),
            "place_in_queue_response" => bytes(m::place_in_queue_response(s(0), int(1))),
            "place_in_queue_response_parse" => {
                json_or_error(m::parse_place_in_queue_response(&unhex(s(0))))
            }
            "upload_denied" => bytes(m::upload_denied(s(0), s(1))),
            "upload_denied_parse" => json_or_error(m::parse_upload_denied(&unhex(s(0)))),
            "upload_failed" => bytes(m::upload_failed(s(0))),
            "upload_failed_parse" => {
                json_or_error(m::parse_upload_failed(&unhex(s(0))).map(|f| [f]))
            }
            "browse_request" => bytes(m::browse_request()),
            "user_info_request" => bytes(m::user_info_request()),
            "peer_search_request_parse" => {
                json_or_error(m::parse_peer_search_request(&unhex(s(0))))
            }
            "folder_contents_request" => bytes(m::folder_contents_request(int(0), s(1), b(2))),
            "folder_contents_request_parse" => json_or_error(
                m::parse_folder_contents_request(&unhex(s(0)))
                    .map(|(t, d)| serde_json::json!([t, d, false])),
            ),
            "folder_contents_response_encode" => {
                match serde_json::from_value::<Vec<protocol::types::Directory>>(args[2].clone()) {
                    Ok(dirs) => match m::folder_contents_response(int(0), s(1), &dirs) {
                        Ok(b) => decompressed(&b),
                        Err(e) => error(&e),
                    },
                    Err(e) => Value::String(format!("bad case: {e}")),
                }
            }
            "folder_contents_response_parse" => {
                json_or_error(m::parse_folder_contents_response(&unhex(s(0))))
            }
            "user_info_encode" => bytes(m::user_info_response(&m::UserInfo {
                description: s(0).to_owned(),
                upload_slots: int(1),
                queue_length: int(2),
                has_free_upload_slot: b(3),
                picture: args[4].as_str().map(unhex),
            })),
            "user_info_parse" => match m::parse_user_info_response(&unhex(s(0))) {
                Ok(u) => serde_json::json!([
                    u.description,
                    u.picture.is_some(),
                    u.picture.as_deref().map(hex),
                    u.upload_slots,
                    u.queue_length,
                    u.has_free_upload_slot
                ]),
                Err(e) => error(&e),
            },
            "dist_branch_level" => bytes(m::distributed::branch_level(int(0))),
            "dist_child_depth" => bytes(m::distributed::child_depth(int(0))),
            "dist_ping_response" => bytes(m::distributed::ping_response(int(0))),
            "dist_branch_root" => bytes(m::distributed::branch_root(s(0))),
            "dist_search_request" => bytes(m::distributed::search_request(s(0), int(1), s(2))),
            "dist_ping_request" => bytes(m::distributed::ping_request()),
            "dist_branch_level_parse" => {
                json_or_error(m::distributed::parse_branch_level(&unhex(s(0))).map(|v| [v]))
            }
            "dist_child_depth_parse" => {
                json_or_error(m::distributed::parse_child_depth(&unhex(s(0))).map(|v| [v]))
            }
            "dist_ping_response_parse" => {
                json_or_error(m::distributed::parse_ping_response(&unhex(s(0))).map(|v| [v]))
            }
            "dist_branch_root_parse" => {
                json_or_error(m::distributed::parse_branch_root(&unhex(s(0))).map(|v| [v]))
            }
            "dist_ping_request_parse" => json_or_error(
                m::distributed::parse_ping_request(&unhex(s(0))).map(|()| Vec::<i32>::new()),
            ),
            "dist_search_request_parse" => {
                json_or_error(m::distributed::parse_search_request(&unhex(s(0))))
            }
            "AcceptChildrenCommand" => bytes(sv::accept_children(b(0))),
            "HaveNoParentsCommand" => bytes(sv::have_no_parents(b(0))),
            "PrivateRoomToggle" => bytes(sv::private_room_toggle(b(0))),
            "AcknowledgePrivateMessageCommand" => bytes(sv::acknowledge_private_message(int(0))),
            "AcknowledgePrivilegeNotificationCommand" => {
                bytes(sv::acknowledge_privilege_notification(int(0)))
            }
            "BranchLevelCommand" => bytes(sv::branch_level(int(0))),
            "ChildDepthCommand" => bytes(sv::child_depth(int(0))),
            "SendUploadSpeedCommand" => bytes(sv::send_upload_speed(int(0))),
            "SetSharedCountsCommand" => bytes(sv::set_shared_counts(int(0), int(1))),
            "SetListenPortCommand" => bytes(sv::set_listen_port(int(0))),
            "SetOnlineStatusCommand" => bytes(sv::set_online_status(int(0))),
            "BranchRootCommand" => bytes(sv::branch_root(s(0))),
            "HatedInterestAddCommand" => bytes(sv::hated_interest_add(s(0))),
            "HatedInterestRemoveCommand" => bytes(sv::hated_interest_remove(s(0))),
            "LeaveRoomRequest" => bytes(sv::leave_room(s(0))),
            "LikedInterestAddCommand" => bytes(sv::liked_interest_add(s(0))),
            "LikedInterestRemoveCommand" => bytes(sv::liked_interest_remove(s(0))),
            "PrivateRoomDropMembershipCommand" => bytes(sv::private_room_drop_membership(s(0))),
            "PrivateRoomDropOwnershipCommand" => bytes(sv::private_room_drop_ownership(s(0))),
            "UnwatchUserCommand" => bytes(sv::unwatch_user(s(0))),
            "UserAddressRequest" => bytes(sv::user_address(s(0))),
            "UserPrivilegesRequest" => bytes(sv::user_privileges(s(0))),
            "UserStatisticsRequest" => bytes(sv::user_statistics(s(0))),
            "UserStatusRequest" => bytes(sv::user_status(s(0))),
            "WatchUserRequest" => bytes(sv::watch_user(s(0))),
            "NewPassword" => bytes(sv::new_password(s(0))),
            "PrivateMessageCommand" => bytes(sv::private_message(s(0), s(1))),
            "RoomMessageCommand" => bytes(sv::room_message(s(0), s(1))),
            "SetRoomTickerCommand" => bytes(sv::set_room_ticker(s(0), s(1))),
            "PrivateRoomAddOperator" => bytes(sv::private_room_add_operator(s(0), s(1))),
            "PrivateRoomAddUser" => bytes(sv::private_room_add_user(s(0), s(1))),
            "PrivateRoomRemoveOperator" => bytes(sv::private_room_remove_operator(s(0), s(1))),
            "PrivateRoomRemoveUser" => bytes(sv::private_room_remove_user(s(0), s(1))),
            "ConnectToPeerRequest" => bytes(sv::connect_to_peer(int(0), s(1), s(2))),
            "GivePrivilegesCommand" => bytes(sv::give_privileges(s(0), int(1))),
            "JoinRoomRequest" => bytes(sv::join_room(s(0), b(1))),
            "RoomSearchRequest" => bytes(sv::room_search(s(0), s(1), int(2))),
            "UserSearchRequest" => bytes(sv::user_search(s(0), s(1), int(2))),
            "SearchRequest" => bytes(sv::search(s(0), int(1))),
            "WishlistSearchRequest" => bytes(sv::wishlist_search(s(0), int(1))),
            "CannotConnect" => bytes(sv::cannot_connect(int(0), args[1].as_str())),
            "CheckPrivilegesRequest" => bytes(sv::check_privileges()),
            "RoomListRequest" => bytes(sv::room_list()),
            "StartPublicChatCommand" => bytes(sv::start_public_chat()),
            "StopPublicChatCommand" => bytes(sv::stop_public_chat()),
            "ServerPing" => bytes(sv::server_ping()),
            "ParentsIPCommand" => bytes(sv::parents_ip(
                args[0].as_str().and_then(|ip| ip.parse().ok()),
            )),
            "parse_CannotConnect" => json_or_error(sv::parse_cannot_connect(&unhex(s(0)))),
            "parse_CannotJoinRoomNotification" => {
                json_or_error(sv::parse_cannot_join_room(&unhex(s(0))))
            }
            "parse_ConnectToPeerResponse" => json_or_error(sv::parse_connect_to_peer(&unhex(s(0)))),
            "parse_ExcludedSearchPhrasesNotification" => {
                json_or_error(sv::parse_excluded_search_phrases(&unhex(s(0))))
            }
            "parse_GlobalMessageNotification" => {
                json_or_error(sv::parse_global_message(&unhex(s(0))))
            }
            "parse_IntegerResponse" => json_or_error(sv::parse_integer_response(&unhex(s(0)))),
            "parse_StringResponse" => json_or_error(sv::parse_string_response(&unhex(s(0)))),
            "parse_JoinRoomResponse" => json_or_error(sv::parse_join_room(&unhex(s(0)))),
            "parse_LeaveRoomResponse" => json_or_error(sv::parse_leave_room(&unhex(s(0)))),
            "parse_NetInfoNotification" => json_or_error(sv::parse_net_info(&unhex(s(0)))),
            "parse_NewPassword" => json_or_error(sv::parse_new_password(&unhex(s(0)))),
            "parse_PrivateMessageNotification" => {
                json_or_error(sv::parse_private_message(&unhex(s(0))))
            }
            "parse_PrivateRoomAddOperator" => {
                json_or_error(sv::parse_private_room_add_operator(&unhex(s(0))))
            }
            "parse_PrivateRoomAddUser" => {
                json_or_error(sv::parse_private_room_add_user(&unhex(s(0))))
            }
            "parse_PrivateRoomRemoveOperator" => {
                json_or_error(sv::parse_private_room_remove_operator(&unhex(s(0))))
            }
            "parse_PrivateRoomRemoveUser" => {
                json_or_error(sv::parse_private_room_remove_user(&unhex(s(0))))
            }
            "parse_PrivateRoomOwnedListNotification" => {
                json_or_error(sv::parse_private_room_owned(&unhex(s(0))))
            }
            "parse_PrivateRoomUserListNotification" => {
                json_or_error(sv::parse_private_room_users(&unhex(s(0))))
            }
            "parse_PrivateRoomToggle" => json_or_error(sv::parse_private_room_toggle(&unhex(s(0)))),
            "parse_PrivilegeNotification" => {
                json_or_error(sv::parse_privilege_notification(&unhex(s(0))))
            }
            "parse_PrivilegedUserListNotification" => {
                json_or_error(sv::parse_privileged_users(&unhex(s(0))))
            }
            "parse_PrivilegedUserNotification" => {
                json_or_error(sv::parse_privileged_user(&unhex(s(0))))
            }
            "parse_PublicChatMessageNotification" => {
                json_or_error(sv::parse_public_chat(&unhex(s(0))))
            }
            "parse_RoomListResponseFactory" => json_or_error(sv::parse_room_list(&unhex(s(0)))),
            "parse_RoomMessageNotification" => json_or_error(sv::parse_room_message(&unhex(s(0)))),
            "parse_RoomTickerAddedNotification" => {
                json_or_error(sv::parse_room_ticker_added(&unhex(s(0))))
            }
            "parse_RoomTickerListNotification" => {
                json_or_error(sv::parse_room_tickers(&unhex(s(0))))
            }
            "parse_RoomTickerRemovedNotification" => {
                json_or_error(sv::parse_room_ticker_removed(&unhex(s(0))))
            }
            "parse_ServerSearchRequest" => {
                json_or_error(sv::parse_server_search_request(&unhex(s(0))))
            }
            "parse_UserAddressResponse" => json_or_error(sv::parse_user_address(&unhex(s(0)))),
            "parse_UserJoinedRoomNotification" => {
                json_or_error(sv::parse_user_joined_room(&unhex(s(0))))
            }
            "parse_UserLeftRoomNotification" => {
                json_or_error(sv::parse_user_left_room(&unhex(s(0))))
            }
            "parse_UserPrivilegeResponse" => json_or_error(sv::parse_user_privileges(&unhex(s(0)))),
            "parse_UserStatisticsResponseFactory" => {
                json_or_error(sv::parse_user_statistics(&unhex(s(0))))
            }
            "parse_UserStatusResponseFactory" => json_or_error(sv::parse_user_status(&unhex(s(0)))),
            "parse_WatchUserResponse" => json_or_error(sv::parse_watch_user(&unhex(s(0)))),
            "parse_ServerPing" => {
                json_or_error(sv::parse_server_ping(&unhex(s(0))).map(|()| serde_json::json!({})))
            }
            other => Value::String(format!("no port for {other}")),
        }
    });
}
