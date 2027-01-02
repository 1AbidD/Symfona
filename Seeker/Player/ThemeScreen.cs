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
using Android.Content.PM;
using Android.Database;
using Android.Graphics;
using Android.OS;
using Android.Provider;
using Android.Text;
using Android.Views;
using Android.Views.InputMethods;
using Android.Widget;
using AndroidX.Core.App;
using AndroidX.Core.Content;
using AndroidX.Core.View;
using Common;
using Seeker.Helpers;
using Seeker.Services;
using MessagePack;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;

namespace Seeker.Player
{
    /// <summary>
    /// Shows the theme the user picked over the classic screens of <see cref="MainActivity"/>: gives Rust a surface, touches and
    /// data, and does what it reports back. What only the classic screens have is reached by showing them for a while (a "visit").
    /// </summary>
    internal sealed class ThemeScreen : Java.Lang.Object, ISurfaceHolderCallback, View.IOnTouchListener, AndroidX.Core.View.IOnApplyWindowInsetsListener
    {
        public const string PickerExtra = "OpenThemes";
        /// <summary>As the themes call themselves; the place in this list is the number that is saved.</summary>
        public static readonly string[] Names =
        {
            "Klasik", "Alur", "Terang Jelas", "Bentuk Dasar", "Garis Waktu", "Stabilo", "Menjelang Tidur", "Pita", "Peti Vinyl", "Sampul Depan", "Balok",
            "Pasar Malam", "Jalur Lagu", "Kelir", "Kawung", "Peta Bintang", "Kebun", "Struk", "Kolam Koi", "Huruf Raksasa", "Satu Jempol",
        };

        const string PrefsName = "musicbay_player";
        const string ThemeKey = "ui_theme"; // 0 is the classic look
        const string ColorKey = "ui_theme_color";
        const string YoutubeSeenKey = "ui_youtube_explained";
        const string FavoritesSource = "favorites";
        const int SmallArt = 256, BigArt = 768;
        const int TickMs = 500;
        const int DriftMs = 350; // how far the drawn position may be off before it is corrected
        const int ReloadDelayMs = 700;
        const int PageHome = 0, PageTransfers = 2, PageBrowse = 3, PageLibrary = 4;

        static ThemeScreen current;
        static bool lightIcons, lightButtons;
        /// <summary>How to read each cover Rust may ask for.</summary>
        static readonly Dictionary<long, Func<Context, int, Bitmap>> arts = new Dictionary<long, Func<Context, int, Bitmap>>();
        static readonly SemaphoreSlim artGate = new SemaphoreSlim(3);

        readonly MainActivity activity;
        readonly View classic;
        readonly Handler handler = new Handler(Looper.MainLooper);
        readonly ThemeSearch search;
        readonly Dictionary<long, Song> known = new Dictionary<long, Song>();
        readonly BackCallback back;

        FrameLayout root;
        SurfaceView surface;
        View cover, anchor;
        Android.Graphics.Drawables.Drawable plain;
        EditText entry;
        LibraryObserver observer;
        bool started, visiting, settingText, keyboardSeen;
        int top, bottom, tab;
        List<Song> songs = new List<Song>();
        HashSet<string> titles = new HashSet<string>();
        long sentPos, sentAt, formatId = long.MinValue;
        bool sentPlaying;
        string format = "";

        public static int Theme(Context context) => Math.Clamp(context.GetSharedPreferences(PrefsName, FileCreationMode.Private).GetInt(ThemeKey, 0), 0, Names.Length - 1);

        static string FavoritesName(Context context) => context.GetString(Resource.String.theme_favorites);

        public ThemeScreen(MainActivity activity)
        {
            this.activity = activity;
            classic = activity.FindViewById(Resource.Id.main_root);
            search = new ThemeSearch(activity, this);
            back = new BackCallback(this);
            activity.OnBackPressedDispatcher.AddCallback(activity, back);
            current = this;
            if (activity.Intent?.GetBooleanExtra(PickerExtra, false) == true)
            {
                activity.Intent.RemoveExtra(PickerExtra);
                OpenPicker();
            }
            else if (Theme(activity) != 0) { Show(); }
        }

        /// <summary>The theme covers the screen now.</summary>
        public bool Covers => root != null && !visiting;

        // ---- showing and hiding ----

        void Show()
        {
            if (!ThemeEngine.Available) { return; }
            ThemeEngine.OnEvent = words => current?.OnEvent(words);
            visiting = false;
            if (root == null) { Build(); }
            classic.Visibility = ViewStates.Invisible; // still laid out: its pages expect to be
            root.Visibility = ViewStates.Visible;
            // the themes are drawn for a phone held upright; a tablet has room either way
            if (activity.Resources.Configuration.SmallestScreenWidthDp < 600) { activity.RequestedOrientation = ScreenOrientation.Portrait; }
            StatusIcons(lightIcons);
            NavigationBar(lightButtons);
            back.Enabled = true;
            if (started) { Resume(); }
        }

        void Build()
        {
            root = new FrameLayout(activity);
            surface = new SurfaceView(activity);
            surface.Holder.AddCallback(this);
            surface.SetOnTouchListener(this);
            ViewCompat.SetAccessibilityDelegate(surface, new ThemeReader(surface));
            root.AddView(surface, ViewGroup.LayoutParams.MatchParent, ViewGroup.LayoutParams.MatchParent);

            cover = new View(activity); // the theme's colour until its first frame, instead of black
            cover.SetBackgroundColor(new Color(activity.GetSharedPreferences(PrefsName, FileCreationMode.Private).GetInt(ColorKey, unchecked((int)0xFF2F6F70))));
            root.AddView(cover, ViewGroup.LayoutParams.MatchParent, ViewGroup.LayoutParams.MatchParent);

            anchor = new View(activity); // menus open where the finger was
            root.AddView(anchor, 1, 1);

            entry = new EditText(activity) { Visibility = ViewStates.Gone, ImeOptions = ImeAction.Search, InputType = InputTypes.ClassText, Hint = activity.GetString(Resource.String.search_here) };
            entry.SetSingleLine(true);
            entry.SetPadding(0, 0, 0, 0);
            entry.SetIncludeFontPadding(false);
            entry.Background = null;
            entry.TextChanged += (s, e) =>
            {
                if (settingText) { return; }
                string text = entry.Text;
                ThemeEngine.Send("Typing", (ref MessagePackWriter w) => w.Write(text), true);
            };
            entry.EditorAction += (s, e) =>
            {
                string text = entry.Text;
                StopTyping();
                search.Submit(text);
            };
            root.AddView(entry, 1, 1);
            ViewCompat.SetOnApplyWindowInsetsListener(root, this);
            activity.AddContentView(root, new ViewGroup.LayoutParams(ViewGroup.LayoutParams.MatchParent, ViewGroup.LayoutParams.MatchParent));
            ViewCompat.RequestApplyInsets(root);
        }

        void Hide()
        {
            if (root == null) { return; }
            StopTyping();
            Pause();
            root.Visibility = ViewStates.Gone;
            classic.Visibility = ViewStates.Visible;
            StatusIcons(!LightTheme());
            NavigationBar(!LightTheme(), true);
        }

        bool LightTheme() => (activity.Resources.Configuration.UiMode & Android.Content.Res.UiMode.NightMask) != Android.Content.Res.UiMode.NightYes;

        void GoClassic()
        {
            Hide();
            ((ViewGroup)root?.Parent)?.RemoveView(root);
            root = null;
            visiting = false;
            back.Enabled = false;
            activity.RequestedOrientation = ScreenOrientation.Unspecified;
        }

        /// <summary>Shows a classic page until the user goes back or taps one of the tabs the themes have themselves.</summary>
        public void Visit(int page)
        {
            if (!Covers) { return; }
            Hide();
            visiting = true;
            activity.GoToTab(page);
        }

        /// <summary>The classic screens moved to a page on their own, such as from a notification or "browse this user".</summary>
        public void OnClassicPage(int page)
        {
            if (Covers && started && (page == PageTransfers || page == PageBrowse)) { Visit(page); }
        }

        /// <summary>A tab of the classic bar was tapped during a visit. True when that leads back to the theme.</summary>
        public bool OnClassicTab(int page)
        {
            if (!visiting || page == PageTransfers) { return false; }
            Show();
            ThemeEngine.Go(page == PageLibrary ? "2" : page == PageHome ? "0" : "1");
            return true;
        }

        public void OpenPicker()
        {
            if (!ThemeEngine.Available) { Toast.MakeText(activity, Resource.String.theme_failed, ToastLength.Long).Show(); return; }
            Show();
            SendEnv();
            ThemeEngine.Go("themes");
        }

        void SetTheme(int theme)
        {
            activity.GetSharedPreferences(PrefsName, FileCreationMode.Private).Edit().PutInt(ThemeKey, theme).Apply();
            SendEnv();
            if (theme == 0) { GoClassic(); }
        }

        void StatusIcons(bool light)
        {
            WindowCompat.GetInsetsController(activity.Window, activity.Window.DecorView).AppearanceLightStatusBars = !light;
        }

        /// <summary>The theme shows behind the phone's own buttons, without the grey strip Android puts there.</summary>
        void NavigationBar(bool light, bool strip = false)
        {
            if (OperatingSystem.IsAndroidVersionAtLeast(29)) { activity.Window.NavigationBarContrastEnforced = strip; }
            // since Android 15 a light window background forces dark buttons, whatever is asked for below
            plain ??= activity.Window.DecorView.Background;
            activity.Window.SetBackgroundDrawable(strip || !light ? plain : new Android.Graphics.Drawables.ColorDrawable(Color.Black));
            WindowCompat.GetInsetsController(activity.Window, activity.Window.DecorView).AppearanceLightNavigationBars = !light;
        }

        // ---- the activity's life ----

        public void Start()
        {
            current = this;
            started = true;
            if (Covers) { Resume(); }
        }

        public void Stop()
        {
            started = false;
            Pause();
        }

        public void Destroy()
        {
            Stop();
            if (current == this) { current = null; }
        }

        void Resume()
        {
            Pause();
            Playback.Changed += SendNow;
            Playlists.Changed += LoadLibrary;
            StreamDownloads.Changed += OnDownloads;
            observer = new LibraryObserver(handler, this);
            activity.ContentResolver.RegisterContentObserver(MediaStore.Audio.Media.ExternalContentUri, true, observer);
            YtAccount.Load(activity);
            SendEnv();
            SendNow();
            LoadLibrary();
            search.Resume();
            handler.PostDelayed(Tick, TickMs);
        }

        void Pause()
        {
            Playback.Changed -= SendNow;
            Playlists.Changed -= LoadLibrary;
            StreamDownloads.Changed -= OnDownloads;
            if (observer != null) { activity.ContentResolver.UnregisterContentObserver(observer); observer = null; }
            handler.RemoveCallbacksAndMessages(null);
        }

        void OnDownloads() => search.Refresh(tab);

        void Tick()
        {
            SendEnv();
            if (Playback.IsPlaying && Math.Abs(sentPos + (long)((SystemClock.ElapsedRealtime() - sentAt) * Rate()) - Playback.PositionMs) > DriftMs) { SendNow(); }
            search.Refresh(tab);
            handler.PostDelayed(Tick, TickMs);
        }

        // ---- the surface ----

        public void SurfaceCreated(ISurfaceHolder holder) { }

        public void SurfaceChanged(ISurfaceHolder holder, Format format, int width, int height)
        {
            float hz = 60;
            var display = activity.WindowManager.DefaultDisplay;
            var mode = display.GetMode();
            foreach (var m in display.GetSupportedModes())
            {
                if (m.PhysicalWidth == mode.PhysicalWidth && m.PhysicalHeight == mode.PhysicalHeight) { hz = Math.Max(hz, m.RefreshRate); }
            }
            if (OperatingSystem.IsAndroidVersionAtLeast(30)) { holder.Surface.SetFrameRate(hz, (int)SurfaceFrameRateCompatibility.Default); }
            ThemeEngine.Show(holder.Surface, width, height, top, bottom, hz);
            // once it has drawn; "shown" says so the first time
        }

        public void SurfaceDestroyed(ISurfaceHolder holder)
        {
            ThemeEngine.Hide();
            if (cover != null) { cover.Visibility = ViewStates.Visible; }
        }

        void Rebind()
        {
            if (surface == null || surface.Width == 0 || surface.Holder.Surface?.IsValid != true) { return; }
            SurfaceChanged(surface.Holder, Format.Unknown, surface.Width, surface.Height);
        }

        public WindowInsetsCompat OnApplyWindowInsets(View v, WindowInsetsCompat insets)
        {
            var bars = insets.GetInsets(WindowInsetsCompat.Type.SystemBars() | WindowInsetsCompat.Type.DisplayCutout());
            if (bars.Top != top || bars.Bottom != bottom)
            {
                (top, bottom) = (bars.Top, bars.Bottom);
                Rebind();
            }
            // the keyboard closed by itself, such as with Back: the drawn field takes over again
            bool keyboard = insets.IsVisible(WindowInsetsCompat.Type.Ime());
            if (keyboardSeen && !keyboard) { StopTyping(); }
            keyboardSeen = keyboard;
            return insets;
        }

        public bool OnTouch(View v, MotionEvent e)
        {
            int kind = e.ActionMasked switch { MotionEventActions.Down => 0, MotionEventActions.Move => 1, MotionEventActions.Up => 2, MotionEventActions.Cancel => 3, _ => -1 };
            if (kind < 0) { return true; } // other fingers
            if (kind == 0)
            {
                v.RequestUnbufferedDispatch(e); // touches as they come rather than once per frame of the app's own thread
                if (entry.Visibility == ViewStates.Visible) { StopTyping(); }
            }
            (anchor.TranslationX, anchor.TranslationY) = (e.GetX(), e.GetY());
            ThemeEngine.Touch(kind, e.GetX(), e.GetY());
            return true;
        }

        sealed class BackCallback : AndroidX.Activity.OnBackPressedCallback
        {
            readonly ThemeScreen screen;
            public BackCallback(ThemeScreen screen) : base(false) { this.screen = screen; }

            public override void HandleOnBackPressed()
            {
                if (!screen.visiting) { ThemeEngine.Back(); return; }
                if (!screen.activity.BackInsideTab()) { screen.Show(); }
            }
        }

        // ---- typing ----

        void StopTyping()
        {
            if (entry == null || entry.Visibility != ViewStates.Visible) { return; }
            ((InputMethodManager)activity.GetSystemService(Context.InputMethodService)).HideSoftInputFromWindow(entry.WindowToken, HideSoftInputFlags.None);
            entry.ClearFocus();
            entry.Visibility = ViewStates.Gone;
            keyboardSeen = false;
            ThemeEngine.Send("Entry", (ref MessagePackWriter w) => w.Write(false), true);
        }

        void PlaceEntry(string[] w)
        {
            float N(int i) => float.Parse(w[i], CultureInfo.InvariantCulture);
            Color C(int i) => new Color(unchecked((int)(0xFF000000 | Convert.ToUInt32(w[i], 16))));
            bool opening = entry.Visibility != ViewStates.Visible;
            var size = entry.LayoutParameters;
            (size.Width, size.Height) = ((int)N(3), (int)N(4));
            entry.LayoutParameters = size;
            (entry.TranslationX, entry.TranslationY) = (N(1), N(2));
            entry.SetTextSize(Android.Util.ComplexUnitType.Px, N(5));
            entry.Gravity = GravityFlags.CenterVertical;
            entry.SetTextColor(C(6));
            entry.SetHintTextColor(new Color(C(6)) { A = 150 });
            if (!opening) { return; }
            entry.Visibility = ViewStates.Visible;
            entry.RequestFocus();
            entry.SetSelection(entry.Text.Length);
            ((InputMethodManager)activity.GetSystemService(Context.InputMethodService)).ShowSoftInput(entry, ShowFlags.Implicit);
        }

        public void SetText(string text)
        {
            settingText = true;
            entry.Text = text;
            settingText = false;
            ThemeEngine.Send("Typing", (ref MessagePackWriter w) => w.Write(text), true);
        }

        // ---- what the user did ----

        void OnEvent(string[] e)
        {
            if (root == null) { return; }
            switch (e[0])
            {
                case "play": Play(Find(e[2]), int.Parse(e[1]), false); break;
                case "mix": Play(songs, 0, true); break;
                case "mixof": Play(Find(e[1]), 0, true); break;
                case "jump":
                    Playback.Index = Math.Clamp(int.Parse(e[1]), 0, Math.Max(0, Playback.Queue.Count - 1));
                    Playback.Send(activity, Playback.ActionPlay);
                    break;
                case "toggle":
                    if (Playback.Current != null) { Playback.Send(activity, Playback.ActionToggle); }
                    break;
                case "next": Playback.Send(activity, Playback.ActionNext); break;
                case "prev": Playback.Send(activity, Playback.ActionPrevious); break;
                case "shuffle": Playback.Shuffle = !Playback.Shuffle; SendNow(); break;
                case "repeat": Playback.Repeat = (Playback.RepeatMode)(((int)Playback.Repeat + 1) % 3); SendNow(); break;
                case "seek": Playback.SeekTo(int.Parse(e[1])); break;
                case "love": Love(); break;
                case "timer":
                    SleepTimer.Set(activity, int.Parse(e[1]));
                    SendNow();
                    break;
                case "more":
                    if (!known.TryGetValue(long.Parse(e[1]), out var song)) { break; }
                    if (e.Length > 2) { SongActions.ShowMenu(activity, anchor, song, Remover(song, e[2])); } else { PlayerMenu(song); }
                    break;
                case "theme": SetTheme(int.Parse(e[1])); break;
                case "tab":
                    tab = int.Parse(e[1]);
                    search.Refresh(tab);
                    break;
                case "source": search.SetSource(int.Parse(e[1])); break;
                case "entry": PlaceEntry(e); break;
                case "hide": StopTyping(); break;
                case "clear": SetText(""); search.Submit(""); break;
                case "res": search.Use(e[1], r => r.Open); break;
                case "res-get": search.Use(e[1], r => r.Get); break;
                case "res-more": search.Use(e[1], r => r.More); break;
                case "load": search.UseLoad(e[1], r => r.Open); break;
                case "load-get": search.UseLoad(e[1], r => r.Get); break;
                case "load-more": search.UseLoad(e[1], r => r.More); break;
                case "getqueue": StreamDownloads.StartQueue(activity); break;
                case "getpage": search.DownloadPage(); break;
                case "newlist": SongActions.PromptName(activity, Resource.String.playlist_new, "", name => Playlists.Create(activity, name)); break;
                case "list-more": ListMenu(Playlists.Find(activity, long.Parse(e[1]))); break;
                case "transfers": Visit(PageTransfers); break;
                case "settings": AppMenu(); break;
                case "signin": SignIn(); break;
                case "allow": ActivityCompat.RequestPermissions(activity, new[] { LibraryFragment.AudioPermission, MediaLibrary.ImagesPermission }, 0); break;
                case "art": LoadArt(long.Parse(e[1]), e[2] == "1"); break;
                case "bar":
                    lightIcons = e[1] == "1";
                    if (Covers) { StatusIcons(lightIcons); }
                    activity.GetSharedPreferences(PrefsName, FileCreationMode.Private).Edit().PutInt(ColorKey, unchecked((int)(0xFF000000 | Convert.ToUInt32(e[2], 16)))).Apply();
                    break;
                case "nav":
                    lightButtons = e[1] == "1";
                    if (Covers) { NavigationBar(lightButtons); }
                    break;
                case "shown": cover.Visibility = ViewStates.Gone; break;
                case "exit": activity.MoveTaskToBack(true); break;
                case "classic": GoClassic(); break;
                case "lost":
                    ThemeEngine.Hide();
                    Rebind();
                    break;
                case "broken":
                    Logger.Debug("theme engine stopped: " + string.Join(" ", e.Skip(1)));
                    Toast.MakeText(activity, Resource.String.theme_failed, ToastLength.Long).Show();
                    SetTheme(0);
                    break;
                case "bad": Logger.Debug("theme engine refused a message: " + string.Join(" ", e.Skip(1))); break;
            }
        }

        List<Song> Find(string ids) => ids.Split(',', StringSplitOptions.RemoveEmptyEntries).Select(i => known.GetValueOrDefault(long.Parse(i))).Where(s => s != null).ToList();

        void Play(List<Song> list, int at, bool mix)
        {
            if (list.Count == 0) { return; }
            if (mix) { Playback.Shuffle = true; at = new Random().Next(list.Count); }
            // a playlist can have its own speed, so the player wants to know which one this is
            var ids = list.Select(s => s.Id);
            var from = Playlists.All(activity).FirstOrDefault(p => p.SongIds.Count > 0 && p.SongIds.SequenceEqual(ids));
            Playback.Play(activity, list, Math.Clamp(at, 0, list.Count - 1), from?.Id ?? -1);
        }

        void Love()
        {
            var song = Playback.Current;
            if (song == null) { return; }
            if (song.StreamId != null)
            {
                Toast.MakeText(activity, Resource.String.theme_love_stream, ToastLength.Short).Show();
                SendNow(); // takes the heart back
                return;
            }
            var list = Favorites() ?? Playlists.Create(activity, FavoritesName(activity), FavoritesSource);
            if (list.SongIds.Contains(song.Id)) { Playlists.Remove(activity, list, song.Id); } else { Playlists.Add(activity, list, new[] { song.Id }); }
            SendNow();
        }

        Playlist Favorites() => Playlists.All(activity).FirstOrDefault(p => p.Source == FavoritesSource);

        Action Remover(Song song, string from)
        {
            if (!from.StartsWith("list:") || Playlists.Find(activity, long.Parse(from.Substring(5))) is not Playlist list) { return null; }
            return () => Playlists.Remove(activity, list, song.Id);
        }

        /// <summary>Opens a menu where the finger was last.</summary>
        public void Menu(params (string Text, Action Run)[] items)
        {
            var popup = new PopupMenu(activity, anchor);
            for (int i = 0; i < items.Length; i++) { popup.Menu.Add(0, i, i, items[i].Text); }
            popup.MenuItemClick += (s, e) => items[e.Item.ItemId].Run();
            popup.Show();
        }

        public void SongMenu(Song song, params (string Text, Action Run)[] more) => SongActions.ShowMenu(activity, anchor, song, null, more);

        void PlayerMenu(Song song)
        {
            void Timer(int minutes) { SleepTimer.Set(activity, minutes); SendNow(); }
            (string, Action) Minutes(int n) => (activity.GetString(Resource.String.theme_minutes, n), () => Timer(n));
            long left = SleepTimer.LeftMs;
            string timer = activity.GetString(Resource.String.theme_sleep)
                + (left == 0 ? "" : left < 0 ? " (" + activity.GetString(Resource.String.theme_sleep_album) + ")" : " (" + PlayerFormat.Duration(left) + ")");
            SongActions.ShowMenu(activity, anchor, song, null,
                (activity.GetString(Resource.String.speed_song) + " (" + PlaybackSpeed.Label(PlaybackSpeed.For(activity, song)) + ")", () => PlaybackSpeed.Pick(activity, Resource.String.speed_song,
                    PlaybackSpeed.For(activity, song), speed => { PlaybackSpeed.SetForSong(activity, song, speed); SendNow(); })),
                (timer, () => Menu(Minutes(15), Minutes(30), Minutes(45), (activity.GetString(Resource.String.theme_sleep_album), () => Timer(-1)), (activity.GetString(Resource.String.speed_limit_off), () => Timer(0)))),
                (activity.GetString(Resource.String.sound_title), () => activity.StartActivity(new Intent(activity, typeof(SoundActivity)))));
        }

        void ListMenu(Playlist list)
        {
            if (list == null) { return; }
            var inside = Playlists.Songs(activity, list);
            var items = new List<(string, Action)>();
            if (inside.Count > 0) { items.Add((activity.GetString(Resource.String.playlist_copy_songs), () => PlaylistActivity.PickSongsToCopy(activity, list, inside))); }
            items.Add((activity.GetString(Resource.String.playlist_rename), () => SongActions.PromptName(activity, Resource.String.playlist_rename, list.Name, name => Playlists.Rename(activity, list, name))));
            // order, cover and speed are on the playlist's own screen
            items.Add((activity.GetString(Resource.String.theme_list_edit), () => activity.StartActivity(new Intent(activity, typeof(PlaylistActivity)).PutExtra(PlaylistActivity.ExtraId, list.Id))));
            items.Add((activity.GetString(Resource.String.playlist_delete), () => PlaylistActivity.ConfirmDelete(activity, list, () => ThemeEngine.Back())));
            Menu(items.ToArray());
        }

        void AppMenu()
        {
            (string, Action) Item(int text, int action) => (activity.GetString(text), () => activity.HandleAccountAction(action));
            Menu(
                (activity.GetString(Resource.String.theme_title), () => ThemeEngine.Go("themes")),
                Item(Resource.String.settings, Resource.Id.settings_action),
                (activity.GetString(Resource.String.sound_title), () => activity.StartActivity(new Intent(activity, typeof(SoundActivity)))),
                (activity.GetString(Resource.String.theme_soulseek_account), () => { Visit(PageHome); SeekerState.LoginFragmentRef?.OpenAccountPanel(); }),
                (activity.GetString(Resource.String.theme_youtube_account), SignInYoutube),
                Item(Resource.String.messages, Resource.Id.messages_action),
                Item(Resource.String.chatrooms, Resource.Id.chatroom_action),
                Item(Resource.String.target_user_list, Resource.Id.user_list_action),
                (activity.GetString(Resource.String.browse_tab), () => Visit(PageBrowse)),
                (activity.GetString(Resource.String.update_check), () => AppUpdater.CheckNow(activity)));
        }

        void SignIn()
        {
            if (search.Source == ThemeSearch.Youtube) { SignInYoutube(); return; }
            Visit(PageHome);
            SeekerState.LoginFragmentRef?.OpenAccountPanel();
        }

        void SignInYoutube()
        {
            if (YtAccount.SignedIn) { StreamFragment.ConfirmSignOut(activity, () => search.Resume()); }
            else { StreamFragment.WarnBeforeSignIn(activity, () => activity.StartActivity(new Intent(activity, typeof(YtLoginActivity)))); }
        }

        /// <summary>Streaming mode has its conditions; they are shown before its first use here. False when they were accepted before.</summary>
        public bool ExplainYoutube(Action accepted, Action refused)
        {
            var prefs = activity.GetSharedPreferences(PrefsName, FileCreationMode.Private);
            if (prefs.GetBoolean(YoutubeSeenKey, false)) { return false; }
            StreamFragment.Explain(activity, () => { prefs.Edit().PutBoolean(YoutubeSeenKey, true).Apply(); accepted(); }, refused);
            return true;
        }

        // ---- what Rust needs to know ----

        /// <summary>An id under which Rust can ask for a cover; the same text always gives the same id.</summary>
        public static long Art(string key, Func<Context, int, Bitmap> read)
        {
            ulong hash = 14695981039346656037;
            foreach (char c in key) { hash = (hash ^ c) * 1099511628211; }
            long id = (long)(hash >> 1) | 1; // never 0, which means no cover
            lock (arts) { arts[id] = read; }
            return id;
        }

        public static long SongArt(Song song) => Art(song.ArtUrl != null ? "url:" + song.ArtUrl : "song:" + song.Id, (c, size) => ArtLoader.ReadForSong(c, song, size));

        public static long UrlArt(string url) => url == null ? 0 : SongArt(new Song { ArtUrl = url });

        void LoadArt(long id, bool big)
        {
            Func<Context, int, Bitmap> read;
            lock (arts) { if (!arts.TryGetValue(id, out read)) { return; } }
            var app = activity.ApplicationContext;
            Task.Run(async () =>
            {
                await artGate.WaitAsync();
                try
                {
                    var bitmap = read(app, big ? BigArt : SmallArt);
                    if (bitmap == null) { return; } // the theme keeps the cover it draws itself
                    int side = Math.Min(big ? BigArt : SmallArt, Math.Min(bitmap.Width, bitmap.Height));
                    var square = Android.Media.ThumbnailUtils.ExtractThumbnail(bitmap, side, side);
                    if (square.GetConfig() != Bitmap.Config.Argb8888) { square = square.Copy(Bitmap.Config.Argb8888, false); }
                    ThemeEngine.Art(id, big, square);
                }
                catch (Exception ex) { Logger.Debug("cover unreadable: " + ex.Message); }
                finally { artGate.Release(); }
            });
        }

        float Rate() => BitPerfect.Active ? 1f : PlaybackSpeed.For(activity, Playback.Current);

        void SendNow()
        {
            var song = Playback.Current;
            var queue = Playback.Queue;
            foreach (var s in queue) { known[s.Id] = s; }
            long left = SleepTimer.LeftMs;
            sentPos = Playback.PositionMs;
            sentAt = SystemClock.ElapsedRealtime();
            sentPlaying = Playback.IsPlaying;
            bool loved = song != null && Favorites()?.SongIds.Contains(song.Id) == true;
            string note = song == null ? "" : FormatOf(song);
            float rate = Rate();
            ThemeEngine.Send("Now", (ref MessagePackWriter w) =>
            {
                w.WriteArrayHeader(13);
                if (song == null) { w.WriteNil(); } else { ThemeEngine.Write(ref w, song, SongArt(song)); }
                w.Write(sentPlaying);
                w.Write(sentPos);
                w.Write(song?.DurationMs ?? 0);
                w.Write(Playback.Shuffle);
                w.Write((byte)Playback.Repeat);
                w.Write(loved);
                w.Write(Playback.Index);
                w.WriteArrayHeader(queue.Count);
                foreach (var s in queue) { ThemeEngine.Write(ref w, s, SongArt(s)); }
                w.Write(left);
                w.Write(SleepTimer.TotalMs);
                w.Write(note);
                w.Write(rate);
            }, true);
        }

        // "FLAC, 44.1 kHz"; read from the file once per song
        string FormatOf(Song song)
        {
            if (song.StreamId != null) { return "YouTube" + (song.StreamFormat == null ? "" : ", " + song.StreamFormat.Replace(" · ", ", ")); }
            if (formatId == song.Id) { return format; }
            (formatId, format) = (song.Id, "");
            Task.Run(() =>
            {
                string label = TrackFormat.Read(activity, song.Uri)?.Label.Replace(" · ", ", ") ?? "";
                handler.Post(() => { if (formatId == song.Id && label != "") { format = label; SendNow(); } });
            });
            return "";
        }

        void SendEnv()
        {
            var now = DateTime.Now;
            string day = Android.Text.Format.DateUtils.FormatDateTime(activity, Java.Lang.JavaSystem.CurrentTimeMillis(),
                Android.Text.Format.FormatStyleFlags.ShowWeekday | Android.Text.Format.FormatStyleFlags.ShowDate | Android.Text.Format.FormatStyleFlags.NoYear);
#pragma warning disable CS0618, CA1422 // the list of languages needs API 24; minSdk is 23
            bool indonesian = activity.Resources.Configuration.Locale?.Language is "in" or "id";
#pragma warning restore CS0618, CA1422
            ThemeEngine.Send("Env", (ref MessagePackWriter w) =>
            {
                w.WriteArrayHeader(6);
                w.Write((byte)Theme(activity));
                w.Write(indonesian);
                w.Write(!Appearance.AnimationsEnabled(activity));
                w.Write(now.ToString("HH:mm", CultureInfo.InvariantCulture));
                w.Write(now.Hour + now.Minute / 60f);
                w.Write(day);
            });
        }

        int loading;

        /// <summary>Access to the music may just have been allowed.</summary>
        public void Reload() { if (Covers) { LoadLibrary(); } }

        void LoadLibrary()
        {
            if (ContextCompat.CheckSelfPermission(activity, LibraryFragment.AudioPermission) != Permission.Granted)
            {
                SendLibrary(new List<Song>(), new List<MediaLibrary.Album>(), new List<Song>());
                return;
            }
            int turn = ++loading;
            Task.Run(() =>
            {
                MediaLibrary.ReloadCovers(activity);
                var all = MediaLibrary.Query(activity, "is_music != 0", "title COLLATE NOCASE ASC");
                var albums = MediaLibrary.Albums(activity, all);
                var recent = MediaLibrary.Recent(activity);
                handler.Post(() => { if (turn == loading) { SendLibrary(all, albums, recent); } });
            });
        }

        void SendLibrary(List<Song> all, List<MediaLibrary.Album> albums, List<Song> recent)
        {
            songs = all;
            titles = all.Select(Words).ToHashSet();
            foreach (var s in all) { known[s.Id] = s; }
            foreach (var s in recent) { known[s.Id] = s; }
            var place = new Dictionary<long, uint>(all.Count);
            for (int i = 0; i < all.Count; i++) { place[all[i].Id] = (uint)i; }
            // songs of one album carry the same picture, so they share one copy of it
            var shared = new Dictionary<(string, long), long>();
            long ArtOf(Song s)
            {
                if (shared.TryGetValue((s.Folder, s.AlbumId), out long art)) { return art; }
                return shared[(s.Folder, s.AlbumId)] = SongArt(s);
            }
            var playlists = Playlists.All(activity);
            long favorites = Favorites()?.Id ?? 0;
            ThemeEngine.Send("Library", (ref MessagePackWriter w) =>
            {
                w.WriteArrayHeader(5);
                w.WriteArrayHeader(all.Count);
                foreach (var s in all) { ThemeEngine.Write(ref w, s, ArtOf(s)); }
                w.WriteArrayHeader(albums.Count);
                foreach (var a in albums)
                {
                    w.WriteArrayHeader(6);
                    w.Write(a.Folder);
                    w.Write(a.Title ?? "");
                    w.Write(a.Artist ?? "");
                    var (folder, first) = (a.Folder, a.Songs[0]);
                    w.Write(Art("album:" + folder, (c, size) => ArtLoader.ReadForAlbum(c, folder, first, size)));
                    Places(ref w, a.Songs.Select(s => s.Id), place);
                    // there is no play count; what was played lately stands in for it
                    w.Write(a.Songs.Sum(s => recent.FindIndex(r => r.Id == s.Id) is int i and >= 0 ? recent.Count - i : 0));
                }
                w.WriteArrayHeader(playlists.Count);
                foreach (var p in playlists)
                {
                    w.WriteArrayHeader(4);
                    w.Write(p.Id);
                    w.Write(p.Name ?? "");
                    w.Write(ListArt(p, place, all));
                    // shortcut: songs of hidden folders stay out of playlists here; send them along when someone misses them
                    Places(ref w, p.SongIds, place);
                }
                w.WriteArrayHeader(recent.Count);
                foreach (var s in recent) { ThemeEngine.Write(ref w, s, ArtOf(s)); }
                w.Write(favorites);
            });
        }

        static void Places(ref MessagePackWriter w, IEnumerable<long> ids, Dictionary<long, uint> place)
        {
            var found = ids.Where(place.ContainsKey).Select(id => place[id]).ToList();
            w.WriteArrayHeader(found.Count);
            foreach (uint i in found) { w.Write(i); }
        }

        long ListArt(Playlist list, Dictionary<long, uint> place, List<Song> all)
        {
            if (Playlists.HasCover(activity, list))
            {
                var (picked, song) = (Playlists.CoverPath(activity, list), list.CoverSongId);
                return Art("playlist:" + Playlists.CoverKey(activity, list), (c, size) => ArtLoader.ReadForPlaylist(c, picked, song, size));
            }
            foreach (long id in list.SongIds) { if (place.TryGetValue(id, out uint i)) { return SongArt(all[(int)i]); } }
            return 0;
        }

        static string Words(Song song) => MediaLibrary.SearchKey(song.Title + "|" + song.Artist);

        /// <summary>A streamed song that is on the phone already, going by title and artist.</summary>
        public bool OnPhone(Song song) => titles.Contains(Words(song));

        public void Know(IEnumerable<Song> more) { foreach (var s in more) { known[s.Id] = s; } }

        /// <summary>Plays the phone's own copy of a finished download, if the library has it.</summary>
        public void PlayFile(string name)
        {
            string wanted = MediaLibrary.SearchKey(name);
            var song = songs.FirstOrDefault(s => MediaLibrary.SearchKey(s.Title) is { Length: > 2 } title && wanted.Contains(title) && wanted.Length - title.Length < 12)
                ?? songs.Where(s => MediaLibrary.SearchKey(s.Title) is { Length: > 2 } title && wanted.Contains(title)).OrderByDescending(s => s.Title.Length).FirstOrDefault();
            if (song != null) { Playback.Play(activity, new List<Song> { song }, 0); }
        }

        sealed class LibraryObserver : ContentObserver
        {
            readonly Handler handler;
            readonly ThemeScreen screen;
            readonly Action reload;

            public LibraryObserver(Handler handler, ThemeScreen screen) : base(handler)
            {
                (this.handler, this.screen) = (handler, screen);
                reload = screen.LoadLibrary;
            }

            // a copied album arrives as many changes: read the library once, when they have settled
            public override void OnChange(bool selfChange)
            {
                handler.RemoveCallbacks(reload);
                handler.PostDelayed(reload, ReloadDelayMs);
            }
        }
    }

    /// <summary>Tells screen readers what the themes draw: every control with its words, which can be activated like a button.</summary>
    internal sealed class ThemeReader : AndroidX.CustomView.Widget.ExploreByTouchHelper
    {
        readonly Dictionary<int, (Rect Bounds, string Words)> items = new Dictionary<int, (Rect, string)>();

        public ThemeReader(View view) : base(view) { }

        void Read()
        {
            items.Clear();
            int n = 0;
            foreach (string line in ThemeEngine.Labels().Split('\n'))
            {
                var p = line.Split('\t');
                if (p.Length < 6 || p[5].Length == 0) { continue; }
                items[n++] = (new Rect(int.Parse(p[1]), int.Parse(p[2]), int.Parse(p[3]), int.Parse(p[4])), p[5]);
            }
        }

        protected override int GetVirtualViewAt(float x, float y)
        {
            Read();
            // later ones lie on top
            for (int i = items.Count - 1; i >= 0; i--) { if (items[i].Bounds.Contains((int)x, (int)y)) { return i; } }
            return InvalidId;
        }

        protected override void GetVisibleVirtualViews(IList<Java.Lang.Integer> ids)
        {
            Read();
            foreach (int i in items.Keys) { ids.Add(Java.Lang.Integer.ValueOf(i)); }
        }

        protected override void OnPopulateNodeForVirtualView(int id, AndroidX.Core.View.Accessibility.AccessibilityNodeInfoCompat node)
        {
            var (bounds, words) = items.TryGetValue(id, out var item) ? item : (new Rect(0, 0, 1, 1), " ");
            node.ContentDescription = words;
#pragma warning disable CS0618 // the helper checks these bounds itself
            node.SetBoundsInParent(bounds);
#pragma warning restore CS0618
            node.ClassName = "android.widget.Button";
            node.AddAction(AndroidX.Core.View.Accessibility.AccessibilityNodeInfoCompat.ActionClick);
            node.Clickable = true;
        }

        protected override bool OnPerformActionForVirtualView(int id, int action, Bundle arguments)
        {
            if (action != AndroidX.Core.View.Accessibility.AccessibilityNodeInfoCompat.ActionClick || !items.TryGetValue(id, out var item)) { return false; }
            ThemeEngine.Touch(0, item.Bounds.ExactCenterX(), item.Bounds.ExactCenterY());
            ThemeEngine.Touch(2, item.Bounds.ExactCenterX(), item.Bounds.ExactCenterY());
            return true;
        }
    }
}
