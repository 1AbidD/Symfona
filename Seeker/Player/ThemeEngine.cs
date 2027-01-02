/*
 * Copyright (c) 2027 Symfona contributors
 *
 * This file is part of Symfona
 *
 * Symfona is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * Symfona is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with Symfona. If not, see <http://www.gnu.org/licenses/>.
 */

using Android.Graphics;
using Android.OS;
using Android.Runtime;
using Android.Views;
using Common;
using Seeker.Helpers;
using Seeker.Services;
using MessagePack;
using System;
using System.Buffers;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace Seeker.Player
{
    /// <summary>
    /// The C interface of rust/symfona-ui, which draws the 20 themes on a thread of its own. Messages go in as MessagePack,
    /// what the user did comes back as tab-separated text. The field order here must match the structs in app.rs.
    /// </summary>
    internal static class ThemeEngine
    {
        const string Lib = "symfona_ui";

        [DllImport(Lib)] static extern void sui_window(IntPtr window, int w, int h, float top, float bottom, float hz);
        [DllImport(Lib)] static extern void sui_touch(int kind, float x, float y);
        [DllImport(Lib)] static extern int sui_msg(ref byte data, int length);
        [DllImport(Lib)] static extern void sui_art(long key, int big, int w, int h, IntPtr rgba);
        [DllImport(Lib)] static extern int sui_wait(byte[] buffer, int length);
        [DllImport(Lib)] static extern int sui_labels(byte[] buffer, int length);
        [DllImport("android")] static extern IntPtr ANativeWindow_fromSurface(IntPtr env, IntPtr surface);
        [DllImport("android")] static extern void ANativeWindow_release(IntPtr window);

        /// <summary>What the user did, split at the tabs. Called on the main thread.</summary>
        public static Action<string[]> OnEvent;

        static readonly Handler main = new Handler(Looper.MainLooper);
        static readonly Dictionary<string, byte[]> sent = new Dictionary<string, byte[]>();
        static IntPtr window;
        static bool? available;

        /// <summary>False when this build has no library for the phone's processor.</summary>
        public static bool Available
        {
            get
            {
                if (available == null)
                {
                    try
                    {
                        sui_labels(null, 0);
                        new Thread(Listen) { IsBackground = true, Name = "theme-events" }.Start();
                        available = true;
                    }
                    catch (Exception ex) when (ex is DllNotFoundException || ex is EntryPointNotFoundException)
                    {
                        Logger.Debug("theme engine missing: " + ex.Message);
                        available = false;
                    }
                }
                return available.Value;
            }
        }

        static void Listen()
        {
            var buffer = new byte[4096];
            while (true)
            {
                int n = sui_wait(buffer, buffer.Length);
                if (n < 0) { buffer = new byte[-n]; continue; }
                var words = Encoding.UTF8.GetString(buffer, 0, n).Split('\t');
                main.Post(() => OnEvent?.Invoke(words));
            }
        }

        public static void Show(Surface surface, int w, int h, float top, float bottom, float hz)
        {
            if (window == IntPtr.Zero) { window = ANativeWindow_fromSurface(JNIEnv.Handle, surface.Handle); }
            if (window != IntPtr.Zero) { sui_window(window, w, h, top, bottom, hz); }
        }

        /// <summary>Returns once the render thread has let go of the surface.</summary>
        public static void Hide()
        {
            if (window == IntPtr.Zero) { return; }
            sui_window(IntPtr.Zero, 0, 0, 0, 0, 0);
            ANativeWindow_release(window);
            window = IntPtr.Zero;
        }

        public static void Touch(int kind, float x, float y) => sui_touch(kind, x, y);

        public static string Labels()
        {
            var buffer = new byte[8192];
            int n = sui_labels(buffer, buffer.Length);
            if (n < 0)
            {
                buffer = new byte[-n + 1024]; // a little more, as the screen may change in between
                n = sui_labels(buffer, buffer.Length);
            }
            return n <= 0 ? "" : Encoding.UTF8.GetString(buffer, 0, n);
        }

        public static void Art(long key, bool big, Bitmap bitmap)
        {
            IntPtr pixels = bitmap.LockPixels();
            try
            {
                if (pixels != IntPtr.Zero && bitmap.RowBytes == bitmap.Width * 4) { sui_art(key, big ? 1 : 0, bitmap.Width, bitmap.Height, pixels); }
            }
            finally
            {
                bitmap.UnlockPixels();
            }
        }

        public delegate void Body(ref MessagePackWriter w);

        /// <param name="always">Otherwise a message equal to the last of its kind is not sent again.</param>
        public static void Send(string kind, Body body, bool always = false)
        {
            var buffer = new ArrayBufferWriter<byte>(256);
            var w = new MessagePackWriter(buffer);
            w.WriteMapHeader(1);
            w.Write(kind);
            body(ref w);
            w.Flush();
            var data = buffer.WrittenSpan;
            lock (sent)
            {
                if (!always && sent.TryGetValue(kind, out var last) && data.SequenceEqual(last)) { return; }
                sent[kind] = data.ToArray();
                sui_msg(ref MemoryMarshal.GetReference(data), data.Length);
            }
        }

        public static void Go(string where) => Send("Go", (ref MessagePackWriter w) => w.Write(where), true);

        public static void Back()
        {
            // a variant without content is just its name
            var buffer = new ArrayBufferWriter<byte>(16);
            var w = new MessagePackWriter(buffer);
            w.Write("Back");
            w.Flush();
            sui_msg(ref MemoryMarshal.GetReference(buffer.WrittenSpan), buffer.WrittenCount);
        }

        public static void Write(ref MessagePackWriter w, Song song, long art)
        {
            w.WriteArrayHeader(7);
            w.Write(song.Id);
            w.Write(song.Title ?? "");
            w.Write(song.Artist ?? "");
            w.Write(song.Album ?? "");
            w.Write(song.DurationMs);
            w.Write(art);
            w.Write(song.StreamId != null);
        }

        public static void Write(ref MessagePackWriter w, ThemeRow row)
        {
            w.WriteArrayHeader(9);
            w.Write(row.Key);
            w.Write(row.Title ?? "");
            w.Write(row.Sub ?? "");
            w.Write(row.Right ?? "");
            w.Write((byte)row.State);
            w.Write(row.Part);
            w.Write(row.Art);
            w.Write(row.Megabytes);
            w.Write(row.Ms);
        }
    }

    internal enum RowState : byte { Get, Busy, Have, Page, Failed }

    /// <summary>A search result or a download in the themes' lists, with what happens when it is used.</summary>
    internal sealed class ThemeRow
    {
        public string Key, Title, Sub, Right;
        public RowState State;
        public float Part, Megabytes;
        public long Art, Ms;
        /// <summary>The row, its download button, and holding it down.</summary>
        public Action Open, Get, More;
        /// <summary>Brings State and Part up to date; null when they never change.</summary>
        public Action<ThemeRow> Update;
    }
}
