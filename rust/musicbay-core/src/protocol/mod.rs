// <copyright file="mod.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported the Soulseek.NET message layer to Rust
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

//! Port of the Soulseek.NET message layer (`Seeker/Soulseek.NET-master/src/Messaging/`).

pub mod codec;
pub mod messages;
pub mod server;
pub mod types;

/// The exceptions Soulseek.NET throws while building or reading messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    /// `MessageException`: the code does not match the message being read.
    Message(String),
    /// `MessageReadException`: a read past the end of the payload.
    Read(String),
    /// `MessageCompressionException`: zlib failed.
    Compression(String),
    /// `ArgumentOutOfRangeException`: a message too short to hold its code, or a negative length.
    ArgumentOutOfRange(String),
    /// `InvalidOperationException`: building without a code, compressing an empty payload.
    InvalidOperation(String),
}

impl ProtocolError {
    /// The C# exception type this error stands for.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Message(_) => "MessageException",
            Self::Read(_) => "MessageReadException",
            Self::Compression(_) => "MessageCompressionException",
            Self::ArgumentOutOfRange(_) => "ArgumentOutOfRangeException",
            Self::InvalidOperation(_) => "InvalidOperationException",
        }
    }
}

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (Self::Message(m)
        | Self::Read(m)
        | Self::Compression(m)
        | Self::ArgumentOutOfRange(m)
        | Self::InvalidOperation(m)) = self;
        write!(f, "{}: {m}", self.kind())
    }
}

impl std::error::Error for ProtocolError {}
