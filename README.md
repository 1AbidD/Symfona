<div align="center">

<img src="Seeker/Resources/mipmap-xxxhdpi/ic_launcher_round.png" width="112" alt="Symfona icon">

<h1>Symfona</h1>

<p><strong>A music player and Soulseek client for Android, with 20 animated themes drawn in Rust.</strong></p>

<p>An unofficial fork of <a href="https://github.com/ssenwako/MusicBay">MusicBay</a> by ssenwako.</p>

<p>
  <a href="https://github.com/1AbidD/Symfona/releases/latest"><img src="https://img.shields.io/github/v/release/1AbidD/Symfona?label=release&color=D50B47" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/platform-Android%206.0%2B-3DDC84?logo=android&logoColor=white" alt="Android 6.0 or newer">
  <img src="https://img.shields.io/badge/.NET-10-512BD4?logo=dotnet&logoColor=white" alt=".NET 10">
  <img src="https://img.shields.io/badge/Rust-themes%20and%20Soulseek%20client-B7410E?logo=rust&logoColor=white" alt="Themes and Soulseek client in Rust">
  <img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only">
</p>

<p>
  <a href="#download">Download</a> &nbsp;&middot;&nbsp;
  <a href="#themes">Themes</a> &nbsp;&middot;&nbsp;
  <a href="#whats-new">What's new</a> &nbsp;&middot;&nbsp;
  <a href="#screenshots">Screenshots</a> &nbsp;&middot;&nbsp;
  <a href="#features">Features</a> &nbsp;&middot;&nbsp;
  <a href="#rust">Rust</a> &nbsp;&middot;&nbsp;
  <a href="#build-from-source">Build</a> &nbsp;&middot;&nbsp;
  <a href="#contributing">Contributing</a> &nbsp;&middot;&nbsp;
  <a href="#credits">Credits</a> &nbsp;&middot;&nbsp;
  <a href="#license">License</a>
</p>

<img src="docs/screenshots/themes/banner.webp" alt="Six of the 20 themes: Kolam Koi, Alur, Pasar Malam, Kawung, Huruf Raksasa and Satu Jempol" width="100%">

</div>

<hr>

<p>
  Symfona plays the music on your phone, and finds more of it on the Soulseek network. It has no ads and no paid
  features, and playing your own music needs no account. An optional streaming mode plays YouTube Music through the same
  player.
</p>

<p>
  This fork starts from MusicBay 0.1.7. It adds 20 themes, more ways to make the app your own, and a Soulseek client
  moved from C# to Rust. The project is experimental, so expect rough edges.
</p>

<h2 id="download">Download</h2>

<ol>
  <li>On your phone, open the <a href="https://github.com/1AbidD/Symfona/releases/latest">latest release</a> and download the <code>Symfona-&hellip;.apk</code> file, about 22 MB.</li>
  <li>Open it. Android asks once whether your browser may install apps.</li>
  <li>Start Symfona and allow access to your music.</li>
</ol>

<p>
  It needs a 64-bit phone with Android 6.0 or newer. Later versions are offered inside the app. Symfona is a separate app
  from <a href="https://github.com/ssenwako/MusicBay">MusicBay</a>, so both can be installed.
</p>

<h2 id="themes">Themes</h2>

<p>
  Each theme is a complete look for Home, Search, Library, Downloads and the player, with its own layout, type and
  movement. Rust draws them on the GPU and stops drawing when nothing moves, to save battery. To change theme, go to
  Settings &rsaquo; Appearance &rsaquo; Theme. Inside a theme, the gear on Home opens the same choice.
</p>

<table>
  <tr>
    <td align="center" valign="top" width="25%"><img src="docs/screenshots/themes/01-alur.webp" alt="Alur theme, Home" width="200"><br><sub><strong>Alur</strong><br>Groove. The seek bar is the outermost groove of a record.</sub></td>
    <td align="center" valign="top" width="25%"><img src="docs/screenshots/themes/02-terang-jelas.webp" alt="Terang Jelas theme, Home" width="200"><br><sub><strong>Terang Jelas</strong><br>Bright and clear. Buttons as wide as the screen that say what they do.</sub></td>
    <td align="center" valign="top" width="25%"><img src="docs/screenshots/themes/03-bentuk-dasar.webp" alt="Bentuk Dasar theme, Home" width="200"><br><sub><strong>Bentuk Dasar</strong><br>Basic shapes. Circle, square and triangle are the buttons and covers.</sub></td>
    <td align="center" valign="top" width="25%"><img src="docs/screenshots/themes/04-garis-waktu.webp" alt="Garis Waktu theme, Home" width="200"><br><sub><strong>Garis Waktu</strong><br>Timeline. The line under a song is as long as the song.</sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/themes/05-stabilo.webp" alt="Stabilo theme, Home" width="200"><br><sub><strong>Stabilo</strong><br>Highlighter. A notebook. The title is marked as far as the song has played.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/06-menjelang-tidur.webp" alt="Menjelang Tidur theme, Home" width="200"><br><sub><strong>Menjelang Tidur</strong><br>Before sleep. True black, and a moon that wanes with the sleep timer.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/07-pita.webp" alt="Pita theme, Home" width="200"><br><sub><strong>Pita</strong><br>Tape. Cassettes. The left reel empties into the right one.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/08-peti-vinyl.webp" alt="Peti Vinyl theme, Home" width="200"><br><sub><strong>Peti Vinyl</strong><br>Record crate. Thick lines, and albums as spines in a crate.</sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/themes/09-sampul-depan.webp" alt="Sampul Depan theme, Home" width="200"><br><sub><strong>Sampul Depan</strong><br>Front cover. A magazine that takes its color from the cover.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/10-balok.webp" alt="Balok theme, Home" width="200"><br><sub><strong>Balok</strong><br>Blocks. Downloads are blocks that fill up and stack.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/11-pasar-malam.webp" alt="Pasar Malam theme, Home" width="200"><br><sub><strong>Pasar Malam</strong><br>Night market. Albums are stalls. The song is a martabak, eaten slice by slice.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/12-jalur-lagu.webp" alt="Jalur Lagu theme, Home" width="200"><br><sub><strong>Jalur Lagu</strong><br>Song line. Albums are train lines, and songs are stations.</sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/themes/13-kelir.webp" alt="Kelir theme, Home" width="200"><br><sub><strong>Kelir</strong><br>Shadow screen. A shadow puppet stage whose lamp moves with the song.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/14-kawung.webp" alt="Kawung theme, Home" width="200"><br><sub><strong>Kawung</strong><br>A batik motif. Every song weaves its own batik, dyed while it plays.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/15-peta-bintang.webp" alt="Peta Bintang theme, Home" width="200"><br><sub><strong>Peta Bintang</strong><br>Star map. Albums are constellations. A song draws one as it plays.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/16-kebun.webp" alt="Kebun theme, Home" width="200"><br><sub><strong>Kebun</strong><br>Garden. Albums are plants. A song opens a flower petal by petal.</sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/themes/17-struk.webp" alt="Struk theme, Home" width="200"><br><sub><strong>Struk</strong><br>Receipt. The queue is a till receipt, and its barcode is the song.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/18-kolam-koi.webp" alt="Kolam Koi theme, Home" width="200"><br><sub><strong>Kolam Koi</strong><br>Koi pond. Albums are koi. One swims a full circle for every song.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/19-huruf-raksasa.webp" alt="Huruf Raksasa theme, Home" width="200"><br><sub><strong>Huruf Raksasa</strong><br>Giant letters. The title fills with color as the song plays.</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/20-satu-jempol.webp" alt="Satu Jempol theme, Home" width="200"><br><sub><strong>Satu Jempol</strong><br>One thumb. Everything to press is within reach of one thumb.</sub></td>
  </tr>
</table>

<details>
<summary><strong>The player in all 20 themes</strong></summary>

<br>

<table>
  <tr>
    <td align="center" valign="top" width="25%"><img src="docs/screenshots/themes/01-alur-player.webp" alt="Alur theme, player" width="200"><br><sub><strong>Alur</strong></sub></td>
    <td align="center" valign="top" width="25%"><img src="docs/screenshots/themes/02-terang-jelas-player.webp" alt="Terang Jelas theme, player" width="200"><br><sub><strong>Terang Jelas</strong></sub></td>
    <td align="center" valign="top" width="25%"><img src="docs/screenshots/themes/03-bentuk-dasar-player.webp" alt="Bentuk Dasar theme, player" width="200"><br><sub><strong>Bentuk Dasar</strong></sub></td>
    <td align="center" valign="top" width="25%"><img src="docs/screenshots/themes/04-garis-waktu-player.webp" alt="Garis Waktu theme, player" width="200"><br><sub><strong>Garis Waktu</strong></sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/themes/05-stabilo-player.webp" alt="Stabilo theme, player" width="200"><br><sub><strong>Stabilo</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/06-menjelang-tidur-player.webp" alt="Menjelang Tidur theme, player" width="200"><br><sub><strong>Menjelang Tidur</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/07-pita-player.webp" alt="Pita theme, player" width="200"><br><sub><strong>Pita</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/08-peti-vinyl-player.webp" alt="Peti Vinyl theme, player" width="200"><br><sub><strong>Peti Vinyl</strong></sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/themes/09-sampul-depan-player.webp" alt="Sampul Depan theme, player" width="200"><br><sub><strong>Sampul Depan</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/10-balok-player.webp" alt="Balok theme, player" width="200"><br><sub><strong>Balok</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/11-pasar-malam-player.webp" alt="Pasar Malam theme, player" width="200"><br><sub><strong>Pasar Malam</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/12-jalur-lagu-player.webp" alt="Jalur Lagu theme, player" width="200"><br><sub><strong>Jalur Lagu</strong></sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/themes/13-kelir-player.webp" alt="Kelir theme, player" width="200"><br><sub><strong>Kelir</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/14-kawung-player.webp" alt="Kawung theme, player" width="200"><br><sub><strong>Kawung</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/15-peta-bintang-player.webp" alt="Peta Bintang theme, player" width="200"><br><sub><strong>Peta Bintang</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/16-kebun-player.webp" alt="Kebun theme, player" width="200"><br><sub><strong>Kebun</strong></sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/themes/17-struk-player.webp" alt="Struk theme, player" width="200"><br><sub><strong>Struk</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/18-kolam-koi-player.webp" alt="Kolam Koi theme, player" width="200"><br><sub><strong>Kolam Koi</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/19-huruf-raksasa-player.webp" alt="Huruf Raksasa theme, player" width="200"><br><sub><strong>Huruf Raksasa</strong></sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/themes/20-satu-jempol-player.webp" alt="Satu Jempol theme, player" width="200"><br><sub><strong>Satu Jempol</strong></sub></td>
  </tr>
</table>

</details>

<p>
  Prefer something calmer? <em>Classic</em> is the original look, in light and dark. It is the one you start with, and the
  one in the <a href="#screenshots">screenshots</a> below.
</p>

<h2 id="whats-new">What's new in this fork</h2>

<table>
  <tr>
    <th align="left" width="180">Change</th>
    <th align="left">What it does</th>
  </tr>
  <tr>
    <td><strong>20 themes</strong></td>
    <td>Complete looks for the whole app, drawn by Rust. See <a href="#themes">Themes</a>.</td>
  </tr>
  <tr>
    <td><strong>Queues and playlists to keep</strong></td>
    <td>Download a whole YouTube Music queue or someone's playlist, and it becomes a playlist in your Library. Only for music you have the right to keep.</td>
  </tr>
  <tr>
    <td><strong>Copy between playlists</strong></td>
    <td>Copy songs from one playlist to another. Songs that are already there are skipped.</td>
  </tr>
  <tr>
    <td><strong>Sleep timer</strong></td>
    <td>Stop after a number of minutes or at the end of the album. It is in the &#8942; menu of the player, in the themes that have one there, and always on screen in <em>Menjelang Tidur</em>.</td>
  </tr>
  <tr>
    <td><strong>Your own look</strong></td>
    <td>For the classic look: put your own picture behind Home and the player, choose how much it is dimmed and blurred, and pick one of eight accent colors. Find it under Settings &rsaquo; Appearance; Reset appearance brings the original look back.</td>
  </tr>
  <tr>
    <td><strong>Spinning disc</strong></td>
    <td>Also for the classic look: show the song as a vinyl record that turns while it plays, with the album cover or your own picture as the label.</td>
  </tr>
  <tr>
    <td><strong>Playlist covers</strong></td>
    <td>Use the cover of any song in the playlist, or a picture from your phone.</td>
  </tr>
  <tr>
    <td><strong>Library sort</strong></td>
    <td>Sort by name or by date added. Each tab remembers its own order.</td>
  </tr>
  <tr>
    <td><strong>Downloads sort</strong></td>
    <td>Sort transfers by newest, oldest, or name.</td>
  </tr>
  <tr>
    <td><strong>Playback speed</strong></td>
    <td>0.5&times; to 2&times;, set for one song or a whole playlist, and remembered. Speed stays at 1&times; while bit-perfect is on.</td>
  </tr>
  <tr>
    <td><strong>Fairer shuffle</strong></td>
    <td>Every song plays once before any repeats, and Previous goes back through the order you heard.</td>
  </tr>
  <tr>
    <td><strong>Delete from phone</strong></td>
    <td>Delete a song file from inside the app. It asks first, because this cannot be undone.</td>
  </tr>
  <tr>
    <td><strong>Fixes</strong></td>
    <td>YouTube Music search works again on phones where it failed with an error, FLAC files are no longer labelled WAV, and the player stops with a clear message when YouTube refuses to play.</td>
  </tr>
  <tr>
    <td><strong>Soulseek client in Rust</strong></td>
    <td>Replaces the C# client in the releases of this fork. See <a href="#rust">Rust</a>.</td>
  </tr>
</table>

<h2 id="screenshots">Screenshots</h2>

<h3>Choosing a look</h3>

<table>
  <tr>
    <td align="center" width="33%"><img src="docs/screenshots/theme-picker.png" alt="Theme picker with live previews" width="240"><br><sub>Theme picker, with live previews</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/theme-menu.png" alt="Menu that opens from the gear in a theme" width="240"><br><sub>The gear in every theme</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/appearance.png" alt="Appearance settings: theme, accent color, background image, dim and blur, player artwork" width="240"><br><sub>Appearance settings</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/custom-theme.png" alt="Classic Home over a custom background picture" width="240"><br><sub>Your own background</sub></td>
    <td align="center"><img src="docs/screenshots/spinning-disc.png" alt="Player showing the song as a vinyl record" width="240"><br><sub>Spinning disc</sub></td>
    <td align="center"><img src="docs/screenshots/playlist-cover.png" alt="Playlist page with a chosen cover" width="240"><br><sub>Playlist cover</sub></td>
  </tr>
</table>

<h3>The classic look</h3>

<table>
  <tr>
    <td align="center" width="33%"><img src="docs/screenshots/home.png" alt="Home in light mode" width="240"><br><sub>Home</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/songs.png" alt="Library showing songs A to Z" width="240"><br><sub>Songs</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/now-playing.png" alt="Now Playing in light mode" width="240"><br><sub>Now Playing</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/home-dark.png" alt="Home in dark mode" width="240"><br><sub>Home, dark</sub></td>
    <td align="center"><img src="docs/screenshots/albums.png" alt="Library showing albums in dark mode" width="240"><br><sub>Albums, dark</sub></td>
    <td align="center"><img src="docs/screenshots/album.png" alt="Album page in dark mode" width="240"><br><sub>Album, dark</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/sound.png" alt="Sound screen with the equalizer on" width="240"><br><sub>Equalizer</sub></td>
    <td align="center"><img src="docs/screenshots/library-sort.png" alt="Library sort choices: name or date added" width="240"><br><sub>Library sort</sub></td>
    <td align="center"><img src="docs/screenshots/playback-speed.png" alt="Speed choices for a song, from 0.5 to 2 times" width="240"><br><sub>Playback speed</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/search-source.png" alt="Choice between the Soulseek network and YouTube Music" width="240"><br><sub>Where to search</sub></td>
    <td align="center"><img src="docs/screenshots/streaming-mode.png" alt="Dialog explaining streaming mode" width="240"><br><sub>Streaming mode</sub></td>
    <td align="center"><img src="docs/screenshots/tour.png" alt="First-run tour highlighting the Home tab" width="240"><br><sub>First-run tour</sub></td>
  </tr>
</table>

<p><sub>The songs, artists and covers in these pictures are made up.</sub></p>

<h2 id="features">Features</h2>

<h3>Music player</h3>

<table>
  <tr>
    <th align="left" width="180">Feature</th>
    <th align="left">What it does</th>
  </tr>
  <tr>
    <td><strong>Home</strong></td>
    <td>Recently played songs, recently added music, albums, and playlists, each one tap away.</td>
  </tr>
  <tr>
    <td><strong>Library</strong></td>
    <td>Browse by songs A&ndash;Z, albums, artists, and playlists. Search across all of them, with accents ignored. Choose which folders appear.</td>
  </tr>
  <tr>
    <td><strong>Albums and covers</strong></td>
    <td>Each music folder is an album. An image such as <code>cover.jpg</code> or <code>folder.jpg</code> becomes its cover, with embedded artwork as the fallback.</td>
  </tr>
  <tr>
    <td><strong>Playlists and queue</strong></td>
    <td>Create, rename, reorder, and delete playlists, give them covers, and copy songs between them. Add a song or a whole album, or use Play next and Add to queue.</td>
  </tr>
  <tr>
    <td><strong>Now Playing</strong></td>
    <td>Shows the file format, such as FLAC &middot; 44.1 kHz &middot; 16-bit, with a background tinted by the artwork. Controls also appear on the lock screen and respond to headset buttons.</td>
  </tr>
  <tr>
    <td><strong>Audio output</strong></td>
    <td>Shows where sound is going: phone speaker, wired, USB, or the name of the Bluetooth device. Playback pauses when headphones disconnect.</td>
  </tr>
  <tr>
    <td><strong>Equalizer</strong></td>
    <td>15 bands from 25 Hz to 16 kHz, &plusmn;15 dB, with a preamp and twelve presets. Boosts lower the overall level instead of clipping. Requires Android 9 or newer.</td>
  </tr>
  <tr>
    <td><strong>Bit-perfect</strong></td>
    <td>Sends audio to a USB DAC with no mixing or resampling on Android 14 or newer. Files up to 16-bit only for now. Bluetooth and the phone speaker always use the system mixer.</td>
  </tr>
</table>

<h3>Soulseek</h3>

<table>
  <tr>
    <th align="left" width="180">Feature</th>
    <th align="left">What it does</th>
  </tr>
  <tr>
    <td><strong>Search and download</strong></td>
    <td>Search the Soulseek network with filters and a wishlist, and download songs or whole folders.</td>
  </tr>
  <tr>
    <td><strong>Community</strong></td>
    <td>Share your music, browse other users, send messages, and join chatrooms. Port forwarding is set up for you where the router allows it.</td>
  </tr>
</table>

<h3>Streaming mode (extra)</h3>

<table>
  <tr>
    <th align="left" width="180">Feature</th>
    <th align="left">What it does</th>
  </tr>
  <tr>
    <td><strong>Where to find it</strong></td>
    <td>The first time you tap Search, choose <em>Soulseek network</em> or <em>YouTube Music</em>. Search then opens the one you used last; tap Search again to switch. Picking YouTube Music always shows what streaming mode is first.</td>
  </tr>
  <tr>
    <td><strong>Listen</strong></td>
    <td>Search YouTube Music for songs and albums, open album and artist pages, and play through Symfona's own player: no ads, with the equalizer, and with the screen off.</td>
  </tr>
  <tr>
    <td><strong>Limits</strong></td>
    <td>YouTube sometimes asks for proof that you are not a bot and then refuses to play songs in Symfona. Search keeps working, and the app tells you when this happens. It is YouTube's decision, so playback is not guaranteed.</td>
  </tr>
  <tr>
    <td><strong>Download</strong></td>
    <td>Save a song, an album, a queue or a whole playlist to <code>Music/Symfona</code>, only for music you have the right to keep. Downloading other music breaks YouTube's terms and may break the law where you live.</td>
  </tr>
  <tr>
    <td><strong>Start screen</strong></td>
    <td>Before a search it reads like Home: recently played, albums you opened, and your playlists. A search shows albums and songs together, or albums only.</td>
  </tr>
  <tr>
    <td><strong>Sign-in (optional)</strong></td>
    <td>Sign in to see your YouTube Music playlists and Liked Music. Use a spare Google account, not your main one: Google does not allow third-party apps to use YouTube Music this way and may suspend the account. The app warns about this before every sign-in. The session is stored encrypted on the phone, and Sign out removes it.</td>
  </tr>
</table>

<h3>App</h3>

<table>
  <tr>
    <th align="left" width="180">Feature</th>
    <th align="left">What it does</th>
  </tr>
  <tr>
    <td><strong>First-run tour</strong></td>
    <td>On a new install, a short walkthrough lights up each part of the app in turn: Home, Search, Library, Downloads, and Account. People who update from an older version don't see it.</td>
  </tr>
  <tr>
    <td><strong>Updates</strong></td>
    <td>When this fork has a new release, the app offers it on launch with a list of what changed. You choose Update or Later, and Android asks before installing. A version you build yourself is signed with a different key, so Android will not install a release over it: uninstall yours first.</td>
  </tr>
  <tr>
    <td><strong>Design</strong></td>
    <td><a href="#themes">20 themes</a>, or the classic look in light and dark with translucent glass bars, eight accent colors, and your own background picture.</td>
  </tr>
</table>

<h2 id="rust">Rust</h2>

<p>
  Two parts of the app are in Rust: the themes you see, and the Soulseek client. C# does the rest. GitHub's language bar
  shows mostly C# because it also counts the Soulseek.NET library and the code this app is based on.
</p>

<table>
  <tr>
    <th align="left" width="180">Part</th>
    <th align="left">Status</th>
  </tr>
  <tr>
    <td><strong>Soulseek client</strong></td>
    <td>In Rust, in <a href="rust/musicbay-core"><code>rust/musicbay-core</code></a>: login, search, browsing, downloads, uploads and the distributed network. This fork's releases use it. When you build the app yourself it is off unless you add <code>-p:UseRustClient=true</code>.</td>
  </tr>
  <tr>
    <td><strong>Themes</strong></td>
    <td>In Rust, in <a href="rust/symfona-ui"><code>rust/symfona-ui</code></a>: layout, animation and drawing with OpenGL ES, on a thread of its own. Building the app needs <code>rust/build-android.ps1</code> to have run first.</td>
  </tr>
  <tr>
    <td><strong>How it is checked</strong></td>
    <td>The original C# was recorded first, and the Rust code has to give the same results: 5,913 recorded cases and 68 network scenarios, all passing with <code>cargo test</code>. A full test against the real Soulseek server has not been done yet.</td>
  </tr>
  <tr>
    <td><strong>Still in C#</strong></td>
    <td>The classic screens, the music player, YouTube Music streaming, messages and rooms on screen, and settings.</td>
  </tr>
</table>

<p>
  <a href="rust/MAP.md">MAP.md</a> shows how the pieces fit, and <a href="rust/DECISIONS.md">DECISIONS.md</a> explains why
  they were built this way.
</p>

<h2 id="build-from-source">Build from source</h2>

<h3>Requirements</h3>

<ul>
  <li><a href="https://dotnet.microsoft.com/download/dotnet/10.0">.NET SDK</a> 10.0.401 or a later 10.0.4xx patch, with the Android workload</li>
  <li>Android SDK with API level 36</li>
  <li>JDK 17 or newer</li>
  <li>For the themes and the Rust client: <a href="https://rustup.rs">Rust</a>, the Android NDK, and <a href="https://github.com/bbqsrc/cargo-ndk">cargo-ndk</a></li>
</ul>

<h3>Get the code</h3>

<pre><code>git clone https://github.com/1AbidD/Symfona.git
cd Symfona
dotnet workload restore Seeker/Seeker.csproj</code></pre>

<h3>Build the app</h3>

<p>Build the Rust libraries first, in PowerShell:</p>

<pre><code>rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install cargo-ndk
./rust/build-android.ps1</code></pre>

<p>Then build the app. This makes a small APK for 64-bit phones, with the C# Soulseek client:</p>

<pre><code>dotnet build Seeker/Seeker.csproj -c Release -f net10.0-android36.0 -t:SignAndroidPackage -p:AndroidKeyStore=false -p:MusicBayAbis=android-arm64</code></pre>

<h3>Build it with the Rust client</h3>

<p>Add one more option:</p>

<pre><code>dotnet build Seeker/Seeker.csproj -c Release -f net10.0-android36.0 -t:SignAndroidPackage -p:AndroidKeyStore=false -p:MusicBayAbis=android-arm64 -p:UseRustClient=true</code></pre>

<h3>Install it</h3>

<p>
  The APK is written to <code>Seeker/bin/Release/net10.0-android36.0/app.symfona-Signed.apk</code>. It is signed with a
  debug key, so use it for testing only. Symfona has its own app ID, so it can sit next to the original
  MusicBay on your phone. If you installed a Symfona release, uninstall it first: your own build has a different key.
  Uninstalling removes your playlists and settings, but not your music files.
</p>

<p>
  To work without a Soulseek account, build with <code>-c "Debug Mock"</code>. This configuration uses a simulated
  Soulseek server and adds no real network traffic. See <a href="DEVELOPMENT.md">DEVELOPMENT.md</a> for more.
</p>

<h2 id="contributing">Contributing</h2>

<p>
  Changes meant for everyone who uses MusicBay belong in the <a href="https://github.com/ssenwako/MusicBay">original project</a>.
  Changes to the Rust client or the features above belong here.
</p>

<p>
  Contributions go through pull requests. Read <a href="CONTRIBUTING.md">CONTRIBUTING.md</a> first: it covers the
  workflow that avoids conflicts, how to build and test, and the license rules. If you use an AI assistant, point it
  at <a href="AGENTS.md">AGENTS.md</a>.
</p>

<h2 id="credits">Credits</h2>

<p>This fork is built on the work of these projects:</p>

<ul>
  <li>
    <a href="https://github.com/ssenwako/MusicBay">MusicBay</a> by ssenwako, the app this fork is based on. Its design, player,
    library and streaming mode come from there.
  </li>
  <li>
    <a href="https://github.com/jackBonadies/SeekerAndroid">Seeker</a> by Jack Bonadies, the Soulseek client for Android
    that MusicBay is based on. Symfona is not an official Seeker release.
  </li>
  <li>
    A modified version of the <a href="https://github.com/jpdillingham/Soulseek.NET">Soulseek.NET</a> library, used for
    communicating with the Soulseek server and network peers.
  </li>
  <li>
    The unofficial <a href="https://nicotine-plus.github.io/nicotine-plus/doc/SLSKPROTOCOL.html">Soulseek Protocol Documentation</a>
    by the developers of the <a href="https://github.com/nicotine-plus/nicotine-plus">Nicotine+</a> client.
  </li>
  <li>
    <a href="https://github.com/Tyrrrz/YoutubeExplode">YoutubeExplode</a> by Oleksii Holub (LGPL-3.0), used to find the
    audio streams for songs from YouTube Music.
  </li>
  <li>
    <a href="https://github.com/femtovg/femtovg">femtovg</a> (MIT or Apache-2.0), used to draw the themes, and the open fonts
    they use, all under the SIL Open Font License. The app lists them under About.
  </li>
  <li>
    <a href="https://github.com/mono/taglib-sharp">TagLib#</a> (LGPL-2.1), used to write titles, artists, albums and covers
    into saved songs.
  </li>
</ul>

<p>
  The Soulseek server, which makes the network possible, relies on donations.
  You can <a href="https://www.slsknet.org/donate.php">donate here</a>.
</p>

<h2 id="notice">Notice</h2>

<p>This is a modified version of Soulseek.NET.  It is not maintained by, endorsed by, or affiliated with the Soulseek.NET project or its author(s).</p>

<p>
  This fork is a modified version of MusicBay. It is not maintained by, endorsed by, or affiliated with the original
  project or its author. Please report problems with this fork here, not there.
</p>

<p>
  Symfona is also a modified version of Seeker. It is not maintained by, endorsed by, or affiliated with the Seeker project or
  its author. You are responsible for following the law and the rules of the Soulseek network when you use it.
</p>

<p>
  Symfona is not affiliated with, endorsed by, or connected to YouTube or Google. Streaming from YouTube Music does not
  go through YouTube's official app, so it can stop working whenever YouTube changes its service.
</p>

<h2 id="license">License</h2>

<p>
  Symfona is licensed under the <a href="LICENSE">GNU General Public License v3.0 only</a> (<code>GPL-3.0-only</code>),
  with Additional Terms pursuant to Section 7 of the GPLv3.
</p>
