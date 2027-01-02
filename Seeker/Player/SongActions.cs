/*
 * Copyright (c) 2026 Arsen
 * Copyright (c) 2027 Symfona contributors
 * Modified: playback speed and deleting a song; a playlist can be left out when adding songs; the player can add to the song menu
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
using Android.Provider;
using Android.Views;
using Android.Widget;
using AndroidX.Activity.Result;
using AndroidX.Activity.Result.Contract;
using AndroidX.AppCompat.App;
using Google.Android.Material.Dialog;
using System;
using System.Collections.Generic;
using System.Linq;

namespace Seeker.Player
{
    /// <summary>The row menu and the small dialogs behind playlists.</summary>
    internal static class SongActions
    {
        const int MenuPlayNext = 1;
        const int MenuAddToQueue = 2;
        const int MenuAddToPlaylist = 3;
        const int MenuRemove = 4;
        const int MenuDownload = 5;
        const int MenuDelete = 6;
        const int MenuMore = 100;

        /// <param name="onRemove">When set, the menu also offers removing the song from the open playlist.</param>
        /// <param name="more">Added at the end; the player puts its own choices there.</param>
        public static void ShowMenu(Context context, View anchor, Song song, Action onRemove = null, params (string Text, Action Run)[] more)
        {
            var popup = new PopupMenu(context, anchor);
            popup.Menu.Add(0, MenuPlayNext, 0, Resource.String.queue_play_next);
            popup.Menu.Add(0, MenuAddToQueue, 1, Resource.String.queue_add);
            // shortcut: playlists hold MediaStore IDs only, so streamed songs cannot join them yet
            if (song.StreamId == null) { popup.Menu.Add(0, MenuAddToPlaylist, 2, Resource.String.playlist_add_to); }
            if (onRemove != null) { popup.Menu.Add(0, MenuRemove, 3, Resource.String.playlist_remove_song); }
            if (song.StreamId != null && context is Android.App.Activity activity) { popup.Menu.Add(0, MenuDownload, 4, Resource.String.stream_download); }
            if (song.StreamId == null && context is AppCompatActivity) { popup.Menu.Add(0, MenuDelete, 5, Resource.String.song_delete); }
            for (int i = 0; i < more.Length; i++) { popup.Menu.Add(0, MenuMore + i, MenuMore + i, more[i].Text); }
            popup.MenuItemClick += (s, e) =>
            {
                if (e.Item.ItemId >= MenuMore) { more[e.Item.ItemId - MenuMore].Run(); return; }
                switch (e.Item.ItemId)
                {
                    case MenuPlayNext:
                        Playback.PlayNext(context, song);
                        Toast.MakeText(context, Resource.String.queue_added_next, ToastLength.Short).Show();
                        break;
                    case MenuAddToQueue:
                        Playback.AddToQueue(context, song);
                        Toast.MakeText(context, Resource.String.queue_added, ToastLength.Short).Show();
                        break;
                    case MenuAddToPlaylist:
                        AddToPlaylist(context, new[] { song });
                        break;
                    case MenuDownload:
                        StreamDownloads.Start((Android.App.Activity)context, new[] { song });
                        break;
                    case MenuDelete:
                        Delete((AppCompatActivity)context, song);
                        break;
                    default:
                        onRemove();
                        break;
                }
            };
            popup.Show();
        }

        public static void AddToPlaylist(Context context, IReadOnlyCollection<Song> songs, Playlist except = null)
        {
            var playlists = Playlists.All(context).Where(p => p != except).ToList();
            var names = new[] { context.GetString(Resource.String.playlist_new) }.Concat(playlists.Select(p => p.Name)).ToArray();
            new MaterialAlertDialogBuilder(context)
                .SetTitle(Resource.String.playlist_add_to)
                .SetItems(names, (s, e) =>
                {
                    if (e.Which == 0)
                    {
                        PromptName(context, Resource.String.playlist_new, "", name => Add(context, Playlists.Create(context, name), songs));
                    }
                    else
                    {
                        Add(context, playlists[e.Which - 1], songs);
                    }
                })
                .Show();
        }

        static void Add(Context context, Playlist playlist, IReadOnlyCollection<Song> songs)
        {
            int added = Playlists.Add(context, playlist, songs.Select(s => s.Id));
            Toast.MakeText(context, context.GetString(added > 0 ? Resource.String.playlist_added : Resource.String.playlist_already, playlist.Name), ToastLength.Short).Show();
        }

        public static void PromptName(Context context, int title, string initial, Action<string> onName)
        {
            var input = new EditText(context) { Text = initial, Hint = context.GetString(Resource.String.playlist_name_hint) };
            input.SetSingleLine(true);
            input.SetSelection(initial.Length);
            int margin = (int)(24 * context.Resources.DisplayMetrics.Density);
            var holder = new FrameLayout(context);
            holder.SetPadding(margin, margin / 2, margin, 0);
            holder.AddView(input);
            var dialog = new MaterialAlertDialogBuilder(context)
                .SetTitle(title)
                .SetView(holder)
                .SetPositiveButton(Resource.String.playlist_save, (s, e) => onName(input.Text.Trim()))
                .SetNegativeButton(Android.Resource.String.Cancel, (s, e) => { })
                .Show();
            var save = dialog.GetButton((int)DialogButtonType.Positive);
            save.Enabled = !string.IsNullOrWhiteSpace(initial);
            input.TextChanged += (s, e) => save.Enabled = !string.IsNullOrWhiteSpace(input.Text);
        }

        /// <summary>Deletes the song's file from the phone, after the user confirms. Android 11+ asks with its own dialog.</summary>
        public static void Delete(AppCompatActivity activity, Song song)
        {
            if (OperatingSystem.IsAndroidVersionAtLeast(30))
            {
                // the system dialog deletes the file itself; the open screen reloads its list when it resumes after the dialog
                var request = MediaStore.CreateDeleteRequest(activity.ContentResolver, new[] { song.Uri });
                Launch(activity, request.IntentSender, ok => { if (ok) { Deleted(activity, song); } });
                return;
            }
            new MaterialAlertDialogBuilder(activity)
                .SetTitle(Resource.String.song_delete_title)
                .SetMessage(activity.GetString(Resource.String.song_delete_message, song.Title))
                .SetNegativeButton(Android.Resource.String.Cancel, (s, e) => { })
                .SetPositiveButton(Resource.String.song_delete, (s, e) => TryDelete(activity, song))
                .Show();
        }

        static void TryDelete(AppCompatActivity activity, Song song)
        {
            try
            {
                if (activity.ContentResolver.Delete(song.Uri, null, null) > 0)
                {
                    Deleted(activity, song);
                    activity.Recreate(); // a dialog does not pause the screen, so nothing else would reload its list
                    return;
                }
            }
            catch (RecoverableSecurityException ex) when (OperatingSystem.IsAndroidVersionAtLeast(29))
            {
                // Android 10: another app's file needs the user's one-time permission, then the same delete again
                Launch(activity, ex.UserAction.ActionIntent.IntentSender, ok => { if (ok) { TryDelete(activity, song); } });
                return;
            }
            catch (Java.Lang.SecurityException)
            {
                // no write permission on Android 6 to 9; reported below like any other failure
            }
            Toast.MakeText(activity, Resource.String.song_delete_failed, ToastLength.Long).Show();
        }

        static void Deleted(Context context, Song song)
        {
            // the song playing now keeps playing from its already open file; its other places in the queue go
            for (int i = Playback.Queue.Count - 1; i >= 0; i--)
            {
                if (i == Playback.Index || Playback.Queue[i].Id != song.Id) { continue; }
                Playback.Queue.RemoveAt(i);
                if (i < Playback.Index) { Playback.Index--; }
            }
            Toast.MakeText(context, Resource.String.song_deleted, ToastLength.Short).Show();
        }

        // through the activity's result registry, so none of the screens that show this menu has to forward results
        static void Launch(AppCompatActivity activity, IntentSender sender, Action<bool> onResult)
        {
            ActivityResultLauncher launcher = null;
            launcher = activity.ActivityResultRegistry.Register("musicbay.delete." + Guid.NewGuid(), new ActivityResultContracts.StartIntentSenderForResult(),
                new ResultCallback(result =>
                {
                    launcher.Unregister();
                    onResult(result.ResultCode == (int)Result.Ok);
                }));
            launcher.Launch(new IntentSenderRequest.Builder(sender).Build());
        }

        class ResultCallback : Java.Lang.Object, IActivityResultCallback
        {
            readonly Action<ActivityResult> onResult;
            public ResultCallback(Action<ActivityResult> onResult) { this.onResult = onResult; }
            public void OnActivityResult(Java.Lang.Object result) => onResult((ActivityResult)result);
        }
    }
}
