/*
 * Copyright (c) 2026 Arsen
 * Copyright (c) 2026 MusicBay contributors
 * Modified: playlist covers: a song of the playlist or an image the user picked; streamed songs saved by mistake are dropped
 * Copyright (c) 2027 Symfona contributors
 * Modified: remembers where a downloaded playlist came from; announces changes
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

using Android.Content;
using Org.Json;
using Seeker.Helpers;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace Seeker.Player
{
    public class Playlist
    {
        public long Id;
        public string Name;
        public List<long> SongIds = new List<long>();
        /// <summary>The song whose cover stands for the playlist; 0 for none. An image the user picked (Playlists.CoverPath) wins over it.</summary>
        public long CoverSongId;
        /// <summary>The YouTube playlist or queue it was downloaded from, so downloading that again adds to it; null for the user's own.</summary>
        public string Source;
    }

    /// <summary>User playlists, kept as one JSON file in app storage. UI thread only.</summary>
    internal static class Playlists
    {
        static List<Playlist> all;

        /// <summary>Raised after every change, on the UI thread.</summary>
        public static event Action Changed;

        public static List<Playlist> All(Context context)
        {
            if (all == null) { all = Read(FilePath(context)); }
            return all;
        }

        public static Playlist Find(Context context, long id) => All(context).FirstOrDefault(p => p.Id == id);

        public static Playlist Create(Context context, string name, string source = null)
        {
            var playlist = new Playlist { Id = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds(), Name = name, Source = source };
            All(context).Add(playlist);
            Save(context);
            return playlist;
        }

        public static void Rename(Context context, Playlist playlist, string name)
        {
            playlist.Name = name;
            Save(context);
        }

        public static void Delete(Context context, Playlist playlist)
        {
            All(context).Remove(playlist);
            DeletePickedCover(context, playlist);
            Save(context);
        }

        /// <summary>Where the image the user picked for a playlist is kept, as a downscaled copy.</summary>
        public static string CoverPath(Context context, Playlist playlist) =>
            Path.Combine(context.FilesDir.AbsolutePath, "playlist_covers", playlist.Id + ".jpg");

        // File.Delete throws when the folder is not there yet
        static void DeletePickedCover(Context context, Playlist playlist)
        {
            string path = CoverPath(context, playlist);
            if (File.Exists(path)) { File.Delete(path); }
        }

        public static bool HasCover(Context context, Playlist playlist) =>
            playlist.CoverSongId != 0 || File.Exists(CoverPath(context, playlist));

        /// <summary>Changes whenever the playlist's cover does, so nothing keeps showing the old one.</summary>
        public static string CoverKey(Context context, Playlist playlist) =>
            playlist.Id + ":" + playlist.CoverSongId + ":" + File.GetLastWriteTimeUtc(CoverPath(context, playlist)).Ticks;

        /// <summary>Uses a song's cover, or with 0 none at all; either way a picked image is dropped.</summary>
        public static void SetCoverSong(Context context, Playlist playlist, long songId)
        {
            DeletePickedCover(context, playlist);
            playlist.CoverSongId = songId;
            Save(context);
        }

        /// <summary>The image at CoverPath was just written: it is the cover now.</summary>
        public static void UsePickedCover(Context context, Playlist playlist)
        {
            playlist.CoverSongId = 0;
            Save(context);
        }

        /// <returns>How many songs were new to the playlist.</returns>
        public static int Add(Context context, Playlist playlist, IEnumerable<long> songIds)
        {
            int added = 0;
            foreach (long id in songIds)
            {
                if (playlist.SongIds.Contains(id)) { continue; }
                playlist.SongIds.Add(id);
                added++;
            }
            if (added > 0) { Save(context); }
            return added;
        }

        public static void Remove(Context context, Playlist playlist, long songId)
        {
            playlist.SongIds.Remove(songId);
            Save(context);
        }

        // by id, not position: ids of songs on an unmounted SD card are kept but not shown, so positions differ.
        public static void Move(Context context, Playlist playlist, long songId, long toPositionOfSongId)
        {
            int target = playlist.SongIds.IndexOf(toPositionOfSongId);
            if (target < 0 || !playlist.SongIds.Remove(songId)) { return; }
            playlist.SongIds.Insert(target, songId);
            Save(context);
        }

        /// <summary>The playlist's songs that are on the device now, in playlist order.</summary>
        public static List<Song> Songs(Context context, Playlist playlist)
        {
            if (playlist.SongIds.Count == 0) { return new List<Song>(); }
            // SongIds are longs, so interpolating them into the selection is safe
            var found = MediaLibrary.Query(context, $"_id IN ({string.Join(",", playlist.SongIds)})", null, allFolders: true);
            return found.OrderBy(s => playlist.SongIds.IndexOf(s.Id)).ToList();
        }

        static string FilePath(Context context) => Path.Combine(context.FilesDir.AbsolutePath, "playlists.json");

        static List<Playlist> Read(string path)
        {
            var result = new List<Playlist>();
            if (!File.Exists(path)) { return result; }
            try
            {
                var array = new JSONArray(File.ReadAllText(path));
                for (int i = 0; i < array.Length(); i++)
                {
                    var item = array.GetJSONObject(i);
                    var playlist = new Playlist { Id = item.GetLong("id"), Name = item.GetString("name"), CoverSongId = item.OptLong("cover", 0), Source = item.Has("source") ? item.GetString("source") : null };
                    var ids = item.GetJSONArray("songs");
                    for (int j = 0; j < ids.Length(); j++) { if (ids.GetLong(j) > 0) { playlist.SongIds.Add(ids.GetLong(j)); } } // older versions could save streamed songs, which have negative ids and never show
                    result.Add(playlist);
                }
            }
            catch (Exception ex)
            {
                // keep the unreadable file: the next save would otherwise overwrite the user's playlists for good
                Logger.Debug("playlists unreadable: " + ex.Message);
                File.Move(path, path + ".bad", true);
                result.Clear();
            }
            return result;
        }

        static void Save(Context context)
        {
            var array = new JSONArray();
            foreach (var playlist in All(context))
            {
                var ids = new JSONArray();
                foreach (long id in playlist.SongIds) { ids.Put(id); }
                array.Put(new JSONObject().Put("id", playlist.Id).Put("name", playlist.Name).Put("songs", ids).Put("cover", playlist.CoverSongId).Put("source", playlist.Source)); // Put leaves out a null
            }
            // write then rename, so a crash mid-write cannot lose the existing playlists
            string path = FilePath(context);
            File.WriteAllText(path + ".tmp", array.ToString());
            File.Move(path + ".tmp", path, true);
            Changed?.Invoke();
        }
    }
}
