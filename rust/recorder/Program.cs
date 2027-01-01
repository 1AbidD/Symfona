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

// Records what the original C# returns, so the Rust port in ../musicbay-core is held to it.
// Run: dotnet run --project rust/recorder -- rust/musicbay-core/tests/cases
using System;
using System.Collections.Generic;
using System.IO;
using System.Text.Json;
using Common;
using Seeker;

string outDir = args.Length > 0 ? args[0] : "cases";
Directory.CreateDirectory(outDir);

// MB_RUST_CLIENT=1 replays the network scenarios through RustSoulseekClient into tests/network-rust, to be
// compared with the C# transcripts (ADR-012); the other recordings stay as they are
if (Environment.GetEnvironmentVariable("MB_RUST_CLIENT") == "1")
{
    Wave3.Record(Path.Combine(outDir, "..", "network-rust"));
    Console.WriteLine("Replayed the network scenarios through the Rust client");
    return;
}

string?[] versions =
{
    null, "", " ", "\t", "v0.2.0", "0.1.0", "0.1.1", "v1.0.0", "0.9.9", "v0.10.0", "0.9.0", "v0.1", "0.1",
    "V1.2", "vv1.0", "v", "1", "v1", "1.0", "1.0.0", "1.0.0.0", "1.0.0.5", "1.0.0.0.0", "1..0", "1.", ".1",
    "-1.0", "+1.0", "-0.1", " 1 . 2 ", "1 .2", "1.2\0", "1.2 \0", "1.2\0 ", "1.2-beta", "v0.2.0-beta", "beta",
    "2147483647.0", "2147483648.0", "1.2.2147483647", "1.2.-1", "1.2.+3", "01.002.0003", "1.2.3", "1.2.3.4",
    "1.2.4", "1.3", "１.２", "٣.٤", " 1.2 ", "\t1.2\n", "1.2.3\u000B", "​1.2",
};

using (var w = new StreamWriter(Path.Combine(outDir, "version_compare.jsonl")) { NewLine = "\n" })
{
    foreach (var release in versions)
    {
        foreach (var installed in versions)
        {
            Write(w, "is_newer", new object?[] { release, installed }, VersionCompare.IsNewer(release, installed));
        }
    }
}

string[] filters =
{
    "", " ", "  ", "a", "a b", "a  b", " lead", "trail ", "a\tb", "-a", "-", "--a", "- a", "a -b -c d",
    "mbr:320", "minbitrate:128", "mbr:", "mbr:abc", "mbr:-5", "mbr: 5", "mbr:+7", "mbr:7\0", "mbr:7 ", "mbr:99999999999",
    "mfs:10", "minfilesize:3", "mfif:2", "minfilesinfolder:4", "mfif:x", "isvbr", "iscbr", "ISVBR", "isvbr2",
    "xmbr:5y", "mfs:mbr:3", "mbr:1 mbr:2", "mbr:1 mbr:x", "mbr:1:2", "-mbr:5", "-isvbr",
    "flac -mp3 mbr:320 isvbr", "émoji 🎵 -日本", "mfs:５", "mbr:٣",
};

using (var w = new StreamWriter(Path.Combine(outDir, "parse_filter.jsonl")) { NewLine = "\n" })
{
    foreach (var filter in filters)
    {
        foreach (bool withFlags in new[] { false, true })
        {
            var avoid = new List<string>();
            var include = new List<string>();
            var flags = withFlags ? new FilterSpecialFlags() : null;
            SearchFilter.ParseFilterString(filter, avoid, include, flags);
            object? flagsOut = flags == null ? null : new Dictionary<string, object>
            {
                ["contains_special_flags"] = flags.ContainsSpecialFlags,
                ["min_folders_in_file"] = flags.MinFoldersInFile,
                ["min_file_size_mb"] = flags.MinFileSizeMB,
                ["min_bit_rate_kbs"] = flags.MinBitRateKBS,
                ["is_vbr"] = flags.IsVBR,
                ["is_cbr"] = flags.IsCBR,
            };
            var result = new Dictionary<string, object?> { ["words_to_avoid"] = avoid, ["words_to_include"] = include, ["flags"] = flagsOut };
            Write(w, "parse_filter", new object?[] { filter, withFlags }, result);
        }
    }
}

Wave1.Record(outDir);
Wave2.Record(outDir);
Wave3.Record(System.IO.Path.Combine(outDir, "..", "network"));

Console.WriteLine($"Recorded cases in {Path.GetFullPath(outDir)}");

static void Write(StreamWriter w, string fn, object?[] args, object? output)
{
    w.WriteLine(JsonSerializer.Serialize(new Dictionary<string, object?> { ["fn"] = fn, ["args"] = args, ["out"] = output }));
}
