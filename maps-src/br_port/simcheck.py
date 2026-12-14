#!/usr/bin/env python3
"""simcheck.py: br_port's numbers from a Battle Royale bot sim (gm_simrec's csv + the server's AMXX log).

    python3 simcheck.py <simrec.csv> <amxx log ...> [--layers br_port.layers.json]

Per game (a "game starts" line to its "won by" line in the BR log):
  - players, length (loot-up + fighting), drop-in deaths (out before the fighting starts, or by the world in the
    first 30 s of it: a fall), armed at the fight start (the BR plugin's own count);
  - the bots ever on each layer: below (more than 100 under the ground beside them, or in the ship's holds), high
    (more than 100 over it; over the water the quays' height is the ground), the surface;
  - stuck: a living bot that stays within 64 of one spot for 20 s or more (not under fire); grouped by where: the
    ship, the cranes, in the water (feet under the water's surface over the sea), elsewhere.
"""
import bisect
import collections
import json
import math
import os
import re
import sys

args = sys.argv[1:]
lp = os.path.join(os.path.dirname(os.path.abspath(__file__)), "br_port.layers.json")
if "--layers" in args:
    k = args.index("--layers")
    lp = args[k + 1]
    del args[k:k + 2]
csv, logs = args[0], args[1:]
L = json.load(open(lp))
G = L["grid"]
gnd, gx0, gy0, gs = G["ground"], G["x0"], G["y0"], G["step"]
dry = L["dry"]
SHIP = (-2816, -2368, -128, -1856)
CRANES = (-2240, -1280)
WATER_Z = -64


def cell(x, y):
    r, c = int(round((y - gy0) / gs)), int(round((x - gx0) / gs))
    return min(max(r, 0), len(gnd) - 1), min(max(c, 0), len(gnd[0]) - 1)


def layer(x, y, z):
    r, c = cell(x, y)
    near = [gnd[rr][cc] for rr in range(max(0, r - 2), min(len(gnd), r + 3)) for cc in range(max(0, c - 2), min(len(gnd[0]), c + 3))]
    if z < min(near) - 100:
        return "below"
    if z > max(near) + 100:
        return "high"
    return "surface"


# the water volumes themselves (axis boxes with a ! texture in the .map next to this script): "in the water" is a bot
# whose middle is inside one (the dry grid alone counted the sea caves' floor, under the water's level, as water)
WATER = []
for blk in re.findall(r"\n\{\n((?:\(.*\n)+)\}", open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "br_port.map")).read()):
    if " !" not in blk:
        continue
    pts = [tuple(map(float, m)) for m in re.findall(r"\( ([-\d.]+) ([-\d.]+) ([-\d.]+) \)", blk)]
    WATER.append(tuple(min(p[i] for p in pts) for i in range(3)) + tuple(max(p[i] for p in pts) for i in range(3)))


def in_water(x, y, z):
    return any(w[0] <= x <= w[3] and w[1] <= y <= w[4] and w[2] <= z <= w[5] - 16 for w in WATER)


def where(x, y, z):
    r, c = cell(x, y)
    if SHIP[0] <= x <= SHIP[2] and SHIP[1] <= y <= SHIP[3]:
        return "ship"
    if any(abs(x - cx) < 450 and -2700 <= y <= -1200 and z > 250 for cx in CRANES):
        return "cranes"
    if in_water(x, y, z):
        return "water"
    return "elsewhere"


# the BR log: games
games = []
g = None
for lf in logs:
    for line in open(lf, encoding="latin-1"):
        m = re.search(r"game starts, (\d+) players", line)
        if m:
            g = {"players": int(m.group(1)), "deaths": [], "won": None, "armed": None, "contact": None}
            games.append(g)
            continue
        if not g:
            continue
        m = re.search(r"out at (-?\d+) s \(#\d+\), by (\d+) \((\w*), (\d+) u\)", line)
        if m:
            g["deaths"].append((int(m.group(1)), int(m.group(2)), m.group(3)))
        m = re.search(r"fight starts, .*?(\d+) of (\d+) armed", line)
        if m:
            g["armed"] = (int(m.group(1)), int(m.group(2)))
        m = re.search(r"first contact at (\d+) s: (\d+) below ground, (\d+) high, (\d+) on the surface", line)
        if m:
            g["contact"] = tuple(int(v) for v in m.groups())
        m = re.search(r"won by .* after (\d+) s of fighting", line)
        if m:
            g["won"] = int(m.group(1))

# the recording: samples per bot, round starts
S = collections.defaultdict(list)
R, HIT = [], collections.defaultdict(list)
for line in open(csv, encoding="latin-1"):
    p = line.rstrip("\n").split(",")
    if p[0] == "S":
        S[int(p[2])].append((float(p[1]), float(p[4]), float(p[5]), float(p[6]) - 36, int(float(p[17])), p[13] == "1"))
    elif p[0] == "R" and p[2] == "start":
        R.append(float(p[1]))
    elif p[0] == "H":
        HIT[int(p[3])].append(float(p[1]))
R.sort()
for v in HIT.values():
    v.sort()


def in_round(t):
    i = bisect.bisect_right(R, t) - 1
    return i


per = collections.defaultdict(lambda: {"below": set(), "surface": set(), "high": set()})
stuck = collections.Counter()
stuck_at = collections.defaultdict(list)
for b, rows in S.items():
    rows.sort()
    for (t, x, y, z, hp, on_ground) in rows[::5]:
        if hp > 0 and on_ground:          # (on the ground: a drop-in falling from the sky isn't "high")
            per[in_round(t)][layer(x, y, z)].add(b)
    i = 0
    while i < len(rows):
        t0, x0, y0, z0, hp0, _g = rows[i]
        j = i
        while j + 1 < len(rows) and rows[j + 1][4] > 0 and math.dist(rows[j + 1][1:4], (x0, y0, z0)) < 64 and rows[j + 1][0] - rows[j][0] < 1:
            j += 1
        if hp0 > 0 and rows[j][0] - t0 >= 20:
            hits = HIT.get(b, [])
            k = bisect.bisect_left(hits, t0)
            if not (k < len(hits) and hits[k] <= rows[j][0]):
                w = where(x0, y0, z0)
                stuck[w] += 1
                stuck_at[w].append((round(x0), round(y0), round(z0), round(rows[j][0] - t0)))
        i = j + 1

# swimmers: each time a living bot is in the water (over the sea, feet 16+ under its surface) until he's out of it
# (or dies, or the recording jumps): how long it took him
swims = []          # (seconds, got out, x, y)
for b, rows in S.items():
    inside = None
    for (t, x, y, z, hp, g) in rows:
        r, c = cell(x, y)
        wet = hp > 0 and in_water(x, y, z)
        if wet and inside is None:
            inside = (t, x, y)
        elif inside is not None and (not wet or t - prev_t > 1.0):
            swims.append((prev_t - inside[0], hp > 0 and not wet and t - prev_t <= 1.0, round(inside[1]), round(inside[2])))
            inside = None
            if wet:
                inside = (t, x, y)
        prev_t = t

done = [x for x in games if x["won"] is not None]
print("games: %d started, %d complete" % (len(games), len(done)))
for k, x in enumerate(games):
    d = x["deaths"]
    drop_deaths = sum(1 for (t, kl, w) in d if t <= 0 or (w == "world" and t <= 30))
    world = sum(1 for (t, kl, w) in d if w == "world")
    rr = per.get(k, None)
    lay = "below %d, surface %d, high %d" % tuple(len(per[min(k, len(R) - 1)][n]) for n in ("below", "surface", "high")) if R else "-"
    print("game %d: %d players, %s, drop-in deaths %d (world deaths in all %d), armed at the fight start %s, first contact %s; bots on each layer: %s"
          % (k + 1, x["players"], ("%.1f min of fighting" % (x["won"] / 60.0)) if x["won"] is not None else "not finished",
             drop_deaths, world, "%d of %d" % x["armed"] if x["armed"] else "-", x["contact"], lay))
print("stuck 20 s+ (not under fire): %s" % dict(stuck))
for w, lst in stuck_at.items():
    if w != "elsewhere":
        print("  %s: %s" % (w, lst[:12]))
el = collections.Counter((round(x / 256), round(y / 256)) for (x, y, z, s) in stuck_at.get("elsewhere", []))
print("  elsewhere, the most (cell of 256 -> count): %s" % el.most_common(8))
out_ = sorted(d for d, ok, x, y in swims if ok)
print("in the water: %d times; got out %d (median %.0f s, %d within 20 s, longest %.0f s); died or still in at the end %d"
      % (len(swims), len(out_), out_[len(out_) // 2] if out_ else 0, sum(1 for d in out_ if d <= 20), out_[-1] if out_ else 0,
         sum(1 for d, ok, x, y in swims if not ok)))
for d, ok, x, y in sorted(swims, reverse=True)[:8]:
    print("  %4.0f s from %d %d (%s)" % (d, x, y, "out" if ok else "died / still in"))
