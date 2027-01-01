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

"""Writes Common/Native/RustSoulseekClient.Stubs.cs: every ISoulseekClient member that
RustSoulseekClient.cs and its other hand-written partials (RustSoulseekClient.*.cs) do not implement yet, throwing NotSupportedException (ADR-023), and
every event. Run from the repository root after implementing a member by hand:

    python rust/tools/gen_client_stubs.py
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
INTERFACE = ROOT / "Seeker/Soulseek.NET-master/src/ISoulseekClient.cs"
OUT = ROOT / "Common/Native/RustSoulseekClient.Stubs.cs"
HAND = [p for p in sorted(OUT.parent.glob("RustSoulseekClient*.cs")) if p != OUT]


def declarations():
    src = INTERFACE.read_text(encoding="utf-8-sig")
    body = src[src.index("interface ISoulseekClient"):]
    body = body[body.index("{") + 1:body.rindex("}")]
    body = body[:body.rindex("}")]
    lines = [l for l in body.split("\n") if not l.strip().startswith("//")]
    # a property's "{ get; }" holds a semicolon of its own
    text = re.sub(r"\{\s*get;\s*\}", "{ get };", "\n".join(lines))
    for d in text.split(";"):
        d = re.sub(r"\s+", " ", d).strip()
        if d:
            yield d.removeprefix("public ")


def params_start(d):
    """Where a method's parameter list opens: the first parenthesis right after a name, so a
    tuple return type (Task<(Search Search, ...)>) is not taken for it. -1 if none."""
    m = re.search(r"\w\s*\(", d)
    return m.end() - 1 if m else -1


def name_of(d):
    start = params_start(d)
    head = d[:start + 1] if start >= 0 else d
    m = re.search(r"(\w+)\s*(\(|\{|$)", head)
    return m.group(1) if m else d


def signature_key(d):
    """A method's name and parameter types, so overloads are told apart."""
    start = params_start(d)
    if start < 0:
        return name_of(d)
    params = d[start + 1:d.rindex(")")]
    types = [re.sub(r"\s*=.*$", "", p).strip().rsplit(" ", 1)[0] for p in split_params(params)]
    return name_of(d) + "(" + ",".join(types) + ")"


def split_params(params):
    depth, current, out = 0, "", []
    for ch in params:
        if ch in "<(":
            depth += 1
        elif ch in ">)":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(current)
            current = ""
        else:
            current += ch
    if current.strip():
        out.append(current)
    return out


def implemented():
    """Signatures the hand-written files already have, read the same way."""
    text = "\n".join(p.read_text(encoding="utf-8") for p in HAND)
    found = set()
    for m in re.finditer(r"public (?:async )?[^;={]*?\w\s*\(", text):
        # up to the parenthesis that closes the parameters, defaults and all
        depth, end = 0, m.end() - 1
        for end in range(m.end() - 1, len(text)):
            depth += {"(": 1, ")": -1}.get(text[end], 0)
            if depth == 0:
                break
        found.add(signature_key(re.sub(r"\s+", " ", text[m.start() + 7:end + 1]).removeprefix("async ")))
    for m in re.finditer(r"public [\w<>?,. ()]+? (\w+) \{ get", text):
        found.add(m.group(1))
    for m in re.finditer(r"public (\w+) (\w+) =>", text):
        found.add(m.group(2))
    return found


def main():
    done = implemented()
    out = []
    for d in declarations():
        if d.startswith("event "):
            out.append(f"        public {d};")
            continue
        key = signature_key(d)
        if key in done:
            continue
        if "{ get" in d:
            out.append(f"        public {d.replace('{ get }', '').strip()} => throw NotPorted();")
        else:
            out.append(f"        public {d} => throw NotPorted();")
    header = (ROOT / "rust/tools/stub_header.txt").read_text(encoding="utf-8")
    OUT.write_text(header + "\n".join(out) + "\n    }\n}\n#endif\n", encoding="utf-8", newline="\n")
    print(f"{len(out)} members written to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
