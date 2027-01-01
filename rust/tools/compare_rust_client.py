# Copyright (c) 2026 MusicBay contributors
#
# This file is part of MusicBay
#
# MusicBay is free software: you can redistribute it and/or modify
# it under the terms of the GNU General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# MusicBay is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
# GNU General Public License for more details.
#
# You should have received a copy of the GNU General Public License
# along with MusicBay. If not, see <http://www.gnu.org/licenses/>.

"""The end-to-end proof (ADR-012): compares the transcripts RustSoulseekClient produced
(tests/network-rust, from the recorder with MB_RUST_CLIENT=1) with C#'s (tests/network), on what
the network test compares: the bytes per connection, the events, the result and the calls.
Exits 1 if any differs. Run from rust/:

    python tools/compare_rust_client.py
"""

import json
import pathlib
import re
import sys
import zlib

TESTS = pathlib.Path(__file__).resolve().parents[1] / "musicbay-core/tests"


def os_neutral(text):
    # OS socket errors match on their type and prefix only (ADR-025)
    return re.sub(r'Read error: [^"]*', "Read error: <os>", text).replace(
        "TaskCanceledException", "OperationCanceledException")


def uncompressed(hexed):
    """Each compressed peer reply (browse 5, search 9, folder contents 37) unpacked, as
    tests/network.rs compares them: .NET and flate2 pack the same data differently (ADR-015)."""
    data, out, at = bytes.fromhex(hexed), [], 0
    while at + 8 <= len(data):
        length = int.from_bytes(data[at:at + 4], "little", signed=True)
        code = int.from_bytes(data[at + 4:at + 8], "little", signed=True)
        end = at + 4 + length
        if length < 4 or end > len(data):
            break
        try:
            if code not in (5, 9, 37):
                raise zlib.error
            out.append(f"[{code}:{zlib.decompress(data[at + 8:end]).hex()}]")
        except zlib.error:
            out.append(data[at:end].hex())
        at = end
    out.append(data[at:].hex())
    return "".join(out)


def key(t):
    sent = {}
    for e in t["log"]:
        if e.get("dir") == "c2s":
            conn = e.get("conn", "server")
            sent[conn] = sent.get(conn, "") + e["hex"]
    sent = {conn: uncompressed(h) for conn, h in sent.items()}
    events = os_neutral(json.dumps([e for e in t["log"] if "event" in e]))
    return {
        "bytes": sent,
        "events": events,
        "result": os_neutral(json.dumps(t["result"])),
        "calls": os_neutral(json.dumps(t.get("calls") or [], sort_keys=True)),
    }


def main():
    rust = sorted((TESTS / "network-rust").glob("*.json"))
    if not rust:
        sys.exit("no transcripts in tests/network-rust; run the recorder with MB_RUST_CLIENT=1")
    failed = 0
    for path in rust:
        want = key(json.loads((TESTS / "network" / path.name).read_text(encoding="utf-8")))
        got = key(json.loads(path.read_text(encoding="utf-8")))
        differ = [k for k in want if want[k] != got[k]]
        print(f"{path.stem}: {'match' if not differ else 'DIFFERS in ' + ', '.join(differ)}")
        for k in differ:
            print(f"  want {str(want[k])[:400]}\n  got  {str(got[k])[:400]}")
        failed += bool(differ)
    print(f"{len(rust) - failed}/{len(rust)} transcripts match")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
