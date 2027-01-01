// <copyright file="types.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added Latin-1 decoding flags to files and directories
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported File.cs, Directory.cs, SearchResponse.cs and BrowseResponse.cs to Rust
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

//! The shared-file data carried by search and browse responses.

use serde::{Deserialize, Serialize};

/// A shared file. `attributes` holds `[FileAttributeType, value]` pairs (bit rate, length, ...).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    pub code: i32,
    pub filename: String,
    pub size: i64,
    pub extension: String,
    pub attributes: Vec<[i32; 2]>,
    /// The filename was not valid UTF-8 and was read as ISO-8859-1.
    pub is_latin1: bool,
    /// The folder part was read as ISO-8859-1.
    pub is_directory_latin1: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Directory {
    pub name: String,
    pub files: Vec<File>,
    pub is_latin1: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResponse {
    pub username: String,
    pub token: i32,
    pub has_free_upload_slot: bool,
    pub upload_speed: i32,
    pub queue_length: i32,
    pub files: Vec<File>,
    pub locked_files: Vec<File>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowseResponse {
    pub directories: Vec<Directory>,
    pub locked_directories: Vec<Directory>,
}
