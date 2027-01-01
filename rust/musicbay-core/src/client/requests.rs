// <copyright file="requests.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added listener state and transfer lookup methods, Latin-1 encoding parameters, and
//     socket exception handling around the listener
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported the server request methods of SoulseekClient.cs that MusicBay calls to Rust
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

//! The server requests MusicBay makes (ADR-023), with Soulseek.NET's checks, waits and errors.
//! shortcut: no cancellation tokens yet; a request ends by its reply or the message timeout, add one when the C# switch (ADR-019) needs it

use super::server_handler::wait_key;
use super::{ClientError, SoulseekClient, state};
use crate::protocol::ProtocolError;
use crate::protocol::server::{self as sv, code};

pub(super) const USERNAME: &str =
    "The username must not be a null or empty string, or one consisting of only whitespace";
const ROOM: &str =
    "The room name must not be a null or empty string, or one consisting of only whitespace";
// a few C# methods word it "only of whitespace"
pub(super) const USERNAME_ONLY: &str =
    "The username must not be a null or empty string, or one consisting only of whitespace";
const ROOM_ONLY: &str =
    "The room name must not be a null or empty string, or one consisting only of whitespace";
const MESSAGE: &str = "The message must not be a null or empty string";

/// `ArgumentException(message, paramName)`'s message.
fn argument(message: &str, param: &str) -> ClientError {
    ClientError::new(
        "ArgumentException",
        format!("{message} (Parameter '{param}')"),
    )
}

/// `string.IsNullOrWhiteSpace`; .NET's white space is Rust's.
pub(super) fn not_blank(value: &str, message: &str, param: &str) -> Result<(), ClientError> {
    if value.chars().all(char::is_whitespace) {
        Err(argument(message, param))
    } else {
        Ok(())
    }
}

fn not_empty(value: &str, param: &str) -> Result<(), ClientError> {
    if value.is_empty() {
        Err(argument(MESSAGE, param))
    } else {
        Ok(())
    }
}

/// `ArgumentOutOfRangeException(paramName, actualValue, message)`'s message, with
/// `Environment.NewLine`.
fn out_of_range(message: &str, param: &str, value: i32) -> ClientError {
    let nl = if cfg!(windows) { "\r\n" } else { "\n" };
    ClientError::new(
        "ArgumentOutOfRangeException",
        format!("{message} (Parameter '{param}'){nl}Actual value was {value}."),
    )
}

/// `SoulseekClientStates.ToString()`: the set flags, lowest first.
fn state_name(s: u32) -> String {
    const NAMES: [&str; 6] = [
        "Disconnected",
        "Connected",
        "LoggedIn",
        "Connecting",
        "LoggingIn",
        "Disconnecting",
    ];
    let names: Vec<_> = (0..6)
        .filter(|i| s & (1 << i) != 0)
        .map(|i| NAMES[i])
        .collect();
    if names.is_empty() {
        "None".into()
    } else {
        names.join(", ")
    }
}

/// The `catch ... when` of each method: anything but these becomes a `SoulseekClientException`.
pub(super) fn wrap(what: impl FnOnce() -> String) -> impl FnOnce(ClientError) -> ClientError {
    move |e| match e.kind {
        "TimeoutException"
        | "OperationCanceledException"
        | "UserOfflineException"
        | "UserNotFoundException"
        | "NoResponseException"
        | "RoomJoinForbiddenException" => e,
        _ => ClientError::soulseek(format!("{}: {}", what(), e.message)),
    }
}

impl SoulseekClient {
    /// The state check: `connected and logged in to ...` unless `text` says otherwise.
    pub(super) fn require(&self, logging_in_too: bool, text: &str) -> Result<(), ClientError> {
        let s = self.state();
        let mut ok = s & state::LOGGED_IN != 0;
        if logging_in_too {
            ok |= s & state::LOGGING_IN != 0;
        }
        if s & state::CONNECTED != 0 && ok {
            Ok(())
        } else {
            Err(ClientError::new(
                "InvalidOperationException",
                format!(
                    "The server connection must be {text} (currently: {})",
                    state_name(s)
                ),
            ))
        }
    }

    pub(super) fn logged_in(&self, to: &str) -> Result<(), ClientError> {
        self.require(false, &format!("connected and logged in to {to}"))
    }

    /// Writes `bytes`, then waits for the reply on `key` if there is one (the wait starts first,
    /// so a fast reply is not missed).
    pub(super) async fn request(
        &self,
        key: Option<String>,
        bytes: Result<Vec<u8>, ProtocolError>,
    ) -> Result<Vec<u8>, ClientError> {
        let timeout = self.options().message_timeout_ms;
        let wait = key.map(|k| self.inner.waiter.wait(&k, timeout));
        self.write_server(&bytes?).await?;
        match wait {
            Some(w) => w.await,
            None => Ok(Vec::new()),
        }
    }

    /// The four commands C# returns the write task of unwrapped: only building them is wrapped.
    async fn command(
        &self,
        bytes: Result<Vec<u8>, ProtocolError>,
        what: impl FnOnce() -> String,
    ) -> Result<(), ClientError> {
        let bytes = bytes.map_err(|e| wrap(what)(e.into()))?;
        self.write_server(&bytes).await
    }

    pub async fn watch_user(&self, username: &str) -> Result<sv::UserData, ClientError> {
        not_blank(username, USERNAME, "username")?;
        self.logged_in("add users")?;
        let response = async {
            let key = wait_key(code::WATCH_USER, &[username]);
            let bytes = self.request(Some(key), sv::watch_user(username)).await?;
            Ok(sv::parse_watch_user(&bytes)?)
        }
        .await
        .map_err(wrap(|| format!("Failed to watch user {username}")))?;
        match response.user_data {
            Some(data) if response.exists => Ok(data),
            _ => Err(ClientError::new(
                "UserNotFoundException",
                format!("User {username} does not exist"),
            )),
        }
    }

    pub async fn get_user_statistics(
        &self,
        username: &str,
    ) -> Result<sv::UserStatistics, ClientError> {
        not_blank(username, USERNAME, "username")?;
        self.logged_in("fetch user statistics")?;
        async {
            let key = wait_key(code::GET_USER_STATS, &[username]);
            let bytes = self
                .request(Some(key), sv::user_statistics(username))
                .await?;
            Ok(sv::parse_user_statistics(&bytes)?)
        }
        .await
        // the message names our own username, as Soulseek.NET's does
        .map_err(wrap(|| {
            format!(
                "Failed to retrieve statistics for user {}",
                self.username().unwrap_or_default()
            )
        }))
    }

    /// `SetStatusAsync`; `presence` is a `UserPresence` value.
    pub async fn set_status(&self, presence: i32) -> Result<(), ClientError> {
        self.logged_in("set online status")?;
        let name = match presence {
            0 => "Offline".to_owned(),
            1 => "Away".to_owned(),
            2 => "Online".to_owned(),
            other => other.to_string(),
        };
        self.command(sv::set_online_status(presence), || {
            format!("Failed to set user status to {name}")
        })
        .await
    }

    pub async fn set_shared_counts(&self, directories: i32, files: i32) -> Result<(), ClientError> {
        if directories < 0 {
            return Err(out_of_range(
                "The directory count must be equal to or greater than zero",
                "directories",
                directories,
            ));
        }
        if files < 0 {
            return Err(out_of_range(
                "The file count must be equal to or greater than zero",
                "files",
                files,
            ));
        }
        self.logged_in("set shared counts")?;
        self.command(sv::set_shared_counts(directories, files), || {
            format!("Failed to set shared counts to {directories} directories and {files} files")
        })
        .await
    }

    pub async fn set_room_ticker(&self, room: &str, message: &str) -> Result<(), ClientError> {
        not_blank(room, ROOM_ONLY, "roomName")?;
        not_empty(message, "message")?;
        self.logged_in("set chat room tickers")?;
        self.command(sv::set_room_ticker(room, message), || {
            format!("Failed to set chat room ticker in room {room}")
        })
        .await
    }

    /// The state is checked before the speed here, unlike the other methods.
    pub async fn send_upload_speed(&self, speed: i32) -> Result<(), ClientError> {
        self.logged_in("set upload speed")?;
        if speed <= 0 {
            return Err(ClientError::new(
                "ArgumentOutOfRangeException",
                "The upload speed must be greater than zero (Parameter 'speed')",
            ));
        }
        self.command(sv::send_upload_speed(speed), || {
            "Failed to set upload speed".into()
        })
        .await
    }

    pub async fn send_room_message(&self, room: &str, message: &str) -> Result<(), ClientError> {
        not_blank(room, ROOM_ONLY, "roomName")?;
        not_empty(message, "message")?;
        self.logged_in("send a chat room message")?;
        self.request(None, sv::room_message(room, message))
            .await
            .map(drop)
            .map_err(wrap(|| format!("Failed to send message to room {room}")))
    }

    pub async fn send_private_message(
        &self,
        username: &str,
        message: &str,
    ) -> Result<(), ClientError> {
        not_blank(username, USERNAME_ONLY, "username")?;
        not_empty(message, "message")?;
        self.logged_in("send a private message")?;
        self.request(None, sv::private_message(username, message))
            .await
            .map(drop)
            .map_err(wrap(|| {
                format!("Failed to send private message to user {username}")
            }))
    }

    /// The private room member and moderator requests: their reply repeats room and user.
    async fn room_user_request(
        &self,
        room: &str,
        username: &str,
        to: &str,
        reply: i32,
        bytes: Result<Vec<u8>, ProtocolError>,
        what: String,
    ) -> Result<(), ClientError> {
        not_blank(room, ROOM, "roomName")?;
        not_blank(username, USERNAME, "username")?;
        self.logged_in(to)?;
        self.request(Some(wait_key(reply, &[room, username])), bytes)
            .await
            .map(drop)
            .map_err(wrap(|| what))
    }

    pub async fn add_private_room_member(&self, room: &str, user: &str) -> Result<(), ClientError> {
        self.room_user_request(
            room,
            user,
            "add members to private rooms",
            code::PRIVATE_ROOM_ADD_USER,
            sv::private_room_add_user(room, user),
            format!("Failed to add user {user} as member of private room {room}"),
        )
        .await
    }

    pub async fn remove_private_room_member(
        &self,
        room: &str,
        user: &str,
    ) -> Result<(), ClientError> {
        self.room_user_request(
            room,
            user,
            "remove users from private rooms",
            code::PRIVATE_ROOM_REMOVE_USER,
            sv::private_room_remove_user(room, user),
            format!("Failed to remove user {user} as member of private room {room}"),
        )
        .await
    }

    pub async fn add_private_room_moderator(
        &self,
        room: &str,
        user: &str,
    ) -> Result<(), ClientError> {
        self.room_user_request(
            room,
            user,
            "add moderators to private rooms",
            code::PRIVATE_ROOM_ADD_OPERATOR,
            sv::private_room_add_operator(room, user),
            format!("Failed to add user {user} as moderator of private room {room}"),
        )
        .await
    }

    pub async fn remove_private_room_moderator(
        &self,
        room: &str,
        user: &str,
    ) -> Result<(), ClientError> {
        self.room_user_request(
            room,
            user,
            "remove moderators from private rooms",
            code::PRIVATE_ROOM_REMOVE_OPERATOR,
            sv::private_room_remove_operator(room, user),
            format!("Failed to remove user {user} as moderator of private room {room}"),
        )
        .await
    }

    /// Dropping membership or ownership both end with the server's PrivateRoomRemoved.
    async fn drop_private_room(
        &self,
        room: &str,
        what: &str,
        bytes: Result<Vec<u8>, ProtocolError>,
    ) -> Result<(), ClientError> {
        not_blank(room, ROOM, "roomName")?;
        self.logged_in(&format!("drop private room {what}"))?;
        self.request(Some(wait_key(code::PRIVATE_ROOM_REMOVED, &[room])), bytes)
            .await
            .map(drop)
            .map_err(wrap(|| {
                format!("Failed to drop {what} of private room {room}")
            }))
    }

    pub async fn drop_private_room_membership(&self, room: &str) -> Result<(), ClientError> {
        self.drop_private_room(room, "membership", sv::private_room_drop_membership(room))
            .await
    }

    pub async fn drop_private_room_ownership(&self, room: &str) -> Result<(), ClientError> {
        self.drop_private_room(room, "ownership", sv::private_room_drop_ownership(room))
            .await
    }

    pub async fn leave_room(&self, room: &str) -> Result<(), ClientError> {
        not_blank(room, ROOM, "roomName")?;
        self.logged_in("leave a chat room")?;
        self.request(Some(wait_key(code::LEAVE_ROOM, &[room])), sv::leave_room(room))
            .await
            .map(drop)
            .map_err(|e| no_response(e, &format!("The server didn't respond to the request to leave chat room {room}.  This probably indicates that the room is not joined.")))
            .map_err(wrap(|| format!("Failed to leave chat room {room}")))
    }

    /// The server answers a forbidden room with CannotJoinRoom, and an already joined one not
    /// at all.
    pub async fn join_room(
        &self,
        room: &str,
        is_private: bool,
    ) -> Result<sv::RoomData, ClientError> {
        not_blank(room, ROOM, "roomName")?;
        self.logged_in("join a chat room")?;
        async {
            let key = wait_key(code::JOIN_ROOM, &[room]);
            let bytes = self.request(Some(key), sv::join_room(room, is_private)).await
                .map_err(|e| no_response(e, &format!("The server didn't respond to the request to join chat room {room}. This probably indicates that the room is already joined.")))?;
            Ok(sv::parse_join_room(&bytes)?)
        }
        .await
        .map_err(wrap(|| format!("Failed to join chat room {room}")))
    }

    pub async fn grant_user_privileges(
        &self,
        username: &str,
        days: i32,
    ) -> Result<(), ClientError> {
        not_blank(username, USERNAME, "username")?;
        if days <= 0 {
            return Err(argument(
                "The number of days granted must be greater than zero",
                "days",
            ));
        }
        self.logged_in("grant user privileges")?;
        self.request(None, sv::give_privileges(username, days))
            .await
            .map(drop)
            .map_err(wrap(|| {
                format!("Failed to grant {days} days of privileges to {username}")
            }))
    }

    pub async fn get_room_list(&self) -> Result<sv::RoomList, ClientError> {
        self.logged_in("fetch the list of chat rooms")?;
        async {
            let bytes = self
                .request(Some(wait_key(code::ROOM_LIST, &[])), sv::room_list())
                .await?;
            Ok(sv::parse_room_list(&bytes)?)
        }
        .await
        .map_err(wrap(|| {
            "Failed to fetch the list of chat rooms from the server".into()
        }))
    }

    /// The seconds of privileges left.
    pub async fn get_privileges(&self) -> Result<i32, ClientError> {
        self.require(false, "Connected and LoggedIn to check privileges")?;
        async {
            let bytes = self
                .request(
                    Some(wait_key(code::CHECK_PRIVILEGES, &[])),
                    sv::check_privileges(),
                )
                .await?;
            Ok(sv::parse_integer_response(&bytes)?)
        }
        .await
        .map_err(wrap(|| "Failed to get privileges".into()))
    }

    /// The server echoes the new password.
    pub async fn change_password(&self, password: &str) -> Result<(), ClientError> {
        not_blank(
            password,
            "The password must not be a null or empty string, or one consisting only of whitespace",
            "password",
        )?;
        self.require(false, "connected and logged in change a password")?;
        let echoed = async {
            let bytes = self
                .request(
                    Some(wait_key(code::NEW_PASSWORD, &[])),
                    sv::new_password(password),
                )
                .await?;
            Ok(sv::parse_new_password(&bytes)?.password)
        }
        .await
        .map_err(wrap(|| "Failed to change password".into()))?;
        // shortcut: C# compares with the current culture, which also equates ignorable and canonically equivalent characters; ordinal differs only for those, use ICU collation if a server ever echoes such a password
        if echoed == password {
            Ok(())
        } else {
            Err(ClientError::soulseek(
                "Probably failed to change password; the response from the server doesn't match the specified password",
            ))
        }
    }

    pub async fn acknowledge_private_message(&self, id: i32) -> Result<(), ClientError> {
        if id < 0 {
            return Err(argument(
                "The private message ID must be greater than zero",
                "privateMessageId",
            ));
        }
        self.require(
            true,
            "connected and (logged in / logging in) to acknowledge private messages",
        )?;
        self.request(None, sv::acknowledge_private_message(id))
            .await
            .map(drop)
            .map_err(wrap(|| {
                format!("Failed to acknowledge private message with ID {id}")
            }))
    }
}

/// A join or leave that gets no reply is a `NoResponseException`.
fn no_response(e: ClientError, message: &str) -> ClientError {
    if e.kind == "TimeoutException" {
        ClientError::new("NoResponseException", message)
    } else {
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_names_match_dotnet_flags() {
        assert_eq!(state_name(0), "None");
        assert_eq!(state_name(state::DISCONNECTED), "Disconnected");
        assert_eq!(
            state_name(state::CONNECTED | state::LOGGING_IN),
            "Connected, LoggingIn"
        );
    }

    #[test]
    fn wait_keys_join_parts_with_colons() {
        assert_eq!(wait_key(14, &["room"]), "14:room");
        assert_eq!(wait_key(64, &[]), "64");
        assert_eq!(wait_key(134, &["club", "a"]), "134:club:a");
    }
}
