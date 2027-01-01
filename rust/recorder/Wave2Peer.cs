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
using System.Linq;
using System.Reflection;
using System.Text;
using Soulseek;
using Directory = Soulseek.Directory;

/// <summary>Wave 2, peer messages: transfers, queue, folder contents, user info.</summary>
static partial class Wave2
{
    static byte[] U(string s) => Encoding.UTF8.GetBytes(s);

    static object? Value(object? v) => v switch
    {
        null => null,
        byte[] b => Hex(b),
        Enum e => Convert.ToInt32(e),
        IEnumerable<Directory> ds => ds.Select(Json).ToList(),
        _ => v,
    };

    /// <summary>Parses with the type's FromByteArray and returns the named properties, or the exception type.</summary>
    static object? Parse(string type, byte[] bytes, params string[] props)
    {
        object? r = Static(type, "FromByteArray", bytes);
        return r is Dictionary<string, object?> err ? err : props.Select(p => Value(Prop(r, p))).ToArray();
    }

    static object? Encode(Func<object> make)
    {
        try
        {
            object m = make();
            return Hex(m is byte[] b ? b : Bytes(m));
        }
        catch (Exception e)
        {
            var inner = e is TargetInvocationException t ? t.InnerException! : e;
            return new Dictionary<string, object?> { ["error"] = inner.GetType().Name };
        }
    }

    static void RecordPeer(List<(string fn, object?[] args, object? output)> cases)
    {
        RecordDistributed(cases);
        RecordServer(cases);

        // plain strings on purpose: a verbatim @"" string would keep é as six characters
        string[] names =
        {
            "Music\\Artist\\Album\\01 - Song.mp3", "no-slash.mp3", "trailing\\", "\\leading", "",
            "Été\\café.mp3", "日本é.flac", "café\\日本.flac",
            "a\\b\\c\\ÿĀ.ogg", "🎵", "x\\\\y", "é\\é\\é", "ÿ\\plain.mp3",
            "plain\\ÿ.mp3",
        };
        var flags = new[] { (false, false), (true, true), (true, false), (false, true) };

        // TransferRequest: the Latin-1 flags re-encode a name the way the peer sent it
        foreach (var n in names)
        {
            foreach (var (file, folder) in flags)
            {
                foreach (int dir in new[] { 0, 1 })
                {
                    var args = new object?[] { dir, 77, n, 123456789012L, file, folder };
                    cases.Add(("transfer_request", args, Encode(() => New("TransferRequest", Enum.ToObject(Slsk.GetType("Soulseek.TransferDirection")!, dir), 77, n, 123456789012L, file, folder))));
                }
            }
            cases.Add(("place_in_queue_request", new object?[] { n, false, false }, Encode(() => New("PlaceInQueueRequest", n, false, false))));
            cases.Add(("place_in_queue_request", new object?[] { n, true, false }, Encode(() => New("PlaceInQueueRequest", n, true, false))));
            cases.Add(("place_in_queue_request", new object?[] { n, false, true }, Encode(() => New("PlaceInQueueRequest", n, false, true))));
            cases.Add(("folder_contents_request", new object?[] { 5, n, false }, Encode(() => New("FolderContentsRequest", 5, n, false))));
            cases.Add(("folder_contents_request", new object?[] { 5, n, true }, Encode(() => New("FolderContentsRequest", 5, n, true))));
            cases.Add(("queue_download", new object?[] { n }, Encode(() => New("QueueDownloadRequest", n))));
            cases.Add(("upload_failed", new object?[] { n }, Encode(() => New("UploadFailed", n))));
            cases.Add(("upload_denied", new object?[] { n, "Queue full" }, Encode(() => New("UploadDenied", n, "Queue full"))));
            cases.Add(("place_in_queue_response", new object?[] { n, 12 }, Encode(() => New("PlaceInQueueResponse", n, 12))));
        }

        var transferParse = new List<byte[]>
        {
            Raw4(40, Int(0), Int(9), Str(U("f.mp3")), BitConverter.GetBytes(99L)),
            Raw4(40, Int(1), Int(-1), Str(U("f.mp3"))),
            Raw4(40, Int(7), Int(1), Str(new byte[] { 0x66, 0xE9 }), BitConverter.GetBytes(-1L)),
            Raw4(40, Int(0), Int(1), Str(U("f")), new byte[] { 1, 2 }),
            Raw4(41, Int(0)),
        };
        foreach (var b in transferParse)
        {
            cases.Add(("transfer_request_parse", new object?[] { Hex(b) }, Parse("TransferRequest", b, "Direction", "Token", "Filename", "FileSize")));
        }

        // TransferResponse: allowed with size, allowed without, denied with a reason
        cases.Add(("transfer_response_allowed", new object?[] { 3, 1000L }, Encode(() => New("TransferResponse", 3, 1000L))));
        cases.Add(("transfer_response_allowed", new object?[] { -3, 0L }, Encode(() => New("TransferResponse", -3, 0L))));
        cases.Add(("transfer_response_denied", new object?[] { 3, "Cancelled" }, Encode(() => New("TransferResponse", 3, "Cancelled"))));
        cases.Add(("transfer_response_denied", new object?[] { 3, "" }, Encode(() => New("TransferResponse", 3, ""))));
        var responseParse = new List<byte[]>
        {
            Raw4(41, Int(3), new byte[] { 1 }, BitConverter.GetBytes(1000L)),
            Raw4(41, Int(3), new byte[] { 1 }),
            Raw4(41, Int(3), new byte[] { 0 }, Str(U("Queued"))),
            Raw4(41, Int(3), new byte[] { 0 }),
            Raw4(41, Int(3), new byte[] { 2 }, Str(U("odd"))),
            Raw4(41, Int(3), new byte[] { 1 }, new byte[] { 1, 2, 3 }),
            Raw4(40, Int(3)),
        };
        foreach (var b in responseParse)
        {
            cases.Add(("transfer_response_parse", new object?[] { Hex(b) }, Parse("TransferResponse", b, "Token", "IsAllowed", "FileSize", "Message")));
        }

        // simple messages, parsed from hand-made bytes
        var simpleParse = new List<(string fn, string type, byte[] bytes, string[] props)>
        {
            ("queue_download_parse", "QueueDownloadRequest", Raw4(43, Str(U("a\\b.mp3"))), new[] { "Filename" }),
            ("queue_download_parse", "QueueDownloadRequest", Raw4(43, Str(new byte[] { 0xE9 })), new[] { "Filename" }),
            ("queue_download_parse", "QueueDownloadRequest", Raw4(43), new[] { "Filename" }),
            ("place_in_queue_request_parse", "PlaceInQueueRequest", Raw4(51, Str(U("x"))), new[] { "Filename", "IsLegacy", "IsFolderNameLatin1Decoded" }),
            ("place_in_queue_request_parse", "PlaceInQueueRequest", Raw4(44, Str(U("x"))), new[] { "Filename", "IsLegacy", "IsFolderNameLatin1Decoded" }),
            ("place_in_queue_response_parse", "PlaceInQueueResponse", Raw4(44, Str(U("x")), Int(4)), new[] { "Filename", "PlaceInQueue" }),
            ("place_in_queue_response_parse", "PlaceInQueueResponse", Raw4(44, Str(U("x"))), new[] { "Filename", "PlaceInQueue" }),
            ("upload_failed_parse", "UploadFailed", Raw4(46, Str(U("x"))), new[] { "Filename" }),
            ("upload_denied_parse", "UploadDenied", Raw4(50, Str(U("x")), Str(U("Banned"))), new[] { "Filename", "Message" }),
            ("upload_denied_parse", "UploadDenied", Raw4(50, Str(U("x"))), new[] { "Filename", "Message" }),
            ("peer_search_request_parse", "PeerSearchRequest", Raw4(8, Int(42), Str(U("some query"))), new[] { "Token", "Query" }),
            ("peer_search_request_parse", "PeerSearchRequest", Raw4(8, Int(42)), new[] { "Token", "Query" }),
            ("peer_search_request_parse", "PeerSearchRequest", Raw4(8, Int(42), Int(-1)), new[] { "Token", "Query" }),
            ("folder_contents_request_parse", "FolderContentsRequest", Raw4(36, Int(1), Str(U("Music\\Album"))), new[] { "Token", "DirectoryName", "IsLegacy" }),
            ("folder_contents_request_parse", "FolderContentsRequest", Raw4(36, Int(1), Str(new byte[] { 0x43, 0xE9 })), new[] { "Token", "DirectoryName", "IsLegacy" }),
        };
        foreach (var (fn, type, b, props) in simpleParse)
        {
            cases.Add((fn, new object?[] { Hex(b) }, Parse(type, b, props)));
        }
        cases.Add(("browse_request", Array.Empty<object?>(), Encode(() => New("BrowseRequest"))));
        cases.Add(("user_info_request", Array.Empty<object?>(), Encode(() => New("UserInfoRequest"))));

        // FolderContentsResponse: compressed, compared after decompression (ADR-015)
        var dirSets = new[]
        {
            new[] { new Directory("Music\\Album", Files.Take(2)) },
            Array.Empty<Directory>(),
            new[] { new Directory("a", Files), new Directory("b") },
        };
        foreach (var dirs in dirSets)
        {
            byte[] encoded = Bytes(New("FolderContentsResponse", 9, "Music\\Album", dirs));
            cases.Add(("folder_contents_response_encode", new object?[] { 9, "Music\\Album", dirs.Select(Json).ToList() }, Hex(DecompressedPayload(encoded, 4))));
            cases.Add(("folder_contents_response_parse", new object?[] { Hex(encoded) }, Parse("FolderContentsResponse", encoded, "Token", "DirectoryName", "Directories")));
        }
        var fcBad = PeerZ(37, Int(1), Str(U("x")), Int(2), Str(U("d")), Int(0));
        cases.Add(("folder_contents_response_parse", new object?[] { Hex(fcBad) }, Parse("FolderContentsResponse", fcBad, "Token", "DirectoryName", "Directories")));

        // UserInfo (a public type, encoded through its factory)
        var infos = new[]
        {
            new UserInfo("Hello é", 3, 10, true, new byte[] { 0x89, 0x50, 0x4E, 0x47 }),
            new UserInfo("", 0, 0, false),
            new UserInfo("x", -1, int.MaxValue, false, Array.Empty<byte>()),
        };
        foreach (var i in infos)
        {
            byte[] encoded = (byte[])Static("Soulseek.UserInfoResponseFactory", "ToByteArray", i)!;
            cases.Add(("user_info_encode", new object?[] { i.Description, i.UploadSlots, i.QueueLength, i.HasFreeUploadSlot, i.Picture == null ? null : Hex(i.Picture) }, Hex(encoded)));
            cases.Add(("user_info_parse", new object?[] { Hex(encoded) }, UserInfoOut(encoded)));
        }
        foreach (var b in new[]
        {
            Raw4(16, Str(U("d")), new byte[] { 1 }, Int(-1)),
            Raw4(16, Str(U("d")), new byte[] { 1 }, Int(100), new byte[] { 1 }),
            Raw4(16, Str(U("d")), new byte[] { 0 }, Int(1), Int(2)),
            Raw4(16, Str(U("d")), new byte[] { 5 }, Int(0), Int(1), Int(2), new byte[] { 7 }),
            Raw4(15, Str(U("d"))),
        })
        {
            cases.Add(("user_info_parse", new object?[] { Hex(b) }, UserInfoOut(b)));
        }
    }

    static void RecordDistributed(List<(string fn, object?[] args, object? output)> cases)
    {
        foreach (int v in new[] { 0, 1, -1, int.MaxValue })
        {
            cases.Add(("dist_branch_level", new object?[] { v }, Encode(() => New("DistributedBranchLevel", v))));
            cases.Add(("dist_child_depth", new object?[] { v }, Encode(() => New("DistributedChildDepth", v))));
            cases.Add(("dist_ping_response", new object?[] { v }, Encode(() => New("DistributedPingResponse", v))));
        }
        foreach (var s in Strings)
        {
            cases.Add(("dist_branch_root", new object?[] { s }, Encode(() => New("DistributedBranchRoot", s))));
            cases.Add(("dist_search_request", new object?[] { s, 9, "query " + s }, Encode(() => New("DistributedSearchRequest", s, 9, "query " + s))));
        }
        cases.Add(("dist_ping_request", Array.Empty<object?>(), Encode(() => New("DistributedPingRequest"))));

        var parse = new List<(string fn, string type, byte[] bytes, string[] props)>
        {
            ("dist_branch_level_parse", "DistributedBranchLevel", Raw(4, Int(3)), new[] { "Level" }),
            ("dist_branch_level_parse", "DistributedBranchLevel", Raw(4), new[] { "Level" }),
            ("dist_branch_level_parse", "DistributedBranchLevel", Raw(5, Int(3)), new[] { "Level" }),
            ("dist_branch_root_parse", "DistributedBranchRoot", Raw(5, Str(U("root"))), new[] { "Username" }),
            ("dist_branch_root_parse", "DistributedBranchRoot", Raw(5, Str(new byte[] { 0xFC })), new[] { "Username" }),
            ("dist_child_depth_parse", "DistributedChildDepth", Raw(7, Int(2)), new[] { "Depth" }),
            ("dist_ping_response_parse", "DistributedPingResponse", Raw(0, Int(11)), new[] { "Token" }),
            ("dist_ping_response_parse", "DistributedPingResponse", Raw(0), new[] { "Token" }),
            ("dist_ping_response_parse", "DistributedPingResponse", Raw(0, new byte[] { 1, 2 }), new[] { "Token" }),
            ("dist_ping_request_parse", "DistributedPingRequest", Raw(0), Array.Empty<string>()),
            ("dist_ping_request_parse", "DistributedPingRequest", Raw(3), Array.Empty<string>()),
            ("dist_search_request_parse", "DistributedSearchRequest", Raw(3, Int(49), Str(U("u")), Int(5), Str(U("q"))), new[] { "Username", "Token", "Query" }),
            ("dist_search_request_parse", "DistributedSearchRequest", Raw(3, Int(0), Str(U("u")), Int(5)), new[] { "Username", "Token", "Query" }),
            ("dist_search_request_parse", "DistributedSearchRequest", new byte[] { 1, 0, 0, 0 }, new[] { "Username", "Token", "Query" }),
        };
        foreach (var (fn, type, b, props) in parse)
        {
            cases.Add((fn, new object?[] { Hex(b) }, Parse(type, b, props)));
        }
    }

    static object? UserInfoOut(byte[] b)
    {
        object? r = Static("Soulseek.UserInfoResponseFactory", "FromByteArray", b);
        return r is UserInfo u ? new object?[] { u.Description, u.HasPicture, u.Picture == null ? null : Hex(u.Picture), u.UploadSlots, u.QueueLength, u.HasFreeUploadSlot } : r;
    }
}
