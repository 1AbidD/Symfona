/*
 * Copyright (c) 2026 Arsen
 * Copyright (c) 2026 MusicBay contributors
 * Modified: a refusal by YouTube or a lost connection ends the batch
 * Copyright (c) 2027 Symfona contributors
 * Modified: a batch can become a playlist, runs in a service, can be cancelled, shows its progress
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

using Android;
using Android.App;
using Android.Content;
using Android.Content.PM;
using Android.Media;
using Android.Provider;
using Android.Widget;
using AndroidX.Core.App;
using AndroidX.Core.Content;
using Google.Android.Material.Dialog;
using Seeker.Helpers;
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Threading.Tasks;

namespace Seeker.Player
{
    /// <summary>
    /// Saves streamed songs as tagged audio files in Music/Symfona/&lt;Artist&gt; - &lt;Album&gt;, one folder per album,
    /// so the library shows them as albums. One song at a time, with progress in a notification. A batch can become a playlist.
    /// </summary>
    internal static class StreamDownloads
    {
        const string ChannelId = "musicbay_stream_downloads";
        public const int NotificationId = 113;
        const int ResultNotificationId = 114; // its own, as the progress one leaves with the service
        const long BytesPerMs = 16; // AAC at about 128 kbps
        const string PrefsName = "musicbay_stream";
        const string WarnedKey = "download_warned";
        const string Root = "Symfona";

        static readonly object gate = new object();
        /// <summary>The playlist a batch becomes. It is made with its first saved song, so a failed batch leaves no empty one.</summary>
        sealed class Target
        {
            public string Name, Source;
            public long Id;
        }

        static readonly Queue<(Song Song, Target Into)> queue = new Queue<(Song Song, Target Into)>();
        static readonly HashSet<Target> targets = new HashSet<Target>();
        static readonly HttpClient http = new HttpClient { Timeout = TimeSpan.FromSeconds(20) };
        static bool running;
        static int done, total;
        static string current, currentId, message;
        static volatile float part;

        /// <summary>Raised on the main thread whenever the progress below changes.</summary>
        public static event Action Changed;
        public static int Done => done;
        public static int Total => total;
        /// <summary>The song being downloaded, or null when idle.</summary>
        public static string Current => current;
        /// <summary>The result of the last batch, shown for a few seconds after it ends; null otherwise.</summary>
        public static string Message => message;

        static readonly Android.OS.Handler main = new Android.OS.Handler(Android.OS.Looper.MainLooper);

        static void Raise() => main.Post(() => Changed?.Invoke());

        public static bool Running => running;

        /// <summary>How much of the current song has arrived, 0 to 1.</summary>
        public static float Part => part;

        /// <summary>The ids of the songs still to come, the current one included.</summary>
        public static HashSet<string> Waiting()
        {
            lock (gate)
            {
                var ids = queue.Where(q => q.Song.StreamId != null).Select(q => q.Song.StreamId).ToHashSet();
                if (running && currentId != null) { ids.Add(currentId); }
                return ids;
            }
        }
        public static bool IsCurrent(string id) => running && currentId == id;

        /// <summary>Downloads the queue as it is now and makes it a playlist named after today.</summary>
        public static void StartQueue(Activity activity)
        {
            var songs = Playback.Queue.ToList();
            string date = Android.Text.Format.DateFormat.GetMediumDateFormat(activity).Format(new Java.Util.Date());
            // the same queue again fills the same playlist, a different one on the same day gets its own
            string ids = string.Join(",", songs.Select(s => s.StreamId ?? s.Id.ToString()));
            string source = "queue:" + Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(System.Text.Encoding.UTF8.GetBytes(ids)));
            Start(activity, songs, activity.GetString(Resource.String.queue_playlist_name, date), source);
        }

        /// <summary>
        /// Queues songs for download, after a one-time note on what may be downloaded. With a playlist name they also become that
        /// playlist, in this order; songs already on the phone join it as they are.
        /// </summary>
        public static void Start(Activity activity, IReadOnlyCollection<Song> songs, string playlistName = null, string source = null)
        {
            var streamed = songs.Where(s => s.StreamId != null).ToList();
            if (streamed.Count == 0) { return; }
            var into = playlistName == null ? null : new Target { Name = playlistName, Source = source };
            var wanted = (into == null ? streamed : songs).Select(s => (s, into)).ToList();
            // before Android 10 the Music folder is written directly, which needs the storage permission
            if (!OperatingSystem.IsAndroidVersionAtLeast(29) && ContextCompat.CheckSelfPermission(activity, Manifest.Permission.WriteExternalStorage) != Permission.Granted)
            {
                ActivityCompat.RequestPermissions(activity, new[] { Manifest.Permission.WriteExternalStorage }, 0);
                Toast.MakeText(activity, Resource.String.stream_download_permission, ToastLength.Long).Show();
                return;
            }
            var prefs = activity.GetSharedPreferences(PrefsName, FileCreationMode.Private);
            bool warned = prefs.GetBoolean(WarnedKey, false);
            if (warned && into == null) { Enqueue(activity, wanted); return; }
            var text = new List<string>();
            if (into != null)
            {
                long megabytes = Math.Max(1, streamed.Sum(s => s.DurationMs) * BytesPerMs / 1_000_000);
                text.Add(activity.Resources.GetQuantityString(Resource.Plurals.stream_download_as_playlist, streamed.Count, streamed.Count, megabytes, playlistName));
            }
            if (!warned) { text.Add(activity.GetString(Resource.String.stream_download_message)); }
            new MaterialAlertDialogBuilder(activity)
                .SetTitle(Resource.String.stream_download_title)
                .SetMessage(string.Join("\n\n", text))
                .SetPositiveButton(Resource.String.stream_download, (s, e) =>
                {
                    prefs.Edit().PutBoolean(WarnedKey, true).Apply();
                    Enqueue(activity, wanted);
                })
                .SetNegativeButton(Android.Resource.String.Cancel, (s, e) => { })
                .Show();
        }

        /// <summary>Drops what is still waiting. The song being saved finishes; what was saved stays.</summary>
        public static void Cancel()
        {
            lock (gate)
            {
                total -= queue.Count;
                queue.Clear();
            }
            Raise();
        }

        static void Enqueue(Context context, List<(Song Song, Target Into)> songs)
        {
            var app = context.ApplicationContext;
            lock (gate)
            {
                foreach (var song in songs) { queue.Enqueue(song); }
                targets.Add(songs[0].Into);
                total += songs.Count;
                message = null;
                if (running) { Raise(); return; }
                running = true;
            }
            Raise();
            Toast.MakeText(context, context.Resources.GetQuantityString(Resource.Plurals.stream_downloading, songs.Count, songs.Count), ToastLength.Short).Show();
            CommonHelpers.CreateNotificationChannel(app, ChannelId, app.GetString(Resource.String.stream_download_channel));
            // keeps the process and the processor going with the screen off; a whole playlist takes a while
            try { app.StartService(new Intent(app, typeof(StreamDownloadService))); }
            catch (Java.Lang.IllegalStateException) { } // the app just went to the background: download without it
            Task.Run(() => Run(app));
        }

        static async Task Run(Context context)
        {
            int failed = 0, down = 0;
            while (true)
            {
                Song song;
                Target into;
                lock (gate)
                {
                    if (queue.Count == 0)
                    {
                        running = false;
                        message = Finish(context, done, failed, down, targets.Count == 1 ? targets.First() : null);
                        done = total = 0;
                        targets.Clear();
                        context.StopService(new Intent(context, typeof(StreamDownloadService)));
                        current = currentId = null;
                        Raise();
                        main.PostDelayed(() => { if (!running) { message = null; Changed?.Invoke(); } }, 4000);
                        return;
                    }
                    (song, into) = queue.Dequeue();
                    current = song.Title;
                    currentId = song.StreamId;
                    part = 0;
                }
                Raise();
                Show(context, NotificationId, Progress(context));
                try
                {
                    long id = song.StreamId == null ? song.Id : await Save(context, song);
                    if (into != null && id > 0) { main.Post(() => AddTo(context, into, id)); }
                }
                catch (Exception ex)
                {
                    failed++;
                    Logger.Debug("stream download failed for " + song.Title + ": " + ex.Message);
                    int why = PlayerService.StreamsDown(ex);
                    if (why != 0)
                    {
                        down = why;
                        lock (gate)
                        {
                            failed += queue.Count;
                            done += queue.Count;
                            queue.Clear();
                        }
                    }
                }
                lock (gate) { done++; }
                Raise();
            }
        }

        // on the main thread, like everything that touches Playlists
        static void AddTo(Context context, Target into, long songId)
        {
            if (into.Id == 0)
            {
                var all = Playlists.All(context);
                var playlist = all.FirstOrDefault(p => p.Source == into.Source);
                if (playlist == null)
                {
                    string name = into.Name;
                    for (int n = 2; all.Any(p => p.Name == name); n++) { name = into.Name + " " + n; }
                    playlist = Playlists.Create(context, name, into.Source);
                }
                into.Id = playlist.Id;
                into.Name = playlist.Name;
            }
            var target = Playlists.Find(context, into.Id);
            if (target != null) { Playlists.Add(context, target, new[] { songId }); } // null: deleted while downloading
        }

        /// <returns>The song's id in the phone's media store, or 0 when it is not known yet.</returns>
        static async Task<long> Save(Context context, Song song)
        {
            string folder = Clean(string.Join(" - ", new[] { song.Artist, song.Album }.Where(p => !string.IsNullOrWhiteSpace(p))));
            if (folder.Length == 0) { folder = "YouTube Music"; }
            var manifest = await PlayerService.Youtube.Videos.Streams.GetManifestAsync(song.StreamId);
            var audio = PlayerService.BestAudio(manifest);
            bool mp4 = audio.Container == YoutubeExplode.Videos.Streams.Container.Mp4;
            string name = Clean(song.Title) + (mp4 ? ".m4a" : ".webm");
            long existing = Find(context, folder, name);
            if (existing > 0) { return existing; }

            string temp = Path.Combine(context.CacheDir.AbsolutePath, Guid.NewGuid().ToString("N") + (mp4 ? ".m4a" : ".webm"));
            try
            {
                await PlayerService.Youtube.Videos.Streams.DownloadAsync(audio, temp, new Arrived());
                if (mp4) { await Tag(temp, song); } // the library reads title, artist, album and cover from these tags
                return await Publish(context, temp, folder, name, mp4 ? "audio/mp4" : "audio/webm");
            }
            finally
            {
                File.Delete(temp);
            }
        }

        sealed class Arrived : IProgress<double>
        {
            public void Report(double value) => part = (float)value;
        }

        static async Task Tag(string path, Song song)
        {
            byte[] cover = null;
            if (song.ArtUrl != null)
            {
                try { cover = await http.GetByteArrayAsync(song.ArtUrl); }
                catch (Exception) { } // a song without its cover is still worth keeping
            }
            using var file = TagLib.File.Create(path);
            file.Tag.Title = song.Title;
            file.Tag.Performers = new[] { song.Artist };
            file.Tag.AlbumArtists = new[] { song.Artist };
            file.Tag.Album = song.Album;
            string mime = cover == null || cover.Length < 4 ? null
                : cover[0] == 0xFF && cover[1] == 0xD8 ? "image/jpeg"
                : cover[0] == 0x89 && cover[1] == 0x50 ? "image/png"
                : null; // WebP and others are not valid MP4 cover art
            if (mime != null)
            {
                file.Tag.Pictures = new TagLib.IPicture[] { new TagLib.Picture(new TagLib.ByteVector(cover)) { Type = TagLib.PictureType.FrontCover, MimeType = mime } };
            }
            file.Save();
        }

        static string RelativeDir(string folder) => Android.OS.Environment.DirectoryMusic + "/" + Root + "/" + folder + "/";

        static long Find(Context context, string folder, string name)
        {
            string where = MediaStore.IMediaColumns.RelativePath + "=? AND " + MediaStore.IMediaColumns.DisplayName + "=?";
            var args = new[] { RelativeDir(folder), name };
            if (!OperatingSystem.IsAndroidVersionAtLeast(29))
            {
                where = MediaStore.IMediaColumns.Data + "=?";
#pragma warning disable CS0618 // the public folder path is the only option before scoped storage
                args = new[] { Path.Combine(Android.OS.Environment.GetExternalStoragePublicDirectory(Android.OS.Environment.DirectoryMusic).AbsolutePath, Root, folder, name) };
#pragma warning restore CS0618
                if (!File.Exists(args[0])) { return 0; }
            }
            using var cursor = context.ContentResolver.Query(MediaStore.Audio.Media.ExternalContentUri, new[] { "_id" }, where, args, null);
            return cursor != null && cursor.MoveToFirst() ? cursor.GetLong(0) : 0;
        }

        static async Task<long> Publish(Context context, string temp, string folder, string name, string mime)
        {
            if (!OperatingSystem.IsAndroidVersionAtLeast(29))
            {
#pragma warning disable CS0618 // the public folder path is the only option before scoped storage
                string dir = Path.Combine(Android.OS.Environment.GetExternalStoragePublicDirectory(Android.OS.Environment.DirectoryMusic).AbsolutePath, Root, folder);
#pragma warning restore CS0618
                Directory.CreateDirectory(dir);
                string target = Path.Combine(dir, name);
                File.Copy(temp, target, true);
                var scanned = new ScanResult();
                MediaScannerConnection.ScanFile(context, new[] { target }, new[] { mime }, scanned);
                await Task.WhenAny(scanned.Id.Task, Task.Delay(10_000));
                return scanned.Id.Task.IsCompleted ? scanned.Id.Task.Result : 0;
            }
            var values = new ContentValues();
            values.Put(MediaStore.IMediaColumns.DisplayName, name);
            values.Put(MediaStore.IMediaColumns.MimeType, mime);
            values.Put(MediaStore.IMediaColumns.RelativePath, RelativeDir(folder));
            values.Put(MediaStore.IMediaColumns.IsPending, 1); // hidden from other apps until the file is complete
            var resolver = context.ContentResolver;
            var uri = resolver.Insert(MediaStore.Audio.Media.GetContentUri(MediaStore.VolumeExternalPrimary), values)
                ?? throw new IOException("MediaStore refused the file");
            try
            {
                using (var output = resolver.OpenOutputStream(uri))
                using (var input = File.OpenRead(temp))
                {
                    input.CopyTo(output);
                }
                values.Clear();
                values.Put(MediaStore.IMediaColumns.IsPending, 0);
                resolver.Update(uri, values, null, null);
                return ContentUris.ParseId(uri);
            }
            catch
            {
                resolver.Delete(uri, null, null); // no half-written songs in the library
                throw;
            }
        }

        static string Clean(string text)
        {
            var invalid = Path.GetInvalidFileNameChars().Concat(new[] { '/', '\\', ':', '*', '?', '"', '<', '>', '|' }).ToHashSet();
            string cleaned = new string((text ?? "").Select(c => invalid.Contains(c) ? '_' : c).ToArray()).Trim().TrimEnd('.');
            return cleaned.Length > 100 ? cleaned.Substring(0, 100) : cleaned;
        }

        sealed class ScanResult : Java.Lang.Object, MediaScannerConnection.IOnScanCompletedListener
        {
            public readonly TaskCompletionSource<long> Id = new TaskCompletionSource<long>();
            public void OnScanCompleted(string path, Android.Net.Uri uri) => Id.TrySetResult(uri == null ? 0 : ContentUris.ParseId(uri));
        }

        public static Notification Progress(Context context)
        {
            var cancel = PendingIntent.GetService(context, 0, new Intent(context, typeof(StreamDownloadService)).SetAction(StreamDownloadService.ActionCancel), PendingIntentFlags.Immutable);
#pragma warning disable CS0618 // the icon constructor needs API 23 and an Icon; the system draws no icon here anyway
            return Builder(context).SetContentTitle(context.GetString(Resource.String.stream_download_title))
                .SetContentText(context.GetString(Resource.String.stream_download_progress, done + 1, total, current))
                .SetProgress(total, done, false).SetOngoing(true)
                .AddAction(0, context.GetString(Android.Resource.String.Cancel), cancel).Build();
#pragma warning restore CS0618
        }

        static string Finish(Context context, int count, int failed, int down, Target into)
        {
            string text = failed == 0
                ? context.GetString(Resource.String.stream_download_done, count - failed)
                : context.GetString(Resource.String.stream_download_done_failed, count - failed, failed);
            if (into != null && count > failed) { text = context.GetString(Resource.String.stream_download_playlist_done, into.Name, text); }
            if (down != 0) { text += ". " + context.GetString(down); }
            Show(context, ResultNotificationId, Builder(context).SetContentTitle(context.GetString(Resource.String.stream_download_title)).SetContentText(text).SetStyle(new Notification.BigTextStyle().BigText(text)).SetAutoCancel(true).Build());
            return text;
        }

        static Notification.Builder Builder(Context context)
        {
#pragma warning disable CS0618 // the channel constructor needs API 26; minSdk is 23
            var builder = OperatingSystem.IsAndroidVersionAtLeast(26) ? new Notification.Builder(context, ChannelId) : new Notification.Builder(context);
#pragma warning restore CS0618
            return builder.SetSmallIcon(Resource.Drawable.ic_stat_soulseekicontransparent).SetOnlyAlertOnce(true);
        }

        static void Show(Context context, int id, Notification notification)
        {
            try { ((NotificationManager)context.GetSystemService(Context.NotificationService)).Notify(id, notification); }
            catch (Java.Lang.SecurityException) { } // notifications turned off: the files still arrive in the library
        }
    }
}
