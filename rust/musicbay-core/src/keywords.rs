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

//! Port of the keyword chips in `Common/Search/ChipsHelper.cs`: `getKeywords`,
//! `AddKeywordsFromFolderName` and `KeywordHelper`.

use crate::dotnet::{
    culture_starts_with, is_digit, list_sort, lower_char, ordinal_ignore_case_key, parse_int,
    substring_from, to_lower_invariant, utf16_len,
};
use indexmap::IndexMap;
use serde::Serialize;
use std::cmp::Ordering;

const MAX_KEYWORD_CHIPS: usize = 11;
const IGNORED_TERMS: [&str; 2] = ["@eaDir", "!!!"]; // @eaDir: NAS storage devices, no meaning
const FOLDER_SEPARATORS: [&str; 9] = ["- ", " -", "{", "}", "[", "]", "(", ")", " _ "];
const KNOWN_AUDIO_FORMATS: [&str; 10] = [
    "MP3", "FLAC", "WAV", "AIFF", "WMA", "AAC", "OGG", "OPUS", "M4A", "MP4",
];
// bare integers that count as a bitrate or sample rate (44.1/48kHz abbreviated)
const KNOWN_BARE_BITRATES: [i32; 11] = [64, 96, 112, 128, 160, 192, 224, 256, 320, 44, 48];

/// One keyword chip: the most common spelling, and every spelling when there is more than one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Keyword {
    pub display: String,
    pub variants: Option<Vec<String>>,
}

/// `ChipsHelper.getKeywords`, given what it reads from each shown response: the folder name and
/// the parent folder name of its first file, in response order.
pub fn get_keywords(
    folder_names: &[String],
    parent_folder_names: &[String],
    search_term: &str,
) -> Vec<Keyword> {
    let mut helper = KeywordHelper::default();
    for folder in folder_names {
        add_keywords_from_folder_name(&mut |t| helper.add_key(t), folder, false);
    }
    for parent in parent_folder_names {
        add_keywords_from_folder_name(&mut |t| helper.vote_if_exists(t), parent, true);
    }
    helper.top_candidates(search_term, MAX_KEYWORD_CHIPS)
}

/// C# `s.Split(separators, StringSplitOptions.RemoveEmptyEntries)`: at each position the first
/// separator in array order that matches wins.
fn split_any<'a>(s: &'a str, separators: &[&str]) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < s.len() {
        if let Some(sep) = separators.iter().find(|sep| s[i..].starts_with(**sep)) {
            if i > start {
                parts.push(&s[start..i]);
            }
            i += sep.len();
            start = i;
        } else {
            i += s[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    if start < s.len() {
        parts.push(&s[start..]);
    }
    parts
}

pub fn add_keywords_from_folder_name(
    add: &mut impl FnMut(&str),
    folder_name: &str,
    ignore_common_parent_names: bool,
) {
    let stripped;
    let mut folder_name = folder_name;
    if culture_starts_with(folder_name, " - ") {
        stripped = substring_from(folder_name, 3);
        folder_name = &stripped;
    }
    let folder_name = folder_name.trim();

    for term in split_any(folder_name, &FOLDER_SEPARATORS) {
        if IGNORED_TERMS.contains(&term) {
            continue;
        }
        let trimmed = term.trim();
        if ignore_common_parent_names
            && should_ignore_parent_folder_term(&get_invariant_key(trimmed))
        {
            continue;
        }

        // Artist_Name-Album_Name-WEB-2021-ESG is its own format
        if is_no_spaces_format(trimmed) {
            for t in split_any(&trimmed.replace('_', " "), &["-"]) {
                add(t.trim());
            }
            continue;
        }

        // in parenthesis are usually attributes, split by ','
        let in_paren = is_in_parenthesis(trimmed, folder_name);
        let date_len = starts_with_year_or_date(trimmed);
        if !in_paren && date_len.is_none() {
            add(trimmed);
            continue;
        }
        let mut rest = trimmed.to_owned();
        if let Some(len) = date_len {
            // the date is ASCII digits and separators, so its UTF-16 length is its byte length
            add(&trimmed[..len]);
            rest = trimmed[len..].trim().to_owned();
            if culture_starts_with(&rest, ", ") || culture_starts_with(&rest, ". ") {
                rest = substring_from(&rest, 2);
            }
        }
        if in_paren {
            for part in split_any(&rest, &[","]) {
                add(part.trim());
            }
        } else {
            add(&rest);
        }
    }
}

pub fn get_invariant_key(key: &str) -> String {
    let key = to_lower_invariant(key)
        .replace("and", "&")
        .replace([',', '\'', '-', '_'], "");
    match key.as_str() {
        "cd1" | "cd 1" | "disc1" => "disc 1".to_owned(),
        "cd2" | "cd 2" | "disc2" => "disc 2".to_owned(),
        "va" | "various artists" | "v.a." => "V.A.".to_owned(),
        _ => key,
    }
}

fn is_common_attribute(key: &str) -> bool {
    matches!(key, "disc 1" | "disc 2" | "2cd" | "cd")
}

fn is_year(s: &str) -> bool {
    parse_int(s).is_some_and(|y| (1900..=2044).contains(&y))
}

fn should_ignore_parent_folder_term(term: &str) -> bool {
    utf16_len(term) == 1
        || matches!(
            term,
            "music"
                | "complete"
                | "@flac"
                | "audio"
                | "mp#"
                | "mp3"
                | "m?sica"
                | "album"
                | "flac albums"
                | "albums"
        )
}

pub fn is_single_file_attribute_type(term: &str) -> bool {
    if term.chars().all(char::is_whitespace) {
        return false;
    }
    let (mut formats, mut modifiers) = (0, 0);
    let mut remaining = term.trim();
    while !remaining.is_empty() {
        let (token, rest) = remaining.split_once([' ', '\t']).unwrap_or((remaining, ""));
        remaining = rest.trim_start();
        if token.is_empty() {
            continue;
        }
        if KNOWN_AUDIO_FORMATS.contains(&ordinal_ignore_case_key(token).as_str()) {
            formats += 1;
        } else if is_bitrate_or_format_modifier(token) {
            modifiers += 1;
        } else {
            return false; // any other token disqualifies the term
        }
    }
    // "mp3 flac" (several formats) is a parent-folder keyword, not a single attribute
    formats <= 1 && formats + modifiers > 0
}

fn eq_ignore_case(chars: &[char], literal: &str) -> bool {
    chars.len() == literal.len()
        && chars
            .iter()
            .zip(literal.chars())
            .all(|(c, l)| lower_char(*c) == l)
}

/// Tokens like 128, 320, 44.1, 1644.1, 16-44.1, 16/44.1, 192k, 320kbps, 44khz, 24bit, v0, cbr, vbr, @320.
/// Counting chars instead of UTF-16 units gives the same answers: a char beyond U+FFFF never
/// matches a digit or a letter of the literals.
fn is_bitrate_or_format_modifier(token: &str) -> bool {
    let t: Vec<char> = token.chars().collect();
    match t.as_slice() {
        [] => return false,
        ['@', digits @ ..] => return !digits.is_empty() && digits.iter().all(|c| is_digit(*c)),
        ['v' | 'V', d] if is_digit(*d) => return true,
        _ => {}
    }
    if ["cbr", "vbr", "kbps", "khz", "bit", "bits"]
        .iter()
        .any(|l| eq_ignore_case(&t, l))
    {
        return true;
    }

    // <digits>[.<digits>][(-|/)<digits>[.<digits>]][unit suffix]
    let mut idx = 0;
    if !consume_digits(&t, &mut idx) {
        return false;
    }
    let leading_end = idx;
    let has_decimal = consume_dot_digits(&t, &mut idx);
    let mut has_pair = false;
    if matches!(t.get(idx), Some('-' | '/')) {
        idx += 1;
        if !consume_digits(&t, &mut idx) {
            return false;
        }
        consume_dot_digits(&t, &mut idx);
        has_pair = true;
    }
    if idx == t.len() {
        // "16-44.1" is clearly audio; a plain integer must be a known bitrate, so "mp3 123" is kept
        return has_pair
            || (!has_decimal
                && parse_int(&t[..leading_end].iter().collect::<String>())
                    .is_some_and(|v| KNOWN_BARE_BITRATES.contains(&v)));
    }
    let suffix = &t[idx..];
    ["k", "kb", "kbps", "khz", "hz", "bit", "bits"]
        .iter()
        .any(|l| eq_ignore_case(suffix, l))
}

fn consume_digits(t: &[char], idx: &mut usize) -> bool {
    let start = *idx;
    while t.get(*idx).is_some_and(|c| is_digit(*c)) {
        *idx += 1;
    }
    *idx > start
}

fn consume_dot_digits(t: &[char], idx: &mut usize) -> bool {
    if t.get(*idx) == Some(&'.') && t.get(*idx + 1).is_some_and(|c| is_digit(*c)) {
        *idx += 1;
        consume_digits(t, idx)
    } else {
        false
    }
}

fn is_in_parenthesis(term: &str, line: &str) -> bool {
    line.contains(&format!("({term})"))
        || line.contains(&format!("[{term}]"))
        || line.contains(&format!("{{{term}}}"))
}

fn is_no_spaces_format(term: &str) -> bool {
    !term.contains(' ') && term.contains('_') && term.contains('-')
}

fn is_special_char(u: u16) -> bool {
    matches!(u, 0x20 | 0x2D | 0x2E | 0x2C) // ' ' '-' '.' ','
}

/// `KeywordHelper.StartsWithYearOrDate`: the length of a leading year (4) or date (10), in UTF-16 units.
pub fn starts_with_year_or_date(line: &str) -> Option<usize> {
    let u: Vec<u16> = line.encode_utf16().collect();
    let parse = |a: usize, b: usize| {
        String::from_utf16(&u[a..b])
            .ok()
            .and_then(|s| parse_int(&s))
    };
    if u.len() < 5
        || !String::from_utf16(&u[..4]).is_ok_and(|y| is_year(&y))
        || !is_special_char(u[4])
    {
        return None;
    }
    if u.len() >= 10
        && is_special_char(u[7])
        && let (Some(month), Some(day)) = (parse(5, 7), parse(8, 10))
    {
        return ((1..=12).contains(&month) && (1..=31).contains(&day)).then_some(10);
    }
    Some(4)
}

#[derive(Default)]
struct KeywordStats {
    invariant_count: u32,
    real_counts: IndexMap<String, u32>, // .NET Dictionary enumerates in insertion order here
}

#[derive(Default)]
struct KeywordHelper {
    stats: IndexMap<String, KeywordStats>,
}

impl KeywordHelper {
    fn vote_if_exists(&mut self, term: &str) {
        if self.stats.contains_key(&get_invariant_key(term)) {
            self.add_key(term);
        }
    }

    fn add_key(&mut self, term: &str) {
        let s = self.stats.entry(get_invariant_key(term)).or_default();
        s.invariant_count += 1;
        *s.real_counts.entry(term.to_owned()).or_default() += 1;
    }

    fn top_candidates(mut self, search_term: &str, top_n: usize) -> Vec<Keyword> {
        // drop keys that shouldn't be candidates at all; weighting is applied at sort time
        let search_invariant = get_invariant_key(search_term);
        self.stats.retain(|key, _| {
            !(is_single_file_attribute_type(key)
                || search_invariant.contains(key.as_str())
                || IGNORED_TERMS.contains(&key.as_str()))
        });
        let mut sorted: Vec<(f64, KeywordStats)> = self
            .stats
            .into_iter()
            .map(|(key, stats)| {
                let weight = if is_year(&key) {
                    0.25
                } else if is_common_attribute(&key) {
                    0.6
                } else {
                    1.0
                };
                (f64::from(stats.invariant_count) * weight, stats)
            })
            .collect();
        list_sort(&mut sorted, &|x, y| {
            y.0.partial_cmp(&x.0).unwrap_or(Ordering::Equal)
        });

        sorted
            .into_iter()
            .take(top_n)
            .map(|(_, stats)| {
                // the first spelling with the highest count
                let mut display = (String::new(), -1);
                for (term, count) in &stats.real_counts {
                    if i64::from(*count) > display.1 {
                        display = (term.clone(), i64::from(*count));
                    }
                }
                let mut seen = Vec::new();
                let mut variants = Vec::new();
                for term in stats.real_counts.keys() {
                    let key = ordinal_ignore_case_key(term);
                    if !seen.contains(&key) {
                        seen.push(key);
                        variants.push(term.clone());
                    }
                }
                Keyword {
                    display: display.0,
                    variants: (variants.len() > 1).then_some(variants),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(folder: &str) -> Vec<String> {
        let mut out = Vec::new();
        add_keywords_from_folder_name(&mut |t| out.push(t.to_owned()), folder, false);
        out
    }

    #[test]
    fn splits_folder_names_like_the_comments_say() {
        // the space between ") (" is a term too, which the C# adds as an empty keyword
        assert_eq!(
            keys("The Album Name (WEB) (2CD)"),
            ["The Album Name", "WEB", "", "2CD"]
        );
        assert_eq!(keys("2020 - The Album Name"), ["2020", "The Album Name"]);
        assert_eq!(
            keys("The Album Name (Label, 2020)"),
            ["The Album Name", "Label", "2020"]
        );
        assert_eq!(
            keys("Artist_Name-Album_Name-WEB-2021-ESG"),
            ["Artist Name", "Album Name", "WEB", "2021", "ESG"]
        );
        assert_eq!(
            keys("Album Name (1994.01.01)"),
            ["Album Name", "1994.01.01"]
        );
    }

    #[test]
    fn attribute_terms() {
        for yes in [
            "mp3",
            "flac 24bit",
            "mp3 320 cbr",
            "16-44.1",
            "@320",
            "v0",
            "320kbps",
        ] {
            assert!(is_single_file_attribute_type(yes), "{yes}");
        }
        for no in ["mp3 flac", "mp3 123", "44.1", "", "album", "@"] {
            assert!(!is_single_file_attribute_type(no), "{no}");
        }
    }

    #[test]
    fn display_is_first_most_common_spelling() {
        let folders = ["The Helloworlds", "the helloworlds", "the helloworlds"].map(String::from);
        let k = get_keywords(&folders, &[], "");
        assert_eq!(k[0].display, "the helloworlds");
        assert_eq!(k[0].variants, None); // same letters ignoring case: one variant
    }
}
