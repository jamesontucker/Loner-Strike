#!/usr/bin/env python3
"""Keeps app/src-tauri/src/navpack_shipped.txt: the sha256 of every file the nav pack has ever
published (each list.json's nav/lsv/lss/jmp, and the earlier pack navs its entries replace), so a
full removal can tell the pack files Loner-Strike 1.1.0 laid without noting them from the
player's own (navpack.rs remove_unrecorded). Valve's own files are never in it: an entry's
"replaces" can name a stock Condition Zero nav (the pack's _cz navs give way to it), so pass the
games' stock nav hashes with --stock ("<sha256> <path>" lines, as Get-FileHash prints them).

  scripts/navpack-shipped.py --stock stock-sha.txt list.json [more list.json ...]

Hashes already in the file stay: it only grows.
"""
import argparse, json, os, re, sys

OUT = os.path.join(os.path.dirname(__file__), "..", "app", "src-tauri", "src", "navpack_shipped.txt")
HEAD = """# The sha256 of every file the nav pack published (.nav, .lsv, .lss, .jmp), current and earlier lists,
# and the earlier pack navs the entries replace; never one of the games' own files.
# Made by scripts/navpack-shipped.py: run it on each new list.json before a release.
"""

ap = argparse.ArgumentParser()
ap.add_argument("--stock", required=True)
ap.add_argument("lists", nargs="+")
a = ap.parse_args()
hexre = re.compile(r"^[0-9a-f]{64}$")
stock = {l.split()[0].lower() for l in open(a.stock) if l.strip()}
have = set()
if os.path.exists(OUT):
    have = {l.strip() for l in open(OUT) if hexre.match(l.strip())}
for f in a.lists:
    d = json.load(open(f))
    for m in d["maps"] if isinstance(d, dict) else d:
        for k in ("nav_sha256", "lsv_sha256", "lss_sha256", "jmp_sha256"):
            if m.get(k):
                have.add(m[k].lower())
        have.update(r.lower() for r in m.get("replaces", []))
bad = [h for h in have if not hexre.match(h)]
if bad:
    sys.exit(f"not a sha256: {bad[:3]}")
out = sorted(have - stock)
with open(OUT, "w", newline="\n") as f:
    f.write(HEAD + "".join(h + "\n" for h in out))
print(f"{len(out)} hashes ({len(have & stock)} stock ones left out)")
