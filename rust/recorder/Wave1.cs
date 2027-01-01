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

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.Json;
using Common.Browse;
using Seeker;
using static Seeker.ChipsHelper;

/// <summary>Wave 1: keyword chips (ChipsHelper) and BrowseUtils.IsCurrentSearchMoreRestrictive.</summary>
static class Wave1
{
    static readonly string[] Folders =
    {
        "The Album Name (WEB) (2CD)", "The Album Name - The Artist Name 2020", "2020 - The Album Name",
        "The Album Name (live) (album) (single) (compilation) (video)", "The Album Name (Label, 2020)",
        "The Album Name 2xLP (1996-10) [24B-96kHz] [OPUS 192]", "NAME_CD2_Label_Year_Flac", "Album Name (1994.01.01)",
        "Artist_Name-Album_Name-WEB-2021-ESG", "Album (1994)", "Album (1999)", "Album (Remastered)", "The Helloworlds",
        "the helloworlds", "THE HELLOWORLDS", "1999-12-31 - Live at Venue", "1999-13-01 Bad Date", "2001, Something",
        "2001. Other", "2001,Tight", " - Leading Dash", "@eaDir", "!!!", "Artist - Album [FLAC 24bit]", "Artist - Album (MP3 320)",
        "Artist - Album {v0}", "Various Artists - Hits (CD1)", "VA - Hits (cd 2)", "V.A. - Hits (Disc1)", "Rock and Roll - It's Done",
        "x", "CD1", "Disc2", "a-_-b", "a_b-c d", "Ünïcödé Ålbum (Ŝpëcïål)",
        "日本語アルバム (2010)", "Album 🎵 (Deluxe)", "İstanbul (Live)", "ıstanbul (live)",
        "ΣΊΣΥΦΟΣ (ΑΛΜΠΟΥΜ)", "Straße (STRASSE)", "ſun (SUN)",
        "­ - Soft Hyphen Lead", "\0 - Nul Lead", "‍ - Zwj Lead", "2001­, Soft", "Album (٣٢٠k)",
        "Album (320Kbps)", "Album _ Part _ Two", "Album{Weird}Braces[x](y)", "(Only Paren)", "Album ((Double))", "2020", "1899 - Too Old",
        "2045 - Too New", "2044 - Edge", "1900-01-01", "1900-1-01 x", "1900- 1- 1 y", "1900-+1-01 z", " 2000 - Space Lead", "Album (mp3 flac)",
        "Album (16-44.1)", "Album (16/44)", "Album (@320)", "Album (@)", "Album (V0)", "Album (v٣)", "Album (CBR)", "Album (44.1)",
        "Album (123)", "Album (128)", "Album (24bit 96khz)", "Album (320 kbps)", "Album (1644.1)", "Album (16-)", "Album (16.)",
        "Album (mp3\t320)", "Album (mp3 320)", "Album ( , a,, b ,)", "Album (a, b, c)", "Album [a, b]", "Album - (x)",
        "Album -(x)", "Album- x", "Album -x- y", "\t Album \t", "-", "- ", " -", "()", "[]", "a and b", "Andand", "🎵",
        // characters that culture-sensitive StartsWith (ICU) may skip
        "\u0001 - Ctl", "\u007F - Del", "\u0085 - Nel", "​ - Zwsp", "﻿ - Bom", "͏ - Cgj", " ­- Mid", " -­ Mid2",
        "́ - Mark", "️ - Vs", "⁠ - Wj", "‎ - Lrm", "؜ - Alm", "­­ - Two", "󠀁 - Tag",
        "᠎ - Mvs", "2001​, Zw", "2001,­ Sh", "2001\u0001, Ct", "\u0000\u0000 - Nul2",
    };

    static readonly string[] Parents =
    {
        "Music", "Complete", "albums", "Flac Albums", "Artist", "The Artist Name", "Various Artists", "M?sica", "a", "",
        "Label", "2020", "Artist_Name-Collection-2020", "The Album Name", "@FLAC", "mp#", "Audio", "🎵",
    };

    static readonly string[] SearchTerms = { "", "album", "the album name", "artist and band", "2020", "hits", "20", "İSTANBUL" };

    public static void Record(string outDir)
    {
        var terms = Folders.Concat(Parents).Concat(new[] { "cd 1", "va", "various artists", "v.a.", "CD-1", "c,d'2", "AND", "and" }).ToArray();

        Write(outDir, "invariant_key", terms.Select(t => (new object?[] { t }, (object?)KeywordHelper.GetInvariantKey(t))));

        var attrInputs = new List<string>
        {
            "mp3", "flac", "wav", "wma", "aac", "mp4", "aiff", "ogg", "opus", "320", "192k", "mp3 320", "mp3 192", "mp3 v0", "mp3 128",
            "320 kbps", "320kbps", "m4a 128", "v0", "mp3 320kbps", "@192", "@320", "flac 24bit", "mp3 320 44", "mp3 160", "mp3 224",
            "opus 128", "m4a 256", "mp3 320 cbr", "flac 16/44", "MP3", "Flac 24Bit", "mp3 flac", "mp3 123", "44.1", "16-44.1", "16/44.1",
            "1644.1", "16-", "16.", "16.x", "320x", "kbps", "KHZ", "bits", "bit", "@", "@3a", "v", "vv", "V9", "cbr", "VBR", "", " ", "\t",
            "mp3  320", "mp3\t\t320", " mp3 ", "mp3 320", "٣٢٠", "٣٢٠k", "320Kbps", "320K",
            "İ", "mp3 🎵", "@٣", "v٣", "48", "44", "64khz", "2147483648", "0320", "-320", "+320", "mpſ3",
        };
        Write(outDir, "single_file_attribute", attrInputs.Select(t => (new object?[] { t }, (object?)KeywordHelper.IsSingleFileAttributeType(t))));

        var dateInputs = new List<string>(Folders) { "2020-", "2020x", "1999-12-3", "1999-12-31", "1999.12.31", "1999,12,31", "1999 12 31", "1999-00-01", "1999-12-00", "1999-12-32", "２０２０ x" };
        Write(outDir, "year_or_date", dateInputs.Select(t =>
        {
            bool r = KeywordHelper.StartsWithYearOrDate(t, out int len);
            return (new object?[] { t }, (object?)new object[] { r, len });
        }));

        Write(outDir, "folder_keys", Folders.Concat(Parents).SelectMany(f => new[] { false, true }.Select(ignore =>
        {
            var keys = new List<string>();
            AddKeywordsFromFolderName(keys.Add, f, ignore);
            return (new object?[] { f, ignore }, (object?)keys);
        })));

        var rng = new Random(20261126);
        var scenarios = new List<(string[] paths, string term)>();
        foreach (var f in Folders)
        {
            scenarios.Add((new[] { $"Music\\{f}\\track.mp3" }, ""));
        }
        for (int s = 0; s < 250; s++)
        {
            int n = rng.Next(1, 60);
            var paths = new string[n];
            for (int i = 0; i < n; i++)
            {
                string folder = s % 5 == 4
                    ? $"w{rng.Next(40)} - w{rng.Next(40)} (w{rng.Next(40)}, {1990 + rng.Next(40)})" // many keys and ties: exercises the unstable sort
                    : Folders[rng.Next(Folders.Length)];
                string parent = Parents[rng.Next(Parents.Length)];
                paths[i] = rng.Next(6) == 0 ? $"{folder}\\t.mp3" : $"Root\\{parent}\\{folder}\\{rng.Next(9)}.flac";
            }
            scenarios.Add((paths, SearchTerms[rng.Next(SearchTerms.Length)]));
        }
        Write(outDir, "keywords", scenarios.Select(sc =>
        {
            var responses = sc.paths.Select(p => new Soulseek.SearchResponse("u", 1, true, 5000, 0, new[] { new Soulseek.File(1, p, 1000, "mp3") })).ToList();
            // the same names getKeywords takes from each response; the C# wrapper sends these to Rust
            var folders = sc.paths.Select(p => SimpleHelpers.GetFolderNameFromFile(p).ToString()).ToList();
            var parents = sc.paths.Select(p => SimpleHelpers.GetParentFolderNameFromFile(p).ToString()).ToList();
            var result = getKeywords(responses, sc.term, false)
                .Select(k => new Dictionary<string, object?> { ["display"] = k.displayKeyword, ["variants"] = k.invariantsCollection?.ToList() })
                .ToList();
            return (new object?[] { folders, parents, sc.term }, (object?)result);
        }));

        var searches = new[]
        {
            "hello how are you", "hello how are yo", "hell", "hello", "hello -excludeTerms -a", "hello -excludeTerms", "hello -excludeTerms -b -c",
            "hello -excludeTerms -a -b -c", "hello -excludeTerms -", "hello -aa", "hello -a", "", " ", "  hello  ", "-", "--", "-a -b", "-b -a",
            "a  b", "a b", "­hello", "­-a hello", "hello ­-a", "\0-a", "héllo", "HÉLLO", "🎵 -🎵",
            "-́a", "​-a", "\u0001-a", "﻿-a", "­", "x ­ -", "́-a", "­-", "­-­",
        };
        Write(outDir, "more_restrictive", searches.SelectMany(c => searches.Select(p =>
            (new object?[] { c, p }, (object?)BrowseUtils.IsCurrentSearchMoreRestrictive(c, p)))));
    }

    static void Write(string outDir, string fn, IEnumerable<(object?[] args, object? output)> cases)
    {
        using var w = new StreamWriter(Path.Combine(outDir, fn + ".jsonl")) { NewLine = "\n" };
        foreach (var (args, output) in cases)
        {
            w.WriteLine(JsonSerializer.Serialize(new Dictionary<string, object?> { ["fn"] = fn, ["args"] = args, ["out"] = output }));
        }
    }
}
