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

//! Port of `Common/VersionCompare.cs`.

use crate::dotnet::parse_int;

/// True if the release tag (such as "v0.2.0") is a higher version than the installed one.
/// A tag that is not a plain version is never treated as an update.
pub fn is_newer(release_tag: Option<&str>, installed: Option<&str>) -> bool {
    match (parse(release_tag), parse(installed)) {
        (Some(release), Some(current)) => release > current,
        _ => false,
    }
}

/// `(major, minor, build)`, with a missing build as 0. The revision is dropped, as in the C#.
fn parse(text: Option<&str>) -> Option<(i32, i32, i32)> {
    // char::is_whitespace and .NET's char.IsWhiteSpace cover the same characters
    let trimmed = text?.trim();
    if trimmed.is_empty() {
        return None;
    }
    let trimmed = trimmed.strip_prefix(['v', 'V']).unwrap_or(trimmed);
    // "0.2" and "0.2.0" must compare equal, but Version treats a missing part as lower
    let parts: Vec<&str> = trimmed.split('.').collect();
    let parts = if parts.len() == 1 {
        vec![parts[0], "0"]
    } else {
        parts
    };
    if parts.len() > 4 {
        return None;
    }
    // System.Version.TryParse: each part an invariant-culture int, never negative
    let mut nums = [0i32; 3];
    for (i, part) in parts.iter().enumerate() {
        let n = parse_int(part).filter(|n| *n >= 0)?;
        if i < 3 {
            nums[i] = n;
        }
    }
    Some((nums[0], nums[1], nums[2]))
}

#[cfg(test)]
mod tests {
    use super::is_newer;

    // Same cases as UnitTestCommon/VersionCompareTests.cs
    #[test]
    fn matches_csharp_unit_tests() {
        let cases = [
            (Some("v0.2.0"), Some("0.1.0"), true),
            (Some("0.1.1"), Some("0.1.0"), true),
            (Some("v1.0.0"), Some("0.9.9"), true),
            (Some("v0.10.0"), Some("0.9.0"), true),
            (Some("v0.1.0"), Some("0.1.0"), false),
            (Some("v0.1"), Some("0.1.0"), false),
            (Some("v0.1.0"), Some("0.2.0"), false),
            (Some("beta"), Some("0.1.0"), false),
            (Some("v0.2.0-beta"), Some("0.1.0"), false),
            (Some(""), Some("0.1.0"), false),
            (None, Some("0.1.0"), false),
            (Some("v0.2.0"), Some(""), false),
        ];
        for (release, installed, expected) in cases {
            assert_eq!(
                is_newer(release, installed),
                expected,
                "{release:?} vs {installed:?}"
            );
        }
    }
}
