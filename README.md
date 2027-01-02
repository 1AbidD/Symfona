<div align="center">

<img src="Seeker/Resources/mipmap-xxxhdpi/ic_launcher_round.png" width="112" alt="Symfona icon">

<h1>Symfona</h1>

<p><strong>A music player and Soulseek client for Android, with your own themes and a Soulseek client being rewritten in Rust.</strong></p>

<p>An unofficial fork of <a href="https://github.com/ssenwako/MusicBay">MusicBay</a> by ssenwako.</p>

<p>
  <img src="https://img.shields.io/badge/platform-Android%206.0%2B-3DDC84?logo=android&logoColor=white" alt="Android 6.0 or newer">
  <img src="https://img.shields.io/badge/.NET-10-512BD4?logo=dotnet&logoColor=white" alt=".NET 10">
  <img src="https://img.shields.io/badge/Rust-Soulseek%20client-B7410E?logo=rust&logoColor=white" alt="Rust Soulseek client">
  <img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="License: GPL-3.0-only">
</p>

<p>
  <a href="#whats-new">What's new</a> &nbsp;&middot;&nbsp;
  <a href="#screenshots">Screenshots</a> &nbsp;&middot;&nbsp;
  <a href="#features">Features</a> &nbsp;&middot;&nbsp;
  <a href="#rust">Rust</a> &nbsp;&middot;&nbsp;
  <a href="#build-from-source">Build</a> &nbsp;&middot;&nbsp;
  <a href="#contributing">Contributing</a> &nbsp;&middot;&nbsp;
  <a href="#credits">Credits</a> &nbsp;&middot;&nbsp;
  <a href="#license">License</a>
</p>

</div>

<hr>

<p>
  Symfona brings your local music library and Soulseek discovery together in one app, with a clean, iOS-style design
  in light and dark. It has no ads, no account requirement for local playback, and no paid features. An optional
  streaming mode uses YouTube Music through the same player.
</p>

<p>
  This fork starts from MusicBay 0.1.7. It adds ways to make the app your own, and moves the Soulseek client from C# to
  Rust, along with 20 optional themes. The classic screens, the music player and streaming are still C#.
</p>

<blockquote>
  <p>
    <strong>Project status:</strong> experimental. Get the APK from this fork's <a href="https://github.com/1AbidD/Symfona/releases">Releases</a>, for 64-bit Android phones,
    or <a href="#build-from-source">build it yourself</a> if there is none yet. The <a href="https://github.com/ssenwako/MusicBay">original MusicBay</a> does not have the changes below.
  </p>
</blockquote>

<h2 id="whats-new">What's new in this fork</h2>

<table>
  <tr>
    <th align="left" width="180">Change</th>
    <th align="left">What it does</th>
  </tr>
  <tr>
    <td><strong>20 themes</strong></td>
    <td>Complete looks for home, search, library, downloads and the player, each with its own layout, type and movement. They are drawn by Rust. Pick one under Settings &rsaquo; Appearance &rsaquo; Theme; <em>Klasik</em> is the look below.</td>
  </tr>
  <tr>
    <td><strong>Queues and playlists to keep</strong></td>
    <td>Download a whole YouTube Music queue or someone's playlist, and it becomes a playlist in your Library. Songs can be copied from one playlist to another.</td>
  </tr>
  <tr>
    <td><strong>Your own look</strong></td>
    <td>Put your own picture behind Home and the player, choose how much it is dimmed and blurred, and pick one of eight accent colors. Find it under Settings &rsaquo; Appearance; Reset appearance brings the original look back.</td>
  </tr>
  <tr>
    <td><strong>Spinning disc</strong></td>
    <td>Show the song as a vinyl record that turns while it plays, with the album cover or your own picture as the label.</td>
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
    <td>An optional replacement for the C# client. See <a href="#rust">Rust</a>.</td>
  </tr>
</table>

<h2 id="screenshots">Screenshots</h2>

<h3>New in this fork</h3>

<table>
  <tr>
    <td align="center" width="33%"><img src="docs/screenshots/custom-theme.png" alt="Home screen over a custom background picture" width="240"><br><sub>Your own background</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/spinning-disc.png" alt="Player showing the song as a vinyl record" width="240"><br><sub>Spinning disc</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/appearance.png" alt="Appearance settings: accent color, background image, dim and blur, player artwork" width="240"><br><sub>Appearance</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/playlist-cover.png" alt="Playlist page with a chosen cover" width="240"><br><sub>Playlist cover</sub></td>
    <td align="center"><img src="docs/screenshots/library-sort.png" alt="Library sort choices: name or date added" width="240"><br><sub>Library sort</sub></td>
    <td align="center"><img src="docs/screenshots/playback-speed.png" alt="Speed choices for a song, from 0.5 to 2 times" width="240"><br><sub>Playback speed</sub></td>
  </tr>
</table>

<h3>The rest of the app</h3>

<table>
  <tr>
    <td align="center" width="33%"><img src="docs/screenshots/home.png" alt="Home screen" width="240"><br><sub>Home</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/albums.png" alt="Library showing albums with folder covers" width="240"><br><sub>Albums</sub></td>
    <td align="center" width="33%"><img src="docs/screenshots/album.png" alt="Album detail page" width="240"><br><sub>Album</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/songs.png" alt="Library showing songs A to Z" width="240"><br><sub>Songs</sub></td>
    <td align="center"><img src="docs/screenshots/now-playing.png" alt="Now Playing screen" width="240"><br><sub>Now Playing</sub></td>
    <td align="center"><img src="docs/screenshots/sound.png" alt="Sound screen with the equalizer" width="240"><br><sub>Sound</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/streaming-mode.png" alt="Dialog explaining streaming mode" width="240"><br><sub>Streaming mode</sub></td>
    <td align="center"><img src="docs/screenshots/spare-account.png" alt="Warning to use a spare Google account before signing in" width="240"><br><sub>Spare-account warning</sub></td>
    <td align="center"><img src="docs/screenshots/tour.png" alt="First-run tour highlighting the Search tab" width="240"><br><sub>First-run tour</sub></td>
  </tr>
</table>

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
    <td>Create, rename, reorder, and delete playlists, and give them covers. Add a song or a whole album, or use Play next and Add to queue.</td>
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
    <td>Save a song or an album to <code>Music/Symfona</code>, only for music you have the right to keep. Downloading other music breaks YouTube's terms and may break the law where you live.</td>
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
    <td>Light and dark themes, translucent glass bars, eight accent colors, and your own background picture.</td>
  </tr>
</table>

<h2 id="rust">Rust</h2>

<p>
  The goal is to move the app's logic to Rust one piece at a time and keep the Android screens in C#. The first piece is
  the Soulseek client, in <a href="rust/musicbay-core"><code>rust/musicbay-core</code></a>.
</p>

<table>
  <tr>
    <th align="left" width="180">Part</th>
    <th align="left">Status</th>
  </tr>
  <tr>
    <td><strong>Soulseek client</strong></td>
    <td>In Rust: login, search, browsing, downloads, uploads and the distributed network. This fork's releases use it. When you build the app yourself it is off unless you add <code>-p:UseRustClient=true</code>.</td>
  </tr>
  <tr>
    <td><strong>Themes</strong></td>
    <td>In Rust, in <a href="rust/symfona-ui"><code>rust/symfona-ui</code></a>: layout, animation and drawing with OpenGL. Building the app needs <code>rust/build-android.ps1</code> to have run first.</td>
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
