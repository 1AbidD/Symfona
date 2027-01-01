# Rust migration plan: MusicBay (C#)

12 packages, 629 source files (83040 lines), 206 test files, 0 UI files, grouped into 144 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 92 | 47 | 5 | 0 |

> 2 files had parse errors; their units are marked caution.

## Start here

Best first ports: safe to port (readiness) and worth porting (loops and string work, tests, size).

| # | Unit | Lines | Priority | Readiness | Tests | Bridge | Main risks |
| ---: | --- | ---: | ---: | ---: | ---: | --- | --- |
| 1 | `Common/VersionCompare.cs` | 34 | 58 | 95 | 0 | P/Invoke (C ABI) | String offsets and slicing (1) |
| 2 | `Seeker/Soulseek.NET-master/examples/Console/Utility.cs` | 114 | 58 | 82 | 0 | P/Invoke (C ABI) | Dynamic typing (8); Division and modulo (6); Class inheritance (1) |
| 3 | `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs` | 74 | 54 | 78 | 0 | P/Invoke (C ABI) | Hash iteration order (1); Concurrency (5); Null references (4) |
| 4 | `Common/Logging/` | 57 | 53 | 92 | 0 | P/Invoke (C ABI) | Class inheritance (1); Integer width and overflow (1); Division and modulo (1) |
| 5 | `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs` | 44 | 50 | 89 | 0 | P/Invoke (C ABI) | Dynamic typing (2); Integer width and overflow (2); Division and modulo (1) |
| 6 | `Common/PreferencesState.cs` | 228 | 46 | 70 | 0 | P/Invoke (C ABI) | Null references (5); Callback-shaped APIs (4); Integer width and overflow (4) |
| 7 | `Seeker/Utils/` | 468 | 46 | 65 | 0 | P/Invoke (C ABI) | String offsets and slicing (2); Hash iteration order (1); Null references (5) |

### `Common/VersionCompare.cs`

34 lines in 1 file, wave 0, priority 58, readiness 95, bridge **P/Invoke (C ABI)**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.
- String offsets and slicing x1: `Common/VersionCompare.cs:30`

### `Seeker/Soulseek.NET-master/examples/Console/Utility.cs`

114 lines in 1 file, wave 0, priority 58, readiness 82, bridge **P/Invoke (C ABI)**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.
- Dynamic typing x8: `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:17`, `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:22`, `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:76`
- Division and modulo x6: `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:17`, `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:22`, `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:71`
- Class inheritance x1: `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:105`
- Exceptions x2: `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:127`, `Seeker/Soulseek.NET-master/examples/Console/Utility.cs:132`

### `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs`

74 lines in 1 file, wave 2, priority 54, readiness 78, bridge **P/Invoke (C ABI)**.

- Imports `Seeker/Mono.Nat-master/Mono.Nat/Pmp/`, `Seeker/Mono.Nat-master/Mono.Nat/Upnp/`: port them first, or port them together.
- No tests found: write characterization tests against the original code first.
- Hash iteration order x1: `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:60`
- Concurrency x5: `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:35`, `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:87`, `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:108`
- Null references x4: `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:62`, `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:63`, `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:77`
- Reflection and prototypes x2: `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:93`, `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:98`
- Dynamic typing x1: `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs:68`

### `Common/Logging/`

57 lines in 3 files, wave 0, priority 53, readiness 92, bridge **P/Invoke (C ABI)**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.
- Class inheritance x1: `Common/Logging/DebugTimer.cs:6`
- Integer width and overflow x1: `Common/Logging/DebugTimer.cs:31`
- Division and modulo x1: `Common/Logging/DebugTimer.cs:31`

### `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs`

44 lines in 1 file, wave 0, priority 50, readiness 89, bridge **P/Invoke (C ABI)**.

- Leaf: imports no other unit.
- No tests found: write characterization tests against the original code first.
- Dynamic typing x2: `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs:65`, `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs:69`
- Integer width and overflow x2: `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs:69`
- Division and modulo x1: `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs:69`
- Number semantics x2: `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs:69`

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. Common (`Common`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `Common/StringKey.cs` | ready | 28 | 99 | P/Invoke (C ABI) | - |
| 0 | `Common/Exceptions/` | ready | 6 | 98 | P/Invoke (C ABI) | Class inheritance (1) |
| 0 | `Common/ChunkedStreamWriter.cs` | caution | 32 | 97 | P/Invoke (C ABI) | Null references (1) |
| 0 | `Common/CommonState.cs` | ready | 12 | 96 | P/Invoke (C ABI) | - |
| 0 | `Common/KeyConsts.cs` | ready | 144 | 96 | P/Invoke (C ABI) | - |
| 0 | `Common/ThemeEnums.cs` | ready | 21 | 96 | P/Invoke (C ABI) | Class inheritance (2) |
| 0 | `Common/Filtering/` | ready | 39 | 95 | P/Invoke (C ABI) | Null references (3) |
| 0 | `Common/VersionCompare.cs` | ready | 34 | 95 | P/Invoke (C ABI) | String offsets and slicing (1) |
| 0 | `Common/SearchEnums.cs` | ready | 62 | 94 | P/Invoke (C ABI) | Integer width and overflow (4) |
| 0 | `Common/Logging/` | ready | 57 | 92 | P/Invoke (C ABI) | Class inheritance (1); Integer width and overflow (1) |
| 0 | `Common/PositionTrackingOutputStream.cs` | ready | 49 | 88 | P/Invoke (C ABI) | Async and promises (2); Concurrency (2) |
| 0 | `Common/SearchResponseUtil.cs` | caution | 69 | 83 | P/Invoke (C ABI) | Hash iteration order (2); Null references (4) |
| 0 | `Common/Messages/` | ready | 295 | 65 | P/Invoke (C ABI) | Dynamic typing (6); Class inheritance (4) |
| 0 | `Common/YtMusic.cs` | caution | 238 | 37 | P/Invoke (C ABI) | String offsets and slicing (1); Regex features the `regex` crate lacks (1) |
| 0 | `Common/bzip2/` | caution | 2824 | 0 | P/Invoke (C ABI) | Integer width and overflow (46); Division and modulo (21) |
| 1 | `Common/Users/` | caution | 227 | 77 | P/Invoke (C ABI) | Null references (13); Dynamic typing (5) |
| 1 | `Common/Browse/` | caution | 834 | 37 | P/Invoke (C ABI) | String offsets and slicing (11); Null references (39) |
| 1 | `Common/SimpleHelpers.cs` | caution | 568 | 35 | P/Invoke (C ABI) | String offsets and slicing (15); Regex features the `regex` crate lacks (1) |
| 1 | `Common/Share/` | caution | 754 | 10 | P/Invoke (C ABI) | Hash iteration order (6); String offsets and slicing (3) |
| 1 | `Common/MockSoulseekClient.cs` | caution | 2721 | 0 | P/Invoke (C ABI) | String offsets and slicing (13); Hash iteration order (2) |
| 1 | `Common/Search/` | caution | 1970 | 0 | P/Invoke (C ABI) | String offsets and slicing (20); Hash iteration order (11) |
| 2 | `Common/PreferencesState.cs` | ready | 228 | 70 | P/Invoke (C ABI) | Null references (5); Callback-shaped APIs (4) |
| 2 | `Common/Debug/` | ready | 401 | 54 | P/Invoke (C ABI) | String offsets and slicing (1); Null references (12) |
| 2 | `Common/Settings/` | caution | 716 | 31 | P/Invoke (C ABI) | String offsets and slicing (26); Hash iteration order (4) |
| 2 | `Common/Serialization/` | caution | 1153 | 30 | P/Invoke (C ABI) | Null references (50); Dynamic typing (14) |
| 2 | `Common/Services/` | caution | 1035 | 12 | P/Invoke (C ABI) | String offsets and slicing (3); Hash iteration order (1) |
| 2 | `Common/Transfers/` | caution | 2255 | 0 | P/Invoke (C ABI) | String offsets and slicing (18); Hash iteration order (3) |

### 2. Mono.Nat (`Seeker`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `Seeker/Constants.cs` | ready | 10 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Enums/` | ready | 17 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/` | ready | 43 | 99 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Exceptions/` | ready | 6 | 98 | P/Invoke (C ABI) | Class inheritance (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/AssemblyInfo.cs` | ready | 8 | 98 | P/Invoke (C ABI) | Reflection and prototypes (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/INatDevice.cs` | ready | 17 | 97 | P/Invoke (C ABI) | Concurrency (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/EventArgs/` | ready | 31 | 96 | P/Invoke (C ABI) | Class inheritance (2) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/NatDevice.cs` | ready | 23 | 95 | P/Invoke (C ABI) | Class inheritance (1); Concurrency (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/AsyncResults/` | ready | 31 | 94 | P/Invoke (C ABI) | Concurrency (2); Class inheritance (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/ISearcher.cs` | ready | 18 | 94 | P/Invoke (C ABI) | Concurrency (2); Class inheritance (1) |
| 0 | `Seeker/Properties/` | ready | 7 | 94 | P/Invoke (C ABI) | Reflection and prototypes (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/BufferHelpers.cs` | ready | 21 | 93 | P/Invoke (C ABI) | Integer width and overflow (1); Concurrency (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Exceptions/` | ready | 43 | 92 | P/Invoke (C ABI) | Dynamic typing (1); Class inheritance (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Mapping.cs` | ready | 49 | 87 | P/Invoke (C ABI) | Integer width and overflow (3); Null references (2) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Messages/Responses/` | ready | 45 | 86 | P/Invoke (C ABI) | Dynamic typing (9); Class inheritance (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Messages/Requests/` | ready | 58 | 83 | P/Invoke (C ABI) | Dynamic typing (10); Integer width and overflow (5) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/SocketGroup.cs` | ready | 64 | 80 | P/Invoke (C ABI) | Async and promises (7); Concurrency (2) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/Requests/` | ready | 201 | 78 | P/Invoke (C ABI) | String offsets and slicing (1); Class inheritance (7) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Logging/` | ready | 109 | 76 | P/Invoke (C ABI) | Null references (10); Reflection and prototypes (2) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/NatDeviceExtensions.cs` | caution | 103 | 75 | P/Invoke (C ABI) | Dynamic typing (10); Callback-shaped APIs (5) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Pmp/` | ready | 87 | 71 | P/Invoke (C ABI) | Async and promises (11); Dynamic typing (3) |
| 0 | `Seeker/Utils/` | ready | 468 | 65 | P/Invoke (C ABI) | String offsets and slicing (2); Hash iteration order (1) |
| 0 | `Seeker/Helpers/AnchoredMenu/` | caution | 371 | 35 | P/Invoke (C ABI) | Null references (10); Dynamic typing (7) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/AsyncExtensions.cs` | ready | 29 | 89 | P/Invoke (C ABI) | Async and promises (2); Concurrency (2) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/Responses/` | ready | 110 | 82 | P/Invoke (C ABI) | Null references (9); Class inheritance (5) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Searchers/` | ready | 115 | 77 | P/Invoke (C ABI) | Hash iteration order (1); Async and promises (6) |
| 1 | `Seeker/Serialization/` | ready | 279 | 76 | P/Invoke (C ABI) | String offsets and slicing (2); Dynamic typing (3) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Searcher.cs` | ready | 86 | 73 | P/Invoke (C ABI) | Hash iteration order (1); Null references (4) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/` | ready | 156 | 65 | P/Invoke (C ABI) | Async and promises (17); Dynamic typing (9) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Searchers/` | ready | 209 | 55 | P/Invoke (C ABI) | Hash iteration order (2); String offsets and slicing (1) |
| 1 | `Seeker/Helpers/ActionSheet/` | caution | 347 | 33 | P/Invoke (C ABI) | Null references (10); Callback-shaped APIs (9) |
| 1 | `Seeker/Browse/` | caution | 1976 | 0 | P/Invoke (C ABI) | String offsets and slicing (2); Hash iteration order (1) |
| 1 | `Seeker/Chatroom/` | caution | 4566 | 0 | P/Invoke (C ABI) | String offsets and slicing (12); Null references (185) |
| 1 | `Seeker/Helpers/` | caution | 3718 | 0 | P/Invoke (C ABI) | String offsets and slicing (23); Null references (92) |
| 1 | `Seeker/Messages/` | caution | 2462 | 0 | P/Invoke (C ABI) | String offsets and slicing (7); Null references (111) |
| 1 | `Seeker/Search/` | caution | 5880 | 0 | P/Invoke (C ABI) | String offsets and slicing (49); Hash iteration order (3) |
| 1 | `Seeker/Services/` | caution | 3653 | 0 | P/Invoke (C ABI) | String offsets and slicing (7); Hash iteration order (4) |
| 1 | `Seeker/Transfers/` | caution | 3409 | 0 | P/Invoke (C ABI) | String offsets and slicing (7); Hash iteration order (3) |
| 2 | `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs` | ready | 74 | 78 | P/Invoke (C ABI) | Hash iteration order (1); Concurrency (5) |
| 2 | `Seeker/UPnP/` | caution | 433 | 29 | P/Invoke (C ABI) | Null references (16); Integer width and overflow (14) |
| 2 | `Seeker/Login/` | caution | 566 | 27 | P/Invoke (C ABI) | Callback-shaped APIs (24); Null references (10) |
| 2 | `Seeker/Main/` | caution | 1640 | 0 | P/Invoke (C ABI) | String offsets and slicing (3); Null references (57) |
| 2 | `Seeker/Player/` | caution | 4194 | 0 | P/Invoke (C ABI) | String offsets and slicing (20); Hash iteration order (6) |
| 2 | `Seeker/Users/` | caution | 2383 | 0 | P/Invoke (C ABI) | String offsets and slicing (6); Hash iteration order (2) |
| 3 | `Seeker/SeekerApplication.cs` | caution | 903 | 0 | P/Invoke (C ABI) | Null references (42); Dynamic typing (15) |
| 3 | `Seeker/Settings/Rows/` | caution | 2731 | 0 | P/Invoke (C ABI) | Callback-shaped APIs (165); Null references (75) |
| 4 | `Seeker/Settings/` | caution | 2987 | 0 | P/Invoke (C ABI) | String offsets and slicing (8); Null references (101) |

### 3. Mono.Nat (`Seeker/Mono.Nat-master/Mono.Nat`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `Seeker/Constants.cs` | ready | 10 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Enums/` | ready | 17 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/` | ready | 43 | 99 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Exceptions/` | ready | 6 | 98 | P/Invoke (C ABI) | Class inheritance (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/AssemblyInfo.cs` | ready | 8 | 98 | P/Invoke (C ABI) | Reflection and prototypes (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/INatDevice.cs` | ready | 17 | 97 | P/Invoke (C ABI) | Concurrency (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/EventArgs/` | ready | 31 | 96 | P/Invoke (C ABI) | Class inheritance (2) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/NatDevice.cs` | ready | 23 | 95 | P/Invoke (C ABI) | Class inheritance (1); Concurrency (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/AsyncResults/` | ready | 31 | 94 | P/Invoke (C ABI) | Concurrency (2); Class inheritance (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/ISearcher.cs` | ready | 18 | 94 | P/Invoke (C ABI) | Concurrency (2); Class inheritance (1) |
| 0 | `Seeker/Properties/` | ready | 7 | 94 | P/Invoke (C ABI) | Reflection and prototypes (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/BufferHelpers.cs` | ready | 21 | 93 | P/Invoke (C ABI) | Integer width and overflow (1); Concurrency (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Exceptions/` | ready | 43 | 92 | P/Invoke (C ABI) | Dynamic typing (1); Class inheritance (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Mapping.cs` | ready | 49 | 87 | P/Invoke (C ABI) | Integer width and overflow (3); Null references (2) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Messages/Responses/` | ready | 45 | 86 | P/Invoke (C ABI) | Dynamic typing (9); Class inheritance (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Messages/Requests/` | ready | 58 | 83 | P/Invoke (C ABI) | Dynamic typing (10); Integer width and overflow (5) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/SocketGroup.cs` | ready | 64 | 80 | P/Invoke (C ABI) | Async and promises (7); Concurrency (2) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/Requests/` | ready | 201 | 78 | P/Invoke (C ABI) | String offsets and slicing (1); Class inheritance (7) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Logging/` | ready | 109 | 76 | P/Invoke (C ABI) | Null references (10); Reflection and prototypes (2) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/NatDeviceExtensions.cs` | caution | 103 | 75 | P/Invoke (C ABI) | Dynamic typing (10); Callback-shaped APIs (5) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat/Pmp/` | ready | 87 | 71 | P/Invoke (C ABI) | Async and promises (11); Dynamic typing (3) |
| 0 | `Seeker/Utils/` | ready | 468 | 65 | P/Invoke (C ABI) | String offsets and slicing (2); Hash iteration order (1) |
| 0 | `Seeker/Helpers/AnchoredMenu/` | caution | 371 | 35 | P/Invoke (C ABI) | Null references (10); Dynamic typing (7) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/AsyncExtensions.cs` | ready | 29 | 89 | P/Invoke (C ABI) | Async and promises (2); Concurrency (2) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/Responses/` | ready | 110 | 82 | P/Invoke (C ABI) | Null references (9); Class inheritance (5) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Searchers/` | ready | 115 | 77 | P/Invoke (C ABI) | Hash iteration order (1); Async and promises (6) |
| 1 | `Seeker/Serialization/` | ready | 279 | 76 | P/Invoke (C ABI) | String offsets and slicing (2); Dynamic typing (3) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Searcher.cs` | ready | 86 | 73 | P/Invoke (C ABI) | Hash iteration order (1); Null references (4) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/` | ready | 156 | 65 | P/Invoke (C ABI) | Async and promises (17); Dynamic typing (9) |
| 1 | `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Searchers/` | ready | 209 | 55 | P/Invoke (C ABI) | Hash iteration order (2); String offsets and slicing (1) |
| 1 | `Seeker/Helpers/ActionSheet/` | caution | 347 | 33 | P/Invoke (C ABI) | Null references (10); Callback-shaped APIs (9) |
| 1 | `Seeker/Browse/` | caution | 1976 | 0 | P/Invoke (C ABI) | String offsets and slicing (2); Hash iteration order (1) |
| 1 | `Seeker/Chatroom/` | caution | 4566 | 0 | P/Invoke (C ABI) | String offsets and slicing (12); Null references (185) |
| 1 | `Seeker/Helpers/` | caution | 3718 | 0 | P/Invoke (C ABI) | String offsets and slicing (23); Null references (92) |
| 1 | `Seeker/Messages/` | caution | 2462 | 0 | P/Invoke (C ABI) | String offsets and slicing (7); Null references (111) |
| 1 | `Seeker/Search/` | caution | 5880 | 0 | P/Invoke (C ABI) | String offsets and slicing (49); Hash iteration order (3) |
| 1 | `Seeker/Services/` | caution | 3653 | 0 | P/Invoke (C ABI) | String offsets and slicing (7); Hash iteration order (4) |
| 1 | `Seeker/Transfers/` | caution | 3409 | 0 | P/Invoke (C ABI) | String offsets and slicing (7); Hash iteration order (3) |
| 2 | `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs` | ready | 74 | 78 | P/Invoke (C ABI) | Hash iteration order (1); Concurrency (5) |
| 2 | `Seeker/UPnP/` | caution | 433 | 29 | P/Invoke (C ABI) | Null references (16); Integer width and overflow (14) |
| 2 | `Seeker/Login/` | caution | 566 | 27 | P/Invoke (C ABI) | Callback-shaped APIs (24); Null references (10) |
| 2 | `Seeker/Main/` | caution | 1640 | 0 | P/Invoke (C ABI) | String offsets and slicing (3); Null references (57) |
| 2 | `Seeker/Player/` | caution | 4194 | 0 | P/Invoke (C ABI) | String offsets and slicing (20); Hash iteration order (6) |
| 2 | `Seeker/Users/` | caution | 2383 | 0 | P/Invoke (C ABI) | String offsets and slicing (6); Hash iteration order (2) |
| 3 | `Seeker/SeekerApplication.cs` | caution | 903 | 0 | P/Invoke (C ABI) | Null references (42); Dynamic typing (15) |
| 3 | `Seeker/Settings/Rows/` | caution | 2731 | 0 | P/Invoke (C ABI) | Callback-shaped APIs (165); Null references (75) |
| 4 | `Seeker/Settings/` | caution | 2987 | 0 | P/Invoke (C ABI) | String offsets and slicing (8); Null references (101) |

### 4. Mono.Nat.Console (`Seeker/Mono.Nat-master/Mono.Nat.Console`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat.Console/AssemblyInfo.cs` | ready | 8 | 98 | P/Invoke (C ABI) | Reflection and prototypes (1) |
| 0 | `Seeker/Mono.Nat-master/Mono.Nat.Console/Main.cs` | ready | 83 | 81 | P/Invoke (C ABI) | Async and promises (9); Integer width and overflow (2) |

### 5. slsk-ex (`Seeker/Soulseek.NET-master/examples/Console`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `Seeker/Soulseek.NET-master/examples/Console/Utility.cs` | ready | 114 | 82 | P/Invoke (C ABI) | Dynamic typing (8); Division and modulo (6) |
| 0 | `Seeker/Soulseek.NET-master/examples/Console/MusicBrainz.cs` | caution | 274 | 80 | P/Invoke (C ABI) | Async and promises (9); Callback-shaped APIs (3) |
| 0 | `Seeker/Soulseek.NET-master/examples/Console/EnvironmentVariables.cs` | caution | 80 | 75 | P/Invoke (C ABI) | Hash iteration order (1); Dynamic typing (6) |
| 1 | `Seeker/Soulseek.NET-master/examples/Console/Program.cs` | caution | 336 | 39 | P/Invoke (C ABI) | String offsets and slicing (13); Callback-shaped APIs (42) |

### 6. WebAPI (`Seeker/Soulseek.NET-master/examples/Web/api`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `Seeker/Soulseek.NET-master/examples/Web/api/ISharedFileCache.cs` | ready | 15 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/examples/Web/api/Entities/` | caution | 48 | 89 | P/Invoke (C ABI) | Null references (1) |
| 0 | `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs` | ready | 44 | 89 | P/Invoke (C ABI) | Dynamic typing (2); Integer width and overflow (2) |
| 0 | `Seeker/Soulseek.NET-master/examples/Web/api/SharedFileCache.cs` | ready | 103 | 85 | P/Invoke (C ABI) | Callback-shaped APIs (4); Class inheritance (1) |
| 0 | `Seeker/Soulseek.NET-master/examples/Web/api/Program.cs` | blocked | 30 | 80 | P/Invoke (C ABI) | Callback-shaped APIs (2) |
| 0 | `Seeker/Soulseek.NET-master/examples/Web/api/Security/` | blocked | 52 | 76 | P/Invoke (C ABI) | Class inheritance (2); Concurrency (1) |
| 1 | `Seeker/Soulseek.NET-master/examples/Web/api/Room.cs` | caution | 30 | 99 | P/Invoke (C ABI) | - |
| 1 | `Seeker/Soulseek.NET-master/examples/Web/api/Trackers/` | caution | 279 | 70 | P/Invoke (C ABI) | Callback-shaped APIs (15); Class inheritance (5) |
| 1 | `Seeker/Soulseek.NET-master/examples/Web/api/DTO/` | blocked | 281 | 65 | P/Invoke (C ABI) | Null references (7); Dynamic typing (5) |
| 2 | `Seeker/Soulseek.NET-master/examples/Web/api/Startup.cs` | blocked | 587 | 26 | P/Invoke (C ABI) | Callback-shaped APIs (64); Async and promises (19) |
| 2 | `Seeker/Soulseek.NET-master/examples/Web/api/Controllers/` | blocked | 892 | 14 | P/Invoke (C ABI) | Async and promises (49); Callback-shaped APIs (29) |

### 7. Soulseek (`Seeker/Soulseek.NET-master/src`, portable, 0 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `Seeker/Soulseek.NET-master/src/FileAttribute.cs` | ready | 14 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/FileAttributeType.cs` | ready | 12 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/ISearchResponseCache.cs` | ready | 10 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/IUserEndPointCache.cs` | ready | 10 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/Properties/` | ready | 5 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/RoomTicker.cs` | ready | 14 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/SearchScopeType.cs` | ready | 11 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/SearchStates.cs` | ready | 19 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/SoulseekClientState.cs` | ready | 16 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/TransferDirection.cs` | ready | 9 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/UserPresence.cs` | ready | 10 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/UserStatistics.cs` | ready | 20 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/UserStatus.cs` | ready | 16 | 100 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/RoomInfo.cs` | ready | 24 | 99 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/RoomList.cs` | ready | 32 | 99 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/Search.cs` | ready | 35 | 99 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/TransferStates.cs` | ready | 27 | 99 | P/Invoke (C ABI) | - |
| 0 | `Seeker/Soulseek.NET-master/src/CharacterEncoding.cs` | ready | 24 | 98 | P/Invoke (C ABI) | Exceptions (2) |
| 0 | `Seeker/Soulseek.NET-master/src/Directory.cs` | ready | 20 | 97 | P/Invoke (C ABI) | Null references (1) |
| 0 | `Seeker/Soulseek.NET-master/src/File.cs` | ready | 56 | 97 | P/Invoke (C ABI) | Null references (1) |
| 0 | `Seeker/Soulseek.NET-master/src/UserData.cs` | ready | 26 | 97 | P/Invoke (C ABI) | Null references (1) |
| 0 | `Seeker/Soulseek.NET-master/src/RoomData.cs` | ready | 26 | 96 | P/Invoke (C ABI) | Null references (2) |
| 0 | `Seeker/Soulseek.NET-master/src/UserInfo.cs` | ready | 22 | 96 | P/Invoke (C ABI) | Null references (2) |
| 0 | `Seeker/Soulseek.NET-master/src/SearchScope.cs` | caution | 41 | 95 | P/Invoke (C ABI) | Callback-shaped APIs (1); Exceptions (4) |
| 0 | `Seeker/Soulseek.NET-master/src/RawBrowseResponse.cs` | ready | 28 | 94 | P/Invoke (C ABI) | Class inheritance (1); Null references (1) |
| 0 | `Seeker/Soulseek.NET-master/src/RawSearchResponse.cs` | ready | 29 | 93 | P/Invoke (C ABI) | Null references (2); Class inheritance (1) |
| 0 | `Seeker/Soulseek.NET-master/src/ServerInfo.cs` | ready | 34 | 93 | P/Invoke (C ABI) | Null references (8) |
| 0 | `Seeker/Soulseek.NET-master/src/SearchQuery.cs` | caution | 40 | 92 | P/Invoke (C ABI) | Callback-shaped APIs (4); Null references (1) |
| 0 | `Seeker/Soulseek.NET-master/src/Messaging/Messages/Initialization/` | ready | 84 | 90 | P/Invoke (C ABI) | Class inheritance (2); Null references (2) |
| 0 | `Seeker/Soulseek.NET-master/src/Messaging/Messages/` | ready | 52 | 88 | P/Invoke (C ABI) | Dynamic typing (3); Class inheritance (1) |
| 0 | `Seeker/Soulseek.NET-master/src/Diagnostics/` | ready | 119 | 84 | P/Invoke (C ABI) | Null references (6); Class inheritance (1) |
| 0 | `Seeker/Soulseek.NET-master/src/Transfer.cs` | ready | 80 | 82 | P/Invoke (C ABI) | Null references (8); Dynamic typing (3) |
| 0 | `Seeker/Soulseek.NET-master/src/Messaging/Messages/Distributed/` | ready | 190 | 80 | P/Invoke (C ABI) | Dynamic typing (12); Class inheritance (6) |
| 0 | `Seeker/Soulseek.NET-master/src/SearchInternal.cs` | ready | 191 | 72 | P/Invoke (C ABI) | Reflection and prototypes (4); Callback-shaped APIs (4) |
| 0 | `Seeker/Soulseek.NET-master/src/Exceptions/` | ready | 820 | 69 | P/Invoke (C ABI) | Class inheritance (29) |
| 0 | `Seeker/Soulseek.NET-master/src/Common/` | caution | 547 | 35 | P/Invoke (C ABI) | Null references (14); Callback-shaped APIs (11) |
| 0 | `Seeker/Soulseek.NET-master/src/Messaging/Compression/` | caution | 4001 | 0 | P/Invoke (C ABI) | Integer width and overflow (185); Dynamic typing (98) |
| 0 | `Seeker/Soulseek.NET-master/src/Network/Tcp/` | caution | 1188 | 0 | P/Invoke (C ABI) | Null references (64); Async and promises (39) |
| 1 | `Seeker/Soulseek.NET-master/src/BrowseResponse.cs` | ready | 27 | 96 | P/Invoke (C ABI) | Null references (2) |
| 1 | `Seeker/Soulseek.NET-master/src/ISearchResponder.cs` | ready | 16 | 95 | P/Invoke (C ABI) | Class inheritance (1); Concurrency (1) |
| 1 | `Seeker/Soulseek.NET-master/src/SearchResponse.cs` | ready | 43 | 95 | P/Invoke (C ABI) | Null references (3) |
| 1 | `Seeker/Soulseek.NET-master/src/ISoulseekClient.cs` | ready | 130 | 78 | P/Invoke (C ABI) | Null references (81); Concurrency (2) |
| 1 | `Seeker/Soulseek.NET-master/src/TransferInternal.cs` | ready | 123 | 75 | P/Invoke (C ABI) | Division and modulo (9); Null references (6) |
| 1 | `Seeker/Soulseek.NET-master/src/EventArgs/` | ready | 478 | 67 | P/Invoke (C ABI) | Class inheritance (31); Null references (4) |
| 1 | `Seeker/Soulseek.NET-master/src/Messaging/` | ready | 600 | 56 | P/Invoke (C ABI) | String offsets and slicing (3); Dynamic typing (6) |
| 1 | `Seeker/Soulseek.NET-master/src/Options/` | ready | 607 | 52 | P/Invoke (C ABI) | Null references (85); Callback-shaped APIs (8) |
| 2 | `Seeker/Soulseek.NET-master/src/Messaging/Messages/Peer/` | ready | 583 | 63 | P/Invoke (C ABI) | Dynamic typing (32); Class inheritance (12) |
| 2 | `Seeker/Soulseek.NET-master/src/Messaging/Messages/Server/` | caution | 2012 | 12 | P/Invoke (C ABI) | Dynamic typing (80); Class inheritance (76) |
| 2 | `Seeker/Soulseek.NET-master/src/Network/` | caution | 1793 | 0 | P/Invoke (C ABI) | String offsets and slicing (5); Async and promises (111) |
| 3 | `Seeker/Soulseek.NET-master/src/DistributedNetworkInfo.cs` | ready | 52 | 99 | P/Invoke (C ABI) | - |
| 3 | `Seeker/Soulseek.NET-master/src/SearchResponder.cs` | ready | 163 | 65 | P/Invoke (C ABI) | Async and promises (10); Reflection and prototypes (6) |
| 3 | `Seeker/Soulseek.NET-master/src/Messaging/Handlers/` | caution | 914 | 30 | P/Invoke (C ABI) | Async and promises (46); Reflection and prototypes (36) |
| 4 | `Seeker/Soulseek.NET-master/src/SoulseekClient.cs` | caution | 2833 | 0 | P/Invoke (C ABI) | Async and promises (189); Null references (130) |

## NuGet dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `Microsoft.AspNetCore` | 5 | axum | none | a framework is an application rewrite, not a port |
| `Android.Content` | 18 | ? | unknown |  |
| `Android.Widget` | 17 | ? | unknown |  |
| `Android.OS` | 16 | ? | unknown |  |
| `Android.Views` | 16 | ? | unknown |  |
| `Android.App` | 14 | ? | unknown |  |
| `Google.Android` | 14 | ? | unknown |  |
| `Android.Graphics` | 12 | ? | unknown |  |
| `AndroidX.Core` | 12 | ? | unknown |  |
| `AndroidX.RecyclerView` | 12 | ? | unknown |  |
| `Android.Runtime` | 11 | ? | unknown |  |
| `Android.Util` | 11 | ? | unknown |  |
| `AndroidX.AppCompat` | 8 | ? | unknown |  |
| `AndroidX.DocumentFile` | 8 | ? | unknown |  |
| `AndroidX.Fragment` | 8 | ? | unknown |  |
| `Seeker` | 7 | ? | unknown |  |
| `Android.Provider` | 6 | ? | unknown |  |
| `Android.Text` | 6 | ? | unknown |  |
| `AndroidX.Activity` | 6 | ? | unknown |  |
| `Seeker.Managers` | 6 | ? | unknown |  |
| `Android.Animation` | 4 | ? | unknown |  |
| `Android.Net` | 4 | ? | unknown |  |
| `Microsoft.Extensions` | 4 | ? | unknown |  |
| `Java.IO` | 3 | ? | unknown |  |
| `Java.Lang` | 3 | ? | unknown |  |
| `MessagePack` | 3 | ? | unknown |  |
| `Seeker.Extensions` | 3 | ? | unknown |  |
| `Android` | 2 | ? | unknown |  |
| `AndroidX.ConstraintLayout` | 2 | ? | unknown |  |
| `AndroidX.Lifecycle` | 2 | ? | unknown |  |
| `AndroidX.ViewPager2` | 2 | ? | unknown |  |
| `Android.Hardware` | 1 | ? | unknown |  |
| `Android.Media` | 1 | ? | unknown |  |
| `Android.Security` | 1 | ? | unknown |  |
| `Android.Support` | 1 | ? | unknown |  |
| `Android.Webkit` | 1 | ? | unknown |  |
| `Common.Browse` | 1 | ? | unknown |  |
| `Java.Security` | 1 | ? | unknown |  |
| `Javax.Crypto` | 1 | ? | unknown |  |
| `Javax.Security` | 1 | ? | unknown |  |
| `MessagePack.Formatters` | 1 | ? | unknown |  |
| `MessagePack.Resolvers` | 1 | ? | unknown |  |
| `Org.Json` | 1 | ? | unknown |  |
| `Seeker.BrowseFragment` | 1 | ? | unknown |  |
| `Seeker.Helpers` | 1 | ? | unknown |  |
| `global::Utility.CommandLine` | 1 | ? | unknown |  |
| `Newtonsoft.Json` | 2 | serde_json | good |  |

## Blocked

- `Seeker/Soulseek.NET-master/examples/Web/api/Controllers/`: `Microsoft.AspNetCore` has no Rust equivalent.
- `Seeker/Soulseek.NET-master/examples/Web/api/DTO/`: `Microsoft.AspNetCore` has no Rust equivalent.
- `Seeker/Soulseek.NET-master/examples/Web/api/Program.cs`: `Microsoft.AspNetCore` has no Rust equivalent.
- `Seeker/Soulseek.NET-master/examples/Web/api/Security/`: `Microsoft.AspNetCore` has no Rust equivalent.
- `Seeker/Soulseek.NET-master/examples/Web/api/Startup.cs`: `Microsoft.AspNetCore` has no Rust equivalent.

## Risk guide

- **String offsets and slicing** (High): Rust slices strings at UTF-8 byte offsets that fall on character boundaries. Convert offsets from the source's indexing units as needed and test with non-ASCII text.
- **Regex features the `regex` crate lacks** (High): Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII text: `\w`, `\b` and case-insensitive matching differ between engines even where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): write `(?i-u)` or compare with `eq_ignore_ascii_case`.
- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Exceptions** (Low): Represent source exceptions with `Result`. Preserve the original exception type and message when errors cross the bridge.
- **Async and promises** (Medium): Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, or keep the async shell in JS and port the sync core.
- **Generators** (Medium): Lazy generators become iterators, or return a collected Vec across the bridge.
- **Class inheritance** (Medium): Class hierarchies become traits plus composition; `instanceof` checks become enums.
- **Reflection and prototypes** (Medium): Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation.
- **Callback-shaped APIs** (Medium): Function-typed parameters and methods cross the bridge on every call. Keep boundaries coarse: pass data in, get data out.
- **Number semantics** (Low): JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is "3"), Rust's `{:.0}` to even.
- **Integer width and overflow** (Medium): Python ints never overflow; C, Go and Java ints wrap or are undefined on overflow. Pick i64, i128 or a bignum crate deliberately, and use wrapping_* where the source wraps.
- **Division and modulo** (Medium): Python `//` and `%` floor toward negative infinity; Rust `/` and `%` truncate: use `div_euclid`/`rem_euclid` or explicit floor math. C division by zero is undefined.
- **Hash iteration order** (High): Set and map iteration order comes from the source language's hash function. A port cannot reproduce it: sort before output, or make the order part of the contract.
- **Pointers and manual memory** (High): Pointer arithmetic and manual memory become slices, indices and owned types. Code that exposes pointers across the boundary needs `unsafe`, isolated and explained.
- **Concurrency** (Medium): Threads, goroutines and locks need a design in Rust (channels, Send/Sync), not a line-by-line translation; keep concurrency in the caller where possible.
- **Null references** (Medium): Any reference may be null in the source: decide per parameter whether it is `Option` and what null means, instead of mapping every value to `Option`.

## Whole app

Shape: **server**.

| Entry point | Kind | Found from |
| --- | --- | --- |
| InstrumentationTests: `InstrumentationTests` | cli | `InstrumentationTests/InstrumentationTests.csproj` builds an executable |
| Mono.Nat.Console: `Seeker/Mono.Nat-master/Mono.Nat.Console` | cli | `Seeker/Mono.Nat-master/Mono.Nat.Console/Mono.Nat.Console.csproj` builds an executable |
| Seeker: `Seeker` | cli | `Seeker/Seeker.csproj` builds an executable |
| Console: `Seeker/Soulseek.NET-master/examples/Console` | cli | `Seeker/Soulseek.NET-master/examples/Console/Console.csproj` builds an executable |
| WebAPI: `Seeker/Soulseek.NET-master/examples/Web/api` | server | `Seeker/Soulseek.NET-master/examples/Web/api/WebAPI.csproj` uses the web SDK |

### Every dependency

| Dependency | Declared | Used by | Rust | Fit | Note |
| --- | --- | --- | --- | --- | --- |
| `Microsoft.AspNetCore.Authentication.JwtBearer` (also `Microsoft.AspNetCore`, `Microsoft.AspNetCore.Mvc.Versioning.ApiExplorer`) | yes | 5 | axum | none | a framework is an application rewrite, not a port |
| `Android.Content` | no | 18 | ? | unknown |  |
| `Android.Widget` | no | 17 | ? | unknown |  |
| `Android.OS` | no | 16 | ? | unknown |  |
| `Android.Views` | no | 16 | ? | unknown |  |
| `Android.App` | no | 14 | ? | unknown |  |
| `Google.Android` | no | 14 | ? | unknown |  |
| `Android.Graphics` | no | 12 | ? | unknown |  |
| `AndroidX.Core` | no | 12 | ? | unknown |  |
| `AndroidX.RecyclerView` | no | 12 | ? | unknown |  |
| `Android.Runtime` | no | 11 | ? | unknown |  |
| `Android.Util` | no | 11 | ? | unknown |  |
| `AndroidX.AppCompat` | no | 8 | ? | unknown |  |
| `AndroidX.DocumentFile` | no | 8 | ? | unknown |  |
| `AndroidX.Fragment` | no | 8 | ? | unknown |  |
| `Seeker` | no | 7 | ? | unknown |  |
| `Android.Provider` | no | 6 | ? | unknown |  |
| `Android.Text` | no | 6 | ? | unknown |  |
| `AndroidX.Activity` | no | 6 | ? | unknown |  |
| `Seeker.Managers` | no | 6 | ? | unknown |  |
| `Android.Animation` | no | 4 | ? | unknown |  |
| `Android.Net` | no | 4 | ? | unknown |  |
| `Microsoft.Extensions` | no | 4 | ? | unknown |  |
| `Java.IO` | no | 3 | ? | unknown |  |
| `Java.Lang` | no | 3 | ? | unknown |  |
| `MessagePack` | yes | 3 | ? | unknown |  |
| `Seeker.Extensions` | no | 3 | ? | unknown |  |
| `Android` | no | 2 | ? | unknown |  |
| `AndroidX.ConstraintLayout` | no | 2 | ? | unknown |  |
| `AndroidX.Lifecycle` | no | 2 | ? | unknown |  |
| `AndroidX.ViewPager2` | no | 2 | ? | unknown |  |
| `Android.Hardware` | no | 1 | ? | unknown |  |
| `Android.Media` | no | 1 | ? | unknown |  |
| `Android.Security` | no | 1 | ? | unknown |  |
| `Android.Support` | no | 1 | ? | unknown |  |
| `Android.Webkit` | no | 1 | ? | unknown |  |
| `Common.Browse` | no | 1 | ? | unknown |  |
| `Java.Security` | no | 1 | ? | unknown |  |
| `Javax.Crypto` | no | 1 | ? | unknown |  |
| `Javax.Security` | no | 1 | ? | unknown |  |
| `MessagePack.Formatters` | no | 1 | ? | unknown |  |
| `MessagePack.Resolvers` | no | 1 | ? | unknown |  |
| `Org.Json` | no | 1 | ? | unknown |  |
| `Seeker.BrowseFragment` | no | 1 | ? | unknown |  |
| `Seeker.Helpers` | no | 1 | ? | unknown |  |
| `global::Utility.CommandLine` | no | 1 | ? | unknown |  |
| `GitInfo` | yes | 0 | ? | unknown |  |
| `MessagePackAnalyzer` | yes | 0 | ? | unknown |  |
| `Microsoft.CSharp` | yes | 0 | ? | unknown |  |
| `Microsoft.CodeAnalysis.NetAnalyzers` | yes | 0 | ? | unknown |  |
| `Microsoft.SourceLink.GitHub` | yes | 0 | ? | unknown |  |
| `SonarAnalyzer.CSharp` | yes | 0 | ? | unknown |  |
| `StyleCop.Analyzers` | yes | 0 | ? | unknown |  |
| `Swashbuckle.AspNetCore` | yes | 0 | ? | unknown |  |
| `System.IdentityModel.Tokens.Jwt` | yes | 0 | ? | unknown |  |
| `System.Memory` | yes | 0 | ? | unknown |  |
| `Utility.CommandLine.Arguments` | yes | 0 | ? | unknown |  |
| `Utility.CommandLine.Progress` | yes | 0 | ? | unknown |  |
| `Newtonsoft.Json` (also `System.Text.Json`) | yes | 2 | serde_json | good |  |
| `Microsoft.Data.Sqlite` | yes | 0 | rusqlite | good |  |

### Pieces, in port order

- wave 0: `Common/ChunkedStreamWriter.cs` (32 lines)
- wave 0: `Common/CommonState.cs` (12 lines)
- wave 0: `Common/Exceptions/` (6 lines)
- wave 0: `Common/Filtering/` (39 lines)
- wave 0: `Common/KeyConsts.cs` (144 lines)
- wave 0: `Common/Logging/` (57 lines)
- wave 0: `Common/Messages/` (295 lines)
- wave 0: `Common/PositionTrackingOutputStream.cs` (49 lines)
- wave 0: `Common/SearchEnums.cs` (62 lines)
- wave 0: `Common/SearchResponseUtil.cs` (69 lines)
- wave 0: `Common/StringKey.cs` (28 lines)
- wave 0: `Common/ThemeEnums.cs` (21 lines)
- wave 0: `Common/VersionCompare.cs` (34 lines)
- wave 0: `Common/YtMusic.cs` (238 lines)
- wave 0: `Common/bzip2/` (2824 lines)
- wave 0: `Seeker/Constants.cs` (10 lines)
- wave 0: `Seeker/Exceptions/` (6 lines)
- wave 0: `Seeker/Helpers/AnchoredMenu/` (371 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat.Console/AssemblyInfo.cs` (8 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat.Console/Main.cs` (83 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/AssemblyInfo.cs` (8 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/AsyncResults/` (31 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/BufferHelpers.cs` (21 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Enums/` (17 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/EventArgs/` (31 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Exceptions/` (43 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/INatDevice.cs` (17 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/ISearcher.cs` (18 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Logging/` (109 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Mapping.cs` (49 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/NatDevice.cs` (23 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/NatDeviceExtensions.cs` (103 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Pmp/` (87 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Messages/Requests/` (58 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Messages/Responses/` (45 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/SocketGroup.cs` (64 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/` (43 lines)
- wave 0: `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/Requests/` (201 lines)
- wave 0: `Seeker/Properties/` (7 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Console/EnvironmentVariables.cs` (80 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Console/MusicBrainz.cs` (274 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Console/Utility.cs` (114 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Web/api/Entities/` (48 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Web/api/Extensions.cs` (44 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Web/api/ISharedFileCache.cs` (15 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Web/api/Program.cs` (30 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Web/api/Security/` (52 lines)
- wave 0: `Seeker/Soulseek.NET-master/examples/Web/api/SharedFileCache.cs` (103 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/CharacterEncoding.cs` (24 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Common/` (547 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Diagnostics/` (119 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Directory.cs` (20 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Exceptions/` (820 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/File.cs` (56 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/FileAttribute.cs` (14 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/FileAttributeType.cs` (12 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/ISearchResponseCache.cs` (10 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/IUserEndPointCache.cs` (10 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Messaging/Compression/` (4001 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Messaging/Messages/` (52 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Messaging/Messages/Distributed/` (190 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Messaging/Messages/Initialization/` (84 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Network/Tcp/` (1188 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Properties/` (5 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/RawBrowseResponse.cs` (28 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/RawSearchResponse.cs` (29 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/RoomData.cs` (26 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/RoomInfo.cs` (24 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/RoomList.cs` (32 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/RoomTicker.cs` (14 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Search.cs` (35 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/SearchInternal.cs` (191 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/SearchQuery.cs` (40 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/SearchScope.cs` (41 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/SearchScopeType.cs` (11 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/SearchStates.cs` (19 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/ServerInfo.cs` (34 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/SoulseekClientState.cs` (16 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/Transfer.cs` (80 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/TransferDirection.cs` (9 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/TransferStates.cs` (27 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/UserData.cs` (26 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/UserInfo.cs` (22 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/UserPresence.cs` (10 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/UserStatistics.cs` (20 lines)
- wave 0: `Seeker/Soulseek.NET-master/src/UserStatus.cs` (16 lines)
- wave 0: `Seeker/Utils/` (468 lines)
- wave 1: `Common/Browse/`, `Common/Search/`, `Common/Share/`, `Seeker/Browse/`, `Seeker/Chatroom/`, `Seeker/Helpers/`, `Seeker/Helpers/ActionSheet/`, `Seeker/Messages/`, `Seeker/Search/`, `Seeker/Serialization/`, `Seeker/Services/`, `Seeker/Transfers/`, tangled: one piece (29848 lines)
- wave 1: `Common/MockSoulseekClient.cs` (2721 lines)
- wave 1: `Common/SimpleHelpers.cs` (568 lines)
- wave 1: `Common/Users/` (227 lines)
- wave 1: `Seeker/Mono.Nat-master/Mono.Nat/AsyncExtensions.cs` (29 lines)
- wave 1: `Seeker/Mono.Nat-master/Mono.Nat/Pmp/Searchers/` (115 lines)
- wave 1: `Seeker/Mono.Nat-master/Mono.Nat/Searcher.cs` (86 lines)
- wave 1: `Seeker/Mono.Nat-master/Mono.Nat/Upnp/` (156 lines)
- wave 1: `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Messages/Responses/` (110 lines)
- wave 1: `Seeker/Mono.Nat-master/Mono.Nat/Upnp/Searchers/` (209 lines)
- wave 1: `Seeker/Soulseek.NET-master/examples/Console/Program.cs` (336 lines)
- wave 1: `Seeker/Soulseek.NET-master/examples/Web/api/DTO/` (281 lines)
- wave 1: `Seeker/Soulseek.NET-master/examples/Web/api/Room.cs` (30 lines)
- wave 1: `Seeker/Soulseek.NET-master/examples/Web/api/Trackers/` (279 lines)
- wave 1: `Seeker/Soulseek.NET-master/src/BrowseResponse.cs` (27 lines)
- wave 1: `Seeker/Soulseek.NET-master/src/EventArgs/` (478 lines)
- wave 1: `Seeker/Soulseek.NET-master/src/ISearchResponder.cs` (16 lines)
- wave 1: `Seeker/Soulseek.NET-master/src/ISoulseekClient.cs` (130 lines)
- wave 1: `Seeker/Soulseek.NET-master/src/Messaging/` (600 lines)
- wave 1: `Seeker/Soulseek.NET-master/src/Options/` (607 lines)
- wave 1: `Seeker/Soulseek.NET-master/src/SearchResponse.cs` (43 lines)
- wave 1: `Seeker/Soulseek.NET-master/src/TransferInternal.cs` (123 lines)
- wave 2: `Common/Debug/` (401 lines)
- wave 2: `Common/PreferencesState.cs` (228 lines)
- wave 2: `Common/Serialization/` (1153 lines)
- wave 2: `Common/Services/` (1035 lines)
- wave 2: `Common/Settings/` (716 lines)
- wave 2: `Common/Transfers/` (2255 lines)
- wave 2: `Seeker/Login/` (566 lines)
- wave 2: `Seeker/Main/` (1640 lines)
- wave 2: `Seeker/Mono.Nat-master/Mono.Nat/NatUtility.cs` (74 lines)
- wave 2: `Seeker/Player/` (4194 lines)
- wave 2: `Seeker/Soulseek.NET-master/examples/Web/api/Controllers/` (892 lines)
- wave 2: `Seeker/Soulseek.NET-master/examples/Web/api/Startup.cs` (587 lines)
- wave 2: `Seeker/Soulseek.NET-master/src/Messaging/Messages/Peer/` (583 lines)
- wave 2: `Seeker/Soulseek.NET-master/src/Messaging/Messages/Server/` (2012 lines)
- wave 2: `Seeker/Soulseek.NET-master/src/Network/` (1793 lines)
- wave 2: `Seeker/UPnP/` (433 lines)
- wave 2: `Seeker/Users/` (2383 lines)
- wave 3: `Seeker/SeekerApplication.cs` (903 lines)
- wave 3: `Seeker/Settings/Rows/` (2731 lines)
- wave 3: `Seeker/Soulseek.NET-master/src/DistributedNetworkInfo.cs` (52 lines)
- wave 3: `Seeker/Soulseek.NET-master/src/Messaging/Handlers/` (914 lines)
- wave 3: `Seeker/Soulseek.NET-master/src/SearchResponder.cs` (163 lines)
- wave 4: `Seeker/Settings/` (2987 lines)
- wave 4: `Seeker/Soulseek.NET-master/src/SoulseekClient.cs` (2833 lines)

### Decisions for the user

**D1** (shape): The app is a server, entered through InstrumentationTests (InstrumentationTests), Mono.Nat.Console (Seeker/Mono.Nat-master/Mono.Nat.Console), Seeker (Seeker), Console (Seeker/Soulseek.NET-master/examples/Console), WebAPI (Seeker/Soulseek.NET-master/examples/Web/api). Port every entry point, in that shape?

> Yes: an axum front door (`app front-door`) takes the server over first

**D2** (blocked Seeker/Soulseek.NET-master/examples/Web/api/Controllers/): Seeker/Soulseek.NET-master/examples/Web/api/Controllers/ is blocked: `Microsoft.AspNetCore` has no Rust equivalent. Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D3** (blocked Seeker/Soulseek.NET-master/examples/Web/api/DTO/): Seeker/Soulseek.NET-master/examples/Web/api/DTO/ is blocked: `Microsoft.AspNetCore` has no Rust equivalent. Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D4** (blocked Seeker/Soulseek.NET-master/examples/Web/api/Program.cs): Seeker/Soulseek.NET-master/examples/Web/api/Program.cs is blocked: `Microsoft.AspNetCore` has no Rust equivalent. Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D5** (blocked Seeker/Soulseek.NET-master/examples/Web/api/Security/): Seeker/Soulseek.NET-master/examples/Web/api/Security/ is blocked: `Microsoft.AspNetCore` has no Rust equivalent. Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D6** (blocked Seeker/Soulseek.NET-master/examples/Web/api/Startup.cs): Seeker/Soulseek.NET-master/examples/Web/api/Startup.cs is blocked: `Microsoft.AspNetCore` has no Rust equivalent. Rework that part in Rust, or keep the unit outside?

> Research the blocker first; then port it with the piece that uses it

**D7** (dependency Microsoft.AspNetCore.Authentication.JwtBearer): No crate does what Microsoft.AspNetCore.Authentication.JwtBearer does (used by 5 units; a framework is an application rewrite, not a port). Reimplement what the app uses, or drop the feature?

> Reimplement only the part the app uses, proved by its recorded cases

**D8** (dependency Android.Content): Which crate replaces Android.Content (used by 18 units)?

> Research it against primary sources into rust/research/Android.Content.md before porting what uses it

**D9** (dependency Android.Widget): Which crate replaces Android.Widget (used by 17 units)?

> Research it against primary sources into rust/research/Android.Widget.md before porting what uses it

**D10** (dependency Android.OS): Which crate replaces Android.OS (used by 16 units)?

> Research it against primary sources into rust/research/Android.OS.md before porting what uses it

**D11** (dependency Android.Views): Which crate replaces Android.Views (used by 16 units)?

> Research it against primary sources into rust/research/Android.Views.md before porting what uses it

**D12** (dependency Android.App): Which crate replaces Android.App (used by 14 units)?

> Research it against primary sources into rust/research/Android.App.md before porting what uses it

**D13** (dependency Google.Android): Which crate replaces Google.Android (used by 14 units)?

> Research it against primary sources into rust/research/Google.Android.md before porting what uses it

**D14** (dependency Android.Graphics): Which crate replaces Android.Graphics (used by 12 units)?

> Research it against primary sources into rust/research/Android.Graphics.md before porting what uses it

**D15** (dependency AndroidX.Core): Which crate replaces AndroidX.Core (used by 12 units)?

> Research it against primary sources into rust/research/AndroidX.Core.md before porting what uses it

**D16** (dependency AndroidX.RecyclerView): Which crate replaces AndroidX.RecyclerView (used by 12 units)?

> Research it against primary sources into rust/research/AndroidX.RecyclerView.md before porting what uses it

**D17** (dependency Android.Runtime): Which crate replaces Android.Runtime (used by 11 units)?

> Research it against primary sources into rust/research/Android.Runtime.md before porting what uses it

**D18** (dependency Android.Util): Which crate replaces Android.Util (used by 11 units)?

> Research it against primary sources into rust/research/Android.Util.md before porting what uses it

**D19** (dependency AndroidX.AppCompat): Which crate replaces AndroidX.AppCompat (used by 8 units)?

> Research it against primary sources into rust/research/AndroidX.AppCompat.md before porting what uses it

**D20** (dependency AndroidX.DocumentFile): Which crate replaces AndroidX.DocumentFile (used by 8 units)?

> Research it against primary sources into rust/research/AndroidX.DocumentFile.md before porting what uses it

**D21** (dependency AndroidX.Fragment): Which crate replaces AndroidX.Fragment (used by 8 units)?

> Research it against primary sources into rust/research/AndroidX.Fragment.md before porting what uses it

**D22** (dependency Seeker): Which crate replaces Seeker (used by 7 units)?

> Research it against primary sources into rust/research/Seeker.md before porting what uses it

**D23** (dependency Android.Provider): Which crate replaces Android.Provider (used by 6 units)?

> Research it against primary sources into rust/research/Android.Provider.md before porting what uses it

**D24** (dependency Android.Text): Which crate replaces Android.Text (used by 6 units)?

> Research it against primary sources into rust/research/Android.Text.md before porting what uses it

**D25** (dependency AndroidX.Activity): Which crate replaces AndroidX.Activity (used by 6 units)?

> Research it against primary sources into rust/research/AndroidX.Activity.md before porting what uses it

**D26** (dependency Seeker.Managers): Which crate replaces Seeker.Managers (used by 6 units)?

> Research it against primary sources into rust/research/Seeker.Managers.md before porting what uses it

**D27** (dependency Android.Animation): Which crate replaces Android.Animation (used by 4 units)?

> Research it against primary sources into rust/research/Android.Animation.md before porting what uses it

**D28** (dependency Android.Net): Which crate replaces Android.Net (used by 4 units)?

> Research it against primary sources into rust/research/Android.Net.md before porting what uses it

**D29** (dependency Microsoft.Extensions): Which crate replaces Microsoft.Extensions (used by 4 units)?

> Research it against primary sources into rust/research/Microsoft.Extensions.md before porting what uses it

**D30** (dependency Java.IO): Which crate replaces Java.IO (used by 3 units)?

> Research it against primary sources into rust/research/Java.IO.md before porting what uses it

**D31** (dependency Java.Lang): Which crate replaces Java.Lang (used by 3 units)?

> Research it against primary sources into rust/research/Java.Lang.md before porting what uses it

**D32** (dependency MessagePack): Which crate replaces MessagePack (used by 3 units)?

> Research it against primary sources into rust/research/MessagePack.md before porting what uses it

**D33** (dependency Seeker.Extensions): Which crate replaces Seeker.Extensions (used by 3 units)?

> Research it against primary sources into rust/research/Seeker.Extensions.md before porting what uses it

**D34** (dependency Android): Which crate replaces Android (used by 2 units)?

> Research it against primary sources into rust/research/Android.md before porting what uses it

**D35** (dependency AndroidX.ConstraintLayout): Which crate replaces AndroidX.ConstraintLayout (used by 2 units)?

> Research it against primary sources into rust/research/AndroidX.ConstraintLayout.md before porting what uses it

**D36** (dependency AndroidX.Lifecycle): Which crate replaces AndroidX.Lifecycle (used by 2 units)?

> Research it against primary sources into rust/research/AndroidX.Lifecycle.md before porting what uses it

**D37** (dependency AndroidX.ViewPager2): Which crate replaces AndroidX.ViewPager2 (used by 2 units)?

> Research it against primary sources into rust/research/AndroidX.ViewPager2.md before porting what uses it

**D38** (dependency Android.Hardware): Which crate replaces Android.Hardware (used by 1 unit)?

> Research it against primary sources into rust/research/Android.Hardware.md before porting what uses it

**D39** (dependency Android.Media): Which crate replaces Android.Media (used by 1 unit)?

> Research it against primary sources into rust/research/Android.Media.md before porting what uses it

**D40** (dependency Android.Security): Which crate replaces Android.Security (used by 1 unit)?

> Research it against primary sources into rust/research/Android.Security.md before porting what uses it

**D41** (dependency Android.Support): Which crate replaces Android.Support (used by 1 unit)?

> Research it against primary sources into rust/research/Android.Support.md before porting what uses it

**D42** (dependency Android.Webkit): Which crate replaces Android.Webkit (used by 1 unit)?

> Research it against primary sources into rust/research/Android.Webkit.md before porting what uses it

**D43** (dependency Common.Browse): Which crate replaces Common.Browse (used by 1 unit)?

> Research it against primary sources into rust/research/Common.Browse.md before porting what uses it

**D44** (dependency Java.Security): Which crate replaces Java.Security (used by 1 unit)?

> Research it against primary sources into rust/research/Java.Security.md before porting what uses it

**D45** (dependency Javax.Crypto): Which crate replaces Javax.Crypto (used by 1 unit)?

> Research it against primary sources into rust/research/Javax.Crypto.md before porting what uses it

**D46** (dependency Javax.Security): Which crate replaces Javax.Security (used by 1 unit)?

> Research it against primary sources into rust/research/Javax.Security.md before porting what uses it

**D47** (dependency MessagePack.Formatters): Which crate replaces MessagePack.Formatters (used by 1 unit)?

> Research it against primary sources into rust/research/MessagePack.Formatters.md before porting what uses it

**D48** (dependency MessagePack.Resolvers): Which crate replaces MessagePack.Resolvers (used by 1 unit)?

> Research it against primary sources into rust/research/MessagePack.Resolvers.md before porting what uses it

**D49** (dependency Org.Json): Which crate replaces Org.Json (used by 1 unit)?

> Research it against primary sources into rust/research/Org.Json.md before porting what uses it

**D50** (dependency Seeker.BrowseFragment): Which crate replaces Seeker.BrowseFragment (used by 1 unit)?

> Research it against primary sources into rust/research/Seeker.BrowseFragment.md before porting what uses it

**D51** (dependency Seeker.Helpers): Which crate replaces Seeker.Helpers (used by 1 unit)?

> Research it against primary sources into rust/research/Seeker.Helpers.md before porting what uses it

**D52** (dependency global::Utility.CommandLine): Which crate replaces global::Utility.CommandLine (used by 1 unit)?

> Research it against primary sources into rust/research/global--Utility.CommandLine.md before porting what uses it

**D53** (dependency GitInfo): Which crate replaces GitInfo (declared, no unit imports it)?

> Research it against primary sources into rust/research/GitInfo.md before porting what uses it

**D54** (dependency MessagePackAnalyzer): Which crate replaces MessagePackAnalyzer (declared, no unit imports it)?

> Research it against primary sources into rust/research/MessagePackAnalyzer.md before porting what uses it

**D55** (dependency Microsoft.CSharp): Which crate replaces Microsoft.CSharp (declared, no unit imports it)?

> Research it against primary sources into rust/research/Microsoft.CSharp.md before porting what uses it

**D56** (dependency Microsoft.CodeAnalysis.NetAnalyzers): Which crate replaces Microsoft.CodeAnalysis.NetAnalyzers (declared, no unit imports it)?

> Research it against primary sources into rust/research/Microsoft.CodeAnalysis.NetAnalyzers.md before porting what uses it

**D57** (dependency Microsoft.SourceLink.GitHub): Which crate replaces Microsoft.SourceLink.GitHub (declared, no unit imports it)?

> Research it against primary sources into rust/research/Microsoft.SourceLink.GitHub.md before porting what uses it

**D58** (dependency SonarAnalyzer.CSharp): Which crate replaces SonarAnalyzer.CSharp (declared, no unit imports it)?

> Research it against primary sources into rust/research/SonarAnalyzer.CSharp.md before porting what uses it

**D59** (dependency StyleCop.Analyzers): Which crate replaces StyleCop.Analyzers (declared, no unit imports it)?

> Research it against primary sources into rust/research/StyleCop.Analyzers.md before porting what uses it

**D60** (dependency Swashbuckle.AspNetCore): Which crate replaces Swashbuckle.AspNetCore (declared, no unit imports it)?

> Research it against primary sources into rust/research/Swashbuckle.AspNetCore.md before porting what uses it

**D61** (dependency System.IdentityModel.Tokens.Jwt): Which crate replaces System.IdentityModel.Tokens.Jwt (declared, no unit imports it)?

> Research it against primary sources into rust/research/System.IdentityModel.Tokens.Jwt.md before porting what uses it

**D62** (dependency System.Memory): Which crate replaces System.Memory (declared, no unit imports it)?

> Research it against primary sources into rust/research/System.Memory.md before porting what uses it

**D63** (dependency Utility.CommandLine.Arguments): Which crate replaces Utility.CommandLine.Arguments (declared, no unit imports it)?

> Research it against primary sources into rust/research/Utility.CommandLine.Arguments.md before porting what uses it

**D64** (dependency Utility.CommandLine.Progress): Which crate replaces Utility.CommandLine.Progress (declared, no unit imports it)?

> Research it against primary sources into rust/research/Utility.CommandLine.Progress.md before porting what uses it

**D65** (tangled units): Common/Browse/, Common/Search/, Common/Share/, Seeker/Browse/, Seeker/Chatroom/, Seeker/Helpers/, Seeker/Helpers/ActionSheet/, Seeker/Messages/, Seeker/Search/, Seeker/Serialization/, Seeker/Services/, Seeker/Transfers/ import each other (29848 lines). Port them as one piece?

> Yes: one piece in wave 1, no glue between its parts

