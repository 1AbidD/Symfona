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

//! C ABI called from C# (ADR-006). Strings come in as UTF-8 pointer plus length, a null
//! pointer meaning a C# `null`. Structured results go out as MessagePack in an [`MbBuffer`]
//! that the caller frees with [`mb_buffer_free`]. A panic never crosses the boundary: it
//! becomes the error code [`MB_ERROR`].

use std::panic::{UnwindSafe, catch_unwind};

pub const MB_OK: i32 = 0;
pub const MB_ERROR: i32 = -1;

/// Bytes owned by Rust, handed to C#.
#[repr(C)]
pub struct MbBuffer {
    pub ptr: *mut u8,
    pub len: usize,
}

/// # Safety
/// `ptr` is null, or points to `len` readable bytes that stay valid for the call.
unsafe fn read_str<'a>(ptr: *const u8, len: usize) -> Result<Option<&'a str>, ()> {
    if ptr.is_null() {
        return Ok(None);
    }
    // SAFETY: the caller guarantees `ptr` points to `len` readable bytes for this call.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).map(Some).map_err(|_| ())
}

fn guard(f: impl FnOnce() -> Result<i32, ()> + UnwindSafe) -> i32 {
    catch_unwind(f)
        .ok()
        .and_then(Result::ok)
        .unwrap_or(MB_ERROR)
}

/// `VersionCompare.IsNewer`: 1 if newer, 0 if not, [`MB_ERROR`] on invalid UTF-8.
///
/// # Safety
/// Each pointer is null or points to its length in readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mb_version_is_newer(
    release: *const u8,
    release_len: usize,
    installed: *const u8,
    installed_len: usize,
) -> i32 {
    guard(|| {
        // SAFETY: forwarded from this function's contract.
        let release = unsafe { read_str(release, release_len) }?;
        // SAFETY: forwarded from this function's contract.
        let installed = unsafe { read_str(installed, installed_len) }?;
        Ok(i32::from(crate::version_compare::is_newer(
            release, installed,
        )))
    })
}

/// `SearchFilter.ParseFilterString`: writes a MessagePack map of
/// [`crate::filter::ParsedFilter`] to `out`. Returns [`MB_OK`] or [`MB_ERROR`].
///
/// # Safety
/// `filter` points to `filter_len` readable bytes; `out` points to a writable [`MbBuffer`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mb_parse_filter_string(
    filter: *const u8,
    filter_len: usize,
    supports_special_flags: bool,
    out: *mut MbBuffer,
) -> i32 {
    if out.is_null() {
        return MB_ERROR;
    }
    guard(|| {
        // SAFETY: forwarded from this function's contract.
        let filter = unsafe { read_str(filter, filter_len) }?.ok_or(())?;
        let parsed = crate::filter::parse_filter_string(filter, supports_special_flags);
        let bytes = rmp_serde::to_vec_named(&parsed).map_err(|_| ())?;
        // SAFETY: `out` is non-null and writable per this function's contract.
        unsafe { out.write(into_buffer(bytes)) };
        Ok(MB_OK)
    })
}

/// `BrowseUtils.IsCurrentSearchMoreRestrictive`: 1 if more restrictive, 0 if not,
/// [`MB_ERROR`] on a null pointer or invalid UTF-8.
///
/// # Safety
/// Each pointer points to its length in readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mb_is_current_search_more_restrictive(
    current: *const u8,
    current_len: usize,
    previous: *const u8,
    previous_len: usize,
) -> i32 {
    guard(|| {
        // SAFETY: forwarded from this function's contract.
        let current = unsafe { read_str(current, current_len) }?.ok_or(())?;
        // SAFETY: forwarded from this function's contract.
        let previous = unsafe { read_str(previous, previous_len) }?.ok_or(())?;
        Ok(i32::from(
            crate::browse::is_current_search_more_restrictive(current, previous),
        ))
    })
}

/// `ChipsHelper.getKeywords`: `input` is MessagePack `[folder_names, parent_folder_names,
/// search_term]`; writes a MessagePack array of [`crate::keywords::Keyword`] maps to `out`.
///
/// # Safety
/// `input` points to `input_len` readable bytes; `out` points to a writable [`MbBuffer`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mb_get_keywords(
    input: *const u8,
    input_len: usize,
    out: *mut MbBuffer,
) -> i32 {
    if input.is_null() || out.is_null() {
        return MB_ERROR;
    }
    guard(|| {
        // SAFETY: `input` is non-null and readable for `input_len` bytes per the contract.
        let bytes = unsafe { std::slice::from_raw_parts(input, input_len) };
        let (folders, parents, term): (Vec<String>, Vec<String>, String) =
            rmp_serde::from_slice(bytes).map_err(|_| ())?;
        let keywords = crate::keywords::get_keywords(&folders, &parents, &term);
        let bytes = rmp_serde::to_vec_named(&keywords).map_err(|_| ())?;
        // SAFETY: `out` is non-null and writable per this function's contract.
        unsafe { out.write(into_buffer(bytes)) };
        Ok(MB_OK)
    })
}

fn into_buffer(bytes: Vec<u8>) -> MbBuffer {
    let boxed = bytes.into_boxed_slice();
    let len = boxed.len();
    MbBuffer {
        ptr: Box::into_raw(boxed).cast(),
        len,
    }
}

/// Frees a buffer returned by this library. A null `ptr` is ignored.
///
/// # Safety
/// `buf` came from this library and is freed only once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mb_buffer_free(buf: MbBuffer) {
    if !buf.ptr.is_null() {
        // SAFETY: `ptr`/`len` came from `into_buffer`'s boxed slice and are freed once.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(buf.ptr, buf.len)) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_through_abi() {
        let (a, b) = ("v0.2.0", "0.1.0");
        // SAFETY: pointers and lengths come from live string slices.
        let r = unsafe { mb_version_is_newer(a.as_ptr(), a.len(), b.as_ptr(), b.len()) };
        assert_eq!(r, 1);
        // SAFETY: null release with zero length is allowed by the contract.
        let r = unsafe { mb_version_is_newer(std::ptr::null(), 0, b.as_ptr(), b.len()) };
        assert_eq!(r, 0);
        let bad = [0xFFu8];
        // SAFETY: pointer and length come from a live array.
        let r = unsafe { mb_version_is_newer(bad.as_ptr(), 1, b.as_ptr(), b.len()) };
        assert_eq!(r, MB_ERROR);
    }

    #[test]
    fn filter_through_abi_round_trips() {
        let f = "flac -mp3 mbr:320";
        let mut out = MbBuffer {
            ptr: std::ptr::null_mut(),
            len: 0,
        };
        // SAFETY: valid string and a live, writable out buffer.
        let r = unsafe { mb_parse_filter_string(f.as_ptr(), f.len(), true, &mut out) };
        assert_eq!(r, MB_OK);
        // SAFETY: `out` was just filled by the library.
        let bytes = unsafe { std::slice::from_raw_parts(out.ptr, out.len) }.to_vec();
        // SAFETY: freed once, after copying.
        unsafe { mb_buffer_free(out) };
        let value: serde_json::Value = rmp_serde::from_slice(&bytes).unwrap_or_default();
        assert_eq!(value["words_to_avoid"], serde_json::json!(["mp3"]));
        assert_eq!(value["words_to_include"], serde_json::json!(["flac"]));
        assert_eq!(value["flags"]["min_bit_rate_kbs"], 320);
    }

    #[test]
    fn keywords_through_abi_round_trips() {
        let input = rmp_serde::to_vec(&(
            vec!["2020 - The Album Name".to_owned()],
            vec!["Music".to_owned()],
            String::new(),
        ))
        .unwrap_or_default();
        let mut out = MbBuffer {
            ptr: std::ptr::null_mut(),
            len: 0,
        };
        // SAFETY: valid input bytes and a live, writable out buffer.
        let r = unsafe { mb_get_keywords(input.as_ptr(), input.len(), &mut out) };
        assert_eq!(r, MB_OK);
        // SAFETY: `out` was just filled by the library.
        let bytes = unsafe { std::slice::from_raw_parts(out.ptr, out.len) }.to_vec();
        // SAFETY: freed once, after copying.
        unsafe { mb_buffer_free(out) };
        let value: serde_json::Value = rmp_serde::from_slice(&bytes).unwrap_or_default();
        assert_eq!(value[0]["display"], "The Album Name");
        assert_eq!(value[1]["display"], "2020");
        assert_eq!(value[0]["variants"], serde_json::Value::Null);

        let garbage = [0xC1u8];
        let mut unused = MbBuffer {
            ptr: std::ptr::null_mut(),
            len: 0,
        };
        // SAFETY: valid pointer and length, writable out buffer.
        let r = unsafe { mb_get_keywords(garbage.as_ptr(), 1, &mut unused) };
        assert_eq!(r, MB_ERROR);
    }

    #[test]
    fn more_restrictive_through_abi() {
        let (c, p) = ("hello -a -b", "hello -a");
        // SAFETY: pointers and lengths come from live string slices.
        let r = unsafe {
            mb_is_current_search_more_restrictive(c.as_ptr(), c.len(), p.as_ptr(), p.len())
        };
        assert_eq!(r, 1);
    }
}
