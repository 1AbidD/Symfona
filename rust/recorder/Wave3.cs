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
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using Soulseek;
using Path = System.IO.Path;
using IOFile = System.IO.File;

/// <summary>
/// Wave 3: the network client, against a scripted fake server on localhost (ADR-021).
/// Each scenario writes a transcript: the server's rules, the bytes each side sent, the
/// client's events and the result of the call.
/// </summary>
static class Wave3
{
    /// <summary>When the client sends a message with <c>Code</c>, the server answers <c>Reply</c> (hex), or closes the connection.</summary>
    /// <summary><c>PeerSends</c>: what the fake peer a <c>Peer</c> action starts sends right after its first message.</summary>
    sealed record Rule(int Code, string? Reply, bool Close = false, string? Peer = null, string? PeerSends = null);

    /// <summary><c>ListenPort</c> null leaves the client's listener off.</summary>
    sealed record Scenario(string Name, Rule[] Rules, string Username = "user", string Password = "pass", int MessageTimeout = 1500, bool DisconnectAtEnd = true, bool AutoAcknowledge = true, Call[]? Calls = null, int? ListenPort = null, Rule[]? PeerRules = null, int PeerConnectTimeout = 10000, string? PeerOnConnect = null, int PeerInactivityTimeout = 15000,
        string? TransferData = null, int TransferCut = -1, int RemoteToken = 0, int TransferPierceToken = -1, bool Sharing = false,
        long ReceiveOffset = -1, bool ReceiveLinger = false,
        string? GreetOnly = null, string? PeerLater = null, int DistributedConnectTimeout = 10000);

    /// <summary>A client method called after ConnectAsync, in order, whether or not it succeeded.</summary>
    sealed record Call(string Method, object[] Args);

    static Call C(string method, params object[] args) => new(method, args);

    static async Task<object?> Done(Task t)
    {
        await t;
        return null;
    }

    /// <summary>The C# client, or with MB_RUST_CLIENT=1 the Rust one, through the same interface the app uses.</summary>
    static ISoulseekClient MakeClient(SoulseekClientOptions options)
    {
#if RUST_CLIENT
        if (Environment.GetEnvironmentVariable("MB_RUST_CLIENT") == "1")
        {
            return new Common.Native.RustSoulseekClient(7319, options);
        }
#endif
        return new SoulseekClient(7319, options);
    }

    static async Task<object?> Invoke(ISoulseekClient c, Call call)
    {
        var a = call.Args;
        string Str(int i) => (string)a[i];
        int Int(int i) => Convert.ToInt32(a[i]);
        return call.Method switch
        {
            "WatchUser" => Wave2.Dump(await c.WatchUserAsync(Str(0))),
            "GetUserStatistics" => Wave2.Dump(await c.GetUserStatisticsAsync(Str(0))),
            "SetStatus" => await Done(c.SetStatusAsync((UserPresence)Int(0))),
            "SetSharedCounts" => await Done(c.SetSharedCountsAsync(Int(0), Int(1))),
            "SetRoomTicker" => await Done(c.SetRoomTickerAsync(Str(0), Str(1))),
            "SendUploadSpeed" => await Done(c.SendUploadSpeedAsync(Int(0))),
            "SendRoomMessage" => await Done(c.SendRoomMessageAsync(Str(0), Str(1))),
            "SendPrivateMessage" => await Done(c.SendPrivateMessageAsync(Str(0), Str(1))),
            "RemovePrivateRoomModerator" => await Done(c.RemovePrivateRoomModeratorAsync(Str(0), Str(1))),
            "RemovePrivateRoomMember" => await Done(c.RemovePrivateRoomMemberAsync(Str(0), Str(1))),
            "LeaveRoom" => await Done(c.LeaveRoomAsync(Str(0))),
            "JoinRoom" => Wave2.Dump(await c.JoinRoomAsync(Str(0), (bool)a[1])),
            "GrantUserPrivileges" => await Done(c.GrantUserPrivilegesAsync(Str(0), Int(1))),
            "GetRoomList" => Wave2.Dump(await c.GetRoomListAsync()),
            "GetPrivileges" => await c.GetPrivilegesAsync(),
            "DropPrivateRoomOwnership" => await Done(c.DropPrivateRoomOwnershipAsync(Str(0))),
            "DropPrivateRoomMembership" => await Done(c.DropPrivateRoomMembershipAsync(Str(0))),
            "ChangePassword" => await Done(c.ChangePasswordAsync(Str(0))),
            "AddPrivateRoomModerator" => await Done(c.AddPrivateRoomModeratorAsync(Str(0), Str(1))),
            "AddPrivateRoomMember" => await Done(c.AddPrivateRoomMemberAsync(Str(0), Str(1))),
            "AcknowledgePrivateMessage" => await Done(c.AcknowledgePrivateMessageAsync(Int(0))),
            "GetUserInfo" => Wave2.Dump(await c.GetUserInfoAsync(Str(0))),
            "Browse" => Wave2.Json(await c.BrowseAsync(Str(0))),
            "BrowseWithTimeout" => Wave2.Json(await c.BrowseAsync(Str(0), new BrowseOptions(responseTimeout: Int(1)))),
            "GetDirectoryContents" => (await c.GetDirectoryContentsAsync(Str(0), Str(1), null, null, (bool)a[2])).Select(Wave2.Json).ToList(),
            "Delay" => await Done(Task.Delay(Int(0))),
            "Search" => await Search(c, a),
            "Download" => await Download(c, a),
            "DownloadInBackground" => await Done(Task.FromResult(Background[(string)a[1]] = Download(c, a))),
            "AwaitDownload" => await Background[(string)a[0]],
            "GetDownloadPlaceInQueue" => await c.GetDownloadPlaceInQueueAsync(Str(0), Str(1)),
            "Upload" => await Upload(c, a),
            "Reconfigure" => await c.ReconfigureOptionsAsync(new SoulseekClientOptionsPatch(
                acceptPrivateRoomInvitations: (bool?)a[0], enableListener: (bool?)a[1], listenPort: a[2] == null ? null : Convert.ToInt32(a[2]),
                enableDistributedNetwork: (bool?)a[3], acceptDistributedChildren: (bool?)a[4])),
            "CanConnect" => await CanConnect(Int(0)),
            "OccupyPort" => Occupy(Int(0)),
            _ => throw new NotSupportedException(call.Method),
        };
    }

    static readonly byte[] WatchBob = Raw4(5, S("bob"), new byte[] { 1 }, I(2), I(100), L(5), I(6), I(7), S("ID"));
    static readonly byte[] JoinRoomReply = Raw4(14, S("room"), Strs("bob"), I(1), I(2), I(1), I(100), L(5), I(6), I(7), I(1), I(3), Strs("ID"));
    static readonly byte[] JoinPrivateReply = Raw4(14, S("club"), Strs(), I(0), I(0), I(0), Strs(), S("owner"), Strs("op1"));

    const int ClientListenPort = 50123;

    // an IP address as the server writes it: the bytes reversed
    static readonly byte[] Localhost = { 1, 0, 0, 127 };

    static byte[] Address(string user, byte[] ip, int port) => Raw4(3, S(user), ip, I(port));

    static Rule[] BobAt(int port) => new[] { new Rule(1, Hex(LoginOk)), new Rule(3, Hex(Address("bob", Localhost, port))) };

    static readonly byte[] BobInfo = Raw4(16, S("hi, I'm bob ü"), new byte[] { 1 }, I(3), new byte[] { 1, 2, 3 }, I(2), I(5), new byte[] { 1 });
    static readonly byte[] BobInfoNoPicture = Raw4(16, S("bob"), new byte[] { 0 }, I(1), I(0), new byte[] { 0 });

    /// <summary>
    /// <c>Search(text, scopeType, subjects (comma separated), responseLimit, fileLimit, searchTimeout, minimumResponseFileCount,
    /// maximumPeerQueueLength, minimumPeerUploadSpeed, removeSingleCharacterSearchTerms, rejectedUsername, cancelAfter)</c>, with
    /// the options the app sets. Each response the callback gets is logged; the returned responses are sorted, since C# returns
    /// them in no set order.
    /// </summary>
    static async Task<object?> Search(ISoulseekClient c, object[] a)
    {
        var subjects = ((string)a[2]).Length == 0 ? Array.Empty<string>() : ((string)a[2]).Split(',');
        var scope = new SearchScope((SearchScopeType)Convert.ToInt32(a[1]), subjects);
        string rejected = (string)a[10];
        int cancelAfter = Convert.ToInt32(a[11]);
        var options = new SearchOptions(
            responseLimit: Convert.ToInt32(a[3]),
            fileLimit: Convert.ToInt32(a[4]),
            searchTimeout: Convert.ToInt32(a[5]),
            minimumResponseFileCount: Convert.ToInt32(a[6]),
            maximumPeerQueueLength: Convert.ToInt32(a[7]),
            minimumPeerUploadSpeed: Convert.ToInt32(a[8]),
            removeSingleCharacterSearchTerms: (bool)a[9],
            responseFilter: r => r.Username != rejected,
            responseReceived: e => CurrentLog!(Event("SearchResponse", Snap(e.Search), Wave2.Json(e.Response))));
        using var cts = cancelAfter > 0 ? new CancellationTokenSource(cancelAfter) : new CancellationTokenSource();
        var (search, responses) = await c.SearchAsync(SearchQuery.FromText((string)a[0]), scope, options: options, cancellationToken: cts.Token);
        return new Dictionary<string, object?>
        {
            ["search"] = Snap(search),
            ["responses"] = responses.Select(Wave2.Json).OrderBy(r => JsonSerializer.Serialize(r), StringComparer.Ordinal).ToList(),
        };
    }

    static Dictionary<string, object?> Snap(Search s) => new()
    {
        ["token"] = s.Token, ["state"] = (int)s.State, ["responses"] = s.ResponseCount, ["files"] = s.FileCount,
        ["locked_files"] = s.LockedFileCount, ["text"] = s.Query.SearchText,
    };

    /// <summary>Where the running scenario logs; the search callback writes its events here.</summary>
    static Action<Dictionary<string, object?>>? CurrentLog;

    static object[] Q(string text, int scope = 0, string subjects = "", int responseLimit = 250, int fileLimit = 25000, int timeout = 500,
        int minFiles = 1, int maxQueue = int.MaxValue, int minSpeed = 0, bool removeSingle = true, string reject = "", int cancelAfter = 0) =>
        new object[] { text, scope, subjects, responseLimit, fileLimit, timeout, minFiles, maxQueue, minSpeed, removeSingle, reject, cancelAfter };

    static byte[] Found(string user, int token, int uploadSpeed = 1000, int queue = 0, int files = 2, int locked = 0) =>
        (byte[])Wave2.Static("SearchResponseFactory", "ToByteArray",
            new SearchResponse(user, token, true, uploadSpeed, queue, Wave2.Files.Take(files), Wave2.Files.Skip(4).Take(locked)))!;

    static string Hexes(params byte[][] messages) => Hex(messages.SelectMany(m => m).ToArray());

    static Rule SearchRule(int code, string peer, params byte[][] responses) => new(code, null, Peer: peer, PeerSends: Hexes(responses));

    /// <summary>Whether something listens on a loopback port.</summary>
    static async Task<object?> CanConnect(int port)
    {
        try
        {
            using var tcp = new TcpClient();
            await tcp.ConnectAsync(IPAddress.Loopback, port);
            return true;
        }
        catch (SocketException)
        {
            return false;
        }
    }

    /// <summary>Ports held open for the rest of a scenario, so the client cannot listen on them.</summary>
    static readonly List<TcpListener> Occupied = new();

    static object? Occupy(int port)
    {
        var l = new TcpListener(IPAddress.Loopback, port);
        l.Start();
        Occupied.Add(l);
        return null;
    }

    static object?[] P(bool? privateRooms = null, bool? listener = null, int? port = null, bool? distributed = null, bool? children = null) =>
        new object?[] { privateRooms, listener, port, distributed, children };

    /// <summary>Downloads started in the background in this scenario, by remote filename.</summary>
    static readonly Dictionary<string, Task<object?>> Background = new();

    /// <summary>
    /// <c>Download(username, filename, size (-1: none), startOffset, cancelAfter)</c> into memory, without seeking, as the app
    /// writes to its incomplete file.
    /// </summary>
    static async Task<object?> Download(ISoulseekClient c, object[] a)
    {
        var output = new System.IO.MemoryStream();
        long sizeArg = Convert.ToInt64(a[2]);
        int cancelAfter = Convert.ToInt32(a[4]);
        using var cts = cancelAfter > 0 ? new CancellationTokenSource(cancelAfter) : new CancellationTokenSource();
        var t = await c.DownloadAsync((string)a[0], (string)a[1], () => Task.FromResult<System.IO.Stream>(output), sizeArg == -1 ? null : sizeArg, Convert.ToInt64(a[3]),
            options: new TransferOptions(seekOutputStreamAutomatically: false), cancellationToken: cts.Token);
        return new Dictionary<string, object?> { ["transfer"] = TransferJson(t), ["output"] = Hex(output.ToArray()) };
    }

    /// <summary>
    /// <c>Upload(username, filename, size, cancelAfter, slotWait, slotFails, lingerTime)</c> of the song, from a seekable
    /// stream, with the app's slot callbacks: the slot comes after <c>slotWait</c> ms, or fails.
    /// </summary>
    static async Task<object?> Upload(ISoulseekClient c, object[] a)
    {
        var data = Convert.FromHexString(SongData);
        int cancelAfter = Convert.ToInt32(a[3]);
        int slotWait = Convert.ToInt32(a[4]);
        bool slotFails = (bool)a[5];
        using var cts = cancelAfter > 0 ? new CancellationTokenSource(cancelAfter) : new CancellationTokenSource();
        var options = new TransferOptions(
            maximumLingerTime: Convert.ToInt32(a[6]),
            slotAwaiter: async (_, token) =>
            {
                if (slotFails)
                {
                    throw new InvalidOperationException("no slot");
                }
                if (slotWait > 0)
                {
                    await Task.Delay(slotWait, token);
                }
            },
            slotReleased: t => CurrentLog!(Event("SlotReleased", t.Filename)));
        var t = await c.UploadAsync((string)a[0], (string)a[1], Convert.ToInt64(a[2]), _ => Task.FromResult<System.IO.Stream>(new System.IO.MemoryStream(data)),
            options: options, cancellationToken: cts.Token);
        return new Dictionary<string, object?> { ["transfer"] = TransferJson(t) };
    }

    static object[] U(string file = Song, long size = 1000, int cancelAfter = 0, int slotWait = 0, bool slotFails = false, int linger = 3000, string user = "bob") =>
        new object[] { user, file, size, cancelAfter, slotWait, slotFails, linger };

    static Dictionary<string, object?> TransferJson(Transfer t) => new()
    {
        ["direction"] = (int)t.Direction, ["username"] = t.Username, ["filename"] = t.Filename, ["token"] = t.Token, ["state"] = (int)t.State,
        ["size"] = t.Size, ["start_offset"] = t.StartOffset, ["bytes"] = t.BytesTransferred, ["remote_token"] = t.RemoteToken,
        ["exception"] = t.Exception?.GetType().Name,
    };

    static object[] D(string file, long size = 1000, long offset = 0, int cancelAfter = 0, string user = "bob") => new object[] { user, file, size, offset, cancelAfter };

    const string Song = "Music\\Album\\01 - Song.mp3";

    static readonly string SongData = Hex(Enumerable.Range(0, 1000).Select(i => (byte)(i * 7 + 3)).ToArray());

    static byte[] Allowed(int token, long size) => Raw4(41, I(token), new byte[] { 1 }, L(size));

    static byte[] NotAllowed(int token, string message) => Raw4(41, I(token), new byte[] { 0 }, S(message));

    // the uploader's own TransferRequest once we reach the front of its queue: direction 1 (upload), its token, the file, its size
    static byte[] ReadyToSend(int remoteToken, string file, long size) => Raw4(40, I(1), I(remoteToken), S(file), L(size));

    static Rule Then(int code, params byte[][] replies) => new(code, Hexes(replies));

    // the app's answers to peers come from its resolvers (ADR-020); these cover each outcome: an answer, none, an empty one,
    // a refusal, and an error
    static Task<UserInfo> ShareUserInfo(string user, IPEndPoint ip) =>
        user == "crash" ? throw new InvalidOperationException("no info") : Task.FromResult(new UserInfo($"info for {user}", 3, 2, true, new byte[] { 9, 8 }));

    static Task<BrowseResponse> ShareBrowse(string user, IPEndPoint ip) =>
        Task.FromResult(new BrowseResponse(new[] { new Directory("Shared\\Album", Wave2.Files.Take(2)) }));

    static Task<SearchResponse> ShareSearch(string user, int token, SearchQuery query) => Task.FromResult<SearchResponse>(
        query.SearchText.Contains("nothing") ? null! :
        query.SearchText.Contains("empty") ? new SearchResponse("user", token, true, 100, 0, Array.Empty<File>()) :
        new SearchResponse("user", token, true, 1000, 0, Wave2.Files.Take(2)));

    static Task<IEnumerable<Directory>> ShareDirectory(string user, IPEndPoint ip, int token, string directory) =>
        directory == "boom" ? throw new InvalidOperationException("boom") :
        Task.FromResult<IEnumerable<Directory>>(directory == "missing" ? null! : new[] { new Directory(directory, Wave2.Files.Take(1)) });

    static Task ShareEnqueue(string user, IPEndPoint ip, string file) =>
        file == "denied.mp3" ? throw new DownloadEnqueueException("Not shared.") :
        file == "crash.mp3" ? throw new InvalidOperationException("disk full") : Task.CompletedTask;

    static Task<int?> SharePlace(string user, IPEndPoint ip, string file) =>
        file == "crash.mp3" ? throw new InvalidOperationException("no queue") : Task.FromResult<int?>(file == "unknown.mp3" ? null : 3);

    // what a peer asks of us
    static readonly byte[][] PeerAsks =
    {
        Raw4(15), Raw4(4), Raw4(8, I(11), S("two words")), Raw4(8, I(12), S("nothing here")), Raw4(8, I(13), S("empty one")),
        Raw4(36, I(21), S("Music\\Album")), Raw4(36, I(22), S("missing")), Raw4(36, I(23), S("boom")),
        Raw4(43, S("song.mp3")), Raw4(43, S("denied.mp3")), Raw4(43, S("crash.mp3")),
        Raw4(40, I(0), I(31), S("song.mp3")), Raw4(40, I(0), I(32), S("denied.mp3")),
        Raw4(51, S("song.mp3")), Raw4(51, S("unknown.mp3")), Raw4(51, S("crash.mp3")),
    };

    // distributed messages carry a 1-byte code
    static byte[] Dist(byte code, params byte[][] parts) => Frame(new[] { code }.Concat(parts.SelectMany(p => p)).ToArray());

    static byte[] DistSearch(string user, int token, string query) => Dist(3, I(0), S(user), I(token), S(query));

    // the server wraps a distributed message for a branch root: its 4-byte code 93, then the distributed code and body
    static byte[] Embedded(byte[] distributed) => Raw4(93, distributed.Skip(4).ToArray());

    static byte[] NetInfo(params (string User, int Port)[] parents) =>
        Raw4(102, I(parents.Length), parents.SelectMany(p => S(p.User).Concat(Localhost).Concat(I(p.Port))).ToArray());

    static Rule[] AliceAndLogin(params Rule[] rules) =>
        new[] { new Rule(1, Hex(LoginOk)), new Rule(3, Hex(Address("alice", Localhost, PeerPortValue))) }.Concat(rules).ToArray();

    static byte[] BrowseReply(BrowseResponse b) => (byte[])Wave2.Static("BrowseResponseFactory", "ToByteArray", b)!;

    static byte[] FolderReply(int token, params Directory[] dirs) => Wave2.Bytes(Wave2.New("FolderContentsResponse", token, "Music\\Album", dirs));

    static readonly byte[] BobShares = BrowseReply(new BrowseResponse(
        new[] { new Directory("Music\\Album", Wave2.Files.Take(2)), new Directory("empty") },
        new[] { new Directory("locked", Wave2.Files.Skip(4)) }));

    // claims 1000 bytes, sends 10, and the peer then hangs up
    static readonly byte[] BrowseCutShort = BitConverter.GetBytes(1000).Concat(I(5)).Concat(new byte[10]).ToArray();

    static Call[] BadArguments() => new[]
    {
        C("WatchUser", " "), C("WatchUser", "　"), C("GetUserStatistics", ""), C("SetSharedCounts", -1, 0), C("SetSharedCounts", 0, -1),
        C("SetRoomTicker", " ", "x"), C("SetRoomTicker", "r", ""), C("SendUploadSpeed", 0), C("SendRoomMessage", "", "x"), C("SendRoomMessage", "r", ""),
        C("SendPrivateMessage", "\t", "x"), C("SendPrivateMessage", "u", ""), C("RemovePrivateRoomModerator", "", "u"), C("RemovePrivateRoomModerator", "r", " "),
        C("RemovePrivateRoomMember", " ", "u"), C("RemovePrivateRoomMember", "r", ""), C("LeaveRoom", ""), C("JoinRoom", " ", false),
        C("GrantUserPrivileges", "", 1), C("GrantUserPrivileges", "u", 0), C("DropPrivateRoomOwnership", ""), C("DropPrivateRoomMembership", "\n"),
        C("ChangePassword", " "), C("AddPrivateRoomModerator", "", "u"), C("AddPrivateRoomModerator", "r", ""), C("AddPrivateRoomMember", "", "u"),
        C("AddPrivateRoomMember", "r", " "), C("AcknowledgePrivateMessage", -1),
    };

    static Call[] EveryMethod() => new[]
    {
        C("WatchUser", "bob"), C("GetUserStatistics", "bob"), C("JoinRoom", "room", false), C("JoinRoom", "club", true), C("LeaveRoom", "room"),
        C("GetRoomList"), C("GetPrivileges"), C("ChangePassword", "newpäss"),
        C("AddPrivateRoomMember", "club", "a"), C("RemovePrivateRoomMember", "club", "a"), C("AddPrivateRoomModerator", "club", "a"), C("RemovePrivateRoomModerator", "club", "a"),
        C("DropPrivateRoomMembership", "club"), C("DropPrivateRoomOwnership", "club"),
        C("SetStatus", 1), C("SetSharedCounts", 3, 40), C("SetRoomTicker", "room", "ticker 🎵"), C("SendUploadSpeed", 1000),
        C("SendRoomMessage", "room", "hello"), C("SendPrivateMessage", "bob", "hey ü"), C("GrantUserPrivileges", "bob", 3), C("AcknowledgePrivateMessage", 0),
        C("WatchUser", "​"),
    };

    static string Hex(byte[] b) => Convert.ToHexString(b).ToLowerInvariant();

    static byte[] Raw4(int code, params byte[][] parts)
    {
        var body = BitConverter.GetBytes(code).Concat(parts.SelectMany(p => p)).ToArray();
        return BitConverter.GetBytes(body.Length).Concat(body).ToArray();
    }

    static byte[] S(string s)
    {
        var b = Encoding.UTF8.GetBytes(s);
        return BitConverter.GetBytes(b.Length).Concat(b).ToArray();
    }

    static byte[] I(int v) => BitConverter.GetBytes(v);

    static byte[] L(long v) => BitConverter.GetBytes(v);

    static byte[] Strs(params string[] s) => I(s.Length).Concat(s.SelectMany(S)).ToArray();

    static readonly byte[] LoginOk = Raw4(1, new byte[] { 1 }, S("Welcome"), new byte[] { 1, 0, 0, 127 }, S("hash"), new byte[] { 0 });
    static readonly byte[] LoginOkSupporter = Raw4(1, new byte[] { 1 }, S("Welcome"), new byte[] { 1, 0, 0, 127 }, S("hash"), new byte[] { 1 });
    static readonly byte[] LoginBad = Raw4(1, new byte[] { 0 }, S("INVALIDPASS"));

    /// <summary>The server sends <paramref name="messages"/> when the client sends HaveNoParents (71), its last configuration message.</summary>
    static Rule[] AfterLogin(params byte[][] messages) => new[] { new Rule(1, Hex(LoginOk)), new Rule(71, Hex(messages.SelectMany(m => m).ToArray())) };

    public static void Record(string outDir)
    {
        var scenarios = new[]
        {
            new Scenario("login_ok", new[] { new Rule(1, Hex(LoginOk)) }),
            new Scenario("login_ok_supporter", new[] { new Rule(1, Hex(LoginOkSupporter)) }),
            new Scenario("login_ok_unicode_user", new[] { new Rule(1, Hex(LoginOk)) }, Username: "üser 🎵", Password: "päss"),
            new Scenario("login_rejected", new[] { new Rule(1, Hex(LoginBad)) }),
            new Scenario("login_no_reply_times_out", Array.Empty<Rule>(), MessageTimeout: 500),
            new Scenario("login_server_closes", new[] { new Rule(1, null, Close: true) }),
            new Scenario("server_closes_after_login", new[] { new Rule(1, Hex(LoginOk)), new Rule(71, null, Close: true) }, DisconnectAtEnd: false),

            // the server message handler (ServerMessageHandler.cs)
            new Scenario("server_info", AfterLogin(Raw4(83, I(1)), Raw4(84, I(50)), Raw4(104, I(720)), Raw4(83, I(2)))),
            new Scenario("private_rooms", AfterLogin(
                Raw4(139, S("club")), Raw4(140, S("club")), Raw4(145, S("club")), Raw4(146, S("clüb")),
                Raw4(133, S("club"), Strs("a", "b")), Raw4(148, S("club"), Strs()),
                Raw4(143, S("club"), S("a")), Raw4(144, S("club"), S("b")))),
            new Scenario("chat_rooms", AfterLogin(
                Raw4(13, S("room"), S("bob"), S("hi 🎵")), Raw4(152, S("room"), S("bob"), S("public")),
                Raw4(16, S("room"), S("eve"), I(2), I(1000), L(5_000_000_000), I(10), I(2), I(1), S("ID")),
                Raw4(17, S("room"), S("eve")), Raw4(15, S("room")),
                Raw4(113, S("room"), I(2), S("bob"), S("t1"), S("eve"), S("t2")), Raw4(114, S("room"), S("bob"), S("t3")), Raw4(115, S("room"), S("bob")),
                Raw4(64, Strs("pub1", "pub2"), I(2), I(5), I(7), Strs("own"), I(1), I(3), Strs(), I(0), Strs("own")))),
            new Scenario("users_and_privileges", AfterLogin(
                Raw4(7, S("bob"), I(2), new byte[] { 1 }), Raw4(36, S("bob"), I(300), L(42), I(1000), I(20)),
                Raw4(69, Strs("p1", "p2")), Raw4(91, S("p3")), Raw4(124, I(77), S("bob")),
                Raw4(22, I(5), I(1700000000), S("bob"), S("hello"), new byte[] { 1 }),
                Raw4(22, I(0), I(0), S("bob"), S("old"), new byte[] { 0 }),
                Raw4(160, Strs("bad", "phrase")), Raw4(66, S("admin says")),
                Raw4(1001, I(9), S("bob")), Raw4(1001, I(10)), Raw4(130))),
            new Scenario("no_auto_acknowledge", AfterLogin(Raw4(124, I(77), S("bob")), Raw4(22, I(5), I(1700000000), S("bob"), S("hello"), new byte[] { 1 })), AutoAcknowledge: false),
            new Scenario("bad_and_unknown_messages", AfterLogin(
                Raw4(22, I(5)), Raw4(9999, I(1)), Raw4(7, S("x")), Raw4(66, S("still alive")),
                Raw4(22, I(-1), I(0), S("bob"), S("negative id"), new byte[] { 1 }), Raw4(124, I(-2), S("bob")))),
            new Scenario("kicked_from_server", AfterLogin(Raw4(41)), DisconnectAtEnd: false),

            // the server request methods
            new Scenario("requests_ok", new[]
            {
                new Rule(1, Hex(LoginOk)), new Rule(5, Hex(WatchBob)), new Rule(36, Hex(Raw4(36, S("bob"), I(300), L(42), I(1000), I(20)))),
                new Rule(14, Hex(JoinRoomReply)), new Rule(14, Hex(JoinPrivateReply)), new Rule(15, Hex(Raw4(15, S("room")))),
                new Rule(64, Hex(Raw4(64, Strs("pub1"), I(1), I(5), Strs(), I(0), Strs(), I(0), Strs()))), new Rule(92, Hex(Raw4(92, I(3600)))),
                new Rule(142, Hex(Raw4(142, S("newpäss")))),
                new Rule(134, Hex(Raw4(134, S("club"), S("a")))), new Rule(135, Hex(Raw4(135, S("club"), S("a")))),
                new Rule(143, Hex(Raw4(143, S("club"), S("a")))), new Rule(144, Hex(Raw4(144, S("club"), S("a")))),
                new Rule(136, Hex(Raw4(140, S("club")))), new Rule(137, Hex(Raw4(140, S("club")))),
            }, Calls: EveryMethod()),
            new Scenario("requests_rejected", new[]
            {
                new Rule(1, Hex(LoginOk)), new Rule(5, Hex(Raw4(5, S("ghost"), new byte[] { 0 }))),
                new Rule(14, Hex(Raw4(1003, S("closed")))), new Rule(142, Hex(Raw4(142, S("other")))),
            }, Calls: new[] { C("WatchUser", "ghost"), C("JoinRoom", "closed", false), C("ChangePassword", "newpass") }),
            new Scenario("requests_time_out", new[] { new Rule(1, Hex(LoginOk)) }, MessageTimeout: 500, Calls: new[]
            {
                C("JoinRoom", "room", false), C("LeaveRoom", "room"), C("GetRoomList"), C("GetUserStatistics", "bob"), C("AddPrivateRoomMember", "club", "a"),
            }),
            new Scenario("requests_bad_arguments", new[] { new Rule(1, Hex(LoginOk)) }, Calls: BadArguments()),
            new Scenario("requests_when_disconnected", new[] { new Rule(1, Hex(LoginBad)) }, Calls: new[]
            {
                C("GetRoomList"), C("SendUploadSpeed", 0), C("AcknowledgePrivateMessage", 1), C("WatchUser", "bob"), C("SetStatus", 1), C("GetPrivileges"),
            }),

            // peer connections and the listener (PeerConnectionManager.cs, ListenerHandler.cs)
            new Scenario("peer_user_info_direct", new[] { new Rule(1, Hex(LoginOk)), new Rule(3, Hex(Address("bob", Localhost, PeerPortValue))) },
                ListenPort: ClientListenPort, PeerRules: new[] { new Rule(15, Hex(BobInfo)) }, Calls: new[] { C("GetUserInfo", "bob") }),
            new Scenario("peer_user_info_indirect", new[] { new Rule(1, Hex(LoginOk)), new Rule(3, Hex(Address("bob", Localhost, ClosedPortValue))), new Rule(18, null, Peer: "pierce") },
                ListenPort: ClientListenPort, PeerConnectTimeout: 1000, PeerRules: new[] { new Rule(15, Hex(BobInfo)) }, Calls: new[] { C("GetUserInfo", "bob") }),
            new Scenario("peer_inbound_connection_reused", new[] { new Rule(1, Hex(LoginOk)), new Rule(71, null, Peer: "init:bob:5"), new Rule(3, Hex(Address("bob", Localhost, ClosedPortValue))) },
                ListenPort: ClientListenPort, PeerRules: new[] { new Rule(15, Hex(BobInfoNoPicture)) }, Calls: new[] { C("Delay", 300), C("GetUserInfo", "bob") }),
            new Scenario("peer_unreachable", new[] { new Rule(1, Hex(LoginOk)), new Rule(3, Hex(Address("bob", Localhost, ClosedPortValue))) },
                ListenPort: ClientListenPort, PeerConnectTimeout: 1000, Calls: new[] { C("GetUserInfo", "bob") }),
            new Scenario("peer_offline_and_no_reply", new[] { new Rule(1, Hex(LoginOk)), new Rule(3, Hex(Address("ghost", new byte[] { 0, 0, 0, 0 }, 0))), new Rule(3, Hex(Address("bob", Localhost, PeerPortValue))) },
                MessageTimeout: 500, Calls: new[] { C("GetUserInfo", "ghost"), C("GetUserInfo", "bob"), C("GetUserInfo", " ") }),

            // browse and folder contents over peer connections
            new Scenario("peer_browse_and_folder_contents", BobAt(PeerPortValue), ListenPort: ClientListenPort,
                PeerRules: new[]
                {
                    new Rule(4, Hex(BobShares)),
                    new Rule(36, Hex(FolderReply(2, new Directory("Music\\Album", Wave2.Files.Take(2))))),
                    new Rule(36, Hex(FolderReply(4))),
                },
                Calls: new[]
                {
                    C("Browse", "bob"), C("GetDirectoryContents", "bob", "Music\\Album", false), C("GetDirectoryContents", "bob", "Music\\Album", true),
                    C("GetDirectoryContents", "bob", " ", false), C("GetDirectoryContents", "\t", "x", false), C("Browse", " "),
                }),
            new Scenario("peer_browse_invalid_reply", BobAt(PeerPortValue), MessageTimeout: 500,
                PeerRules: new[] { new Rule(4, Hex(Raw4(5, new byte[] { 1, 2, 3 }))) },
                Calls: new[] { C("Browse", "bob"), C("GetDirectoryContents", "bob", "Music\\Album", false) }),
            new Scenario("peer_browse_no_reply", BobAt(PeerPortValue), Calls: new[] { C("BrowseWithTimeout", "bob", 500) }),
            new Scenario("peer_browse_connection_lost", BobAt(PeerPortValue),
                PeerRules: new[] { new Rule(4, Hex(BrowseCutShort), Close: true) }, Calls: new[] { C("Browse", "bob") }),

            // the inactivity timeout of peer connections (Connection.cs)
            new Scenario("peer_idle_connection_closes", BobAt(PeerPortValue), ListenPort: ClientListenPort, PeerInactivityTimeout: 500,
                PeerRules: new[] { new Rule(15, Hex(BobInfo)) },
                Calls: new[] { C("GetUserInfo", "bob"), C("Delay", 1000), C("GetUserInfo", "bob") }),
            new Scenario("peer_browse_stalls", BobAt(PeerPortValue), PeerInactivityTimeout: 500,
                PeerRules: new[] { new Rule(4, Hex(BrowseCutShort)) }, Calls: new[] { C("Browse", "bob") }),

            // searches (SoulseekClient.SearchToCallbackAsync, SearchInternal.cs)
            new Scenario("search_network", new[]
            {
                new Rule(1, Hex(LoginOk)),
                SearchRule(26, "init:bob:5", Found("bob", 0), Found("bob", 0, files: 0), Found("bob", 99), Found("bob", 0, queue: 10, files: 1, locked: 1)),
            }, ListenPort: ClientListenPort, Calls: new[] { new Call("Search", Q("my song x -live")) }),
            new Scenario("search_limits_and_filter", new[]
            {
                new Rule(1, Hex(LoginOk)),
                SearchRule(26, "init:bob:5", Found("eve", 0), Found("bob", 0, queue: 10), Found("bob", 0, uploadSpeed: 50), Found("bob", 0), Found("bob", 0), Found("bob", 0)),
                SearchRule(26, "init:carl:6", Found("carl", 1, files: 2), Found("carl", 1, files: 2), Found("carl", 1)),
            }, ListenPort: ClientListenPort, Calls: new[]
            {
                new Call("Search", Q("first search", responseLimit: 2, maxQueue: 5, minSpeed: 100, reject: "eve")),
                new Call("Search", Q("second search", fileLimit: 3)),
            }),
            new Scenario("search_scopes_and_bad_queries", new[] { new Rule(1, Hex(LoginOk)) }, Calls: new[]
            {
                new Call("Search", Q("for users", scope: 1, subjects: "bob,eve", timeout: 200)),
                new Call("Search", Q("in a room", scope: 2, subjects: "room1", timeout: 200)),
                new Call("Search", Q("on my wishlist", scope: 3, timeout: 200)),
                new Call("Search", Q("keep a b", removeSingle: false, timeout: 200)),
                new Call("Search", Q("double  space", removeSingle: false, timeout: 200)),
                new Call("Search", Q("  ")), new Call("Search", Q("-only -terms")), new Call("Search", Q("a b")),
                new Call("Search", Q("x", scope: 2, subjects: "")), new Call("Search", Q("xx", scope: 0, subjects: "bob")),
                new Call("Search", Q("xx", scope: 1, subjects: "")), new Call("Search", Q("xx", scope: 3, subjects: "bob")),
            }),
            new Scenario("search_cancelled", new[] { new Rule(1, Hex(LoginOk)) }, Calls: new[] { new Call("Search", Q("never ends", timeout: 5000, cancelAfter: 300)) }),
            new Scenario("search_firewalled_peer", new[]
            {
                new Rule(1, Hex(LoginOk)),
                new Rule(26, Hex(Raw4(18, S("bob"), S("P"), Localhost, I(PeerPortValue), I(77), new byte[] { 0 }))),
            }, ListenPort: ClientListenPort, PeerOnConnect: Hexes(Found("bob", 0), Found("bob", 0, files: 1)), Calls: new[] { new Call("Search", Q("behind a firewall")) }),
            new Scenario("search_when_disconnected", new[] { new Rule(1, Hex(LoginBad)) }, Calls: new[] { new Call("Search", Q("offline")) }),

            // answering peers (PeerMessageHandler.cs, SearchResponder.cs)
            new Scenario("peer_requests_answered", new[] { new Rule(1, Hex(LoginOk)), new Rule(71, null, Peer: "init:bob:5", PeerSends: Hexes(PeerAsks)) },
                ListenPort: ClientListenPort, Sharing: true, Calls: new[] { C("Delay", 800) }),
            new Scenario("peer_requests_not_sharing", new[] { new Rule(1, Hex(LoginOk)), new Rule(71, null, Peer: "init:bob:5", PeerSends: Hexes(PeerAsks)) },
                ListenPort: ClientListenPort, Calls: new[] { C("Delay", 800) }),
            new Scenario("peer_info_resolver_fails", new[] { new Rule(1, Hex(LoginOk)), new Rule(71, null, Peer: "init:crash:5", PeerSends: Hexes(Raw4(15))) },
                ListenPort: ClientListenPort, Sharing: true, Calls: new[] { C("Delay", 500) }),
            new Scenario("server_search_answered", new[]
            {
                new Rule(1, Hex(LoginOk)),
                new Rule(71, Hexes(Raw4(26, S("bob"), I(41), S("two words")), Raw4(26, S("user"), I(42), S("from myself")), Raw4(26, S("bob"), I(43), S("nothing here")))),
                new Rule(3, Hex(Address("bob", Localhost, PeerPortValue))),
            }, ListenPort: ClientListenPort, Sharing: true, Calls: new[] { C("Delay", 800) }),

            // the distributed network (DistributedConnectionManager.cs, DistributedMessageHandler.cs)
            new Scenario("distributed_parent_and_child", AliceAndLogin(
                    new Rule(71, Hex(NetInfo(("bob", PeerPortValue)))),
                    new Rule(100, null), new Rule(100, null, Peer: "init:carol:9:D", PeerSends: Hex(Dist(0)))),
                ListenPort: ClientListenPort, Sharing: true, GreetOnly: "D",
                PeerOnConnect: Hexes(Dist(4, I(1)), Dist(5, S("root")), DistSearch("zed", 70, "first search")),
                PeerLater: Hexes(DistSearch("alice", 71, "two words"), DistSearch("alice", 71, "two words"), DistSearch("user", 72, "my own search"), Dist(4, I(5))),
                Calls: new[] { C("Delay", 1500) }),
            new Scenario("distributed_branch_root", new[]
                {
                    new Rule(1, Hex(LoginOk)),
                    new Rule(71, Hex(Embedded(DistSearch("alice", 91, "two words")))),
                    new Rule(3, Hex(Address("alice", Localhost, PeerPortValue)), Peer: "init:carol:9:D"),
                },
                ListenPort: ClientListenPort, Sharing: true, Calls: new[] { C("Delay", 800) }),
            new Scenario("distributed_candidates", AliceAndLogin(
                    new Rule(71, Hex(NetInfo(("dead", ClosedPortValue), ("bob", PeerPortValue)))),
                    // the child's request comes a moment later, as after a real server's relay: at once, it races the status check after
                    // the parent is chosen, in C# as in Rust, and a child counted first sends one more status
                    new Rule(100, null), new Rule(100, null, Peer: "via_server:" + Hex(Raw4(18, S("carol"), S("D"), Localhost, I(PeerPortValue), I(66), new byte[] { 0 })))),
                ListenPort: ClientListenPort, GreetOnly: "D", DistributedConnectTimeout: 1000,
                PeerOnConnect: Hexes(Dist(4, I(0)), DistSearch("zed", 70, "first search")),
                // the dead candidate holds the choice for its 1 s timeout; the rest needs slack on a busy machine
                Calls: new[] { C("Delay", 3000) }),

            // ReconfigureOptionsAsync
            new Scenario("reconfigure_port_and_private_rooms", new[] { new Rule(1, Hex(LoginOk)) }, ListenPort: ClientListenPort, Calls: new[]
            {
                new Call("Reconfigure", P(privateRooms: true, port: ClientListenPort + 1)!), C("CanConnect", ClientListenPort + 1), C("CanConnect", ClientListenPort),
                new Call("Reconfigure", P(privateRooms: true)!),
            }),
            new Scenario("reconfigure_port_in_use", new[] { new Rule(1, Hex(LoginOk)) }, ListenPort: ClientListenPort, Calls: new[]
            {
                C("OccupyPort", ClientListenPort + 2), new Call("Reconfigure", P(port: ClientListenPort + 2)!), C("CanConnect", ClientListenPort),
            }),
            new Scenario("reconfigure_listener_off_then_on", new[] { new Rule(1, Hex(LoginOk)) }, ListenPort: ClientListenPort, Calls: new[]
            {
                new Call("Reconfigure", P(listener: false)!), C("CanConnect", ClientListenPort),
                new Call("Reconfigure", P(listener: true)!), C("CanConnect", ClientListenPort),
            }),
            new Scenario("reconfigure_distributed_off", new[] { new Rule(1, Hex(LoginOk)) }, Calls: new[]
            {
                new Call("Reconfigure", P(children: false)!), new Call("Reconfigure", P(distributed: false)!), new Call("Reconfigure", P(distributed: true)!),
            }),
            new Scenario("reconfigure_when_disconnected", new[] { new Rule(1, Hex(LoginBad)) }, Calls: new[] { new Call("Reconfigure", P(privateRooms: true)!) }),

            // downloads (SoulseekClient.DownloadToStreamAsync, the transfer half of PeerConnectionManager.cs)
            new Scenario("download_allowed", BobAt(PeerPortValue), ListenPort: ClientListenPort, TransferData: SongData,
                PeerRules: new[] { Then(40, Allowed(0, 1000)) }, Calls: new[] { new Call("Download", D(Song)) }),
            new Scenario("download_without_size", BobAt(PeerPortValue), ListenPort: ClientListenPort, TransferData: SongData,
                PeerRules: new[] { Then(40, Allowed(0, 1000)) }, Calls: new[] { new Call("Download", D(Song, size: -1)) }),
            new Scenario("download_resumed", BobAt(PeerPortValue), ListenPort: ClientListenPort, TransferData: SongData,
                PeerRules: new[] { Then(40, Allowed(0, 1000)) }, Calls: new[] { new Call("Download", D(Song, offset: 400)) }),
            new Scenario("download_queued_peer_connects", BobAt(PeerPortValue), ListenPort: ClientListenPort, TransferData: SongData, RemoteToken: 555,
                PeerRules: new[] { Then(40, NotAllowed(0, "Queued"), ReadyToSend(555, Song, 1000)), new Rule(41, null, Peer: "transfer:bob:0") },
                Calls: new[] { new Call("Download", D(Song)) }),
            new Scenario("download_queued_via_server", BobAt(PeerPortValue), ListenPort: ClientListenPort, TransferData: SongData, RemoteToken: 555, TransferPierceToken: 88,
                PeerRules: new[]
                {
                    Then(40, NotAllowed(0, "Queued."), ReadyToSend(555, Song, 1000)),
                    new Rule(41, null, Peer: "via_server:" + Hex(Raw4(18, S("bob"), S("F"), Localhost, I(PeerPortValue), I(88), new byte[] { 0 }))),
                },
                Calls: new[] { new Call("Download", D(Song)) }),
            new Scenario("download_rejected_and_mismatched", BobAt(PeerPortValue), ListenPort: ClientListenPort, TransferData: SongData,
                PeerRules: new[] { Then(40, NotAllowed(0, "File not shared.")), Then(40, Allowed(3, 1000)), Then(40, NotAllowed(5, "Queued"), ReadyToSend(556, "other.mp3", 1000), ReadyToSend(557, "third.mp3", 5)) },
                Calls: new[] { new Call("Download", D(Song)), new Call("Download", D("other.mp3", size: 999)), new Call("Download", D("third.mp3", size: 6)) }),
            new Scenario("download_connection_lost", BobAt(PeerPortValue), ListenPort: ClientListenPort, TransferData: SongData, TransferCut: 300,
                PeerRules: new[] { Then(40, Allowed(0, 1000)) }, Calls: new[] { new Call("Download", D(Song)) }),
            new Scenario("download_denied_or_failed_remotely", BobAt(PeerPortValue), ListenPort: ClientListenPort,
                PeerRules: new[]
                {
                    Then(40, NotAllowed(0, "Queued"), Raw4(50, S(Song), S("Banned"))),
                    Then(40, NotAllowed(3, "Queued"), Raw4(46, S("other.mp3"))),
                },
                Calls: new[] { new Call("Download", D(Song)), new Call("Download", D("other.mp3")) }),
            new Scenario("download_place_in_queue_and_cancel", BobAt(PeerPortValue), ListenPort: ClientListenPort,
                PeerRules: new[] { Then(40, NotAllowed(0, "Queued")), Then(51, Raw4(44, S(Song), I(7))) },
                Calls: new[]
                {
                    new Call("DownloadInBackground", D(Song, cancelAfter: 1500)), C("Delay", 300),
                    C("GetDownloadPlaceInQueue", "bob", Song), C("GetDownloadPlaceInQueue", "bob", "not downloading.mp3"),
                    new Call("Download", D(Song)), new Call("AwaitDownload", new object[] { Song }),
                }),
            new Scenario("download_bad_arguments", BobAt(PeerPortValue), Calls: new[]
            {
                new Call("Download", D(" ")), new Call("Download", D(Song, user: "\t")), new Call("Download", D(Song, size: -2)),
                new Call("Download", D(Song, offset: -1)), new Call("Download", D(Song, size: -1, offset: 5)),
                C("GetDownloadPlaceInQueue", " ", Song), C("GetDownloadPlaceInQueue", "bob", ""),
            }),
            // uploads (SoulseekClient.UploadFromStreamAsync)
            new Scenario("upload_sent", BobAt(PeerPortValue), ListenPort: ClientListenPort, ReceiveOffset: 0,
                PeerRules: new[] { Then(40, Raw4(41, I(0), new byte[] { 1 })) }, Calls: new[] { new Call("Upload", U()) }),
            new Scenario("upload_resumed", BobAt(PeerPortValue), ListenPort: ClientListenPort, ReceiveOffset: 400,
                PeerRules: new[] { Then(40, Raw4(41, I(0), new byte[] { 1 })) }, Calls: new[] { new Call("Upload", U()) }),
            new Scenario("upload_peer_lingers", BobAt(PeerPortValue), ListenPort: ClientListenPort, ReceiveOffset: 0, ReceiveLinger: true,
                PeerRules: new[] { Then(40, Raw4(41, I(0), new byte[] { 1 })) }, Calls: new[] { new Call("Upload", U(linger: 300)) }),
            new Scenario("upload_offset_too_large", BobAt(PeerPortValue), ListenPort: ClientListenPort, ReceiveOffset: 2000,
                PeerRules: new[] { Then(40, Raw4(41, I(0), new byte[] { 1 })) }, Calls: new[] { new Call("Upload", U()) }),
            new Scenario("upload_rejected", BobAt(PeerPortValue), ListenPort: ClientListenPort,
                PeerRules: new[] { Then(40, NotAllowed(0, "Cancelled")) }, Calls: new[] { new Call("Upload", U()) }),
            new Scenario("upload_cancelled_in_queue", BobAt(PeerPortValue), ListenPort: ClientListenPort,
                Calls: new[] { new Call("Upload", U(cancelAfter: 300, slotWait: 5000)) }),
            new Scenario("upload_slot_fails", BobAt(PeerPortValue), ListenPort: ClientListenPort, Calls: new[] { new Call("Upload", U(slotFails: true)) }),
            new Scenario("upload_bad_arguments", BobAt(PeerPortValue), Calls: new[]
            {
                new Call("Upload", U(user: " ")), new Call("Upload", U(file: "")), new Call("Upload", U(size: -1)),
            }),
            new Scenario("upload_when_disconnected", new[] { new Rule(1, Hex(LoginBad)) }, Calls: new[] { new Call("Upload", U()) }),
            new Scenario("download_when_disconnected", new[] { new Rule(1, Hex(LoginBad)) }, Calls: new[] { new Call("Download", D(Song)), C("GetDownloadPlaceInQueue", "bob", Song) }),
        };
        System.IO.Directory.CreateDirectory(outDir);
        // MB_SCENARIOS=a,b,c records only those (the Rust client replays what it supports so far)
        var only = Environment.GetEnvironmentVariable("MB_SCENARIOS")?.Split(',');
        foreach (var s in scenarios.Where(s => only == null || only.Contains(s.Name)))
        {
            var transcript = Run(s).GetAwaiter().GetResult();
            IOFile.WriteAllText(Path.Combine(outDir, s.Name + ".json"), JsonSerializer.Serialize(transcript, new JsonSerializerOptions { WriteIndented = true }));
        }
    }

    static async Task<Dictionary<string, object?>> Run(Scenario s)
    {
        var log = new ConcurrentQueue<Dictionary<string, object?>>();
        void Add(Dictionary<string, object?> e) => log.Enqueue(e);

        var listener = new TcpListener(IPAddress.Loopback, 0);
        listener.Start();
        int port = ((IPEndPoint)listener.LocalEndpoint).Port;
        var peerListener = new TcpListener(IPAddress.Loopback, 0);
        peerListener.Start();
        var closed = new TcpListener(IPAddress.Loopback, 0);
        closed.Start();
        using var stop = new CancellationTokenSource();
        var w = new World
        {
            ListenPort = s.ListenPort ?? 0,
            PeerPort = ((IPEndPoint)peerListener.LocalEndpoint).Port,
            ClosedPort = ((IPEndPoint)closed.LocalEndpoint).Port,
            Add = Add,
            Stop = stop.Token,
            PeerRules = s.PeerRules ?? Array.Empty<Rule>(),
            PeerOnConnect = s.PeerOnConnect,
            GreetOnly = s.GreetOnly,
            PeerLater = s.PeerLater,
            TransferData = Convert.FromHexString(s.TransferData ?? ""),
            TransferCut = s.TransferCut,
            RemoteToken = s.RemoteToken,
            TransferPierceToken = s.TransferPierceToken,
            ReceiveOffset = s.ReceiveOffset,
            ReceiveLinger = s.ReceiveLinger,
        };
        Background.Clear();
        Occupied.ForEach(l => l.Stop());
        Occupied.Clear();
        CurrentLog = Add;
        closed.Stop();
        var server = Task.Run(async () =>
        {
            var tcp = await listener.AcceptTcpClientAsync(stop.Token);
            w.ServerStream = tcp.GetStream();
            await Talk(tcp, "server", s.Rules, w, expectInit: false);
        });
        var peers = Task.Run(() => PeerListen(peerListener, w));

        var options = new SoulseekClientOptions(
            enableListener: s.ListenPort.HasValue,
            listenIPAddress: IPAddress.Loopback, // loopback only, so recording needs no firewall permission
            listenPort: s.ListenPort ?? 50000,
            peerConnectionOptions: new ConnectionOptions(connectTimeout: s.PeerConnectTimeout, inactivityTimeout: s.PeerInactivityTimeout),
            distributedConnectionOptions: new ConnectionOptions(connectTimeout: s.DistributedConnectTimeout),
            messageTimeout: s.MessageTimeout,
            autoAcknowledgePrivateMessages: s.AutoAcknowledge,
            autoAcknowledgePrivilegeNotifications: s.AutoAcknowledge,
            minimumDiagnosticLevel: Soulseek.Diagnostics.DiagnosticLevel.None,
            userInfoResolver: s.Sharing ? ShareUserInfo : null,
            browseResponseResolver: s.Sharing ? ShareBrowse : null,
            searchResponseResolver: s.Sharing ? ShareSearch : null,
            directoryContentsResolver: s.Sharing ? ShareDirectory : null,
            enqueueDownload: s.Sharing ? ShareEnqueue : null,
            placeInQueueResolver: s.Sharing ? SharePlace : null);
        using var client = MakeClient(options);
        client.StateChanged += (_, e) => Add(Event("StateChanged", (int)e.PreviousState, (int)e.State, e.Message, e.Exception?.GetType().Name));
        client.Connected += (_, _) => Add(Event("Connected"));
        client.LoggedIn += (_, _) => Add(Event("LoggedIn"));
        client.Disconnected += (_, e) => Add(Event("Disconnected", e.Message, e.Exception?.GetType().Name));

        // events with one argument are written as its public properties (Wave2.Dump)
        void Args(string name, object? e) => Add(Event(name, Wave2.Dump(e)));
        client.ServerInfoReceived += (_, e) => Args("ServerInfoReceived", e);
        client.PrivateRoomMembershipAdded += (_, e) => Args("PrivateRoomMembershipAdded", e);
        client.PrivateRoomMembershipRemoved += (_, e) => Args("PrivateRoomMembershipRemoved", e);
        client.PrivateRoomModerationAdded += (_, e) => Args("PrivateRoomModerationAdded", e);
        client.PrivateRoomModerationRemoved += (_, e) => Args("PrivateRoomModerationRemoved", e);
        client.PrivateRoomModeratedUserListReceived += (_, e) => Args("PrivateRoomModeratedUserListReceived", e);
        client.PrivateRoomUserListReceived += (_, e) => Args("PrivateRoomUserListReceived", e);
        client.OperatorInPrivateRoomAddedRemoved += (_, e) => Args("OperatorInPrivateRoomAddedRemoved", e);
        client.ExcludedSearchPhrasesReceived += (_, e) => Args("ExcludedSearchPhrasesReceived", e);
        client.GlobalMessageReceived += (_, e) => Args("GlobalMessageReceived", e);
        client.RoomListReceived += (_, e) => Args("RoomListReceived", e);
        client.PrivilegedUserListReceived += (_, e) => Args("PrivilegedUserListReceived", e);
        client.PrivilegeNotificationReceived += (_, e) => Args("PrivilegeNotificationReceived", e);
        client.UserStatusChanged += (_, e) => Args("UserStatusChanged", e);
        client.UserStatisticsChanged += (_, e) => Args("UserStatisticsChanged", e);
        client.PrivateMessageReceived += (_, e) => Args("PrivateMessageReceived", e);
        client.RoomJoined += (_, e) => Args("RoomJoined", e);
        client.RoomLeft += (_, e) => Args("RoomLeft", e);
        client.RoomMessageReceived += (_, e) => Args("RoomMessageReceived", e);
        client.PublicChatMessageReceived += (_, e) => Args("PublicChatMessageReceived", e);
        client.RoomTickerListReceived += (_, e) => Args("RoomTickerListReceived", e);
        client.RoomTickerAdded += (_, e) => Args("RoomTickerAdded", e);
        client.RoomTickerRemoved += (_, e) => Args("RoomTickerRemoved", e);
        client.UserCannotConnect += (_, e) => Args("UserCannotConnect", e);
        client.DistributedNetworkReset += (_, _) => Add(Event("DistributedNetworkReset"));
        client.KickedFromServer += (_, _) => Add(Event("KickedFromServer"));
        client.TransferStateChanged += (_, e) => Add(Event("TransferStateChanged", (int)e.PreviousState, TransferJson(e.Transfer)));

        object? result;
        try
        {
            await client.ConnectAsync("127.0.0.1", port, s.Username, s.Password);
            result = "ok";
        }
        catch (Exception e)
        {
            result = new Dictionary<string, object?> { ["error"] = e.GetType().Name, ["message"] = e.Message };
        }

        var calls = new List<Dictionary<string, object?>>();
        foreach (var call in s.Calls ?? Array.Empty<Call>())
        {
            object? outcome;
            try
            {
                outcome = new Dictionary<string, object?> { ["ok"] = await Invoke(client, call) };
            }
            catch (Exception e)
            {
                outcome = new Dictionary<string, object?> { ["error"] = e.GetType().Name, ["message"] = w.Mark(e.Message) };
            }
            calls.Add(new() { ["method"] = call.Method, ["args"] = call.Args, ["result"] = outcome });
        }

        await Task.Delay(400); // let the configuration messages and any server reaction arrive
        if (s.DisconnectAtEnd)
        {
            client.Disconnect("test done");
        }
        await Task.Delay(200);
        stop.Cancel();
        listener.Stop();
        peerListener.Stop();
        foreach (var t in w.Tasks.Append(server).Append(peers))
        {
            try { await t; } catch { /* stopped */ }
        }

        return new Dictionary<string, object?>
        {
            ["scenario"] = s.Name,
            ["username"] = s.Username,
            ["password"] = s.Password,
            ["message_timeout"] = s.MessageTimeout,
            ["disconnect_at_end"] = s.DisconnectAtEnd,
            ["auto_acknowledge"] = s.AutoAcknowledge,
            ["listen_port"] = s.ListenPort,
            ["peer_connect_timeout"] = s.PeerConnectTimeout,
            ["peer_inactivity_timeout"] = s.PeerInactivityTimeout,
            ["rules"] = s.Rules.Select(RuleJson).ToList(),
            ["peer_rules"] = (s.PeerRules ?? Array.Empty<Rule>()).Select(RuleJson).ToList(),
            ["peer_on_connect"] = s.PeerOnConnect,
            ["greet_only"] = s.GreetOnly,
            ["peer_later"] = s.PeerLater,
            ["distributed_connect_timeout"] = s.DistributedConnectTimeout,
            ["transfer_data"] = s.TransferData,
            ["transfer_cut"] = s.TransferCut,
            ["remote_token"] = s.RemoteToken,
            ["transfer_pierce_token"] = s.TransferPierceToken,
            ["sharing"] = s.Sharing,
            ["receive_offset"] = s.ReceiveOffset,
            ["receive_linger"] = s.ReceiveLinger,
            ["result"] = result,
            ["calls"] = calls,
            ["log"] = log.ToList(),
        };
    }

    static Dictionary<string, object?> Event(string name, params object?[] args) => new() { ["event"] = name, ["args"] = args };

    static Dictionary<string, object?> RuleJson(Rule r) => new() { ["code"] = r.Code, ["reply"] = r.Reply, ["close"] = r.Close, ["peer"] = r.Peer, ["peer_sends"] = r.PeerSends };

    /// <summary>The fake server, its fake peers, and the ports a run picked.</summary>
    sealed class World
    {
        public int ListenPort;
        public int PeerPort;
        public int ClosedPort;
        public Action<Dictionary<string, object?>> Add = null!;
        public CancellationToken Stop;
        public Rule[] PeerRules = Array.Empty<Rule>();

        /// <summary>What the fake peer sends on a connection the client opened, once the client's first message is in.</summary>
        public string? PeerOnConnect;

        /// <summary>
        /// Greet only connections the client opens with a PeerInit of this type (null: every one), and send
        /// <c>PeerLater</c> on them some time after the greeting, as a parent sends searches as they come.
        /// </summary>
        public string? GreetOnly;
        public string? PeerLater;
        public int PeerIn;
        public int PeerOut;
        public ConcurrentBag<Task> Tasks = new();

        /// <summary>The file a fake peer sends on a transfer connection, and how many bytes before it hangs up (-1: all).</summary>
        public byte[] TransferData = Array.Empty<byte>();
        public int TransferCut = -1;

        /// <summary>The token an uploading fake peer names its transfer connection with.</summary>
        public int RemoteToken;

        /// <summary>A PierceFirewall with this token opens a transfer connection, not a message one.</summary>
        public int TransferPierceToken = -1;

        /// <summary>
        /// For uploads, the fake peer receives on a transfer connection: it asks from this offset (-1: it sends instead), reads
        /// the rest of a <c>ReceiveSize</c>-byte file, then hangs up, unless it lingers until the client does.
        /// </summary>
        public long ReceiveOffset = -1;
        public long ReceiveSize = 1000;
        public bool ReceiveLinger;

        /// <summary>The server connection, for a peer rule that makes the server speak.</summary>
        public NetworkStream? ServerStream;

        /// <summary>Puts this run's ports where a rule's reply has a port marker.</summary>
        public string Fill(string hex) => hex.Replace(PeerPortMarker, Hex(I(PeerPort))).Replace(ClosedPortMarker, Hex(I(ClosedPort)));

        /// <summary>Writes this run's ports as markers, so a message stays the same between runs.</summary>
        public string Mark(string text) => text.Replace(PeerPort.ToString(), "{peer}").Replace(ClosedPort.ToString(), "{closed}");
    }

    // port values that stand for the fake peer's port and for a port nothing listens on
    const int PeerPortValue = 0x7EEEEEEE;
    const int ClosedPortValue = 0x7DDDDDDD;
    static readonly string PeerPortMarker = Hex(I(PeerPortValue));
    static readonly string ClosedPortMarker = Hex(I(ClosedPortValue));

    /// <summary>
    /// A fake peer waits this long before it acts, as a real one is never faster: a search response must not arrive before the
    /// client has marked the search in progress, which neither client guarantees.
    /// </summary>
    const int PeerDelay = 100;

    static byte[] Frame(byte[] body) => BitConverter.GetBytes(body.Length).Concat(body).ToArray();

    /// <summary>Reads framed messages on one connection and answers by <paramref name="rules"/>.</summary>
    static async Task Talk(TcpClient tcp, string conn, Rule[] rules, World w, bool expectInit)
    {
        using var owned = tcp;
        var stream = tcp.GetStream();
        var header = new byte[4];
        var used = new Dictionary<int, int>();
        bool init = expectInit;
        while (!w.Stop.IsCancellationRequested)
        {
            if (!await ReadExactly(stream, header, w.Stop))
            {
                w.Add(new() { ["conn"] = conn, ["closed_by"] = "client" });
                return;
            }
            int len = BitConverter.ToInt32(header);
            var body = new byte[len];
            if (!await ReadExactly(stream, body, w.Stop))
            {
                return;
            }
            w.Add(new() { ["conn"] = conn, ["dir"] = "c2s", ["hex"] = Hex(header.Concat(body).ToArray()) });
            if (init && body.Length > 0 && (TransferInit(body) || (body[0] == 0 && body.Length >= 5 && BitConverter.ToInt32(body, 1) == w.TransferPierceToken)))
            {
                // a transfer connection: raw bytes from here on
                if (w.ReceiveOffset >= 0)
                {
                    await ReceiveFile(stream, conn, w);
                }
                else
                {
                    await ServeFile(stream, conn, w, sendToken: body[0] == 0, readToken: body[0] == 1);
                }
                return;
            }
            if (init)
            {
                init = false; // the PeerInit or PierceFirewall the client opens a connection to a peer with
                if (w.PeerOnConnect != null && (w.GreetOnly == null || InitType(body) == w.GreetOnly))
                {
                    await Task.Delay(PeerDelay, w.Stop);
                    var greeting = Convert.FromHexString(w.PeerOnConnect);
                    w.Add(new() { ["conn"] = conn, ["dir"] = "s2c", ["hex"] = Hex(greeting) });
                    await stream.WriteAsync(greeting, w.Stop);
                    if (w.PeerLater != null)
                    {
                        var later = Convert.FromHexString(w.PeerLater);
                        w.Tasks.Add(Task.Run(async () =>
                        {
                            await Task.Delay(LaterDelay, w.Stop);
                            w.Add(new() { ["conn"] = conn, ["dir"] = "s2c", ["hex"] = Hex(later) });
                            await stream.WriteAsync(later, w.Stop);
                        }));
                    }
                }
                continue;
            }
            if (body.Length < 4)
            {
                continue;
            }
            int code = BitConverter.ToInt32(body, 0);
            // rules with the same code answer in turn; the last one keeps answering
            var matching = rules.Where(r => r.Code == code).ToList();
            if (matching.Count == 0)
            {
                continue;
            }
            used.TryGetValue(code, out int turn);
            used[code] = turn + 1;
            var rule = matching[Math.Min(turn, matching.Count - 1)];
            if (rule.Reply != null)
            {
                var reply = Convert.FromHexString(w.Fill(rule.Reply));
                w.Add(new() { ["conn"] = conn, ["dir"] = "s2c", ["hex"] = Hex(reply) });
                await stream.WriteAsync(reply, w.Stop);
            }
            if (rule.Close) // after the reply, if there is one
            {
                if (rule.Reply != null)
                {
                    // a reply cut short by a dying connection: C# watches for the close only once the reply has started
                    await Task.Delay(PeerDelay, w.Stop);
                }
                w.Add(new() { ["conn"] = conn, ["closed_by"] = "server" });
                tcp.Close();
                return;
            }
            if (rule.Peer != null)
            {
                w.Tasks.Add(PeerConnects(rule.Peer, rule.PeerSends, body, w));
            }
        }
    }

    /// <summary>
    /// A fake peer connects to the client's listener: <c>pierce</c> answers the ConnectToPeer just received with
    /// its token; <c>init:name:token</c> opens an unsolicited message connection.
    /// </summary>
    static async Task PeerConnects(string action, string? sends, byte[] body, World w)
    {
        await Task.Delay(PeerDelay, w.Stop);
        var parts = action.Split(':');
        if (parts[0] == "via_server")
        {
            // the server relays a message, as when a peer asks the server to have us connect to it
            var relayed = Convert.FromHexString(w.Fill(parts[1]));
            w.Add(new() { ["conn"] = "server", ["dir"] = "s2c", ["hex"] = Hex(relayed) });
            await w.ServerStream!.WriteAsync(relayed, w.Stop);
            return;
        }
        var opening = parts[0] switch
        {
            "pierce" => Frame(new byte[] { 0 }.Concat(body.Skip(4).Take(4)).ToArray()),
            "init" => Frame(new byte[] { 1 }.Concat(S(parts[1])).Concat(S(parts.Length > 3 ? parts[3] : "P")).Concat(I(int.Parse(parts[2]))).ToArray()),
            "transfer" => Frame(new byte[] { 1 }.Concat(S(parts[1])).Concat(S("F")).Concat(I(int.Parse(parts[2]))).ToArray()).Concat(I(w.RemoteToken)).ToArray(),
            _ => throw new NotSupportedException(action),
        };
        var tcp = new TcpClient();
        await tcp.ConnectAsync(IPAddress.Loopback, w.ListenPort, w.Stop);
        var conn = $"peer_out:{Interlocked.Increment(ref w.PeerOut) - 1}";
        var first = opening.Concat(sends == null ? Array.Empty<byte>() : Convert.FromHexString(sends)).ToArray();
        w.Add(new() { ["conn"] = conn, ["dir"] = "s2c", ["hex"] = Hex(first) });
        await tcp.GetStream().WriteAsync(first, w.Stop);
        if (parts[0] == "transfer")
        {
            using var owned = tcp;
            await ServeFile(tcp.GetStream(), conn, w, sendToken: false, readToken: false);
            return;
        }
        await Talk(tcp, conn, w.PeerRules, w, expectInit: false);
    }

    /// <summary>
    /// The downloading side of a transfer connection the client opened to upload: the client's 4-byte token, then the 8-byte
    /// offset to send from, then the file.
    /// </summary>
    static async Task ReceiveFile(NetworkStream stream, string conn, World w)
    {
        var token = new byte[4];
        if (!await ReadExactly(stream, token, w.Stop))
        {
            return;
        }
        w.Add(new() { ["conn"] = conn, ["dir"] = "c2s", ["hex"] = Hex(token) });
        await Task.Delay(PeerDelay, w.Stop);
        var offset = L(w.ReceiveOffset);
        w.Add(new() { ["conn"] = conn, ["dir"] = "s2c", ["hex"] = Hex(offset) });
        await stream.WriteAsync(offset, w.Stop);
        var file = new byte[Math.Max(0, w.ReceiveSize - w.ReceiveOffset)];
        if (!await ReadExactly(stream, file, w.Stop))
        {
            w.Add(new() { ["conn"] = conn, ["closed_by"] = "client" });
            return;
        }
        w.Add(new() { ["conn"] = conn, ["dir"] = "c2s", ["hex"] = Hex(file) });
        if (!w.ReceiveLinger)
        {
            w.Add(new() { ["conn"] = conn, ["closed_by"] = "server" });
            return; // a downloader hangs up once it has the file
        }
        var rest = new byte[1];
        try
        {
            while (await stream.ReadAsync(rest, w.Stop) > 0)
            {
            }
        }
        catch (Exception)
        {
            // stopped
        }
        w.Add(new() { ["conn"] = conn, ["closed_by"] = "client" });
    }

    /// <summary>The connection type of a PeerInit, or null.</summary>
    static string? InitType(byte[] body)
    {
        if (body.Length < 9 || body[0] != 1)
        {
            return null;
        }
        int typeAt = 5 + BitConverter.ToInt32(body, 1);
        return body.Length >= typeAt + 5 ? Encoding.UTF8.GetString(body, typeAt + 4, BitConverter.ToInt32(body, typeAt)) : null;
    }

    /// <summary>How long after its greeting a fake parent sends <c>PeerLater</c>.</summary>
    const int LaterDelay = 600;

    /// <summary>A PeerInit of type F.</summary>
    static bool TransferInit(byte[] body)
    {
        if (body[0] != 1 || body.Length < 9)
        {
            return false;
        }
        int nameLength = BitConverter.ToInt32(body, 1);
        int typeAt = 5 + nameLength;
        return body.Length >= typeAt + 5 && BitConverter.ToInt32(body, typeAt) == 1 && body[typeAt + 4] == (byte)'F';
    }

    /// <summary>
    /// The uploading side of a transfer connection: the remote token if this side names the transfer, then the 8-byte offset
    /// the client asks from (after its own 4-byte token, if it opened the connection), then the file from there.
    /// </summary>
    static async Task ServeFile(NetworkStream stream, string conn, World w, bool sendToken, bool readToken)
    {
        if (sendToken)
        {
            await Task.Delay(PeerDelay, w.Stop);
            var token = I(w.RemoteToken);
            w.Add(new() { ["conn"] = conn, ["dir"] = "s2c", ["hex"] = Hex(token) });
            await stream.WriteAsync(token, w.Stop);
        }
        var asked = new byte[readToken ? 12 : 8];
        if (!await ReadExactly(stream, asked, w.Stop))
        {
            w.Add(new() { ["conn"] = conn, ["closed_by"] = "client" });
            return;
        }
        w.Add(new() { ["conn"] = conn, ["dir"] = "c2s", ["hex"] = Hex(asked) });
        long offset = BitConverter.ToInt64(asked, asked.Length - 8);
        var data = w.TransferData.Skip((int)Math.Min(offset, w.TransferData.Length)).ToArray();
        if (w.TransferCut >= 0)
        {
            data = data.Take(w.TransferCut).ToArray();
        }
        await stream.WriteAsync(data, w.Stop);
        if (w.TransferCut >= 0)
        {
            await Task.Delay(PeerDelay, w.Stop);
            w.Add(new() { ["conn"] = conn, ["closed_by"] = "server" });
            return;
        }
        var rest = new byte[1];
        try
        {
            while (await stream.ReadAsync(rest, w.Stop) > 0)
            {
            }
        }
        catch (Exception)
        {
            // stopped
        }
        w.Add(new() { ["conn"] = conn, ["closed_by"] = "client" });
    }

    /// <summary>The fake peer's own listener, which the client connects to directly.</summary>
    static async Task PeerListen(TcpListener listener, World w)
    {
        while (!w.Stop.IsCancellationRequested)
        {
            var tcp = await listener.AcceptTcpClientAsync(w.Stop);
            var conn = $"peer_in:{Interlocked.Increment(ref w.PeerIn) - 1}";
            w.Tasks.Add(Talk(tcp, conn, w.PeerRules, w, expectInit: true));
        }
    }

    static async Task<bool> ReadExactly(NetworkStream stream, byte[] buffer, CancellationToken stop)
    {
        int read = 0;
        while (read < buffer.Length)
        {
            int n;
            try
            {
                n = await stream.ReadAsync(buffer.AsMemory(read), stop);
            }
            catch (Exception)
            {
                return false;
            }
            if (n == 0)
            {
                return false;
            }
            read += n;
        }
        return true;
    }
}
