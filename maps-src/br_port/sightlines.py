#!/usr/bin/env python3
"""sightlines.py: how open a BR map is. Points every 256 on the dry ground (from <map>.layers.json), an eye 64 over
the ground looking at a target 48 over it; the share of point pairs 1.5-3k apart (and over 3k) that see each other.
Every visible brush in the .map blocks sight (world, detail, props, foliage, illusionary pieces); tool brushes
(CLIP, NULL, SKIP, HINT, ORIGIN, triggers) and water don't. The same count as the reviewer's raylos.py for br_valley
(14.4 % / 5.2 % on v6).
Points are on the open ground (under the sky: a point under a roof is indoors and left out; SIGHT_ALL_POINTS=1 keeps
them). Calibration: this script gives br_valley v6 (its committed .map, river bed left out with SIGHT_MINZ=-100)
14.2 %, against the reviewer's 14.4 %. Other knobs, for finding what blocks: SIGHT_SKIP_CLASSES, SIGHT_SKIP_TEX
(comma lists), SIGHT_OFF (grid offset), SIGHT_MAP=1 (each point's share, 0-9, north up).

    python3 sightlines.py br_port.map br_port.layers.json [step]
"""
import json
import math
import re
import sys

TOOLS = ("CLIP", "NULL", "SKIP", "HINT", "ORIGIN", "AAATRIGGER", "SKY", "BEVEL")
import os
SKIP_CLASSES = [c for c in os.environ.get("SIGHT_SKIP_CLASSES", "").split(",") if c]
SKIP_TEX = set(t.upper() for t in os.environ.get("SIGHT_SKIP_TEX", "").split(",") if t)


def brushes(path):
    """(planes, bbox) per brush that blocks sight"""
    out = []
    ent_class = None
    depth = 0
    cur = None
    num = r"(-?[\d.e+-]+)"
    face_re = re.compile(r"\(\s*%s\s+%s\s+%s\s*\)\s*\(\s*%s\s+%s\s+%s\s*\)\s*\(\s*%s\s+%s\s+%s\s*\)\s*(\S+)" % ((num,) * 9))
    for line in open(path, encoding="latin-1"):
        s = line.strip()
        if s.startswith("//") or not s:
            continue
        if s == "{":
            depth += 1
            if depth == 1:
                ent_class = None
            elif depth == 2:
                cur = []
            continue
        if s == "}":
            if depth == 2 and cur is not None:
                skip_cls = ("func_ladder", "func_buyzone", "trigger_multiple", "trigger_once", "func_water") + tuple(SKIP_CLASSES)
                if ent_class not in skip_cls and not any(t.upper() in SKIP_TEX for (_, _, t) in cur) and \
                        any(not (t.upper().startswith(TOOLS) or t.startswith("!")) for (_, _, t) in cur) and \
                        not any(t.startswith("!") for (_, _, t) in cur):
                    planes = [(n, d) for (n, d, _t) in cur]
                    pts = []
                    out.append(planes)
                cur = None
            depth -= 1
            continue
        if depth == 1 and s.startswith('"classname"'):
            ent_class = s.split('"')[3]
            continue
        if depth == 2:
            m = face_re.match(s)
            if m:
                v = [float(x) for x in m.groups()[:9]]
                p0, p1, p2 = v[0:3], v[3:6], v[6:9]
                a = [p0[i] - p1[i] for i in range(3)]
                b = [p2[i] - p1[i] for i in range(3)]
                n = (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
                L = math.sqrt(n[0] ** 2 + n[1] ** 2 + n[2] ** 2) or 1.0
                n = (n[0] / L, n[1] / L, n[2] / L)
                cur.append((n, n[0] * p1[0] + n[1] * p1[1] + n[2] * p1[2], m.group(10)))
    return out


def bbox(planes):
    """the brush's corners (intersections of three planes inside all the others), as a box"""
    pts = []
    k = len(planes)
    for i in range(k):
        for j in range(i + 1, k):
            for l in range(j + 1, k):
                (a, da), (b, db), (c, dc) = planes[i], planes[j], planes[l]
                bc = (b[1] * c[2] - b[2] * c[1], b[2] * c[0] - b[0] * c[2], b[0] * c[1] - b[1] * c[0])
                det = a[0] * bc[0] + a[1] * bc[1] + a[2] * bc[2]
                if abs(det) < 1e-9:
                    continue
                ca = (c[1] * a[2] - c[2] * a[1], c[2] * a[0] - c[0] * a[2], c[0] * a[1] - c[1] * a[0])
                ab = (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
                p = tuple((da * bc[t] + db * ca[t] + dc * ab[t]) / det for t in range(3))
                if all(n[0] * p[0] + n[1] * p[1] + n[2] * p[2] - d <= 0.1 for (n, d) in planes):
                    pts.append(p)
    if not pts:
        return None
    return (min(p[0] for p in pts), min(p[1] for p in pts), min(p[2] for p in pts),
            max(p[0] for p in pts), max(p[1] for p in pts), max(p[2] for p in pts))


def main():
    mp, lp = sys.argv[1], sys.argv[2]
    step = int(sys.argv[3]) if len(sys.argv) > 3 else 256
    L = json.load(open(lp))
    G = L["grid"]
    gnd, gx0, gy0, gs = G["ground"], G["x0"], G["y0"], G["step"]
    dry = L.get("dry")
    B = []
    for planes in brushes(mp):
        bb = bbox(planes)
        if bb and (bb[3] - bb[0]) < 7000 and (bb[4] - bb[1]) < 7000:
            B.append((planes, bb))
    CELL = 256
    grid = {}
    for k, (planes, bb) in enumerate(B):
        for cx_ in range(int(bb[0] // CELL), int(bb[3] // CELL) + 1):
            for cy_ in range(int(bb[1] // CELL), int(bb[4] // CELL) + 1):
                grid.setdefault((cx_, cy_), []).append(k)

    def inside(p):
        for k in grid.get((int(p[0] // CELL), int(p[1] // CELL)), ()):
            planes, bb = B[k]
            if bb[0] <= p[0] <= bb[3] and bb[1] <= p[1] <= bb[4] and bb[2] <= p[2] <= bb[5] and \
                    all(n[0] * p[0] + n[1] * p[1] + n[2] * p[2] - d < 0 for (n, d) in planes):
                return True
        return False

    def blocked(a, b):
        dx, dy, dz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
        length = math.hypot(dx, dy)
        seen = set()
        nsteps = int(length // 128) + 2
        for s in range(nsteps + 1):
            t = s / nsteps
            x, y = a[0] + dx * t, a[1] + dy * t
            for ox in (-1, 0, 1):
                for oy in (-1, 0, 1):
                    for k in grid.get((int(x // CELL) + ox, int(y // CELL) + oy), ()):
                        if k in seen:
                            continue
                        seen.add(k)
                        planes, bb = B[k]
                        # (the segment against the box first)
                        t0, t1 = 0.0, 1.0
                        ok = True
                        for ax, d_ in ((0, dx), (1, dy), (2, dz)):
                            lo, hi = bb[ax], bb[ax + 3]
                            if abs(d_) < 1e-9:
                                if not (lo <= a[ax] <= hi):
                                    ok = False
                                    break
                            else:
                                u0, u1 = (lo - a[ax]) / d_, (hi - a[ax]) / d_
                                if u0 > u1:
                                    u0, u1 = u1, u0
                                t0, t1 = max(t0, u0), min(t1, u1)
                                if t0 > t1:
                                    ok = False
                                    break
                        if not ok:
                            continue
                        t0, t1 = 0.0, 1.0
                        for (n, d) in planes:
                            dn = n[0] * dx + n[1] * dy + n[2] * dz
                            d0 = n[0] * a[0] + n[1] * a[1] + n[2] * a[2] - d
                            if abs(dn) < 1e-12:
                                if d0 > 0:
                                    t0, t1 = 1.0, 0.0
                                    break
                                continue
                            u = -d0 / dn
                            if dn < 0:
                                t0 = max(t0, u)
                            else:
                                t1 = min(t1, u)
                            if t0 >= t1:
                                break
                        if t1 - t0 > 1e-4:
                            return True
        return False

    pts = []
    n_rows, n_cols = len(gnd), len(gnd[0])
    off = int(os.environ.get("SIGHT_OFF", step // 2))
    for y in range(-3584 + off, 3584, step):
        for x in range(-3584 + off, 3584, step):
            r, c = int(round((y - gy0) / gs)), int(round((x - gx0) / gs))
            if not (0 <= r < n_rows and 0 <= c < n_cols):
                continue
            if dry is not None and not dry[r][c]:
                continue
            z = gnd[r][c]
            if z < float(os.environ.get("SIGHT_MINZ", "-1e9")):
                continue
            if not os.environ.get("SIGHT_ALL_POINTS") and blocked((x, y, z + 64), (x + 0.5, y + 0.5, z + 1200)):
                continue                # (under a roof: indoors, not the open ground)
            if inside((x, y, z + 64)) or (not os.environ.get("SIGHT_EYE_ONLY") and (inside((x, y, z + 48)) or inside((x, y, z + 8)))):
                continue
            pts.append((x, y, z))
    near = far = vn = vf = 0
    per = {}
    for i in range(len(pts)):
        for j in range(i + 1, len(pts)):
            a, b = pts[i], pts[j]
            d = math.hypot(a[0] - b[0], a[1] - b[1])
            if d < 1500:
                continue
            vis = not blocked((a[0], a[1], a[2] + 64), (b[0], b[1], b[2] + 48))
            if d <= 3000:
                near += 1
                vn += vis
                for p in (a, b):
                    q = per.setdefault(p[:2], [0, 0])
                    q[0] += vis
                    q[1] += 1
            else:
                far += 1
                vf += vis
    if os.environ.get("SIGHT_MAP"):        # (each point's share of its 1.5-3k pairs it sees, 0-9, north up)
        for y in range(3584 - off, -3584, -step):
            print("".join(("%d" % min(9, int(10 * per[(x, y)][0] / per[(x, y)][1]))) if (x, y) in per else "." for x in range(-3584 + off, 3584, step)))
    print("%d brushes block sight, %d points every %d on dry ground" % (len(B), len(pts), step))
    print("sightlines: 1.5-3k apart %d of %d pairs see each other (%.1f %%); over 3k %d of %d (%.1f %%)"
          % (vn, near, 100.0 * vn / max(1, near), vf, far, 100.0 * vf / max(1, far)))


if __name__ == "__main__":
    main()
