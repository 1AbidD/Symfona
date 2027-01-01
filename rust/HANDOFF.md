# Handoff: MusicBay Rust port

For a new session. Read [MAP.md](MAP.md) first, then the ADRs it links. Load the `rust-anything` skill (whole-app mode).

## Where it stands (2026-11-30)

- Waves 0 and 1 are done and wired into C# behind `-p:UseRustCore=true` (off by default).
- Wave 2 is done: the codec and every Soulseek message (initialization, server, peer, distributed) are ported and pass all 741 protocol cases. They are not wired yet (ADR-016).
- Wave 3 is under way: the Rust client connects, logs in, sends the configuration messages, handles the messages the server sends on its own (26 events, auto-acknowledgements, kicked from server), makes the 21 server requests the app uses, opens peer connections (directly or through the listener) for user info, browse, folder contents, search, downloads and uploads, answers peers with the app's resolvers, takes part in the distributed network, changes its options while running, closes idle peer connections, and disconnects like C# in all 68 network transcripts. It is not wired yet.
- Wiring is done (ADR-034, ADR-035): `RustSoulseekClient` implements every member the app calls (connection, server events and requests, peers, browse, search, downloads, uploads, the resolvers, reconfigure), and all 68 network scenarios replayed through it give C#'s transcripts. `Seeker/SeekerApplication.cs` creates it when built with `-p:UseRustClient=true`; the default build still uses Soulseek.NET. It has not run on a device yet.
- `cargo test` holds the port to 5,913 recorded C# cases and 68 network transcripts. `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean.

## Next unit

Run the app with the Rust client on a phone (ADR-021). A debug-signed Release APK with it was built on 2026-11-30 for arm64 only (18.5 MB, against 17.6 MB for 0.1.7): `Seeker/bin/Release/net10.0-android36.0/app.musicbay-Signed.apk`. `-c Debug` makes a 165 MB APK (four ABIs, untrimmed), and all four ABIs in Release make 56 MB; `-p:MusicBayAbis` limits the ABIs for the app project only, since `RuntimeIdentifiers` on the command line breaks the library projects. That build used .NET SDK 10.0.401 and the Android workload, installed per user in `%LOCALAPPDATA%\Microsoft\dotnet` (the SDK in Program Files is 10.0.302). To rebuild, run from the repository root with that `dotnet` first on PATH, after `rust\build-android.ps1` if the Rust code changed:

```powershell
$env:DOTNET_ROOT = "$env:LOCALAPPDATA\Microsoft\dotnet"; $env:PATH = "$env:DOTNET_ROOT;$env:PATH"; $a = "-c","Release","-f","net10.0-android36.0","-p:AndroidKeyStore=false","-p:UseRustClient=true","-p:MusicBayAbis=android-arm64"; dotnet build Seeker/Seeker.csproj @a -t:Clean; dotnet build Seeker/Seeker.csproj @a -t:SignAndroidPackage
```

It is debug-signed, so a phone with a release build of MusicBay has to uninstall that first.

The owner runs the real-server smoke test: log in, search, browse a user, download a file, let someone download from you, and check that the transfer list and notifications update. Things not proven by the transcripts:
- The app's real code paths: the ContentResolver streams, the speed-limit governors, and the upload queue's slot callbacks.
- Callbacks from Rust threads on Android.
- A C# event handler that calls back into the client while Rust is raising an event.

`RustSoulseekClient` is in `Common/Native/RustSoulseekClient.cs` (connection, server requests, events) and `RustSoulseekClient.Peers.cs` (peers, search, transfers, asks). The members the app does not call still throw NotSupportedException from `RustSoulseekClient.Stubs.cs`, which `python rust/tools/gen_client_stubs.py` regenerates from `ISoulseekClient.cs`, skipping what the hand-written partials implement.

To prove a change to the client end to end, rebuild the DLL (`cargo build --release -p musicbay-core`), then from `rust/recorder` replay the scenarios through the Rust client and compare:

```powershell
$env:PATH = "$PWD\..\target\release;$env:PATH"; $env:MB_RUST_CLIENT = "1"; dotnet run -p:UseRustClient=true -- ../musicbay-core/tests/cases
```

```powershell
python tools/compare_rust_client.py
```

`MB_SCENARIOS=name1,name2` limits the replay. A full replay takes about 8 minutes.

The wave-3 decisions are ADR-018 to ADR-034. Done so far: `client/mod.rs` (connect, login, configuration, disconnect), `client/server_handler.rs` (server messages, events, waits), `client/requests.rs` (the 21 server requests the app calls), `client/peers.rs` (listener, peer message connections, user end point, user info, browse, folder contents), `client/search.rs` (search), `client/transfers.rs` (downloads and uploads), `client/responder.rs` (answers to peers and to the server's FileSearch), `client/distributed.rs` (the distributed network). Transcripts can call client methods (`Calls` in `Wave3.cs`, `call` in `tests/network.rs`); rules with the same code answer in turn; fake peers and port markers are in ADR-026.

Known limits left as `shortcut:` comments: only searches and transfers can be cancelled, there is no transfer token bucket, and the distributed and peer events the app does not use are left out.

Run the recorder from `recorder/` itself (`cd recorder; dotnet run -- ../musicbay-core/tests/cases`): its `global.json` picks the installed SDK, and the root one asks for 10.0.401. Never write a source file from Python with `open(..., 'w')` before the new text is built: an exception empties the file (this happened twice to recorder files).

How the message units were done (reuse it for any byte format):

1. Read its C# file in `Seeker/Soulseek.NET-master/src/Messaging/Messages/`.
2. Add inputs to `recorder/Wave2Peer.cs`, or a new partial of `Wave2`, using the existing helpers: `New`, `Bytes`, `Static`, `Parse`, `Encode`, `Raw`, `Raw4`, `PeerZ`. Include error paths. Write C# test strings as plain strings, never `@""`: a verbatim string leaves Unicode escapes unprocessed, so the test string holds the six characters of the escape instead of the letter. Then run `dotnet run -- ../musicbay-core/tests/cases` from `recorder/`.
3. Port it in `messages.rs` and add its `fn` name to `protocol_matches_csharp` in `tests/recorded_cases.rs`.
4. Run `cargo test`. Every case must match, and the recorded cases are never edited.

## Known gaps

- No APK has been run on a device with `UseRustCore=true` or `UseRustClient=true`. The `UseRustClient` APK builds (see Next unit).
- The UI stays C# (ADR-017): after the network layer comes the rest of `Common/`.

## Build commands

```powershell
cd rust; cargo test; cargo clippy --all-targets -- -D warnings
```

```powershell
rust\build-android.ps1
```
