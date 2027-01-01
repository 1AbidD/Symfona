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

//! Port of `BrowseUtils.IsCurrentSearchMoreRestrictive` (`Common/Browse/BrowseUtils.cs`).

use crate::dotnet::{culture_starts_with, utf16_len};

/// True if the current filter is more restrictive than the previous one, so the already
/// filtered list can be filtered further instead of starting over.
pub fn is_current_search_more_restrictive(current: &str, previous: &str) -> bool {
    let split = |s: &str| -> (Vec<String>, String) {
        let words: Vec<&str> = s.split(' ').filter(|w| !w.is_empty()).collect();
        let excluded = words
            .iter()
            .filter(|w| culture_starts_with(w, "-") && utf16_len(w) != 1)
            .map(|w| (*w).to_owned())
            .collect();
        let included: Vec<&str> = words
            .iter()
            .copied()
            .filter(|w| !culture_starts_with(w, "-"))
            .collect();
        (excluded, included.join(" ").trim().to_owned())
    };
    let (current_excluded, current_included) = split(current);
    let (previous_excluded, previous_included) = split(previous);

    // excluding fewer words is not necessarily more restrictive
    if current_excluded.len() < previous_excluded.len() {
        return false;
    }
    // each previous exclusion must be at least as broad as the current one in its place
    if previous_excluded
        .iter()
        .zip(&current_excluded)
        .any(|(p, c)| !p.contains(c.as_str()))
    {
        return false;
    }
    current_included.contains(previous_included.as_str())
}

#[cfg(test)]
mod tests {
    use super::is_current_search_more_restrictive as more;

    // Same cases as UnitTestCommon/BrowseUtilsTest.cs
    #[test]
    fn matches_csharp_unit_tests() {
        assert!(more("hello how are you", "hello how are yo"));
        assert!(!more("hell", "hello"));
        assert!(more("hello -excludeTerms -a", "hello -excludeTerms"));
        assert!(!more("hello -excludeTerms", "hello -excludeTerms -a"));
        assert!(!more("hello -excludeTerms -b -c", "hello -excludeTerms -a"));
        assert!(more(
            "hello -excludeTerms -a -b -c",
            "hello -excludeTerms -a"
        ));
        assert!(more("hello -excludeTerms -", "hello -excludeTerms"));
        assert!(!more("hello -aa", "hello -a"));
    }
}
