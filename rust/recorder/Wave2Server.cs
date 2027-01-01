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
using System.Collections;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Net;
using System.Reflection;
using System.Runtime.CompilerServices;
using Soulseek;

/// <summary>Wave 2, server messages. Results are dumped generically: objects by property name.</summary>
static partial class Wave2
{
    /// <summary>Any parsed value as JSON-ready data: objects become name-sorted maps of their public properties.</summary>
    internal static object? Dump(object? v)
    {
        switch (v)
        {
            case null: return null;
            case string or bool or int or long or byte: return v;
            case Enum e: return Convert.ToInt32(e, CultureInfo.InvariantCulture);
            case IPAddress or IPEndPoint: return v.ToString();
            case DateTime d: return d.ToString("o", CultureInfo.InvariantCulture);
            case byte[] b: return Hex(b);
            case ITuple t: return Enumerable.Range(0, t.Length).Select(i => Dump(t[i])).ToList();
            case IEnumerable list: return list.Cast<object?>().Select(Dump).ToList();
        }
        var map = new SortedDictionary<string, object?>(StringComparer.Ordinal);
        foreach (var p in v.GetType().GetProperties(BindingFlags.Public | BindingFlags.Instance))
        {
            map[p.Name] = Dump(p.GetValue(v));
        }
        return map;
    }

    static object? ParseDump(string type, byte[] bytes)
    {
        MethodInfo m = T(type).GetMethod("FromByteArray", BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic)!;
        if (m.IsGenericMethodDefinition)
        {
            m = m.MakeGenericMethod(Slsk.GetType("Soulseek.Messaging.MessageCode+Server")!);
        }
        try
        {
            return Dump(m.Invoke(null, new object[] { bytes }));
        }
        catch (TargetInvocationException e)
        {
            return new Dictionary<string, object?> { ["error"] = e.InnerException!.GetType().Name };
        }
    }

    static byte[] L(long v) => BitConverter.GetBytes(v);

    static byte[] B(params byte[] b) => b;

    static byte[] S(string s) => Str(U(s));

    static void RecordServer(List<(string fn, object?[] args, object? output)> cases)
    {
        string[] words = { "", "user", "üñî", "room name", "🎵" };
        var presence = Slsk.GetType("Soulseek.UserPresence")!;

        // outgoing: (fn, type, args), recorded as C# builds them
        var outgoing = new List<(string fn, string type, object?[] args)>();
        foreach (var w in words)
        {
            foreach (var t in new[]
            {
                "BranchRootCommand", "HatedInterestAddCommand", "HatedInterestRemoveCommand", "LeaveRoomRequest", "LikedInterestAddCommand",
                "LikedInterestRemoveCommand", "PrivateRoomDropMembershipCommand", "PrivateRoomDropOwnershipCommand", "UnwatchUserCommand",
                "UserAddressRequest", "UserPrivilegesRequest", "UserStatisticsRequest", "UserStatusRequest", "WatchUserRequest", "NewPassword",
            })
            {
                outgoing.Add((t, t, new object?[] { w }));
            }
            foreach (var t in new[] { "PrivateMessageCommand", "RoomMessageCommand", "SetRoomTickerCommand", "PrivateRoomAddOperator", "PrivateRoomAddUser", "PrivateRoomRemoveOperator", "PrivateRoomRemoveUser" })
            {
                outgoing.Add((t, t, new object?[] { w, "msg " + w }));
            }
            outgoing.Add(("ConnectToPeerRequest", "ConnectToPeerRequest", new object?[] { 12, w, "P" }));
            outgoing.Add(("GivePrivilegesCommand", "GivePrivilegesCommand", new object?[] { w, 30 }));
            outgoing.Add(("JoinRoomRequest", "JoinRoomRequest", new object?[] { w, false }));
            outgoing.Add(("JoinRoomRequest", "JoinRoomRequest", new object?[] { w, true }));
            outgoing.Add(("RoomSearchRequest", "RoomSearchRequest", new object?[] { w, "q " + w, 8 }));
            outgoing.Add(("UserSearchRequest", "UserSearchRequest", new object?[] { w, "q " + w, 8 }));
            outgoing.Add(("SearchRequest", "SearchRequest", new object?[] { "q " + w, 8 }));
            outgoing.Add(("WishlistSearchRequest", "WishlistSearchRequest", new object?[] { "q " + w, 8 }));
            outgoing.Add(("CannotConnect", "CannotConnect", new object?[] { 4, w }));
        }
        foreach (int v in new[] { 0, 1, -1, int.MaxValue })
        {
            foreach (var t in new[] { "AcknowledgePrivateMessageCommand", "AcknowledgePrivilegeNotificationCommand", "BranchLevelCommand", "ChildDepthCommand", "SendUploadSpeedCommand" })
            {
                outgoing.Add((t, t, new object?[] { v }));
            }
            outgoing.Add(("SetSharedCountsCommand", "SetSharedCountsCommand", new object?[] { v, 7 }));
        }
        foreach (bool v in new[] { false, true })
        {
            outgoing.Add(("AcceptChildrenCommand", "AcceptChildrenCommand", new object?[] { v }));
            outgoing.Add(("HaveNoParentsCommand", "HaveNoParentsCommand", new object?[] { v }));
            outgoing.Add(("PrivateRoomToggle", "PrivateRoomToggle", new object?[] { v }));
        }
        foreach (var t in new[] { "CheckPrivilegesRequest", "RoomListRequest", "StartPublicChatCommand", "StopPublicChatCommand", "ServerPing" })
        {
            outgoing.Add((t, t, Array.Empty<object?>()));
        }
        foreach (int port in new[] { 1023, 1024, 2234, 65535, 65536, -1 })
        {
            outgoing.Add(("SetListenPortCommand", "SetListenPortCommand", new object?[] { port }));
        }
        foreach (int status in new[] { 0, 1, 2, 5 })
        {
            cases.Add(("SetOnlineStatusCommand", new object?[] { status }, Encode(() => New("SetOnlineStatusCommand", Enum.ToObject(presence, status)))));
        }
        cases.Add(("ParentsIPCommand", new object?[] { null }, Encode(() => New("ParentsIPCommand", new object?[] { null }))));
        cases.Add(("ParentsIPCommand", new object?[] { "10.20.30.40" }, Encode(() => New("ParentsIPCommand", IPAddress.Parse("10.20.30.40")))));
        foreach (var (fn, type, args) in outgoing)
        {
            cases.Add((fn, args, Encode(() => New(type, args))));
        }

        // incoming: hand-made payloads, including short and mismatched ones
        var user = Concat(S("bob"), Int(2), Int(5000), L(123), Int(40), Int(4));
        var incoming = new List<(string type, byte[] bytes)>
        {
            ("CannotConnect", Raw4(1001, Int(5), S("u"))), ("CannotConnect", Raw4(1001, Int(5))), ("CannotConnect", Raw4(1001)),
            ("CannotJoinRoomNotification", Raw4(1003, S("r"))),
            ("ConnectToPeerResponse", Raw4(18, S("u"), S("P"), B(1, 0, 0, 127), Int(2234), Int(9), B(1))),
            ("ConnectToPeerResponse", Raw4(18, S("u"), S("F"), B(4, 3, 2, 1), Int(-1), Int(9), B(0))),
            ("ConnectToPeerResponse", Raw4(18, S("u"), S("F"), B(4, 3))),
            ("ExcludedSearchPhrasesNotification", Raw4(160, Int(2), S("a"), S("b c"))), ("ExcludedSearchPhrasesNotification", Raw4(160, Int(0))),
            ("ExcludedSearchPhrasesNotification", Raw4(160, Int(3), S("a"))),
            ("GlobalMessageNotification", Raw4(66, S("maintenance"))),
            ("IntegerResponse", Raw4(40, Int(77))), ("IntegerResponse", Raw4(999, Int(-1))), ("IntegerResponse", Raw4(1)),
            ("StringResponse", Raw4(41, S("x"))), ("StringResponse", Raw4(7, Str(new byte[] { 0xE9 }))),
            ("JoinRoomResponse", Raw4(14, S("room"), Int(1), S("bob"), Int(1), Int(2), Int(1), Int(10), L(20), Int(30), Int(40), Int(1), Int(3), Int(1), S("US"))),
            ("JoinRoomResponse", Raw4(14, S("room"), Int(1), S("bob"), Int(1), Int(2), Int(1), Int(10), L(20), Int(30), Int(40), Int(1), Int(3), Int(1), S("US"), S("owner"), Int(2), S("op1"), S("op2"))),
            ("JoinRoomResponse", Raw4(14, S("room"), Int(0), Int(0), Int(0), Int(0), Int(0))),
            ("JoinRoomResponse", Raw4(14, S("room"), Int(2), S("a"), S("b"), Int(1), Int(2), Int(0), Int(0), Int(0))),
            ("LeaveRoomResponse", Raw4(15, S("room"))),
            ("NetInfoNotification", Raw4(102, Int(2), S("p1"), B(1, 1, 168, 192), Int(2234), S("p2"), B(8, 8, 8, 8), Int(1))),
            ("NetInfoNotification", Raw4(102, Int(0))),
            ("NewPassword", Raw4(142, S("secret"))),
            ("PrivateMessageNotification", Raw4(22, Int(1), Int(1700000000), S("bob"), S("hi"), B(1))),
            ("PrivateMessageNotification", Raw4(22, Int(2), Int(-1), S("bob"), S("old"), B(0))),
            ("PrivateMessageNotification", Raw4(22, Int(3), Int(0), S("bob"), S("x"), B(2))),
            ("PrivateRoomAddOperator", Raw4(143, S("r"), S("u"))), ("PrivateRoomAddUser", Raw4(134, S("r"), S("u"))),
            ("PrivateRoomRemoveOperator", Raw4(144, S("r"), S("u"))), ("PrivateRoomRemoveUser", Raw4(135, S("r"), S("u"))),
            ("PrivateRoomAddUser", Raw4(135, S("r"), S("u"))),
            ("PrivateRoomOwnedListNotification", Raw4(148, S("r"), Int(2), S("a"), S("b"))),
            ("PrivateRoomUserListNotification", Raw4(133, S("r"), Int(1), S("a"))),
            ("PrivateRoomToggle", Raw4(141, B(1))), ("PrivateRoomToggle", Raw4(141, B(0))), ("PrivateRoomToggle", Raw4(141, B(9))),
            ("PrivilegeNotification", Raw4(124, Int(4), S("u"))),
            ("PrivilegedUserListNotification", Raw4(69, Int(2), S("a"), S("b"))),
            ("PrivilegedUserNotification", Raw4(91, S("vip"))),
            ("PublicChatMessageNotification", Raw4(152, S("r"), S("u"), S("m"))),
            ("RoomListResponseFactory", Raw4(64, Int(2), S("a"), S("b"), Int(2), Int(10), Int(20), Int(1), S("own"), Int(1), Int(3), Int(0), Int(0), Int(1), S("mod"))),
            ("RoomListResponseFactory", Raw4(64, Int(0), Int(0), Int(0), Int(0), Int(0), Int(0), Int(0))),
            ("RoomListResponseFactory", Raw4(64, Int(1), S("a"), Int(2), Int(1), Int(2))),
            ("RoomMessageNotification", Raw4(13, S("r"), S("u"), S("m"))),
            ("RoomTickerAddedNotification", Raw4(114, S("r"), S("u"), S("t"))),
            ("RoomTickerListNotification", Raw4(113, S("r"), Int(2), S("u1"), S("t1"), S("u2"), S("t2"))),
            ("RoomTickerRemovedNotification", Raw4(115, S("r"), S("u"))),
            ("ServerPing", Raw4(32)), ("ServerPing", Raw4(33)),
            ("ServerSearchRequest", Raw4(26, S("u"), Int(3), S("q"))),
            ("UserAddressResponse", Raw4(3, S("u"), B(1, 0, 0, 10), Int(2234))), ("UserAddressResponse", Raw4(3, S("u"), B(0, 0, 0, 0), Int(0))),
            ("UserJoinedRoomNotification", Raw4(16, S("r"), user, Int(1), S("DE"))),
            ("UserLeftRoomNotification", Raw4(17, S("r"), S("u"))),
            ("UserPrivilegeResponse", Raw4(122, S("u"), B(1))),
            ("UserStatisticsResponseFactory", Raw4(36, S("u"), Int(100), L(5), Int(6), Int(7))),
            ("UserStatusResponseFactory", Raw4(7, S("u"), Int(2), B(1))), ("UserStatusResponseFactory", Raw4(7, S("u"), Int(9), B(0))),
            ("WatchUserResponse", Raw4(5, S("u"), B(0))),
            ("WatchUserResponse", Raw4(5, S("u"), B(1), Int(1), Int(10), L(20), Int(30), Int(40))),
            ("WatchUserResponse", Raw4(5, S("u"), B(1), Int(1), Int(10), L(20), Int(30), Int(40), S("FR"))),
            ("WatchUserResponse", Raw4(5, S("u"), B(1), Int(1))),
        };
        foreach (var (type, bytes) in incoming)
        {
            cases.Add(("parse_" + type, new object?[] { Hex(bytes) }, ParseDump(type, bytes)));
        }
    }

    static byte[] Concat(params byte[][] parts) => parts.SelectMany(p => p).ToArray();
}
