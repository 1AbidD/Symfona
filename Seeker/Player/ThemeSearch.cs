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

using Android.App;
using Android.Content;
using Android.Widget;
using Common;
using Seeker.Helpers;
using Seeker.Services;
using MessagePack;
using Soulseek;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading;

namespace Seeker.Player
{
    /// <summary>Search results, pages from YouTube Music and the downloads, as the themes show them. Main thread only.</summary>
    internal sealed class ThemeSearch
    {
        public const int Youtube = 1;
        const int Soulseek = 0;
        const int TabSearch = 1, TabDownloads = 3;
        const int MaxFiles = 80, MaxFolders = 4, MinFolderFiles = 4;
        const int MaxPlaylists = 3, MaxAlbums = 3, FirstSongs = 4;
        const int MaxLoads = 200;
        const int SearchMs = 5000;
        const int SettleMs = 1200; // answers are gathered this long before the first ones show, so the best start on top
        const string PrefsName = "musicbay_player";
        const string SourceKey = "ui_source";
        static readonly string[] AudioTypes = { "flac", "wav", "aiff", "aif", "ape", "wv", "alac", "m4a", "mp3", "ogg", "opus", "aac", "wma" };
        const int LosslessTypes = 7; // the first ones above

        /// <summary>One file on offer, and how good an offer it is.</summary>
        sealed class Offer
        {
            public string User;
            public File File;
            public int Score;
        }

        /// <summary>The same song from everyone who has it; the best offer is the one that is downloaded.</summary>
        sealed class Found
        {
            public Offer Best;
            public int People;
            public ThemeRow Row;
        }

        readonly Activity activity;
        readonly ThemeScreen screen;
        readonly List<SearchResponse> answers = new List<SearchResponse>(); // from any thread, under its own lock
        readonly Dictionary<string, Found> files = new Dictionary<string, Found>();
        readonly Dictionary<string, TransferItem> transfers = new Dictionary<string, TransferItem>();
        List<ThemeRow> rows = new List<ThemeRow>(), loads = new List<ThemeRow>();
        CancellationTokenSource running;
        DateTime startedAt;
        string query = "", note = "";
        int status; // as Rust's Search.status
        bool ended;
        YtItem page;
        List<Song> pageSongs = new List<Song>();

        public int Source { get; private set; }

        public ThemeSearch(Activity activity, ThemeScreen screen)
        {
            (this.activity, this.screen) = (activity, screen);
            Source = activity.GetSharedPreferences(PrefsName, FileCreationMode.Private).GetInt(SourceKey, Soulseek);
        }

        string Text(int id) => activity.GetString(id);

        public void Resume()
        {
            // signed in meanwhile, or the history grew
            if (status == 4 && !SessionService.Instance.IsNotLoggedIn() && query != "") { Submit(query); }
            else if (query == "") { Submit(""); }
            Send();
        }

        public void SetSource(int source)
        {
            Source = source;
            activity.GetSharedPreferences(PrefsName, FileCreationMode.Private).Edit().PutInt(SourceKey, source).Apply();
            string asked = query;
            if (source == Youtube && screen.ExplainYoutube(() => Submit(asked), () => SetSource(Soulseek))) { return; }
            Submit(asked);
        }

        public void Submit(string text)
        {
            running?.Cancel();
            running = null;
            query = text.Trim();
            (status, note, ended) = (0, "", true);
            rows = new List<ThemeRow>();
            files.Clear();
            lock (answers) { answers.Clear(); }
            if (YtMusic.PlaylistFromLink(query) is string link)
            {
                OpenPage(new YtItem { Kind = YtKind.Playlist, BrowseId = link });
                query = "";
                screen.SetText("");
            }
            if (Source == Youtube) { if (query == "") { ShowHistory(); } else { SearchYoutube(); } }
            else if (Source == Soulseek && query != "") { SearchSoulseek(); }
            Send();
        }

        void Send() => ThemeEngine.Send("Search", (ref MessagePackWriter w) =>
        {
            w.WriteArrayHeader(5);
            w.Write((byte)Source);
            w.Write(query);
            w.Write((byte)status);
            w.Write(note);
            w.WriteArrayHeader(rows.Count);
            foreach (var r in rows) { ThemeEngine.Write(ref w, r); }
        });

        /// <summary>Brings the open tab up to date; a message that says nothing new is not sent.</summary>
        public void Refresh(int tab)
        {
            if (tab == TabDownloads) { ReadTransfers(); ShowLoads(); return; }
            if (tab != TabSearch) { return; }
            if (Source == Soulseek)
            {
                ReadTransfers();
                if (!ended || answers.Count > 0) { TakeAnswers(); }
            }
            foreach (var r in rows) { r.Update?.Invoke(r); }
            Send();
        }

        public void Use(string key, Func<ThemeRow, Action> what) => Run(rows, key, what);
        public void UseLoad(string key, Func<ThemeRow, Action> what) => Run(loads, key, what);

        void Run(List<ThemeRow> from, string key, Func<ThemeRow, Action> what)
        {
            var row = from.FirstOrDefault(r => r.Key == key);
            if (row == null) { return; }
            what(row)?.Invoke();
            Refresh(from == loads ? TabDownloads : TabSearch);
        }

        // ---- Soulseek ----

        async void SearchSoulseek()
        {
            if (SessionService.Instance.IsNotLoggedIn())
            {
                (status, note) = (4, Text(Resource.String.theme_soulseek_signin));
                return;
            }
            var mine = running = new CancellationTokenSource();
            (status, ended, startedAt) = (1, false, DateTime.UtcNow);
            string wanted = query;
            var options = new SearchOptions(responseLimit: PreferencesState.NumberSearchResults, searchTimeout: SearchMs, maximumPeerQueueLength: int.MaxValue,
                responseReceived: t => { lock (answers) { if (!mine.IsCancellationRequested) { answers.Add(t.Response); } } },
                responseFilter: r => !PreferencesState.FreeUploadSlotsOnly || r.HasFreeUploadSlot, filterResponses: true);
            var connected = new System.Threading.Tasks.TaskCompletionSource<bool>();
            bool failed = false;
            try
            {
                SessionService.Instance.RunWithReconnect(t => connected.TrySetResult(!t.IsFaulted), silent: true);
                if (!await connected.Task) { throw new InvalidOperationException("not connected"); }
                await SeekerState.SoulseekClient.SearchAsync(SearchQuery.FromText(wanted), options: options, scope: SearchScope.Network, cancellationToken: mine.Token);
            }
            catch (Exception ex)
            {
                Logger.Debug("theme search failed: " + ex.Message);
                failed = true;
            }
            activity.RunOnUiThread(() =>
            {
                if (running != mine || mine.IsCancellationRequested) { return; }
                ended = true;
                TakeAnswers();
                status = failed && rows.Count == 0 ? 3 : 2;
                Send();
            });
        }

        void TakeAnswers()
        {
            if (!ended && (DateTime.UtcNow - startedAt).TotalMilliseconds < SettleMs) { return; }
            SearchResponse[] fresh;
            lock (answers) { fresh = answers.ToArray(); answers.Clear(); }
            if (fresh.Length == 0) { return; }
            var added = new List<Found>();
            var folders = new List<(string User, string Folder, List<File> Files, int Score)>();
            foreach (var answer in fresh)
            {
                var songs = answer.Files.Where(f => TypeOf(f) >= 0).ToList();
                foreach (var file in songs)
                {
                    var offer = new Offer { User = answer.Username, File = file, Score = Score(answer, file) };
                    string title = TitleOf(file.Filename);
                    string key = MediaLibrary.SearchKey(title);
                    if (!files.TryGetValue(key, out var found))
                    {
                        files[key] = found = new Found { Best = offer, Row = new ThemeRow { Key = "f" + files.Count, Title = title } };
                        added.Add(found);
                    }
                    found.People++;
                    // never swapped once it is being downloaded, or the row would speak of another file
                    if (offer.Score > found.Best.Score && !transfers.ContainsKey(KeyOf(found.Best.User, found.Best.File.Filename))) { found.Best = offer; }
                }
                foreach (var folder in songs.GroupBy(f => FolderOf(f.Filename)).Where(g => g.Count() >= MinFolderFiles))
                {
                    folders.Add((answer.Username, folder.Key, folder.ToList(), Score(answer, folder.First())));
                }
            }
            // rows on screen keep their place: only what is new is sorted, and it goes below
            var words = MediaLibrary.SearchKey(query).Split(' ', StringSplitOptions.RemoveEmptyEntries);
            int Fits(Found f) { string t = MediaLibrary.SearchKey(f.Row.Title); return words.Count(t.Contains); }
            bool first = rows.Count == 0;
            foreach (var f in added.OrderByDescending(Fits).ThenByDescending(f => f.People).ThenByDescending(f => f.Best.Score).Take(Math.Max(0, MaxFiles - rows.Count)))
            {
                Describe(f);
                rows.Add(f.Row);
            }
            if (first)
            {
                // whole albums, after the first few songs
                var best = folders.GroupBy(f => MediaLibrary.SearchKey(LastPart(f.Folder))).Select(g => g.OrderByDescending(f => f.Score).First())
                    .OrderByDescending(f => words.Count(MediaLibrary.SearchKey(f.Folder).Contains)).ThenByDescending(f => f.Score).Take(MaxFolders);
                rows.InsertRange(Math.Min(FirstSongs, rows.Count), best.Select((f, i) => FolderRow("d" + i, f.User, f.Folder, f.Files)).ToList());
            }
            foreach (var f in files.Values) { Describe(f); }
        }

        void Describe(Found found)
        {
            var file = found.Best.File;
            var row = found.Row;
            row.Sub = Join(LastPart(FolderOf(file.Filename)), Quality(file), Megabytes(file.Size));
            row.Ms = (file.Length ?? 0) * 1000L;
            row.Megabytes = file.Size / 1_000_000f;
            row.Get = row.Open = () =>
            {
                var item = transfers.GetValueOrDefault(KeyOf(found.Best.User, file.Filename));
                if (item == null) { Download(found.Best.User, new List<File> { file }); } else { UseTransfer(item); }
            };
            row.More = () => screen.Menu(
                (Text(Resource.String.theme_download_from) + " " + found.Best.User, row.Get));
            row.Update = r => Show(r, transfers.GetValueOrDefault(KeyOf(found.Best.User, file.Filename)));
        }

        ThemeRow FolderRow(string key, string user, string folder, List<File> inside)
        {
            long size = inside.Sum(f => f.Size);
            void Ask() => new Google.Android.Material.Dialog.MaterialAlertDialogBuilder(activity)
                .SetTitle(LastPart(folder))
                .SetMessage(string.Join("\n", inside.Select(f => TitleOf(f.Filename))))
                .SetPositiveButton(Resource.String.stream_download_all, (s, e) => Download(user, inside))
                .SetNegativeButton(Android.Resource.String.Cancel, (s, e) => { })
                .Show();
            return new ThemeRow
            {
                Key = key, Title = LastPart(folder), Megabytes = size / 1_000_000f,
                Sub = Join(Text(Resource.String.theme_folder), activity.Resources.GetQuantityString(Resource.Plurals.song_count, inside.Count, inside.Count), Quality(inside[0]), Megabytes(size)),
                Open = Ask, Get = Ask,
                Update = r =>
                {
                    var items = inside.Select(f => transfers.GetValueOrDefault(KeyOf(user, f.Filename))).Where(t => t != null).ToList();
                    r.Part = items.Sum(t => t.GetProgressForPresentation()) / 100f / inside.Count;
                    r.State = items.Count == 0 ? RowState.Get : items.Count == inside.Count && items.All(Finished) ? RowState.Have
                        : items.Any(Active) ? RowState.Busy : items.Any(t => t.Failed) ? RowState.Failed : RowState.Get;
                },
            };
        }

        static void Download(string user, List<File> files)
        {
            var infos = files.Select(f => new FullFileInfo
            {
                FullFileName = f.Filename, Size = f.Size, Depth = 1, wasFilenameLatin1Decoded = f.IsLatin1Decoded, wasFolderLatin1Decoded = f.IsDirectoryLatin1Decoded,
            }).ToArray();
            SessionService.Instance.RunWithReconnect(() => DownloadService.Instance.EnqueueFilesFireAndForget(infos, false, user));
        }

        static int TypeOf(File f) => Array.IndexOf(AudioTypes, (string.IsNullOrEmpty(f.Extension) ? System.IO.Path.GetExtension(f.Filename) : f.Extension).TrimStart('.').ToLowerInvariant());

        static int Score(SearchResponse from, File f)
        {
            int quality = TypeOf(f) < LosslessTypes ? 300 : f.BitRate >= 320 ? 220 : f.BitRate >= 192 ? 120 : 0;
            return (from.HasFreeUploadSlot ? 1000 : 0) + quality + Math.Min(from.UploadSpeed / 10_000, 200) - Math.Min(from.QueueLength, 200);
        }

        static string Quality(File f)
        {
            string type = AudioTypes[Math.Max(0, TypeOf(f))].ToUpperInvariant();
            return TypeOf(f) < LosslessTypes || !(f.BitRate > 0) ? type : type + " " + f.BitRate;
        }

        static string Megabytes(long bytes) => Math.Max(1, (int)Math.Round(bytes / 1_000_000.0)) + " MB";
        static string Join(params string[] parts) => string.Join(", ", parts.Where(p => !string.IsNullOrEmpty(p)));
        static string KeyOf(string user, string file) => user + "\n" + file;
        static string LastPart(string path) => path.Substring(path.LastIndexOf('\\') + 1);
        static string FolderOf(string path) => path.LastIndexOf('\\') is int i and > 0 ? path.Substring(0, i) : "";

        // "03 - Some_Song.flac" reads "Some Song"
        static string TitleOf(string path)
        {
            string name = System.IO.Path.GetFileNameWithoutExtension(LastPart(path)).Replace('_', ' ').Trim();
            string bare = Regex.Replace(name, @"^\d{1,3}(-\d{1,2})?\s*[-.)]*\s+", "");
            return bare == "" ? name : bare;
        }

        // ---- transfers ----

        void ReadTransfers()
        {
            transfers.Clear();
            var all = TransferItems.TransferItemManagerDL?.AllTransferItems;
            if (all == null) { return; }
            lock (all) { foreach (var t in all) { transfers[KeyOf(t.Username, t.FullFilename)] = t; } }
        }

        static bool Finished(TransferItem t) => t.State.HasFlag(TransferStates.Succeeded);
        static bool Active(TransferItem t) => !Finished(t) && !t.Failed && !t.State.HasFlag(TransferStates.Cancelled) && !t.State.HasFlag(TransferStates.Completed);

        static void Show(ThemeRow row, TransferItem item)
        {
            row.Part = item == null ? 0 : item.GetProgressForPresentation() / 100f;
            row.State = item == null ? RowState.Get : Finished(item) ? RowState.Have : Active(item) ? RowState.Busy : item.Failed ? RowState.Failed : RowState.Get;
        }

        void UseTransfer(TransferItem item)
        {
            if (Finished(item)) { screen.PlayFile(TitleOf(item.FullFilename)); }
            else if (Active(item)) { TransferState.CancelAndRemoveToken(item); }
            else { SessionService.Instance.RunWithReconnect(() => DownloadService.Instance.RetryDownloadItem(item)); }
        }

        void ShowLoads()
        {
            var list = new List<ThemeRow>();
            if (StreamDownloads.Running)
            {
                void Stop() => screen.Menu((activity.GetString(Android.Resource.String.Cancel), StreamDownloads.Cancel));
                list.Add(new ThemeRow
                {
                    Key = "stream", Title = StreamDownloads.Current, Part = StreamDownloads.Part, State = RowState.Busy, Open = Stop, Get = Stop,
                    Sub = Text(Resource.String.stream_source) + ", " + activity.GetString(Resource.String.theme_of, Math.Min(StreamDownloads.Done + 1, StreamDownloads.Total), StreamDownloads.Total),
                });
            }
            foreach (var t in transfers.Values.OrderByDescending(t => t.DateAdded).Take(MaxLoads))
            {
                var row = new ThemeRow { Key = "t" + KeyOf(t.Username, t.FullFilename).Replace('\n', '/').Replace('\t', ' '), Title = TitleOf(t.FullFilename), Megabytes = t.Size / 1_000_000f };
                Show(row, t);
                row.Sub = row.State == RowState.Failed ? Text(Resource.String.theme_load_failed)
                    : row.State == RowState.Busy && !t.State.HasFlag(TransferStates.InProgress) ? Text(Resource.String.theme_waiting)
                    : Join(t.FolderName, Megabytes(t.Size));
                // the row itself does nothing to a running download: only its button cancels
                row.Open = () => { if (!Active(t)) { UseTransfer(t); } };
                row.Get = () => UseTransfer(t);
                list.Add(row);
            }
            loads = list;
            string said = StreamDownloads.Running ? "" : StreamDownloads.Message ?? "";
            ThemeEngine.Send("Loads", (ref MessagePackWriter w) =>
            {
                w.WriteArrayHeader(2);
                w.WriteArrayHeader(loads.Count);
                foreach (var r in loads) { ThemeEngine.Write(ref w, r); }
                w.Write(said);
            });
        }

        // ---- YouTube Music ----

        async void ShowHistory()
        {
            var mine = running = new CancellationTokenSource();
            var songs = StreamHistory.All(activity);
            var albums = StreamHistory.Albums(activity).Take(MaxAlbums);
            void Reload() { if (query == "") { Submit(""); } }
            (string, Action) Remove(Action run) => (Text(Resource.String.stream_history_remove), () => { run(); Reload(); });
            rows = SongRows(songs, 0);
            foreach (var (row, song) in rows.Zip(songs)) { row.More = () => screen.SongMenu(song, Remove(() => StreamHistory.Remove(activity, song))); }
            rows.AddRange(albums.Select((a, i) =>
            {
                var row = PageRow("a" + i, a);
                row.More = () => screen.Menu(Remove(() => StreamHistory.RemoveAlbum(activity, a)));
                return row;
            }));
            if (rows.Count > 0) { rows.Add(new ThemeRow { Key = "clear", Title = Text(Resource.String.stream_history_clear), State = RowState.Page, Open = () => StreamHistory.ConfirmClear(activity, Reload) }); }
            status = rows.Count == 0 ? 0 : 2;
            if (!YtAccount.SignedIn) { return; }
            try
            {
                var lists = await YtMusic.LibraryPlaylistsAsync(mine.Token);
                if (running != mine) { return; }
                rows.InsertRange(0, lists.Select((p, i) => PageRow("p" + i, p)));
                status = 2;
                Send();
            }
            catch (Exception ex) { Logger.Debug("playlists of the account failed: " + ex.Message); } // what is on screen stays
        }

        async void SearchYoutube()
        {
            var mine = running = new CancellationTokenSource();
            status = 1;
            try
            {
                var songs = YtMusic.SearchAsync(query, YtKind.Song, mine.Token);
                var videos = YtMusic.SearchAsync(query, YtKind.Video, mine.Token);
                var lists = YtMusic.SearchAsync(query, YtKind.Playlist, mine.Token);
                var albums = YtMusic.SearchAsync(query, YtKind.Album, mine.Token);
                await System.Threading.Tasks.Task.WhenAll(songs, videos, lists, albums);
                if (running != mine) { return; }
                rows = SongRows(songs.Result.Select(Song.FromStream).ToList(), 0);
                var clips = SongRows(videos.Result.Select(Song.FromStream).ToList(), rows.Count, "Video");
                rows.InsertRange(Math.Min(FirstSongs, rows.Count), clips.Take(FirstSongs)
                    .Concat(lists.Result.Take(MaxPlaylists).Select((p, i) => PageRow("p" + i, p)))
                    .Concat(albums.Result.Take(MaxAlbums).Select((a, i) => PageRow("a" + i, a))));
                rows.AddRange(clips.Skip(FirstSongs));
                status = 2;
            }
            catch (Exception ex)
            {
                if (running != mine) { return; }
                Logger.Debug("YouTube Music search failed: " + ex.Message);
                status = 3;
            }
            Refresh(TabSearch);
        }

        List<ThemeRow> SongRows(List<Song> songs, int from, string kind = null)
        {
            screen.Know(songs);
            return songs.Select((song, i) => new ThemeRow
            {
                Key = "s" + (from + i), Title = song.Title, Sub = Join(kind, song.Artist, song.Album), Ms = song.DurationMs, Art = ThemeScreen.SongArt(song),
                Open = () => Playback.Play(activity, songs, i),
                Get = () => StreamDownloads.Start(activity, new[] { song }),
                More = () => screen.SongMenu(song),
                Update = r =>
                {
                    bool current = StreamDownloads.IsCurrent(song.StreamId);
                    r.State = current || (StreamDownloads.Running && StreamDownloads.Waiting().Contains(song.StreamId)) ? RowState.Busy : screen.OnPhone(song) ? RowState.Have : RowState.Get;
                    r.Part = current ? StreamDownloads.Part : 0;
                },
            }).ToList();
        }

        ThemeRow PageRow(string key, YtItem item) => new ThemeRow
        {
            Key = key, Title = item.Title, State = RowState.Page, Art = ThemeScreen.UrlArt(item.ThumbUrl), Open = () => OpenPage(item),
            Sub = Join(item.Kind == YtKind.Playlist ? "Playlist" : "Album", item.Artist),
        };

        async void OpenPage(YtItem item)
        {
            if (item.Kind == YtKind.Album) { StreamHistory.AddAlbum(activity, item); }
            page = item;
            pageSongs = new List<Song>();
            SendPage(1);
            ThemeEngine.Go("remote");
            int result = 2;
            try
            {
                var (title, found) = await YtMusic.SongsAsync(item.BrowseId);
                if (page != item) { return; }
                if (string.IsNullOrEmpty(item.Title)) { item.Title = title; } // opened from a pasted link
                // album pages often leave the artist off each track; the album's artist is theirs too
                if (item.Kind == YtKind.Album) { foreach (var song in found.Where(s => s.Artist == "")) { song.Artist = item.Artist; } }
                pageSongs = found.Select(Song.FromStream).ToList();
                screen.Know(pageSongs);
            }
            catch (Exception ex)
            {
                if (page != item) { return; }
                Logger.Debug("YouTube Music page failed: " + ex.Message);
                result = 3;
            }
            SendPage(result);
        }

        void SendPage(int state) => ThemeEngine.Send("Remote", (ref MessagePackWriter w) =>
        {
            w.WriteArrayHeader(7);
            w.Write(page.BrowseId);
            w.Write(page.Title ?? "");
            w.Write(page.Artist ?? "");
            w.Write(ThemeScreen.UrlArt(page.ThumbUrl));
            w.Write(page.Kind == YtKind.Playlist);
            w.Write((byte)state);
            w.WriteArrayHeader(pageSongs.Count);
            foreach (var s in pageSongs) { ThemeEngine.Write(ref w, s, ThemeScreen.SongArt(s)); }
        });

        public void DownloadPage()
        {
            if (page == null || pageSongs.Count == 0) { return; }
            if (page.Kind == YtKind.Playlist) { StreamDownloads.Start(activity, pageSongs, page.Title, page.BrowseId); }
            else { StreamDownloads.Start(activity, pageSongs); }
        }
    }
}
