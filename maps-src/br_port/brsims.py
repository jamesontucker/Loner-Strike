#!/usr/bin/env python3
"""brsims.py: what a Battle Royale bench sim says about a map (any BR map: the places come from mapsize.py's table).

    python3 brsims.py <map> <result folder> [--pois <table name>] [--layers <map>.layers.json]

Reads the folder run2.sh leaves (gm_simrec's csv, the AMXX logs, the server console): per game the fighting length,
the first kill, armed bots at the fight start, crates and guns picked up; over all games where the bots were when the
fighting started (the nearest place to each), where they died (shot), how they died (shot, the zone, a fall or the
water), the share of bot time below ground, high (over 250), on the ship and the cranes (br_port), and the server's
frame rate (the console's `stats` every minute) and AMXX errors.
"""
import collections
import glob
import math
import os
import re
import statistics
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mapsize import POIS  # noqa: E402

args = sys.argv[1:]
table = None
if "--pois" in args:
    k = args.index("--pois")
    table = args[k + 1]
    del args[k:k + 2]
layers = None
if "--layers" in args:
    k = args.index("--layers")
    import json
    layers = json.load(open(args[k + 1]))["grid"]
    del args[k:k + 2]
mapname, folder = args[0], args[1]


def ground(x, y):
    g_ = layers["ground"]
    r = min(max(int(round((y - layers["y0"]) / layers["step"])), 0), len(g_) - 1)
    c = min(max(int(round((x - layers["x0"]) / layers["step"])), 0), len(g_[0]) - 1)
    return g_[r][c]
pois = POIS[table or mapname]
csvs = sorted(glob.glob(os.path.join(folder, "*.csv")), key=os.path.getsize)
csv = csvs[-1]


def near(x, y):
    return min(pois, key=lambda p: (p[1] - x) ** 2 + (p[2] - y) ** 2)[0]


# the log: games, deaths
games, g = [], None
errors = 0
for lf in sorted(glob.glob(os.path.join(folder, "L*.log"))) + sorted(glob.glob(os.path.join(folder, "error*.log"))):
    for line in open(lf, encoding="latin-1"):
        if "Run time error" in line or "[AMXX] Displaying debug trace" in line or os.path.basename(lf).startswith("error"):
            errors += 1
        m = re.search(r"game starts, (\d+) players", line)
        if m:
            g = {"players": int(m.group(1)), "deaths": [], "won": None, "armed": None, "picked": None}
            games.append(g)
            continue
        if not g:
            continue
        m = re.search(r"player (\d+) out at (-?\d+) s \(#\d+\), by (\d+) \((\w*), (\d+) u\)", line)
        if m:
            g["deaths"].append((int(m.group(2)), int(m.group(1)), int(m.group(3)), m.group(4)))
        m = re.search(r"fight starts, .*?(\d+) of (\d+) armed \((\d+) guns picked up", line)
        if m:
            g["armed"], g["picked"] = int(m.group(1)), int(m.group(3))
        m = re.search(r"won by .* after (\d+) s of fighting", line)
        if m:
            g["won"] = int(m.group(1))

# the recording
S = collections.defaultdict(list)
R, K, picks = [], [], 0
for line in open(csv, encoding="latin-1"):
    p = line.rstrip("\n").split(",")
    if p[0] == "S":
        S[int(p[2])].append((float(p[1]), float(p[4]), float(p[5]), float(p[6]) - 36, int(float(p[17]))))
    elif p[0] == "R" and len(p) > 2 and p[2] == "start":
        R.append(float(p[1]))
    elif p[0] == "K":
        K.append((float(p[1]), int(p[2]), int(p[3]), p[5] if len(p) > 5 else ""))
    elif p[0] == "E" and len(p) > 3 and p[3] == "pickup":
        picks += 1
for v in S.values():
    v.sort()


def at(b, t):
    rows = S.get(b)
    if not rows:
        return None
    lo, hi = 0, len(rows) - 1
    while lo < hi:
        mid = (lo + hi) // 2
        if rows[mid][0] < t:
            lo = mid + 1
        else:
            hi = mid
    r = rows[lo]
    return r if abs(r[0] - t) < 2 else None


start_at = collections.Counter()
for t0 in R:
    for b in S:
        r = at(b, t0 + 31)
        if r and r[4] > 0:
            start_at[near(r[1], r[2])] += 1
died_at = collections.Counter()
for (t, killer, victim, w) in K:
    r = at(victim, t - 0.2)
    if r and killer != victim and killer > 0:
        died_at[near(r[1], r[2])] += 1
how = collections.Counter()
for x in games:
    for (t, v, killer, w) in x["deaths"]:
        if w == "world":
            how["the zone" if killer > 32 else "a fall or the water"] += 1
        else:
            how["shot"] += 1
SHIP = (-2816, -2368, -128, -1792)
tot = collections.Counter()
for b, rows in S.items():
    for (t, x, y, z, hp) in rows:
        if hp <= 0:
            continue
        tot["all"] += 1
        if z < -250:
            tot["below"] += 1
        elif (z > ground(x, y) + 100) if layers else z > 250:
            tot["high"] += 1
        if mapname == "br_port" and SHIP[0] <= x <= SHIP[2] and SHIP[1] <= y <= SHIP[3]:
            tot["ship"] += 1
        if mapname == "br_port" and any(abs(x - cx) < 450 for cx in (-2240, -1280)) and -2700 <= y <= -1200 and z > 250:
            tot["cranes"] += 1
fps = []
con = os.path.join(folder, "sim.log")
if os.path.exists(con):
    lines = open(con, encoding="latin-1").read().splitlines()
    for k, line in enumerate(lines):
        if line.startswith("CPU   In") and k + 1 < len(lines):
            t = lines[k + 1].split()
            if len(t) >= 6:
                try:
                    if int(t[4]) > 0:
                        fps.append(float(t[5]))
                except ValueError:
                    pass

done = [x for x in games if x["won"] is not None]
L = [x["won"] for x in done]
first = [min(t for (t, v, kl, w) in x["deaths"] if t > 0) for x in done if any(t > 0 for (t, v, kl, w) in x["deaths"])]
print("%s %s: %d games complete of %d" % (mapname, os.path.basename(folder.rstrip("/")), len(done), len(games)))
if L:
    print("  fighting: mean %.0f s, median %.0f s, spread %d-%d s (+29 s loot-up: mean %.1f min)" %
          (statistics.mean(L), statistics.median(L), min(L), max(L), (statistics.mean(L) + 29) / 60))
if first:
    print("  first kill: median %.0f s after the fight starts" % statistics.median(first))
arm = [x["armed"] for x in done if x["armed"] is not None]
pk = [x["picked"] for x in done if x["picked"] is not None]
if arm:
    print("  armed at the fight start: mean %.1f; guns picked up in the loot-up: mean %.1f; pickups recorded in all: %d" %
          (statistics.mean(arm), statistics.mean(pk), picks))
n = sum(start_at.values()) or 1
print("  where they were at the fight start (%d places of %d): %s" % (len(start_at), len(pois),
      ", ".join("%s %d%%" % (k_, round(100 * v / n)) for k_, v in start_at.most_common(12))))
n = sum(died_at.values()) or 1
print("  where they were shot (%d places): %s" % (len(died_at), ", ".join("%s %d%%" % (k_, round(100 * v / n)) for k_, v in died_at.most_common(10))))
print("  how they went out: %s" % dict(how))
a = tot["all"] or 1
print("  bot time below ground %.1f%%, high (100+ over the ground) %.1f%%%s" % (100 * tot["below"] / a, 100 * tot["high"] / a,
      (", on the ship %.1f%%, on the cranes %.1f%%" % (100 * tot["ship"] / a, 100 * tot["cranes"] / a)) if mapname == "br_port" else ""))
if fps:
    fps.sort()
    print("  server frame rate (stats every minute, players in): median %.0f, lowest tenth %.0f, lowest %.0f (sys_ticrate 100)" %
          (statistics.median(fps), fps[len(fps) // 10], fps[0]))
print("  AMXX run-time errors: %d" % errors)
