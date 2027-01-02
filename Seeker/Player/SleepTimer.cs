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

using Android.Content;
using Android.OS;
using System;

namespace Seeker.Player
{
    /// <summary>Stops the music after some minutes, or when the album ends. Main thread only.</summary>
    internal static class SleepTimer
    {
        static readonly Handler handler = new Handler(Looper.MainLooper);
        static Action stop;
        static long endsAt;

        /// <summary>The song to stop after; set while waiting for the end of the album.</summary>
        public static Song LastSong { get; private set; }
        public static long TotalMs { get; private set; }

        /// <summary>Milliseconds left, 0 when off, or -1 when the music stops with the album.</summary>
        public static long LeftMs => LastSong != null ? -1 : stop == null ? 0 : Math.Max(1, endsAt - SystemClock.ElapsedRealtime());

        /// <param name="minutes">0 turns it off; below 0 stops at the end of the album.</param>
        public static void Set(Context context, int minutes)
        {
            if (stop != null) { handler.RemoveCallbacks(stop); }
            stop = null;
            LastSong = null;
            TotalMs = 0;
            if (minutes < 0)
            {
                var queue = Playback.Queue;
                int last = Playback.Index;
                while (last >= 0 && last + 1 < queue.Count && queue[last + 1].Album == queue[last].Album) { last++; }
                LastSong = last >= 0 && last < queue.Count ? queue[last] : null;
            }
            else if (minutes > 0)
            {
                TotalMs = minutes * 60_000L;
                endsAt = SystemClock.ElapsedRealtime() + TotalMs;
                var app = context.ApplicationContext;
                // the player holds a wake lock while music plays, so this runs on time with the screen off
                stop = () =>
                {
                    stop = null;
                    if (Playback.IsPlaying) { Playback.Send(app, Playback.ActionToggle); }
                    Playback.RaiseChanged();
                };
                handler.PostDelayed(stop, TotalMs);
            }
        }

        /// <summary>A song played to its end. True when that was the last one.</summary>
        public static bool EndsWith(Song song)
        {
            if (LastSong == null || LastSong != song) { return false; }
            LastSong = null;
            return true;
        }
    }
}
