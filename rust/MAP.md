# MusicBay Rust port: map

**Goal:** move MusicBay's logic and the Soulseek protocol into one Rust library, `musicbay-core`, called from the existing C# Android app (ADR-001).

- Decisions: [DECISIONS.md](DECISIONS.md) (ADR-001 to ADR-025)
- Full unit plan from `rust-anything analyze --whole-app`: [plan.md](plan.md)

## How it fits together

| Piece | Where |
| --- | --- |
| Rust crate | `musicbay-core/` (`version_compare.rs`, `filter.rs`, `keywords.rs`, `browse.rs`, the whole Soulseek message layer in `protocol/`, .NET rules in `dotnet.rs`, C ABI in `ffi.rs`) |
| C# bridge | `Common/Native/RustCore.cs`, used inside `#if RUST_CORE` in each ported C# function |
| Kill switch | `-p:UseRustCore=true` (in `Common.csproj` and `Seeker.csproj`). Off by default: the app runs only C# |
| Android libraries | `build-android.ps1` writes `target/jniLibs/<abi>/libmusicbay_core.so` for the 4 ABIs |
| Proof | `recorder/` records the C# output, and `cargo test` checks Rust against it (ADR-012). For the network client, the recorder runs C# against a fake server and `tests/network.rs` replays the transcripts (ADR-021) |

Check a unit:

```powershell
cd rust; cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test
```

End to end, C# through Rust (needs `target/release/musicbay_core.dll` on `PATH`):

```powershell
cd rust; cargo build --release; $env:PATH = "$PWD\target\release;$env:PATH"; dotnet run --project recorder -p:UseRustCore=true -- $env:TEMP\via-rust
```

Then compare `$env:TEMP\via-rust\*.jsonl` with `musicbay-core/tests/cases/` byte for byte.

## Units

States: `open`, `claimed by <session> <date>`, `done`, `not ported`.

| Wave | Unit | State | Proof |
| ---: | --- | --- | --- |
| 0 | `Common/VersionCompare.cs` | done 2026-11-26 | 2809/2809 cases, C# through Rust byte-identical |
| 0 | `SearchFilter.ParseFilterString` (used by `Common/Filtering/TextFilter.cs`) | done 2026-11-26 | 88/88 cases, C# through Rust byte-identical |
| 0 | `Common/Logging/` | not ported (ADR-011) | |
| 1 | Keyword chips: `ChipsHelper.getKeywords`, `AddKeywordsFromFolderName`, `KeywordHelper` | done 2026-11-26 | 366 scenarios + 613 helper cases, C# through Rust byte-identical |
| 1 | `BrowseUtils.IsCurrentSearchMoreRestrictive` | done 2026-11-26 | 1296/1296 cases, C# through Rust byte-identical |
| 1 | Rest of `Common/Search/` (`MatchesCriteria`, `MatchesChipCriteria`, `CalculateChipItems`, comparers) | waits for the protocol (ADR-013) | |
| 1 | Rest of `Common/Browse/` (`CreateTreeFromFlatList`, `FilterDirectory`, `GetLongestCommonParent`) | waits for the protocol (ADR-013) | |
| 2 | Protocol codec: `MessageBuilder`, `MessageReader`, `ReadFile`/`ReadDirectory`, zlib (`protocol/codec.rs`) | done 2026-11-26 | through the messages below |
| 2 | Initialization, login and all peer messages: `PeerInit`, `PierceFirewall`, `LoginRequest`, `LoginResponse`, search, browse, folder contents, transfer request and response, queue, place in queue, upload denied and failed, user info (`protocol/messages.rs`) | done 2026-11-26, not wired (ADR-016) | 741/741 protocol cases (with the server messages) |
| 2 | All 76 server messages: 41 outgoing, 37 incoming (`protocol/server.rs`) | done 2026-11-26, not wired (ADR-016) | included above |
| 2 | Distributed messages: ping, search request, branch level and root, child depth (`messages::distributed`) | done 2026-11-26, not wired (ADR-016) | included above |
| 3 | Client: connect, login, configuration messages, disconnect, server connection, waiter (`client/`) | done 2026-11-26, not wired | 68/68 network transcripts (`tests/network/`), with the rows below |
| 3 | Client: server message handler and its 26 events, auto-acknowledging private messages and privilege notifications, kicked from server (`client/server_handler.rs`) | done 2026-11-26, not wired | included above |
| 3 | Client: the 21 server request methods the app calls (watch user, statistics, status, shared counts, rooms, tickers, messages, private rooms, privileges, password, acknowledgements) and their waits (`client/requests.rs`) | done 2026-11-28, not wired | included above |
| 3 | Client: `ReconfigureOptionsAsync` (listener, port, private rooms, distributed options, auto-acknowledgements; resolvers through `configure_resolvers`) (`client/mod.rs`, ADR-033) | done 2026-11-28, not wired | included above |
| 3 | Client: listener, peer message connections (cache, direct-or-indirect race, PierceFirewall, inbound PeerInit), `GetUserEndPointAsync`, `GetUserInfoAsync` (`client/peers.rs`) | done 2026-11-28, not wired | included above |
| 3 | Client: `BrowseAsync` (without progress events, ADR-027) and `GetDirectoryContentsAsync` (`client/peers.rs`) | done 2026-11-28, not wired | included above |
| 3 | Client: the inactivity timeout of peer connections, 15 s by default (`client/connection.rs`) | done 2026-11-28, not wired | included above |
| 3 | Client: `SearchAsync` with the options, scopes and cancellation the app uses, search responses from peers, the server's ConnectToPeer for firewalled peers (`client/search.rs`, ADR-028) | done 2026-11-28, not wired | included above |
| 3 | Client: answering peers' requests (user info, browse, search, folder contents, queue, download requests) and the server's FileSearch, with the app's resolvers (`client/responder.rs`, ADR-030) | done 2026-11-28, not wired | included above |
| 3 | Client: downloads (`DownloadAsync` as the app calls it, `GetDownloadPlaceInQueueAsync`, transfer connections in all three directions, the peer's queue, UploadDenied and UploadFailed) (`client/transfers.rs`, ADR-029) | done 2026-11-28, not wired | included above |
| 3 | Client: uploads (`UploadAsync` as the app calls it, with its slot callbacks, linger, and the notices to the peer on failure) (`client/transfers.rs`, ADR-031) | done 2026-11-28, not wired | included above |
| 3 | Client: distributed network (parents, children, passing searches on and answering them, branch root, status) (`client/distributed.rs`, ADR-032) | done 2026-11-28, not wired | included above |
| 3 | TCP keepalive on the server connection, as the app sets it (`client/connection.rs`) | done 2026-11-28 | unit test |
| 3 | `RustSoulseekClient` in C# and the `UseRustClient` switch (ADR-019, ADR-024, ADR-034, ADR-035): every member the app calls (connection, server events and requests, peers, browse, search, downloads, uploads, resolvers, reconfigure), and `SeekerApplication` creates it under `RUST_CLIENT` | done 2026-11-30, not run on a device yet | 68/68 network transcripts end to end (`tools/compare_rust_client.py`) |
| 4 | Rest of `Common/` (transfers, services, serialization, settings, share) | open | |
| - | Android UI, services and audio (`Seeker/`) | stays C# (ADR-017) | |

## Known differences and risks

- A lone UTF-16 surrogate in a filter string becomes U+FFFD in the Rust path (UTF-8 conversion). Version strings are not affected.
- The C# filter parser reads numbers with the current culture. The cases were recorded on one machine, so a phone set to a culture with another minus sign may differ.
- `SearchFilter.ParseFilterString` in the Rust path assumes the caller passes fresh flags. Today its only caller, `TextFilter.Set`, does.
- Culture-sensitive `StartsWith` is emulated from what ICU on Windows did with the recorded traps (ADR-014). ICU on Android may treat a rare character differently.
- The heap-sort branch of the introsort port only runs on pathological inputs; no recorded case reaches it.
- Keyword chips through Rust were not benchmarked against C#. It is one call per search, with one MessagePack round trip.
- Not tested on a phone yet: no APK was built with `UseRustCore=true`. The root `global.json` asks for SDK 10.0.401, and this machine has 10.0.302.

## Open questions

- None. The UI stays C# (ADR-017).

## Out of scope

See ADR-003.
