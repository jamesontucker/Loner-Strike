#!/usr/bin/env python3
"""Checks that the handles of everyone a player gives orders to by name resolve the way the game's
order matching reads names (gm_botchat.sma name_parts_of / name_score), typed and spoken.

    python3 scripts/order-names-check.py      # exit 1 on a problem

Who: Career's player-facing rosters (career/world.rs: the pre-made clan, the CXL's clans you can take
over, the first scrim's clan), the regions' made handles (career/regions.rs `handles`: the clans of
the other regions' Open, and their made players), and the tryout candidates (career/tryouts.rs).
The World Cyber Gathering's parody fives (world.rs PROS) are only warned about: they're rarely
ordered.

A handle passes when:
- its spoken form (lowercase, leetspeak between letters read as the letter: "kr0n" is "kron",
  digits at the ends dropped: "Ethan007" is "ethan") has a name part of three letters or more;
- that part isn't an order word, a game word or an everyday word the matcher skips (the lists
  are read from gm_botchat.sma), nor one letter off an order word ("Leek" and "peek");
- no two on one team (a written clan, or a made pool where a team is drawn from) sound alike:
  the same spoken part, the same first three letters, or one letter off.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SMA = os.path.join(ROOT, "plugins", "scripting", "gm_botchat.sma")
CAREER = os.path.join(ROOT, "app", "src-tauri", "src", "career")


def read(p):
    return open(p, encoding="utf-8").read()


def word_list(src, start):
    """the quoted words of the first array after `start`"""
    i = src.index(start)
    j = src.index("}", i)
    return set(re.findall(r'"([a-z]+)"', src[i:j]))


sma = read(SMA)
ORDER = word_list(sma, "bool:order_word(const w[])")
COMMON = word_list(sma, "bool:common_word(const w[])")
GAME = word_list(sma, "static const GAME[][] =")
m = re.search(r"EN_WORDS\[\]\[\]\s*=\s*\{", sma)
EVERYDAY = word_list(sma, sma[m.start():m.end()]) if m else set()
# (the order words people say besides the matcher's verbs: callouts, buys, sites)
SAID = {"rush", "hold", "go", "back", "push", "eco", "flash", "smoke", "stack", "long", "mid", "short", "site", "save",
        "force", "plant", "defuse", "rotate", "fall", "wait", "drop", "buy", "cover", "peek", "nade", "awp", "deagle", "colt"}
SKIP = ORDER | COMMON | GAME | EVERYDAY | SAID


def spoken(handle):
    """the name parts a player calls them by, as name_parts_of reads them"""
    s = list(handle.lower())
    for i in range(1, len(s) - 1):
        if s[i - 1].isalpha() and s[i + 1].isalpha():
            s[i] = {"0": "o", "1": "i", "3": "e", "4": "a", "5": "s", "7": "t"}.get(s[i], s[i])
    return [p for p in re.findall(r"[a-z]+", "".join(s)) if len(p) >= 3]


def one_off(a, b):
    if abs(len(a) - len(b)) > 1:
        return False
    if len(a) == len(b):
        d = [i for i in range(len(a)) if a[i] != b[i]]
        return len(d) <= 1 or (len(d) == 2 and d[1] == d[0] + 1 and a[d[0]] == b[d[1]] and a[d[1]] == b[d[0]])
    if len(a) > len(b):
        a, b = b, a
    return any(b[:i] + b[i + 1:] == a for i in range(len(b)))


def first(handle):
    p = spoken(handle)
    return p[0] if p else ""


problems, warnings = [], []


def check_one(where, h, out):
    p = first(h)
    if not p:
        out.append(f"{where}: {h}: no part of three letters to call them by")
        return
    if p in SKIP:
        out.append(f"{where}: {h}: '{p}' is an order, game or everyday word")
    near = [w for w in ORDER | SAID if len(w) >= 4 and len(p) >= 4 and one_off(p, w)]
    if near:
        out.append(f"{where}: {h}: '{p}' is one letter off the order word {near}")


def check_team(where, handles, out):
    for h in handles:
        check_one(where, h, out)
    parts = [(h, first(h)) for h in handles]
    for i, (a, pa) in enumerate(parts):
        for b, pb in parts[i + 1:]:
            if not pa or not pb:
                continue
            if pa == pb or pa[:3] == pb[:3] or one_off(pa, pb):
                out.append(f"{where}: {a} and {b} sound alike ({pa} / {pb})")


world = read(os.path.join(CAREER, "world.rs"))
# the written clans: their name and their players' handles
for block in re.findall(r"pub const \w+: ClanSeed = ClanSeed \{(.*?)\n\};", world, re.S):
    name = re.search(r'name: "([^"]+)"', block).group(1)
    handles = re.findall(r'p\("[^"]+", "([^"]+)"', block)
    check_team(name, handles, problems)

regions = read(os.path.join(CAREER, "regions.rs"))
table = regions[regions.index("pub const REGIONS"):regions.index("\n];\n", regions.index("pub const REGIONS"))]
pools = {}
for rid, hs in re.findall(r'id: "(\w+)",.*?handles: &\[([^\]]*)\]', table, re.S):
    pools[rid] = re.findall(r'"([^"]+)"', hs)
    check_team(f"{rid} handles", pools[rid], problems)

tryouts = read(os.path.join(CAREER, "tryouts.rs"))
cands = re.findall(r'"([^"]+)"', tryouts[tryouts.index("const HANDLES: &[&str] = &["):tryouts.index("];", tryouts.index("const HANDLES"))])
check_team("tryout candidates", cands, problems)

# (the same spoken name for two people of the world is one name to the matcher: across the pools,
# the written clans and the candidates, every spoken name once)
seen = {}
everyone = [("candidates", h) for h in cands] + [(r, h) for r, hs in pools.items() for h in hs]
everyone += [("written", h) for h in re.findall(r'p\("[^"]+", "([^"]+)"', world)]
for where, h in everyone:
    p = first(h)
    if p in seen and seen[p][1] != h:
        problems.append(f"{h} ({where}) and {seen[p][1]} ({seen[p][0]}) are both called '{p}'")
    seen.setdefault(p, (where, h))

# the parody fives: warnings only
for cid, five in re.findall(r'\("(\w+)", \[(pro\(.*?)\]\),', world):
    handles = re.findall(r'(?:pro|igl)\("([^"]+)"\)', five)
    check_team(f"parody {cid}", handles, warnings)

for w in warnings:
    print("warning:", w)
for p in problems:
    print("PROBLEM:", p)
print(f"{len(problems)} problems, {len(warnings)} warnings")
sys.exit(1 if problems else 0)
