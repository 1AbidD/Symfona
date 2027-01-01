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

#if RUST_CORE
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using MessagePack;

namespace Common.Native
{
    /// <summary>
    /// Calls rust/musicbay-core (libmusicbay_core.so). Compiled only with -p:UseRustCore=true;
    /// without it every caller keeps its C# code (rust/DECISIONS.md, ADR-006 and ADR-008).
    /// </summary>
    public static class RustCore
    {
        private const string Lib = "musicbay_core";

        [StructLayout(LayoutKind.Sequential)]
        private struct MbBuffer
        {
            public IntPtr Ptr;
            public UIntPtr Len;
        }

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern int mb_version_is_newer(byte[]? release, UIntPtr releaseLen, byte[]? installed, UIntPtr installedLen);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern int mb_parse_filter_string(byte[] filter, UIntPtr filterLen, [MarshalAs(UnmanagedType.U1)] bool supportsSpecialFlags, out MbBuffer result);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern int mb_is_current_search_more_restrictive(byte[] current, UIntPtr currentLen, byte[] previous, UIntPtr previousLen);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern int mb_get_keywords(byte[] input, UIntPtr inputLen, out MbBuffer result);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern void mb_buffer_free(MbBuffer buffer);

        // shortcut: a lone UTF-16 surrogate becomes U+FFFD on the way to Rust; filter words never hold one in practice.
        private static byte[]? Utf8(string? s) => s == null ? null : Encoding.UTF8.GetBytes(s);

        private static UIntPtr Len(byte[]? b) => (UIntPtr)(b?.Length ?? 0);

        public static bool VersionIsNewer(string? releaseTag, string? installed)
        {
            byte[]? r = Utf8(releaseTag), i = Utf8(installed);
            int result = mb_version_is_newer(r, Len(r), i, Len(i));
            // INFALLIBLE: Encoding.UTF8 always produces valid UTF-8, the only error the library returns
            return result >= 0 ? result == 1 : throw new InvalidOperationException("musicbay_core: mb_version_is_newer failed");
        }

        public static ParsedFilter ParseFilterString(string filterString, bool supportsSpecialFlags)
        {
            byte[] f = Utf8(filterString)!;
            return Take<ParsedFilter>(mb_parse_filter_string(f, Len(f), supportsSpecialFlags, out var buffer), buffer, nameof(mb_parse_filter_string));
        }

        public static bool IsCurrentSearchMoreRestrictive(string currentSearch, string previousSearch)
        {
            byte[] c = Utf8(currentSearch)!, p = Utf8(previousSearch)!;
            int result = mb_is_current_search_more_restrictive(c, Len(c), p, Len(p));
            return result >= 0 ? result == 1 : throw new InvalidOperationException("musicbay_core: mb_is_current_search_more_restrictive failed");
        }

        /// <summary>ChipsHelper.getKeywords on the folder and parent folder names it reads from the responses.</summary>
        public static List<(string displayKeyword, HashSet<string>? invariantsCollection)> GetKeywords(List<string> folderNames, List<string> parentFolderNames, string searchTerm)
        {
            byte[] input = MessagePackSerializer.Serialize((folderNames, parentFolderNames, searchTerm));
            var keywords = Take<List<Keyword>>(mb_get_keywords(input, Len(input), out var buffer), buffer, nameof(mb_get_keywords));
            var result = new List<(string, HashSet<string>?)>(keywords.Count);
            foreach (var k in keywords)
            {
                // Rust sends the variants in the C# HashSet's order, already deduplicated the same way
                result.Add((k.Display, k.Variants == null ? null : new HashSet<string>(k.Variants, StringComparer.OrdinalIgnoreCase)));
            }
            return result;
        }

        private static T Take<T>(int status, MbBuffer buffer, string function)
        {
            if (status != 0)
            {
                throw new InvalidOperationException($"musicbay_core: {function} failed");
            }
            try
            {
                var bytes = new byte[(int)buffer.Len];
                Marshal.Copy(buffer.Ptr, bytes, 0, bytes.Length);
                return MessagePackSerializer.Deserialize<T>(bytes);
            }
            finally
            {
                mb_buffer_free(buffer);
            }
        }

        [MessagePackObject]
        public class Keyword
        {
            [Key("display")] public string Display { get; set; } = string.Empty;
            [Key("variants")] public List<string>? Variants { get; set; }
        }

        [MessagePackObject]
        public class ParsedFilter
        {
            [Key("words_to_avoid")] public List<string> WordsToAvoid { get; set; } = new List<string>();
            [Key("words_to_include")] public List<string> WordsToInclude { get; set; } = new List<string>();
            [Key("flags")] public Flags? SpecialFlags { get; set; }
        }

        [MessagePackObject]
        public class Flags
        {
            [Key("contains_special_flags")] public bool ContainsSpecialFlags { get; set; }
            [Key("min_folders_in_file")] public int MinFoldersInFile { get; set; }
            [Key("min_file_size_mb")] public int MinFileSizeMB { get; set; }
            [Key("min_bit_rate_kbs")] public int MinBitRateKBS { get; set; }
            [Key("is_vbr")] public bool IsVBR { get; set; }
            [Key("is_cbr")] public bool IsCBR { get; set; }
        }
    }
}
#endif
