# Rust port decisions

ADRs for the MusicBay Rust port. Numbered in order, never renumbered. A changed decision gets a new ADR that supersedes the old one.

## ADR-001: Rust core library, Android UI stays in C#
Status: accepted (2026-11-26)
Context: MusicBay is an Android app (`net10.0-android36.0`) whose UI uses Android XML views, AndroidX and Material 3. No Rust crate replaces those. The portable logic sits in `Common/` and the vendored `Seeker/Soulseek.NET-master/`.
Decision: Build one Rust library (`musicbay-core`) for the logic and the Soulseek protocol. The existing C# Android app calls it. The UI stays in C# for now.
Consequences: The app keeps running at every step. A full Rust UI (Slint, Dioxus, egui) is out of scope and needs a later ADR.

## ADR-002: Port order, smallest units first
Status: accepted (2026-11-26)
Context: `rust/plan.md` puts the small leaf units in `Common/` in wave 0 with high readiness.
Decision: Port `Common/` leaves first (`VersionCompare`, `Filtering`, `Logging`), then `Common/Search` and `Common/Browse`, then the Soulseek.NET protocol.
Consequences: The first units prove the C# to Rust bridge before any risky code moves.

## ADR-003: Out of scope
Status: accepted (2026-11-26)
Context: Some projects in the repo are not part of the shipped app.
Decision: Do not port `Seeker/Soulseek.NET-master/examples/` (Console, Web API), `Seeker/Mono.Nat-master/Mono.Nat.Console`, `Common/MockSoulseekClient.cs` or `Common/Debug/`.
Consequences: Those stay C# only, as reference or debug tools.

## ADR-004: Toolchain
Status: accepted (2026-11-26)
Context: Rust is not installed on the dev machine. The app ships for 64-bit Android phones.
Decision: Install Rust with `rustup`, add the `aarch64-linux-android` target, and build the `.so` with `cargo-ndk`.
Consequences: Every build of the APK needs the Android NDK and cargo-ndk.

## ADR-005: Licensing of the Rust code
Status: accepted (2026-11-26)
Context: A Rust translation counts as a modified version. `LICENSE` is GPLv3 with Additional Terms, and Soulseek.NET adds its own terms (`Seeker/Soulseek.NET-master/LICENSE`, `NOTICE`). `CONTRIBUTING.md` says how headers must look.
Decision: Every Rust file carries the header from `Seeker/Player/AppUpdater.cs`. A file translated from Soulseek.NET keeps the original copyright lines and adds `Copyright (c) <year> <name>` and `Modified: ported to Rust`. The crate is licensed `GPL-3.0-only` and never published under a name that looks like "Soulseek.NET".
Consequences: Releases with the `.so` keep shipping the full `LICENSE`.

## ADR-006: C ABI bridge, MessagePack for structured data
Status: accepted (2026-11-26)
Context: rust-anything cannot generate C# bindings. The app already depends on MessagePack.
Decision: One `libmusicbay_core.so` exports `extern "C"` functions. C# calls them through `[LibraryImport]`. Strings cross as UTF-8 pointer plus length. Structured values cross as MessagePack bytes. Rust allocates the returned buffers and exports a free function for them.
Consequences: Every exported function needs a thin C# wrapper. Rust never panics across the boundary: each export catches panics and returns an error code.

## ADR-007: Equivalence bar
Status: accepted (2026-11-26)
Context: The Soulseek server and peers parse the wire format exactly.
Decision: Protocol messages must be byte-identical to Soulseek.NET. Other functions must return equal results. The wording of error messages may differ, but the kind of error must match.
Consequences: Protocol units are tested on recorded byte sequences, not only on parsed values.

## ADR-008: Kill switch per unit
Status: accepted (2026-11-26)
Context: The app must stay shippable while units move.
Decision: Each ported unit has a build constant in C# that selects Rust or the old C# code. The C# code is deleted only once the unit is stable. Users never see the switch.
Consequences: Both paths build until a unit's C# is removed.

## ADR-009: Checkpoints
Status: accepted (2026-11-26)
Decision: Stop and report to the user after each wave, with test results and the recorded behavior cases.

## ADR-010: GPL-3.0-only for the crate
Status: accepted (2026-11-26)
Context: README says GPL-3.0-only, but file headers copied from `Seeker/Player/AppUpdater.cs` say "version 3 or any later version". Soulseek.NET code requires GPL-3.0-only.
Decision: The crate's `license` field is `GPL-3.0-only`. File headers are copied verbatim from `AppUpdater.cs`, as `CONTRIBUTING.md` requires.
Consequences: The mismatch between "only" and "or later" headers stays for the owner to resolve in the C# repo.

## ADR-011: Logging stays in C#
Status: accepted (2026-11-26)
Context: `Common/Logging/` holds only an interface, a static that forwards to it, and a timer that is empty outside `ADB_LOGCAT` builds. There is no logic to port.
Decision: Do not port it. When a Rust unit needs to log, `musicbay-core` gets a log callback that C# registers and forwards to `Logger`.
Consequences: Wave 0 is `VersionCompare` and the filter parser, with `Logging` marked "not ported".

## ADR-012: Proof by the C# recorder
Status: accepted (2026-11-26)
Context: rust-anything cannot record or bridge C# units.
Decision: `rust/recorder` runs the original C# on edge-case inputs and writes `musicbay-core/tests/cases/*.jsonl`. `cargo test` holds the port to them. Running the recorder with `-p:UseRustCore=true` sends the same inputs through P/Invoke into Rust, and its output must be byte-identical to the recorded cases.
Consequences: Each new unit adds its inputs to `rust/recorder/Program.cs`. The cases are never edited by hand.

## ADR-013: Wave 1 ports string logic, not per-result calls
Status: accepted (2026-11-26)
Context: Most of `Common/Search` and `Common/Browse` takes Soulseek.NET objects (`SearchResponse`, `Directory`), and some of it runs once per search result. Crossing into Rust for every result would cost more than the work, while those objects still live in C#.
Decision: Port the string logic that runs once per user action: keyword chips (`ChipsHelper.getKeywords`, one call per search with every folder name) and `BrowseUtils.IsCurrentSearchMoreRestrictive` (one call per keystroke). Functions that take search responses or directory trees one by one (`MatchesCriteria`, `CreateTreeFromFlatList`) wait until the protocol unit brings those types into Rust.
Consequences: No per-result FFI calls. The remaining Search and Browse code moves together with the protocol.

## ADR-014: Emulate .NET text rules exactly
Status: accepted (2026-11-26)
Context: The recordings showed .NET behavior that plain Rust does not have: `string.StartsWith(string)` uses the culture (ICU) and skips control, format and variation-selector characters; `ToLowerInvariant` leaves `İ` unchanged; `List.Sort` is an unstable introsort, so chips with equal scores come out in its order (a stable sort changed 197 of 366 keyword scenarios).
Decision: `musicbay-core/src/dotnet.rs` holds each rule (`culture_starts_with`, `lower_char`, `ordinal_ignore_case_key`, `is_digit`, `list_sort`), and ported code uses them wherever the C# relies on that .NET method.
Consequences: Chip order and filter results match C# exactly. If ICU on a phone skips other characters than ICU on Windows, rare folder names could differ.

## ADR-015: Compressed payloads are compared after decompression
Status: accepted (2026-11-26)
Context: Soulseek.NET compresses search and browse responses with its own C# port of an old zlib (`Messaging/Compression/`, 5.7k lines). The Rust port uses `flate2` (pure Rust `miniz_oxide`). Both write valid zlib streams, but the compressed bytes can differ. Peers only inflate them.
Decision: This refines ADR-007. Every uncompressed message stays byte-identical. A compressed payload must decompress to the same bytes as Soulseek.NET's. Rust must also read every stream Soulseek.NET writes.
Consequences: The zlib port is not translated. Compressed messages are checked on their decompressed payload.

## ADR-016: Protocol is ported before it is wired
Status: accepted (2026-11-26)
Context: The message classes are internal to Soulseek.NET and used only by `SoulseekClient` (5k lines) and the network layer (about 12k lines with handlers). Calling single messages in Rust from C# would gain nothing.
Decision: Port the message layer in Rust, checked against recorded C# bytes (`rust/recorder/Wave2.cs`, reached through reflection). Wire it into the app only when the client and network layer move too, as one unit behind `UseRustCore`.
Consequences: Until then the app still talks Soulseek through C#. The Rust messages are proven but not used by the app.

## ADR-017: "Whole app" means all logic in Rust, UI stays C#
Status: accepted (2026-11-26)
Context: The user asked to keep going until the app is whole, and chose to keep the C# Android UI.
Decision: The end state is every piece of logic in `musicbay-core`: the Soulseek protocol, the network client, transfers, and the rest of `Common/`. The Android UI, services, MediaSession and audio in `Seeker/` stay C# and call Rust. This confirms ADR-001.
Consequences: A Rust UI is out of scope. The port is complete when `Common/` and Soulseek.NET hold no logic the app still runs in C#.

## ADR-018: tokio for the network client
Status: accepted (2026-11-26)
Context: The network client holds many TCP connections with timeouts and cancellation, and must build for Android.
Decision: The Rust client runs on a multi-threaded tokio runtime owned by `musicbay-core`.
Consequences: The library starts one runtime and keeps it for the app's lifetime.

## ADR-019: `RustSoulseekClient` implements `ISoulseekClient`
Status: accepted (2026-11-26)
Context: 24 C# files call about 30 methods and handle about 30 events of `ISoulseekClient`.
Decision: A C# class `RustSoulseekClient` implements the existing interface and forwards to Rust through the C ABI. Rust sends events through one registered callback, as MessagePack records. Each async method carries a request id, and its `Task` completes through a `TaskCompletionSource` when Rust reports the result.
Consequences: The callers do not change. Only the line that creates the client chooses C# or Rust.

## ADR-020: Resolvers call back into C#
Status: accepted (2026-11-26)
Context: The client asks the app for answers: search responses, browse responses, user info, and whether to accept a queued download.
Decision: Rust calls a C# callback with a request id, and C# answers with `mb_resolve(id, bytes)`. When `Common/Share` moves to Rust, its resolvers answer in Rust instead.
Consequences: A resolver that never answers is handled by the same timeouts as in Soulseek.NET.

## ADR-021: Proof by a fake server and fake peers
Status: accepted (2026-11-26)
Context: The client talks to the network, so single function calls cannot be recorded.
Decision: `rust/recorder` runs the C# `SoulseekClient` against a scripted fake server and fake peers on localhost, and writes each scenario as a transcript: the bytes on each connection in both directions, and the events raised. The Rust tests replay the server's side of each transcript to the Rust client and require the same client bytes and events. A smoke test against the real Soulseek server needs the user's account, so the user runs it.
Consequences: Every network feature gets a scenario. A change in Soulseek.NET means recording again.

## ADR-022: Equivalence bar for the network
Status: accepted (2026-11-26)
Context: Timing between connections is not deterministic.
Decision: The bytes on each connection must be identical and in the same order. Events must match in order per connection. Interleaving across connections is not compared. Timeouts and retries use the values in `SoulseekClientOptions`.
Consequences: Transcripts are compared per connection, not as one global sequence.

## ADR-023: Port what the app uses
Status: accepted (2026-11-26)
Context: `ISoulseekClient` has more API than MusicBay calls.
Decision: Port the methods and events the app uses, plus what the client needs internally, including the distributed network (searches arrive through it). UPnP (`Mono.Nat`) is a separate unit.
Consequences: `RustSoulseekClient` throws `NotSupportedException` for the members MusicBay never calls.

## ADR-024: A separate kill switch for the client
Status: accepted (2026-11-26)
Context: The network client is the riskiest unit.
Decision: `-p:UseRustClient=true` selects `RustSoulseekClient`. It is independent of `UseRustCore` and off by default.
Consequences: The client can be tried and turned off without touching the units already ported.

## ADR-025: OS socket errors match on type and prefix
Status: accepted (2026-11-26)
Context: When a connection is reset, the error text comes from the operating system ("An existing connection was forcibly closed by the remote host" on Windows). It differs between Windows, Android and the Rust standard library.
Decision: This refines ADR-022. An `IOException` whose message starts with "Read error: " matches any `IOException` with that prefix. Every message the client writes itself ("Remote connection closed", "The wait timed out after 500 milliseconds", "The server rejected login attempt: ...") must match exactly.
Consequences: The app shows the platform's wording for socket errors, as it already does in C#.

## ADR-026: Fake peers, port markers and a loopback listener
Status: accepted (2026-11-28)
Context: Peer connections need a second party besides the server, and the ports differ on every run: the fake peer's own port, and a port nothing listens on (for a direct connection that must fail). A listener on all interfaces also makes Windows ask for a firewall permission each time the test binary changes.
Decision: This extends ADR-021 and ADR-022. The fake world has a peer listener the client can dial (`peer_in:N`), and a server rule can make a fake peer dial the client's listener with a PierceFirewall or a PeerInit (`peer_out:N`). Client bytes are compared per connection. A reply carries a port as the marker value 0x7EEEEEEE (fake peer) or 0x7DDDDDDD (closed port), which both fake worlds replace with the run's port; those ports in result messages are written back as `{peer}` and `{closed}`. Both clients listen on 127.0.0.1 in tests, through `ListenIPAddress` (`listen_ip`); the app keeps 0.0.0.0.
Consequences: Transcripts stay identical between runs, which a second recording confirms. The listener's port (50123) is fixed and must be free when the tests run.

## ADR-027: Browse without progress events
Status: accepted (2026-11-28)
Context: Soulseek.NET raises `BrowseProgressUpdated` and `BrowseOptions.ProgressUpdated` while a browse reply is read, per read chunk. MusicBay calls `BrowseAsync(username)` only and subscribes to neither.
Decision: Following ADR-023, the Rust browse keeps C#'s two waits (the response timeout until the reply starts, then no limit until it ends or the connection drops) and leaves the progress events out. A fake rule can now reply and then close, to cut a reply short.
Consequences: If the app ever shows browse progress, the read loop needs a progress callback; `MessageConnection` already reports when a message starts (`on_header`).

## ADR-028: Search, and two races the fake world must not hit
Status: accepted (2026-11-28)
Context: C# returns a search's responses from a `ConcurrentBag`, in no set order. Two races showed up while recording: a fake peer that answers a search within microseconds can beat the client marking the search in progress, and both clients then drop the responses; and C#'s browse subscribes to the connection closing only after the reply has started arriving, so a reply cut short at once can leave C#'s browse waiting forever. Real peers are never that fast, because the server relays a search first and a dying transfer takes time to die.
Decision: Search results are compared sorted; the callback's responses, which arrive in order on one connection, are compared in order. A fake peer waits 100 ms before it acts, and before it hangs up after a partial reply, in both fake worlds. The Rust browse marks a reply as started inside the read loop, so it has no such window: in that race it fails with the connection error where C# hangs.
Consequences: Recordings are stable over repeated runs. The Rust client is not slower to accept a search response than C#, only free of the browse hang.

## ADR-029: Downloads write from the output's start, and progress is checked at the end
Status: accepted (2026-11-28)
Context: C# can seek the output stream to the start offset (`SeekOutputStreamAutomatically`). The app never needs it: its memory downloads start at 0, and its file downloads pass a stream already at the offset with seeking off. C# raises a progress event per read, and the reads split differently every run. A cancelled C# download records `TaskCanceledException`, a .NET subclass of `OperationCanceledException`.
Decision: The Rust download takes an output factory and writes from the output's start; its final progress is the bytes it wrote, as C#'s is the stream's position. The network test compares every transfer state event and the final transfer, and checks that the last progress event of each successful download carries the final byte count; it reads `TaskCanceledException` as `OperationCanceledException`. The fake peer serves raw transfer connections in all three directions (we connect, it connects, the server relays its ConnectToPeer). The download token bucket (`MaximumDownloadSpeed`) is left out; the caller's governor still limits each read.
Consequences: A caller that needs seeking positions the output itself, as the app already does. The second-chance outbound connection (after the peer fails to connect for 10 s) is ported but no transcript covers it.

## ADR-030: Resolvers are async callbacks the app can swap
Status: accepted (2026-11-28)
Context: What MusicBay tells peers (its user info, shares, search results, folders, whether it takes a download, its queue) comes from C# code: `UserInfoResponder`, `SharingService` and `UploadService`. The app sets them once at start and swaps them through `ReconfigureOptionsAsync` when sharing is turned on or off.
Decision: Following ADR-020, `client::responder::Resolvers` holds one async callback per C# resolver, with C#'s defaults, and `configure_resolvers` swaps them while the client runs. A resolver's `Err` is an exception C# only logs; `EnqueueError::Rejected` is a `DownloadEnqueueException`, whose message the peer gets, and `Failed` any other exception ("Enqueue failed due to internal error"). The recorder's and the test's resolvers cover each outcome (an answer, none, an empty one, a refusal, an error). The network test compares compressed peer replies (browse, search, folder contents) after decompression, as ADR-015 does for messages.
Consequences: The C# glue wraps the app's existing resolvers in these callbacks; nothing in `SharingService` changes. Search requests that arrive over the distributed network still go unanswered until the distributed unit.

## ADR-031: Uploads read from an input already at the offset
Status: accepted (2026-11-28)
Context: C#'s `UploadAsync` passes the peer's start offset to the input factory and then seeks the stream itself (`SeekInputStreamAutomatically`); the app's factory ignores the offset and returns a stream from the file's start. C# also loops forever if the input ends before the size it was told.
Decision: The Rust input factory gets the offset and must return the input already there; the C# glue seeks the app's stream, as C# does now. An input that ends early fails the upload with an `IOException` instead of hanging. `Path.GetFileName` in the slot error splits on `\` only on Windows, as .NET does. The upload token bucket (`MaximumUploadSpeed`) is left out, as the download's is (ADR-029). An upload whose receiver hangs up mid-file is not recorded: a 1000-byte file fits in the socket buffers, so the outcome depends on timing.
Consequences: Upload behaviour matches C# in every recorded case, including the UploadDenied and UploadFailed notices and the slot callbacks.

## ADR-032: The distributed network, with C#'s quirks
Status: accepted (2026-11-28)
Context: Most searches a client answers reach it through the distributed network: a parent passes them down, and we pass them on to our children. Soulseek.NET's version has two quirks. It parses an embedded message from a parent with the server's 4-byte code, so a distributed message (1-byte code) never parses and that path never runs. And on a distributed reset after a parent was adopted, it races its own status update.
Decision: `client/distributed.rs` ports the parent search (every NetInfo candidate at once, direct or through the server, the nearest the root adopted), the children (by PeerInit D or the server's ConnectToPeer D), passing searches on and answering them, the branch root, duplicate dropping, the status with its 5-second debounce, and the 15-minute watchdog. It copies the embedded-message parse, so the dead path stays dead. The solicitation tokens and requests for the candidates go out in NetInfo's order, as C# takes them. A reset after adoption is not recorded, since C# itself is not deterministic there; nor are the debounce and the watchdog, which take 5 seconds and 15 minutes. The distributed events (ParentAdopted, ChildAdded and the rest) are left out: the app uses none (ADR-023).
Consequences: With sharing on, the client answers the searches the network relays, as the C# client does. The debounce and watchdog follow C#'s code but no transcript checks them.

## ADR-033: Options change while the client runs
Status: accepted (2026-11-28)
Context: The app changes options on a running client: the listener and its port, the private room setting (`SessionService`), and its sharing resolvers (`SharingService`). C#'s `ReconfigureOptionsAsync` tries a new port first, restarts a listener that was running, sends the configuration messages again, and reports whether a reconnect is needed. A listener that was off stays off until the next connect, even when the patch turns it on.
Decision: The client's options sit behind a lock, read through `options()`. `reconfigure_options(OptionsPatch)` does what C# does, the off-then-on quirk included; the resolvers change through `configure_resolvers` (ADR-030). A stopped listener is awaited until its port is free. One fake-world race showed up while recording: a child whose ConnectToPeer answers our status at once can be counted before the status check that follows choosing a parent, in C# as in Rust, and then one more status goes out. The fake server now sends that request after the usual fake-peer delay.
Consequences: Every option the app changes at run time is covered; connection-option patches (server, peer, transfer, incoming) other than the distributed timeouts are not, since the app never changes them.

## ADR-034: The client crosses the FFI as handles, calls, notes and asks
Status: accepted (2026-11-28)
Context: ADR-019 says `RustSoulseekClient` implements `ISoulseekClient` with events through one MessagePack callback and a TaskCompletionSource per request. The client is async and long-lived; C# events must keep their order; the app's resolvers, governors, slot callbacks and streams are C# code the Rust side must call.
Decision: Five exports.
- `mb_client_new(minor_version, options, callback, context)` returns a handle (a number, never a pointer, so a stale one cannot reach freed memory; 0 means failure). All clients share one tokio runtime.
- `mb_client_call(handle, id, request)` takes a MessagePack `{method, args}`; its reply comes later through the callback, as a note carrying the same id. A few calls that are synchronous in C# (`disconnect`) run on the caller's thread before the call returns, so their events arrive before it returns, as in C#.
- The callback receives one MessagePack note per call, in order, on the thread that caused it: an `event`, a `reply` (`ok` or `error` with the C# exception type and message), or an `ask`.
- An `ask` is the Rust side calling the app (a resolver, a governor, a stream read or write); C# answers it with `mb_client_answer(handle, id, answer)`.
- `mb_client_free(handle)` disconnects and drops the client.
C# delivers events on the callback thread, in order, and completes replies with `RunContinuationsAsynchronously`, so a waiting caller never runs on a Rust thread.
Consequences: One callback and one call entry point carry the whole API, so adding a method touches the dispatch on both sides and nothing else. A C# event handler that blocks holds up the Rust thread that raised it, as it holds up Soulseek.NET's own threads today.


## ADR-035: Asks carry the app's C# code, callback notes its inline callbacks
Status: accepted (2026-11-30)
Context: Peers, search and transfers call app code: six resolvers, search filters and callbacks, transfer governors, slot callbacks, `StateChanged`, and the output and input streams. ADR-034 planned asks for these without fixing their shape.
Decision:
- An ask is a note `{t: "ask", id, ask, args}`. C# answers with `mb_client_answer(handle, id, [error type, error message, value])`. The Rust side awaits a oneshot per ask. A freed client's open asks end with ObjectDisposedException.
- Rust always installs resolvers that ask C#. C# keeps the resolvers in effect (the options', then whatever `ReconfigureOptionsAsync` sets) and answers with Soulseek.NET's behaviour where none is set. An `EnqueueDownload` that throws `DownloadEnqueueException` is a refusal the peer sees; any other exception is not.
- Streams stay in C#, kept under the call id: `open_output`, `write`, `close_output` for downloads, and `open_input` and `read` for uploads. One ask per chunk; bytes cross as MessagePack bin. C# seeks a stream at a start offset as Soulseek.NET does. C# disposes the stream as the options say, before the call's task completes.
- A search filter runs inline in Rust as in C#, so its ask is answered before the callback returns (`ask_now`). A filter that throws, or does not answer, drops the response.
- Callbacks C# runs inline (`StateChanged`, `SlotReleased`, `ResponseReceived`) are `{t: "callback", id, callback, args}` notes, which need no answer.
- A cancel is a call (`cancel`, with the id of the call to cancel). Its signal is registered in `mb_client_call` before the task is spawned, so a token that has already fired still cancels the call.
- Snapshots cross as maps of snake_case fields (transfers with Unix-millisecond UTC times; searches with the query as searched, single-letter terms removed). C# builds its own types from them, including the internal event-args constructors, by reflection.
Consequences: Each stream chunk and each governor decision costs one callback round trip, which is cheap next to the network. A C# exception crosses as its type and message only, so a transfer's `Exception` is rebuilt without inner details. The proof is `tools/compare_rust_client.py`: all 68 network scenarios replayed through `RustSoulseekClient` give C#'s transcripts (compressed replies compared unpacked, as in `tests/network.rs`).
