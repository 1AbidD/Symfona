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
using Google.Android.Material.Dialog;
using System;
using System.Globalization;
using System.Linq;

namespace Seeker.Player
{
    /// <summary>
    /// Speed kept per song and per playlist. A song's own speed wins, then the speed of the playlist the queue was started from, then 1×.
    /// </summary>
    public static class PlaybackSpeed
    {
        public static readonly float[] Steps = { 0.5f, 0.75f, 1f, 1.25f, 1.5f, 2f };

        static ISharedPreferences Prefs(Context c) => c.GetSharedPreferences("musicbay_speed", FileCreationMode.Private);
        static string SongKey(Song s) => "song:" + (s.StreamId ?? s.Id.ToString(CultureInfo.InvariantCulture));
        static string PlaylistKey(long id) => "playlist:" + id.ToString(CultureInfo.InvariantCulture);

        static float? Get(Context c, string key)
        {
            var p = Prefs(c);
            return p.Contains(key) ? p.GetFloat(key, 1f) : null;
        }

        static void Set(Context c, string key, float? speed)
        {
            var e = Prefs(c).Edit();
            if (speed == null) { e.Remove(key); } else { e.PutFloat(key, speed.Value); }
            e.Apply();
            PlayerService.Instance?.ApplySpeed();
        }

        public static float ForPlaylist(Context c, long playlistId) => playlistId < 0 ? 1f : Get(c, PlaylistKey(playlistId)) ?? 1f;

        public static float For(Context c, Song song) => (song == null ? null : Get(c, SongKey(song))) ?? ForPlaylist(c, Playback.PlaylistId);

        // a song set to what it would get anyway keeps no speed of its own, so it follows later playlist changes
        public static void SetForSong(Context c, Song song, float speed) =>
            Set(c, SongKey(song), speed == ForPlaylist(c, Playback.PlaylistId) ? null : speed);

        public static void SetForPlaylist(Context c, long playlistId, float speed) =>
            Set(c, PlaylistKey(playlistId), speed == 1f ? null : speed);

        public static string Label(float speed) => speed.ToString("0.##", CultureInfo.CurrentCulture) + "×";

        public static void Pick(Context c, int title, float current, Action<float> chosen, int neutral = 0, Action onNeutral = null)
        {
            var dialog = new MaterialAlertDialogBuilder(c)
                .SetTitle(title)
                .SetSingleChoiceItems(Steps.Select(Label).ToArray(), Array.IndexOf(Steps, current), (s, e) =>
                {
                    chosen(Steps[e.Which]);
                    ((Android.Content.IDialogInterface)s).Dismiss();
                })
                .SetNegativeButton(Android.Resource.String.Cancel, (s, e) => { });
            if (onNeutral != null) { dialog.SetNeutralButton(neutral, (s, e) => onNeutral()); }
            dialog.Show();
        }
    }
}
