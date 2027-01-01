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
#if RUST_CLIENT
#nullable disable
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using MessagePack;
using MessagePack.Resolvers;
using Soulseek;
using Soulseek.Diagnostics;

namespace Common.Native
{
    /// <summary>
    /// ISoulseekClient over rust/musicbay-core (ADR-019, ADR-034). Compiled only with -p:UseRustClient=true
    /// (ADR-024). Calls go out by id and come back as replies; events come in order on the Rust thread that
    /// raised them. Members not ported yet throw NotSupportedException (RustSoulseekClient.Stubs.cs).
    /// </summary>
    public sealed partial class RustSoulseekClient : ISoulseekClient
    {
        private const string Lib = "musicbay_core";
        private const string DefaultAddress = "server.slsknet.org";
        private const int DefaultPort = 2271;

        [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
        private delegate void NoteCallback(UIntPtr context, IntPtr data, UIntPtr len);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern ulong mb_client_new(int minorVersion, byte[] options, UIntPtr optionsLen, NoteCallback callback, UIntPtr context);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern int mb_client_call(ulong handle, ulong id, byte[] request, UIntPtr requestLen);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern void mb_client_free(ulong handle);

        private static readonly MessagePackSerializerOptions Contractless = ContractlessStandardResolver.Options;

        // kept in a static so the delegate outlives every client
        private static readonly NoteCallback Callback = OnNote;
        private static readonly ConcurrentDictionary<ulong, RustSoulseekClient> Instances = new();
        private static long nextInstance;

        private readonly ulong instance;
        private readonly ulong handle;
        private readonly ConcurrentDictionary<ulong, TaskCompletionSource<object>> pending = new();
        private long nextId;
        private string connectingUsername;
        private bool disposed;

        /// <param name="keepalive">The server connection's TCP keepalive, as the app's ConfigureTcpKeepAlive sets
        /// it: idle and interval seconds, retries, and TCP_USER_TIMEOUT milliseconds (Linux and Android).</param>
        public RustSoulseekClient(int minorVersion, SoulseekClientOptions options = null, (ulong Idle, ulong Interval, uint Retries, ulong? UserTimeout)? keepalive = null)
        {
            Options = options ?? new SoulseekClientOptions();
            MinorVersion = minorVersion;
            instance = (ulong)Interlocked.Increment(ref nextInstance);
            Instances[instance] = this;
            byte[] o = MessagePackSerializer.Serialize(OptionsFor(Options, keepalive), Contractless);
            handle = mb_client_new(minorVersion, o, (UIntPtr)o.Length, Callback, (UIntPtr)instance);
            if (handle == 0)
            {
                Instances.TryRemove(instance, out _);
                throw new InvalidOperationException("musicbay_core: mb_client_new refused the options");
            }
        }

        public event EventHandler<DiagnosticEventArgs> DiagnosticGenerated;

        public int MajorVersion => 170;

        public int MinorVersion { get; }

        public SoulseekClientOptions Options { get; }

        public SoulseekClientStates State { get; private set; } = SoulseekClientStates.Disconnected;

        public string Username { get; private set; }

        public ServerInfo ServerInfo { get; private set; } = new ServerInfo();

        public string Address { get; private set; }

        public int? Port { get; private set; }

        public Task ConnectAsync(string username, string password, CancellationToken? cancellationToken = null) =>
            ConnectAsync(DefaultAddress, DefaultPort, username, password, cancellationToken);

        public Task ConnectAsync(string address, int port, string username, string password, CancellationToken? cancellationToken = null)
        {
            // shortcut: no cancellation of a connect yet; it ends by the connect and message timeouts, add it with the other cancellable calls
            connectingUsername = username;
            Address = address;
            Port = port;
            return Call("connect", address, port, username, password);
        }

        public void Disconnect(string message = null, Exception exception = null) =>
            Call("disconnect", message, exception?.GetType().Name);

        // the server requests (rust client/requests.rs)
        // shortcut: their cancellation tokens are ignored, as Soulseek.NET's only stop waiting; add them with the other cancellable calls
        public async Task<UserData> WatchUserAsync(string username, CancellationToken? cancellationToken = null) =>
            ToUserData(await Call("watch_user", username).ConfigureAwait(false));

        public async Task<UserStatistics> GetUserStatisticsAsync(string username, CancellationToken? cancellationToken = null) =>
            ToUserStatistics(await Call("get_user_statistics", username).ConfigureAwait(false));

        public Task SetStatusAsync(UserPresence status, CancellationToken? cancellationToken = null) => Call("set_status", (int)status);

        public Task SetSharedCountsAsync(int directories, int files, CancellationToken? cancellationToken = null) =>
            Call("set_shared_counts", directories, files);

        public Task SetRoomTickerAsync(string roomName, string message, CancellationToken? cancellationToken = null) =>
            Call("set_room_ticker", roomName, message);

        public Task SendUploadSpeedAsync(int speed, CancellationToken? cancellationToken = null) => Call("send_upload_speed", speed);

        public Task SendRoomMessageAsync(string roomName, string message, CancellationToken? cancellationToken = null) =>
            Call("send_room_message", roomName, message);

        public Task SendPrivateMessageAsync(string username, string message, CancellationToken? cancellationToken = null) =>
            Call("send_private_message", username, message);

        public Task AddPrivateRoomMemberAsync(string roomName, string username, CancellationToken? cancellationToken = null) =>
            Call("add_private_room_member", roomName, username);

        public Task RemovePrivateRoomMemberAsync(string roomName, string username, CancellationToken? cancellationToken = null) =>
            Call("remove_private_room_member", roomName, username);

        public Task AddPrivateRoomModeratorAsync(string roomName, string username, CancellationToken? cancellationToken = null) =>
            Call("add_private_room_moderator", roomName, username);

        public Task RemovePrivateRoomModeratorAsync(string roomName, string username, CancellationToken? cancellationToken = null) =>
            Call("remove_private_room_moderator", roomName, username);

        public Task LeaveRoomAsync(string roomName, CancellationToken? cancellationToken = null) => Call("leave_room", roomName);

        public async Task<RoomData> JoinRoomAsync(string roomName, bool isPrivate = false, CancellationToken? cancellationToken = null) =>
            ToRoomData(await Call("join_room", roomName, isPrivate).ConfigureAwait(false));

        public Task GrantUserPrivilegesAsync(string username, int days, CancellationToken? cancellationToken = null) =>
            Call("grant_user_privileges", username, days);

        public async Task<RoomList> GetRoomListAsync(CancellationToken? cancellationToken = null) =>
            ToRoomList(await Call("get_room_list").ConfigureAwait(false));

        public async Task<int> GetPrivilegesAsync(CancellationToken? cancellationToken = null) =>
            Convert.ToInt32(await Call("get_privileges").ConfigureAwait(false));

        public Task DropPrivateRoomOwnershipAsync(string roomName, CancellationToken? cancellationToken = null) =>
            Call("drop_private_room_ownership", roomName);

        public Task DropPrivateRoomMembershipAsync(string roomName, CancellationToken? cancellationToken = null) =>
            Call("drop_private_room_membership", roomName);

        public Task ChangePasswordAsync(string password, CancellationToken? cancellationToken = null) => Call("change_password", password);

        public Task AcknowledgePrivateMessageAsync(int privateMessageId, CancellationToken? cancellationToken = null) =>
            Call("acknowledge_private_message", privateMessageId);

        public void Dispose()
        {
            if (!disposed)
            {
                disposed = true;
                mb_client_free(handle);
                Instances.TryRemove(instance, out _);
            }
        }

        private static Dictionary<string, object> OptionsFor(SoulseekClientOptions o, (ulong Idle, ulong Interval, uint Retries, ulong? UserTimeout)? keepalive)
        {
            static ulong Ms(int value) => value > 0 ? (ulong)value : 0;
            return new Dictionary<string, object>
            {
                ["enable_listener"] = o.EnableListener,
                ["listen_ip"] = o.ListenIPAddress.ToString(),
                ["listen_port"] = o.ListenPort,
                ["message_timeout_ms"] = Ms(o.MessageTimeout),
                ["connect_timeout_ms"] = Ms(o.ServerConnectionOptions.ConnectTimeout),
                ["accept_private_room_invitations"] = o.AcceptPrivateRoomInvitations,
                ["enable_distributed_network"] = o.EnableDistributedNetwork,
                ["accept_distributed_children"] = o.AcceptDistributedChildren,
                ["distributed_child_limit"] = o.DistributedChildLimit,
                ["auto_acknowledge_private_messages"] = o.AutoAcknowledgePrivateMessages,
                ["auto_acknowledge_privilege_notifications"] = o.AutoAcknowledgePrivilegeNotifications,
                ["peer_connect_timeout_ms"] = Ms(o.PeerConnectionOptions.ConnectTimeout),
                ["peer_inactivity_timeout_ms"] = Ms(o.PeerConnectionOptions.InactivityTimeout),
                ["maximum_concurrent_searches"] = o.MaximumConcurrentSearches,
                ["maximum_concurrent_downloads"] = o.MaximumConcurrentDownloads,
                ["maximum_concurrent_uploads"] = o.MaximumConcurrentUploads,
                ["deduplicate_search_requests"] = o.DeduplicateSearchRequests,
                ["distributed_connect_timeout_ms"] = Ms(o.DistributedConnectionOptions.ConnectTimeout),
                ["distributed_inactivity_timeout_ms"] = Ms(o.DistributedConnectionOptions.InactivityTimeout),
                ["starting_token"] = o.StartingToken,
                ["server_keepalive"] = keepalive is { } k ? new object[] { k.Idle, k.Interval, k.Retries, k.UserTimeout } : null,
            };
        }

        /// <summary>Sends <c>{method, args}</c>; the task ends with the reply of the same id.</summary>
        private Task<object> Call(string method, params object[] args) => Send(NextCallId(), method, args);

        private ulong NextCallId() => (ulong)Interlocked.Increment(ref nextId);

        private Task<object> Send(ulong id, string method, object[] args)
        {
            var reply = new TaskCompletionSource<object>(TaskCreationOptions.RunContinuationsAsynchronously);
            pending[id] = reply;
            var call = new Dictionary<string, object> { ["method"] = method };
            if (args.Length > 0)
            {
                // a method without arguments is a unit variant on the Rust side, which takes no args at all
                call["args"] = args;
            }
            byte[] request = MessagePackSerializer.Serialize(call, Contractless);
            if (mb_client_call(handle, id, request, (UIntPtr)request.Length) != 0)
            {
                pending.TryRemove(id, out _);
                reply.SetException(new InvalidOperationException($"musicbay_core: mb_client_call refused {method}"));
            }
            return reply.Task;
        }

        private static void OnNote(UIntPtr context, IntPtr data, UIntPtr len)
        {
            // nothing may throw back into Rust
            try
            {
                var bytes = new byte[(int)len];
                Marshal.Copy(data, bytes, 0, bytes.Length);
                if (Instances.TryGetValue((ulong)context, out var client))
                {
                    client.Handle(MessagePackSerializer.Deserialize<Dictionary<object, object>>(bytes, Contractless));
                }
            }
            catch (Exception)
            {
                // shortcut: a note C# cannot read is dropped; log it through DiagnosticGenerated once diagnostics cross the FFI
            }
        }

        private void Handle(Dictionary<object, object> note)
        {
            switch (note["t"] as string)
            {
                case "reply":
                    if (pending.TryRemove(Convert.ToUInt64(note["id"]), out var reply))
                    {
                        EndCall(Convert.ToUInt64(note["id"]));
                        if (note.TryGetValue("error", out var error) && error is Dictionary<object, object> e)
                        {
                            reply.SetException(MakeException((string)e["kind"], (string)e["message"]));
                        }
                        else
                        {
                            reply.SetResult(note.TryGetValue("ok", out var ok) ? ok : null);
                        }
                    }
                    break;
                case "event":
                    Raise((string)note["event"], note.TryGetValue("args", out var args) ? args : null);
                    break;
                case "ask":
                    OnAsk(Convert.ToUInt64(note["id"]), (string)note["ask"], (object[])note["args"]);
                    break;
                case "callback":
                    OnCallback(Convert.ToUInt64(note["id"]), (string)note["callback"], (object[])note["args"]);
                    break;
            }
        }

        private void Raise(string name, object args)
        {
            var a = args as object[];
            var m = args as Dictionary<object, object>;
            switch (name)
            {
                case "StateChanged":
                    var previous = (SoulseekClientStates)Convert.ToInt32(a[0]);
                    var state = (SoulseekClientStates)Convert.ToInt32(a[1]);
                    // Soulseek.NET sets the username just before it reports being logged in
                    if (state == (SoulseekClientStates.Connected | SoulseekClientStates.LoggedIn))
                    {
                        Username = connectingUsername;
                    }
                    else if (state == SoulseekClientStates.Disconnected)
                    {
                        Username = null;
                    }
                    State = state;
                    StateChanged?.Invoke(this, new SoulseekClientStateChangedEventArgs(previous, state, a[2] as string, MakeException(a[3] as string, a[2] as string)));
                    break;
                case "Connected":
                    Connected?.Invoke(this, EventArgs.Empty);
                    break;
                case "LoggedIn":
                    LoggedIn?.Invoke(this, EventArgs.Empty);
                    break;
                case "Disconnected":
                    Disconnected?.Invoke(this, new SoulseekClientDisconnectedEventArgs(a[0] as string, MakeException(a[1] as string, a[0] as string)));
                    break;
                case "ServerInfoReceived":
                    var i = (Dictionary<object, object>)args;
                    ServerInfo = new ServerInfo(
                        parentMinSpeed: Int(i["ParentMinSpeed"]),
                        parentSpeedRatio: Int(i["ParentSpeedRatio"]),
                        wishlistInterval: Int(i["WishlistInterval"]),
                        isSupporter: i["IsSupporter"] as bool?);
                    ServerInfoReceived?.Invoke(this, ServerInfo);
                    break;
                case "PrivateRoomMembershipAdded":
                    PrivateRoomMembershipAdded?.Invoke(this, (string)args);
                    break;
                case "PrivateRoomMembershipRemoved":
                    PrivateRoomMembershipRemoved?.Invoke(this, (string)args);
                    break;
                case "PrivateRoomModerationAdded":
                    PrivateRoomModerationAdded?.Invoke(this, (string)args);
                    break;
                case "PrivateRoomModerationRemoved":
                    PrivateRoomModerationRemoved?.Invoke(this, (string)args);
                    break;
                case "PrivateRoomModeratedUserListReceived":
                    PrivateRoomModeratedUserListReceived?.Invoke(this, ToRoomInfo(m));
                    break;
                case "PrivateRoomUserListReceived":
                    PrivateRoomUserListReceived?.Invoke(this, ToRoomInfo(m));
                    break;
                case "OperatorInPrivateRoomAddedRemoved":
                    OperatorInPrivateRoomAddedRemoved?.Invoke(this, new OperatorAddedRemovedEventArgs((string)m["RoomName"], (string)m["Username"], (bool)m["Added"]));
                    break;
                case "ExcludedSearchPhrasesReceived":
                    ExcludedSearchPhrasesReceived?.Invoke(this, Strings(args));
                    break;
                case "GlobalMessageReceived":
                    GlobalMessageReceived?.Invoke(this, (string)args);
                    break;
                case "RoomListReceived":
                    RoomListReceived?.Invoke(this, ToRoomList(m));
                    break;
                case "PrivilegedUserListReceived":
                    PrivilegedUserListReceived?.Invoke(this, Strings(args));
                    break;
                case "PrivilegeNotificationReceived":
                    PrivilegeNotificationReceived?.Invoke(this, new PrivilegeNotificationReceivedEventArgs((string)m["Username"], Int(m["Id"])));
                    break;
                case "UserStatusChanged":
                    UserStatusChanged?.Invoke(this, new UserStatus((string)m["Username"], (UserPresence)Convert.ToInt32(m["Presence"]), (bool)m["IsPrivileged"]));
                    break;
                case "UserStatisticsChanged":
                    UserStatisticsChanged?.Invoke(this, ToUserStatistics(m));
                    break;
                case "PrivateMessageReceived":
                    PrivateMessageReceived?.Invoke(this, new PrivateMessageReceivedEventArgs(
                        Convert.ToInt32(m["Id"]),
                        DateTime.Parse((string)m["Timestamp"], CultureInfo.InvariantCulture, DateTimeStyles.RoundtripKind),
                        (string)m["Username"],
                        (string)m["Message"],
                        (bool)m["Replayed"]));
                    break;
                case "RoomJoined":
                    RoomJoined?.Invoke(this, new RoomJoinedEventArgs((string)m["RoomName"], (string)m["Username"], ToUserData(m["UserData"])));
                    break;
                case "RoomLeft":
                    RoomLeft?.Invoke(this, new RoomLeftEventArgs((string)m["RoomName"], (string)m["Username"]));
                    break;
                case "RoomMessageReceived":
                    RoomMessageReceived?.Invoke(this, new RoomMessageReceivedEventArgs((string)m["RoomName"], (string)m["Username"], (string)m["Message"]));
                    break;
                case "PublicChatMessageReceived":
                    PublicChatMessageReceived?.Invoke(this, new PublicChatMessageReceivedEventArgs((string)m["RoomName"], (string)m["Username"], (string)m["Message"]));
                    break;
                case "RoomTickerListReceived":
                    RoomTickerListReceived?.Invoke(this, new RoomTickerListReceivedEventArgs((string)m["RoomName"], ((object[])m["Tickers"]).Select(ToRoomTicker)));
                    break;
                case "RoomTickerAdded":
                    RoomTickerAdded?.Invoke(this, new RoomTickerAddedEventArgs((string)m["RoomName"], ToRoomTicker(m["Ticker"])));
                    break;
                case "RoomTickerRemoved":
                    RoomTickerRemoved?.Invoke(this, new RoomTickerRemovedEventArgs((string)m["RoomName"], (string)m["Username"]));
                    break;
                case "UserCannotConnect":
                    UserCannotConnect?.Invoke(this, new UserCannotConnectEventArgs(Convert.ToInt32(m["Token"]), m["Username"] as string));
                    break;
                case "DistributedNetworkReset":
                    DistributedNetworkReset?.Invoke(this, EventArgs.Empty);
                    break;
                case "KickedFromServer":
                    KickedFromServer?.Invoke(this, EventArgs.Empty);
                    break;
                case "TransferStateChanged":
                case "TransferProgressUpdated":
                    RaiseTransfer(name, a);
                    break;

                    // shortcut: the search, peer and distributed events the app does not use are not raised
            }
        }

        private static int? Int(object value) => value == null ? null : Convert.ToInt32(value);

        // the payloads arrive as maps of the Rust types' PascalCase fields
        private static List<string> Strings(object value) => ((object[])value).Cast<string>().ToList();

        private static RoomInfo ToRoomInfo(object value)
        {
            var m = (Dictionary<object, object>)value;
            var users = Strings(m["Users"]);
            // rooms in a room list carry a count and no users, user lists carry the users
            return users.Count > 0 ? new RoomInfo((string)m["Name"], users) : new RoomInfo((string)m["Name"], Convert.ToInt32(m["UserCount"]));
        }

        private static RoomList ToRoomList(object value)
        {
            var m = (Dictionary<object, object>)value;
            IEnumerable<RoomInfo> Rooms(string key) => ((object[])m[key]).Select(ToRoomInfo);
            return new RoomList(Rooms("Public"), Rooms("Private"), Rooms("Owned"), Strings(m["ModeratedRoomNames"]));
        }

        private static RoomTicker ToRoomTicker(object value)
        {
            var m = (Dictionary<object, object>)value;
            return new RoomTicker((string)m["Username"], (string)m["Message"]);
        }

        private static UserData ToUserData(object value)
        {
            var m = (Dictionary<object, object>)value;
            return new UserData(
                (string)m["Username"],
                (UserPresence)Convert.ToInt32(m["Status"]),
                Convert.ToInt32(m["AverageSpeed"]),
                Convert.ToInt64(m["UploadCount"]),
                Convert.ToInt32(m["FileCount"]),
                Convert.ToInt32(m["DirectoryCount"]),
                m["CountryCode"] as string,
                Int(m["SlotsFree"]));
        }

        private static UserStatistics ToUserStatistics(object value)
        {
            var m = (Dictionary<object, object>)value;
            return new UserStatistics(
                (string)m["Username"],
                Convert.ToInt32(m["AverageSpeed"]),
                Convert.ToInt64(m["UploadCount"]),
                Convert.ToInt32(m["FileCount"]),
                Convert.ToInt32(m["DirectoryCount"]));
        }

        private static RoomData ToRoomData(object value)
        {
            var m = (Dictionary<object, object>)value;
            return new RoomData(
                (string)m["Name"],
                ((object[])m["Users"]).Select(ToUserData),
                (bool)m["IsPrivate"],
                m["Owner"] as string,
                m["Operators"] is object[] operators ? operators.Cast<string>() : null);
        }

        private static NotSupportedException NotPorted([System.Runtime.CompilerServices.CallerMemberName] string member = null) =>
            new($"{member} is not ported to the Rust client yet (rust/HANDOFF.md)");

        /// <summary>An exception of the .NET type the Rust side names, with its message (ADR-034).</summary>
        private static Exception MakeException(string kind, string message)
        {
            if (kind == null)
            {
                return null;
            }
            message ??= string.Empty;
            // argument exceptions carry their parameter in the message, as .NET writes it
            var argument = Regex.Match(message, @"^(.*) \(Parameter '(.*)'\)(\r?\nActual value was (.*)\.)?$", RegexOptions.Singleline);
            switch (kind)
            {
                case "ArgumentException" when argument.Success:
                    return new ArgumentException(argument.Groups[1].Value, argument.Groups[2].Value);
                case "ArgumentNullException" when argument.Success:
                    return new ArgumentNullException(argument.Groups[2].Value, argument.Groups[1].Value);
                case "ArgumentOutOfRangeException" when argument.Success:
                    return argument.Groups[3].Success
                        ? new ArgumentOutOfRangeException(argument.Groups[2].Value, int.Parse(argument.Groups[4].Value), argument.Groups[1].Value)
                        : new ArgumentOutOfRangeException(argument.Groups[2].Value, argument.Groups[1].Value);
                case "TimeoutException":
                    return new TimeoutException(message);
                case "OperationCanceledException":
                    return new OperationCanceledException(message);
                case "InvalidOperationException":
                    return new InvalidOperationException(message);
                case "IOException":
                    return new System.IO.IOException(message);
            }
            var type = typeof(SoulseekClient).Assembly.GetType("Soulseek." + kind);
            if (type == null || !typeof(Exception).IsAssignableFrom(type))
            {
                return new Exception(message);
            }
            // a constructor that takes the message first (TransferSizeMismatchException has no (string) one); a reply
            // whose exception cannot be built must still end its call
            var ctor = type.GetConstructors()
                .Where(c => c.GetParameters() is { Length: > 0 } p && p[0].ParameterType == typeof(string) && p.Skip(1).All(x => x.ParameterType.IsValueType))
                .OrderBy(c => c.GetParameters().Length)
                .FirstOrDefault();
            try
            {
                return ctor == null
                    ? new Exception(message)
                    : (Exception)ctor.Invoke(ctor.GetParameters().Select((p, i) => i == 0 ? message : Activator.CreateInstance(p.ParameterType)).ToArray());
            }
            catch (Exception)
            {
                return new Exception(message);
            }
        }
    }
}
#endif
