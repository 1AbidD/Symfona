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

//! .NET string, number and sorting rules that the ported code relies on.

use std::cmp::Ordering;
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

/// Length in UTF-16 code units, what C# `string.Length` counts.
pub fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// C# `s.Substring(start)`, with `start` in UTF-16 units. Cutting a surrogate pair leaves U+FFFD.
pub fn substring_from(s: &str, start: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().skip(start).collect();
    String::from_utf16_lossy(&units)
}

/// `char.IsDigit`: Unicode decimal digits, per UTF-16 unit, so nothing beyond U+FFFF.
pub fn is_digit(c: char) -> bool {
    u32::from(c) <= 0xFFFF && c.general_category() == GeneralCategory::DecimalNumber
}

/// `char.ToLowerInvariant`: the simple one-to-one mapping. A character whose lowercase is more
/// than one character stays as it is (.NET keeps `İ` U+0130 unchanged; the recorded cases check it).
pub fn lower_char(c: char) -> char {
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

/// `string.ToLowerInvariant`, per code point, with no context rules (no final sigma).
pub fn to_lower_invariant(s: &str) -> String {
    s.chars().map(lower_char).collect()
}

/// A key equal for two strings exactly when `StringComparer.OrdinalIgnoreCase` says they are
/// equal: the simple uppercase of each code point, except that non-ASCII never maps to ASCII
/// (`ı` and `ſ` stay apart from `I` and `S`, as in .NET).
pub fn ordinal_ignore_case_key(s: &str) -> String {
    s.chars()
        .map(|c| {
            let mut upper = c.to_uppercase();
            match (upper.next(), upper.next()) {
                (Some(u), None) if c.is_ascii() || !u.is_ascii() => u,
                _ => c,
            }
        })
        .collect()
}

/// Characters that culture-sensitive comparison (ICU, as on Android) skips: controls other than
/// whitespace, format characters and variation selectors. Combining marks are not skipped.
fn is_collation_ignorable(c: char) -> bool {
    match c.general_category() {
        GeneralCategory::Control => !c.is_whitespace(),
        GeneralCategory::Format => true,
        _ => {
            matches!(c, '\u{34F}' | '\u{180B}'..='\u{180F}' | '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')
        }
    }
}

/// C# `s.StartsWith(prefix)` with the current culture, for a prefix of plain ASCII: ignorable
/// characters in `s` are skipped before and between the prefix characters.
pub fn culture_starts_with(s: &str, prefix: &str) -> bool {
    let mut chars = s.chars().filter(|c| !is_collation_ignorable(*c));
    prefix.chars().all(|p| chars.next() == Some(p))
}

/// `List<T>.Sort(Comparison<T>)`: .NET's introsort, which is not stable. Ported step by step
/// from `ArraySortHelper<T>` so that equal elements end up in the same order as in C#.
pub fn list_sort<T>(keys: &mut [T], cmp: &impl Fn(&T, &T) -> Ordering) {
    if keys.len() > 1 {
        let depth = 2 * (keys.len().ilog2() + 1);
        intro_sort(keys, depth, cmp);
    }
}

fn swap_if_greater<T>(keys: &mut [T], cmp: &impl Fn(&T, &T) -> Ordering, i: usize, j: usize) {
    if cmp(&keys[i], &keys[j]) == Ordering::Greater {
        keys.swap(i, j);
    }
}

fn intro_sort<T>(keys: &mut [T], mut depth: u32, cmp: &impl Fn(&T, &T) -> Ordering) {
    let mut size = keys.len();
    while size > 1 {
        if size <= 16 {
            match size {
                2 => swap_if_greater(keys, cmp, 0, 1),
                3 => {
                    swap_if_greater(keys, cmp, 0, 1);
                    swap_if_greater(keys, cmp, 0, 2);
                    swap_if_greater(keys, cmp, 1, 2);
                }
                _ => insertion_sort(&mut keys[..size], cmp),
            }
            return;
        }
        if depth == 0 {
            heap_sort(&mut keys[..size], cmp);
            return;
        }
        depth -= 1;
        let p = pick_pivot_and_partition(&mut keys[..size], cmp);
        intro_sort(&mut keys[p + 1..size], depth, cmp);
        size = p;
    }
}

fn pick_pivot_and_partition<T>(keys: &mut [T], cmp: &impl Fn(&T, &T) -> Ordering) -> usize {
    let hi = keys.len() - 1;
    let middle = hi >> 1;
    swap_if_greater(keys, cmp, 0, middle);
    swap_if_greater(keys, cmp, 0, hi);
    swap_if_greater(keys, cmp, middle, hi);
    keys.swap(middle, hi - 1);
    let pivot = hi - 1; // the pivot stays at hi - 1 until the final swap
    let (mut left, mut right) = (0, hi - 1);
    while left < right {
        left += 1;
        while cmp(&keys[left], &keys[pivot]) == Ordering::Less {
            left += 1;
        }
        right -= 1;
        while cmp(&keys[pivot], &keys[right]) == Ordering::Less {
            right -= 1;
        }
        if left >= right {
            break;
        }
        keys.swap(left, right);
    }
    if left != hi - 1 {
        keys.swap(left, hi - 1);
    }
    left
}

fn heap_sort<T>(keys: &mut [T], cmp: &impl Fn(&T, &T) -> Ordering) {
    let n = keys.len();
    for i in (1..=n >> 1).rev() {
        down_heap(keys, i, n, cmp);
    }
    for i in (2..=n).rev() {
        keys.swap(0, i - 1);
        down_heap(keys, 1, i - 1, cmp);
    }
}

fn down_heap<T>(keys: &mut [T], mut i: usize, n: usize, cmp: &impl Fn(&T, &T) -> Ordering) {
    // .NET moves a copy of keys[i - 1] down; swapping it along the same path is equivalent
    while i <= n >> 1 {
        let mut child = 2 * i;
        if child < n && cmp(&keys[child - 1], &keys[child]) == Ordering::Less {
            child += 1;
        }
        if cmp(&keys[i - 1], &keys[child - 1]) != Ordering::Less {
            break;
        }
        keys.swap(i - 1, child - 1);
        i = child;
    }
}

fn insertion_sort<T>(keys: &mut [T], cmp: &impl Fn(&T, &T) -> Ordering) {
    for i in 0..keys.len() - 1 {
        // .NET holds keys[i + 1] aside and shifts larger ones right; swapping it left is the same
        let mut j = i + 1;
        while j > 0 && cmp(&keys[j], &keys[j - 1]) == Ordering::Less {
            keys.swap(j, j - 1);
            j -= 1;
        }
    }
}

/// `int.TryParse(s, NumberStyles.Integer, CultureInfo.InvariantCulture)`: optional whitespace
/// (`\t`..`\r` and space only), an optional `+` or `-`, ASCII digits, optional whitespace, then
/// optional trailing NUL characters, which .NET also accepts.
pub fn parse_int(s: &str) -> Option<i32> {
    let is_ws = |c: char| matches!(c, '\t'..='\r' | ' ');
    let s = s.trim_start_matches(is_ws);
    let (negative, s) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let end = s
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(s.len());
    if end == 0
        || !s[end..]
            .trim_start_matches(is_ws)
            .chars()
            .all(|c| c == '\0')
    {
        return None;
    }
    let mut value: i64 = 0;
    for b in s[..end].bytes() {
        value = value * 10 + i64::from(b - b'0');
        if value > 1 << 31 {
            return None;
        }
    }
    i32::try_from(if negative { -value } else { value }).ok()
}

#[cfg(test)]
mod tests {
    use super::parse_int;

    #[test]
    fn parses_like_dotnet() {
        assert_eq!(parse_int("42"), Some(42));
        assert_eq!(parse_int(" +7\t"), Some(7));
        assert_eq!(parse_int("-5"), Some(-5));
        assert_eq!(parse_int("7\0\0"), Some(7));
        assert_eq!(parse_int("7 \0"), Some(7));
        assert_eq!(parse_int("7\0 "), None);
        assert_eq!(parse_int("2147483647"), Some(i32::MAX));
        assert_eq!(parse_int("-2147483648"), Some(i32::MIN));
        assert_eq!(parse_int("2147483648"), None);
        assert_eq!(parse_int("99999999999999999999"), None);
        assert_eq!(parse_int(""), None);
        assert_eq!(parse_int("-"), None);
        assert_eq!(parse_int("\u{FF15}"), None);
        assert_eq!(parse_int("\u{A0}5"), None);
    }
}
