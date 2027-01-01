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
using Path = System.IO.Path;
using StreamWriter = System.IO.StreamWriter;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.Json;
using Soulseek;
using File = Soulseek.File;
using Directory = Soulseek.Directory;

/// <summary>
/// Wave 2: the Soulseek wire format. Soulseek.NET's message classes are internal, so they are
/// reached through reflection; nothing in the app's build changes for this.
/// </summary>
static partial class Wave2
{
    static readonly Assembly Slsk = typeof(SearchResponse).Assembly;

    static Type T(string name) => Slsk.GetType(name.Contains('.') ? name : "Soulseek.Messaging.Messages." + name, throwOnError: true)!;

    internal static object New(string type, params object?[] args) => Activator.CreateInstance(T(type), BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic, null, args, null)!;

    internal static byte[] Bytes(object message) => (byte[])message.GetType().GetMethod("ToByteArray")!.Invoke(message, null)!;

    internal static object? Static(string type, string method, params object?[] args)
    {
        try
        {
            return T(type).GetMethod(method, BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic)!.Invoke(null, args);
        }
        catch (TargetInvocationException e)
        {
            return new Dictionary<string, object?> { ["error"] = e.InnerException!.GetType().Name };
        }
    }

    static string Hex(byte[] b) => Convert.ToHexString(b).ToLowerInvariant();

    /// <summary>The payload after the length and code, decompressed by Soulseek.NET's own reader.</summary>
    static byte[] DecompressedPayload(byte[] message, int codeLength)
    {
        var codeType = Slsk.GetType(codeLength == 1 ? "Soulseek.Messaging.MessageCode+Initialization" : "Soulseek.Messaging.MessageCode+Peer")!;
        var readerType = Slsk.GetType("Soulseek.Messaging.MessageReader`1")!.MakeGenericType(codeType);
        var reader = Activator.CreateInstance(readerType, message)!;
        readerType.GetMethod("Decompress")!.Invoke(reader, null);
        return ((Memory<byte>)readerType.GetProperty("Payload")!.GetValue(reader)!).ToArray();
    }

    static readonly string[] Strings =
    {
        "", "a", "user name", "p@ss:w0rd", "été", "日本", "🎵", "back\\slash\\path.mp3", "\0nul", new string('x', 300),
    };

    static File F(int code, string name, long size, string ext, params (FileAttributeType, int)[] attrs) =>
        new File(code, name, size, ext, attrs.Select(a => new FileAttribute(a.Item1, a.Item2)).ToList());

    internal static readonly File[] Files =
    {
        F(1, @"Music\Artist\Album\01 - Song.mp3", 5_000_000, "mp3", (FileAttributeType.BitRate, 320), (FileAttributeType.Length, 215)),
        F(1, @"Music\Artist\Album\02 - Song.flac", 30_000_000_000, "flac", (FileAttributeType.Length, 300), (FileAttributeType.BitDepth, 24), (FileAttributeType.SampleRate, 96000)),
        F(0, @"Été\\café.ogg", 0, ""),
        F(255, @"x", -1, "x", (FileAttributeType.VariableBitRate, 1)),
        F(1, @"🎵\\日本.wav", long.MaxValue, "wav"),
    };

    public static void Record(string outDir)
    {
        var cases = new List<(string fn, object?[] args, object? output)>();

        foreach (var user in Strings)
        {
            foreach (var pass in new[] { "", "secret", "üñî" })
            {
                cases.Add(("login_request", new object?[] { 7319, user, pass }, Hex(Bytes(New("LoginRequest", 7319, user, pass)))));
            }
        }
        cases.Add(("login_request", new object?[] { int.MinValue, "u", "p" }, Hex(Bytes(New("LoginRequest", int.MinValue, "u", "p")))));

        foreach (var s in Strings)
        {
            foreach (int token in new[] { 0, 1, -1, int.MaxValue, 123456 })
            {
                cases.Add(("peer_init", new object?[] { s, "P", token }, Hex(Bytes(New("PeerInit", s, "P", token)))));
            }
            cases.Add(("peer_init", new object?[] { "user", s, 7 }, Hex(Bytes(New("PeerInit", "user", s, 7)))));
        }
        foreach (int token in new[] { 0, -5, 99, int.MinValue })
        {
            cases.Add(("pierce_firewall", new object?[] { token }, Hex(Bytes(New("PierceFirewall", token)))));
        }

        // decoding: well formed, truncated, invalid UTF-8 (falls back to Latin-1), wrong code
        var peerInitInputs = new List<byte[]>();
        foreach (var s in Strings)
        {
            peerInitInputs.Add(Bytes(New("PeerInit", s, "F", 42)));
        }
        peerInitInputs.Add(Raw(1, Str(new byte[] { 0xE9, 0x74, 0xE9 }), Str(Encoding.UTF8.GetBytes("P")), Int(3)));
        peerInitInputs.Add(Raw(1, Str(new byte[] { 0xC0, 0xAF }), Str(new byte[] { 0xED, 0xA0, 0x80 }), Int(3)));
        peerInitInputs.Add(Raw(1, Str(new byte[] { 0xEF, 0xBB, 0xBF, 0x41 }), Str(new byte[] { 0xF4, 0x90, 0x80, 0x80 }), Int(3)));
        peerInitInputs.Add(Raw(1, Str(Encoding.UTF8.GetBytes("u")), Str(Encoding.UTF8.GetBytes("P"))));
        peerInitInputs.Add(Raw(1, Int(100)));
        peerInitInputs.Add(Raw(0, Int(1)));
        peerInitInputs.Add(new byte[] { 1, 0, 0, 0 });
        peerInitInputs.Add(Raw(1, Str(Encoding.UTF8.GetBytes("u")), Str(Encoding.UTF8.GetBytes("P")), Int(1), Int(2)));
        foreach (var input in peerInitInputs)
        {
            var args = new object?[] { input, null };
            bool ok = (bool)T("PeerInit").GetMethod("TryFromByteArray")!.Invoke(null, args)!;
            object? parsed = ok ? new object?[] { Prop(args[1], "Username"), Prop(args[1], "ConnectionType"), Prop(args[1], "Token") } : null;
            cases.Add(("peer_init_parse", new object?[] { Hex(input) }, parsed));
        }

        // login responses from the server
        var loginInputs = new List<byte[]>
        {
            Raw4(1, new byte[] { 1 }, Str(Encoding.UTF8.GetBytes("Welcome")), new byte[] { 4, 3, 2, 1 }, Str(Encoding.UTF8.GetBytes("abc123")), new byte[] { 1 }),
            Raw4(1, new byte[] { 1 }, Str(Encoding.UTF8.GetBytes("Hi")), new byte[] { 1, 0, 168, 192 }, Str(Array.Empty<byte>()), new byte[] { 0 }),
            Raw4(1, new byte[] { 0 }, Str(Encoding.UTF8.GetBytes("INVALIDPASS"))),
            Raw4(1, new byte[] { 0 }, Str(Encoding.UTF8.GetBytes("INVALIDUSERNAME")), Str(Encoding.UTF8.GetBytes("Nickname is empty."))),
            Raw4(1, new byte[] { 0 }, Str(Encoding.UTF8.GetBytes("X")), Str(Encoding.UTF8.GetBytes(" \t"))),
            Raw4(1, new byte[] { 2 }, Str(Encoding.UTF8.GetBytes("odd"))),
            Raw4(1, new byte[] { 1 }, Str(Encoding.UTF8.GetBytes("short"))),
            Raw4(2, new byte[] { 1 }),
        };
        foreach (var input in loginInputs)
        {
            object? r = Static("LoginResponse", "FromByteArray", input);
            object? output = r is Dictionary<string, object?> err ? err : new object?[]
            {
                Prop(r, "Succeeded"), Prop(r, "Message"), Prop(r, "IPAddress")?.ToString(), Prop(r, "Hash"), Prop(r, "IsSupporter"),
            };
            cases.Add(("login_response", new object?[] { Hex(input) }, output));
        }

        // search responses: compressed, so encoded messages are compared after decompression
        var responses = new List<SearchResponse>
        {
            new SearchResponse("user", 1, true, 1000, 0, Files.Take(2)),
            new SearchResponse("üser", -7, false, int.MaxValue, 99, Files, Files.Skip(3)),
            new SearchResponse("", 0, false, 0, 0, Array.Empty<File>()),
        };
        foreach (var r in responses)
        {
            byte[] encoded = (byte[])Static("SearchResponseFactory", "ToByteArray", r)!;
            cases.Add(("search_response_encode", new object?[] { Json(r) }, Hex(DecompressedPayload(encoded, 4))));
            cases.Add(("search_response_parse", new object?[] { Hex(encoded) }, Json((SearchResponse)Static("SearchResponseFactory", "FromByteArray", encoded)!)));
        }
        // a response without the unknown integer and locked files, as older clients send it
        cases.Add(("search_response_parse", new object?[] { Hex(PeerZ(9, Str(Encoding.UTF8.GetBytes("old")), Int(5), Int(0), new byte[] { 1 }, Int(10), Int(2))) },
            ParseSearch(PeerZ(9, Str(Encoding.UTF8.GetBytes("old")), Int(5), Int(0), new byte[] { 1 }, Int(10), Int(2)))));
        // a 32-bit file size that overflowed, as Soulseek NS sends sizes over 2 GB
        var overflow = PeerZ(9, Str(Encoding.UTF8.GetBytes("ns")), Int(1), Int(1),
            new byte[] { 1 }, Str(new byte[] { 0x61, 0xE9 }), BitConverter.GetBytes(unchecked((long)0xFFFFFFFF_80000000)), Str(Encoding.UTF8.GetBytes("mp3")), Int(0),
            new byte[] { 0 }, Int(1), Int(0));
        cases.Add(("search_response_parse", new object?[] { Hex(overflow) }, ParseSearch(overflow)));
        cases.Add(("search_response_parse", new object?[] { Hex(PeerZ(5, Int(0))) }, ParseSearch(PeerZ(5, Int(0)))));

        // browse responses
        var browses = new[]
        {
            new BrowseResponse(new[] { new Directory(@"Music\Artist\Album", Files.Take(2)), new Directory("empty") }),
            new BrowseResponse(new[] { new Directory("a", Files) }, new[] { new Directory("locked", Files.Skip(4)) }),
            new BrowseResponse(),
        };
        foreach (var b in browses)
        {
            byte[] encoded = (byte[])Static("BrowseResponseFactory", "ToByteArray", b)!;
            cases.Add(("browse_response_encode", new object?[] { Json(b) }, Hex(DecompressedPayload(encoded, 4))));
            cases.Add(("browse_response_parse", new object?[] { Hex(encoded) }, Json((BrowseResponse)Static("BrowseResponseFactory", "FromByteArray", encoded)!)));
        }
        var latinDir = PeerZ(5, Int(1), Str(new byte[] { 0x43, 0xE9 }), Int(1), new byte[] { 1 }, Str(Encoding.UTF8.GetBytes("f.mp3")), BitConverter.GetBytes(10L), Str(Encoding.UTF8.GetBytes("mp3")), Int(0));
        cases.Add(("browse_response_parse", new object?[] { Hex(latinDir) }, ParseBrowse(latinDir)));
        cases.Add(("browse_response_parse", new object?[] { Hex(PeerZ(5, Int(0), Int(0))) }, ParseBrowse(PeerZ(5, Int(0), Int(0)))));
        cases.Add(("browse_response_parse", new object?[] { Hex(PeerZ(9, Int(0))) }, ParseBrowse(PeerZ(9, Int(0)))));
        cases.Add(("browse_response_parse", new object?[] { Hex(Raw4(5, Int(0))) }, ParseBrowse(Raw4(5, Int(0)))));

        RecordPeer(cases);

        using var w = new StreamWriter(Path.Combine(outDir, "protocol.jsonl")) { NewLine = "\n" };
        foreach (var (fn, args, output) in cases)
        {
            w.WriteLine(JsonSerializer.Serialize(new Dictionary<string, object?> { ["fn"] = fn, ["args"] = args, ["out"] = output }));
        }
    }

    static object? ParseSearch(byte[] bytes) => Static("SearchResponseFactory", "FromByteArray", bytes) is SearchResponse r ? Json(r) : Static("SearchResponseFactory", "FromByteArray", bytes);

    static object? ParseBrowse(byte[] bytes) => Static("BrowseResponseFactory", "FromByteArray", bytes) is BrowseResponse r ? Json(r) : Static("BrowseResponseFactory", "FromByteArray", bytes);

    static object? Prop(object? o, string name) => o?.GetType().GetProperty(name)!.GetValue(o);

    internal static object Json(File f) => new Dictionary<string, object?>
    {
        ["code"] = f.Code, ["filename"] = f.Filename, ["size"] = f.Size, ["extension"] = f.Extension,
        ["attributes"] = f.Attributes.Select(a => new[] { (int)a.Type, a.Value }).ToList(),
        ["is_latin1"] = f.IsLatin1Decoded, ["is_directory_latin1"] = f.IsDirectoryLatin1Decoded,
    };

    internal static object Json(Directory d) => new Dictionary<string, object?> { ["name"] = d.Name, ["files"] = d.Files.Select(Json).ToList(), ["is_latin1"] = d.DecodedViaLatin1 };

    internal static object Json(SearchResponse r) => new Dictionary<string, object?>
    {
        ["username"] = r.Username, ["token"] = r.Token, ["has_free_upload_slot"] = r.HasFreeUploadSlot, ["upload_speed"] = r.UploadSpeed,
        ["queue_length"] = r.QueueLength, ["files"] = r.Files.Select(Json).ToList(), ["locked_files"] = r.LockedFiles.Select(Json).ToList(),
    };

    internal static object Json(BrowseResponse b) => new Dictionary<string, object?>
    {
        ["directories"] = b.Directories.Select(Json).ToList(), ["locked_directories"] = b.LockedDirectories.Select(Json).ToList(),
    };

    static byte[] Int(int v) => BitConverter.GetBytes(v);

    static byte[] Str(byte[] b) => Int(b.Length).Concat(b).ToArray();

    /// <summary>A message with a one-byte code (initialization), built by hand.</summary>
    static byte[] Raw(byte code, params byte[][] parts)
    {
        var body = new[] { code }.Concat(parts.SelectMany(p => p)).ToArray();
        return Int(body.Length).Concat(body).ToArray();
    }

    /// <summary>A message with a four-byte code (server, peer), built by hand.</summary>
    static byte[] Raw4(int code, params byte[][] parts)
    {
        var body = Int(code).Concat(parts.SelectMany(p => p)).ToArray();
        return Int(body.Length).Concat(body).ToArray();
    }

    /// <summary>A peer message whose payload is zlib-compressed by Soulseek.NET's own builder.</summary>
    static byte[] PeerZ(int code, params byte[][] parts)
    {
        var builderType = Slsk.GetType("Soulseek.Messaging.MessageBuilder")!;
        var builder = Activator.CreateInstance(builderType, true)!;
        var codeType = Slsk.GetType("Soulseek.Messaging.MessageCode+Peer")!;
        builderType.GetMethod("WriteCode", new[] { codeType })!.Invoke(builder, new[] { Enum.ToObject(codeType, code) });
        builderType.GetMethod("WriteBytes")!.Invoke(builder, new object[] { parts.SelectMany(p => p).ToArray() });
        builderType.GetMethod("Compress")!.Invoke(builder, null);
        return (byte[])builderType.GetMethod("Build")!.Invoke(builder, null)!;
    }
}
