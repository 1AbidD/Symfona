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

//! Port of `SearchFilter.ParseFilterString` (`Common/Search/SearchFilter.cs`), which
//! `Common/Filtering/TextFilter.cs` calls.

use crate::dotnet::parse_int;
use serde::Serialize;

/// The parsed fields of `FilterSpecialFlags`. `FormatFilter` is not set by parsing.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct SpecialFlags {
    pub contains_special_flags: bool,
    pub min_folders_in_file: i32,
    pub min_file_size_mb: i32,
    pub min_bit_rate_kbs: i32,
    pub is_vbr: bool,
    pub is_cbr: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct ParsedFilter {
    pub words_to_avoid: Vec<String>,
    pub words_to_include: Vec<String>,
    pub flags: Option<SpecialFlags>,
}

/// Splits on single spaces, so empty words are kept, as in the C#. A `-word` is avoided; with
/// `supports_special_flags`, `mbr:`, `mfs:`, `mfif:` (and long forms), `isvbr` and `iscbr` set flags.
pub fn parse_filter_string(filter: &str, supports_special_flags: bool) -> ParsedFilter {
    let mut out = ParsedFilter {
        flags: supports_special_flags.then(SpecialFlags::default),
        ..ParsedFilter::default()
    };
    for word in filter.split(' ') {
        if let Some(flags) = out.flags.as_mut() {
            // A value that does not parse leaves the field as it was (the C# swallows the exception).
            let value = || word.split(':').nth(1).and_then(parse_int);
            let field = if word.contains("mbr:") || word.contains("minbitrate:") {
                Some(&mut flags.min_bit_rate_kbs)
            } else if word.contains("mfs:") || word.contains("minfilesize:") {
                Some(&mut flags.min_file_size_mb)
            } else if word.contains("mfif:") || word.contains("minfilesinfolder:") {
                Some(&mut flags.min_folders_in_file)
            } else {
                None
            };
            if let Some(field) = field {
                flags.contains_special_flags = true;
                if let Some(v) = value() {
                    *field = v;
                }
                continue;
            }
            if word == "isvbr" || word == "iscbr" {
                flags.contains_special_flags = true;
                if word == "isvbr" {
                    flags.is_vbr = true;
                } else {
                    flags.is_cbr = true;
                }
                continue;
            }
        }
        match word.strip_prefix('-') {
            // a lone '-' is skipped rather than avoiding everything
            Some("") => {}
            Some(rest) => out.words_to_avoid.push(rest.to_owned()),
            None => out.words_to_include.push(word.to_owned()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::parse_filter_string;

    #[test]
    fn splits_and_avoids() {
        let p = parse_filter_string("flac -mp3 - a  b", false);
        assert_eq!(p.words_to_avoid, ["mp3"]);
        assert_eq!(p.words_to_include, ["flac", "a", "", "b"]);
        assert_eq!(p.flags, None);
    }

    #[test]
    fn special_flags_only_when_supported() {
        let p = parse_filter_string("mbr:320 isvbr mfs:bad", true);
        let flags = p.flags.unwrap_or_default();
        assert!(flags.contains_special_flags && flags.is_vbr);
        assert_eq!((flags.min_bit_rate_kbs, flags.min_file_size_mb), (320, 0));
        assert!(p.words_to_include.is_empty());

        let p = parse_filter_string("mbr:320 isvbr", false);
        assert_eq!(p.words_to_include, ["mbr:320", "isvbr"]);
    }
}
