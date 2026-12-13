#!/usr/bin/env python3
"""mapsize.py: how big a BR map plays, from the compiled .bsp and its .nav (the same numbers for any map, so br_port
and br_valley compare one to one).

    python3 mapsize.py <map.bsp> <map.nav> <map>.layers.json [--json out.json]

- dry ground and water: a column every 64 units over the play square (-3584..3584), the first thing under z 1100 that
  isn't air (hull 0's contents): solid is dry ground (roofs count as the ground's footprint), water is water;
- walkable area from the nav, by layer: in the water (the area's middle 20 over its floor is water), below (under the
  BR plugin's -250 line), high (more than 100 over the ground beside it, from layers.json's grid), the surface;
- points of interest (the table below, per map): run time between them over the nav (Dijkstra between the areas'
  middles, at 250 u/s: running with a knife or a pistol), each one's nearest neighbour, the mean of all pairs, the
  longest; loot (ls_loot_container, ls_weapon_spawner) within 768 of each POI, between POIs, and how far a random dry
  surface spot is from the nearest crate or gun;
- what the renderer may draw: for 400 spots on the nav (eye 64), the world faces in the leaves the PVS lets it see
  (r_speeds' wpoly before frustum culling: an upper bound, the same for both maps).
"""
import heapq
import json
import math
import random
import re
import struct
import sys

RUN = 250.0
PLAY = 3584

POIS = {
    "br_port": [
        ("container yard", -3100, -1300, 0), ("crane A / west quay", -2240, -1500, 0), ("cargo ship (deck)", -1500, -2050, 96),
        ("crane B / main quay", -1280, -1500, 0), ("west warehouses", -900, -980, 0), ("canal / skybridge", -128, -650, 0),
        ("east warehouses", 600, -980, 0), ("fishing harbor", 1800, -1000, 0), ("breakwater beacon", 1700, -2880, 0),
        ("headland / lighthouse", 2900, 300, 256), ("rail yard", -2500, 250, 48), ("signal box", -1700, 0, 48),
        ("market square", -400, 300, 48), ("customs house", 800, 250, 48), ("inn / east lower town", 1300, 600, 48),
        ("first terrace", -900, 1500, 128), ("west terrace house", -2500, 1400, 128), ("second terrace", -200, 2176, 192),
        ("church / bell tower", -500, 2750, 240), ("fort ruins", -2816, 2800, 304), ("quarry path", 2300, 2900, 224),
    ],
    "br_valley": [
        ("town", -700, 400, 64), ("factory", -2600, -2400, 0), ("gas station", -900, -2400, 0), ("farm", -2600, 2560, 32),
        ("radio hill", -256, 2816, 448), ("docks", 128, -1150, 0), ("pumping station", 1900, 0, 0), ("ridge trail hut", 2150, -1550, 200),
        ("quarry", 2816, 0, -128), ("bunker", 2816, -2816, 64), ("lumber camp", 2816, 2560, 128), ("old fort", -3072, -896, 352),
        ("lookout", 2304, 1280, 320), ("cabin W", -2816, 1024, 0), ("cabin SW", -1792, -1280, 0), ("cabin E", 2176, -1024, 0),
        ("cabin NE", 1792, 3200, 0), ("cabin N", -1280, 1792, 0),
    ],
}


# (pass 2) the new places on br_port: MAPSIZE_POIS=br_port_v2
POIS["br_port_v2"] = POIS["br_port"] + [
    ("fuel depot", 2992, -2112, 0), ("depot office", 3070, -860, 0), ("harbor fort", -1800, -2900, 0), ("west mole", -3200, -2300, 0),
    ("cemetery", -1664, 2820, 352), ("villa", 2752, 1500, 304), ("water tower", -2900, 1800, None),
]


class Bsp:
    def __init__(self, path):
        d = open(path, "rb").read()
        lump = lambda i: struct.unpack_from("<ii", d, 4 + i * 8)
        o, l = lump(1)
        self.planes = [struct.unpack_from("<4fi", d, o + i * 20) for i in range(l // 20)]
        o, l = lump(5)
        self.nodes = [struct.unpack_from("<i2h", d, o + i * 24) for i in range(l // 24)]
        o, l = lump(10)
        self.leafs = [struct.unpack_from("<2i6h2H", d, o + i * 28) for i in range(l // 28)]
        o, l = lump(11)
        self.marks = struct.unpack_from("<%dH" % (l // 2), d, o)
        o, l = lump(14)
        self.models = [(struct.unpack_from("<6f", d, o + i * 64), struct.unpack_from("<4i3i", d, o + i * 64 + 36)) for i in range(l // 64)]
        o, l = lump(4)
        self.vis = d[o:o + l]
        o, l = lump(0)
        self.ents = [dict(re.findall(r'"([^"]+)" "([^"]*)"', e)) for e in re.findall(r"\{[^{}]*\}", d[o:o + l].decode("latin-1"))]
        self.head = self.models[0][1][0]
        self.visleafs = self.models[0][1][4]
        self.nworldfaces = self.models[0][1][6]

    def leaf(self, p):
        n = self.head
        while n >= 0:
            pl, c0, c1 = self.nodes[n]
            P = self.planes[pl]
            n = c0 if P[0] * p[0] + P[1] * p[1] + P[2] * p[2] - P[3] >= 0 else c1
        return -n - 1

    def contents(self, p):
        return self.leafs[self.leaf(p)][0]

    def pvs(self, li):
        """the leaves (1-based leaf numbers) leaf li sees"""
        ofs = self.leafs[li][1]
        out = []
        if ofs < 0:
            return list(range(1, self.visleafs + 1))
        k, leafnum = ofs, 1
        while leafnum <= self.visleafs:
            b = self.vis[k]
            if b == 0:
                leafnum += 8 * self.vis[k + 1]
                k += 2
                continue
            for bit in range(8):
                if b & (1 << bit):
                    out.append(leafnum + bit)
            leafnum += 8
            k += 1
        return out


def read_nav(path):
    d = open(path, "rb").read()
    o = 0
    magic, ver = struct.unpack_from("<II", d, o)
    o += 8
    assert magic == 0xFEEDFACE, "not a nav"
    if ver >= 4:
        o += 4
    places = []
    if ver >= 5:
        (n,) = struct.unpack_from("<H", d, o)
        o += 2
        for _ in range(n):
            (ln,) = struct.unpack_from("<H", d, o)
            o += 2
            places.append(d[o:o + ln].rstrip(b"\0").decode("latin-1"))
            o += ln
    (count,) = struct.unpack_from("<I", d, o)
    o += 4
    areas = {}
    for _ in range(count):
        aid, _flags = struct.unpack_from("<IB", d, o)
        o += 5
        x0, y0, znw, x1, y1, zse = struct.unpack_from("<6f", d, o)
        o += 24
        zne, zsw = struct.unpack_from("<2f", d, o)
        o += 8
        conns = []
        for _dir in range(4):
            (c,) = struct.unpack_from("<I", d, o)
            o += 4
            conns += list(struct.unpack_from("<%dI" % c, d, o))
            o += 4 * c
        (hs,) = struct.unpack_from("<B", d, o)
        o += 1 + hs * 17
        (ap,) = struct.unpack_from("<B", d, o)
        o += 1 + ap * 14
        (en,) = struct.unpack_from("<I", d, o)
        o += 4
        for _e in range(en):
            o += 10
            (sc,) = struct.unpack_from("<B", d, o)
            o += 1 + sc * 5
        o += 2
        z = (znw + zse + zne + zsw) / 4
        areas[aid] = {"x0": min(x0, x1), "y0": min(y0, y1), "x1": max(x0, x1), "y1": max(y0, y1), "z": z,
                      "cx": (x0 + x1) / 2, "cy": (y0 + y1) / 2, "to": conns}
    return areas


def main():
    a = sys.argv[1:]
    out_json = None
    if "--json" in a:
        k = a.index("--json")
        out_json = a[k + 1]
        del a[k:k + 2]
    bsp_path, nav_path, layers_path = a[:3]
    name = re.sub(r"\.bsp$", "", bsp_path.split("/")[-1])
    B = Bsp(bsp_path)
    L = json.load(open(layers_path))
    G = L["grid"]
    gnd, gx0, gy0, gs = G["ground"], G["x0"], G["y0"], G["step"]

    def ground(x, y):
        r = min(max(int(round((y - gy0) / gs)), 0), len(gnd) - 1)
        c = min(max(int(round((x - gx0) / gs)), 0), len(gnd[0]) - 1)
        return gnd[r][c]

    R = {"map": name}
    # 1. dry ground and water
    land = water = other = 0
    step = 64
    for gy in range(-PLAY + 32, PLAY, step):
        for gx in range(-PLAY + 32, PLAY, step):
            z = 1100
            c = -1
            while z > -800:
                c = B.contents((gx, gy, z))
                if c != -1:
                    break
                z -= 16
            if c == -3:
                water += 1
            elif c == -2:
                land += 1
            else:
                other += 1
    cell = step * step / 1e6
    R["square_Msq"] = round((2 * PLAY) ** 2 / 1e6, 1)
    R["dry_Msq"] = round(land * cell, 1)
    R["water_Msq"] = round(water * cell, 1)
    R["water_share"] = round(water / max(1, land + water + other), 3)
    # 2. walkable by layer
    A = read_nav(nav_path)
    lay = {"water": 0.0, "below": 0.0, "surface": 0.0, "high": 0.0}
    kind = {}
    for i, ar in A.items():
        s = (ar["x1"] - ar["x0"]) * (ar["y1"] - ar["y0"])
        if B.contents((ar["cx"], ar["cy"], ar["z"] + 20)) == -3:
            k = "water"
        elif ar["z"] < -250:
            k = "below"
        elif ar["z"] > ground(ar["cx"], ar["cy"]) + 100:
            k = "high"
        else:
            k = "surface"
        kind[i] = k
        lay[k] += s
    R["nav_areas"] = len(A)
    R["walkable_Msq"] = {k: round(v / 1e6, 1) for k, v in lay.items()}
    R["walkable_dry_Msq"] = round((lay["below"] + lay["surface"] + lay["high"]) / 1e6, 1)

    # 3. POIs: run times over the nav
    def nearest_area(x, y, z):
        best, bd = None, 1e18
        for i, ar in A.items():
            if kind[i] == "water":
                continue
            dx = max(ar["x0"] - x, 0, x - ar["x1"])
            dy = max(ar["y0"] - y, 0, y - ar["y1"])
            dd = dx * dx + dy * dy + (3 * (ar["z"] - z)) ** 2
            if dd < bd:
                best, bd = i, dd
        return best

    def dijkstra(src):
        dist = {src: 0.0}
        q = [(0.0, src)]
        while q:
            dd, u = heapq.heappop(q)
            if dd > dist.get(u, 1e18):
                continue
            au = A[u]
            for v in au["to"]:
                av = A.get(v)
                if av is None:
                    continue
                w = math.sqrt((au["cx"] - av["cx"]) ** 2 + (au["cy"] - av["cy"]) ** 2 + (au["z"] - av["z"]) ** 2)
                nd = dd + w
                if nd < dist.get(v, 1e18):
                    dist[v] = nd
                    heapq.heappush(q, (nd, v))
        return dist

    import os
    pois = POIS.get(os.environ.get("MAPSIZE_POIS", name), [])
    if pois:
        idx = [nearest_area(x, y, z if z is not None else ground(x, y)) for (_n, x, y, z) in pois]
        T = []
        for i, s in enumerate(idx):
            dist = dijkstra(s)
            T.append([dist.get(t, float("inf")) / RUN for t in idx])
        n = len(pois)
        pairs = [T[i][j] for i in range(n) for j in range(n) if i < j and math.isfinite(T[i][j])]
        nn = []
        for i in range(n):
            o = [T[i][j] for j in range(n) if j != i and math.isfinite(T[i][j])]
            nn.append(min(o) if o else float("inf"))
        R["pois"] = n
        R["poi_run_s"] = {"nearest_mean": round(sum(nn) / n, 1), "nearest_max": round(max(nn), 1),
                          "all_pairs_mean": round(sum(pairs) / len(pairs), 1), "longest": round(max(pairs), 1),
                          "unreached_pairs": n * (n - 1) // 2 - len(pairs)}
        R["poi_nearest"] = {pois[i][0]: round(nn[i], 1) for i in range(n)}
        # 4. loot
        loot = []
        for e in B.ents:
            if e.get("classname") in ("ls_loot_container", "ls_weapon_spawner") and "origin" in e:
                x, y, z = map(float, e["origin"].split())
                loot.append((x, y, z, e["classname"]))
        at = {p[0]: 0 for p in pois}
        between = 0
        for (x, y, z, _c) in loot:
            d, pn = min((math.hypot(x - px, y - py), pn_) for (pn_, px, py, _pz) in pois)
            if d <= 768:
                at[pn] += 1
            else:
                between += 1
        R["loot"] = {"crates": sum(1 for l in loot if l[3] == "ls_loot_container"), "guns": sum(1 for l in loot if l[3] != "ls_loot_container"),
                     "at_pois": len(loot) - between, "between": between, "per_poi": at}
        rnd = random.Random(7)
        surf = [ar for i, ar in A.items() if kind[i] == "surface"]
        wts = [(ar["x1"] - ar["x0"]) * (ar["y1"] - ar["y0"]) for ar in surf]
        ds = []
        for ar in rnd.choices(surf, weights=wts, k=2000):
            x = rnd.uniform(ar["x0"], ar["x1"])
            y = rnd.uniform(ar["y0"], ar["y1"])
            ds.append(min(math.hypot(x - lx, y - ly) for (lx, ly, _lz, _c) in loot))
        ds.sort()
        R["loot"]["nearest_from_random_spot"] = {"median": round(ds[len(ds) // 2]), "p90": round(ds[int(len(ds) * 0.9)])}
    # 5. what the renderer may draw (PVS faces at 400 nav spots)
    leaf_bits = {}

    def bits(li):
        b = leaf_bits.get(li)
        if b is None:
            _c, _v, *_mm, fm, nm = B.leafs[li]
            b = 0
            for m in B.marks[fm:fm + nm]:
                b |= 1 << m
            leaf_bits[li] = b
        return b

    rnd = random.Random(11)
    cand = [ar for i, ar in A.items() if kind[i] != "water"]
    counts = []
    for ar in rnd.sample(cand, min(400, len(cand))):
        li = B.leaf((ar["cx"], ar["cy"], ar["z"] + 64))
        if li == 0 or B.leafs[li][0] == -2:
            continue
        acc = bits(li)
        for v in B.pvs(li):
            acc |= bits(v)
        counts.append(bin(acc).count("1"))
    counts.sort()
    R["pvs_faces"] = {"world_faces": B.nworldfaces, "median": counts[len(counts) // 2], "p90": counts[int(len(counts) * 0.9)], "max": counts[-1]}
    print(json.dumps(R, indent=1))
    if out_json:
        json.dump(R, open(out_json, "w"), indent=1)


if __name__ == "__main__":
    main()
