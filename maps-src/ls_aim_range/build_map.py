#!/usr/bin/env python3
"""ls_aim_range: Loner-Strike's aim training map for Practice (CS 1.6 and Condition Zero).

Writes ls_aim_range.map (Valve 220, what our map editor reads and writes), ls_aim_range.layers.json
(the markers, props, buttons and the nav's extra seeds) and preview.png (top-down) next to this file.
    python3 build_map.py
Open the .map in Tools > Map editor (Import) to edit it by hand, or change the tables here and
run it again. GoldSrc units, x east, y north, z up. Then compile (map editor Compile tab, Normal;
no leak, no warnings) and make the bots' nav with br_valley's generator, seeding the crate tops
bots stand on (nobody walks up there):
    python3 ../br_valley/navgen.py <maps>/ls_aim_range.bsp <maps>/ls_aim_range.nav <layers.json nav_seeds as x,y,z ...>

The idea in one look (north up):
  the box          a 512 x 512 platform (16 up) in the middle of a walled arena, a control kiosk
                   in its middle (weapons by class, bot controls), a range console on each rail
  the rings        bots on all four sides at 250 / 400 / 650 / 900 / 1300 from the box's edge;
                   five walls per side (func_wall_toggle prac_wall_<side>_<n>) set each side's range
  the long lane    south, through the arena: rows at 1000 / 1500 / 2000 / 3000 / 4000 (scout, AWP)
  north            the wallbang hall (west) and the moving-target lane (east)
  west             the target wall with four tiered platforms at 320 / 576 / 832 / 1088
  east             the peek yard (sliding doors, corner walls, crates) and the bots' pen (spawns)
Distances follow how 1.6 guns shoot (practice-plan/WEAPONS-1.6.md). Textures only from
cs_dust.wad, cstrike.wad and halflife.wad; wallbang panels use textures cstrike's materials.txt lists.
Every sign is our own brush lettering (a 3x5 pixel font below).
"""
import json
import math
import os

WADS = ["cs_dust.wad", "cstrike.wad", "halflife.wad"]
WORLD = (-4032, -4032, 4032, 4032)   # inner bounds x0 y0 x1 y1 (the sky box sits outside)
SKY_Z = 1024
FLOOR_Z = -32                        # floor slabs run FLOOR_Z..0
FILL_H = 384                         # the solid ground between areas (its top is never walked)

# the box
CY = 320                             # the box's middle is (0, CY)
BOX = 256                            # half size (512 x 512)
BOX_Z = 16                           # platform top (one step up)
KIOSK = 96                           # control kiosk half size (192 x 192)
KIOSK_TOP = 152

# rings: distance from the box's edge on that side (1.6 ranges: pistols 250/400, rifles 650/900,
# first-bullet rifle and scout 1300). D = from the box's middle; walls sit 72 in front of each ring.
RINGS = [250, 400, 650, 900, 1300]
RING_D = [BOX + r for r in RINGS]            # 506 656 906 1156 1556
WALL_D = [d - 72 for d in RING_D]            # 434 584 834 1084 1484
WALL_T = 16
WALL_H = 176
RING_N = [4, 5, 5, 6, 6]                     # bots per ring per side
ARENA = 1700                                 # arena half size round the box

# long lane (south): rows measured from the box's south edge
LONG = [1000, 1500, 2000, 3000, 4000]
LANE_HW = 320
SOUTH_EDGE = CY - BOX                         # y of the box's south edge (64)

# areas: (name, x0, y0, x1, y1, floor texture). Everything else is solid ground FILL_H high.
AR_Y0, AR_Y1 = CY - ARENA, CY + ARENA         # -1380 .. 2020
OPEN = [
    ("arena", -ARENA, AR_Y0, ARENA, AR_Y1, "OUT_PAVE1"),
    ("long_lane", -LANE_HW, -4000, LANE_HW, AR_Y0, "CSTRIKE_FT4APHT"),
    ("wallbang", -3968, 2148, -256, 3200, "OUT_PAVE2"),
    ("moving", 256, 2148, 3968, 3968, "OUT_PAVE2"),
    ("targetwall", -3936, CY - 720, -1828, CY + 720, "OUT_PAVE2"),
    ("peek", 1828, -400, 3968, 1500, "-0SAND"),
    ("pen", 1828, -1500, 3968, -560, "OUT_PAVE2"),
    # doorways from the arena (128 wide, open to the sky)
    ("door_tw", -1828, CY - 64, -ARENA, CY + 64, "OUT_PAVE1"),
    ("door_peek", ARENA, CY - 64, 1828, CY + 64, "OUT_PAVE1"),
    ("door_pen", ARENA, -964, 1828, -836, "OUT_PAVE1"),
    ("door_wb", -1264, AR_Y1, -1136, 2148, "OUT_PAVE1"),
    ("door_ml", 1136, AR_Y1, 1264, 2148, "OUT_PAVE1"),
]
FILL_SIDE, FILL_TOP = "CSTRIKE_WR4CCPN", "CSTRIKE_WR4CCPN"

# ---------------------------------------------------------------------------------------
# brushes (Valve 220)


def tex_axes(n):
    ax = max(range(3), key=lambda i: abs(n[i]))
    if ax == 2:
        return (1, 0, 0), (0, -1, 0)
    if ax == 0:
        return (0, 1, 0), (0, 0, -1)
    return (1, 0, 0), (0, 0, -1)


# for an outward normal n: two tangents a, b with a x b = n (Quake's plane from 3 points)
TANG = {
    (1, 0, 0): ((0, 1, 0), (0, 0, 1)), (-1, 0, 0): ((0, 0, 1), (0, 1, 0)),
    (0, 1, 0): ((0, 0, 1), (1, 0, 0)), (0, -1, 0): ((1, 0, 0), (0, 0, 1)),
    (0, 0, 1): ((1, 0, 0), (0, 1, 0)), (0, 0, -1): ((0, 1, 0), (1, 0, 0)),
}
X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
NX, NY, NZ = (-1, 0, 0), (0, -1, 0), (0, 0, -1)


def fmt(v):
    v = round(v, 3)
    return ("%d" % v) if float(v).is_integer() else ("%.3f" % v)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def neg(a):
    return tuple(-x for x in a)


class Face:
    def __init__(self, p0, p1, p2, tex, n, scale=1.0, shift=(0, 0), sv=None):
        self.p = (p0, p1, p2)
        self.tex, self.n = tex, n
        self.su, self.sv = scale, sv if sv is not None else scale
        self.shift = shift

    def text(self):
        u, v = tex_axes(self.n)
        pts = " ".join("( %s %s %s )" % tuple(fmt(c) for c in p) for p in self.p)
        return "%s %s [ %d %d %d %s ] [ %d %d %d %s ] 0 %s %s" % (pts, self.tex, *u, fmt(self.shift[0]), *v, fmt(self.shift[1]),
                                                               fmt(self.su), fmt(self.sv))


class Brush:
    def __init__(self, faces, tag=""):
        self.faces = faces
        self.tag = tag

    def text(self):
        return "\n".join(["{"] + [f.text() for f in self.faces] + ["}"])


TEX_SIZE = {"+0BUTTON1": (32, 32), "+0BUTTON2": (32, 32), "+0BUTTON3": (32, 32), "RED": (16, 16)}


def box(x0, y0, z0, x1, y1, z1, side, top=None, bottom=None, scale=1, hidden=(), fit=(), only=None, tag=""):
    """an axis-aligned box: side / top / bottom textures; faces whose normal is in `hidden` (or not in
    `only`) get NULL (faces against other brushes: nothing drawn there, nothing to flicker); faces in
    `fit` get their texture stretched to exactly cover them (buttons)"""
    assert x1 > x0 and y1 > y0 and z1 > z0, (x0, y0, z0, x1, y1, z1)
    top = top or side
    bottom = bottom or top
    faces = []
    for n, (a, b) in TANG.items():
        p1 = (x1 if n[0] > 0 else x0, y1 if n[1] > 0 else y0, z1 if n[2] > 0 else z0)
        p0 = tuple(p1[i] + 64 * a[i] for i in range(3))
        p2 = tuple(p1[i] + 64 * b[i] for i in range(3))
        t = top if n == Z else bottom if n == NZ else side
        if n in hidden or (only is not None and n not in only):
            t = "NULL"
        f = Face(p0, p1, p2, t, n, scale)
        if n in fit and t in TEX_SIZE:
            ua, va = tex_axes(n)
            corners = [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]
            on = [c for c in corners if dot(c, n) == max(dot(k, n) for k in corners)]
            us = [dot(c, ua) for c in on]
            vs = [dot(c, va) for c in on]
            tw, th = TEX_SIZE[t]
            su, sv = (max(us) - min(us)) / tw, (max(vs) - min(vs)) / th
            f = Face(p0, p1, p2, t, n, su, (-min(us) / su, -min(vs) / sv), sv)
        faces.append(f)
    br = Brush(faces, tag)
    br.bb = (x0, y0, z0, x1, y1, z1)
    return br


def plane_face(pts, n_out, tex, scale=1):
    """a face through three points, ordered so the plane's normal points out of the brush"""
    p0, p1, p2 = pts
    c = cross(tuple(p0[i] - p1[i] for i in range(3)), tuple(p2[i] - p1[i] for i in range(3)))
    if dot(c, n_out) < 0:
        p0, p2 = p2, p0
    return Face(p0, p1, p2, tex, n_out, scale)


def mound(cx, cy, base, topw, h, side, top):
    """a low frustum: a base x base square on the floor, topw x topw on top, h high (walkable slopes)"""
    b, t = base / 2, topw / 2
    x0, x1, y0, y1 = cx - b, cx + b, cy - b, cy + b
    tx0, tx1, ty0, ty1 = cx - t, cx + t, cy - t, cy + t
    faces = []
    a, bb = TANG[Z]
    p1 = (tx0, ty0, h)
    faces.append(Face(tuple(p1[i] + 64 * a[i] for i in range(3)), p1, tuple(p1[i] + 64 * bb[i] for i in range(3)), top, Z))
    a, bb = TANG[NZ]
    p1 = (x0, y0, 0)
    faces.append(Face(tuple(p1[i] + 64 * a[i] for i in range(3)), p1, tuple(p1[i] + 64 * bb[i] for i in range(3)), "NULL", NZ))
    faces.append(plane_face(((x0, y0, 0), (x1, y0, 0), (tx0, ty0, h)), (0, -1, 1), side))
    faces.append(plane_face(((x0, y1, 0), (x1, y1, 0), (tx0, ty1, h)), (0, 1, 1), side))
    faces.append(plane_face(((x0, y0, 0), (x0, y1, 0), (tx0, ty0, h)), (-1, 0, 1), side))
    faces.append(plane_face(((x1, y0, 0), (x1, y1, 0), (tx1, ty0, h)), (1, 0, 1), side))
    br = Brush(faces, "mound")
    br.bb = (x0, y0, 0, x1, y1, h)
    return br


class Ent:
    def __init__(self, classname, **keys):
        self.keys = {"classname": classname}
        self.keys.update({k: str(v) for k, v in keys.items()})
        self.brushes = []

    def text(self, i):
        out = ["// entity %d" % i, "{"]
        out += ['"%s" "%s"' % kv for kv in self.keys.items()]
        for bi, b in enumerate(self.brushes):
            out.append("// brush %d" % bi)
            out.append(b.text())
        out.append("}")
        return "\n".join(out)


world = Ent("worldspawn", mapversion=220, wad=";".join(WADS), skyname="desert",
            message="Aim Range (Practice)", MaxRange=9000, ls_modes="practice")
ents = [world]
detail = Ent("func_detail", zhlt_detaillevel=1)   # props, kiosk, platforms: no VIS cuts
ents.append(detail)
# lettering: one func_illusionary per area (never solid, bullets pass); areas kept small (VIS: a brush
# entity over more than 48 leaves gets the engine's coarse visibility check)
signs = {}


def W(b):
    world.brushes.append(b)


def D(b):
    detail.brushes.append(b)


def S(area, b):
    if area not in signs:
        signs[area] = Ent("func_illusionary", targetname="prac_sign_" + area)
        ents.append(signs[area])
    signs[area].brushes.append(b)


def point(classname, x, y, z, **keys):
    e = Ent(classname, origin="%s %s %s" % (fmt(x), fmt(y), fmt(z)), **keys)
    ents.append(e)
    return e


def brush_ent(classname, brushes, **keys):
    e = Ent(classname, **keys)
    e.brushes += brushes
    ents.append(e)
    return e


# ---------------------------------------------------------------------------------------
# our lettering: a 3x5 pixel font (M, N, W wider), each glyph covered by as few rectangles as it takes
FONT = {
    "A": ".#.|#.#|###|#.#|#.#", "B": "##.|#.#|##.|#.#|##.", "C": ".##|#..|#..|#..|.##", "D": "##.|#.#|#.#|#.#|##.",
    "E": "###|#..|##.|#..|###", "F": "###|#..|##.|#..|#..", "G": ".##|#..|#.#|#.#|.##", "H": "#.#|#.#|###|#.#|#.#",
    "I": "###|.#.|.#.|.#.|###", "J": "..#|..#|..#|#.#|.#.", "K": "#.#|#.#|##.|#.#|#.#", "L": "#..|#..|#..|#..|###",
    "M": "#...#|##.##|#.#.#|#...#|#...#", "N": "#..#|##.#|#.##|#..#|#..#", "O": "###|#.#|#.#|#.#|###",
    "P": "##.|#.#|##.|#..|#..", "Q": "###|#.#|#.#|###|..#", "R": "##.|#.#|##.|#.#|#.#", "S": ".##|#..|.#.|..#|##.",
    "T": "###|.#.|.#.|.#.|.#.", "U": "#.#|#.#|#.#|#.#|###", "V": "#.#|#.#|#.#|#.#|.#.",
    "W": "#...#|#...#|#.#.#|##.##|#...#", "X": "#.#|#.#|.#.|#.#|#.#", "Y": "#.#|#.#|.#.|.#.|.#.", "Z": "###|..#|.#.|#..|###",
    "0": ".#.|#.#|#.#|#.#|.#.", "1": ".#.|##.|.#.|.#.|###", "2": "##.|..#|.#.|#..|###", "3": "##.|..#|.#.|..#|##.",
    "4": "#.#|#.#|###|..#|..#", "5": "###|#..|##.|..#|##.", "6": ".##|#..|###|#.#|###", "7": "###|..#|.#.|.#.|.#.",
    "8": "###|#.#|###|#.#|###", "9": "###|#.#|###|..#|##.", "+": "...|.#.|###|.#.|...", "-": "...|...|###|...|...",
    " ": "..|..|..|..|..",
}


def glyph_rects(ch):
    rows = FONT[ch].split("|")
    runs = []
    for r, row in enumerate(rows):
        c = 0
        while c < len(row):
            if row[c] == "#":
                s = c
                while c < len(row) and row[c] == "#":
                    c += 1
                runs.append([r, r, s, c])
            else:
                c += 1
    # merge runs straight below each other into taller rectangles
    out = []
    for run in runs:
        for o in out:
            if o[1] == run[0] - 1 and o[2] == run[2] and o[3] == run[3]:
                o[1] = run[0]
                break
        else:
            out.append(list(run))
    return out, len(rows[0])


def text_width(text):
    return sum(len(FONT[c].split("|")[0]) for c in text) + max(0, len(text) - 1)


def lettering(area, text, center, n, up, px, tex="WHITE", depth=1):
    """brush letters on a surface: center = the middle of the text ON the surface, n = the surface's
    outward normal, up = the text's up; letters stand `depth` proud, only their front face drawn"""
    right = cross(up, n)
    w = text_width(text) * px
    h = 5 * px
    cx = -w / 2
    for ch in text:
        rects, gw = glyph_rects(ch)
        for r0, r1, c0, c1 in rects:
            a0, a1 = cx + c0 * px, cx + c1 * px            # along right
            b0, b1 = h / 2 - (r1 + 1) * px, h / 2 - r0 * px  # along up
            pts = []
            for a in (a0, a1):
                for b in (b0, b1):
                    for d in (0, depth):
                        pts.append(tuple(center[i] + right[i] * a + up[i] * b + n[i] * d for i in range(3)))
            lo = [min(p[i] for p in pts) for i in range(3)]
            hi = [max(p[i] for p in pts) for i in range(3)]
            S(area, box(*lo, *hi, tex, only=(n,)))
        cx += (gw + 1) * px
    return w


# ---------------------------------------------------------------------------------------
# buttons and panels: func_button named prac_btn_<action> (gm_practice hooks their Use)
BUTTON_SOUND = 9
buttons = []


def btn(action, lo, hi, n, tex):
    """a func_button brush (lo..hi), pressed in along -n; only its front face drawn. action "@<name>"
    fires that map entity itself (target=<name>, the engine's own Use) instead of a gm_practice action"""
    angle = {X: 180, NX: 0, Y: 270, NY: 90, Z: -2, NZ: -1}[n]
    name = {"target": action[1:]} if action.startswith("@") else {"targetname": "prac_btn_" + action}
    e = brush_ent("func_button", [box(*lo, *hi, "BLACK", only=(n,) + tuple(m for m in (X, NX, Y, NY, Z, NZ) if m not in (n, neg(n))),
                                      fit=(n,))], angle=angle, speed=80, lip=2, wait=0.6, sounds=BUTTON_SOUND, **name)
    # the front face gets the button art, its edges stay plain
    for f in e.brushes[0].faces:
        if f.n == n:
            f.tex = tex
            ua, va = tex_axes(n)
            corners = [(x, y, z) for x in (lo[0], hi[0]) for y in (lo[1], hi[1]) for z in (lo[2], hi[2])]
            on = [c for c in corners if dot(c, n) == max(dot(k, n) for k in corners)]
            us, vs = [dot(c, ua) for c in on], [dot(c, va) for c in on]
            tw, th = TEX_SIZE[tex]
            f.su, f.sv = (max(us) - min(us)) / tw, (max(vs) - min(vs)) / th
            f.shift = (-min(us) / f.su, -min(vs) / f.sv)
    buttons.append(action)
    return e


def at(c, right, up, n, a, b, d=0):
    return tuple(c[i] + right[i] * a + up[i] * b + n[i] * d for i in range(3))


def slab(c, right, up, n, a0, a1, b0, b1, d0, d1):
    pts = [at(c, right, up, n, a, b, d) for a in (a0, a1) for b in (b0, b1) for d in (d0, d1)]
    return [min(p[i] for p in pts) for i in range(3)], [max(p[i] for p in pts) for i in range(3)]


def panel(area, c, n, up, rows, pitch=30, bw=22, label_px=2, head_px=2, board_w=None, tex="+0BUTTON2", board=True,
          row_gap=56, head_tex="YELLOW"):
    """a control panel on a surface (c = its middle ON the surface, n = outward normal, up = text up).
    rows: top to bottom, each a list of (header, [(label, action, texture or None), ...]); buttons in a row
    sit `pitch` apart, each with its label above it and the group's header over its labels."""
    right = cross(up, n)
    nb = 2 if board else 0
    height = row_gap * len(rows)
    total = max(sum(len(g[1]) for g in row) for row in rows)
    bwid = board_w or total * pitch + 12
    if board:
        lo, hi = slab(c, right, up, n, -bwid / 2, bwid / 2, -height / 2, height / 2, 0, nb)
        D(box(*lo, *hi, "BLACK", hidden=(neg(n),)))
    for ri, row in enumerate(rows):
        top = height / 2 - ri * row_gap               # this row's band runs top-row_gap .. top
        n_in_row = sum(len(g[1]) for g in row)
        k = 0
        for header, items in row:
            first = k
            for label, action, t in items:
                a = (k - (n_in_row - 1) / 2) * pitch
                bz = top - row_gap + 4 + bw / 2       # button middle
                lo, hi = slab(c, right, up, n, a - bw / 2, a + bw / 2, bz - bw / 2, bz + bw / 2, nb, nb + 3)
                btn(action, lo, hi, n, t or tex)
                if label:
                    lettering(area, label, at(c, right, up, n, a, bz + bw / 2 + 3 + 5 * label_px / 2, nb), n, up, label_px)
                k += 1
            if header:
                mid = ((first + k - 1) / 2 - (n_in_row - 1) / 2) * pitch
                lettering(area, header, at(c, right, up, n, mid, top - 4 - 5 * head_px / 2, nb), n, up, head_px, tex=head_tex)
    return right


# ---------------------------------------------------------------------------------------
# sky box
x0, y0, x1, y1 = WORLD
T = 64
for b in [
    (x0 - T, y0 - T, SKY_Z, x1 + T, y1 + T, SKY_Z + T),
    (x0 - T, y0 - T, FLOOR_Z - T, x1 + T, y1 + T, FLOOR_Z),
    (x0 - T, y0 - T, FLOOR_Z, x0, y1 + T, SKY_Z),
    (x1, y0 - T, FLOOR_Z, x1 + T, y1 + T, SKY_Z),
    (x0, y0 - T, FLOOR_Z, x1, y0, SKY_Z),
    (x0, y1, FLOOR_Z, x1, y1 + T, SKY_Z),
]:
    W(box(*b, "SKY"))

# ---------------------------------------------------------------------------------------
# ground: the areas' floors (with painted strips) and the solid ground between them, cut on a grid
# and merged into rectangles. PAINT: floor strips under the range walls (where a wall rises).
PAINT = []
STRIPE = "CSTRIKE_ME7CAUT"
for k in range(5):
    w = WALL_D[k]
    PAINT.append((-(w + WALL_T), CY + w, w + WALL_T, CY + w + WALL_T, STRIPE))        # n
    PAINT.append((-(w + WALL_T), CY - w - WALL_T, w + WALL_T, CY - w, STRIPE))        # s
    PAINT.append((w, CY - w, w + WALL_T, CY + w, STRIPE))                             # e
    PAINT.append((-(w + WALL_T), CY - w, -w, CY + w, STRIPE))                         # w
# shooting lines
PAINT.append((-3968, 2292, -256, 2308, "YELLOW"))       # wallbang hall
PAINT.append((256, 2292, 3968, 2308, "YELLOW"))         # moving lane


def inside(r, x, y):
    return r[0] <= x < r[2] and r[1] <= y < r[3]


xs = sorted({WORLD[0], WORLD[2]} | {r[1] for r in OPEN} | {r[3] for r in OPEN} | {p[0] for p in PAINT} | {p[2] for p in PAINT})
ys = sorted({WORLD[1], WORLD[3]} | {r[2] for r in OPEN} | {r[4] for r in OPEN} | {p[1] for p in PAINT} | {p[3] for p in PAINT})


def cell_kind(cx, cy):
    for p in PAINT:
        if inside(p[:4], cx, cy) and any(inside(r[1:5], cx, cy) for r in OPEN):
            return ("open", p[4])
    for r in OPEN:
        if inside(r[1:5], cx, cy):
            return ("open", r[5])
    return ("fill",)


rows = []
for j in range(len(ys) - 1):
    cy_ = (ys[j] + ys[j + 1]) / 2
    runs, i = [], 0
    while i < len(xs) - 1:
        k = cell_kind((xs[i] + xs[i + 1]) / 2, cy_)
        s = i
        while i + 1 < len(xs) - 1 and cell_kind((xs[i + 1] + xs[i + 2]) / 2, cy_) == k:
            i += 1
        runs.append((xs[s], xs[i + 1], k))
        i += 1
    rows.append(runs)
active, done = {}, []
for j, runs in enumerate(rows):
    for key in [k for k in active if k not in set(runs)]:
        done.append((key, active.pop(key), j))
    for key in runs:
        active.setdefault(key, j)
done += [(key, s, len(rows)) for key, s in active.items()]
for (ax0, ax1, k), j0, j1 in done:
    if k[0] == "open":
        big = (ax1 - ax0) * (ys[j1] - ys[j0]) > 512 * 512
        W(box(ax0, ys[j0], FLOOR_Z, ax1, ys[j1], 0, "OUT_PAVE2", top=k[1], scale=2 if big and k[1] != STRIPE else 1,
              hidden=(NZ,)))
    else:
        W(box(ax0, ys[j0], FLOOR_Z, ax1, ys[j1], FILL_H, FILL_SIDE, top=FILL_TOP, scale=2, hidden=(NZ,)))

# ---------------------------------------------------------------------------------------
# markers (gm_practice reads these; contract in practice-plan/AIM-PARITY.md)
markers = []
level_spawns = []


def marker(kind, x, y, z, **keys):
    keys = {k: (fmt(v) if isinstance(v, float) else v) for k, v in keys.items()}
    e = point("ls_marker", x, y, z, kind=kind, mode="practice", **keys)
    markers.append((kind, (x, y, z), keys))
    return e


def yaw_to(x, y, tx, ty):
    return int(round(math.degrees(math.atan2(ty - y, tx - x)))) % 360


# the target wall's four platforms go first: gm_practice numbers level spawns in file order too
TW_FACE = -3936 + 32                # the target wall's face (x)
TW_Z = 160                          # the middle of its grid
TIERS = [(320, 32), (576, 96), (832, 160), (1088, 224)]   # distance from the wall, platform top
for lv, (d, top) in enumerate(TIERS, 1):
    marker("prac_spawn", TW_FACE + d, CY, top + 36, yaw=180, level=lv, name="Target wall level %d" % lv)

# ---------------------------------------------------------------------------------------
# the box: platform, rails with the range consoles, the kiosk
D(box(-BOX, CY - BOX, 0, BOX, CY + BOX, BOX_Z, "CSTRIKE_ME4METL", top="CSTRIKE_FE2SQRS", hidden=(NZ,), tag="box"))
RAIL_H = 24
CON_W, CON_D = 288, 40
for side, n in (("n", Y), ("s", NY), ("e", X), ("w", NX)):
    # rails along the edge (the corners stay open to walk off), the console in the middle
    up = n                                      # console text points out over the range
    inward = neg(n)
    if n[1] != 0:
        ey = CY + BOX * n[1]
        ry0, ry1 = sorted((ey, ey - 16 * n[1]))
        for xa, xb in ((-192, -CON_W / 2), (CON_W / 2, 192)):
            D(box(xa, ry0, BOX_Z, xb, ry1, BOX_Z + RAIL_H, "CSTRIKE_ME4METL", top="BLACK", hidden=(NZ,)))
        cy0, cy1 = sorted((ey, ey - CON_D * n[1]))
        D(box(-CON_W / 2, cy0, BOX_Z, CON_W / 2, cy1, BOX_Z + RAIL_H, "BLACK", hidden=(NZ,)))
        top_c = (0, (cy0 + cy1) / 2, BOX_Z + RAIL_H)
        inner_c = (0, ey - CON_D * n[1], BOX_Z + RAIL_H / 2)
    else:
        ex = BOX * n[0]
        rx0, rx1 = sorted((ex, ex - 16 * n[0]))
        for ya, yb in ((CY - 192, CY - CON_W / 2), (CY + CON_W / 2, CY + 192)):
            D(box(rx0, ya, BOX_Z, rx1, yb, BOX_Z + RAIL_H, "CSTRIKE_ME4METL", top="BLACK", hidden=(NZ,)))
        cx0, cx1 = sorted((ex, ex - CON_D * n[0]))
        D(box(cx0, CY - CON_W / 2, BOX_Z, cx1, CY + CON_W / 2, BOX_Z + RAIL_H, "BLACK", hidden=(NZ,)))
        top_c = ((cx0 + cx1) / 2, CY, BOX_Z + RAIL_H)
        inner_c = (ex - CON_D * n[0], CY, BOX_Z + RAIL_H / 2)
    items = [(str(lv), "range_%s_%d" % (side, lv), "+0BUTTON1") for lv in range(6)]
    groups = [("RANGE " + side.upper(), items)]
    if side == "s":
        groups.append(("LONG", [("ON", "range_long_1", "+0BUTTON3"), ("OFF", "range_long_0", "+0BUTTON3")]))
    # buttons on the console's top (pressed down), their labels on the inner half of the top
    right = cross(up, Z)
    nbtn = sum(len(g[1]) for g in groups)
    pitch = 32 if nbtn > 6 else 36
    k = 0
    for header, its in groups:
        first = k
        for label, action, t in its:
            a = (k - (nbtn - 1) / 2) * pitch
            lo, hi = slab(top_c, right, up, Z, a - 10, a + 10, -2, 18, 0, 3)
            btn(action, lo, hi, Z, t)
            lettering("console_" + side, label, at(top_c, right, up, Z, a, -13), Z, up, 2)
            k += 1
        mid = ((first + k - 1) / 2 - (nbtn - 1) / 2) * pitch
        # the header on the console's inner face, read from inside the box
        lettering("console_" + side, header, at(inner_c, cross(Z, inward), Z, inward, mid, 0), inward, Z, 2, tex="YELLOW")

# the kiosk: 192 x 192, weapons on the north and east faces, bot controls south and west
D(box(-KIOSK, CY - KIOSK, BOX_Z, KIOSK, CY + KIOSK, KIOSK_TOP, "CSTRIKE_OE4PNL", top="CSTRIKE_ME4METL", hidden=(NZ,), tag="kiosk"))
R, Y_, B = "+0BUTTON2", "+0BUTTON3", "+0BUTTON1"


def wpn(label, name):
    return (label, "weapon_" + name, R)


def ctl(label, action):
    return (label, action, Y_)


KIOSK_FACES = {
    Y: [[("PISTOLS", [wpn("GLK", "glock18"), wpn("USP", "usp"), wpn("P28", "p228"), wpn("DGL", "deagle"), wpn("F7", "fiveseven"),
                      wpn("ELT", "elite")])],
        [("SMG", [wpn("M10", "mac10"), wpn("TMP", "tmp"), wpn("MP5", "mp5navy"), wpn("UMP", "ump45"), wpn("P90", "p90")])]],
    X: [[("RIFLES", [wpn("GAL", "galil"), wpn("FAM", "famas"), wpn("AK", "ak47"), wpn("M4", "m4a1"), wpn("552", "sg552"),
                     wpn("AUG", "aug")])],
        [("MG", [wpn("249", "m249")]), ("SHOTGUN", [wpn("M3", "m3"), wpn("XM", "xm1014")])]],
    NY: [[("SNIPER", [wpn("SCT", "scout"), wpn("AWP", "awp"), wpn("G3", "g3sg1"), wpn("550", "sg550")]),
          ("BOTS", [ctl("B+", "bots_more"), ctl("B-", "bots_less")])],
         [("ARMOR", [ctl("NO", "armor_none"), ctl("KEV", "armor_kevlar"), ctl("HLM", "armor_helmet")]),
          ("OPTIONS", [ctl("HS", "hs"), ctl("ATK", "fight"), ctl("RSP", "respawn_fast")])]],
    NX: [[("MOVE", [ctl("HLD", "move_hold"), ctl("STR", "move_strafe"), ctl("RSH", "move_rush"), ctl("PEK", "move_peek")]),
          ("MODE", [ctl("LIT", "light"), ctl("CHL", "challenge")])],
         [("SPEED", [ctl("100", "speed_0"), ctl("140", "speed_1"), ctl("180", "speed_2"), ctl("230", "speed_3"),
                     ctl("250", "speed_4")]), ("", [ctl("RST", "reset")])]],
}
for n, rws in KIOSK_FACES.items():
    c = (KIOSK * n[0], CY + KIOSK * n[1], (BOX_Z + KIOSK_TOP) / 2 + 12)
    panel("kiosk_" + {Y: "n", X: "e", NY: "s", NX: "w"}[n], c, n, Z, rws, pitch=30, bw=22, board_w=184, row_gap=56)
    # a lamp over each face
    point("light", c[0] + 72 * n[0], c[1] + 72 * n[1], KIOSK_TOP + 24, _light="255 246 230 90")

# spawns on the box: 4 per team (CT on the corners, T on the middles of the sides), all facing out
for sx, sy in ((-168, 168), (168, 168), (168, -168), (-168, -168)):
    point("info_player_start", sx, CY + sy, BOX_Z + 36, angles="0 %d 0" % yaw_to(0, 0, sx, sy))
    marker("prac_spawn", sx, CY + sy, BOX_Z + 36, yaw=yaw_to(0, 0, sx, sy), name="Box %s" % ("NE" if sx > 0 and sy > 0 else
                                                                                                        "SE" if sx > 0 else
                                                                                                        "NW" if sy > 0 else "SW"))
for sx, sy in ((0, 176), (176, 0), (0, -176), (-176, 0)):
    point("info_player_deathmatch", sx, CY + sy, BOX_Z + 36, angles="0 %d 0" % yaw_to(0, 0, sx, sy))

# ---------------------------------------------------------------------------------------
# the rings: walls, bots, crates and mounds. Side frames: (side, out, along) unit vectors.
SIDES = {"n": (Y, X), "s": (NY, NX), "e": (X, NY), "w": (NX, Y)}
WALL_TEX = "CSTRIKE_OE4PNL"
props = []      # (x0, y0, x1, y1, top) footprints of things bots stand on or beside (for the layers file)


def P(d, a, out, along):
    """the point d out from the box's middle and a along the side"""
    return (out[0] * d + along[0] * a, CY + out[1] * d + along[1] * a)


for side, (out, along) in SIDES.items():
    # walls (start invisible: the learner walks every ring; gm_practice raises wall L+1 for range L)
    for k in range(5):
        w = WALL_D[k]
        if out[1] != 0:
            wx0, wx1 = -(w + WALL_T), w + WALL_T
            wy0, wy1 = sorted((CY + out[1] * w, CY + out[1] * (w + WALL_T)))
        else:
            wy0, wy1 = CY - w, CY + w
            wx0, wx1 = sorted((out[0] * w, out[0] * (w + WALL_T)))
        brush_ent("func_wall_toggle", [box(wx0, wy0, 0, wx1, wy1, WALL_H, WALL_TEX, top="CSTRIKE_ME4METL", hidden=(NZ,))],
                  targetname="prac_wall_%s_%d" % (side, k + 1), spawnflags=1)
    # bots
    order = 0
    for k in range(5):
        d, n_b = RING_D[k], RING_N[k]
        spread = d - 120
        for i in range(n_b):
            a = -spread + 2 * spread * i / (n_b - 1)
            dd, z, stance, note = d, 0, "stand", ""
            if k == 2 and i in (0, n_b - 1):
                # ring 3's ends stand on a crate (48 up)
                x, y = P(d, a, out, along)
                D(box(x - 32, y - 32, 0, x + 32, y + 32, 48, "BCRATE02", hidden=(NZ,), tag="crate"))
                props.append((x - 32, y - 32, x + 32, y + 32, 48))
                z, note = 48, "crate"
            elif k == 3 and i in (1, n_b - 2):
                # ring 4: a waist-high crate in front (peek over it), the bot ducks
                bx, by = P(d - 36, a, out, along)
                hw, hd = (32, 16)
                ex = (hw, hd) if out[1] != 0 else (hd, hw)
                D(box(bx - ex[0], by - ex[1], 0, bx + ex[0], by + ex[1], 40, "CRATE02", hidden=(NZ,), tag="crate"))
                stance, note = "duck", "cover"
            elif k == 4 and i in (1, n_b - 2):
                # ring 5: on a low mound, 44 further out
                dd = d + 44
                x, y = P(dd, a, out, along)
                D(mound(x, y, 160, 96, 24, "-1Sand", "-0Sand"))
                props.append((x - 48, y - 48, x + 48, y + 48, 24))
                z, note = 24, "mound"
            x, y = P(dd, a, out, along)
            order += 1
            marker("prac_bot", x, y, z + 36, yaw=yaw_to(x, y, 0, CY), pitch=0, stance=stance, move="hold", team="ct",
                   side=side, ring=k + 1, dist=dd - BOX, row=["near", "near", "mid", "far", "xfar"][k], order=order,
                   name="%s ring %d (%d)%s" % (side.upper(), k + 1, dd - BOX, " " + note if note else ""))
    # ring distances painted on the floor in front of each wall slot, read from the box
    for k in range(5):
        x, y = P(WALL_D[k] - 36, 160, out, along)
        lettering("rings_" + side, str(RINGS[k]), (x, y, 0), Z, out, 6)

# arena signs: the map's name on the north wall, a big letter on each side's wall
lettering("arena", "LS AIM RANGE", (0, AR_Y1, 260), NY, Z, 16)
for side, (out, along) in SIDES.items():
    x, y = P(ARENA, -720, out, along)
    lettering("arena", side.upper(), (x, y, 260), neg(out), Z, 24)

# ---------------------------------------------------------------------------------------
# the long lane (south): rows at 1000-4000 from the box's south edge, 128 apart across
order = 0
for d in LONG:
    y = SOUTH_EDGE - d
    ring = 4 if CY - y < WALL_D[4] else 5
    for i, xx in enumerate((-128, 0, 128)):
        order += 1
        marker("prac_bot", xx, y, 36, yaw=90, pitch=0, stance="duck" if (d in (2000, 4000) and i == 1) else "stand", move="hold",
               team="ct", side="long", ring=ring, dist=d, row="long", order=order, name="Long %d %s" % (d, "LCR"[i]))
    if d >= 2000:
        # a crate beside each far row and the row's distance on the lane's west wall
        D(box(224, y - 32, 0, 288, y + 32, 64, "BCRATE02", hidden=(NZ,), tag="crate"))
        lettering("lane", str(d), (-LANE_HW, y + 120, 140), X, Z, 10)
D(box(-LANE_HW, -4000, 0, LANE_HW, -3992, 256, "CSTRIKE_OE4PNL", hidden=(NZ, NY)))    # a backstop on the end wall

# ---------------------------------------------------------------------------------------
# north-west: the wallbang hall. Panels of one material each, thickness tiers from WEAPONS-1.6.md
# (bullet power x material: wood 1, concrete .25, metal .15, grate/vent .5, tile .65, glass 1; deagle 30,
# 5.56 35, 7.62 39, AWP 45; a panel passes when it's thinner than the power left). Tiers: DGL = deagle
# and up (all rifles, AWP, scout, G3), RIF = rifles and up, AWP = AWP only, NO = nothing gets through.
WB_LINE = 2300
WB_FRONT = 2700
WB_BOT = 2830
PANEL_W, PANEL_GAP, GROUP_GAP, PANEL_H = 72, 32, 112, 112
MATERIALS = [
    ("WOOD", "OUT_WD", [(24, "DGL"), (33, "RIF"), (42, "AWP"), (56, "NO")]),
    ("METAL", "CSTRIKE_ME4METL", [(3, "DGL"), (8, "NO")]),
    ("CONCRETE", "CSTRIKE_WR4CCPN", [(5, "DGL"), (10, "AWP"), (16, "NO")]),
    ("GRATE", "CSTRIKE_ME1GRAT", [(12, "DGL"), (16, "RIF"), (20, "AWP"), (28, "NO")]),
    ("VENT", "CSTRIKE_OE2VENT", [(12, "DGL"), (16, "RIF"), (20, "AWP"), (28, "NO")]),
    ("TILE", "CSTRIKE_CH3TILE", [(16, "DGL"), (21, "RIF"), (27, "AWP"), (36, "NO")]),
    ("GLASS", "GLASS_MED", [(24, "DGL"), (33, "RIF"), (42, "AWP"), (56, "NO")]),
]
POWER = {"deagle": 30, "556": 35, "762": 39, "awp": 45}
MULT = {"WOOD": 1, "METAL": 0.15, "CONCRETE": 0.25, "GRATE": 0.5, "VENT": 0.5, "TILE": 0.65, "GLASS": 1}
TIER_GUNS = {"DGL": ("deagle", "556", "762", "awp"), "RIF": ("556", "762", "awp"), "AWP": ("awp",), "NO": ()}
for mat, _, tiers in MATERIALS:
    for t, tier in tiers:
        for gun, pw in POWER.items():
            left = int(pw * MULT[mat])           # the game truncates to an int
            passes = t < left
            assert passes == (gun in TIER_GUNS[tier]), (mat, t, tier, gun, left)
wb_x = -3800
wallbang_report = []
order = 0
for mat, tex, tiers in MATERIALS:
    gw = len(tiers) * PANEL_W + (len(tiers) - 1) * PANEL_GAP
    gx0 = wb_x
    for j, (t, tier) in enumerate(tiers):
        px0 = gx0 + j * (PANEL_W + PANEL_GAP)
        b = box(px0, WB_FRONT, 0, px0 + PANEL_W, WB_FRONT + t, PANEL_H, tex, hidden=(NZ,), tag="panel")
        if mat == "GLASS":
            brush_ent("func_wall", [b], rendermode=2, renderamt=110, targetname="prac_panel_glass_%d" % t)
        else:
            D(b)
        order += 1
        cx = px0 + PANEL_W / 2
        marker("prac_bot", cx, WB_BOT, 36, yaw=270, pitch=0, stance="stand", move="hold", team="ct", side="wall", ring=0,
               dist=WB_BOT - WB_LINE, row="mid", order=order, name="%s %d (%s)" % (mat.title(), t, tier))
        wallbang_report.append((mat, t, tier))
        # the tier on the sign board, right over the panel
        lettering("wallbang_" + mat.lower(), tier, (cx, WB_FRONT - 20, 156), NY, Z, 3)
    # the sign board over the group on two posts: the material, then each panel's tier
    D(box(gx0 - 24, WB_FRONT - 20, 0, gx0 - 8, WB_FRONT - 12, 206, "CSTRIKE_ME4METL", hidden=(NZ,)))
    D(box(gx0 + gw + 8, WB_FRONT - 20, 0, gx0 + gw + 24, WB_FRONT - 12, 206, "CSTRIKE_ME4METL", hidden=(NZ,)))
    D(box(gx0 - 8, WB_FRONT - 20, 140, gx0 + gw + 8, WB_FRONT - 12, 206, "BLACK"))
    lettering("wallbang_" + mat.lower(), mat, (gx0 + gw / 2, WB_FRONT - 20, 186), NY, Z, 4, tex="YELLOW")
    wb_x += gw + GROUP_GAP
assert wb_x - GROUP_GAP < -300, wb_x
# the hall's on/off panel at the shooting line by the door
panel("wallbang_door", (-1400, 2148, 72), Y, Z, [[("WALLBANG BOTS", [("ON", "range_wall_1", Y_), ("OFF", "range_wall_0", Y_)])]],
      pitch=40, board_w=128, row_gap=56)
lettering("wallbang", "WALLBANG", (-2600, 3200, 260), NY, Z, 12)

# ---------------------------------------------------------------------------------------
# north-east: the moving-target lane. Strafing bots in two rows, two target boards on trains.
ML_BAR = 2400
D(box(400, ML_BAR, 0, 3800, ML_BAR + 16, 32, "CSTRIKE_ME4METL", top="BLACK", hidden=(NZ,)))
order = 0
for y, xs_, wdt, row in ((2900, (900, 1700, 2500, 3300), 384, "near"), (3500, (1300, 2300, 3300), 512, "far")):
    for xx in xs_:
        order += 1
        marker("prac_bot", xx, y, 36, yaw=270, pitch=0, stance="stand", move="strafe", team="ct", side="lane", ring=0,
               dist=y - 2300, row="lane", width=wdt, order=order, name="Lane %d %s" % (y - 2300, row))
for name, y, zc, x_a, x_b, speed, wait in (("prac_train_1", 3200, 40, 700, 3600, 160, 0.5), ("prac_train_2", 3800, 72, 700, 3600, 250, 1)):
    # a target board the size of a standing bot (32 x 72), moving across the lane and back
    b = box(x_a - 16, y - 4, zc - 36, x_a + 16, y + 4, zc + 36, "RED", fit=(NY, Y))
    point("path_corner", x_a, y, zc, targetname=name + "_a", target=name + "_b", wait=wait)
    point("path_corner", x_b, y, zc, targetname=name + "_b", target=name + "_a", wait=wait)
    # no targetname: a named func_train waits to be triggered, and nothing triggers these
    brush_ent("func_train", [b], target=name + "_a", speed=speed, dmg=0)
panel("moving", (1400, 2148, 72), Y, Z, [[("MOVING BOTS", [("ON", "range_lane_1", Y_), ("OFF", "range_lane_0", Y_)])]],
      pitch=40, board_w=128, row_gap=56)
lettering("moving", "MOVING", (2100, 3968, 260), NY, Z, 12)

# ---------------------------------------------------------------------------------------
# west: the target wall and its four platforms (training_aim's numbers: 320 / 576 / 832 / 1088)
D(box(-3936, CY - 640, 0, TW_FACE, CY + 640, FILL_H, "CSTRIKE_WR7PLN", hidden=(NZ, NX)))
point("ls_marker", TW_FACE + 1, CY, TW_Z, kind="prac_targetwall", mode="practice", yaw=0, width=456, height=216,
      name="Target wall")
markers.append(("prac_targetwall", (TW_FACE + 1, CY, TW_Z), {"yaw": 0, "width": 456, "height": 216}))
# the grid's frame (456 x 216), 4 wide, 1 proud
for (a0, a1, b0, b1) in ((-232, 232, 108, 112), (-232, 232, -112, -108), (-232, -228, -108, 108), (228, 232, -108, 108)):
    S("targetwall", box(TW_FACE, CY + a0, TW_Z + b0, TW_FACE + 1, CY + a1, TW_Z + b1, "YELLOW", only=(X,)))
lettering("targetwall", "TARGETS", (TW_FACE, CY, TW_Z + 180), X, Z, 8)
for lv, (d, top) in enumerate(TIERS, 1):
    px = TW_FACE + d
    D(box(px - 64, CY - 192, 0, px + 64, CY + 192, top, "CSTRIKE_ME4METL", top="CSTRIKE_FE2SQRS", hidden=(NZ,), tag="platform"))
    # front rail (toward the wall)
    D(box(px - 64, CY - 192, top, px - 56, CY + 168, top + 28, "CSTRIKE_ME4METL", top="BLACK", hidden=(NZ,)))
    # the ladder on the back face: art 1 unit off it, the climb volume 8 behind
    bx = px + 64
    brush_ent("func_wall", [box(bx + 1, CY - 20, 2, bx + 3, CY + 20, top - 2, "{CSTRIKE_LE6LAD")], rendermode=4, renderamt=255)
    brush_ent("func_ladder", [box(bx + 8, CY - 24, 0, bx + 24, CY + 24, top + 24, "AAATRIGGER")])
    # the level panel: a block on the platform's north end, buttons facing the platform
    D(box(px - 64, CY + 168, top, px + 64, CY + 192, top + 72, "CSTRIKE_OE4PNL", top="CSTRIKE_ME4METL", hidden=(NZ,)))
    panel("targetwall_%d" % lv, (px, CY + 168, top + 36), NY, Z,
          [[("LEVEL", [(str(i), "level_%d" % i, B) for i in range(1, 5)]), ("", [("X", "targets_stop", R)])]],
          pitch=24, bw=18, board_w=124, row_gap=56)
    lettering("targetwall_%d" % lv, str(lv), (px + 64, CY + 100, top - 24), X, Z, 6)
# the main board by the door: levels, then the target drills
panel("targetwall_board", (-2300, CY + 720, 96), NY, Z,
      [[("LEVEL", [(str(i), "level_%d" % i, B) for i in range(1, 5)]), ("STOP", [("X", "targets_stop", R)])],
       [("TARGETS", [("FST", "targets_fast", Y_), ("GRD", "targets_grid", Y_), ("INT", "targets_intensive", Y_),
                     ("RFX", "targets_reflex", Y_), ("BST", "targets_burst", Y_), ("ANG", "targets_angles", Y_),
                     ("SLD", "targets_sliding", Y_), ("TRK", "targets_tracking", Y_)])]],
      pitch=30, board_w=256, row_gap=56)

# ---------------------------------------------------------------------------------------
# east: the peek yard. Two sliding doors in a wall, corner walls, crates; bots wait behind.
PK_LINE = 2000
order = 0
# the wall with two door gaps (y 200..328 and 700..828), lintels over them
for ya, yb in ((0, 200), (328, 700), (828, 1100)):
    D(box(2800, ya, 0, 2832, yb, 192, "CSTRIKE_WR4CCPN", hidden=(NZ,)))
for ya, yb in ((200, 328), (700, 828)):
    D(box(2800, ya, 136, 2832, yb, 192, "CSTRIKE_WR4CCPN"))
for name, gy0, open_s, shut_s in (("prac_peek_door_1", 200, 1.5, 2.5), ("prac_peek_door_2", 700, 1.0, 3.5)):
    # a door panel just behind the wall, sliding north behind the solid part and back (a func_train with waits)
    b = box(2834, gy0 - 8, 0, 2842, gy0 + 136, 134, "CSTRIKE_ME4METL")
    cy_shut, cy_open = gy0 + 64, gy0 + 64 + 176
    point("path_corner", 2838, cy_shut, 67, targetname=name + "_shut", target=name + "_open", wait=shut_s)
    point("path_corner", 2838, cy_open, 67, targetname=name + "_open", target=name + "_shut", wait=open_s)
    brush_ent("func_train", [b], target=name + "_shut", speed=220, dmg=0)
    order += 1
    marker("prac_bot", 2900, gy0 + 64, 36, yaw=180, pitch=0, stance="stand", move="hold", team="ct", side="peek", ring=0,
           dist=2900 - PK_LINE, row="near", order=order, name="Peek door %d" % order)
# corner walls with a bot behind each (move=peek: it steps out and back)
for i, (wx, wy) in enumerate(((2400, 1250), (2560, -150), (3300, 1300))):
    D(box(wx, wy - 64, 0, wx + 16, wy + 64, 160, "CSTRIKE_WR4CCPN", hidden=(NZ,)))
    order += 1
    marker("prac_bot", wx + 56, wy + (40 if i != 1 else -40), 36, yaw=180, pitch=0, stance="stand", move="peek", team="ct",
           side="peek", ring=0, dist=wx + 56 - PK_LINE, row="near", width=96, order=order, name="Peek corner %d" % (i + 1))
# crates: cover for you and for two crouching bots
for cx, cy_, h in ((2350, 500, 64), (2350, 564, 64), (2350, 500, 128), (3100, 200, 48), (3100, 900, 48), (3500, 600, 64)):
    z0 = 64 if h == 128 else 0
    D(box(cx - 32, cy_ - 32, z0, cx + 32, cy_ + 32, z0 + 64 if h == 128 else h, "BCRATE02", hidden=() if z0 else (NZ,), tag="crate"))
for cx, cy_ in ((3160, 200), (3160, 900)):
    order += 1
    marker("prac_bot", cx, cy_, 36, yaw=180, pitch=0, stance="duck", move="hold", team="ct", side="peek", ring=0,
           dist=cx - PK_LINE, row="near", order=order, name="Peek crate %d" % (order - 5))
# the solid wall (prac_wall_solid): a section between the line and the north door, starts down
brush_ent("func_wall_toggle", [box(2500, 600, 0, 2516, 920, WALL_H, WALL_TEX, top="CSTRIKE_ME4METL", hidden=(NZ,))],
          targetname="prac_wall_solid", spawnflags=1)
panel("peek", (1828, CY + 176, 72), X, Z, [[("PEEK BOTS", [("ON", "range_peek_1", Y_), ("OFF", "range_peek_0", Y_)]),
                                            ("WALL", [("+-", "@prac_wall_solid", R)])]],
      pitch=40, board_w=168, row_gap=56)
lettering("peek", "PEEK", (3968, 550, 260), NX, Z, 12)

# ---------------------------------------------------------------------------------------
# the bots' pen (south-east): 28 spawns per team, out of sight; gm_practice moves bots to their spots
for r in range(7):
    for c in range(8):
        x, y = 2000 + c * 64, -1440 + r * 64
        point("info_player_deathmatch" if c % 2 == 0 else "info_player_start", x, y, 36, angles="0 180 0")
lettering("pen", "BOTS", (3968, -1030, 200), NX, Z, 10)

# ---------------------------------------------------------------------------------------
# light: bright day sun and sky light; small lamps on the kiosk faces (above)
point("light_environment", 0, CY, 600, pitch=-58, angles="0 125 0", _light="255 244 222 230", _diffuse_light="150 172 205 90")

# ---------------------------------------------------------------------------------------
# layers file for navgen.py --check: seeds and the places bots must stand
layers = {
    "map": "ls_aim_range",
    "markers": [{"kind": k, "at": list(p), "keys": kv} for k, p, kv in markers],
    "props": [list(p) for p in props],
    "buttons": sorted(set(buttons)),
    # navgen seeds besides the spawns: places bots stand that no walk reaches (the ring 3 crate tops)
    "nav_seeds": [list(p) for k, p, kv in markers if k == "prac_bot" and kv.get("name", "").endswith(" crate")],
}

here = os.path.dirname(os.path.abspath(__file__))


def preview(path, scale=8):
    """a quick top-down picture (1 pixel = `scale` units): ground grey, the solid ground dark, walls
    blue, props brown, panels by tier, buttons red, signs white, bots by side, spawns green"""
    import struct
    import zlib
    w, h = (WORLD[2] - WORLD[0]) // scale, (WORLD[3] - WORLD[1]) // scale
    img = bytearray(w * h * 3)

    def fill(b, rgb):
        bx0, by0, _, bx1, by1, _ = b
        for py in range(max(0, int((WORLD[3] - by1) / scale)), min(h, int((WORLD[3] - by0) / scale) + 1)):
            for px in range(max(0, int((bx0 - WORLD[0]) / scale)), min(w, int((bx1 - WORLD[0]) / scale) + 1)):
                img[(py * w + px) * 3:(py * w + px) * 3 + 3] = bytes(rgb)
    for e in ents:
        cls = e.keys["classname"]
        for b in e.brushes:
            if not hasattr(b, "bb") or b.faces[0].tex == "SKY":
                continue
            top = b.bb[5]
            if cls == "worldspawn":
                rgb = (40, 40, 48) if top > 100 else (150, 150, 140) if top <= 0 and all(f.tex != STRIPE for f in b.faces) else \
                    (200, 170, 40) if top <= 0 else (150, 150, 140)
            elif cls == "func_wall_toggle":
                rgb = (70, 110, 230)
            elif cls == "func_button":
                rgb = (230, 40, 40)
            elif cls == "func_illusionary":
                rgb = (250, 250, 250)
            elif cls in ("func_train",):
                rgb = (255, 80, 200)
            elif cls in ("func_ladder",):
                rgb = (0, 255, 255)
            else:
                rgb = (130, 90, 50) if b.tag in ("crate", "mound") else (90, 90, 100)
            fill(b.bb, rgb)
    side_rgb = {"n": (255, 120, 0), "e": (0, 200, 255), "s": (255, 0, 255), "w": (160, 255, 0), "long": (255, 255, 0),
                "lane": (255, 80, 80), "wall": (0, 255, 160), "peek": (255, 160, 160)}
    for kind, (mx, my, mz), kv in markers:
        rgb = side_rgb.get(kv.get("side"), (255, 255, 255)) if kind == "prac_bot" else (0, 255, 0)
        fill((mx - 16, my - 16, 0, mx + 16, my + 16, 0), rgb)
    for e in ents:
        if e.keys["classname"].startswith("info_player"):
            ox, oy, _ = (float(v) for v in e.keys["origin"].split())
            fill((ox - 12, oy - 12, 0, ox + 12, oy + 12, 0), (0, 150, 0))
    raw = b"".join(b"\0" + bytes(img[y * w * 3:(y + 1) * w * 3]) for y in range(h))
    c = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + c(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + c(b"IDAT", zlib.compress(raw)) + c(b"IEND", b""))


preview(os.path.join(here, "preview.png"))
with open(os.path.join(here, "ls_aim_range.map"), "w") as f:
    f.write("// ls_aim_range: generated by build_map.py (edit that, or this in the map editor)\n")
    for i, e in enumerate(ents):
        f.write(e.text(i) + "\n")
with open(os.path.join(here, "ls_aim_range.layers.json"), "w") as f:
    json.dump(layers, f, indent=1)
nb = sum(len(e.brushes) for e in ents)
print("ls_aim_range.map: %d world, %d detail, %d sign brushes, %d entities (%d brushes), %d buttons (%d actions), %d markers"
      % (len(world.brushes), len(detail.brushes), sum(len(e.brushes) for e in signs.values()), len(ents), nb,
         len(buttons), len(set(buttons)), len(markers)))
print("prac_bot: %d (sides %s)" % (sum(1 for m in markers if m[0] == "prac_bot"),
                                  {s: sum(1 for m in markers if m[0] == "prac_bot" and m[2].get("side") == s)
                                   for s in ("n", "e", "s", "w", "long", "lane", "wall", "peek")}))
