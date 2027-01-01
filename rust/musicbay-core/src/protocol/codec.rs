// <copyright file="codec.rs" company="JP Dillingham">
//     Copyright (c) JP Dillingham.
//
//     Copyright (c) 2021-2026 Jack Bonadies
//     Modified: added per-folder and per-file Latin-1 string encoding
//
//     Copyright (c) 2026 MusicBay contributors
//     Modified: ported MessageBuilder.cs, MessageReader.cs and their extensions to Rust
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

//! The Soulseek wire format: a little-endian `i32` length, a code (1 byte for initialization
//! messages, 4 for server, peer and distributed ones), then the payload.

use super::ProtocolError;
use super::types::{Directory, File};
use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use std::io::{Read, Write};

/// Builds one message. Port of `MessageBuilder`.
#[derive(Default)]
pub struct MessageBuilder {
    code: Vec<u8>,
    payload: Vec<u8>,
}

/// A builder whose payload is compressed: nothing more can be written, only built.
pub struct Compressed(MessageBuilder);

impl Compressed {
    pub fn build(self) -> Result<Vec<u8>, ProtocolError> {
        self.0.build()
    }
}

impl MessageBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// A 4-byte code (server, peer).
    pub fn code(mut self, code: i32) -> Self {
        self.code = code.to_le_bytes().to_vec();
        self
    }

    /// A 1-byte code (initialization, distributed).
    pub fn code_byte(mut self, code: u8) -> Self {
        self.code = vec![code];
        self
    }

    pub fn byte(self, value: u8) -> Self {
        self.bytes(&[value])
    }

    pub fn bytes(mut self, bytes: &[u8]) -> Self {
        self.payload.extend_from_slice(bytes);
        self
    }

    pub fn int(self, value: i32) -> Self {
        self.bytes(&value.to_le_bytes())
    }

    pub fn long(self, value: i64) -> Self {
        self.bytes(&value.to_le_bytes())
    }

    /// A UTF-8 string with its byte length first.
    pub fn string(self, value: &str) -> Self {
        let len = i32::try_from(value.len()).unwrap_or(i32::MAX);
        self.int(len).bytes(value.as_bytes())
    }

    /// `WriteString(value, attemptLatin1File, attemptLatin1Folder)`: re-encodes a name the way the
    /// peer sent it, so it gets back the same bytes. With one flag, the folder part (up to and with
    /// the last `\`) and the file part are encoded apart. If a part does not fit ISO-8859-1, the
    /// whole string goes as UTF-8.
    pub fn string_latin1(self, value: &str, latin1_file: bool, latin1_folder: bool) -> Self {
        fn latin1(s: &str) -> Option<Vec<u8>> {
            s.chars().map(|c| u8::try_from(u32::from(c)).ok()).collect()
        }
        let encoded = match (latin1_file, latin1_folder) {
            (false, false) => None,
            (true, true) => latin1(value),
            _ => {
                let split = value.rfind('\\').map_or(0, |i| i + 1);
                let (folder, file) = value.split_at(split);
                let part = |s: &str, as_latin1: bool| {
                    if as_latin1 {
                        latin1(s)
                    } else {
                        Some(s.as_bytes().to_vec())
                    }
                };
                part(folder, latin1_folder)
                    .zip(part(file, latin1_file))
                    .map(|(mut a, b)| {
                        a.extend(b);
                        a
                    })
            }
        };
        match encoded {
            Some(bytes) => self
                .int(i32::try_from(bytes.len()).unwrap_or(i32::MAX))
                .bytes(&bytes),
            None => self.string(value),
        }
    }

    pub fn file(mut self, file: &File) -> Self {
        // (byte)file.Code in C#: the low byte
        self = self
            .byte(file.code as u8)
            .string(&file.filename)
            .long(file.size)
            .string(&file.extension)
            .int(i32::try_from(file.attributes.len()).unwrap_or(i32::MAX));
        for [kind, value] in &file.attributes {
            self = self.int(*kind).int(*value);
        }
        self
    }

    pub fn directory(mut self, directory: &Directory) -> Self {
        self = self
            .string(&directory.name)
            .int(i32::try_from(directory.files.len()).unwrap_or(i32::MAX));
        for file in &directory.files {
            self = self.file(file);
        }
        self
    }

    /// zlib-compresses the payload. The bytes may differ from Soulseek.NET's own zlib port,
    /// but they decompress to the same payload (ADR-015).
    pub fn compress(mut self) -> Result<Compressed, ProtocolError> {
        if self.payload.is_empty() {
            return Err(ProtocolError::InvalidOperation(
                "Unable to compress an empty message".into(),
            ));
        }
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(&self.payload)
            .and_then(|()| encoder.finish())
            .map(|bytes| self.payload = bytes)
            .map_err(|e| {
                ProtocolError::Compression(format!("Failed to compress the message payload: {e}"))
            })?;
        Ok(Compressed(self))
    }

    pub fn build(self) -> Result<Vec<u8>, ProtocolError> {
        if self.code.is_empty() {
            return Err(ProtocolError::InvalidOperation(
                "Unable to build the message without having set the message Code".into(),
            ));
        }
        let len = i32::try_from(self.code.len() + self.payload.len()).unwrap_or(i32::MAX);
        let mut out = Vec::with_capacity(4 + self.code.len() + self.payload.len());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&self.code);
        out.extend_from_slice(&self.payload);
        Ok(out)
    }
}

/// Reads one message. Port of `MessageReader<T>`; the length field is not checked, as in C#.
pub struct MessageReader<'a> {
    message: &'a [u8],
    code_len: usize,
    payload: std::borrow::Cow<'a, [u8]>,
    position: usize,
    decompressed: bool,
}

/// How a string was decoded: strict UTF-8, or ISO-8859-1 when the bytes are not valid UTF-8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Latin1,
}

impl<'a> MessageReader<'a> {
    /// `code_len` is 1 for initialization messages and 4 for the others.
    pub fn new(message: &'a [u8], code_len: usize) -> Result<Self, ProtocolError> {
        if message.len() < 4 + code_len {
            return Err(ProtocolError::ArgumentOutOfRange(format!(
                "Invalid attempt to initialize MessageReader with byte array of length less than the minimum ({} bytes)",
                4 + code_len
            )));
        }
        Ok(Self {
            message,
            code_len,
            payload: message[4 + code_len..].into(),
            position: 0,
            decompressed: false,
        })
    }

    pub fn code(&self) -> i32 {
        match self.code_len {
            1 => i32::from(self.message[4]),
            // INFALLIBLE: new() checked the message holds 4 + code_len bytes
            _ => i32::from_le_bytes([
                self.message[4],
                self.message[5],
                self.message[6],
                self.message[7],
            ]),
        }
    }

    pub fn has_more_data(&self) -> bool {
        self.position < self.payload.len()
    }

    pub fn remaining(&self) -> usize {
        self.payload.len().saturating_sub(self.position)
    }

    pub fn decompress(&mut self) -> Result<(), ProtocolError> {
        if self.payload.is_empty() {
            return Err(ProtocolError::InvalidOperation(
                "Unable to decompress an empty message".into(),
            ));
        }
        if self.decompressed {
            return Err(ProtocolError::InvalidOperation(
                "The message has already been decompressed".into(),
            ));
        }
        let mut out = Vec::new();
        ZlibDecoder::new(&self.payload[..])
            .read_to_end(&mut out)
            .map_err(|e| {
                ProtocolError::Compression(format!("Failed to decompress the message payload: {e}"))
            })?;
        self.payload = out.into();
        self.decompressed = true;
        Ok(())
    }

    fn take(&mut self, n: usize, what: &str) -> Result<&[u8], ProtocolError> {
        if self.remaining() < n {
            return Err(ProtocolError::Read(format!(
                "Failed to read {what} from position {} of the message",
                self.position
            )));
        }
        let start = self.position;
        self.position += n;
        Ok(&self.payload[start..start + n])
    }

    pub fn byte(&mut self) -> Result<u8, ProtocolError> {
        Ok(self.take(1, "a byte")?[0])
    }

    pub fn int(&mut self) -> Result<i32, ProtocolError> {
        let b = self.take(4, "an integer (4 bytes)")?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn long(&mut self) -> Result<i64, ProtocolError> {
        let b = self.take(8, "a long integer (8 bytes)")?;
        let mut a = [0u8; 8];
        a.copy_from_slice(b);
        Ok(i64::from_le_bytes(a))
    }

    pub fn bytes(&mut self, count: i32) -> Result<Vec<u8>, ProtocolError> {
        // a negative count makes Memory.Slice throw, outside the MessageReadException wrapper
        let count = usize::try_from(count)
            .map_err(|_| ProtocolError::ArgumentOutOfRange("count".into()))?;
        if count > self.remaining() {
            return Err(ProtocolError::Read(
                "Requested bytes extend beyond the length of the message payload".into(),
            ));
        }
        Ok(self.take(count, "bytes")?.to_vec())
    }

    pub fn string(&mut self) -> Result<String, ProtocolError> {
        Ok(self.string_and_encoding()?.0)
    }

    pub fn string_and_encoding(&mut self) -> Result<(String, Encoding), ProtocolError> {
        let len = self.int()?;
        if len >= 0 && len as usize > self.remaining() {
            return Err(ProtocolError::Read(
                "Specified string length extends beyond the length of the message payload".into(),
            ));
        }
        let len =
            usize::try_from(len).map_err(|_| ProtocolError::ArgumentOutOfRange("length".into()))?;
        let bytes = self.take(len, "a string")?;
        Ok(match std::str::from_utf8(bytes) {
            Ok(s) => (s.to_owned(), Encoding::Utf8),
            Err(_) => (
                bytes.iter().map(|b| char::from(*b)).collect(),
                Encoding::Latin1,
            ),
        })
    }

    /// `ReadFile`. A size whose upper 4 bytes are all 0xFF is a 32-bit size that overflowed
    /// (Soulseek NS does this above 2 GB), so only its lower 4 bytes count.
    pub fn file(
        &mut self,
        filename_is_full: bool,
        directory_is_latin1: bool,
    ) -> Result<File, ProtocolError> {
        let code = i32::from(self.byte()?);
        let (filename, encoding) = self.string_and_encoding()?;
        let is_latin1 = encoding == Encoding::Latin1;
        let mut size = self.long()?;
        let extension = self.string()?;
        if size < 0 && (size as u64) >> 32 == 0xFFFF_FFFF {
            size = i64::from(size as u32);
        }
        let count = self.int()?;
        let mut attributes = Vec::new();
        for _ in 0..count.max(0) {
            attributes.push([self.int()?, self.int()?]);
        }
        Ok(File {
            code,
            filename,
            size,
            extension,
            attributes,
            is_latin1,
            is_directory_latin1: (filename_is_full && is_latin1) || directory_is_latin1,
        })
    }

    pub fn files(
        &mut self,
        count: i32,
        filename_is_full: bool,
    ) -> Result<Vec<File>, ProtocolError> {
        (0..count.max(0))
            .map(|_| self.file(filename_is_full, false))
            .collect()
    }

    pub fn directory(&mut self) -> Result<Directory, ProtocolError> {
        let (name, encoding) = self.string_and_encoding()?;
        let is_latin1 = encoding == Encoding::Latin1;
        let count = self.int()?;
        let files = (0..count.max(0))
            .map(|_| self.file(false, is_latin1))
            .collect::<Result<_, _>>()?;
        Ok(Directory {
            name,
            files,
            is_latin1,
        })
    }
}
