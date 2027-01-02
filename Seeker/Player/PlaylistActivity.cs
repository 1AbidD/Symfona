/*
 * Copyright (c) 2026 Arsen
 * Copyright (c) 2026 MusicBay contributors
 * Modified: the playlist cover: a song's cover, an image the user picks, or none
 * Copyright (c) 2027 Symfona contributors
 * Modified: songs can be copied to another playlist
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

using Android.App;
using Android.Content;
using Android.OS;
using Android.Views;
using Android.Widget;
using AndroidX.RecyclerView.Widget;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;

namespace Seeker.Player
{
    // shortcut: no mini player on this screen, playing opens Now Playing instead. Share the strip across activities if it gets in the way.
    /// <summary>One playlist: play or shuffle it, reorder by long-press drag, remove songs, rename or delete.</summary>
    [Activity(Label = "@string/app_name", Theme = "@style/AppTheme.NoActionBar", Exported = false, ParentActivity = typeof(MainActivity))]
    public class PlaylistActivity : ThemeableActivity
    {
        public const string ExtraId = "playlist_id";
        const int MenuRename = 1;
        const int MenuDelete = 2;
        const int MenuSpeed = 3;
        const int MenuCopy = 5;
        const int MenuCover = 4;
        const int PickCoverRequest = 7311;

        Playlist playlist;
        List<Song> songs = new List<Song>();
        RecyclerView list;
        TextView name, detail, empty;
        ImageView cover;
        View playButton, shuffleButton;

        protected override void OnCreate(Bundle savedInstanceState)
        {
            base.OnCreate(savedInstanceState);
            SetContentView(Resource.Layout.activity_playlist);
            playlist = Playlists.Find(this, Intent.GetLongExtra(ExtraId, -1));
            if (playlist == null) { Finish(); return; }

            name = FindViewById<TextView>(Resource.Id.playlist_name);
            detail = FindViewById<TextView>(Resource.Id.playlist_detail);
            empty = FindViewById<TextView>(Resource.Id.playlist_empty);
            cover = FindViewById<ImageView>(Resource.Id.playlist_cover);
            list = FindViewById<RecyclerView>(Resource.Id.playlist_list);
            list.SetLayoutManager(new LinearLayoutManager(this));
            list.AddItemDecoration(new InsetDivider(this));
            new ItemTouchHelper(new Reorder(this)).AttachToRecyclerView(list);

            playButton = FindViewById(Resource.Id.playlist_play);
            shuffleButton = FindViewById(Resource.Id.playlist_shuffle);
            playButton.Click += (s, e) => { Playback.Shuffle = false; PlayFrom(0); };
            shuffleButton.Click += (s, e) => { Playback.Shuffle = true; PlayFrom(new Random().Next(songs.Count)); };
            FindViewById(Resource.Id.playlist_back).Click += (s, e) => Finish();
            FindViewById(Resource.Id.playlist_more).Click += (s, e) => ShowMenu((View)s);
        }

        protected override void OnResume()
        {
            base.OnResume();
            if (playlist == null) { return; }
            songs = Playlists.Songs(this, playlist);
            list.SetAdapter(new SongAdapter(songs, PlayFrom, position => songs[position].Id == Playback.Current?.Id, Resource.Layout.row_song,
                (anchor, position) => SongActions.ShowMenu(this, anchor, songs[position], () => Remove(position))));
            RefreshHeader();
        }

        void RefreshHeader()
        {
            name.Text = playlist.Name;
            cover.Visibility = ArtLoader.LoadPlaylist(cover, playlist, 240) ? ViewStates.Visible : ViewStates.Gone;
            long totalMs = songs.Sum(s => s.DurationMs);
            detail.Text = Resources.GetQuantityString(Resource.Plurals.song_count, songs.Count, songs.Count) + " · " + PlayerFormat.Duration(totalMs);
            bool hasSongs = songs.Count > 0;
            empty.Visibility = hasSongs ? ViewStates.Gone : ViewStates.Visible;
            playButton.Enabled = hasSongs;
            shuffleButton.Enabled = hasSongs;
        }

        void PlayFrom(int position)
        {
            Playback.Play(this, new List<Song>(songs), position, playlist.Id);
            StartActivity(new Intent(this, typeof(NowPlayingActivity)));
        }

        void Remove(int position)
        {
            Playlists.Remove(this, playlist, songs[position].Id);
            songs.RemoveAt(position);
            list.GetAdapter().NotifyItemRemoved(position);
            RefreshHeader();
        }

        void ShowMenu(View anchor)
        {
            var popup = new PopupMenu(this, anchor);
            if (songs.Count > 0) { popup.Menu.Add(0, MenuCopy, 0, Resource.String.playlist_copy_songs); }
            popup.Menu.Add(0, MenuRename, 0, Resource.String.playlist_rename);
            popup.Menu.Add(0, MenuDelete, 1, Resource.String.playlist_delete);
            popup.Menu.Add(0, MenuSpeed, 2, GetString(Resource.String.speed_playlist) + " (" + PlaybackSpeed.Label(PlaybackSpeed.ForPlaylist(this, playlist.Id)) + ")");
            popup.Menu.Add(0, MenuCover, 3, Resource.String.playlist_cover);
            popup.MenuItemClick += (s, e) =>
            {
                if (e.Item.ItemId == MenuCopy)
                {
                    PickSongsToCopy(this, playlist, songs);
                }
                else if (e.Item.ItemId == MenuCover)
                {
                    ShowCoverChoices();
                }
                else if (e.Item.ItemId == MenuSpeed)
                {
                    PlaybackSpeed.Pick(this, Resource.String.speed_playlist, PlaybackSpeed.ForPlaylist(this, playlist.Id),
                        speed => PlaybackSpeed.SetForPlaylist(this, playlist.Id, speed));
                }
                else if (e.Item.ItemId == MenuRename)
                {
                    SongActions.PromptName(this, Resource.String.playlist_rename, playlist.Name, newName =>
                    {
                        Playlists.Rename(this, playlist, newName);
                        RefreshHeader();
                    });
                }
                else
                {
                    ConfirmDelete(this, playlist, Finish);
                }
            };
            popup.Show();
        }

        internal static void ConfirmDelete(Context context, Playlist playlist, Action deleted) =>
            new Google.Android.Material.Dialog.MaterialAlertDialogBuilder(context)
                .SetMessage(context.GetString(Resource.String.playlist_delete_confirm, playlist.Name))
                .SetPositiveButton(Resource.String.playlist_delete, (a, b) => { Playlists.Delete(context, playlist); deleted(); })
                .SetNegativeButton(Android.Resource.String.Cancel, (a, b) => { })
                .Show();

        // Every song starts ticked: copying the whole playlist is then two taps, and a few songs are "none" plus those.
        internal static void PickSongsToCopy(Context context, Playlist playlist, List<Song> songs)
        {
            var ticked = songs.Select(s => true).ToArray();
            var dialog = new Google.Android.Material.Dialog.MaterialAlertDialogBuilder(context)
                .SetTitle(Resource.String.playlist_copy_songs)
                .SetMultiChoiceItems(songs.Select(s => s.Title + " · " + s.Artist).ToArray(), ticked, (s, e) => { ticked[e.Which] = e.IsChecked; Refresh((AndroidX.AppCompat.App.AlertDialog)s); })
                .SetPositiveButton(Resource.String.playlist_copy_next, (s, e) => SongActions.AddToPlaylist(context, songs.Where((song, i) => ticked[i]).ToList(), playlist))
                .SetNeutralButton(Resource.String.playlist_copy_none, (s, e) => { })
                .Show();
            // set again after Show: a button given to the builder would close the dialog
            dialog.GetButton((int)DialogButtonType.Neutral).SetOnClickListener(new Click(() =>
            {
                bool tick = !ticked.Any(t => t);
                for (int i = 0; i < ticked.Length; i++) { ticked[i] = tick; dialog.ListView.SetItemChecked(i, tick); }
                Refresh(dialog);
            }));

            void Refresh(AndroidX.AppCompat.App.AlertDialog shown)
            {
                bool any = ticked.Any(t => t);
                shown.GetButton((int)DialogButtonType.Positive).Enabled = any;
                shown.GetButton((int)DialogButtonType.Neutral).SetText(any ? Resource.String.playlist_copy_none : Resource.String.playlist_copy_all);
            }
        }

        sealed class Click : Java.Lang.Object, View.IOnClickListener
        {
            readonly Action run;
            public Click(Action run) { this.run = run; }
            public void OnClick(View v) => run();
        }

        void ShowCoverChoices()
        {
            var choices = new List<(int Label, Action Run)>();
            if (songs.Count > 0) { choices.Add((Resource.String.playlist_cover_song, PickSongCover)); }
            choices.Add((Resource.String.playlist_cover_image, () => Appearance.Pick(this, PickCoverRequest)));
            if (Playlists.HasCover(this, playlist))
            {
                choices.Add((Resource.String.playlist_cover_remove, () => { Playlists.SetCoverSong(this, playlist, 0); RefreshHeader(); }));
            }
            new Google.Android.Material.Dialog.MaterialAlertDialogBuilder(this)
                .SetTitle(Resource.String.playlist_cover)
                .SetItems(choices.Select(c => GetString(c.Label)).ToArray(), (s, e) => choices[e.Which].Run())
                .Show();
        }

        void PickSongCover()
        {
            var labels = songs.Select(s => s.Title + " · " + s.Artist).ToArray();
            int current = songs.FindIndex(s => s.Id == playlist.CoverSongId);
            new Google.Android.Material.Dialog.MaterialAlertDialogBuilder(this)
                .SetTitle(Resource.String.playlist_cover_song)
                .SetSingleChoiceItems(labels, current, (s, e) =>
                {
                    (s as IDialogInterface)?.Dismiss();
                    Playlists.SetCoverSong(this, playlist, songs[e.Which].Id);
                    RefreshHeader();
                })
                .Show();
        }

        protected override void OnActivityResult(int requestCode, Result resultCode, Intent data)
        {
            base.OnActivityResult(requestCode, resultCode, data);
            if (requestCode != PickCoverRequest || resultCode != Result.Ok || data?.Data == null || playlist == null) { return; }
            var uri = data.Data;
            var context = ApplicationContext;
            string path = Playlists.CoverPath(context, playlist);
            Task.Run(() =>
            {
                bool saved = Appearance.Import(context, uri, path);
                RunOnUiThread(() =>
                {
                    if (saved) { Playlists.UsePickedCover(context, playlist); }
                    else { Toast.MakeText(context, Resource.String.appearance_image_failed, ToastLength.Long).Show(); }
                    if (!IsDestroyed) { RefreshHeader(); }
                });
            });
        }

        class Reorder : ItemTouchHelper.SimpleCallback
        {
            readonly PlaylistActivity activity;

            public Reorder(PlaylistActivity activity) : base(ItemTouchHelper.Up | ItemTouchHelper.Down, 0)
            {
                this.activity = activity;
            }

            public override bool OnMove(RecyclerView recyclerView, RecyclerView.ViewHolder from, RecyclerView.ViewHolder to)
            {
                int a = from.BindingAdapterPosition, b = to.BindingAdapterPosition;
                if (a < 0 || b < 0) { return false; }
                var songs = activity.songs;
                Playlists.Move(activity, activity.playlist, songs[a].Id, songs[b].Id);
                var moved = songs[a];
                songs.RemoveAt(a);
                songs.Insert(b, moved);
                recyclerView.GetAdapter().NotifyItemMoved(a, b);
                return true;
            }

            public override void OnSwiped(RecyclerView.ViewHolder viewHolder, int direction) { }
        }
    }
}
