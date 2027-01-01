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
using System.IO;
using System.Linq;
using System.Net;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using MessagePack;
using Soulseek;
using Directory = Soulseek.Directory;
using File = Soulseek.File;

namespace Common.Native
{
    using Search = Soulseek.Search;

    /// <summary>
    /// Peers, search and transfers (ADR-034). What the Rust client needs from C# (the app's resolvers, streams,
    /// governors, slot callbacks, search filters) comes as asks, answered with mb_client_answer; the callbacks C# runs
    /// inline come as callback notes. Each call keeps its C# parts in <see cref="calls"/> under its id.
    /// </summary>
    public sealed partial class RustSoulseekClient
    {
        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern int mb_client_answer(ulong handle, ulong id, byte[] answer, UIntPtr answerLen);

        private sealed class CallState
        {
            public TransferOptions Transfer;
            public long StartOffset;
            public Func<Task<Stream>> OutputFactory;
            public Func<long, Task<Stream>> InputFactory;
            public Stream Stream;
            public SearchOptions Search;
            public SearchScope Scope;
            public CancellationToken Token;
            public CancellationTokenRegistration Cancellation;
        }

        private readonly ConcurrentDictionary<ulong, CallState> calls = new();

        // the resolvers in effect: the options', then what ReconfigureOptionsAsync set
        private Func<string, IPEndPoint, Task<UserInfo>> userInfoResolver;
        private Func<string, IPEndPoint, Task<BrowseResponse>> browseResolver;
        private Func<string, int, SearchQuery, Task<SearchResponse>> searchResolver;
        private Func<string, IPEndPoint, int, string, Task<IEnumerable<Directory>>> directoryResolver;
        private Func<string, IPEndPoint, string, Task> enqueueDownload;
        private Func<string, IPEndPoint, string, Task<int?>> placeInQueueResolver;
        private bool resolversRead;

        public Task<UserInfo> GetUserInfoAsync(string username, CancellationToken? cancellationToken = null) =>
            Then(Call("get_user_info", username), ToUserInfo);

        public Task<IPEndPoint> GetUserEndPointAsync(string username, CancellationToken? cancellationToken = null) =>
            Then(Call("get_user_end_point", username), e => ParseEndPoint((string)e));

        public Task<BrowseResponse> BrowseAsync(string username, BrowseOptions options = null, CancellationToken? cancellationToken = null) =>
            // shortcut: no ProgressUpdated (ADR-027), and the browse is not cancellable; the app sets neither
            Then(Call("browse", username, (ulong)Math.Max(0, (options ?? new BrowseOptions()).ResponseTimeout)), ToBrowseResponse);

        public Task<IReadOnlyCollection<Directory>> GetDirectoryContentsAsync(string username, string directoryName, int? token = null, CancellationToken? cancellationToken = null, bool isLegacy = false) =>
            // shortcut: the token is always the client's next one; the app passes none
            Then(Call("get_directory_contents", username, directoryName, isLegacy), d => (IReadOnlyCollection<Directory>)((object[])d).Select(ToDirectory).ToList().AsReadOnly());

        public Task<int> GetDownloadPlaceInQueueAsync(string username, string filename, CancellationToken? cancellationToken = null, bool wasFileLatin1Decoded = false, bool wasFolderLatin1Decoded = false) =>
            Then(Call("get_download_place_in_queue", username, filename, wasFileLatin1Decoded, wasFolderLatin1Decoded), p => Convert.ToInt32(p));

        public bool GetListeningState() => (bool)Call("get_listening_state").GetAwaiter().GetResult();

        public Task<(Search Search, IReadOnlyCollection<SearchResponse> Responses)> SearchAsync(SearchQuery query, SearchScope scope = null, int? token = null, SearchOptions options = null, CancellationToken? cancellationToken = null)
        {
            if (token != null)
            {
                // shortcut: the Rust client picks the token; the app passes none
                return Task.FromException<(Search, IReadOnlyCollection<SearchResponse>)>(NotPorted());
            }
            scope ??= SearchScope.Network;
            options ??= new SearchOptions();
            var state = new CallState { Search = options, Scope = scope, Token = cancellationToken ?? CancellationToken.None };
            var search = new Dictionary<string, object>
            {
                ["terms"] = query?.Terms.ToArray() ?? Array.Empty<string>(),
                ["exclusions"] = query?.Exclusions.ToArray() ?? Array.Empty<string>(),
                ["scope"] = (int)scope.Type,
                ["subjects"] = scope.Subjects.ToArray(),
                ["search_timeout_ms"] = (ulong)Math.Max(0, options.SearchTimeout),
                ["response_limit"] = options.ResponseLimit,
                ["filter_responses"] = options.FilterResponses,
                ["minimum_response_file_count"] = options.MinimumResponseFileCount,
                ["maximum_peer_queue_length"] = options.MaximumPeerQueueLength,
                ["minimum_peer_upload_speed"] = options.MinimumPeerUploadSpeed,
                ["file_limit"] = options.FileLimit,
                ["remove_single_character_search_terms"] = options.RemoveSingleCharacterSearchTerms,
                ["response_filter"] = options.ResponseFilter != null,
                ["response_received"] = options.ResponseReceived != null,
            };
            return Then(CallWith(state, "search", search), r =>
            {
                var a = (object[])r;
                return (ToSearch(state, a[0]), (IReadOnlyCollection<SearchResponse>)((object[])a[1]).Select(ToSearchResponse).ToList().AsReadOnly());
            });
        }

        public Task<Transfer> DownloadAsync(string username, string remoteFilename, Func<Task<Stream>> outputStreamFactory, long? size = null, long startOffset = 0, int? token = null, TransferOptions options = null, CancellationToken? cancellationToken = null)
        {
            if (token != null)
            {
                // shortcut: the Rust client picks the token; the app passes none
                return Task.FromException<Transfer>(NotPorted());
            }
            options ??= new TransferOptions();
            var state = new CallState { Transfer = options, StartOffset = startOffset, OutputFactory = outputStreamFactory, Token = cancellationToken ?? CancellationToken.None };
            var o = new Dictionary<string, object>
            {
                ["governor"] = !IsDefault(options, "defaultGovernor", options.Governor),
                ["state_changed"] = options.StateChanged != null,
                ["dispose_output"] = options.DisposeOutputStreamOnCompletion,
            };
            return Then(CallWith(state, "download", username, remoteFilename, size, startOffset, o), ToTransfer);
        }

        public Task<Transfer> UploadAsync(string username, string remoteFilename, long size, Func<long, Task<Stream>> inputStreamFactory, int? token = null, TransferOptions options = null, CancellationToken? cancellationToken = null)
        {
            if (token != null)
            {
                // shortcut: the Rust client picks the token; the app passes none
                return Task.FromException<Transfer>(NotPorted());
            }
            options ??= new TransferOptions();
            var state = new CallState { Transfer = options, InputFactory = inputStreamFactory, Token = cancellationToken ?? CancellationToken.None };
            var o = new Dictionary<string, object>
            {
                ["governor"] = !IsDefault(options, "defaultGovernor", options.Governor),
                ["state_changed"] = options.StateChanged != null,
                ["slot_awaiter"] = !IsDefault(options, "defaultSlotAwaiter", options.SlotAwaiter),
                ["slot_released"] = options.SlotReleased != null,
                ["maximum_linger_ms"] = (ulong)Math.Max(0, options.MaximumLingerTime),
            };
            return Then(CallWith(state, "upload", username, remoteFilename, size, o), ToTransfer);
        }

        public Task<bool> ReconfigureOptionsAsync(SoulseekClientOptionsPatch patch, CancellationToken? cancellationToken = null)
        {
            if (patch == null)
            {
                return Task.FromException<bool>(new ArgumentNullException(nameof(patch), "The patch must not be null"));
            }
            ReadResolvers();
            userInfoResolver = patch.UserInfoResolver ?? userInfoResolver;
            browseResolver = patch.BrowseResponseResolver ?? browseResolver;
            searchResolver = patch.SearchResponseResolver ?? searchResolver;
            directoryResolver = patch.DirectoryContentsResolver ?? directoryResolver;
            enqueueDownload = patch.EnqueueDownload ?? enqueueDownload;
            placeInQueueResolver = patch.PlaceInQueueResolver ?? placeInQueueResolver;
            var p = new Dictionary<string, object>
            {
                ["enable_listener"] = patch.EnableListener,
                ["listen_ip"] = patch.ListenIPAddress?.ToString(),
                ["listen_port"] = patch.ListenPort,
                ["enable_distributed_network"] = patch.EnableDistributedNetwork,
                ["accept_distributed_children"] = patch.AcceptDistributedChildren,
                ["distributed_child_limit"] = patch.DistributedChildLimit,
                ["accept_private_room_invitations"] = patch.AcceptPrivateRoomInvitations,
                ["deduplicate_search_requests"] = patch.DeduplicateSearchRequests,
                ["auto_acknowledge_private_messages"] = patch.AutoAcknowledgePrivateMessages,
                ["auto_acknowledge_privilege_notifications"] = patch.AutoAcknowledgePrivilegeNotifications,
                ["distributed_connect_timeout_ms"] = patch.DistributedConnectionOptions is { } d ? (ulong)Math.Max(0, d.ConnectTimeout) : null,
                ["distributed_inactivity_timeout_ms"] = patch.DistributedConnectionOptions is { } i ? (ulong)Math.Max(0, i.InactivityTimeout) : null,
            };
            return Then(Call("reconfigure_options", p), r => (bool)r);
        }

        // IPEndPoint.Parse is not in netstandard2.1; the Rust side writes IPv4 "address:port"
        private static IPEndPoint ParseEndPoint(string value)
        {
            int colon = value.LastIndexOf(':');
            return new IPEndPoint(IPAddress.Parse(value.Substring(0, colon)), int.Parse(value.Substring(colon + 1)));
        }

        private static async Task<T> Then<T>(Task<object> call, Func<object, T> convert) => convert(await call.ConfigureAwait(false));

        // TransferOptions' own defaults are private fields; a delegate equal to one needs no ask
        private static bool IsDefault(TransferOptions options, string field, Delegate value) =>
            Equals(typeof(TransferOptions).GetField(field, BindingFlags.NonPublic | BindingFlags.Instance)?.GetValue(options), value);

        /// <summary>A call whose C# parts the asks need; a fired token cancels it on the Rust side.</summary>
        private Task<object> CallWith(CallState state, string method, params object[] args)
        {
            ulong id = NextCallId();
            calls[id] = state;
            var reply = Send(id, method, args);
            state.Cancellation = state.Token.CanBeCanceled ? state.Token.Register(() => Call("cancel", id)) : default;
            return reply;
        }

        /// <summary>A call's reply came: before its task completes (as Soulseek.NET disposes before returning), the
        /// stream the client opened is disposed unless the options say not to.</summary>
        private void EndCall(ulong id)
        {
            if (!calls.TryRemove(id, out var done))
            {
                return;
            }
            done.Cancellation.Dispose();
            bool dispose = done.InputFactory != null
                ? done.Transfer.DisposeInputStreamOnCompletion
                : done.Transfer?.DisposeOutputStreamOnCompletion ?? false;
            if (dispose)
            {
                done.Stream?.Dispose();
            }
        }

        private void ReadResolvers()
        {
            if (!resolversRead)
            {
                resolversRead = true;
                userInfoResolver ??= Options.UserInfoResolver;
                browseResolver ??= Options.BrowseResponseResolver;
                searchResolver ??= Options.SearchResponseResolver;
                directoryResolver ??= Options.DirectoryContentsResolver;
                enqueueDownload ??= Options.EnqueueDownload;
                placeInQueueResolver ??= Options.PlaceInQueueResolver;
            }
        }

        private void OnAsk(ulong id, string ask, object[] a)
        {
            ReadResolvers();
            CallState S() => calls[Convert.ToUInt64(a[0])];
            IPEndPoint Ip(int i) => ParseEndPoint((string)a[i]);
            switch (ask)
            {
                case "user_info":
                    Answer(id, async () => UserInfoMap(userInfoResolver == null
                        ? new UserInfo(string.Empty, 0, 0, false)
                        : await userInfoResolver((string)a[0], Ip(1)).ConfigureAwait(false)));
                    break;
                case "browse":
                    Answer(id, async () => BrowseMap(browseResolver == null ? new BrowseResponse() : await browseResolver((string)a[0], Ip(1)).ConfigureAwait(false)));
                    break;
                case "search":
                    Answer(id, async () =>
                    {
                        var query = new SearchQuery(((object[])a[2]).Cast<string>(), ((object[])a[3]).Cast<string>());
                        var response = searchResolver == null ? null : await searchResolver((string)a[0], Convert.ToInt32(a[1]), query).ConfigureAwait(false);
                        return response == null ? null : SearchResponseMap(response);
                    });
                    break;
                case "directory_contents":
                    Answer(id, async () =>
                    {
                        var dirs = directoryResolver == null ? null : await directoryResolver((string)a[0], Ip(1), Convert.ToInt32(a[2]), (string)a[3]).ConfigureAwait(false);
                        return dirs?.Select(DirectoryMap).ToArray();
                    });
                    break;
                case "enqueue_download":
                    Answer(id, async () =>
                    {
                        if (enqueueDownload != null)
                        {
                            await enqueueDownload((string)a[0], Ip(1), (string)a[2]).ConfigureAwait(false);
                        }
                        return null;
                    });
                    break;
                case "place_in_queue":
                    Answer(id, async () => placeInQueueResolver == null ? null : (object)await placeInQueueResolver((string)a[0], Ip(1), (string)a[2]).ConfigureAwait(false));
                    break;
                case "search_filter":
                    // answered before the callback returns: the Rust client runs the filter inline, as C# does
                    Answer(id, () => Task.FromResult<object>(S().Search.ResponseFilter(ToSearchResponse(a[1]))));
                    break;
                case "open_output":
                    Answer(id, async () =>
                    {
                        var s = S();
                        s.Stream = await s.OutputFactory().ConfigureAwait(false);
                        if (s.StartOffset > 0 && s.Transfer.SeekOutputStreamAutomatically)
                        {
                            if (!s.Stream.CanSeek)
                            {
                                throw new TransferStreamException("Requested non-zero start offset but output stream does not support seeking");
                            }
                            s.Stream.Seek(s.StartOffset, SeekOrigin.Begin);
                        }
                        return null;
                    });
                    break;
                case "write":
                    Answer(id, () =>
                    {
                        var data = (byte[])a[1];
                        S().Stream.Write(data, 0, data.Length);
                        return Task.FromResult<object>(null);
                    });
                    break;
                case "close_output":
                    Answer(id, () =>
                    {
                        S().Stream.Dispose();
                        return Task.FromResult<object>(null);
                    });
                    break;
                case "open_input":
                    Answer(id, async () =>
                    {
                        var s = S();
                        long offset = Convert.ToInt64(a[1]);
                        s.Stream = await s.InputFactory(offset).ConfigureAwait(false);
                        if (offset > 0 && s.Transfer.SeekInputStreamAutomatically)
                        {
                            if (!s.Stream.CanSeek)
                            {
                                throw new TransferStreamException("Requested non-zero start offset but input stream does not support seeking");
                            }
                            s.Stream.Seek(offset, SeekOrigin.Begin);
                        }
                        return null;
                    });
                    break;
                case "read":
                    Answer(id, () =>
                    {
                        var buffer = new byte[Convert.ToInt32(a[1])];
                        int n = S().Stream.Read(buffer, 0, buffer.Length);
                        return Task.FromResult<object>(n == buffer.Length ? buffer : buffer.AsSpan(0, n).ToArray());
                    });
                    break;
                case "governor":
                    Answer(id, async () =>
                    {
                        var s = S();
                        return (object)await s.Transfer.Governor(ToTransfer(a[1]), Convert.ToInt32(a[2]), s.Token).ConfigureAwait(false);
                    });
                    break;
                case "slot":
                    Answer(id, async () =>
                    {
                        var s = S();
                        await s.Transfer.SlotAwaiter(ToTransfer(a[1]), s.Token).ConfigureAwait(false);
                        return null;
                    });
                    break;
                default:
                    Answer(id, () => throw new NotSupportedException($"musicbay_core asked for {ask}, which this side does not know"));
                    break;
            }
        }

        /// <summary>Answers an ask with what <paramref name="work"/> returns or throws; inline when it is done at once.</summary>
        private void Answer(ulong id, Func<Task<object>> work)
        {
            Task<object> task;
            try
            {
                task = work();
            }
            catch (Exception e)
            {
                task = Task.FromException<object>(e);
            }
            if (task.IsCompleted)
            {
                Reply(task);
            }
            else
            {
                task.ContinueWith(Reply, TaskScheduler.Default);
            }

            void Reply(Task<object> done)
            {
                object[] answer;
                if (done.IsCompletedSuccessfully)
                {
                    answer = new[] { null, null, done.Result };
                }
                else
                {
                    var e = done.IsCanceled ? new OperationCanceledException() : done.Exception.InnerException ?? done.Exception;
                    answer = new object[] { e.GetType().Name, e.Message, null };
                }
                byte[] bytes;
                try
                {
                    bytes = MessagePackSerializer.Serialize(answer, Contractless);
                }
                catch (Exception e)
                {
                    bytes = MessagePackSerializer.Serialize(new object[] { e.GetType().Name, e.Message, null }, Contractless);
                }
                mb_client_answer(handle, id, bytes, (UIntPtr)bytes.Length);
            }
        }

        private void OnCallback(ulong id, string callback, object[] a)
        {
            if (!calls.TryGetValue(id, out var s))
            {
                return;
            }
            switch (callback)
            {
                case "state_changed":
                    s.Transfer.StateChanged?.Invoke(((TransferStates)Convert.ToInt32(a[0]), ToTransfer(a[1])));
                    break;
                case "slot_released":
                    s.Transfer.SlotReleased?.Invoke(ToTransfer(a[0]));
                    break;
                case "search_response":
                    s.Search.ResponseReceived?.Invoke((ToSearch(s, a[0]), ToSearchResponse(a[1])));
                    break;
            }
        }

        private static readonly ConstructorInfo StateChangedArgs = typeof(TransferStateChangedEventArgs).GetConstructor(
            BindingFlags.NonPublic | BindingFlags.Instance, null, new[] { typeof(TransferStates), typeof(Transfer) }, null);

        private static readonly ConstructorInfo ProgressArgs = typeof(TransferProgressUpdatedEventArgs).GetConstructor(
            BindingFlags.NonPublic | BindingFlags.Instance, null, new[] { typeof(long), typeof(Transfer) }, null);

        private void RaiseTransfer(string name, object[] a)
        {
            var transfer = ToTransfer(a[1]);
            switch (name)
            {
                case "TransferStateChanged":
                    TransferStateChanged?.Invoke(this, (TransferStateChangedEventArgs)StateChangedArgs.Invoke(new object[] { (TransferStates)Convert.ToInt32(a[0]), transfer }));
                    break;
                case "TransferProgressUpdated":
                    TransferProgressUpdated?.Invoke(this, (TransferProgressUpdatedEventArgs)ProgressArgs.Invoke(new object[] { Convert.ToInt64(a[0]), transfer }));
                    break;
            }
        }

        // C# objects as the Rust types serialize (snake_case fields), both ways
        private static Dictionary<string, object> M(object value) => ((Dictionary<object, object>)value).ToDictionary(kv => (string)kv.Key, kv => kv.Value);

        private static Transfer ToTransfer(object value)
        {
            var m = M(value);
            DateTime? Time(string key) => m[key] == null ? null : DateTime.UnixEpoch.AddMilliseconds(Convert.ToDouble(m[key]));
            return new Transfer(
                (TransferDirection)Convert.ToInt32(m["direction"]),
                (string)m["username"],
                (string)m["filename"],
                Convert.ToInt32(m["token"]),
                (TransferStates)Convert.ToInt32(m["state"]),
                Convert.ToInt64(m["size"]),
                Convert.ToInt64(m["start_offset"]),
                Convert.ToInt64(m["bytes_transferred"]),
                Convert.ToDouble(m["average_speed"]),
                Time("start_time"),
                Time("end_time"),
                Int(m["remote_token"]),
                null,
                // shortcut: the exception crosses as its type only; its message stays on the Rust side
                MakeException(m["exception"] as string, string.Empty));
        }

        private static Search ToSearch(CallState s, object value)
        {
            var m = M(value);
            var query = new SearchQuery(((object[])m["terms"]).Cast<string>(), ((object[])m["exclusions"]).Cast<string>());
            return new Search(query, s.Scope, Convert.ToInt32(m["token"]), (SearchStates)Convert.ToInt32(m["state"]),
                Convert.ToInt32(m["response_count"]), Convert.ToInt32(m["file_count"]), Convert.ToInt32(m["locked_file_count"]));
        }

        private static File ToFile(object value)
        {
            var m = M(value);
            return new File(
                Convert.ToInt32(m["code"]),
                (string)m["filename"],
                Convert.ToInt64(m["size"]),
                (string)m["extension"],
                ((object[])m["attributes"]).Select(x => (object[])x).Select(x => new FileAttribute((FileAttributeType)Convert.ToInt32(x[0]), Convert.ToInt32(x[1]))),
                (bool)m["is_latin1"],
                (bool)m["is_directory_latin1"]);
        }

        private static Directory ToDirectory(object value)
        {
            var m = M(value);
            return new Directory((string)m["name"], ((object[])m["files"]).Select(ToFile), (bool)m["is_latin1"]);
        }

        private static SearchResponse ToSearchResponse(object value)
        {
            var m = M(value);
            return new SearchResponse(
                (string)m["username"],
                Convert.ToInt32(m["token"]),
                (bool)m["has_free_upload_slot"],
                Convert.ToInt32(m["upload_speed"]),
                Convert.ToInt32(m["queue_length"]),
                ((object[])m["files"]).Select(ToFile),
                ((object[])m["locked_files"]).Select(ToFile));
        }

        private static BrowseResponse ToBrowseResponse(object value)
        {
            var m = M(value);
            return new BrowseResponse(((object[])m["directories"]).Select(ToDirectory), ((object[])m["locked_directories"]).Select(ToDirectory));
        }

        private static UserInfo ToUserInfo(object value)
        {
            var m = M(value);
            return new UserInfo((string)m["description"], Convert.ToInt32(m["upload_slots"]), Convert.ToInt32(m["queue_length"]), (bool)m["has_free_upload_slot"], m["picture"] as byte[]);
        }

        private static Dictionary<string, object> FileMap(File f) => new()
        {
            ["code"] = f.Code,
            ["filename"] = f.Filename,
            ["size"] = f.Size,
            ["extension"] = f.Extension,
            ["attributes"] = f.Attributes.Select(a => new[] { (int)a.Type, a.Value }).ToArray(),
            ["is_latin1"] = f.IsLatin1Decoded,
            ["is_directory_latin1"] = f.IsDirectoryLatin1Decoded,
        };

        private static Dictionary<string, object> DirectoryMap(Directory d) => new()
        {
            ["name"] = d.Name,
            ["files"] = d.Files.Select(FileMap).ToArray(),
            ["is_latin1"] = d.DecodedViaLatin1,
        };

        private static Dictionary<string, object> SearchResponseMap(SearchResponse r) => new()
        {
            ["username"] = r.Username,
            ["token"] = r.Token,
            ["has_free_upload_slot"] = r.HasFreeUploadSlot,
            ["upload_speed"] = r.UploadSpeed,
            ["queue_length"] = r.QueueLength,
            ["files"] = r.Files.Select(FileMap).ToArray(),
            ["locked_files"] = r.LockedFiles.Select(FileMap).ToArray(),
        };

        private static Dictionary<string, object> BrowseMap(BrowseResponse b) => new()
        {
            ["directories"] = (b ?? new BrowseResponse()).Directories.Select(DirectoryMap).ToArray(),
            ["locked_directories"] = (b ?? new BrowseResponse()).LockedDirectories.Select(DirectoryMap).ToArray(),
        };

        private static Dictionary<string, object> UserInfoMap(UserInfo i) => new()
        {
            ["description"] = i.Description,
            ["upload_slots"] = i.UploadSlots,
            ["queue_length"] = i.QueueLength,
            ["has_free_upload_slot"] = i.HasFreeUploadSlot,
            ["picture"] = i.Picture,
        };
    }
}
#endif
