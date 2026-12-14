#!/usr/bin/env python3
"""br_port: a Battle Royale map, a harbor town on a hill above its port, on a summer evening.

Writes br_port.map (Valve 220, what our map editor reads and writes), br_port.layers.json (for
navgen.py --check) and preview.png (a quick top-down of the layout) next to this file.
    python3 build_map.py
GoldSrc units, x east, y north, z up. The brush and entity writer, the placement registry, the
validator, stairs, ladders, buildings and the mode data are br_valley's (maps-src/br_valley/build_map.py,
copied, not imported: br_valley is hand-edited now and its generator is frozen).

Size (everything networked in GoldSrc is +/-4096, see docs/notes/BRmap.md):
  playable   -3584..3584 in x and y (7168 square, 28 x 28 cells of 256)
  backdrop   hills on the north and west edges (unreachable), the open sea on the south and east
             edges (a clip wall at the play edge, fog over it)
  vertical   below z -384..-128, the quays at 0, the water's surface at -64 (the sea floor -320),
             the hill town up to ~370, the sky at 3584 (room for a drop-in)

Layers:
  below      the old town's sewers and a cistern, the storm culvert, the warehouse cellars, the
             smugglers' tunnel to the sea caves under the lighthouse, the customs vault, and the
             cargo ship's holds, engine room and strongroom
  surface    the port (quays, container yard, warehouses, fishing harbor, breakwater), the lower
             town (market square, customs house, rail yard, the old dock canal and its bridges),
             the hill town (terraces, stepped streets, the church), the fort ruins, the quarry
             path, the lighthouse headland
  high       the gantry cranes, container stacks, warehouse and town roofs, the bell tower, the
             lighthouse gallery, the ship's bridge
Textures only from cs_dust.wad, cstrike.wad (CS 1.6) and halflife.wad; the valve `dusk` sky.
Once the map is hand-edited in the editor, the edited file is the source: never run this over it.
"""
import json
import math
import os
import struct
import zlib

NAME = "br_port"
WADS = ["cs_dust.wad", "cstrike.wad", "halflife.wad"]
CELL = 256
PARAPET = 56                # (roof parapets: over a standing jump, under a standing player's eye; br_valley's were 40)
N = 30                      # cells per side (0 and 29 are the backdrop ring)
X0 = -CELL * N // 2         # -3840
PLAY = 3584                 # playable half-size
SKY_Z = 3584
FLOOR_Z = -576              # bottom of the underground slab
SLAB_TOP = -128             # terrain prisms start here; ceilings below
TUN_Z = -320                # the floor below (crates there are under the BR plugin's -250: "below")
SEA_Z = -320                # the sea floor (the harbor is deep water: 256 to swim in)
WATER_Z = -64               # the water's surface; every quay stands 64 over it (no climbing out but by a ladder)
QUAY_Z = 0
MAXD = 160                  # largest height step between neighboring vertices (256 apart): 32 degrees

GRASS, GRASS2, DIRT, ROAD, ASPH = "CSTRIKE_FT3GRAS", "-0OUT_GRSS1", "CSTRIKE_FT2DIRT", "OUT_GRVL2", "CSTRIKE_FT4APHT"
ROCK, ROCK2, MUD, SAND = "OUT_RK3", "-0OUT_RK4", "CSTRIKE_FT2MUD", "-1Sand"
RING = "-0SandRock"         # the backdrop hills and cliffs
CONC, CONC_F, CEIL = "CSTRIKE_WR4CCPN", "-0CRETE4_FLR01", "TNNL_C1"
TUNW = "TNNL_W4"
QUAY, QWALL = "-0CRETE4_FLR01", "CRETE4_WALL01"       # the quays' top and their walls down to the sea floor
COBBLE, PAVE = "OUT_PAVE1", "SandRoad"
WOOD, PLANK, RAIL = "OUT_WD", "CSTRIKE_FJ2DOCK", "CSTRIKE_ME4METL"
HULL, DECK, STEEL = "DRKMTLT_WALL07", "CSTRIKE_FE4CRGD", "CSTRIKE_ME4METL"
CRANE = "YELLOW"
CONTAINER = ["-0CSTRIKE_ME2RI", "CSTRIKE_WE2RIBD", "CSTRIKE_ME2RSTW", "-0CSTRIKE_ME2RI", "CSTRIKE_ME2DRST"]
WATER = "!WATERGREEN"
PLASTER = ["-0csSandWall", "csSandWall2", "SandCCrete", "OUT_WALL5A", "OUT_WALL3A", "CSTRIKE_WB6PLN2"]
ROOFS = ("OUT_ROOF2B", "OUT_ROOF3B", "OUT_ROOF1B")
# ---------------------------------------------------------------------------------------
# brushes (as ls_outpost: Valve 220, world-aligned texture axes by the face's main axis)


def tex_axes(n):
    ax = max(range(3), key=lambda i: abs(n[i]))
    if ax == 2:
        return (1, 0, 0), (0, -1, 0)
    if ax == 0:
        return (0, 1, 0), (0, 0, -1)
    return (1, 0, 0), (0, 0, -1)


def fmt(v):
    v = round(v, 3)
    return ("%d" % v) if float(v).is_integer() else ("%.3f" % v)


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


class Brush:
    def __init__(self):
        self.faces = []   # (p0, p1, p2, tex, n, scale)

    def face(self, pts, n, tex, scale=1, verts=None):
        """a plane through three of pts with outward normal n (order fixed up here); verts: the face's corners
        when known (for finding faces nobody sees)"""
        if not hasattr(self, "verts"):
            self.verts = []
        self.verts.append(verts)
        p0, p1, p2 = pts[0], pts[1], pts[2]
        c = cross(sub(p0, p1), sub(p2, p1))
        if dot(c, n) < 0:
            p0, p2 = p2, p0
        self.faces.append((p0, p1, p2, tex, n, scale))

    def text(self):
        out = ["{"]
        for p0, p1, p2, tex, n, scale in self.faces:
            u, v = tex_axes(n)
            if getattr(self, "uv", None) and abs(dot(n, self.uv[0])) < 1e-6 and abs(dot(n, self.uv[1])) < 1e-6:
                u, v = self.uv          # (a face the given axes lie in: the waterfall's front and back)
            pts = " ".join("( %s %s %s )" % tuple(fmt(c) for c in p) for p in (p0, p1, p2))
            out.append("%s %s [ %d %d %d 0 ] [ %d %d %d 0 ] 0 %s %s" % (pts, tex, *u, *v, fmt(scale), fmt(scale)))
        out.append("}")
        return "\n".join(out)


def prism(top, zb, toptex, side, bottom=None, scale=1, topscale=None):
    """a convex prism: top = convex polygon [(x,y,z)...] (any order of winding), straight sides
    down to the flat bottom zb"""
    b = Brush()
    cx = sum(p[0] for p in top) / len(top)
    cy = sum(p[1] for p in top) / len(top)
    n = cross(sub(top[1], top[0]), sub(top[2], top[0]))
    if n[2] < 0:
        n = (-n[0], -n[1], -n[2])
    b.face(top[:3], n, toptex, topscale or scale, verts=list(top))
    b.face([(top[0][0], top[0][1], zb), (top[1][0], top[1][1], zb), (top[2][0], top[2][1], zb)], (0, 0, -1), bottom or side, scale,
           verts=[(p[0], p[1], zb) for p in top])
    k = len(top)
    for i in range(k):
        p, q = top[i], top[(i + 1) % k]
        dx, dy = q[0] - p[0], q[1] - p[1]
        nn = (dy, -dx, 0)
        mx, my = (p[0] + q[0]) / 2 - cx, (p[1] + q[1]) / 2 - cy
        if nn[0] * mx + nn[1] * my < 0:
            nn = (-dy, dx, 0)
        b.face([p, q, (p[0], p[1], zb)], nn, side, scale, verts=[p, q, (q[0], q[1], zb), (p[0], p[1], zb)])
    b.bounds = (min(p[0] for p in top), min(p[1] for p in top), zb,
                max(p[0] for p in top), max(p[1] for p in top), max(p[2] for p in top))
    b.poly = [(p[0], p[1]) for p in top]
    b.top3 = top[:3]
    return b


def box(x0, y0, z0, x1, y1, z1, side, top=None, bottom=None, scale=1):
    assert x1 > x0 and y1 > y0 and z1 > z0, (x0, y0, z0, x1, y1, z1)
    top = top or side
    b = prism([(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], z0, top, side, bottom or top, scale)
    return b


def blob(x, y, r, n, seed, squash=1.0, turn=0.0):
    """an irregular convex polygon round x, y (rocks, foliage): n corners, radius about r"""
    pts = []
    for k in range(n):
        seed = (seed * 1103515245 + 12345) & 0x7FFFFFFF
        jit = 0.82 + 0.3 * (seed / 0x7FFFFFFF)
        a = turn + 2 * math.pi * k / n
        pts.append((x + r * jit * math.cos(a), y + r * jit * squash * math.sin(a)))
    return hull(pts)


def hull(pts, snap=1.0):
    """convex hull, counter-clockwise (monotone chain), corners snapped to `snap` and no
    edge shorter than 4 units (slivers make the compiler's hulls ambiguous)"""
    pts = sorted(set((round(p[0] / snap) * snap, round(p[1] / snap) * snap) for p in pts))
    if len(pts) < 3:
        return pts

    def cr(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    lo, up = [], []
    for p in pts:
        while len(lo) >= 2 and cr(lo[-2], lo[-1], p) <= 0:
            lo.pop()
        lo.append(p)
    for p in reversed(pts):
        while len(up) >= 2 and cr(up[-2], up[-1], p) <= 0:
            up.pop()
        up.append(p)
    h = lo[:-1] + up[:-1]
    out = []
    for p in h:
        if not out or math.hypot(p[0] - out[-1][0], p[1] - out[-1][1]) >= 4:
            out.append(p)
    if len(out) > 2 and math.hypot(out[0][0] - out[-1][0], out[0][1] - out[-1][1]) < 4:
        out.pop()
    return out


def clip(poly, a, b):
    """keeps the part of a convex polygon left of the line a->b (Sutherland-Hodgman, one edge)"""
    out = []
    side = lambda p: (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    for k in range(len(poly)):
        p, q = poly[k], poly[(k + 1) % len(poly)]
        sp, sq = side(p), side(q)
        if sp >= 0:
            out.append(p)
        if (sp >= 0) != (sq >= 0):
            t = sp / (sp - sq)
            out.append((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t))
    return out


def area(poly):
    return 0.5 * sum(poly[k][0] * poly[(k + 1) % len(poly)][1] - poly[(k + 1) % len(poly)][0] * poly[k][1] for k in range(len(poly)))


class Ent:
    def __init__(self, classname, **keys):
        self.keys = {"classname": classname}
        self.keys.update({k: str(v) for k, v in keys.items()})
        self.brushes = []

    def text(self, i):
        out = ["// entity %d" % i, "{"]
        for k, v in self.keys.items():
            out.append('"%s" "%s"' % (k, v))
        for bi, b in enumerate(self.brushes):
            out.append("// brush %d" % bi)
            out.append(b.text())
        out.append("}")
        return "\n".join(out)



world = Ent("worldspawn", mapversion=220, wad=";".join(WADS), skyname="dusk",
            message="Port (Battle Royale)", sounds=1, MaxRange=8192)
ents = [world]
detail = Ent("func_detail", zhlt_detaillevel=1)
ents.append(detail)
# shown and solid to bullets and sight (hull 0), not in the clip hulls: stair steps (a CLIP ramp over each flight
# is what you walk on), railings' posts and the ship's trim. Saves clipnodes, and stairs walk smoothly
detail_nc = Ent("func_detail", zhlt_detaillevel=1, zhlt_noclip=1)
ents.append(detail_nc)

def frustum(poly, zb, zt, s, tex, bottom=None, scale=1, lean=(0, 0)):
    """a convex brush: the polygon at zb, the same scaled by s round its middle at zt (s 0: a point, a cone),
    its top moved by lean"""
    b = Brush()
    cx_ = sum(p[0] for p in poly) / len(poly)
    cy_ = sum(p[1] for p in poly) / len(poly)
    bot = [(p[0], p[1], zb) for p in poly]
    top = [(cx_ + lean[0] + (p[0] - cx_) * s, cy_ + lean[1] + (p[1] - cy_) * s, zt) for p in poly]
    b.face(bot[:3], (0, 0, -1), bottom or tex, scale, verts=list(bot))
    if s > 0:
        b.face(top[:3], (0, 0, 1), tex, scale, verts=list(top))
    k = len(poly)
    for i in range(k):
        p, q = bot[i], bot[(i + 1) % k]
        t = top[i] if s > 0 else (cx_ + lean[0], cy_ + lean[1], zt)
        n = cross(sub(q, p), sub(t, p))
        mx, my = (p[0] + q[0]) / 2 - cx_, (p[1] + q[1]) / 2 - cy_
        if n[0] * mx + n[1] * my < 0:
            n = (-n[0], -n[1], -n[2])
        b.face([p, q, t], n, tex, scale, verts=[p, q] + ([top[(i + 1) % k], t] if s > 0 else [t]))
    b.bounds = (min(p[0] for p in poly), min(p[1] for p in poly), zb, max(p[0] for p in poly), max(p[1] for p in poly), zt)
    b.poly = [(p[0], p[1]) for p in poly]
    b.top3 = top[:3] if s > 0 else [(p[0], p[1], zt) for p in poly[:3]]
    return b


def regular(x, y, r, n, turn=0.0):
    """a regular n-gon round x, y (counter-clockwise)"""
    return [(x + r * math.cos(turn + 2 * math.pi * k / n), y + r * math.sin(turn + 2 * math.pi * k / n)) for k in range(n)]


# placement registry: every solid brush with the group it belongs to (a building, a bridge, a
# rock...). Brushes of different groups must not overlap, except with the ground itself; cover
# (trees, rocks, bushes) is only placed where it's free. check_placement() fails the build.
GROUP = "terrain"
EXEMPT = ("terrain", "bed", "slab", "shell", "road", "bank")
REG = []
GRID = {}


def group(name):
    global GROUP
    GROUP = name


def _cells(bd):
    for gx_ in range(int(bd[0] // 256), int(bd[3] // 256) + 1):
        for gy_ in range(int(bd[1] // 256), int(bd[4] // 256) + 1):
            yield (gx_, gy_)


def register(b, grp=None):
    grp = grp or GROUP
    b.group = grp
    REG.append(b)
    if not grp.startswith(EXEMPT):
        for c in _cells(b.bounds):
            GRID.setdefault(c, []).append(b)


def _overlap(a, b, tol=0.5):
    A, B = a.bounds, b.bounds
    if not all(min(A[k + 3], B[k + 3]) - max(A[k], B[k]) > tol for k in range(3)):
        return False
    # the boxes overlap: test the footprints exactly (separating axes of the two convex polygons)
    for poly in (a.poly, b.poly):
        n = len(poly)
        for k in range(n):
            ex, ey = poly[(k + 1) % n][0] - poly[k][0], poly[(k + 1) % n][1] - poly[k][1]
            ax, ay = -ey, ex
            pa = [ax * p[0] + ay * p[1] for p in a.poly]
            pb = [ax * p[0] + ay * p[1] for p in b.poly]
            L = math.hypot(ax, ay) or 1.0
            if min(max(pa), max(pb)) - max(min(pa), min(pb)) <= tol * L:
                return False
    return True


def clashes(b, grp=None, allow=()):
    """the registered brushes (of other groups, not the ground) that b overlaps"""
    grp = grp or GROUP
    seen, out = set(), []
    for c in _cells(b.bounds):
        for o in GRID.get(c, ()):
            if id(o) in seen or o.group == grp or o.group.startswith(allow) or getattr(o, "ground", False):
                continue
            seen.add(id(o))
            if _overlap(b, o):
                out.append(o)
    return out


def W(b):
    world.brushes.append(b)
    register(b)


def D(b):
    detail.brushes.append(b)
    register(b)


def NC(b):
    """shown, solid to bullets, not to movement (see detail_nc)"""
    detail_nc.brushes.append(b)
    register(b)
    b.noclip = True


def P(b):
    """a prop: a detail brush that has to sit on something (checked for floating and buried)"""
    D(b)
    b.prop = True


def check_placement():
    bad = []
    seen = set()
    for b in REG:
        if b.group.startswith(EXEMPT) or getattr(b, "ground", False):
            continue
        for o in clashes(b, b.group):
            key = tuple(sorted((id(b), id(o))))
            if key in seen:
                continue
            seen.add(key)
            # cover may touch cover (a rock against a rock in a formation)
            if b.group in ("rock", "tree", "bush", "boulder") and o.group in ("rock", "tree", "bush", "boulder"):
                continue
            bad.append((b.group, o.group, [round(v) for v in b.bounds], [round(v) for v in o.bounds]))
    return bad


def _inside(poly, x, y):
    n, sgn = len(poly), 0
    for k in range(n):
        (ax, ay), (bx_, by) = poly[k], poly[(k + 1) % n]
        c = (bx_ - ax) * (y - ay) - (by - ay) * (x - ax)
        if abs(c) < 1e-6:
            continue
        if sgn == 0:
            sgn = 1 if c > 0 else -1
        elif (c > 0) != (sgn > 0):
            return False
    return True


def surface(x, y):
    """the ground a structure stands on (None in trench and hatch cells: no terrain there)"""
    if KIND.get((ci(x), ci(y))) == "cut":
        return None
    z = ground(x, y)
    for tri in CHAMFERS:
        if _inside(tri, x, y):
            return max(z, 0)
    return z


def check_ground():
    """structures the ground rises into: somewhere over the footprint the ground is above the
    brush's top (it's buried there) while elsewhere the top shows (stairs through a bank, a
    floor with the hillside poking through). Fully buried brushes (foundations) are fine."""
    bad = []
    for b in REG:
        if b.group.startswith(EXEMPT) or b.group in ("rock", "tree", "bush", "boulder", "ring") or getattr(b, "kind", None) == "ramp":
            continue          # (a CLIP ramp's foot may meet a cross-slope: it's invisible; its steps are checked)
        (ax, ay, az), (bx_, by, bz), (cx_, cy, cz) = b.top3
        n = cross((bx_ - ax, by - ay, bz - az), (cx_ - ax, cy - ay, cz - az))
        if abs(n[2]) < 1e-9:
            continue
        x0, y0, _, x1, y1, _ = b.bounds
        if getattr(b, "tread", None):
            x0, y0, x1, y1 = b.tread
        nx, ny = max(2, int((x1 - x0) // 32) + 1), max(2, int((y1 - y0) // 32) + 1)
        shown = buried = None
        for ix in range(nx):
            for iy in range(ny):
                x = x0 + 2 + (x1 - x0 - 4) * ix / (nx - 1)
                y = y0 + 2 + (y1 - y0 - 4) * iy / (ny - 1)
                if not _inside(b.poly, x, y):
                    continue
                g = surface(x, y)
                if g is None:
                    continue
                t = az - (n[0] * (x - ax) + n[1] * (y - ay)) / n[2]
                if g < t - 1:
                    shown = True
                elif g > t + 8 and (buried is None or g - t > buried[2]):
                    buried = (round(x), round(y), round(g - t))
        if shown and buried:
            bad.append((b.group, [round(v) for v in b.bounds], buried))
    return bad


def point(classname, x, y, z, **keys):
    e = Ent(classname, origin="%d %d %d" % (x, y, z), **keys)
    ents.append(e)
    return e


# ---------------------------------------------------------------------------------------
# layout tables

def cx(i):
    return X0 + CELL * i


def ci(x):
    return int(math.floor((x - X0) / CELL))



# ---------------------------------------------------------------------------------------
# layout tables (north up; the sea along the south and the east, the town climbing north)
#
#   y  3584  hills (backdrop)
#            NW fort ruins (z 384)   hill town terraces (192, 272), the church square (336) and its bell tower   NE quarry path (288)
#   y  1280  stepped streets
#            rail yard (48)   market square + customs house (96)                         the slope up to the headland
#   y  -512  port (0): container yard | cranes | warehouses | old dock canal | warehouses | fishing harbor | headland (256, lighthouse)
#   y -1792  the main quay's edge; the cargo ship moored south of it; the breakwater (SE)
#   y -3584  the open sea (fog, a clip wall)


# (pass 2) made ground: the fuel depot south of the headland (cells, inclusive), the west mole out of the container
# yard and along the harbor's south side, the harbor fort at its end
DEPOT_CELLS = set((i, j) for i in range(24, 29) for j in range(3, 13))
MOLE_CELLS = set((2, j) for j in range(3, 8)) | set((i, 3) for i in range(3, 7))
FORT_CELLS = set((i, j) for i in range(7, 10) for j in (2, 3, 4))
MADE = DEPOT_CELLS | MOLE_CELLS | FORT_CELLS


def sea_cell(i, j):
    """the water: the south sea, the east sea south of the headland, the fishing harbor's basin, the old dock canal"""
    if (i, j) in MADE:
        return False
    if j <= 7 or (i >= 24 and j <= 12) or (20 <= i <= 23 and 8 <= j <= 9) or (i == 14 and 8 <= j <= 11):
        return True
    return i == N - 1 and j <= 12


SEA = set((i, j) for i in range(N) for j in range(N) if sea_cell(i, j))
CANAL = set((14, j) for j in range(8, 12))     # the old dock canal: shallower (floor -144), so steps fit between its crossings
CANAL_Z = -144

# flat pads under places: (name, x0, y0, x1, y1, z)
PADS = [
    ("port_w", -3584, -1792, -256, -512, QUAY_Z),       # the container yard, the cranes, the west warehouses
    ("port_e", 0, -1792, 2304, -512, QUAY_Z),           # the east warehouses and the fishing harbor's quay
    ("rail", -3328, -256, -1536, 768, 48),              # the rail yard
    ("lower", -1280, -256, 1536, 1024, 48),              # the market square and the customs house
    ("hill1", -2816, 1280, 512, 1792, 128),             # the hill town's first terrace
    ("hill2", -1536, 2048, 1024, 2304, 192),            # its second terrace (a street of houses)
    ("church", -1024, 2560, 256, 3072, 240),            # the church square
    ("fort", -3328, 2304, -2304, 3328, 304),            # the fort ruins on the north-west hill
    ("quarry", 1536, 2560, 3072, 3328, 224),            # the quarry path on the north-east hill
    # (pass 2) made ground in the sea and new places on the empty hillsides (z None: the hillside's own height there)
    ("depot", 2304, -3072, 3584, -512, QUAY_Z),         # the fuel depot south of the headland
    ("mole", -3328, -3072, -3072, -1792, QUAY_Z),       # the west mole, out of the container yard...
    ("mole_s", -3072, -3072, -2048, -2816, QUAY_Z),     # ...and along the harbor's south side
    ("seafort", -2048, -3328, -1280, -2560, QUAY_Z),    # the harbor fort at its end
    ("cemetery", -2048, 2560, -1280, 3072, None),       # the cemetery west of the church square
    ("villa", 2304, 1280, 3072, 1792, None),            # the villa and its olive garden on the north-east hill
]
PORT_PADS = ("port_w", "port_e", "depot", "mole", "mole_s", "seafort")
# raised flat with cliff sides, one ramp (x0, y0, x1, y1, z, ramp side): the lighthouse headland
MESAS = [("headland", 2304, -512, 3584, 768, 256, "w")]
# stepped streets: cells filled by a flight of steps between two terraces (i0, j0, i1, j1, the way up, low z, high z)
STEPS = [("market steps", 12, 19, 13, 20, "n", 48, 128),
         ("chapel steps", 10, 22, 11, 23, "n", 128, 192),
         ("church steps", 13, 24, 14, 25, "n", 192, 240)]
# hills in the free terrain: (x, y, height, radius)
HILLS = [(2700, 1500, 140, 700), (-3150, 900, 120, 600), (1900, 2000, 110, 500), (-3150, -100, 60, 400),
         (2100, 400, 90, 420), (-2000, 2500, 100, 420), (600, 2900, 120, 500)]

# streets: thin overlays that follow the ground (width, texture, waypoints)
ROADS = [
    (192, ASPH, [(-3560, -1000), (-2600, -900), (-1700, -660), (-500, -640), (520, -640), (1500, -700), (2200, -900)]),   # the quay road
    (160, COBBLE, [(-200, -560), (-260, -300), (-160, 0), (-100, 320), (-180, 760), (-300, 1100), (-640, 1240)]),       # up from the canal head
    (160, COBBLE, [(-1400, 900), (-900, 1060), (-400, 1200), (200, 1180), (700, 1000), (1300, 860), (1800, 900)]),       # the lower town's high street
    (128, COBBLE, [(-2400, 1250), (-2000, 1150), (-1500, 980)]),
    (160, DIRT, [(1700, 900), (1900, 1400), (2200, 1900), (2400, 2400), (2300, 2700)]),                                 # the cliff road to the quarry path
    (128, DIRT, [(-2200, 1900), (-2500, 2100), (-2700, 2300)]),                                                        # the fort path
    (96, "OUT_GRAVEL", None),                                                                                           # (pass 2) the freight spur's bed
]
# (pass 2) the freight spur: off the rail yard's south siding, down the bank onto the quay road, along the west warehouse
SPUR_PTS = [(-2496, -160), (-2240, -230), (-2000, -380), (-1800, -540), (-1600, -640), (-1350, -660), (-1180, -660)]
ROADS[-1] = (96, "OUT_GRAVEL", SPUR_PTS)

# stair trenches down: (cells x0, y0, x1, y1 in cell units, the way the stairs go DOWN)
TRENCHES = [
    ("culvert", 4, 9, 5, 12, "n"),       # the container yard, down northwards into the storm culvert
    ("west cellars", 11, 10, 12, 13, "s"),   # between the west warehouses, down southwards into their cellars
    ("east cellars", 18, 10, 19, 13, "s"),   # between the east warehouses, down into theirs
    ("market", 10, 14, 11, 18, "n"),     # the market square's west side, down northwards to the sewer
    ("hill", 4, 21, 8, 22, "e"),         # the first terrace, down eastwards to the old reservoir
    ("lighthouse", 25, 13, 26, 17, "s"), # the headland, down southwards to the sea caves
    ("depot", 25, 9, 26, 12, "s"),       # (pass 2) the fuel depot, down southwards to the pump gallery under the tanks
]
# ladder hatches: (i, j): a 96 hole with a ladder, under a small structure
HATCH_KIND = {(4, 15): "shed",          # the rail yard, into the culvert
              (16, 17): "kiosk",        # the lower town, into the sewer
              (14, 15): "kiosk",        # the market square, into the cistern
              (12, 21): "kiosk",        # the first terrace, into the old reservoir
              (27, 15): "shed",         # the headland, into the sea caves
              (22, 14): "shed",         # the slope under the headland, into the smugglers' tunnel
              (8, 25): "chapel"}        # (pass 2) the cemetery chapel, into the crypt
HATCHES = list(HATCH_KIND)

# the level below (floor TUN_Z, ceiling SLAB_TOP): tunnels (name, x0, y0, x1, y1)
TUNNELS = [
    ("culvert", -2752, -768, -2560, 1472),       # the storm culvert: the container yard north under the rail yard
    ("culvert_n", -2752, 1280, -1664, 1472),     # ...and east to the old reservoir under the first terrace
    ("hill_e", -1792, 1600, -1664, 1792),        # the hill trench's foot into the reservoir
    ("sewer", -2560, 512, 1536, 704),            # the old town's sewer, under the lower town
    ("vault_way", 768, 384, 864, 512),           # a grate-floored passage from the sewer to the customs vault (you hear it)
    ("cellar_n", -704, -768, -512, -128),        # the west cellars north to the cistern
    ("cellar_w", -512, -768, -320, -704),        # the cellar link round the canal's head
    ("cellar_link", -512, -704, 256, -512),
    ("cellar_e", 64, -768, 256, -704),
    ("cistern_n", -448, 448, -256, 512),         # the cistern up to the sewer
    ("smuggle_n", 1088, -768, 1280, -64),        # the smugglers' tunnel: the east cellars north,
    ("smuggle_e", 1088, -256, 2624, -64),        # then east under the slope to the sea caves
    ("gallery_n", 3136, -1280, 3328, -448),      # (pass 2) the pump gallery north under the headland's cliff to the sea caves
    ("crypt_way", -1664, 1984, -1536, 2640),     # (pass 2) the crypt's passage south to the old reservoir
]
# the customs vault's escape (as br_valley's vaults): a ladder up its west wall to a crawl 96 over the cistern's floor
ESC_Z = TUN_Z + 96
ESCAPES = [("customs vault", 128, 192, 640, 256, "w", 224)]
# places: (name, x0, y0, x1, y1, style, floor)
PLACES = [
    ("west cellars", -1792, -1280, -320, -768, "cellar", TUN_Z),     # under the west warehouses
    ("east cellars", 64, -1280, 1280, -768, "cellar", TUN_Z),        # under the east warehouses
    ("cistern", -896, -128, 128, 448, "cistern", -384),              # the market's old cistern: columns, a water channel
    ("customs vault", 640, 128, 1024, 384, "vault", TUN_Z),          # under the customs house (tier 5), one grate way in
    ("old reservoir", -1664, 1280, -384, 1984, "cistern", TUN_Z),    # under the first terrace
    ("sea caves", 2560, -448, 3328, 512, "cave", TUN_Z),             # under the lighthouse
    ("pump gallery", 2560, -2048, 3328, -1280, "gallery", TUN_Z),    # (pass 2) under the fuel depot's tanks: pumps, pipes
    ("crypt", -1920, 2624, -1408, 2944, "crypt", TUN_Z),             # (pass 2) under the cemetery chapel
]
PSTYLE = {   # walls, floor, lamp color, lamp texture, sound
    "cave": (ROCK, MUD, "255 190 120", "~SPOTYELLOW", "ambience/drips.wav"),
    "smuggler": (ROCK, MUD, "255 190 120", "~SPOTYELLOW", "ambience/squeeks1.wav"),
    "cellar": ("CSTRIKE_WR4RGH", CONC_F, "255 165 80", "~LIGHT5A", "ambience/drips.wav"),
    "culvert": (CONC, "-0TNNL_FLR1", "235 235 220", "~LIGHT3A", "ambience/waterfall1.wav"),
    "sewer": ("-0TNNL_W13A", "-0TNNL_FLR7", "170 235 190", "~SPOTGREEN", "ambience/drips.wav"),
    "cistern": ("-0TNNL_W12A", "-0TNNL_FLR1B", "170 235 190", "~SPOTGREEN", "ambience/waterfall1.wav"),
    "vault": (CONC, CONC_F, "255 120 100", "~SPOTRED", "ambience/labdrone2.wav"),
    "grate": (CONC, "CSTRIKE_FE2GTNG", "255 120 100", "~SPOTRED", None),
    "sea": (QWALL, SAND, "150 200 255", "~SPOTBLUE", None),
    "gallery": (CONC, CONC_F, "235 235 220", "~LIGHT3A", "ambience/labdrone2.wav"),
    "crypt": ("-0csSandWall", "SandRoad", "255 190 120", "~SPOTYELLOW", "ambience/drips.wav"),
}
TUNNEL_STYLE = {"culvert": "culvert", "culvert_n": "culvert", "hill_e": "sewer", "sewer": "sewer", "vault_way": "grate",
                "cellar_n": "cellar", "cellar_w": "cellar", "cellar_link": "cellar", "cellar_e": "cellar", "cistern_n": "cistern",
                "smuggle_n": "smuggler", "smuggle_e": "smuggler", "gallery_n": "culvert", "crypt_way": "sewer"}


def style_at(x, y):
    """the style of the place (or tunnel) under x, y; outside them by region (the solid rock between)"""
    for (n_, x0, y0, x1, y1, st, fl) in PLACES:
        if x0 <= x < x1 and y0 <= y < y1:
            return st
    for (n_, x0, y0, x1, y1) in TUNNELS:
        if x0 <= x < x1 and y0 <= y < y1:
            return TUNNEL_STYLE.get(n_, "cellar")
    for (n_, x0, y0, x1, y1, _w, _a) in ESCAPES:
        if x0 <= x < x1 and y0 <= y < y1:
            return "grate"
    if (ci(x), ci(y)) in SEA:
        return "sea"
    return "cave" if (x > 2304 or y > 1300) else "cellar"


def zone_style(x, y):
    """rock (caves) or built (the rest): for ceilings"""
    st = style_at(x, y)
    return "cave" if st in ("cave", "smuggler") else st


# ---------------------------------------------------------------------------------------
# the height grid

H = [[0.0] * (N + 1) for _ in range(N + 1)]
FIX = [[False] * (N + 1) for _ in range(N + 1)]


def noise(x, y):
    return (20 * math.sin(x / 610.0 + 1.3) * math.cos(y / 530.0 + 0.4) + 14 * math.sin((x + y) / 380.0)
            + 9 * math.cos((x - 2 * y) / 290.0))


for i in range(N + 1):
    for j in range(N + 1):
        x, y = cx(i), cx(j)
        f = max(0.0, min(1.0, (y + 512) / 3800.0))
        h = noise(x, y) + 40 + 300 * f * f * (3 - 2 * f)          # the hill rises to the north
        for hx, hy, hh, hr in HILLS:
            h += hh * math.exp(-((x - hx) ** 2 + (y - hy) ** 2) / (hr * hr) * 1.6)
        e = min(i, N - j)                                           # (the west and north edges rise: hills at the rim)
        if e <= 4:
            h += (4 - e) * 56
        H[i][j] = h

# quays: every vertex of a water cell at the quay's height (the land beside the water is flat at 0)
for (i, j) in SEA:
    for a in (0, 1):
        for b in (0, 1):
            if 0 <= i + a <= N and 0 <= j + b <= N:
                H[i + a][j + b] = QUAY_Z
                FIX[i + a][j + b] = True


def fix_rect(x0, y0, x1, y1, z):
    for i in range(ci(x0), ci(x1) + 1):
        for j in range(ci(y0), ci(y1) + 1):
            H[i][j] = z
            FIX[i][j] = True


# (pass 2) a pad on the open hillside sits at the hillside's mean height there
PADS = [(n_, x0, y0, x1, y1, z if z is not None else
         int(round(sum(H[i][j] for i in range(ci(x0), ci(x1) + 1) for j in range(ci(y0), ci(y1) + 1)) /
                   ((ci(x1) - ci(x0) + 1) * (ci(y1) - ci(y0) + 1)) / 8.0)) * 8) for (n_, x0, y0, x1, y1, z) in PADS]
PAD_Z = {n_: z for (n_, _a, _b, _c, _d, z) in PADS}
for name, x0, y0, x1, y1, z in PADS:
    fix_rect(x0, y0, x1, y1, z)
for name, i0, j0, i1, j1, d in TRENCHES:
    if not any(x0 <= cx(i0) < x1 and y0 <= cx(j0) < y1 for (_n, x0, y0, x1, y1, _z, _s) in MESAS):
        fix_rect(cx(i0), cx(j0), cx(i1), cx(j1), H[i0][j0])
for (_n, i0, j0, i1, j1, _d, zl, zh) in STEPS:       # (the steps' cells: their low and high ends at the terraces' heights)
    for i in range(i0, i1 + 1):
        H[i][j0], FIX[i][j0] = zl, True
        H[i][j1], FIX[i][j1] = zh, True
for (i, j) in HATCHES:
    _fixed = [H[i + a][j + b] for a in (0, 1) for b in (0, 1) if FIX[i + a][j + b]]
    fix_rect(cx(i), cx(j), cx(i + 1), cx(j + 1), max(_fixed) if _fixed else round(sum(H[i + a][j + b] for a in (0, 1) for b in (0, 1)) / 32) * 8)
# (pass 2) the first terrace stands on a retaining wall over the high street: the street (row 19) is level with the lower
# town (48), the terrace's front row of cells (row 20) a raised flat at 128 with a stone face (as the headland), the
# market steps the way up in the middle and a ramp at either end (the wall's corner vertices left low)
TERRACE_CELLS = {(i, 20): 128 for i in range(8, 17)}
for i in range(8, 18):
    H[i][20], FIX[i][20] = 48, True


def _crest_kick(i, j):
    """one vertex in about seven raised 120-300 (a hash, no beat)"""
    h = ((i * 73856093) ^ (j * 19349663) ^ 0x5bd1e995) & 0xffffff
    return 120 + h % 181 if h % 7 == 0 else 0


# the backdrop: hills on the west and the north (and the east north of the headland); the sea elsewhere
for i in range(N + 1):
    for j in range(N + 1):
        if min(i, j, N - i, N - j) == 0 and not (j == 0 or (i == N and j <= 13)):
            x, y = cx(i), cx(j)
            side_ = 0 if j == N else 1 if i == N else 3
            H[i][j] = (900 + 200 * math.sin(x / 700.0 + y / 900.0 + side_) + 140 * math.cos(y / 400.0 - x / 1300.0)
                       + 110 * math.sin(x / 233.0 + y / 377.0 + 2.1 * side_) + _crest_kick(i, j) - (250 if i == N else 0))
            if i == 0 and 13 <= j <= 15:
                H[i][j] = 300                   # (the rail line's cut in the west)
            FIX[i][j] = True
        elif j == 0 or (i == N and j <= 13):
            H[i][j] = QUAY_Z
            FIX[i][j] = True


def bound_by_fixed():
    """every free vertex within reach of the fixed ones: at most MAXD a cell (8 ways) up or down from any
    pad, quay or trench rim; where two fixed places disagree, the middle"""
    lo = [[-1e9] * (N + 1) for _ in range(N + 1)]
    hi = [[1e9] * (N + 1) for _ in range(N + 1)]
    for i in range(1, N):
        for j in range(1, N):
            if not FIX[i][j]:
                continue
            for a in range(1, N):
                for b in range(1, N):
                    d = max(abs(a - i), abs(b - j))
                    lo[a][b] = max(lo[a][b], H[i][j] - MAXD * d)
                    hi[a][b] = min(hi[a][b], H[i][j] + MAXD * d)
    for i in range(1, N):
        for j in range(1, N):
            if FIX[i][j]:
                continue
            if lo[i][j] > hi[i][j]:
                H[i][j] = (lo[i][j] + hi[i][j]) / 2
            else:
                H[i][j] = min(max(H[i][j], lo[i][j]), hi[i][j])


def relax():
    bound_by_fixed()
    for _ in range(3000):
        changed = False
        for i in range(1, N):
            for j in range(1, N):
                if FIX[i][j]:
                    continue
                nb = []
                for di in (-1, 0, 1):
                    for dj in (-1, 0, 1):
                        if (di or dj):
                            ii, jj = i + di, j + dj
                            if 1 <= ii < N and 1 <= jj < N:
                                nb.append(H[ii][jj])
                lo, hi = max(nb) - MAXD, min(nb) + MAXD
                v = min(max(H[i][j], lo), hi)
                if abs(v - H[i][j]) > 0.01:
                    H[i][j] = v
                    changed = True
        if not changed:
            break


relax()
for i in range(N + 1):
    for j in range(N + 1):
        H[i][j] = round(H[i][j] / 8) * 8

# ---------------------------------------------------------------------------------------
# cells: what each one is

KIND = {}           # (i, j) -> "sea" | "cut" | "steps" | "mesa:<z>" ; default terrain
BLOCKED = []        # footprints kept clear of spawns, crates, trees and rocks
CHAMFERS = []
for c in SEA:
    KIND[c] = "sea"
MESA_Z = {}
for name, x0, y0, x1, y1, z, side in MESAS:
    for i in range(ci(x0), ci(x1)):
        for j in range(ci(y0), ci(y1)):
            KIND[(i, j)] = "mesa:%d" % z
            MESA_Z[(i, j)] = z
for c, z in TERRACE_CELLS.items():
    KIND[c] = "mesa:%d" % z
    MESA_Z[c] = z
TRENCH_CELLS = {}
for name, i0, j0, i1, j1, d in TRENCHES:
    for i in range(i0, i1):
        for j in range(j0, j1):
            KIND[(i, j)] = "cut"
            TRENCH_CELLS[(i, j)] = name
for (i, j) in HATCHES:
    KIND[(i, j)] = "cut"
for (_n, i0, j0, i1, j1, _d, zl, zh) in STEPS:
    for i in range(i0, i1):
        for j in range(j0, j1):
            KIND[(i, j)] = "steps"


def top_of(i, j):
    """the height of a trench's or hatch's rim: the mesa's top on the headland, else the grid"""
    return MESA_Z.get((i, j), H[i][j])


def ground(x, y):
    """surface height at x, y (terrain triangles, pads, the sea floor, the headland's top)"""
    i, j = ci(x), ci(y)
    k = KIND.get((i, j))
    if k == "sea":
        return CANAL_Z if (i, j) in CANAL else SEA_Z
    if k and k.startswith("mesa:"):
        return int(k[5:])
    i, j = min(max(i, 0), N - 1), min(max(j, 0), N - 1)
    fx, fy = (x - cx(i)) / CELL, (y - cx(j)) / CELL
    h00, h10, h01, h11 = H[i][j], H[i + 1][j], H[i][j + 1], H[i + 1][j + 1]
    if fx >= fy:
        return h00 + fx * (h10 - h00) + fy * (h11 - h10)
    return h00 + fy * (h01 - h00) + fx * (h11 - h01)


def pad_at(x, y):
    for name, x0, y0, x1, y1, z in PADS:
        if x0 <= x < x1 and y0 <= y < y1:
            return name
    return None


def cell_tex(i, j, slope):
    if min(i, j, N - 1 - i, N - 1 - j) == 0:
        return RING
    if j == 19 and 8 <= i <= 17:          # (pass 2) the high street under the terrace wall
        return COBBLE
    if (j == 22 and 9 <= i <= 16) or (j == 24 and 11 <= i <= 15):     # the paved banks up to the second terrace and the church
        return PAVE
    if slope > 0.66:
        return ROCK2
    if slope > 0.56:
        return "OUT_DIRT1"
    p = pad_at(cx(i) + 1, cx(j) + 1)
    if p:
        return {"port_w": QUAY, "port_e": QUAY, "rail": "OUT_GRAVEL", "lower": COBBLE, "hill1": COBBLE, "hill2": COBBLE,
                "church": COBBLE, "fort": GRASS2, "quarry": "OUT_GRAVEL", "depot": QUAY, "mole": QUAY, "mole_s": QUAY,
                "seafort": PAVE, "cemetery": GRASS2, "villa": "OUT_GRAVEL"}[p]
    return GRASS2 if slope > 0.3 else GRASS


# ---------------------------------------------------------------------------------------
# the sky box (well inside +/-4096) and the floor under the slab

group("shell")
E = -X0
T = 64
for b in [
    (-E - T, -E - T, SKY_Z, E + T, E + T, SKY_Z + T),
    (-E - T, -E - T, FLOOR_Z - T, E + T, E + T, FLOOR_Z),
    (-E - T, -E - T, FLOOR_Z, -E, E + T, SKY_Z),
    (E, -E - T, FLOOR_Z, E + T, E + T, SKY_Z),
    (-E, -E - T, FLOOR_Z, E, -E, SKY_Z),
    (-E, E, FLOOR_Z, E, E + T, SKY_Z),
]:
    W(box(*b, "SKY"))
# the play edge: invisible walls from the sea floor up to the sky (the backdrop is only to look at; fog over the sea)
for b in [(-PLAY - 16, -PLAY, FLOOR_Z, -PLAY, PLAY, SKY_Z), (PLAY, -PLAY, FLOOR_Z, PLAY + 16, PLAY, SKY_Z),
          (-PLAY - 16, -PLAY - 16, FLOOR_Z, PLAY + 16, -PLAY, SKY_Z), (-PLAY - 16, PLAY, FLOOR_Z, PLAY + 16, PLAY + 16, SKY_Z)]:
    W(box(*b, "CLIP"))

# ---------------------------------------------------------------------------------------
group("terrain")
# terrain: flat cells merged into rectangles, sloped cells as two triangle prisms


def cell_side(i, j):
    """the texture of a cell's sides: quay walls by the water and on the port, rock elsewhere"""
    if pad_at(cx(i) + 1, cx(j) + 1) in PORT_PADS or any((i + a, j + b) in SEA for (a, b) in ((1, 0), (-1, 0), (0, 1), (0, -1))):
        return QWALL
    return ROCK


flat = {}
for i in range(N):
    for j in range(N):
        k = KIND.get((i, j))
        if k in ("sea", "cut", "steps") or (k and k.startswith("mesa:")):
            continue
        hs = (H[i][j], H[i + 1][j], H[i][j + 1], H[i + 1][j + 1])
        rocky = zone_style(cx(i) + 128, cx(j) + 128) == "cave"
        if max(hs) == min(hs):
            flat[(i, j)] = (hs[0], cell_tex(i, j, 0), rocky, cell_side(i, j))
            continue
        p00 = (cx(i), cx(j), H[i][j])
        p10 = (cx(i + 1), cx(j), H[i + 1][j])
        p01 = (cx(i), cx(j + 1), H[i][j + 1])
        p11 = (cx(i + 1), cx(j + 1), H[i + 1][j + 1])
        for tri in ([p00, p10, p11], [p00, p11, p01]):
            n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]))
            slope = math.hypot(n[0], n[1]) / abs(n[2])
            ring_ = min(i, j, N - 1 - i, N - 1 - j) == 0      # (the backdrop at scale 4: out of reach, a sixteenth of the lightmap)
            W(prism(tri, SLAB_TOP, cell_tex(i, j, slope), RING if ring_ else cell_side(i, j), bottom=ROCK if rocky else CEIL,
                    scale=4 if ring_ else 2))

# the headland's top
for (i, j), k in list(KIND.items()):
    if k.startswith("mesa:"):
        if (i, j) in TERRACE_CELLS:      # (the terrace: paved, a stone retaining wall)
            flat[(i, j)] = (int(k[5:]), COBBLE, False, "-0csSandWall")
        else:
            flat[(i, j)] = (int(k[5:]), GRASS2, zone_style(cx(i) + 128, cx(j) + 128) == "cave", ROCK)


def merge_cells(cells):
    """{(i,j): key} -> [(i0, j0, i1, j1, key)] greedy rectangles"""
    left = dict(cells)
    out = []
    for j in range(N):
        for i in range(N):
            if (i, j) not in left:
                continue
            key = left[(i, j)]
            i1 = i
            while (i1 + 1, j) in left and left[(i1 + 1, j)] == key:
                i1 += 1
            j1 = j
            while all((ii, j1 + 1) in left and left[(ii, j1 + 1)] == key for ii in range(i, i1 + 1)):
                j1 += 1
            for ii in range(i, i1 + 1):
                for jj in range(j, j1 + 1):
                    del left[(ii, jj)]
            out.append((i, j, i1 + 1, j1 + 1, key))
    return out


for i0, j0, i1, j1, (z, tex, rocky, side) in merge_cells(flat):      # (the ceiling below: rock over caves)
    W(box(cx(i0), cx(j0), SLAB_TOP, cx(i1), cx(j1), z, side, top=tex, bottom=ROCK if rocky else CEIL, scale=2))


# streets: thin overlays (non-solid, so bots and players walk on the ground under them) cut to the terrain's
# triangles, in one func_illusionary per 512 tile so VIS still culls them
def tri_of(i, j):
    p00 = (cx(i), cx(j), H[i][j])
    p10 = (cx(i + 1), cx(j), H[i + 1][j])
    p01 = (cx(i), cx(j + 1), H[i][j + 1])
    p11 = (cx(i + 1), cx(j + 1), H[i + 1][j + 1])
    return [(p00, p10, p11), (p00, p11, p01)]


def plane_z(t, x, y):
    (ax, ay, az), (bx_, by, bz), (cx_, cy, cz) = t
    n = cross((bx_ - ax, by - ay, bz - az), (cx_ - ax, cy - ay, cz - az))
    return az - (n[0] * (x - ax) + n[1] * (y - ay)) / n[2]


def smooth(pts, step=96.0):
    """a Catmull-Rom curve through the points, sampled about every `step` units"""
    out = []
    P = [pts[0]] + list(pts) + [pts[-1]]
    for k in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[k - 1], P[k], P[k + 1], P[k + 2]
        n = max(1, int(math.hypot(p2[0] - p1[0], p2[1] - p1[1]) / step))
        for t in range(n):
            u = t / n
            out.append(tuple(0.5 * ((2 * p1[a]) + (-p0[a] + p2[a]) * u + (2 * p0[a] - 5 * p1[a] + 4 * p2[a] - p3[a]) * u * u
                                    + (-p0[a] + 3 * p1[a] - 3 * p2[a] + p3[a]) * u * u * u) for a in (0, 1)))
    out.append(tuple(pts[-1]))
    return out


ROADLINES = [(w, tex, smooth(pts)) for w, tex, pts in ROADS]


def near_road(x, y, m=0.0):
    for w, tex, line in ROADLINES:
        r = w / 2 + m
        for (ax, ay), (bx_, by) in zip(line, line[1:]):
            dx, dy = bx_ - ax, by - ay
            L2 = dx * dx + dy * dy or 1.0
            t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / L2))
            if (x - ax - t * dx) ** 2 + (y - ay - t * dy) ** 2 < r * r:
                return True
    return False


ROAD_TILES = {}
road_pieces = 0
for rk, (w, tex, line) in enumerate(ROADLINES):
    lift = 1.0 + 0.75 * (rk % 4)
    cuts = []
    for k in range(len(line)):
        a = line[max(k - 1, 0)]
        b = line[min(k + 1, len(line) - 1)]
        tx, ty = b[0] - a[0], b[1] - a[1]
        L = math.hypot(tx, ty) or 1.0
        nx, ny = -ty / L * w / 2, tx / L * w / 2
        cuts.append(((line[k][0] + nx, line[k][1] + ny), (line[k][0] - nx, line[k][1] - ny)))
    for k in range(len(line) - 1):
        quad = [cuts[k][1], cuts[k + 1][1], cuts[k + 1][0], cuts[k][0]]
        if area(quad) < 0:
            quad = quad[::-1]
        xs_, ys_ = [p[0] for p in quad], [p[1] for p in quad]
        for i in range(ci(min(xs_)), ci(max(xs_)) + 1):
            for j in range(ci(min(ys_)), ci(max(ys_)) + 1):
                if not (1 <= i < N - 1 and 1 <= j < N - 1):
                    continue
                kd = KIND.get((i, j))
                if kd in ("sea", "cut", "steps") or (kd and kd.startswith("mesa:")):
                    continue
                for t in tri_of(i, j):
                    tri2 = [(t[0][0], t[0][1]), (t[1][0], t[1][1]), (t[2][0], t[2][1])]
                    if area(tri2) < 0:
                        tri2 = tri2[::-1]
                    poly = quad
                    for e in range(3):
                        poly = clip(poly, tri2[e], tri2[(e + 1) % 3])
                        if len(poly) < 3:
                            break
                    if len(poly) < 3 or abs(area(poly)) < 400:
                        continue
                    poly = hull(poly)
                    if len(poly) < 3:
                        continue
                    top = [(px, py, plane_z(t, px, py) + lift) for (px, py) in poly]
                    zb = min(q[2] for q in top) - 3
                    tile = (int((poly[0][0] + 4096) // 512), int((poly[0][1] + 4096) // 512))
                    if tile not in ROAD_TILES:
                        e_ = Ent("func_illusionary", zhlt_noclip=1)
                        ROAD_TILES[tile] = e_
                        ents.append(e_)
                    ROAD_TILES[tile].brushes.append(prism(top, zb, tex, "NULL", bottom="NULL", scale=2))
                    road_pieces += 1

# ---------------------------------------------------------------------------------------
# the sea: deep water over the sea floor (the slab's floor in the water's cells, below); the ship's hull keeps it out
SHIP_X0, SHIP_X1, SHIP_Y0, SHIP_Y1 = -2816, -128, -2304, -1792      # (her side against the quay: no gap of water to fall into)      # (the bow's point at the west end)
SHIP_DECK = 96
group("sea")
_wx = sorted({cx(i) for i in range(N + 1)} | {SHIP_X0, SHIP_X1})
_wy = sorted({cx(j) for j in range(N + 1)} | {SHIP_Y0, SHIP_Y1})
_wc = {}
for a in range(len(_wx) - 1):
    for b in range(len(_wy) - 1):
        mx, my = (_wx[a] + _wx[a + 1]) / 2, (_wy[b] + _wy[b + 1]) / 2
        if (ci(mx), ci(my)) in SEA and not (SHIP_X0 <= mx <= SHIP_X1 and SHIP_Y0 <= my <= SHIP_Y1):
            _wc[(a, b)] = 1
_left = dict(_wc)
water_brushes = 0
for b in range(len(_wy) - 1):
    for a in range(len(_wx) - 1):
        if (a, b) not in _left:
            continue
        a1 = a
        while (a1 + 1, b) in _left:
            a1 += 1
        b1 = b
        while all((aa, b1 + 1) in _left for aa in range(a, a1 + 1)):
            b1 += 1
        for aa in range(a, a1 + 1):
            for bb in range(b, b1 + 1):
                del _left[(aa, bb)]
        world.brushes.append(box(_wx[a], _wy[b], SEA_Z, _wx[a1 + 1], _wy[b1 + 1], WATER_Z, WATER, scale=2))
        water_brushes += 1

# ---------------------------------------------------------------------------------------
# connectors between levels (stairs, ladders, ramps): the validator checks that both ends meet a
# floor a player can stand on, with head room, and that the floor goes on past the end
# connectors between levels (stairs, ladders, ramps): the validator checks that both ends meet a
# floor a player can stand on, with head room, and that the floor goes on past the end
CONN = []
OUT = {"n": (0, 1), "s": (0, -1), "e": (1, 0), "w": (-1, 0)}


def connector(kind, name, bottom, bdir, top, tdir):
    """bottom/top: (x, y, feet z) just off each end (18 out: half a player and a bit); bdir/tdir: the way a
    player walks on from there"""
    CONN.append({"kind": kind, "name": name, "group": GROUP, "bottom": [round(v, 1) for v in bottom], "bdir": bdir,
                 "top": [round(v, 1) for v in top], "tdir": tdir})


def stairs(xa, ya, xb, yb, z0, z1, toward, side=CONC, top="OUT_PAVE1", ent=None, name=None, out_top=None, out_bottom=None):
    """steps filling xa..xb, ya..yb, rising from z0 to z1 toward 'n','s','e','w' (as ls_outpost). The last
    step's top is exactly z1 (the first one may be lower than 16). out_top / out_bottom: the way a player
    leaves at that end if it isn't straight on (stairs against a wall that you leave sideways)"""
    n = int(math.ceil((z1 - z0) / 16.0 - 0.01))
    length = (yb - ya) if toward in "ns" else (xb - xa)
    d = length / n
    put = ent.brushes.append if ent else NC
    lo_z = {"n": [(xa, ya, z0), (xb, ya, z0), (xb, yb, z1), (xa, yb, z1)], "s": [(xa, ya, z1), (xb, ya, z1), (xb, yb, z0), (xa, yb, z0)],
            "e": [(xa, ya, z0), (xb, ya, z1), (xb, yb, z1), (xa, yb, z0)], "w": [(xa, ya, z1), (xb, ya, z0), (xb, yb, z0), (xa, yb, z1)]}[toward]
    ramp = prism(lo_z, z0 - 8, "CLIP", "CLIP")
    ramp.kind = "ramp"
    D(ramp)
    mx, my = (xa + xb) / 2, (ya + yb) / 2
    lo = {"n": (mx, ya), "s": (mx, yb), "e": (xa, my), "w": (xb, my)}[toward]
    hi = {"n": (mx, yb), "s": (mx, ya), "e": (xb, my), "w": (xa, my)}[toward]
    up = OUT[toward]
    bd = OUT[out_bottom] if out_bottom else (-up[0], -up[1])
    td = OUT[out_top] if out_top else up

    def off(end, step_c, dd, along):
        # straight on: 24 past the end; sideways: from the end step's middle to 24 past the side
        if along:
            return (end[0] + dd[0] * 18, end[1] + dd[1] * 18)
        half = (xb - xa) / 2 if dd[0] else (yb - ya) / 2
        return (step_c[0] + dd[0] * (half + 18), step_c[1] + dd[1] * (half + 18))
    b_pt = off(lo, (lo[0] + up[0] * d / 2, lo[1] + up[1] * d / 2), bd, bd == (-up[0], -up[1]))
    t_pt = off(hi, (hi[0] - up[0] * d / 2, hi[1] - up[1] * d / 2), td, td == up)
    connector("stairs", name or GROUP, (b_pt[0], b_pt[1], z0), bd, (t_pt[0], t_pt[1], z1), td)
    for i in range(n):
        h = z1 - 16 * (n - 1 - i)
        if toward == "n":
            b = (xa, ya + d * i, z0, xb, yb, h)
            tr = (xa, ya + d * i, xb, ya + d * (i + 1))
        elif toward == "s":
            b = (xa, ya, z0, xb, yb - d * i, h)
            tr = (xa, yb - d * (i + 1), xb, yb - d * i)
        elif toward == "e":
            b = (xa + d * i, ya, z0, xb, yb, h)
            tr = (xa + d * i, ya, xa + d * (i + 1), yb)
        else:
            b = (xa, ya, z0, xb - d * i, yb, h)
            tr = (xb - d * (i + 1), ya, xb - d * i, yb)
        bb = box(*b, side, top=top)
        bb.tread = tr        # the part of this step that shows (the rest is under the next steps)
        put(bb)


# the headland's ramp (west side): three planar pieces folded at the foot's middle, each foot point 4 under its ground
for name, x0, y0, x1, y1, z, side in MESAS:
    group("ramp:" + name)
    ya, yb = 32, 224
    L = 512
    for _ in range(8):
        ga, gc, gb = (ground(x0 - L + 2, yy) for yy in (ya + 2, (ya + yb) / 2, yb - 2))
        L = max(512, (z - (ga + gb) / 2) / 0.55)
    m, a_, c_, b_, n_ = (x0, ya, z), (x0 - L, ya, ga - 4), (x0 - L, (ya + yb) / 2, gc - 4), (x0 - L, yb, gb - 4), (x0, yb, z)
    BLOCKED.append((x0 - L, ya - 32, x0, yb + 32))
    for tri in ([m, a_, c_], [m, c_, n_], [n_, c_, b_]):
        D(prism(tri, SLAB_TOP, "OUT_GRAVEL", ROCK))
    for (r0, r1) in ((ya - 16, ya), (yb, yb + 16)):          # low stone walls along the ramp (the cliff's edge)
        D(prism([(x0 - L + 64, r0, (ga + gb) / 2 + 40), (x0, r0, z + 40), (x0, r1, z + 40), (x0 - L + 64, r1, (ga + gb) / 2 + 40)],
                min(ga, gb) - 16, "-0csSandWall", "-0csSandWall"))
    connector("ramp", "headland ramp", (x0 - L - 18, (ya + yb) / 2, gc), (-1, 0), (x0 + 18, (ya + yb) / 2, z), (1, 0))

# stepped streets: a flight of steps fills the cell between two terraces, a retaining wall either side
for (sname, i0, j0, i1, j1, d, zl, zh) in STEPS:
    group("steps:" + sname)
    x0, y0, x1, y1 = cx(i0), cx(j0), cx(i1), cx(j1)
    W(box(x0, y0, SLAB_TOP, x1, y1, zl, ROCK, top=COBBLE, bottom=CEIL, scale=2))
    stairs(x0 + 16, y0, x1 - 16, y1, zl, zh, d, side="-0csSandWall", top=COBBLE, name="steps:" + sname)
    for (a, c) in ((x0, x0 + 16), (x1 - 16, x1)):
        W(box(a, y0, zl, c, y1, zh + 40, "-0csSandWall", top="SandTrim"))
    BLOCKED.append((x0 - 32, y0 - 64, x1 + 32, y1 + 64))

# ---------------------------------------------------------------------------------------
# underground: the slab under the terrain with tunnels cut out; trenches and hatches
group("slab")

OPEN_RECTS = [(x0, y0, x1, y1, TUN_Z) for _, x0, y0, x1, y1 in TUNNELS] + [(x0, y0, x1, y1, fl) for (_n, x0, y0, x1, y1, _s, fl) in PLACES]
OPEN_RECTS.append((-1536, 576, 1408, 640, TUN_Z - 16))          # the sewer's channel: 16 down (you step out anywhere)
OPEN_RECTS.append((-896, 128, 128, 192, -400))                  # the cistern's water channel
OPEN_RECTS += [(x0, y0, x1, y1, ESC_Z) for (_n, x0, y0, x1, y1, _w, _a) in ESCAPES]
for c, name in TRENCH_CELLS.items():
    OPEN_RECTS.append((cx(c[0]), cx(c[1]), cx(c[0] + 1), cx(c[1] + 1), TUN_Z))
for (i, j) in HATCHES:
    OPEN_RECTS.append((cx(i) + 80, cx(j) + 80, cx(i) + 176, cx(j) + 176, TUN_Z))
    OPEN_RECTS.append((cx(i), cx(j), cx(i + 1), cx(j + 1), TUN_Z))   # the room at the hatch's foot
for i0, j0, i1, j1, _k in merge_cells({c: 1 for c in SEA if c not in CANAL}):    # the water's cells: open from the sea floor up
    OPEN_RECTS.append((cx(i0), cx(j0), cx(i1), cx(j1), SEA_Z))
for i0, j0, i1, j1, _k in merge_cells({c: 1 for c in CANAL}):
    OPEN_RECTS.append((cx(i0), cx(j0), cx(i1), cx(j1), CANAL_Z))

xs = sorted({-E, E} | {r[0] for r in OPEN_RECTS} | {r[2] for r in OPEN_RECTS})
ys = sorted({-E, E} | {r[1] for r in OPEN_RECTS} | {r[3] for r in OPEN_RECTS})


def slab_floor(x, y):
    """the floor below at x, y (the lowest of the open things there), or None in solid rock"""
    fl = [r[4] for r in OPEN_RECTS if r[0] <= x < r[2] and r[1] <= y < r[3]]
    return min(fl) if fl else None


def slab_open(x, y):
    return slab_floor(x, y) is not None


def under_open(x, y):
    """open below and not the sea (a tunnel, a place, a trench's foot)"""
    return slab_open(x, y) and (ci(x), ci(y)) not in SEA


cells = {}
for a in range(len(xs) - 1):
    for b in range(len(ys) - 1):
        mx, my = (xs[a] + xs[a + 1]) / 2, (ys[b] + ys[b + 1]) / 2
        fl_ = slab_floor(mx, my)
        cells[(a, b)] = (fl_, style_at(mx, my) if fl_ is not None else None)
# solid rock: each side faced as the place it faces; the merge key is the four faced looks
_open_st = dict(cells)
for (a, b), (fl_, st_) in list(_open_st.items()):
    if fl_ is None:
        cells[(a, b)] = (None, tuple((_open_st.get(nb) or (None, None))[1] for nb in ((a - 1, b), (a + 1, b), (a, b - 1), (a, b + 1))))
def box_faced(x0, y0, z0, x1, y1, z1, sides, top, bottom, scales):
    """a box with its own texture (and scale) on each side: sides/scales = (west, east, south, north)"""
    b = Brush()
    b.face([(x0, y0, z1), (x1, y0, z1), (x1, y1, z1)], (0, 0, 1), top, 1)
    b.face([(x0, y0, z0), (x1, y0, z0), (x1, y1, z0)], (0, 0, -1), bottom, 1)
    b.face([(x0, y0, z0), (x0, y1, z0), (x0, y0, z1)], (-1, 0, 0), sides[0], scales[0])
    b.face([(x1, y0, z0), (x1, y1, z0), (x1, y0, z1)], (1, 0, 0), sides[1], scales[1])
    b.face([(x0, y0, z0), (x1, y0, z0), (x0, y0, z1)], (0, -1, 0), sides[2], scales[2])
    b.face([(x0, y1, z0), (x1, y1, z0), (x0, y1, z1)], (0, 1, 0), sides[3], scales[3])
    b.bounds = (x0, y0, z0, x1, y1, z1)
    b.poly = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    b.top3 = [(x0, y0, z1), (x1, y0, z1), (x1, y1, z1)]
    return b


ROCKY = ("cave", "smuggler")
# merge on the irregular grid (same greedy idea)
left = dict(cells)
for b in range(len(ys) - 1):
    for a in range(len(xs) - 1):
        if (a, b) not in left:
            continue
        key = left[(a, b)]
        a1 = a
        while (a1 + 1, b) in left and left[(a1 + 1, b)] == key:
            a1 += 1
        b1 = b
        while all((aa, b1 + 1) in left and left[(aa, b1 + 1)] == key for aa in range(a, a1 + 1)):
            b1 += 1
        for aa in range(a, a1 + 1):
            for bb in range(b, b1 + 1):
                del left[(aa, bb)]
        X0b, Y0b, X1b, Y1b = xs[a], ys[b], xs[a1 + 1], ys[b1 + 1]
        fl, st = key
        if fl is not None:
            W(box(X0b, Y0b, FLOOR_Z, X1b, Y1b, fl, PSTYLE[st][0], top=PSTYLE[st][1], scale=2))
        else:           # (walls below at scale 2: a quarter of the lightmap)
            W(box_faced(X0b, Y0b, FLOOR_Z, X1b, Y1b, SLAB_TOP, [PSTYLE[f][0] if f else ROCK for f in st], CEIL, ROCK,
                        [2] * 4))

# trenches: stairs from the tunnel floor up to the pad; railings round the deep part
for name, i0, j0, i1, j1, d in TRENCHES:
    group("trench:" + name)
    x0, y0, x1, y1 = cx(i0), cx(j0), cx(i1), cx(j1)
    # where a place below runs round the trench, a rock wall along its sides (the way in is at its foot)
    if d in "ns":
        sides = [(x0 - 16, (y0 + 256) if d == "s" else y0, x0, y1 if d == "s" else (y1 - 256)), (x1, (y0 + 256) if d == "s" else y0, x1 + 16, y1 if d == "s" else (y1 - 256))]
    else:
        sides = [((x0 + 256) if d == "w" else x0, y0 - 16, x1 if d == "w" else (x1 - 256), y0), ((x0 + 256) if d == "w" else x0, y1, x1 if d == "w" else (x1 - 256), y1 + 16)]
    for (a, b_, c, e) in sides:
        if any(slab_floor(a + (c - a) * f, b_ + (e - b_) * g) is not None for f in (0.1, 0.5, 0.9) for g in (0.5,)):
            W(box(a, b_, TUN_Z - 16, c, e, SLAB_TOP, PSTYLE[style_at((a + c) / 2, (b_ + e) / 2)][0]))
    up = {"s": "n", "n": "s", "e": "w", "w": "e"}[d]
    top_z = top_of(i0, j0)
    # the stairs leave a 256 landing at the bottom end
    if d == "s":
        stairs(x0, y0 + 256, x1, y1, TUN_Z, top_z, up)
    elif d == "n":
        stairs(x0, y0, x1, y1 - 256, TUN_Z, top_z, up)
    elif d == "e":
        stairs(x0, y0, x1 - 256, y1, TUN_Z, top_z, up)
    else:
        stairs(x0 + 256, y0, x1, y1, TUN_Z, top_z, up)
    # railings (64 high: you can't jump over) on the long sides and the bottom end, in pieces;
    # where a building's wall stands beside the trench it is the railing
    RH = 64
    if d in "ns":
        yb = y0 if d == "s" else y1
        rails = [(x0 - 8, y0, x0 + 8, y1), (x1 - 8, y0, x1 + 8, y1), (x0, yb - 8, x1, yb + 8)]
    else:
        xb = x1 if d == "e" else x0
        rails = [(x0, y0 - 8, x1, y0 + 8), (x0, y1 - 8, x1, y1 + 8), (xb - 8, y0, xb + 8, y1)]
    for (a, b_, c, e) in rails:
        n_ = max(1, int(max(c - a, e - b_) // 512))          # (long pieces: fewer brushes; a piece that would hit a wall is left out)
        for k in range(n_):
            if c - a > e - b_:
                piece = box(a + (c - a) * k / n_, b_, top_z, a + (c - a) * (k + 1) / n_, e, top_z + RH, RAIL)
            else:
                piece = box(a, b_ + (e - b_) * k / n_, top_z, c, b_ + (e - b_) * (k + 1) / n_, top_z + RH, RAIL)
            bx0, by0, _, bx1, by1, _ = piece.bounds
            # (the bunker's west wall, built later, stands beside its trench)
            if any(bx0 < r[2] and bx1 > r[0] and by0 < r[3] and by1 > r[1] for r in []):
                continue
            if not clashes(piece):
                W(piece)
    # the way in reads as one from across the field: a portal over the stairs' top end with a lamp
    # under its lintel, and a light at the foot
    # the way in reads as one from across the field: over the stairs' top 256 a roofed housing (concrete
    # trenches) or the mine's timber head-frame (the farm adit, 384 tall); daylight down the stairs, a sign at the foot
    mine = False          # (br_port: every trench under a roofed concrete housing)
    if d in "ns":
        ye = y1 if d == "s" else y0
        hb = (x0, ye - 256, x1, ye) if d == "s" else (x0, ye, x1, ye + 256)
        foot = ((x0 + x1) / 2, (y0 + 128) if d == "s" else (y1 - 128))
        aim = -90 if d == "s" else 90
    else:
        xe = x1 if d == "w" else x0
        hb = (xe - 256, y0, xe, y1) if d == "w" else (xe, y0, xe + 256, y1)
        foot = ((x0 + 128) if d == "w" else (x1 - 128), (y0 + y1) / 2)
        aim = 180 if d == "w" else 0
    ht = 384 if mine else 160
    fr = "OUT_WD" if mine else CONC
    if name == "bunker":         # (its east side is the bunker's wall)
        hb = (hb[0], hb[1], hb[2] - 32, hb[3])
    for (px, py) in ((hb[0] - 16, hb[1] - 16), (hb[2], hb[1] - 16), (hb[0] - 16, hb[3]), (hb[2], hb[3])):
        if name == "bunker" and px > hb[0]:      # (the roof's east edge rests on the bunker's wall)
            continue
        P(box(px, py, top_z - 32, px + 16, py + 16, top_z + ht, fr))
        if mine:     # (pointed caps: nothing to land on up there)
            D(frustum([(px, py), (px + 16, py), (px + 16, py + 16), (px, py + 16)], top_z + ht, top_z + ht + 32, 0.0, fr))
    if not mine:
        D(box(hb[0] - 16, hb[1] - 16, top_z + ht, hb[2] + 16, hb[3] + 16, top_z + ht + 16, fr, top="OUT_ROOF3B"))
    else:           # the adit's housing: a plank roof at 176 under the head-frame
        D(box(hb[0] - 16, hb[1] - 16, top_z + 160, hb[2] + 16, hb[3] + 16, top_z + 176, "OUT_WD", top="OUT_ROOF1B"))
    if not mine:    # concrete trenches lined with concrete (not raw rock), from below ground to the top
        for (a, b_, c, e) in ((x0, y0, x0 + 8, y1), (x1 - 8, y0, x1, y1)) if d in "ns" else ((x0, y0, x1, y0 + 8), (x0, y1 - 8, x1, y1)):
            NC(box(a, b_, SLAB_TOP, c, e, top_z, CONC, scale=2))
    if mine:        # the head-frame's beams and its winding wheel (high up, not in anyone's way)
        for zz in (top_z + 192, top_z + ht - 16):
            NC(box(hb[0] - 16, hb[1] - 16, zz, hb[2] + 16, hb[1], zz + 16, "OUT_WD"))
            NC(box(hb[0] - 16, hb[3], zz, hb[2] + 16, hb[3] + 16, zz + 16, "OUT_WD"))
        wx, wy = (hb[0] + hb[2]) / 2, (hb[1] + hb[3]) / 2
        NC(prism([(wx - 4, wy - 64, top_z + ht - 16), (wx + 4, wy - 64, top_z + ht - 16), (wx + 4, wy + 64, top_z + ht - 16),
                  (wx - 4, wy + 64, top_z + ht - 16)], top_z + ht - 144, "CSTRIKE_ME4METL", "CSTRIKE_ME4METL"))
    point("light", (hb[0] + hb[2]) / 2, (hb[1] + hb[3]) / 2, top_z + (152 if mine else ht - 24), _light="255 215 160 110")   # (under the roof)
    point("light_spot", (hb[0] + hb[2]) / 2, (hb[1] + hb[3]) / 2, top_z + 40, pitch=-45, angles="-45 %d 0" % aim, _cone=40, _cone2=70,
          _light="215 232 255 700")
    point("light", foot[0], foot[1], TUN_Z + 140, _light="215 232 255 160")
    sign = Ent("func_illusionary")
    sign.brushes.append(box(foot[0] - 32, foot[1] - 2, SLAB_TOP - 48, foot[0] + 32, foot[1] + 2, SLAB_TOP - 32, "+0EXIT"))
    ents.append(sign)

# hatches: the cell is solid but for a 96 hole; a ladder on the hole's north wall; over it a small structure
# (HATCH_KIND) with its door on the ladder's side; under it daylight down the shaft and an EXIT sign
def hatch_house(kind, x0, y0, z, hx0, hy0, hx1, hy1):
    mid = (hx0 + hx1) / 2
    if kind == "headframe":     # a mine's timber head-frame over a boarded housing (door on the ladder's side)
        ht = 128
        W(box(hx0 - 16, hy0 - 16, z, hx1 + 16, hy0, z + ht, "OUT_WD"))
        W(box(hx0 - 16, hy0, z, hx0, hy1 + 72, z + ht, "OUT_WD"))
        W(box(hx1, hy0, z, hx1 + 16, hy1 + 72, z + ht, "OUT_WD"))
        W(box(hx0 - 16, hy1 + 56, z, mid - 40, hy1 + 72, z + ht, "OUT_WD"))
        W(box(mid + 40, hy1 + 56, z, hx1 + 16, hy1 + 72, z + ht, "OUT_WD"))
        W(box(mid - 40, hy1 + 56, z + 112, mid + 40, hy1 + 72, z + ht, "OUT_WD"))
        W(box(hx0 - 16, hy0 - 16, z + ht, hx1 + 16, hy1 + 72, z + ht + 16, "OUT_WD", top="OUT_ROOF1B"))
        point("light", mid, hy1 + 28, z + ht - 24, _light="255 220 170 70")
        for (px, py) in ((hx0 - 32, hy0 - 32), (hx1 + 16, hy0 - 32), (hx0 - 32, hy1 + 16), (hx1 + 16, hy1 + 16)):
            P(box(px, py, z - 32, px + 16, py + 16, z + 256, "OUT_WD"))
            D(frustum([(px, py), (px + 16, py), (px + 16, py + 16), (px, py + 16)], z + 256, z + 288, 0.0, "OUT_WD"))
        for yy in (hy0 - 32, hy1 + 16):           # cross beams (above head height, not in anyone's way)
            NC(box(hx0 - 16, yy, z + 240, hx1 + 16, yy + 16, z + 256, "OUT_WD"))
        NC(box((hx0 + hx1) / 2 - 4, hy0 - 16, z + 200, (hx0 + hx1) / 2 + 4, hy1 + 16, z + 248, "CSTRIKE_ME4METL"))   # the wheel
        return
    tex, roof = {"kiosk": ("OUT_WALL3A", "OUT_ROOF2B"), "pump": (CONC, "OUT_ROOF3B"), "shed": ("CSTRIKE_ME2RSTW", "CSTRIKE_ME4METL"),
                 "chapel": ("-0csSandWall", "OUT_ROOF2B")}[kind]
    # walls tight round the hole on three sides, the north wall 56 past the hole with a door: you climb out,
    # step north and leave by the door
    ht = 128 if kind != "pump" else 160
    W(box(hx0 - 16, hy0 - 16, z, hx1 + 16, hy0, z + ht, tex))
    W(box(hx0 - 16, hy0, z, hx0, hy1 + 72, z + ht, tex))
    W(box(hx1, hy0, z, hx1 + 16, hy1 + 72, z + ht, tex))
    W(box(hx0 - 16, hy1 + 56, z, mid - 40, hy1 + 72, z + ht, tex))                 # the north wall, a door in its middle
    W(box(mid + 40, hy1 + 56, z, hx1 + 16, hy1 + 72, z + ht, tex))
    W(box(mid - 40, hy1 + 56, z + 112, mid + 40, hy1 + 72, z + ht, tex))
    W(box(hx0 - 16, hy0 - 16, z + ht, hx1 + 16, hy1 + 72, z + ht + 16, tex, top=roof))
    point("light", mid, hy1 + 28, z + ht - 24, _light="255 220 170 70")
    if kind == "chapel":        # (pass 2) the cemetery chapel: a pitched roof, a little bell gable over the door
        D(prism([(hx0 - 24, hy0 - 24, z + ht + 24), (hx1 + 24, hy0 - 24, z + ht + 24), (hx1 + 24, (hy0 + hy1 + 72) / 2, z + ht + 96),
                 (hx0 - 24, (hy0 + hy1 + 72) / 2, z + ht + 96)], z + ht + 16, roof, tex))
        D(prism([(hx0 - 24, (hy0 + hy1 + 72) / 2, z + ht + 96), (hx1 + 24, (hy0 + hy1 + 72) / 2, z + ht + 96), (hx1 + 24, hy1 + 96, z + ht + 24),
                 (hx0 - 24, hy1 + 96, z + ht + 24)], z + ht + 16, roof, tex))
        D(box(mid - 24, hy1 + 56, z + ht, mid + 24, hy1 + 72, z + ht + 128, tex, top="SandTrim"))
        D(box(mid - 4, hy1 + 60, z + ht + 128, mid + 4, hy1 + 68, z + ht + 176, "SandTrim"))
        D(box(mid - 16, hy1 + 60, z + ht + 148, mid + 16, hy1 + 68, z + ht + 156, "SandTrim"))
    if kind == "pump":          # a pipe out of the pump house into the ground: it's for something
        D(box(hx1 + 16, (hy0 + hy1) / 2 - 12, z + 24, hx1 + 112, (hy0 + hy1) / 2 + 12, z + 48, "CSTRIKE_ME4METL"))
        D(box(hx1 + 96, (hy0 + hy1) / 2 - 12, z - 32, hx1 + 112, (hy0 + hy1) / 2 + 12, z + 24, "CSTRIKE_ME4METL"))


for (i, j) in HATCHES:
    group("hatch:%d,%d" % (i, j))
    x0, y0 = cx(i), cx(j)
    z = top_of(i, j)
    fl = slab_floor(x0 + 128, y0 + 128)
    hx0, hy0, hx1, hy1 = x0 + 80, y0 + 80, x0 + 176, y0 + 176
    sw = PSTYLE[style_at(x0 + 128, y0 + 128)][0]          # the shaft's walls as the room's
    rocky = zone_style(x0 + 128, y0 + 128) == "cave"
    W(box(x0, y0, SLAB_TOP, x0 + 256, hy0, z, sw, top=CONC_F))
    W(box(x0, hy1, SLAB_TOP, x0 + 256, y0 + 256, z, sw, top=CONC_F))
    W(box(x0, hy0, SLAB_TOP, hx0, hy1, z, sw, top=CONC_F))
    W(box(hx1, hy0, SLAB_TOP, x0 + 256, hy1, z, sw, top=CONC_F))
    # the room's ceiling round the shaft (the cell's slab is open, so close it), as the room's ceiling
    for (a, b, c, d) in ((x0, y0, x0 + 256, hy0), (x0, hy1, x0 + 256, y0 + 256), (x0, hy0, hx0, hy1), (hx1, hy0, x0 + 256, hy1)):
        W(box(a, b, SLAB_TOP - 16, c, d, SLAB_TOP, sw, bottom=ROCK if rocky else CEIL))
    lad = Ent("func_wall", rendermode=4, renderamt=255)
    lad.brushes.append(box(hx0 + 16, hy1 - 4, fl, hx1 - 16, hy1, z + 8, "{CSTRIKE_LE6LAD"))
    ents.append(lad)
    fl_ = Ent("func_ladder")
    # (pass 3: the climbable part 40 deep, not 12: bots going down from the door stepped past a thin one into the
    # shaft - the cemetery chapel's crypt shaft and the first terrace's hatch, 4 falls of 500-700 in 33 bench games)
    fl_.brushes.append(box(hx0 + 16, hy1 - 40, fl, hx1 - 16, hy1, z + 8, "AAATRIGGER"))
    ents.append(fl_)
    connector("ladder", "hatch:%d,%d" % (i, j), ((hx0 + hx1) / 2, hy1 - 26, fl), (0, -1), ((hx0 + hx1) / 2, hy1 + 20, z), (0, 1))
    hatch_house(HATCH_KIND[(i, j)], x0, y0, z, hx0, hy0, hx1, hy1)
    # daylight down the shaft (you see the way out from two rooms away), a pool of light at its foot, a sign
    point("light_spot", (hx0 + hx1) / 2, (hy0 + hy1) / 2, SLAB_TOP - 24, pitch=-90, angles="-90 0 0", _cone=40, _cone2=70,
          _light="215 232 255 900")
    sign = Ent("func_illusionary")
    sign.brushes.append(box((hx0 + hx1) / 2 - 32, hy0 - 4, SLAB_TOP - 48, (hx0 + hx1) / 2 + 32, hy0, SLAB_TOP - 32, "+0EXIT"))
    ents.append(sign)
def wall(x0, y0, x1, y1, z0, z1, tex, openings, along):
    """a wall box x0..x1, y0..y1 from z0 to z1 with openings [(centre, width, zlo, zhi)]
    along 'x' or 'y'"""
    a0, a1 = (x0, x1) if along == "x" else (y0, y1)
    cuts = sorted((c - w / 2, c + w / 2, lo, hi) for c, w, lo, hi in openings)
    pos = a0
    for s, e, lo, hi in cuts:
        if s > pos:
            seg(x0, y0, x1, y1, along, pos, s, z0, z1, tex)
        if lo > z0:
            seg(x0, y0, x1, y1, along, s, e, z0, lo, tex)
        if hi < z1:
            seg(x0, y0, x1, y1, along, s, e, hi, z1, tex)
        pos = e
    if pos < a1:
        seg(x0, y0, x1, y1, along, pos, a1, z0, z1, tex)


def seg(x0, y0, x1, y1, along, a, b, z0, z1, tex):
    if b - a < 1 or z1 - z0 < 1:
        return
    if along == "x":
        W(box(a, y0, z0, b, y1, z1, tex))
    else:
        W(box(x0, a, z0, x1, b, z1, tex))


def building(x0, y0, x1, y1, z, floors=1, fh=160, wt=16, tex="OUT_WALL1A", inner=None, roof=None,
             doors=(), windows=True, roof_access=False, floor_tex="CSTRIKE_FJ2DOCK", light=True, updoors=(),
             roof_gaps=(), stairs_east=False, step_run=22):
    """updoors: [(floor, side, centre, width)] doorways on upper floors (to bridges); roof_gaps:
    [(side, centre, width)] openings in the roof's parapet (to bridges, ladders, or a drop of at most
    176 to the ground); stairs_east: the first flight along the east wall instead of the west"""
    keep = GROUP
    group("bld:%d,%d" % (x0, y0))
    roof = roof or ("OUT_ROOF2B", "OUT_ROOF3B", "OUT_ROOF1B")[(int(x0) // 64 + int(y0) // 64) % 3]
    top = _building(x0, y0, x1, y1, z, floors, fh, wt, tex, inner, roof, doors, windows, roof_access, floor_tex, light,
                    updoors, roof_gaps, stairs_east, step_run)
    group(keep)
    return top


def _building(x0, y0, x1, y1, z, floors, fh, wt, tex, inner, roof, doors, windows, roof_access, floor_tex, light,
              updoors, roof_gaps, stairs_east=False, step_run=22):
    """a box building: doors [(side, offset from the side's middle)] 128 wide; floors joined by
    stairs along the west wall rising north; roof_access puts stairs from the top floor onto
    the roof (parapet 40)"""
    BLOCKED.append((x0 - 32, y0 - 32, x1 + 32, y1 + 32))
    inner = inner or tex
    top = z + floors * fh
    for f in range(floors):
        fz = z + f * fh
        fz1 = fz + fh
        op = {"n": [], "s": [], "e": [], "w": []}
        if f == 0:
            for side, off in doors:
                mid = (x0 + x1) / 2 if side in "ns" else (y0 + y1) / 2
                op[side].append((mid + off, 128, fz, fz + 128))
        for (uf, side, c, w) in updoors:
            if uf == f:
                op[side].append((c, w, fz, fz + 112))
        if windows:
            for side in "nsew":
                a0, a1 = (x0, x1) if side in "ns" else (y0, y1)
                for c in range(int(a0) + 96, int(a1) - 64, 192):
                    if all(abs(c - o[0]) > 128 for o in op[side]):
                        op[side].append((c, 64, fz + 56, fz + 112))
        wall(x0, y1 - wt, x1, y1, fz, fz1, tex, op["n"], "x")
        wall(x0, y0, x1, y0 + wt, fz, fz1, tex, op["s"], "x")
        wall(x0, y0 + wt, x0 + wt, y1 - wt, fz, fz1, tex, op["w"], "y")
        wall(x1 - wt, y0 + wt, x1, y1 - wt, fz, fz1, tex, op["e"], "y")
    # floors / roof with a stair hole over each flight; flights switch back: from the ground
    # floor along the west wall rising north, the next along the east wall rising south, ...
    run = int(fh / 16) * step_run      # (br_port: step_run, steeper for the ship's deck house: room at the flights' ends)
    sy0 = y0 + wt + 64
    sy1 = sy0 + run
    levels = floors if roof_access else floors - 1
    assert levels == 0 or (sy1 < y1 - wt - 32 and x1 - x0 >= 288), ("building too small", x0, y0, x1, y1)

    def west(f):
        return (f % 2 == 0) != stairs_east

    def flight_x(f):
        return (x0 + wt, x0 + wt + 112) if west(f) else (x1 - wt - 112, x1 - wt)

    for f in range(1, floors + 1):
        fz = z + f * fh
        t, btm = (roof if f == floors else floor_tex), "CSTRIKE_ME1CLNG"
        if f <= levels:
            hx0, hx1 = flight_x(f - 1)
            W(box(x0, y0, fz - 16, x1, sy0, fz, tex, top=t, bottom=btm))
            W(box(x0, sy1, fz - 16, x1, y1, fz, tex, top=t, bottom=btm))
            W(box(hx1, sy0, fz - 16, x1, sy1, fz, tex, top=t, bottom=btm))
            W(box(x0, sy0, fz - 16, hx0, sy1, fz, tex, top=t, bottom=btm))
        else:
            W(box(x0, y0, fz - 16, x1, y1, fz, tex, top=t, bottom=btm))
    for f in range(levels):
        fz = z + f * fh
        fx0, fx1 = flight_x(f)
        # a rail beside the stairwell upstairs (stops walking into the hole), open at the top end
        if f % 2 == 0:
            stairs(fx0, sy0, fx1, sy1, fz, fz + fh, "n", side="OUT_WD", top="CSTRIKE_FJ2DOCK")
            rx = (fx1, fx1 + 8) if west(f) else (fx0 - 8, fx0)
            W(box(rx[0], sy0, fz + fh, rx[1], sy1 - 64, fz + fh + 40, RAIL))
            W(box(fx0, sy0 - 8, fz + fh, fx1, sy0, fz + fh + 40, RAIL))      # and across the hole's far end
        else:
            stairs(fx0, sy0, fx1, sy1, fz, fz + fh, "s", side="OUT_WD", top="CSTRIKE_FJ2DOCK")
            rx = (fx1, fx1 + 8) if west(f) else (fx0 - 8, fx0)
            W(box(rx[0], sy0 + 64, fz + fh, rx[1], sy1, fz + fh + 40, RAIL))
            W(box(fx0, sy1, fz + fh, fx1, sy1 + 8, fz + fh + 40, RAIL))
    if roof_access:
        gaps = {"n": [], "s": [], "e": [], "w": []}
        for (side, c, w) in roof_gaps:
            gaps[side].append((c, w, top, top + PARAPET))
        wall(x0, y0, x1, y0 + 8, top, top + PARAPET, tex, gaps["s"], "x")
        wall(x0, y1 - 8, x1, y1, top, top + PARAPET, tex, gaps["n"], "x")
        wall(x0, y0 + 8, x0 + 8, y1 - 8, top, top + PARAPET, tex, gaps["w"], "y")
        wall(x1 - 8, y0 + 8, x1, y1 - 8, top, top + PARAPET, tex, gaps["e"], "y")
    W(box(x0 + wt, y0 + wt, z, x1 - wt, y1 - wt, z + 4, floor_tex))      # (v6: 4 up, over the road overlays under it)
    # furniture: a table and a crate in the ground floor's free corners (cover inside, and it's lived in)
    flx = flight_x(0) if levels else None
    placed = 0
    for (cx_, cy_, sx_, sy_) in ((x0 + wt, y0 + wt, 1, 1), (x1 - wt, y0 + wt, -1, 1), (x0 + wt, y1 - wt, 1, -1), (x1 - wt, y1 - wt, -1, -1)):
        if placed >= 2:
            break
        w_, d_ = (96, 48) if placed == 0 else (48, 48)
        bx0, bx1 = sorted((cx_ + sx_ * 24, cx_ + sx_ * (24 + w_)))
        by0, by1 = sorted((cy_ + sy_ * 24, cy_ + sy_ * (24 + d_)))
        near_door = False
        for (side, off) in doors:
            mid = (x0 + x1) / 2 + off if side in "ns" else (y0 + y1) / 2 + off
            if side == "n" and sy_ < 0 and abs((bx0 + bx1) / 2 - mid) < 200: near_door = True
            if side == "s" and sy_ > 0 and abs((bx0 + bx1) / 2 - mid) < 200: near_door = True
            if side == "w" and sx_ > 0 and abs((by0 + by1) / 2 - mid) < 200: near_door = True
            if side == "e" and sx_ < 0 and abs((by0 + by1) / 2 - mid) < 200: near_door = True
        in_stairs = flx is not None and bx0 < flx[1] + 48 and bx1 > flx[0] - 48 and by0 < sy1 + 64 and by1 > sy0 - 96
        if near_door or in_stairs or x1 - x0 < 320 or y1 - y0 < 256:
            continue
        if placed == 0:
            P(box(bx0, by0, z + 1, bx1, by1, z + 40, "OUT_WD", top="CSTRIKE_FJ2DOCK"))
        else:
            P(box(bx0, by0, z + 1, bx1, by1, z + 49, "MltryCrteSd", top="MltryCrteTp"))
        placed += 1
    if light:
        for f in range(floors):
            point("light", (x0 + x1) / 2, (y0 + y1) / 2, z + f * fh + fh - 40, _light="255 230 190 110")
    return top


def crate(x, y, z, s=64, h=None, big=False):
    """a crate (a prop); left out where it would stand in something else (br_port: a warehouse's stairs, a column)"""
    h = h or s
    b = box(x, y, z, x + s, y + s, z + h, "SandCrtLrgSd" if big else "MltryCrteSd", top="SandCrtLrgTp" if big else "MltryCrteTp")
    if clashes(b):
        return False
    P(b)
    return True


def sandbags(xa, ya, xb, yb, z, h=48):
    P(box(xa, ya, z, xb, yb, z + h, "OUT_SNBAG", top="OUT_SNBAGB"))


def ladder(x0, y0, x1, y1, z0, z1, face, top_z=None, name=None, bottom_z=None):
    """a visible ladder (func_wall) and the climbable volume (func_ladder); face = the side
    a climber stands on: n/s/e/w. top_z: the floor you step off onto at the top, on the side
    away from the climber (default 8 under the ladder's top); bottom_z: the floor at its foot"""
    f = OUT[face]
    lx, ly = (x0 + x1) / 2, (y0 + y1) / 2
    ht = ((x1 - x0) if f[0] else (y1 - y0)) / 2
    connector("ladder", name or GROUP, (lx + f[0] * (ht + 20), ly + f[1] * (ht + 20), z0 if bottom_z is None else bottom_z), f,
              (lx - f[0] * (ht + 20), ly - f[1] * (ht + 20), z1 - 8 if top_z is None else top_z), (-f[0], -f[1]))
    lad = Ent("func_wall", rendermode=4, renderamt=255)
    lad.brushes.append(box(x0, y0, z0, x1, y1, z1, "{CSTRIKE_LE6LAD"))
    register(lad.brushes[-1])
    lad.brushes[-1].kind = "ladder"
    ents.append(lad)
    fl = Ent("func_ladder")
    pad = {"n": (0, 0, 0, 8), "s": (0, -8, 0, 0), "e": (0, 0, 8, 0), "w": (-8, 0, 0, 0)}[face]
    fl.brushes.append(box(x0 + pad[0], y0 + pad[1], z0, x1 + pad[2], y1 + pad[3], z1, "AAATRIGGER"))
    ents.append(fl)
def walkway(name, x0, y0, x1, y1, z, along):
    """a plank deck with its top at z and railings on its long sides (along 'x' or 'y')"""
    keep = GROUP
    group("link:" + name)
    D(box(x0, y0, z - 16, x1, y1, z, WOOD, top=PLANK))
    BLOCKED.append((x0 - 16, y0 - 16, x1 + 16, y1 + 16))
    if along == "x":
        connector("walkway", "link:" + name, (x0 - 18, (y0 + y1) / 2, z), (-1, 0), (x1 + 18, (y0 + y1) / 2, z), (1, 0))
    else:
        connector("walkway", "link:" + name, ((x0 + x1) / 2, y0 - 18, z), (0, -1), ((x0 + x1) / 2, y1 + 18, z), (0, 1))
    if along == "x":
        D(box(x0, y0 - 8, z, x1, y0, z + 40, RAIL))
        D(box(x0, y1, z, x1, y1 + 8, z + 40, RAIL))
    else:
        D(box(x0 - 8, y0, z, x0, y1, z + 40, RAIL))
        D(box(x1, y0, z, x1 + 8, y1, z + 40, RAIL))
    group(keep)
def stair_scaffold(x0, y0, z0, z1, flights, step=20, name="scaffold", top_rails=()):
    """switchback stairs in an open steel scaffold: two 96-wide columns side by side (x0..x0+192), flights along
    y, a landing at each end; flight 0 rises north in the west column from y0+96, the next south in the east one...
    returns the top landing's box. Every landing below the top has a rail round its open sides; the top one on the
    sides in top_rails ("n"/"s"/"e"/"w": not where you step off it)"""
    rise = (z1 - z0) / flights
    n = int(round(rise / 16))
    L = n * step
    land = None
    for k in range(flights):
        za, zb = z0 + rise * k, z0 + rise * (k + 1)
        col = (x0, x0 + 96) if k % 2 == 0 else (x0 + 96, x0 + 192)
        if k % 2 == 0:
            stairs(col[0], y0 + 96, col[1], y0 + 96 + L, za, zb, "n", side=RAIL, top="CSTRIKE_FE2GTNG", name="%s %d" % (name, k))
            land = (x0, y0 + 96 + L, x0 + 192, y0 + 192 + L, zb)
            D(prism([(col[0] - 8, y0 + 96, za + 40), (col[0], y0 + 96, za + 40), (col[0], y0 + 96 + L, zb + 40), (col[0] - 8, y0 + 96 + L, zb + 40)],
                    za, RAIL, RAIL))
        else:
            stairs(col[0], y0 + 96, col[1], y0 + 96 + L, za, zb, "s", side=RAIL, top="CSTRIKE_FE2GTNG", name="%s %d" % (name, k))
            land = (x0, y0, x0 + 192, y0 + 96, zb)
            D(prism([(col[1], y0 + 96, zb + 40), (col[1] + 8, y0 + 96, zb + 40), (col[1] + 8, y0 + 96 + L, za + 40), (col[1], y0 + 96 + L, za + 40)],
                    za, RAIL, RAIL))
        D(box(land[0], land[1], zb - 16, land[2], land[3], zb, RAIL, top="CSTRIKE_FE2GTNG"))
        # (pass 3) rails round the landing's open sides: the bench sims had bots walk off the landings' open ends
        # turning the switchback (the crane stairs: 6 falls of ~450 in 23 games); the flights meet the side facing them
        far = "s" if k % 2 else "n"
        sides = (far, "w", "e") if k < flights - 1 else top_rails
        lx0, ly0, lx1, ly1 = land[0], land[1], land[2], land[3]
        ry0, ry1 = ly0, ly1
        if far in sides:
            fy = ly0 if far == "s" else ly1 - 8
            D(box(lx0, fy, zb, lx1, fy + 8, zb + 40, RAIL))
            ry0, ry1 = (ly0 + 8, ly1) if far == "s" else (ly0, ly1 - 8)
        if "w" in sides:
            D(box(lx0, ry0, zb, lx0 + 8, ry1, zb + 40, RAIL))
        if "e" in sides:
            D(box(lx1 - 8, ry0, zb, lx1, ry1, zb + 40, RAIL))
    for (px, py) in ((x0 - 8, y0), (x0 + 184, y0), (x0 - 8, y0 + 184 + L), (x0 + 184, y0 + 184 + L)):
        D(box(px, py, min(ground(px, py), ground(px + 8, py + 8)) - 16, px + 8, py + 8, z1, RAIL))
    D(box(x0 + 92, y0 + 96, z0, x0 + 100, y0 + 96 + L, z1 + 40, RAIL))      # (br_port: the spine between the flights)
    BLOCKED.append((x0 - 32, y0 - 32, x0 + 224, y0 + 224 + L))
    return land
def slope_deck(xa, xb, ya, yb, za, zb, tex=WOOD, toptex=PLANK, rails=True):
    """a deck along x from xa (top za) to xb (top zb), ya..yb wide, in pieces of <=128 (each 16 thick
    under its low end), railings 40 high on both long sides"""
    n = max(1, int(math.ceil(abs(xb - xa) / 128.0)))
    for k in range(n):
        x0_, x1_ = xa + (xb - xa) * k / n, xa + (xb - xa) * (k + 1) / n
        z0_, z1_ = za + (zb - za) * k / n, za + (zb - za) * (k + 1) / n
        lo_, hi_ = (x0_, x1_) if x0_ < x1_ else (x1_, x0_)
        zl, zh = (z0_, z1_) if x0_ < x1_ else (z1_, z0_)
        D(prism([(lo_, ya, zl), (hi_, ya, zh), (hi_, yb, zh), (lo_, yb, zl)], min(zl, zh) - 16, tex, tex, bottom=tex, topscale=1))
        if rails:
            for (r0, r1) in ((ya - 8, ya), (yb, yb + 8)):
                D(prism([(lo_, r0, zl + 40), (hi_, r0, zh + 40), (hi_, r1, zh + 40), (lo_, r1, zl + 40)], min(zl, zh) - 16, RAIL, RAIL))


LOOT = []      # (x, y, z, tier, table)
WEAP = []      # (x, y, z, table, tier)
DROP_HIGH = []  # (x, y, z): br_drop markers on the high layer (decks, roofs, booms): truly high, a gun beside each


def plate(x0, y0, x1, y1, z0, z1, holes, tex, top=None, bottom=None, put=None, scale=1):
    """a slab x0..x1, y0..y1 from z0 to z1 with rectangular holes [(x0, y0, x1, y1)] cut out (greedy rectangles)"""
    put = put or W
    xs_ = sorted({x0, x1} | {h[0] for h in holes if x0 < h[0] < x1} | {h[2] for h in holes if x0 < h[2] < x1})
    ys_ = sorted({y0, y1} | {h[1] for h in holes if y0 < h[1] < y1} | {h[3] for h in holes if y0 < h[3] < y1})
    left = {}
    for a in range(len(xs_) - 1):
        for b in range(len(ys_) - 1):
            mx, my = (xs_[a] + xs_[a + 1]) / 2, (ys_[b] + ys_[b + 1]) / 2
            if not any(h[0] <= mx <= h[2] and h[1] <= my <= h[3] for h in holes):
                left[(a, b)] = 1
    for b in range(len(ys_) - 1):
        for a in range(len(xs_) - 1):
            if (a, b) not in left:
                continue
            a1 = a
            while (a1 + 1, b) in left:
                a1 += 1
            b1 = b
            while all((aa, b1 + 1) in left for aa in range(a, a1 + 1)):
                b1 += 1
            for aa in range(a, a1 + 1):
                for bb in range(b, b1 + 1):
                    del left[(aa, bb)]
            put(box(xs_[a], ys_[b], z0, xs_[a1 + 1], ys_[b1 + 1], z1, tex, top=top, bottom=bottom, scale=scale))


def lamp(x, y, z, h=176, color="255 196 140", bright=120, arm=(24, 0)):
    """a street lamp: a post, an arm and a lit head, the light under the head (clear of the post)"""
    NC(box(x - 4, y - 4, z - 8, x + 4, y + 4, z + h, STEEL))
    hx, hy = x + arm[0], y + arm[1]
    head = Ent("func_illusionary")
    head.brushes.append(box(min(x, hx) - 4, min(y, hy) - 4, z + h, max(x, hx) + 4, max(y, hy) + 4, z + h + 6, STEEL))
    head.brushes.append(box(hx - 10, hy - 10, z + h - 8, hx + 10, hy + 10, z + h, "~LIGHT3A"))
    ents.append(head)
    point("light", hx, hy, z + h - 28, _light="%s %d" % (color, bright))


def water_ladder(x, y, face, name, top=QUAY_Z, width=48):
    """a ladder up a quay wall (or a hull, a mole) out of the water: from the sea floor to the top, the climber
    in the water on the `face` side; returns False if something stands there"""
    f = OUT[face]
    hw = width / 2
    # (1 off the wall: a ladder flush on a world wall z-fights with it)
    if face in "ns":
        lb = (x - hw, y - 5 if face == "s" else y + 1, x + hw, y - 1 if face == "s" else y + 5)
    else:
        lb = (x - 5 if face == "w" else x + 1, y - hw, x - 1 if face == "w" else x + 5, y + hw)
    # (the room the climber needs in the water and on top, from the ladder's outer face out: not into what it's on)
    if face == "s":
        room_w, room_t = (lb[0] - 8, lb[1] - 48, lb[2] + 8, lb[1]), (lb[0] - 8, lb[3], lb[2] + 8, lb[3] + 48)
    elif face == "n":
        room_w, room_t = (lb[0] - 8, lb[3], lb[2] + 8, lb[3] + 48), (lb[0] - 8, lb[1] - 48, lb[2] + 8, lb[1])
    elif face == "e":
        room_w, room_t = (lb[2], lb[1] - 8, lb[2] + 48, lb[3] + 8), (lb[0] - 48, lb[1] - 8, lb[0], lb[3] + 8)
    else:
        room_w, room_t = (lb[0] - 48, lb[1] - 8, lb[0], lb[3] + 8), (lb[2], lb[1] - 8, lb[2] + 48, lb[3] + 8)
    zb = ground(x + f[0] * 40, y + f[1] * 40)
    room_w = box(room_w[0], room_w[1], zb + 8, room_w[2], room_w[3], top - 8, "NULL")
    room_t = box(room_t[0], room_t[1], top + 1, room_t[2], room_t[3], top + 72, "NULL")
    if clashes(room_w, grp="ladder-room") or clashes(room_t, grp="ladder-room"):
        if os.environ.get("DEBUG_LADDERS"):
            print("  ladder %s blocked by %s" % (name, [(o.group, [round(v) for v in o.bounds]) for o in clashes(room_w, grp="ladder-room") + clashes(room_t, grp="ladder-room")][:3]))
        return False
    ladder(lb[0], lb[1], lb[2], lb[3], zb, top + 24, face, top_z=top, bottom_z=zb, name=name)
    return True


# --- the quays: every edge between the port's flat ground and the water gets ladders out (about every 576) and
# bollards; found from the cells (the main quay, the canal's sides and head, the fishing harbor's basin)
group("quay")
QEDGES = []          # (x0, y0, x1, y1, face): the wall's line and the side the water is on
for (i, j) in sorted(SEA):
    if not (1 <= i <= N - 2 and 1 <= j <= N - 2):
        continue
    for (di, dj, face) in ((0, 1, "s"), (0, -1, "n"), (1, 0, "w"), (-1, 0, "e")):
        nb = (i + di, j + dj)
        if nb in SEA or KIND.get(nb, "").startswith("mesa") or not (1 <= nb[0] <= N - 2 and 1 <= nb[1] <= N - 2):
            continue
        if KIND.get(nb) in ("cut", "steps") or pad_at(cx(nb[0]) + 1, cx(nb[1]) + 1) not in PORT_PADS:
            continue
        if face == "s":
            QEDGES.append((cx(i), cx(j + 1), cx(i + 1), cx(j + 1), face))
        elif face == "n":
            QEDGES.append((cx(i), cx(j), cx(i + 1), cx(j), face))
        elif face == "w":
            QEDGES.append((cx(i + 1), cx(j), cx(i + 1), cx(j + 1), face))
        else:
            QEDGES.append((cx(i), cx(j), cx(i), cx(j + 1), face))
# join collinear neighbors into runs
RUNS = []
for e in sorted(QEDGES, key=lambda e: (e[4], e[1] if e[1] == e[3] else e[0], e[0] if e[1] == e[3] else e[1])):
    if RUNS and RUNS[-1][4] == e[4] and ((e[1] == e[3] == RUNS[-1][1] and e[0] == RUNS[-1][2]) or
                                         (e[0] == e[2] == RUNS[-1][0] and e[1] == RUNS[-1][3])):
        RUNS[-1] = (RUNS[-1][0], RUNS[-1][1], e[2], e[3], e[4])
    else:
        RUNS.append(e)
LATER_LADDERS = []   # (the quays' ladders go in after the bridges, the ship's gangways and the jetties stand)

# --- the old dock canal's two crossings: a swing bridge (steel, on a pivot pier) and a stone footbridge
group("bridge:swing")
D(box(-288, -1504, -24, 32, -1312, 0, STEEL, top=DECK))
D(box(-256, -1472, SEA_Z, 0, -1344, -24, CONC))         # (the pivot's stone footing fills the canal: nothing to swim under)
for (a, b) in ((-1512, -1504), (-1312, -1304)):
    D(box(-288, a, 0, 32, b, 40, RAIL))
group("bridge:stone")
D(box(-288, -1056, -24, 32, -928, 0, "SandCCrete", top=PAVE))
for (a, b) in ((-1064, -1056), (-928, -920)):
    D(box(-288, a, 0, 32, b, 40, "SandCCrete", top="SandTrim"))
D(box(-256, -1056, SEA_Z, 0, -928, -24, "SandCCrete"))      # (a causeway under the footbridge)

# --- the cranes: two gantry cranes on rails along the apron, the boom out over the ship (walkable, z 448), the cab
# on the boom (tier 4), a switchback stair up the east side and a ladder up the pylon under the backreach
CRANE_LEGS_Y = (-1640, -1288)
HR = 56          # (railings up high: 56, over a standing jump (the bench sim saw bots jump 40-high ones off a crane and roofs), under the eye
BOOM_Z = 448
CRANES = [("A", -2240), ("B", -1280)]
for (cn, cxx) in CRANES:
    group("crane:" + cn)
    for lx in (cxx - 192, cxx + 192):
        for ly in CRANE_LEGS_Y:
            P(box(lx - 24, ly - 24, 0, lx + 24, ly + 24, 416, CRANE, top=STEEL))
            NC(box(lx - 40, ly - 32, 0, lx + 40, ly + 32, 24, STEEL))          # (the bogie on the rail)
        D(box(lx - 24, CRANE_LEGS_Y[0] + 24, 384, lx + 24, CRANE_LEGS_Y[1] - 24, 416, CRANE))
        for k in range(2):                                                  # (diagonal braces, out of reach)
            NC(box(lx - 6, CRANE_LEGS_Y[0] + 24, 200 + 96 * k, lx + 6, CRANE_LEGS_Y[1] - 24, 212 + 96 * k, CRANE))
    for ly in CRANE_LEGS_Y:
        D(box(cxx - 168, ly - 24, 384, cxx + 168, ly + 24, 416, CRANE))
    # the machinery deck over the portal (nothing to be stuck on up there), the boom out south over the ship
    MD = (cxx - 216, CRANE_LEGS_Y[0] - 24, cxx + 224, CRANE_LEGS_Y[1] + 24)
    D(box(MD[0], MD[1], 416, MD[2], MD[3], BOOM_Z, CRANE, top="CSTRIKE_FE2GTNG"))
    BY0, BY1 = SHIP_Y0 - 256, MD[1]
    D(box(cxx - 48, BY0, BOOM_Z - 16, cxx + 48, BY1, BOOM_Z, CRANE, top="CSTRIKE_FE2GTNG"))
    NC(box(cxx - 40, BY0, BOOM_Z - 64, cxx + 40, BY1, BOOM_Z - 16, CRANE))          # (the boom's girder)
    CAB = (cxx - 112, -1600, cxx + 112, -1408)
    D(box(cxx - 56, BY0, BOOM_Z, cxx - 48, BY1, BOOM_Z + HR, RAIL))
    D(box(cxx + 48, BY0, BOOM_Z, cxx + 56, BY1, BOOM_Z + HR, RAIL))
    D(box(cxx - 48, BY0, BOOM_Z, cxx + 48, BY0 + 8, BOOM_Z + HR, RAIL))
    # the deck's rails: open to the boom (south), the stair's landing (east, its south end) and the ladder (north)
    D(box(MD[0], MD[1], BOOM_Z, MD[0] + 8, MD[3], BOOM_Z + HR, RAIL))
    D(box(MD[0] + 8, MD[1], BOOM_Z, cxx - 56, MD[1] + 8, BOOM_Z + HR, RAIL))
    # (pass 3: on to the deck's corner - a 96 gap was left there, a drop to the quay beside the stair's landing; the
    # bench sims had bots fall through it from the deck)
    D(box(cxx + 56, MD[1], BOOM_Z, MD[2], MD[1] + 8, BOOM_Z + HR, RAIL))
    D(box(MD[2] - 8, -1584, BOOM_Z, MD[2], MD[3], BOOM_Z + HR, RAIL))
    D(box(MD[0] + 8, MD[3] - 8, BOOM_Z, cxx - 32, MD[3], BOOM_Z + HR, RAIL))
    D(box(cxx + 32, MD[3] - 8, BOOM_Z, MD[2] - 8, MD[3], BOOM_Z + HR, RAIL))
    # the cab: a house on the boom, doors north and south where the boom runs through
    wall(CAB[0], CAB[1], CAB[2], CAB[1] + 16, BOOM_Z, BOOM_Z + 128, CRANE, [(cxx, 96, BOOM_Z, BOOM_Z + 104)], "x")
    wall(CAB[0], CAB[3] - 16, CAB[2], CAB[3], BOOM_Z, BOOM_Z + 128, CRANE, [(cxx, 96, BOOM_Z, BOOM_Z + 104)], "x")
    wall(CAB[0], CAB[1] + 16, CAB[0] + 16, CAB[3] - 16, BOOM_Z, BOOM_Z + 128, CRANE, [(-1504, 96, BOOM_Z + 48, BOOM_Z + 100)], "y")
    wall(CAB[2] - 16, CAB[1] + 16, CAB[2], CAB[3] - 16, BOOM_Z, BOOM_Z + 128, CRANE, [(-1504, 96, BOOM_Z + 48, BOOM_Z + 100)], "y")
    D(box(CAB[0] - 8, CAB[1] - 8, BOOM_Z + 128, CAB[2] + 8, CAB[3] + 8, BOOM_Z + 144, CRANE, top=STEEL))
    point("light", cxx, -1504, BOOM_Z + 100, _light="255 210 150 90")
    LOOT.append((cxx + 80, -1504, BOOM_Z + 8, 4, "default"))
    WEAP.append((cxx - 80, -1504, BOOM_Z + 8, "snipers" if cn == "A" else "rifles", 4))
    DROP_HIGH.append((cxx, -1900, BOOM_Z))
    WEAP.append((cxx, -1960, BOOM_Z + 8, "pistols", 2))
    # the stair up the east side (a switchback scaffold), a walkway across to the boom
    sx0 = cxx + 232
    stair_scaffold(sx0, -1688, 0, BOOM_Z, 4, step=20, name="crane %s stairs" % cn, top_rails=("s", "e"))
    D(box(sx0 - 8, -1688, BOOM_Z, sx0, MD[1], BOOM_Z + 40, RAIL))      # (the top landing's west side south of the deck, over its corner post)
    connector("walkway", "crane %s deck" % cn, (sx0 + 96, -1640, BOOM_Z), (1, 0), (cxx + 120, -1640, BOOM_Z), (-1, 0))
    # the pylon under the backreach, a ladder up its north face onto the boom's end
    P(box(cxx - 32, CRANE_LEGS_Y[1] - 24, 0, cxx + 32, CRANE_LEGS_Y[1] + 24, 416, CRANE))
    ladder(cxx - 24, MD[3], cxx + 24, MD[3] + 4, 0, BOOM_Z + 24, "n", top_z=BOOM_Z, name="crane %s ladder" % cn)
    point("light", cxx, BY0 + 64, BOOM_Z - 96, _light="255 120 90 60")         # (the red lamp under the boom's tip)
    BLOCKED.append((cxx - 240, CRANE_LEGS_Y[0] - 48, sx0 + 216, CRANE_LEGS_Y[1] + 48))
RAIL_STRIPS = []
for ly in CRANE_LEGS_Y:          # the crane rails along the apron (flush strips, nothing to trip on; one entity a 768 piece)
    for (a, b) in ((-2720, -1600), (-1536, -296), (40, 1216)):      # (pass 2: where the cranes run, not under the containers)
        for k in range(int(math.ceil((b - a) / 768.0))):
            p0, p1 = a + k * 768, min(b, a + (k + 1) * 768)
            rail = Ent("func_illusionary")
            RAIL_STRIPS.append((p0, ly - 36, p1, ly + 36))
            rail.brushes.append(box(p0, ly - 36, 0.5, p1, ly - 28, 2, STEEL))
            rail.brushes.append(box(p0, ly + 28, 0.5, p1, ly + 36, 2, STEEL))
            ents.append(rail)

# --- the cargo ship: moored south of the main quay (the bow west). Hull from the sea floor, the main deck at 96 with
# three hatchways down into the holds (z -288), a scuttle and a ladder in each hold, the companionway stair down
# into the third hold, the engine room and its strongroom (tier 5) aft, the deck house over it (the bridge at 352,
# the roof at 480), two gangways from the quay and two pilot ladders up the seaward side
group("ship")
SXB = SHIP_X0 + 384                    # (the bow's base)
SYC = (SHIP_Y0 + SHIP_Y1) / 2
HOLD_Z = -288
HOLDS = [("hold 1", SXB, -1792), ("hold 2", -1760, -1152), ("hold 3", -1120, -576)]
ENGINE = (-544, -160)
BULKHEADS = [-1792, -1152, -576]
GANGWAYS = [(-1952, -1664), (-896, -608)]       # (stairs x0..x1 on the quay; the landing and the plank east of x1)
PILOTS = [-1984, -1088, -352]          # (the third by the stern: the ledge along the side ends in a flight up to each)
# the bow: a solid block to the deck, square on the quay side (a sharp wedge of water against the quay wall made the
# compiler's hulls ambiguous) and raked on the seaward side, a bulwark round its edge
BOW = [(SXB, SHIP_Y0), (SHIP_X0, SYC + 64), (SHIP_X0, SHIP_Y1), (SXB, SHIP_Y1)]
D(prism([(px, py, SHIP_DECK) for (px, py) in BOW], SEA_Z, HULL, HULL, scale=2))
_dx, _dy = SHIP_X0 - SXB, SYC + 64 - SHIP_Y0
_L = math.hypot(_dx, _dy)
_nx, _ny = _dy / _L * 16, -_dx / _L * 16          # (inward, toward the deck)
if _ny < 0:
    _nx, _ny = -_nx, -_ny
D(prism([(px, py, SHIP_DECK + 40) for (px, py) in hull([(SXB, SHIP_Y0), (SHIP_X0, SYC + 64), (SHIP_X0 + _nx, SYC + 64 + _ny), (SXB + _nx, SHIP_Y0 + _ny)])],
        SHIP_DECK, HULL, HULL))
D(box(SHIP_X0, SYC + 64, SHIP_DECK, SHIP_X0 + 16, SHIP_Y1 - 32, SHIP_DECK + 40, HULL))
D(box(SHIP_X0, SHIP_Y1 - 32, SHIP_DECK, SXB, SHIP_Y1, SHIP_DECK + 40, HULL))
# the hull: bottom, sides (bulwarks 40 over the deck but where the gangways and pilot ladders come in), the stern
W(box(SXB, SHIP_Y0, SEA_Z, SHIP_X1, SHIP_Y1, HOLD_Z, HULL, top=DECK, scale=2))
W(box(SXB, SHIP_Y0, HOLD_Z, SHIP_X1, SHIP_Y0 + 32, SHIP_DECK, HULL, scale=2))
W(box(SXB, SHIP_Y1 - 32, HOLD_Z, SHIP_X1, SHIP_Y1, SHIP_DECK, HULL, scale=2))
W(box(SHIP_X1 - 32, SHIP_Y0 + 32, HOLD_Z, SHIP_X1, SHIP_Y1 - 32, SHIP_DECK, HULL, scale=2))
for (y0_, gaps) in ((SHIP_Y0, [(c - 56, c + 56) for c in PILOTS]), (SHIP_Y1 - 32, list(GANGWAYS and [(g[1], g[1] + 96) for g in GANGWAYS]))):
    xa = SXB
    for (g0, g1) in sorted(gaps) + [(SHIP_X1, SHIP_X1)]:
        if g0 > xa:
            D(box(xa, y0_, SHIP_DECK, g0, y0_ + 32, SHIP_DECK + 40, HULL))
        xa = g1
D(box(SHIP_X1 - 32, SHIP_Y0 + 32, SHIP_DECK, SHIP_X1, SHIP_Y1 - 32, SHIP_DECK + 40, HULL))
# bulkheads with a doorway each (the holds and the engine room are one space below, three ladders and a stair up)
for bx_ in BULKHEADS:
    wall(bx_, SHIP_Y0 + 32, bx_ + 32, SHIP_Y1 - 32, HOLD_Z, SHIP_DECK - 16, HULL, [(SYC, 128, HOLD_Z, HOLD_Z + 128)], "y")
# hatchways, scuttles and the companionway's opening in the deck
HATCHWAYS = [(-2304, -1920), (-1648, -1264), (-1024, -800)]
HY0, HY1 = SYC - 96, SYC + 96
SCUTTLES = [(SXB, SYC + 96, SXB + 64, SYC + 160), (-1760, SYC + 96, -1696, SYC + 160), (-1120, SYC + 96, -1056, SYC + 160)]   # (beside the doorways, not in them)
COMP = (-800, SHIP_Y0 + 32, -608, SHIP_Y0 + 128)
holes = [(a, HY0, b, HY1) for (a, b) in HATCHWAYS] + SCUTTLES + [COMP]


def _deck(b):
    """the deck: the ground the deck house and the rest stand on (a floor, left out of the overlap check)"""
    W(b)
    b.ground = True


plate(SXB, SHIP_Y0 + 32, SHIP_X1 - 32, SHIP_Y1 - 32, SHIP_DECK - 16, SHIP_DECK, holes, HULL, top=DECK, bottom=HULL, put=_deck)
for (a, b) in HATCHWAYS:          # coamings (48: you don't walk in by mistake)
    D(box(a - 16, HY0 - 16, SHIP_DECK, b + 16, HY0, SHIP_DECK + 48, HULL, top=STEEL))
    D(box(a - 16, HY1, SHIP_DECK, b + 16, HY1 + 16, SHIP_DECK + 48, HULL, top=STEEL))
    D(box(a - 16, HY0, SHIP_DECK, a, HY1, SHIP_DECK + 48, HULL, top=STEEL))
    D(box(b, HY0, SHIP_DECK, b + 16, HY1, SHIP_DECK + 48, HULL, top=STEEL))
D(box(COMP[0] - 8, COMP[3], SHIP_DECK, COMP[2], COMP[3] + 8, SHIP_DECK + 40, RAIL))      # rails round the stair's opening
D(box(COMP[0] - 8, COMP[1], SHIP_DECK, COMP[0], COMP[3], SHIP_DECK + 40, RAIL))
for (sx_, sy0_, sx1_, sy1_) in SCUTTLES:          # a ladder up each hold's west wall, out through its scuttle
    ladder(sx_, SYC + 104, sx_ + 4, SYC + 152, HOLD_Z, SHIP_DECK + 24, "e", top_z=SHIP_DECK, bottom_z=HOLD_Z, name="ship scuttle %d" % sx_)
stairs(-1056, SHIP_Y0 + 32, -608, SHIP_Y0 + 128, HOLD_Z, SHIP_DECK, "e", side=HULL, top="CSTRIKE_FE2GTNG", name="trench:ship")
D(prism([(-1056, SHIP_Y0 + 128, HOLD_Z + 40), (-608, SHIP_Y0 + 128, SHIP_DECK + 40), (-608, SHIP_Y0 + 136, SHIP_DECK + 40),
         (-1056, SHIP_Y0 + 136, HOLD_Z + 40)], HOLD_Z, RAIL, RAIL))
# the engine room (engines, a work bench) and the strongroom in its north-east corner: two doors off the engine room
for (a, b) in ((-512, -416), (-336, -240)):
    P(box(a, SHIP_Y0 + 64, HOLD_Z, b, SHIP_Y0 + 192, HOLD_Z + 128, "CSTRIKE_ME2RSTW", top=STEEL))
STRONG = (-352, SYC + 96, -192, SHIP_Y1 - 32)
wall(STRONG[0] - 16, STRONG[1], STRONG[0], STRONG[3], HOLD_Z, SHIP_DECK - 16, "CSTRIKE_WR4CCVT", [((STRONG[1] + STRONG[3]) / 2, 64, HOLD_Z, HOLD_Z + 112)], "y")
wall(STRONG[0] - 16, STRONG[1] - 16, SHIP_X1 - 32, STRONG[1], HOLD_Z, SHIP_DECK - 16, "CSTRIKE_WR4CCVT", [(-256, 64, HOLD_Z, HOLD_Z + 112)], "x")
LOOT += [(-2200, SYC + 140, HOLD_Z + 8, 3, "default"), (-1500, SYC - 140, HOLD_Z + 8, 3, "default"), (-850, SYC + 140, HOLD_Z + 8, 3, "default"),
         (-272, STRONG[1] + 48, HOLD_Z + 8, 5, "default")]
WEAP += [(-1600, SYC + 120, HOLD_Z + 8, "smgs", 3), (-460, SYC + 40, HOLD_Z + 8, "smgs", 3), (-232, STRONG[3] - 40, HOLD_Z + 8, "rifles", 5)]
for (hn, a, b) in HOLDS:
    for k in range(2):
        lx_ = a + (b - a) * (0.3 + 0.4 * k)
        point("light", lx_, SYC, SHIP_DECK - 64, _light="255 176 110 150")
point("light", -352, SYC - 64, HOLD_Z + 220, _light="255 150 90 170")
point("light", -272, (STRONG[1] + STRONG[3]) / 2, HOLD_Z + 180, _light="255 120 100 160")
point("ambient_generic", -352, SYC, HOLD_Z + 96, message="ambience/dronemachine1.wav", health=4, spawnflags=4, pitch=90)
# cargo in the holds: crates to hide behind
for (x, y) in [(-2350, SYC - 200), (-2050, SYC + 150), (-1700, SYC - 150), (-1250, SYC + 160), (-960, SYC + 170)]:
    crate(x, y, HOLD_Z, 64, big=True)
# the deck house (aft): three decks over the engine room, the bridge on top (z 352), the roof (480); its stairs inside,
# a ladder down its back (the roof's second way down)
DH = (-544, SYC - 160, -224, SYC + 160)
building(DH[0], DH[1], DH[2], DH[3], SHIP_DECK, floors=3, fh=128, step_run=17, tex="OUT_WALL6", doors=[("s", 0)], roof_access=True,
         roof_gaps=[("e", SYC, 64)], floor_tex="CSTRIKE_FE2SQRS")
ladder(DH[2], SYC - 24, DH[2] + 4, SYC + 24, SHIP_DECK, SHIP_DECK + 384 + 24, "e", top_z=SHIP_DECK + 384, name="deck house ladder")
LOOT.append((-300, SYC + 80, SHIP_DECK + 256 + 8, 4, "default"))
WEAP += [(-300, SYC - 80, SHIP_DECK + 256 + 8, "rifles", 4), (-300, SYC - 100, SHIP_DECK + 384 + 8, "snipers", 4)]
DROP_HIGH.append((-300, SYC - 40, SHIP_DECK + 384))
NC(box(-264, SYC + 120, SHIP_DECK + 384, -248, SYC + 136, SHIP_DECK + 560, STEEL))        # (the mast and its lamp)
point("light", -256, SYC + 100, SHIP_DECK + 540, _light="255 255 230 80")
# gangways: stairs along the quay's edge up to a landing at the deck's height, a plank over the gap
group("ship:gangways")
for (g0, g1) in GANGWAYS:
    stairs(g0, -1784, g1, -1704, 0, SHIP_DECK, "e", side=WOOD, top=PLANK, name="gangway %d" % g0)
    D(box(g1, -1784, 0, g1 + 96, -1704, SHIP_DECK, WOOD, top=PLANK))
    D(box(g1, SHIP_Y1, SHIP_DECK - 16, g1 + 96, -1784, SHIP_DECK, WOOD, top=PLANK))
    for (a, b) in ((g1 - 8, g1), (g1 + 96, g1 + 104)):
        D(box(a, SHIP_Y1, SHIP_DECK, b, -1784, SHIP_DECK + 40, RAIL))
    D(prism([(g0, -1704, 40), (g1, -1704, SHIP_DECK + 40), (g1, -1696, SHIP_DECK + 40), (g0, -1696, 40)], 0, RAIL, RAIL))
    D(box(g1 + 96, -1784, SHIP_DECK, g1 + 104, -1696, SHIP_DECK + 40, RAIL))
    connector("walkway", "gangway plank %d" % g0, (g1 + 48, -1720, SHIP_DECK), (0, 1), (g1 + 48, SHIP_Y1 - 50, SHIP_DECK), (0, -1))
    BLOCKED.append((g0 - 32, -1800, g1 + 128, -1680))
group("ship")
for c in PILOTS:
    LATER_LADDERS.append((c, SHIP_Y0, "s", "pilot ladder %d" % c, SHIP_DECK))
BLOCKED.append((SHIP_X0 - 64, SHIP_Y0 - 64, SHIP_X1 + 64, SHIP_Y1 + 64))
point("ambient_generic", -1400, -2400, 200, message="ambience/rd_shipshorn.wav", health=6, spawnflags=4, pitch=100)

# --- the fishing harbor: two jetties into the basin, a boat by each, the fish market's open hall, net sheds
group("fishing")
for (jx0, jx1) in ((1600, 1696), (1920, 2016)):
    D(box(jx0, -1664, SEA_Z, jx1, -1280, 0, CONC, top=PLANK))       # (solid to the sea floor: nothing to swim under)
    LATER_LADDERS.append(((jx0 + jx1) / 2, -1664, "s", "jetty ladder %d" % jx0, 0))
    connector("walkway", "jetty %d" % jx0, ((jx0 + jx1) / 2, -1262, 0), (0, 1), ((jx0 + jx1) / 2, -1640, 0), (0, -1))
BLOCKED.append((1560, -1700, 2180, -1260))
# the fish market: an open hall on posts (roof 176: a drop you walk away from)
FM = (1536, -1152, 2048, -864)
for px in (FM[0], (FM[0] + FM[2]) / 2 - 12, FM[2] - 24):
    for py in (FM[1], FM[3] - 24):
        P(box(px, py, 0, px + 24, py + 24, 160, WOOD))
D(box(FM[0] - 16, FM[1] - 16, 160, FM[2] + 16, FM[3] + 16, 176, WOOD, top="OUT_ROOF1B"))
for (tx, ty) in ((1640, -1040), (1840, -1040), (1720, -960)):
    P(box(tx, ty, 0, tx + 128, ty + 48, 40, WOOD, top=PLANK))
point("light", 1792, -1008, 140, _light="255 205 150 120")
BLOCKED.append((FM[0] - 32, FM[1] - 32, FM[2] + 32, FM[3] + 32))
LOOT.append((1780, -900, 8, 2, "default"))
building(1856, -768, 2176, -576, 0, floors=1, tex="CSTRIKE_ME2RSTW", doors=[("w", 0)], roof="CSTRIKE_ME4METL")
LOOT.append((2000, -680, 8, 2, "default"))
WEAP.append((1700, -700, 8, "smgs", 2))

# --- the breakwater (pass 2): an arm west from the fuel depot's quay, a beacon on its tip (the old mole down the basin's
# east side is the depot's quay now)
group("breakwater")
ARM = (1408, -2944, 2304, -2816)
D(box(ARM[0], ARM[1], SEA_Z, ARM[2], ARM[3], 0, CONC, top=PAVE, scale=2))
# (a parapet on the sea side, gaps where the ladders come up)
wall(ARM[0] + 128, ARM[1], ARM[2] - 64, ARM[1] + 32, 0, 48, CONC, [(x_, 96, 0, 48) for x_ in (1600, 1950)], "x")
P(box(ARM[0], ARM[1], 0, ARM[0] + 96, ARM[3], 160, "OUT_WALL6", top=CONC))
D(frustum([(ARM[0], ARM[1]), (ARM[0] + 96, ARM[1]), (ARM[0] + 96, ARM[3]), (ARM[0], ARM[3])], 160, 288, 0.0, "OUT_WALL6"))      # (a pointed cap)
lampb = Ent("func_illusionary")
lampb.brushes.append(box(ARM[0] + 96, ARM[1] + 48, 120, ARM[0] + 104, ARM[1] + 80, 152, "~SPOTRED"))
ents.append(lampb)
point("light", ARM[0] + 140, ARM[1] + 64, 136, _light="255 80 60 120")
connector("walkway", "breakwater", (ARM[2] + 18, (ARM[1] + ARM[3]) / 2, 0), (1, 0), (ARM[0] + 200, (ARM[1] + ARM[3]) / 2, 0), (-1, 0))
LATER_LADDERS += [(x_, ARM[3], "n", "arm ladder n %d" % x_, 0) for x_ in (1650, 2050)] + \
                 [(x_, ARM[1], "s", "arm ladder s %d" % x_, 0) for x_ in (1600, 1950)] + \
                 [(-256, -848, "e", "canal ladder w", 0), (0, -848, "w", "canal ladder e", 0)]
LOOT.append((ARM[0] + 200, (ARM[1] + ARM[3]) / 2, 8, 2, "default"))
WEAP.append((2120, -2880, 8, "snipers", 2))
point("ambient_generic", 2000, -2900, 64, message="ambience/rd_waves.wav", health=5, spawnflags=4, pitch=100)
BLOCKED.append((ARM[0] - 64, ARM[1] - 64, ARM[2], ARM[3] + 64))


def house(x0, y0, x1, y1, z, **kw):
    """building(), and a roof with stairs up gets a ladder down outside later (its second way down)"""
    doors_ = [d for d, _o in kw.get("doors", ())]
    if "w" in doors_ and "e" not in doors_ and "s" not in doors_ and "n" not in doors_:
        kw["stairs_east"] = True
    top = building(x0, y0, x1, y1, z, **kw)
    if kw.get("roof_access"):
        ROOF_PTS.append(((x0 + x1) / 2, (y0 + y1) / 2, top, tuple(doors_)))
    return top


ROOF_PTS = []        # (x, y, z): roofs that get a ladder from the ground (their second way down)
# --- the warehouses along the quay: two floors and a flat roof (stairs inside, a ladder outside); their cellars below
group("poi:warehouses")
WAREHOUSES = [(-1792, -1184, -1088, -768, "CSTRIKE_WB6PLN1"), (-704, -1184, -320, -768, "OUT_WALL3A"),
              (128, -1184, 704, -768, "CSTRIKE_WB6PLN3"), (1088, -1184, 1472, -768, "OUT_WALL5A")]
for k, (x0, y0, x1, y1, tex) in enumerate(WAREHOUSES):
    gaps = []
    if k == 1:
        gaps = [("e", -1008, 96)]
    if k == 2:
        gaps = [("w", -1008, 96)]
    house(x0, y0, x1, y1, 0, floors=2, fh=160, tex=tex, doors=[("s", -64), ("n", 64)], roof_access=True, roof_gaps=gaps,
          floor_tex=CONC_F, roof="OUT_ROOF3B", stairs_east=(k == 1))
    for (px, py) in (((x0 + x1) / 2 - 140, (y0 + y1) / 2 + 40), ((x0 + x1) / 2 + 120, (y0 + y1) / 2 - 60)):
        crate(px, py, 4, 64, big=True)
    LOOT.append(((x0 + x1) / 2 + 40, (y0 + y1) / 2 + 100, 168, 3 if k in (0, 2) else 2, "default"))
    if k in (0, 3):
        WEAP.append(((x0 + x1) / 2 - 60, (y0 + y1) / 2 - 120, 12, "smgs", 2))
# a skybridge between the two warehouses either side of the canal, at their roofs (z 320)
walkway("canal skybridge", -320, -1056, 128, -960, 320, "x")
WEAP.append((-1380, -900, 328, "rifles", 3))

# --- the container yard (south-west): rows of containers 1-3 high, touching end to end; a ladder up each one that
# stands higher than the one before it (from the ground or the lower one's top); the tops are a walk you drop off
group("poi:containers")
CLEN = 288                 # (24-foot boxes: two to a row between the culvert's trench and the quay's west end)
CBLOCKS = [(-3456, -1664, 2, [(2, 3), (1, 2)]),        # (pass 2: 128 back from the quay's edge, the way onto the west mole)
           (-3456, -1088, 2, [(2, 3), (1, 3)]),
           (-2496, -1120, 2, [(2, 3), (3, 2)])]
cont_k = 0
for (bx0_, by0_, nrows, rows) in CBLOCKS:
    for r, heights in enumerate(rows):
        y = by0_ + r * 224
        prev = 0
        for c, hgt in enumerate(heights):
            x = bx0_ + c * CLEN
            for lvl in range(hgt):
                tex = CONTAINER[(cont_k * 7 + lvl * 3 + r) % len(CONTAINER)]
                P(box(x, y, 96 * lvl, x + CLEN, y + 96, 96 * lvl + 96, tex, top=STEEL, scale=1))
                cont_k += 1
            if hgt > prev:              # a ladder on this container's west face, from the ground or the lower top
                if c == 0:
                    ladder(x - 4, y + 24, x, y + 72, 0, 96 * hgt + 24, "w", top_z=96 * hgt, name="container %d,%d" % (x, y))
                else:
                    pass
            prev = hgt
        BLOCKED.append((bx0_ - 48, y - 32, bx0_ + CLEN * len(heights) + 32, y + 128))
# (a ladder between two containers in a row would stand inside the lower one: those tops are reached from the
# row's west end, the higher ones by a ladder on their south face from the alley)
for (bx0_, by0_, nrows, rows) in CBLOCKS:
    for r, heights in enumerate(rows):
        y = by0_ + r * 224
        for c, hgt in enumerate(heights):
            x = bx0_ + c * CLEN
            if c > 0 and hgt > heights[c - 1]:
                ladder(x + 120, y - 4, x + 168, y, 0, 96 * hgt + 24, "s", top_z=96 * hgt, name="container s %d,%d" % (x, y))
    LOOT.append((bx0_ + CLEN + 100, by0_ + 48, 96 * max(rows[0]) + 8, 3, "default"))
WEAP.append((-3456 + CLEN + 240, -1664 + 48, 296, "pistols", 2))
WEAP += [(-3000, -1300, 8, "smgs", 2), (-2240, -1000, 8, "pistols", 1)]
# loose crates on the port's open concrete (tier 1-2: the port is where many land)
LOOT += [(-3200, -1600, 8, 1, "default"), (-2000, -1500, 8, 2, "default"), (-600, -1450, 8, 1, "default"), (400, -1600, 8, 2, "default"),
         (1200, -1450, 8, 1, "default"), (2400, -2000, 8, 1, "default"), (-1300, -560, 8, 1, "default"), (900, -640, 8, 2, "default")]
point("ambient_generic", -2900, -1500, 64, message="ambience/rd_waves.wav", health=3, spawnflags=4, pitch=100)

# --- the rail yard (z 48): three sidings ending at buffer stops, wagons (box cars with a roof ladder, flat cars with
# crates), the signal box (two floors, a roof), the line going off west into a boarded tunnel
group("poi:rail")
Z = 48
TRACKS = [-160, 288, 576]
rails_e = Ent("func_illusionary")
for ty in TRACKS:
    for o in (-36, 28):
        rails_e.brushes.append(box(-3584, ty + o, Z + 0.5, -1952, ty + o + 8, Z + 4, STEEL))
    P(box(-1952, ty - 64, Z, -1920, ty + 64, Z + 48, STEEL, top=CRANE))           # the buffer stop
    BLOCKED.append((-1984, ty - 96, -1888, ty + 96))
ents.append(rails_e)
WAGONS = [(-3264, -160, "box"), (-2496, -160, "flat"), (-3392, 288, "flat"), (-2368, 288, "box"), (-3328, 576, "flat"), (-2560, 576, "flat")]
for (wx, wy, kind) in WAGONS:
    if kind == "box":
        P(box(wx, wy - 56, Z, wx + 384, wy + 56, Z + 168, "CSTRIKE_ME2RSTW", top=STEEL))
        ladder(wx - 4, wy - 24, wx, wy + 24, Z, Z + 168 + 24, "w", top_z=Z + 168, name="wagon %d,%d" % (wx, wy))
    else:
        P(box(wx, wy - 56, Z, wx + 384, wy + 56, Z + 40, WOOD, top=PLANK))
        crate(wx + 48, wy - 40, Z + 40, 80)
        crate(wx + 240, wy - 32, Z + 40, 64)
    BLOCKED.append((wx - 48, wy - 88, wx + 416, wy + 88))
LOOT += [(-2400, -60, Z + 8, 2, "default"), (-3100, 450, Z + 8, 1, "default")]
WEAP += [(-2900, 120, Z + 8, "smgs", 2)]
WEAP.append((-2240, 296, Z + 176, "pistols", 1))
house(-1888, -224, -1536, 160, Z, floors=2, fh=160, tex="OUT_WALL1A", doors=[("s", 0), ("w", 0)], roof_access=True, floor_tex=PLANK)
LOOT.append((-1700, 40, Z + 168, 3, "default"))
# the tunnel portal in the west hills (behind the play edge)
for (a, b) in ((-3712, -3696),):
    D(box(a, -320, Z, b, -280, Z + 280, CONC))
    D(box(a, -40, Z, b, 0, Z + 280, CONC))
    D(box(a, -320, Z + 280, b, 0, Z + 320, CONC))
    D(box(a + 4, -280, Z, a + 12, -40, Z + 280, "OUT_WD"))

# --- the lower town (z 96): the market square (stalls, the fountain), the harbor office and houses round it, the
# customs house (the vault below), the inn
group("poi:lower")
Z = 48
house(-896, 576, -512, 960, Z, floors=2, tex="-0csSandWall", doors=[("s", 0), ("e", 0)], roof_access=True)
house(-384, 640, 128, 1024, Z, floors=3, tex="SandCCrete", doors=[("s", 0), ("w", 0)], roof_access=True, floor_tex="-0CRETE4_FLR01")
house(512, 0, 1088, 448, Z, floors=2, tex="OUT_WALL6", doors=[("w", 0), ("n", 0)], roof_access=True, floor_tex="-0CRETE4_FLR01")
house(1152, 0, 1472, 384, Z, floors=2, tex="csSandWall2", doors=[("w", 0)], roof_access=True)
house(1152, 576, 1472, 960, Z, floors=2, tex="OUT_WALL5A", doors=[("s", 0), ("w", 0)], roof_access=True)
LOOT += [(-700, 820, Z + 8, 2, "default"), (-140, 820, Z + 168, 3, "default"), (-100, 900, Z + 328, 3, "default"),
         (800, 220, Z + 8, 4, "default"), (900, 300, Z + 168, 3, "default"), (1300, 200, Z + 8, 2, "default"),
         (1300, 780, Z + 168, 2, "default"), (-700, -120, Z + 8, 1, "default")]   # (the market's south edge: open to the port)
WEAP += [(-560, 760, Z + 8, "pistols", 1), (700, 120, Z + 8, "smgs", 2), (1250, 820, Z + 8, "pistols", 1), (-60, 760, Z + 488, "snipers", 3)]
DROP_HIGH.append((-128, 832, Z + 480))
# the fountain and the stalls
FX, FY = -448, 192
P(prism([(px, py, Z + 40) for (px, py) in regular(FX, FY, 128, 8, math.pi / 8)], Z, "SandCCrete", "SandCCrete"))
D(prism([(px, py, Z + 176) for (px, py) in regular(FX, FY, 28, 8, math.pi / 8)], Z + 40, "SandTrim", "SandTrim"))
fw = Ent("func_illusionary")
fw.brushes.append(box(FX - 80, FY - 80, Z + 41, FX + 80, FY + 80, Z + 42, "!WATERBLUE"))
ents.append(fw)
BLOCKED.append((FX - 160, FY - 160, FX + 160, FY + 160))
awn = Ent("func_illusionary")
for (sx, sy) in ((-800, 40), (-800, 360), (64, 40), (64, 380)):
    P(box(sx, sy, Z, sx + 128, sy + 48, Z + 40, WOOD, top=PLANK))
    awn.brushes.append(box(sx - 16, sy - 40, Z + 128, sx + 144, sy + 88, Z + 134, "CSTRIKE_ME2RSTW" if sx < 0 else "OUT_WD"))
    BLOCKED.append((sx - 32, sy - 48, sx + 160, sy + 96))
ents.append(awn)
LOOT += [(-736, 120, Z + 8, 1, "default"), (-60, 300, Z + 8, 2, "gear")]
point("ambient_generic", -448, 192, Z + 64, message="ambience/waterfall1.wav", health=2, spawnflags=4, pitch=140)

# --- the hill town: the first terrace (z 192), the second (272), the church square (336) with the bell tower
group("poi:hill")
Z = 128
# (pass 2) the houses stand back from the terrace's edge: a lane along the top of the retaining wall, their doors on it,
# a parapet at the edge (open at the market steps)
house(-1664, 1376, -1216, 1760, Z, floors=2, tex="-0csSandWall", doors=[("s", 0), ("e", -64)], roof_access=True)
house(-1088, 1376, -768, 1760, Z, floors=2, tex="SandCCrete", doors=[("s", 0)], roof_access=True)
house(-448, 1376, 0, 1760, Z, floors=3, tex="csSandWall2", doors=[("s", 0), ("w", 64)], roof_access=True)
house(128, 1376, 448, 1760, Z, floors=2, tex="OUT_WALL5A", doors=[("s", 0), ("w", 0)], roof_access=True)
for (a, b) in ((-1760, -784), (-496, 496)):
    D(box(a, 1280, Z, b, 1296, Z + 40, "-0csSandWall", top="SandTrim"))
point("light", -640, 1240, 240, _light="255 214 170 140")
building(-2688, 1312, -2304, 1504, Z, floors=1, tex="SandCCrete", doors=[("e", 0)])
LOOT += [(-1440, 1500, Z + 8, 2, "default"), (-920, 1500, Z + 168, 3, "default"), (-224, 1500, Z + 328, 3, "default"),
         (280, 1500, Z + 8, 1, "default"), (-2500, 1400, Z + 8, 1, "default")]
WEAP += [(-1300, 1450, Z + 8, "pistols", 1), (-200, 1420, Z + 8, "smgs", 2), (300, 1420, Z + 168, "pistols", 1)]
DROP_HIGH.append((-224, 1600, Z + 480))
WEAP.append((-150, 1650, Z + 488, "rifles", 3))
Z = 192
for (x0, x1, tex) in ((-896, -576, "-0csSandWall"), (384, 704, "csSandWall2")):
    building(x0, 2048, x1, 2304, Z, floors=1, tex=tex, doors=[("s", 0)])
LOOT += [(-736, 2176, Z + 8, 2, "default"), (544, 2176, Z + 8, 1, "default")]
WEAP += [(32, 2176, Z + 8, "pistols", 1)]
# the church: the nave, the bell tower west of it (a switchback stair inside up to the belfry at 448 over the square,
# a ladder down its north face: two ways down), the bell
Z = 240
CHURCH_TEX = "-0csSandWall"       # (pass 2: the church and its tower in stone; they were concrete panels)
building(-640, 2624, 0, 2944, Z, floors=1, fh=176, tex=CHURCH_TEX, doors=[("s", 0), ("e", 0)], roof="OUT_ROOF2B")
# (pass 2) a pitched roof over the nave (a church, not a concrete box), the ridge east-west
_rz = Z + 176
D(prism([(-656, 2608, _rz + 8), (16, 2608, _rz + 8), (16, 2784, _rz + 120), (-656, 2784, _rz + 120)], _rz, "OUT_ROOF2B", CHURCH_TEX))
D(prism([(-656, 2784, _rz + 120), (16, 2784, _rz + 120), (16, 2960, _rz + 8), (-656, 2960, _rz + 8)], _rz, "OUT_ROOF2B", CHURCH_TEX))
LOOT.append((-320, 2800, Z + 8, 2, "default"))
group("high:belltower")
TW = (-960, 2592, -672, 3008)
BZ = Z + 448
tw_ = 24
wall(TW[0], TW[1], TW[2], TW[1] + tw_, Z, BZ, CHURCH_TEX, [(-816, 112, Z, Z + 128)], "x")
wall(TW[0], TW[3] - tw_, TW[2], TW[3], Z, BZ, CHURCH_TEX, [(-816, 48, Z + 200, Z + 280)], "x")
wall(TW[0], TW[1] + tw_, TW[0] + tw_, TW[3] - tw_, Z, BZ, CHURCH_TEX, [(2800, 48, Z + 220, Z + 300)], "y")
wall(TW[2] - tw_, TW[1] + tw_, TW[2], TW[3] - tw_, Z, BZ, CHURCH_TEX, [(2800, 48, Z + 220, Z + 300)], "y")
sx0, sy0 = TW[0] + tw_, TW[1] + tw_
land = stair_scaffold(sx0, sy0, Z, BZ, 4, step=20, name="bell tower stairs")
Lr = int(round(448 / 4 / 16)) * 20
plate(TW[0], TW[1], TW[2], TW[3], BZ - 16, BZ, [(sx0 + 96, sy0 + 96, sx0 + 192, sy0 + 96 + Lr + 48), (sx0, sy0, sx0 + 192, sy0 + 96)],
      CHURCH_TEX, top=COBBLE, put=D)
for (px, py) in ((TW[0], TW[1]), (TW[2] - 32, TW[1]), (TW[0], TW[3] - 32), (TW[2] - 32, TW[3] - 32)):
    D(box(px, py, BZ, px + 32, py + 32, BZ + 144, CHURCH_TEX))
D(box(TW[0] - 16, TW[1] - 16, BZ + 144, TW[2] + 16, TW[3] + 16, BZ + 160, CHURCH_TEX, top="OUT_ROOF2B"))
D(frustum([(TW[0] - 16, TW[1] - 16), (TW[2] + 16, TW[1] - 16), (TW[2] + 16, TW[3] + 16), (TW[0] - 16, TW[3] + 16)], BZ + 160, BZ + 420, 0.0, "OUT_ROOF2B"))
for (a, b, c, d, along) in ((TW[0] + 32, TW[1], TW[2] - 32, TW[1] + 8, "x"), (TW[0], TW[1] + 32, TW[0] + 8, TW[3] - 32, "y"),
                            (TW[2] - 8, TW[1] + 32, TW[2], TW[3] - 32, "y")):
    D(box(a, b, BZ, c, d, BZ + HR, CHURCH_TEX))
D(box(TW[0] + 32, TW[3] - 8, BZ, -840, TW[3], BZ + HR, CHURCH_TEX))         # (the north parapet, a gap at the ladder)
D(box(-792, TW[3] - 8, BZ, TW[2] - 32, TW[3], BZ + HR, CHURCH_TEX))
ladder(-840, TW[3], -792, TW[3] + 4, Z, BZ + 24, "n", top_z=BZ, name="bell tower ladder")
bell = Ent("func_illusionary")
bell.brushes.append(frustum([(px, py) for (px, py) in regular(-816, 2880, 40, 8, math.pi / 8)], BZ + 64, BZ + 136, 0.45, "CSTRIKE_ME2DRST"))
ents.append(bell)
point("light", -760, 2900, BZ + 110, _light="255 200 150 90")
point("ambient_generic", -816, 2800, BZ + 64, message="ambience/chimes.wav", health=4, spawnflags=4, pitch=80)
LOOT.append((-900, 2900, BZ + 8, 4, "default"))
WEAP += [(-720, 2700, BZ + 8, "snipers", 4)]
BLOCKED.append((TW[0] - 32, TW[1] - 32, TW[2] + 32, TW[3] + 64))
group("poi:hill")
LOOT.append((150, 2700, Z + 8, 2, "default"))
WEAP.append((-150, 3000, Z + 8, "smgs", 2))
point("ambient_generic", -1200, 2400, 360, message="ambience/crickets.wav", health=3, spawnflags=4, pitch=100)

# --- the fort ruins (z 384): broken walls round a yard, gaps for gates, the keep (two floors and a roof)
group("poi:fort")
Z = 304
FT = (-3200, 2432, -2432, 3200)
for (a, b, c, d, along, gaps_) in ((FT[0], FT[1], FT[2], FT[1] + 32, "x", [(-2816, 192)]), (FT[0], FT[3] - 32, FT[2], FT[3], "x", [(-2560, 128)]),
                                   (FT[0], FT[1] + 32, FT[0] + 32, FT[3] - 32, "y", [(2700, 160)]),
                                   (FT[2] - 32, FT[1] + 32, FT[2], FT[3] - 32, "y", [(2816, 192)])):
    a0, a1 = (a, c) if along == "x" else (b, d)
    pos, k_ = a0, 0
    for (gc, gw) in gaps_ + [(a1 + 1e6, 0)]:
        end = min(gc - gw / 2, a1)
        while pos < end - 8:
            seg_end = min(pos + 192, end)
            hgt = (64, 176, 112, 160, 96, 144)[(k_ + int(pos) // 7) % 6]     # (176 at most: a drop you walk away from)
            if along == "x":
                P(box(pos, b, Z, seg_end, d, Z + hgt, "-0csSandWall", top="SandTrim"))
            else:
                P(box(a, pos, Z, c, seg_end, Z + hgt, "-0csSandWall", top="SandTrim"))
            pos, k_ = seg_end, k_ + 1
        pos = gc + gw / 2
house(-3104, 2816, -2784, 3168, Z, floors=2, tex="-0csSandWall", doors=[("s", 0), ("e", 0)], roof_access=True, roof="SandRoad")
LOOT += [(-2944, 2992, Z + 168, 3, "default"), (-2700, 2600, Z + 8, 2, "default")]
WEAP += [(-3000, 2900, Z + 8, "rifles", 3), (-2944, 3100, Z + 328, "snipers", 3)]
DROP_HIGH.append((-3040, 2860, Z + 320))
BLOCKED.append((FT[0] - 32, FT[1] - 32, FT[2] + 32, FT[3] + 32))

# --- the quarry path (north-east, z 288): cut stone blocks, rock piles, the hoist's platform (two ladders)
group("poi:quarry")
Z = 224
for k, (x, y, w_, d_, h_) in enumerate([(1700, 2700, 160, 128, 96), (2000, 2900, 128, 128, 144), (2350, 2680, 192, 128, 80),
                                        (2650, 2950, 160, 160, 120), (2200, 3150, 128, 96, 64)]):
    P(box(x, y, Z, x + w_, y + d_, Z + h_, "-1SandRock" if k % 2 else "-0SandRock", top="-2SandRock"))
    BLOCKED.append((x - 48, y - 48, x + w_ + 48, y + d_ + 48))
HX, HY = 2816, 2624
for (px, py) in ((HX, HY), (HX + 176, HY), (HX, HY + 176), (HX + 176, HY + 176)):
    P(box(px, py, Z, px + 16, py + 16, Z + 224, WOOD))
D(box(HX - 16, HY - 16, Z + 208, HX + 208, HY + 208, Z + 224, WOOD, top=PLANK))
for (a, b, c, d) in ((HX - 16, HY - 16, HX + 64, HY - 8), (HX + 128, HY - 16, HX + 208, HY - 8), (HX - 16, HY + 200, HX + 208, HY + 208),
                     (HX + 200, HY - 8, HX + 208, HY + 200)):
    D(box(a, b, Z + 224, c, d, Z + 264, WOOD))
ladder(HX - 20, HY + 72, HX - 16, HY + 120, Z, Z + 224 + 24, "w", top_z=Z + 224, name="hoist ladder w")
ladder(HX + 72, HY - 20, HX + 120, HY - 16, Z, Z + 224 + 24, "s", top_z=Z + 224, name="hoist ladder s")
NC(box(HX + 92, HY + 92, Z + 224, HX + 108, HY + 108, Z + 420, WOOD))
LOOT.append((HX + 96, HY + 40, Z + 232, 3, "default"))
WEAP += [(HX + 140, HY + 140, Z + 232, "snipers", 3), (2200, 2800, Z + 8, "smgs", 2)]
building(1600, 3008, 1920, 3264, Z, floors=1, tex="CSTRIKE_ME2RSTW", doors=[("s", 0)], roof="CSTRIKE_ME4METL")
LOOT.append((1760, 3136, Z + 8, 2, "default"))
BLOCKED.append((HX - 64, HY - 64, HX + 256, HY + 256))

# --- the headland (z 256): the lighthouse (a switchback stair inside up to the gallery at 448 over the headland, the
# lantern room, a ladder down its west face), the keeper's cottage
group("high:lighthouse")
Z = 256
LH = (2944, 448, 3232, 864)
GZ = Z + 448
wall(LH[0], LH[1], LH[2], LH[1] + 24, Z, GZ, "OUT_WALL6", [(3088, 112, Z, Z + 128)], "x")
wall(LH[0], LH[3] - 24, LH[2], LH[3], Z, GZ, "OUT_WALL6", [(3088, 48, Z + 240, Z + 320)], "x")
wall(LH[0], LH[1] + 24, LH[0] + 24, LH[3] - 24, Z, GZ, "OUT_WALL6", [(656, 48, Z + 240, Z + 320)], "y")
wall(LH[2] - 24, LH[1] + 24, LH[2], LH[3] - 24, Z, GZ, "OUT_WALL6", [(656, 48, Z + 240, Z + 320)], "y")
for zz in (Z + 160, Z + 320):
    band = Ent("func_illusionary")          # (one a band: a smaller box for the engine's vis check)
    ents.append(band)
    for (a, b, c, d) in ((LH[0] - 1, LH[1] - 1, LH[2] + 1, LH[1]), (LH[0] - 1, LH[3], LH[2] + 1, LH[3] + 1),
                         (LH[0] - 1, LH[1], LH[0], LH[3]), (LH[2], LH[1], LH[2] + 1, LH[3])):
        band.brushes.append(box(a, b, zz, c, d, zz + 32, "RED", scale=2))
lx0, ly0 = LH[0] + 24, LH[1] + 24
stair_scaffold(lx0, ly0, Z, GZ, 4, step=20, name="lighthouse stairs")
plate(LH[0] - 32, LH[1] - 32, LH[2] + 32, LH[3] + 32, GZ - 16, GZ, [(lx0 + 96, ly0 + 96, lx0 + 192, ly0 + 96 + Lr + 48), (lx0, ly0, lx0 + 192, ly0 + 96)],
      "OUT_WALL6", top=STEEL, put=D)
for (a, b, c, d) in ((LH[0] - 32, LH[1] - 32, LH[2] + 32, LH[1] - 24), (LH[0] - 32, LH[3] + 24, LH[2] + 32, LH[3] + 32),
                     (LH[2] + 24, LH[1] - 24, LH[2] + 32, LH[3] + 24), (LH[0] - 32, LH[1] - 24, LH[0] - 24, 600), (LH[0] - 32, 712, LH[0] - 24, LH[3] + 24)):
    D(box(a, b, GZ, c, d, GZ + HR, RAIL))
ladder(LH[0] - 36, 632, LH[0] - 32, 680, Z, GZ + 24, "w", top_z=GZ, name="lighthouse ladder")
LC = (3024, 712, 3152, 840)          # the lantern room (glass) and its cap
D(box(LC[0], LC[1], GZ, LC[2], LC[3], GZ + 16, "OUT_WALL6"))
lan = Ent("func_wall", rendermode=2, renderamt=110)
for (a, b, c, d) in ((LC[0], LC[1], LC[2], LC[1] + 8), (LC[0], LC[3] - 8, LC[2], LC[3]), (LC[0], LC[1] + 8, LC[0] + 8, LC[3] - 8), (LC[2] - 8, LC[1] + 8, LC[2], LC[3] - 8)):
    lan.brushes.append(box(a, b, GZ + 16, c, d, GZ + 128, "GLASS_BRIGHT"))
ents.append(lan)
D(frustum([(LC[0] - 8, LC[1] - 8), (LC[2] + 8, LC[1] - 8), (LC[2] + 8, LC[3] + 8), (LC[0] - 8, LC[3] + 8)], GZ + 128, GZ + 208, 0.0, "CSTRIKE_ME2DRST"))
lamp_l = Ent("func_illusionary")
lamp_l.brushes.append(box(3072, 760, GZ + 40, 3104, 792, GZ + 88, "~LIGHT3A"))
ents.append(lamp_l)
point("light", 3088, 740, GZ + 100, _light="255 240 200 400")
LOOT.append((3100, 520, GZ + 8, 4, "default"))
WEAP += [(2990, 820, GZ + 8, "snipers", 4)]
DROP_HIGH.append((3180, 800, GZ))
BLOCKED.append((LH[0] - 96, LH[1] - 64, LH[2] + 64, LH[3] + 64))
group("poi:headland")
building(2560, 576, 2848, 864, Z, floors=1, tex="-0csSandWall", doors=[("e", 0)])
LOOT += [(2700, 720, Z + 8, 2, "default"), (3200, -300, Z + 8, 1, "default")]
WEAP += [(2600, -200, Z + 8, "smgs", 2), (2420, 300, Z + 8, "pistols", 1)]
point("ambient_generic", 3300, -400, 64, message="ambience/rd_waves.wav", health=6, spawnflags=4, pitch=100)
point("ambient_generic", 2900, 300, 500, message="ambience/wind1.wav", health=3, spawnflags=4, pitch=100)


# =====================================================================================================================
# (pass 2) new ground and places: the fuel depot on made ground south of the headland, the west mole and the harbor
# fort, the cemetery over its crypt, the villa, the town's water tower; the freight spur from the rail yard down to
# the quay; props from the stock game (models every CS 1.6 and Condition Zero player has: cstrike/ and valve/) as env_sprite, each
# with an invisible solid box round it (NULL: blocks players and bullets, drawn as nothing)
STONE = "-0csSandWall"
EXTRA_TREES = []     # (x, y, z): cypresses and olives planted with the hillside trees (tree() comes later)
PROPS_N = 0


def prop(model, x, y, gz, yaw, size, lift=0.0):
    """a stock studio model standing on the ground at gz (its origin `lift` over its feet), turned by yaw (0/90/180/270),
    and its solid box: size = (dx0, dy0, dx1, dy1, height) in the model's own axes"""
    global PROPS_N
    dx0, dy0, dx1, dy1, h = size
    for _ in range(int(yaw) // 90 % 4):
        dx0, dy0, dx1, dy1 = -dy1, dx0, -dy0, dx1
    b = box(x + dx0, y + dy0, gz, x + dx1, y + dy1, gz + h, "NULL")
    if clashes(b):
        print("  prop %s at %d,%d: no room (%s)" % (model, x, y, [o.group for o in clashes(b)][:3]))
        return False
    D(b)
    BLOCKED.append((x + dx0 - 24, y + dy0 - 24, x + dx1 + 24, y + dy1 + 24))
    # (env_sprite: not solid, no think. A cycler_sprite takes the model's box as a solid one that every trace tests against
    # its hitboxes: 12 of them took a bench server from 100 frames a second to 4)
    point("env_sprite", x, y, gz + lift, model=model, angles="0 %d 0" % yaw, framerate=0, spawnflags=1, renderamt=255, scale=1)
    PROPS_N += 1
    return True


TRUCK = ("models/truck.mdl", (-162, -56, 177, 56, 110), 63)
FORKLIFT = ("models/forklift.mdl", (-44, -30, 143, 30, 113), 0)
PALLET = ("models/pallet_with_bags.mdl", (-27, -28, 22, 27, 30), 0)
PALM = ("models/palmtree.mdl", (-12, -12, 12, 12, 176), 256)


def rail_ring(cx_, cy_, r, z, n, skip, turn):
    """railings (HR high) round the top of an n-sided drum, the edges whose middles face the angles in `skip` left open"""
    pts = regular(cx_, cy_, r, n, turn)
    for k in range(n):
        a, b_ = pts[k], pts[(k + 1) % n]
        mid = math.degrees(math.atan2((a[1] + b_[1]) / 2 - cy_, (a[0] + b_[0]) / 2 - cx_)) % 360
        if any(min(abs(mid - s_), 360 - abs(mid - s_)) < 10 for s_ in skip):
            continue
        ia = (cx_ + (a[0] - cx_) * (r - 8) / r, cy_ + (a[1] - cy_) * (r - 8) / r)
        ib = (cx_ + (b_[0] - cx_) * (r - 8) / r, cy_ + (b_[1] - cy_) * (r - 8) / r)
        quad = hull([a, b_, ib, ia])
        D(prism([(px, py, z + HR) for (px, py) in quad], z, RAIL, RAIL))


# --- the fuel depot (z 0): four tanks inside a bund (a spill wall, gaps to walk through), joined in pairs by catwalks
# at their tops (a ladder up the outer side of each: tier 3-4, a sniper rifle, two high drop spots), the depot office
# (two floors, a roof), the pump house and the tanker jetty out into the sea; a stair up the headland's cliff; the
# stair trench down to the pump gallery under the tanks (its tunnel runs on north to the sea caves)
group("poi:depot")
TANKS = [(2752, -1840), (3232, -1840), (2752, -2384), (3232, -2384)]
TANK_R, TANK_H = 192, 416
BUND = (2400, -2640, 3552, -1584)
wall(BUND[0], BUND[1], BUND[2], BUND[1] + 16, 0, 48, CONC, [(2992, 128, 0, 48), (2620, 96, 0, 48), (3380, 96, 0, 48)], "x")
wall(BUND[0], BUND[3] - 16, BUND[2], BUND[3], 0, 48, CONC, [(2992, 128, 0, 48), (3380, 96, 0, 48)], "x")
wall(BUND[0], BUND[1] + 16, BUND[0] + 16, BUND[3] - 16, 0, 48, CONC, [(-2112, 128, 0, 48)], "y")
wall(BUND[2] - 16, BUND[1] + 16, BUND[2], BUND[3] - 16, 0, 48, CONC, [(-2112, 128, 0, 48)], "y")
for (a, b_, c, d) in ((BUND[0], BUND[1], BUND[2], BUND[1] + 16), (BUND[0], BUND[3] - 16, BUND[2], BUND[3]), (BUND[0], BUND[1], BUND[0] + 16, BUND[3]),
                      (BUND[2] - 16, BUND[1], BUND[2], BUND[3])):
    BLOCKED.append((a - 32, b_ - 32, c + 32, d + 32))
_flat = TANK_R * math.cos(math.pi / 12)
for k, (tx_, ty_) in enumerate(TANKS):
    W(prism([(px, py, TANK_H) for (px, py) in regular(tx_, ty_, TANK_R, 12, math.pi / 12)], 0, "CSTRIKE_OE6TNKF", "CSTRIKE_OE6TNKS", scale=2))
    rail_ring(tx_, ty_, TANK_R, TANK_H, 12, (0, 180), math.pi / 12)
    west = tx_ < 3000
    ex = tx_ - _flat if west else tx_ + _flat
    if west:
        ladder(ex - 4, ty_ - 24, ex, ty_ + 24, 0, TANK_H + 24, "w", top_z=TANK_H, name="tank ladder %d" % k)
    else:
        ladder(ex, ty_ - 24, ex + 4, ty_ + 24, 0, TANK_H + 24, "e", top_z=TANK_H, name="tank ladder %d" % k)
    BLOCKED.append((tx_ - TANK_R - 48, ty_ - TANK_R - 48, tx_ + TANK_R + 48, ty_ + TANK_R + 48))
for ty_ in (-1840, -2384):          # the catwalk between each pair's tops
    xa_, xb_ = 2752 + _flat, 3232 - _flat
    D(box(xa_, ty_ - 32, TANK_H - 16, xb_, ty_ + 32, TANK_H, STEEL, top="CSTRIKE_FE2GTNG"))
    D(box(xa_, ty_ - 40, TANK_H, xb_, ty_ - 32, TANK_H + HR, RAIL))
    D(box(xa_, ty_ + 32, TANK_H, xb_, ty_ + 40, TANK_H + HR, RAIL))
    connector("walkway", "tank catwalk %d" % ty_, (xa_ - 18, ty_, TANK_H), (-1, 0), (xb_ + 18, ty_, TANK_H), (1, 0))
    NC(box(2992 - 8, ty_ - 8, 96, 2992 + 8, ty_ + 8, TANK_H - 16, STEEL))      # (the pipe up between them)
LOOT += [(2752, -1800, TANK_H + 8, 3, "default"), (3232, -2344, TANK_H + 8, 4, "default")]
WEAP += [(3232, -1800, TANK_H + 8, "snipers", 4), (2752, -2344, TANK_H + 8, "rifles", 3), (2992, -2112, 8, "smgs", 2)]
DROP_HIGH += [(2752, -1880, TANK_H), (3232, -2424, TANK_H)]
# the depot office (two floors, a roof), a truck at its door, the headland's cliff stair
house(2880, -1056, 3264, -672, 0, floors=2, fh=160, tex="CSTRIKE_WB6PLN2", doors=[("w", 0), ("s", 0)], roof_access=True, floor_tex=CONC_F)
LOOT += [(3150, -860, 8, 2, "default"), (3000, -800, 168, 3, "default")]
WEAP.append((3100, -960, 8, "pistols", 1))
stairs(2688, -608, 3040, -512, 0, 256, "e", side=STONE, top=COBBLE, name="headland cliff stair", out_top="n")
D(prism([(2688, -616, 40), (3040, -616, 296), (3040, -608, 296), (2688, -608, 40)], 0, RAIL, RAIL))
BLOCKED.append((2656, -656, 3072, -512))
prop(TRUCK[0], 2450, -880, 0, 270, TRUCK[1], TRUCK[2])
# the pump house, pallets and a forklift by it
building(2400, -3008, 2720, -2752, 0, floors=1, tex=CONC, doors=[("n", 0), ("e", 0)], roof="CSTRIKE_ME4METL")
LOOT.append((2600, -2880, 8, 2, "default"))
prop(FORKLIFT[0], 2820, -2720, 0, 0, FORKLIFT[1], FORKLIFT[2])
prop(PALLET[0], 2460, -2700, 0, 0, PALLET[1], PALLET[2])
prop(PALLET[0], 2540, -2700, 0, 90, PALLET[1], PALLET[2])
# the tanker jetty: solid to the sea floor, the loading arm at its end, the pipes along it
DEPOT_JETTY = (3392, -3456, 3520, -3072)
D(box(DEPOT_JETTY[0], DEPOT_JETTY[1], SEA_Z, DEPOT_JETTY[2], DEPOT_JETTY[3], 0, CONC, top=PLANK))
P(box(3436, -3420, 0, 3468, -3388, 256, CRANE, top=STEEL))
D(frustum([(3436, -3420), (3468, -3420), (3468, -3388), (3436, -3388)], 256, 288, 0.0, CRANE))       # (a pointed cap: nothing to land on)
NC(box(3444, -3520, 224, 3460, -3388, 240, CRANE))
D(box(3500, -3440, 0, 3516, -3072, 16, STEEL))
connector("walkway", "tanker jetty", (3456, -3054, 0), (0, 1), (3456, -3360, 0), (0, -1))
LATER_LADDERS.append((3456, DEPOT_JETTY[1], "s", "tanker jetty ladder", 0))
LOOT.append((3440, -3300, 8, 1, "default"))
BLOCKED.append((DEPOT_JETTY[0] - 64, DEPOT_JETTY[1] - 64, DEPOT_JETTY[2] + 64, DEPOT_JETTY[3]))
for (lx_, ly_) in ((2400, -1300), (2400, -2300), (3480, -1100), (3100, -2900)):
    lamp(lx_, ly_, 0, h=240, color="255 214 170", bright=180)
    BLOCKED.append((lx_ - 24, ly_ - 24, lx_ + 24, ly_ + 24))
point("ambient_generic", 2992, -2112, 120, message="ambience/labdrone2.wav", health=2, spawnflags=4, pitch=80)

# --- the west mole (lamps along it; its ladders, ledges and bollards come with the quays) and the harbor fort at its end:
# curtain walls (176), the gate from the mole on the west, a water gate on the harbor side (north, harbor steps up to
# it), a wall walk with cannons behind the crenellated south wall (stairs up from the yard), the keep (three floors and
# a roof: tier 4 and a sniper rifle, a high drop spot, a flag; a ladder down its side)
group("poi:mole")
for (lx_, ly_) in ((-3200, -2600), (-3200, -2000), (-2750, -2944), (-2250, -2944)):
    lamp(lx_, ly_, 0, h=240, color="255 214 170", bright=180)
    BLOCKED.append((lx_ - 24, ly_ - 24, lx_ + 24, ly_ + 24))
LOOT.append((-3200, -2300, 8, 1, "default"))
WEAP.append((-2500, -2944, 8, "pistols", 1))
group("poi:seafort")
# (the walls stand 64 in from the water: a berm round the outside where the ledges' steps and the ladders come up)
FT2 = (-1984, -3264, -1344, -2624)
FW, FH, WALK = 32, 176, 128
wall(FT2[0], FT2[1], FT2[0] + FW, FT2[3], 0, FH, STONE, [(-2944, 128, 0, 128)], "y")                      # west: the gate from the mole
wall(FT2[0] + FW, FT2[3] - FW, FT2[2] - FW, FT2[3], 0, FH, STONE, [(-1856, 160, 0, 128)], "x")            # north: the water gate
wall(FT2[0] + FW, FT2[1], FT2[2] - FW, FT2[1] + FW, 0, FH, STONE, [(c, 32, WALK + 16, FH) for c in range(-1904, -1407, 96)], "x")
wall(FT2[2] - FW, FT2[1], FT2[2], FT2[3], 0, FH, STONE, [], "y")
D(box(FT2[0] + FW, FT2[1] + FW, 0, FT2[2] - FW, FT2[1] + FW + 64, WALK, STONE, top=PAVE))       # the wall walk
for (a, b_, c, d) in ((FT2[0], FT2[1], FT2[0] + FW, FT2[3]), (FT2[0], FT2[3] - FW, FT2[2], FT2[3]), (FT2[0], FT2[1], FT2[2], FT2[1] + FW + 64 + 176),
                      (FT2[2] - FW, FT2[1], FT2[2], FT2[3])):
    BLOCKED.append((a - 32, b_ - 32, c + 32, d + 32))
stairs(FT2[0] + FW, FT2[1] + FW + 64, FT2[0] + FW + 96, FT2[1] + FW + 240, 0, WALK, "s", side=STONE, top=PAVE, name="fort wall stairs")
for x_ in (-1808, -1616, -1520):        # the old guns on the walk, through the crenels
    D(box(x_ - 24, FT2[1] + FW + 16, WALK, x_ + 24, FT2[1] + FW + 64, WALK + 20, WOOD))
    D(box(x_ - 8, FT2[1] + FW, WALK + 20, x_ + 8, FT2[1] + FW + 56, WALK + 36, "CSTRIKE_ME2DRST"))
KP = (-1728, -3040, -1376, -2656)
house(KP[0], KP[1], KP[2], KP[3], 0, floors=3, fh=160, tex=STONE, doors=[("w", 0)], roof_access=True, roof="SandRoad", floor_tex=PLANK)
NC(box(KP[2] - 32, KP[3] - 32, 480, KP[2] - 16, KP[3] - 16, 672, STEEL))           # the flagstaff
flag = Ent("func_illusionary")
flag.brushes.append(box(KP[2] - 16, KP[3] - 28, 608, KP[2] + 64, KP[3] - 20, 664, "RED"))
ents.append(flag)
point("light", KP[2] - 24, KP[3] - 48, 690, _light="255 230 200 80")
point("light", -1936, -2944, 140, _light="255 214 170 120")
LOOT += [(-1850, -2800, 8, 2, "default"), (-1700, -3200, WALK + 8, 3, "default"), (-1520, -2900, 168, 3, "default"),
         (-1520, -2760, 328, 2, "default"), (-1460, -2800, 488, 4, "default")]
WEAP += [(-1800, -2950, 8, "smgs", 2), (-1580, -2760, 488, "snipers", 4), (-1880, -3200, WALK + 8, "rifles", 3)]
DROP_HIGH.append((-1520, -2740, 480))
point("ambient_generic", -1700, -3000, 64, message="ambience/rd_waves.wav", health=4, spawnflags=4, pitch=110)

# --- the cemetery west of the church square (walled, gates to the square, the terraces and the fort path), rows of tombs
# to hide behind, cypresses, the chapel over the crypt (a hatch; the crypt's passage runs south to the old reservoir)
group("poi:cemetery")
CZ_ = PAD_Z["cemetery"]
CM = (-2016, 2592, -1312, 3040)
wall(CM[0], CM[1], CM[2], CM[1] + 16, CZ_, CZ_ + 80, STONE, [(-1456, 128, CZ_, CZ_ + 80)], "x")
wall(CM[0], CM[3] - 16, CM[2], CM[3], CZ_, CZ_ + 80, STONE, [], "x")
wall(CM[0], CM[1] + 16, CM[0] + 16, CM[3] - 16, CZ_, CZ_ + 80, STONE, [(2816, 128, CZ_, CZ_ + 80)], "y")
wall(CM[2] - 16, CM[1] + 16, CM[2], CM[3] - 16, CZ_, CZ_ + 80, STONE, [(2816, 128, CZ_, CZ_ + 80)], "y")
for row, ty in enumerate((2656, 2736, 2896, 2976)):
    for k, tx in enumerate(range(-1968, -1376, 104)):
        if abs(tx + 1456) < 96 or (-1776 <= tx <= -1560 and ty < 2840):
            continue
        tall = (k + row) % 3 == 0
        P(box(tx, ty, CZ_, tx + 40, ty + (24 if tall else 56), CZ_ + (72 if tall else 32), "SandCCrete", top="SandTrim"))
EXTRA_TREES += [(-1220, 2700, None), (-1220, 2960, None), (-2120, 2680, None)]        # (cypresses outside its walls)
LOOT.append((-1880, 2820, CZ_ + 8, 1, "default"))
WEAP.append((-1400, 2840, CZ_ + 8, "pistols", 1))
point("light", -1664, 2840, CZ_ + 150, _light="255 205 150 90")

# --- the villa on the north-east hill: a walled olive garden (gates south, west and east), the house (two floors and a
# roof; against the garden's north wall, 96 back from its south wall: a 32 slot there wedged bots in the sims), palms at the gate
group("poi:villa")
VZ = PAD_Z["villa"]
house(2560, 1408, 2944, 1760, VZ, floors=2, tex="SandCCrete", doors=[("s", 0), ("w", 64)], roof_access=True, floor_tex=PLANK)
VW = (2336, 1296, 3040, 1776)
wall(VW[0], VW[1], VW[2], VW[1] + 16, VZ, VZ + 64, STONE, [(2752, 128, VZ, VZ + 64), (2440, 96, VZ, VZ + 64)], "x")
wall(VW[0], VW[3] - 16, VW[2], VW[3], VZ, VZ + 64, STONE, [], "x")
wall(VW[0], VW[1] + 16, VW[0] + 16, VW[3] - 16, VZ, VZ + 64, STONE, [(1536, 128, VZ, VZ + 64)], "y")
wall(VW[2] - 16, VW[1] + 16, VW[2], VW[3] - 16, VZ, VZ + 64, STONE, [(1536, 96, VZ, VZ + 64)], "y")
EXTRA_TREES += [(2440, 1420, VZ), (2440, 1660, VZ)]          # (olives)
prop(PALM[0], 2672, 1240, ground(2672, 1240), 0, PALM[1], PALM[2])
prop(PALM[0], 2832, 1240, ground(2832, 1240), 0, PALM[1], PALM[2])
LOOT += [(2752, 1500, VZ + 8, 2, "default"), (2700, 1620, VZ + 168, 3, "default"), (2752, 1440, VZ + 328, 3, "default")]
WEAP += [(2420, 1640, VZ + 8, "smgs", 2), (2840, 1460, VZ + 328, "rifles", 3)]
DROP_HIGH.append((2752, 1600, VZ + 320))
point("ambient_generic", 2700, 1500, VZ + 64, message="ambience/sparrow.wav", health=2, spawnflags=4, pitch=110)

# --- the town's water tower on the west hillside: legs, a railed platform round the tank (two ladders up), tier 3 and a
# sniper rifle up there, a high drop spot
group("poi:watertower")
WT = (-3136, 1792)
WZ = int(round(max(ground(WT[0] + dx, WT[1] + dy) for dx in (-160, 160) for dy in (-160, 160)) / 8.0)) * 8 + 384
for (lx_, ly_) in ((-112, -112), (96, -112), (-112, 96), (96, 96)):
    P(box(WT[0] + lx_, WT[1] + ly_, min(ground(WT[0] + lx_ + a_, WT[1] + ly_ + b_) for a_ in (0, 16) for b_ in (0, 16)) - 32, WT[0] + lx_ + 16, WT[1] + ly_ + 16, WZ - 16, STEEL))
D(box(WT[0] - 144, WT[1] - 144, WZ - 16, WT[0] + 144, WT[1] + 144, WZ, STEEL, top="CSTRIKE_FE2GTNG"))
D(box(WT[0] - 56, WT[1] - 56, WZ, WT[0] + 56, WT[1] + 56, WZ + 160, "C1A4_SILO2", top="CSTRIKE_ME4METL"))
D(frustum([(WT[0] - 64, WT[1] - 64), (WT[0] + 64, WT[1] - 64), (WT[0] + 64, WT[1] + 64), (WT[0] - 64, WT[1] + 64)], WZ + 160, WZ + 224, 0.0, "CSTRIKE_ME4METL"))
for (a, b_, c, d) in ((WT[0] - 144, WT[1] - 144, WT[0] + 144, WT[1] - 136), (WT[0] - 144, WT[1] + 136, WT[0] + 144, WT[1] + 144),
                      (WT[0] - 144, WT[1] - 136, WT[0] - 136, WT[1] - 32), (WT[0] - 144, WT[1] + 32, WT[0] - 136, WT[1] + 136),
                      (WT[0] + 136, WT[1] - 136, WT[0] + 144, WT[1] - 32), (WT[0] + 136, WT[1] + 32, WT[0] + 144, WT[1] + 136)):
    D(box(a, b_, WZ, c, d, WZ + HR, RAIL))
for (side, ex_) in (("w", WT[0] - 144), ("e", WT[0] + 144)):
    fx_ = ex_ - 40 if side == "w" else ex_ + 40
    gl_ = ground(fx_, WT[1])
    if side == "w":
        ladder(ex_ - 4, WT[1] - 24, ex_, WT[1] + 24, gl_ - 8, WZ + 24, "w", top_z=WZ, bottom_z=gl_, name="water tower ladder w")
    else:
        ladder(ex_, WT[1] - 24, ex_ + 4, WT[1] + 24, gl_ - 8, WZ + 24, "e", top_z=WZ, bottom_z=gl_, name="water tower ladder e")
BLOCKED.append((WT[0] - 220, WT[1] - 220, WT[0] + 220, WT[1] + 220))
LOOT.append((WT[0] + 112, WT[1] + 60, WZ + 8, 3, "default"))
WEAP.append((WT[0] - 60, WT[1] + 112, WZ + 8, "snipers", 3))
DROP_HIGH.append((WT[0], WT[1] - 112, WZ))
point("light", WT[0], WT[1] - 120, WZ + 100, _light="255 210 160 70")

# --- the freight spur: from the rail yard's south siding down onto the quay road and along the west warehouse, a
# buffer stop at its end, a flat car being loaded there (the gravel bed is one of the streets)
group("rail:spur")
_sp = smooth(SPUR_PTS, 48)
_tiles = {}
for k in range(len(_sp) - 1):
    (ax, ay), (bx_, by) = _sp[k], _sp[k + 1]
    L_ = math.hypot(bx_ - ax, by - ay) or 1.0
    nx_, ny_ = -(by - ay) / L_, (bx_ - ax) / L_
    tx_, ty_ = (bx_ - ax) / L_, (by - ay) / L_          # (each piece 3 short at both ends: no two pieces overlap at a bend)
    ax, ay, bx_, by = ax + tx_ * 3, ay + ty_ * 3, bx_ - tx_ * 3, by - ty_ * 3
    for off in (-36, 28):
        quad = [(ax + nx_ * off, ay + ny_ * off), (bx_ + nx_ * off, by + ny_ * off), (bx_ + nx_ * (off + 8), by + ny_ * (off + 8)),
                (ax + nx_ * (off + 8), ay + ny_ * (off + 8))]
        tile = (int((ax + 4096) // 512), int((ay + 4096) // 512))
        if tile not in _tiles:
            _tiles[tile] = Ent("func_illusionary", zhlt_noclip=1)
            ents.append(_tiles[tile])
        for tri_ in ([quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]):     # (triangles: a flat top each, on any slope)
            if area(tri_) < 0:
                tri_ = tri_[::-1]
            top = [(px, py, ground(px, py) + 3) for (px, py) in tri_]
            _tiles[tile].brushes.append(prism(top, min(q[2] for q in top) - 6, STEEL, STEEL))
_ex, _ey = SPUR_PTS[-1]
P(box(_ex, _ey - 64, 0, _ex + 32, _ey + 64, 48, STEEL, top=CRANE))
P(box(-1560, _ey - 56, 0, -1176, _ey + 56, 40, WOOD, top=PLANK))
crate(-1500, _ey - 40, 40, 80)
crate(-1320, _ey - 32, 40, 64)
BLOCKED.append((-1600, _ey - 96, _ex + 64, _ey + 96))

# --- props round the port: a truck on the quay road by the east warehouses, a forklift between the container rows and
# one in the west warehouse, pallets in the east warehouse, palms on the market square
group("props")
prop(TRUCK[0], 1250, -580, 0, 0, TRUCK[1], TRUCK[2])
prop(FORKLIFT[0], -3200, -1504, 0, 0, FORKLIFT[1], FORKLIFT[2])
prop(PALLET[0], 300, -1100, 4, 0, PALLET[1], PALLET[2])
prop(PALLET[0], 372, -1100, 4, 90, PALLET[1], PALLET[2])
prop(PALM[0], -620, 470, 48, 0, PALM[1], PALM[2])
prop(PALM[0], -280, 470, 48, 0, PALM[1], PALM[2])
print("props: %d stock models placed" % PROPS_N)


# --- the level below, place by place: each its own look, light, sound, cover; loot tier 3 and SMGs, the best (tier 5,
# rifles) only in the customs vault (one grate-floored way in that you hear) and the ship's strongroom
KEEP_CLEAR = [(x0 - 96, y0 - 96, x1 + 96, y1 + 96) for (_n, x0, y0, x1, y1, _w, _a) in ESCAPES] + \
             [(cx(c[0]) - 64, cx(c[1]) - 64, cx(c[0] + 1) + 64, cx(c[1] + 1) + 64) for c in TRENCH_CELLS] + \
             [(cx(i) - 48, cx(j) - 48, cx(i + 1) + 48, cx(j + 1) + 48) for (i, j) in HATCHES] + \
             [(x0 - 32, y0 - 32, x1 + 32, y1 + 32) for n_, x0, y0, x1, y1 in TUNNELS if n_ not in ("sewer", "culvert", "smuggle_e")]
PL = {n_: (x0, y0, x1, y1, st, fl) for (n_, x0, y0, x1, y1, st, fl) in PLACES}
def clear_below(x, y, r):
    if not any(a - r < x < c + r and b - r < y < d + r for (a, b, c, d) in KEEP_CLEAR):
        return slab_open(x - r, y - r) and slab_open(x + r, y + r) and slab_open(x - r, y + r) and slab_open(x + r, y - r)
    return False


NOLIGHT = ("CLIP", "NULL", "SKIP", "AAATRIGGER", "SKY", "ORIGIN", "HINT")


def blocks_light(b):
    return any(f[3] not in NOLIGHT and not f[3].startswith("!") for f in b.faces) and not getattr(b, "kind", None) == "treeclip"


def in_brush(b, p, m=0.0):
    """p inside the brush grown by m (its planes moved out by m)"""
    bd = b.bounds
    if not (bd[0] - m <= p[0] <= bd[3] + m and bd[1] - m <= p[1] <= bd[4] + m and bd[2] - m <= p[2] <= bd[5] + m):
        return False
    for (p0, _p1, _p2, _t, n, _s) in b.faces:
        if dot(n, sub(p, p0)) / math.sqrt(dot(n, n)) >= m:
            return False
    return True


def clear_spot(x, y, z, m, brushes, inside=None, rmax=320):
    """the nearest point to x, y, z at least m from every brush that stops light (z first as it is, then lower)"""
    near = [b for b in brushes if blocks_light(b) and b.bounds[0] - rmax - m <= x <= b.bounds[3] + rmax + m
            and b.bounds[1] - rmax - m <= y <= b.bounds[4] + rmax + m and b.bounds[2] - 200 <= z <= b.bounds[5] + 200]
    for dz in (0, -24, -64, -112):
        for r in range(0, rmax + 1, 32):
            for k in range(max(1, int(2 * math.pi * r / 48))):
                a = 2 * math.pi * k / max(1, int(2 * math.pi * r / 48))
                p = (x + r * math.cos(a), y + r * math.sin(a), z + dz)
                if inside and not (inside[0] <= p[0] <= inside[2] and inside[1] <= p[1] <= inside[3]):
                    continue
                if not any(in_brush(b, p, m) for b in near):
                    return p
    return None


def pillar_rock(x, y, r, k, fl):
    if clear_below(x, y, r + 48):
        b = prism([(px, py, SLAB_TOP + 8) for (px, py) in blob(x, y, r, 7, 31 * k + 7)], fl - 8, ROCK2, ROCK2)
        if not clashes(b):
            D(b)


def lights_in(name, step=384, bright=120):
    x0, y0, x1, y1, st, fl = PL[name]
    bright = max(bright, 210)
    if min(x1 - x0, y1 - y0) < 600:
        step = min(step, 256)
    deep = fl < TUN_Z           # (a place a level down is tall: its lamps hang at mid height on a rod)
    lz = fl + 220 if deep else SLAB_TOP - 40
    lamps = Ent("func_illusionary")
    nx, ny = max(1, int((x1 - x0) // step)), max(1, int((y1 - y0) // step))
    for a in range(nx):
        for b in range(ny):
            lx, ly = x0 + (x1 - x0) * (a + 0.5) / nx, y0 + (y1 - y0) * (b + 0.5) / ny
            # (v6) not inside a boiler, a pillar or a trench's mass: the nearest clear spot in the place
            spot = clear_spot(lx, ly, lz, 32, REG, inside=(x0 + 40, y0 + 40, x1 - 40, y1 - 40))
            if spot is None:
                continue
            lx, ly, lz_ = spot
            point("light", lx, ly, lz_, _light="%s %d" % (PSTYLE[st][2], bright))
            if deep:
                lamps.brushes.append(box(lx - 2, ly - 2, lz_ + 18, lx + 2, ly + 2, SLAB_TOP, "CSTRIKE_ME4METL"))
                lamps.brushes.append(box(lx - 12, ly - 12, lz_ + 12, lx + 12, ly + 12, lz_ + 18, PSTYLE[st][3]))
            else:
                lamps.brushes.append(box(lx - 12, ly - 12, SLAB_TOP - 7, lx + 12, ly + 12, SLAB_TOP - 1, PSTYLE[st][3]))
    ents.append(lamps)
    if PSTYLE[st][4]:
        point("ambient_generic", (x0 + x1) / 2, (y0 + y1) / 2, fl + 96, message=PSTYLE[st][4], health=4, spawnflags=4, pitch=100)


def cave(name, k):
    """a cave: corners cut off, rock pillars, rock hanging from the ceiling, a raised shelf you walk up onto"""
    x0, y0, x1, y1, st, fl = PL[name]
    group("under:" + name)
    for (ax, ay, sx, sy) in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
        tri = [(ax, ay, SLAB_TOP), (ax + sx * 224, ay, SLAB_TOP), (ax, ay + sy * 224, SLAB_TOP)]
        tb_ = prism(tri, fl - 8, ROCK2, ROCK2)
        if clear_below(ax + sx * 75, ay + sy * 75, 80) and not clashes(tb_):
            D(tb_)
    w, h = x1 - x0, y1 - y0
    spots = [(0.3, 0.3), (0.7, 0.7), (0.3, 0.75), (0.7, 0.25)] if max(w, h) < 1400 else \
            [(0.3, 0.15), (0.7, 0.35), (0.3, 0.55), (0.7, 0.75), (0.35, 0.9)] if h > w else [(0.15, 0.3), (0.35, 0.7), (0.55, 0.3), (0.75, 0.7), (0.9, 0.35)]
    for m, (u, v) in enumerate(spots):
        pillar_rock(x0 + u * w, y0 + v * h, 72 + 18 * (m % 3), k * 7 + m, fl)
    for m, (u, v) in enumerate([(0.5, 0.5), (0.2, 0.9) if h > w else (0.9, 0.2)]):     # the ceiling coming down
        x, y = x0 + u * w, y0 + v * h
        if clear_below(x, y, 140):
            D(frustum(blob(x, y, 130, 6, k * 13 + m), -420, SLAB_TOP + 8, 1.0, ROCK2))
    for m, (u, v) in enumerate([(0.55, 0.12) if h > w else (0.12, 0.55)]):            # a shelf 48 up, a slope onto it
        x, y = x0 + u * w, y0 + v * h
        if clear_below(x, y, 200):
            poly = blob(x, y, 180, 7, k * 5 + 1)
            D(prism([(px, py, fl + 24 + 24 * (px - x) / 180.0) for (px, py) in poly], fl - 8, ROCK2, ROCK2, topscale=2))
    lights_in(name, step=320, bright=230)


# the cellars under the warehouses: brick piers, barrels and crates, a work bench
for nm in ("west cellars", "east cellars"):
    group("under:" + nm)
    x0, y0, x1, y1, st, fl = PL[nm]
    for x in range(int(x0) + 192, int(x1) - 96, 320):
        for y in (y0 + 160, y1 - 160):
            if clear_below(x, y, 56):
                D(box(x - 24, y - 24, fl, x + 24, y + 24, SLAB_TOP, "CSTRIKE_WR4RGH"))
    for k, x in enumerate(range(int(x0) + 96, int(x1) - 96, 448)):
        y = y0 + 64 if k % 2 else y1 - 128
        if clear_below(x + 32, y + 32, 72):
            crate(x, y, fl, 64, big=bool(k % 2))
    lights_in(nm, step=320, bright=210)
# the cistern under the market: columns, a water channel down its middle, steps up to the sewer and the cellars' tunnel
group("under:cistern")
x0, y0, x1, y1, st, fl = PL["cistern"]
for x in (-768, -512, -256, 0):
    for y in (0, 320):
        if clear_below(x, y, 40):
            D(box(x - 24, y - 24, fl, x + 24, y + 24, SLAB_TOP, "-0TNNL_W12A"))
W(box(x0, 128, -400, x1, 192, -390, "!WATERBLUE"))
stairs(-448, 352, -256, 448, fl, TUN_Z, "n", side="-0TNNL_W12A", top="-0TNNL_FLR1B", name="cistern north steps")
stairs(-704, -128, -512, -32, fl, TUN_Z, "s", side="-0TNNL_W12A", top="-0TNNL_FLR1B", name="cistern south steps")
lights_in("cistern", step=384, bright=150)
# the sewer: a channel down its middle (16 down, water), ledges either side
group("under:sewer")
W(box(-1536, 576, TUN_Z - 16, 1408, 640, TUN_Z - 6, "!WATERBLUE"))
point("ambient_generic", -600, 608, TUN_Z + 64, message="ambience/drips.wav", health=4, spawnflags=4, pitch=90)
# the customs vault (tier 5): strongboxes, one grate way in from the sewer; its escape (below)
group("under:customs vault")
lights_in("customs vault", step=192, bright=240)
for (x, y) in [(944, 160), (944, 300), (720, 136)]:
    crate(x, y, TUN_Z, 64)
# the old reservoir under the first terrace: columns in rows, a dry channel
group("under:old reservoir")
x0, y0, x1, y1, st, fl = PL["old reservoir"]
for x in range(int(x0) + 224, int(x1) - 96, 256):
    for y in (y0 + 192, y0 + 448, y1 - 192):
        if clear_below(x, y, 40):
            D(box(x - 24, y - 24, fl, x + 24, y + 24, SLAB_TOP, "-0TNNL_W12A"))
lights_in("old reservoir", step=384, bright=150)
# the sea caves: cut corners, rock pillars, hanging rock, a shelf; blue light from the water at the mouth
cave("sea caves", 3)
# (pass 2) the pump gallery under the fuel depot's tanks: pump blocks in a row, pipes along the walls
group("under:pump gallery")
x0, y0, x1, y1, st, fl = PL["pump gallery"]
for k, x in enumerate(range(int(x0) + 256, int(x1) - 128, 256)):
    if clear_below(x, -1700, 80):
        P(box(x - 48, -1748, fl, x + 48, -1652, fl + 64, "CSTRIKE_ME2RSTW", top=STEEL))
for y in (y0 + 24, y1 - 40):
    NC(box(x0 + 16, y, fl + 112, x1 - 16, y + 16, fl + 128, "CSTRIKE_ME4METL"))
lights_in("pump gallery", step=320, bright=200)
# the crypt under the cemetery chapel: tomb niches along its walls, two rows of stone piers
group("under:crypt")
x0, y0, x1, y1, st, fl = PL["crypt"]
for x in range(int(x0) + 128, int(x1) - 64, 192):
    for y in (y0 + 96, y1 - 96):
        if clear_below(x, y, 40):
            D(box(x - 20, y - 20, fl, x + 20, y + 20, SLAB_TOP, "-0csSandWall"))
for x in range(int(x0) + 64, int(x1) - 64, 128):
    if clear_below(x + 32, y1 - 40, 24):
        P(box(x, y1 - 48, fl, x + 64, y1 - 16, fl + 40, "SandCCrete", top="SandTrim"))
lights_in("crypt", step=256, bright=170)
# the smugglers' tunnel: timber frames along it, a cart
group("under:smugglers")
for fx in range(1216, 2560, 384):
    if any(cx(i) - 48 <= fx <= cx(i + 1) + 48 for (i, j) in HATCHES if cx(j) < -64 and cx(j + 1) > -256):
        continue
    D(box(fx, -256, TUN_Z, fx + 16, -240, SLAB_TOP - 16, "OUT_WD"))
    D(box(fx, -80, TUN_Z, fx + 16, -64, SLAB_TOP - 16, "OUT_WD"))
    NC(box(fx, -256, SLAB_TOP - 16, fx + 16, -64, SLAB_TOP, "OUT_WD"))
P(box(1900, -232, TUN_Z, 1996, -176, TUN_Z + 48, "CSTRIKE_ME2RSTW", top=STEEL))
# lighting along the tunnels; a painted band along their walls in the place's color
BAND = {"~SPOTYELLOW": "YELLOW", "~LIGHT3A": "YELLOW", "~LIGHT5A": "C1A3YELLOW", "~SPOTRED": "RED", "~SPOTGREEN": "GLASSGREEN",
        "~SPOTBLUE": "GLASSBLUE1"}
for name, tx0, ty0, tx1, ty1 in TUNNELS:
    lx, ly = tx1 - tx0, ty1 - ty0
    st = TUNNEL_STYLE.get(name, "cellar")
    nl = max(1, int(max(lx, ly) // 448))
    lamps = Ent("func_illusionary")
    for k in range(nl):
        f = (k + 0.5) / nl
        x = tx0 + lx * (f if lx >= ly else 0.5)
        y = ty0 + ly * (f if ly > lx else 0.5)
        if any(a <= x < c and b <= y < d for (_n, a, b, c, d, _s, _f) in PLACES):
            continue
        point("light", x, y, SLAB_TOP - 24, _light="%s 130" % PSTYLE[st][2])
        lamps.brushes.append(box(x - 12, y - 12, SLAB_TOP - 4, x + 12, y + 12, SLAB_TOP, PSTYLE[st][3]))
    if lamps.brushes:
        ents.append(lamps)
    if st not in ("grate", "smuggler", "cave") and max(lx, ly) > 256:
        stripe = Ent("func_illusionary")
        band = BAND[PSTYLE[st][3]]
        if lx >= ly:
            stripe.brushes.append(box(tx0, ty0, TUN_Z + 44, tx1, ty0 + 1, TUN_Z + 52, band, scale=2))
            stripe.brushes.append(box(tx0, ty1 - 1, TUN_Z + 44, tx1, ty1, TUN_Z + 52, band, scale=2))
            ends_ = ((tx0 + 48, (ty0 + ty1) / 2), (tx1 - 48, (ty0 + ty1) / 2))
        else:
            stripe.brushes.append(box(tx0, ty0, TUN_Z + 44, tx0 + 1, ty1, TUN_Z + 52, band, scale=2))
            stripe.brushes.append(box(tx1 - 1, ty0, TUN_Z + 44, tx1, ty1, TUN_Z + 52, band, scale=2))
            ends_ = (((tx0 + tx1) / 2, ty0 + 48), ((tx0 + tx1) / 2, ty1 - 48))
        for (sx_, sy_) in ends_:
            stripe.brushes.append(box(sx_ - 2, sy_ - 32, SLAB_TOP - 48, sx_ + 2, sy_ + 32, SLAB_TOP - 32, "+0EXIT") if lx >= ly else
                                  box(sx_ - 32, sy_ - 2, SLAB_TOP - 48, sx_ + 32, sy_ + 2, SLAB_TOP - 32, "+0EXIT"))
        ents.append(stripe)

# the customs vault's escape: a ladder up the wall, a red lamp in the crawl, a drop into the cistern
for (vn, ex0, ey0, ex1, ey1, wside, along) in ESCAPES:
    group("under:" + vn)
    vx0, vy0, vx1, vy1, _st, vfl = PL[vn]
    wall_ = {"e": vx1, "w": vx0, "n": vy1, "s": vy0}[wside]
    inward = {"e": -1, "w": 1, "n": -1, "s": 1}[wside]
    lad = Ent("func_wall", rendermode=4, renderamt=255)
    fl_ = Ent("func_ladder")
    lad.brushes.append(box(min(wall_, wall_ + 4 * inward), along - 24, vfl, max(wall_, wall_ + 4 * inward), along + 24, ESC_Z + 8, "{CSTRIKE_LE6LAD"))
    fl_.brushes.append(box(min(wall_, wall_ + 12 * inward), along - 24, vfl, max(wall_, wall_ + 12 * inward), along + 24, ESC_Z + 8, "AAATRIGGER"))
    connector("ladder", vn + " escape", (wall_ + 26 * inward, along, vfl), (inward, 0), (wall_ - 20 * inward, along, ESC_Z), (-inward, 0))
    ents.append(lad)
    ents.append(fl_)
    point("light", (ex0 + ex1) / 2, (ey0 + ey1) / 2, ESC_Z + 48, _light="255 120 100 90")
    BLOCKED.append((ex0 - 96, ey0 - 96, ex1 + 96, ey1 + 96))

# --- loot below
LOOT += [(-1500, -1000, TUN_Z + 8, 3, "default"), (-600, -900, TUN_Z + 8, 3, "default"),      # the west cellars
         (400, -1000, TUN_Z + 8, 3, "default"),                                               # the east cellars
         (-700, 300, -384 + 8, 3, "default"),                                                 # the cistern
         (820, 240, TUN_Z + 8, 5, "default"),                                                 # the customs vault
         (-1000, 1700, TUN_Z + 8, 3, "default"),                                              # the old reservoir
         (2900, 200, TUN_Z + 8, 3, "default"),                                                # the sea caves
         (-2656, 400, TUN_Z + 8, 3, "default"),                                               # the culvert
         (2200, -160, TUN_Z + 8, 3, "default"),                                               # the smugglers' tunnel
         (2944, -1800, TUN_Z + 8, 3, "default"), (-1660, 2800, TUN_Z + 8, 3, "default")]    # (pass 2) the pump gallery, the crypt
WEAP += [(-1200, -900, TUN_Z + 8, "smgs", 3), (900, -1150, TUN_Z + 8, "smgs", 3), (-300, 0, -384 + 8, "smgs", 3),
         (-1400, 1500, TUN_Z + 8, "smgs", 3), (3100, 0, TUN_Z + 8, "smgs", 3), (-2656, -400, TUN_Z + 8, "smgs", 3),
         (700, 330, TUN_Z + 8, "rifles", 5), (-600, 608 + 64, TUN_Z + 8, "pistols", 2),
         (2700, -1500, TUN_Z + 8, "smgs", 3), (-1500, 2700, TUN_Z + 8, "smgs", 3)]


# ---------------------------------------------------------------------------------------
# the quays' ladders out of the water: the listed ones (the ship's pilot ladders, the jetties, the mole), then every
# ~576 along each quay wall (shifted a little where something stands there)
group("quay")
WATER_STEPS = [("quay west", -3072, -2720, -2976, -2240, "n", SEA_Z, "w"),        # (x0, y0, x1, y1, the way up, the floor,
               ("quay east", 400, -1888, 912, -1792, "e", SEA_Z, "n"),            #  the way off at the top)
               ("canal mouth", 16, -1888, 368, -1792, "w", SEA_Z, "n"),           # (pass 2: the sims' long swims were at the
               ("basin e", 2208, -1776, 2304, -1296, "n", SEA_Z, "e"),            #  canal's mouth and in the fishing basin)
               ("fort e", -1280, -3040, -1184, -2560, "n", SEA_Z, "w"),           # (and by the harbor fort's north-east corner)
               ("fishing basin", 1280, -1776, 1376, -1296, "n", SEA_Z, None),
               ("depot w", 2208, -2720, 2304, -2240, "n", SEA_Z, "e"),
               ("depot s", 3136, -3552, 3232, -3072, "n", SEA_Z, None),
               ("mole w", -3424, -2720, -3328, -2240, "n", SEA_Z, "e"),
               ("canal s", -256, -1744, -160, -1520, "n", CANAL_Z, "w"),
               ("canal mid", -256, -1296, -160, -1072, "n", CANAL_Z, "w"),
               ("canal n", -256, -912, -160, -768, "n", CANAL_Z, None)]
water_steps = 0
for (wn, xa, ya, xb, yb, d_, zf, off_) in WATER_STEPS:
    group("watersteps:" + wn)
    room = box(xa + 1, ya + 1, zf + 1, xb - 1, yb - 1, QUAY_Z - 1, "NULL")
    if clashes(room, grp="watersteps-room"):
        print("  no room for the harbor steps %s: %s" % (wn, [(o.group, [round(v) for v in o.bounds]) for o in clashes(room, grp="watersteps-room")][:3]))
        continue
    stairs(xa, ya, xb, yb, zf, QUAY_Z, d_, side=QWALL, top=CONC_F, name="harbor steps " + wn, out_top=off_,
           out_bottom="e" if wn.startswith("canal") else None)       # (the canal's: off the foot sideways, into the canal)
    BLOCKED.append((xa - 48, ya - 48, xb + 48, yb + 48))
    water_steps += 1
print("harbor steps: %d of %d" % (water_steps, len(WATER_STEPS)))
group("quay")
# ledges along the walls in the water, 16 over its surface (the engine's water jump lifts a swimmer onto a ledge that
# close when he swims into it; the bench sims saw bots float for minutes beside ladders and over the steps' deep end),
# with three steps up to the quay every ~400 (or the ship's deck through a bulwark gap). Where a step or a bridge is in
# the way, the ledge stops there
LEDGE_Z = WATER_Z + 16
LEDGE_W = 48
ledge_n = ledge_steps = 0


def ledge_run(a0, a1, e, face, top=QUAY_Z, step_at=None, name="ledge"):
    """a ledge along a wall: the wall's line is x = e (faces e/w) or y = e (faces n/s), from a0 to a1 along it; the water
    on the `face` side. step_at: where the steps go (else every ~400)"""
    global ledge_n, ledge_steps
    keep = GROUP
    group("ledge:" + name)
    along_x = face in "ns"
    sgn = {"s": -1, "n": 1, "w": -1, "e": 1}[face]
    w0, w1 = sorted((e, e + sgn * LEDGE_W))

    def rect(p, q):
        return (p, w0, q, w1) if along_x else (w0, p, w1, q)
    # free stretches (a test box from the floor to head height over the ledge)
    free, k, a = [], a0, None
    while k < a1:
        r = rect(k, min(k + 32, a1))
        mid = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
        floor = ground(*mid)
        ok = (ci(mid[0]), ci(mid[1])) in SEA and not clashes(box(r[0] + 1, r[1] + 1, floor + 1, r[2] - 1, r[3] - 1, LEDGE_Z + 72, "NULL"), grp="ledge-room")
        if ok and a is None:
            a = k
        if not ok and a is not None:
            free.append((a, k))
            a = None
        k += 32
    if a is not None:
        free.append((a, a1))
    if os.environ.get("DEBUG_LEDGES"):
        print("  ledge %s: free %s" % (name, free))
    # (keep 48 clear of whatever stops a ledge: the foot of a flight of harbor steps)
    run = (top - LEDGE_Z) * 2          # (32 a step of 16)
    # (only there: elsewhere the ledge runs right up to what stops it, so no notch of open water is left against a
    # harbor flight's top or the ship's bow; a short pocket gets a flight at its end and a ledge of 72+ before it)
    def by_foot(pt):        # (a harbor flight's foot near this end of a stretch: keep 48 clear of it)
        wx, wy = (pt, e + sgn * 24) if along_x else (e + sgn * 24, pt)
        for (_n, xa, ya, xb, yb, d_, _zf, _o) in WATER_STEPS:
            fx0, fy0, fx1, fy1 = (xa, ya, xb, ya + 32) if d_ == "n" else (xa, ya, xa + 32, yb)
            if fx0 - 80 <= wx <= fx1 + 80 and fy0 - 80 <= wy <= fy1 + 80:
                return True
        return False
    free = [(p + (48 if p != a0 and by_foot(p) else 0), q - (48 if q != a1 and by_foot(q) else 0)) for (p, q) in free]
    for (p, q) in free:
        # a flight fills the ledge's width, so it cuts the ledge: each stretch of ledge ends in its own flight (the top at
        # the stretch's end, you step off onto the quay beside it) and nothing is left past the last flight (a ledge you
        # can't leave is a trap). Fixed flight tops (step_at: gaps in a parapet or a bulwark), else stretches of <= 448
        if step_at:
            tops = sorted(t for t in step_at if p + 56 + run <= t <= q)
        else:
            k_ = max(1, int(math.ceil((q - p) / 448.0)))
            tops = [p + (q - p) * (m + 1) / k_ for m in range(k_)] if (q - p) / k_ >= 56 + run else ([q] if q - p >= run + 72 else [])
        start = p
        for t in tops:
            short_ = not (q - p >= 56 + run + 96 or step_at)
            mid_ = rect(p, q)
            if short_ and (ci((mid_[0] + mid_[2]) / 2), ci((mid_[1] + mid_[3]) / 2)) in CANAL:
                continue        # (the canal's short reaches between its crossings: its harbor steps are their way out)
            if t - start < (run + 72 if short_ else 56 + run):
                continue
            r2 = rect(t - run, t)
            cl_ = clashes(box(r2[0] + 1, r2[1] + 1, LEDGE_Z + 1, r2[2] - 1, r2[3] - 1, top + 72, "NULL"), grp="ledge-room")
            if cl_:
                if os.environ.get("DEBUG_LEDGES"):
                    print("  ledge %s: no flight at %d: %s" % (name, t, [(o.group, [round(v) for v in o.bounds]) for o in cl_][:3]))
                continue
            r = rect(start, t - run)
            D(box(r[0], r[1], ground((r[0] + r[2]) / 2, (r[1] + r[3]) / 2), r[2], r[3], LEDGE_Z, QWALL, top=CONC_F, scale=2))
            ledge_n += 1
            stairs(r2[0], r2[1], r2[2], r2[3], LEDGE_Z, top, "e" if along_x else "n", side=QWALL, top=CONC_F,
                   name="ledge steps %s %d" % (name, t), out_top={"s": "n", "n": "s", "w": "e", "e": "w"}[face])
            D(box(r2[0], r2[1], ground((r2[0] + r2[2]) / 2, (r2[1] + r2[3]) / 2), r2[2], r2[3], LEDGE_Z - 8, QWALL, top=CONC_F, scale=2))  # (its footing)
            ledge_steps += 1
            start = t
    group(keep)


for (x0, y0, x1, y1, face) in RUNS:
    if face in "ns":
        ledge_run(x0, x1, y0, face, name="quay %d,%d" % (x0, y0))
    else:
        ledge_run(y0, y1, x0, face, name="quay %d,%d" % (x0, y0))
ledge_run(ARM[0], ARM[2], ARM[3], "n", step_at=[1650 + 48, 2050 + 48], name="arm n")
ledge_run(ARM[0] + 96, ARM[2], ARM[1], "s", step_at=[1600 + 48, 1950 + 48], name="arm s")
ledge_run(DEPOT_JETTY[1], DEPOT_JETTY[3], DEPOT_JETTY[0], "w", name="tanker jetty w")
ledge_run(DEPOT_JETTY[1], DEPOT_JETTY[3], DEPOT_JETTY[2], "e", name="tanker jetty e")
ledge_run(SXB, SHIP_X1, SHIP_Y0, "s", top=SHIP_DECK, step_at=[c + 48 for c in PILOTS], name="ship")
print("ledges: %d pieces, %d flights of steps up from them" % (ledge_n, ledge_steps))

quay_ladders, quay_missed = 0, []
for (x, y, face, name, top) in LATER_LADDERS:
    if water_ladder(x, y, face, name, top=top):
        quay_ladders += 1
    else:
        quay_missed.append(name)
for (x0, y0, x1, y1, face) in RUNS:
    L = max(abs(x1 - x0), abs(y1 - y0))
    n = max(1, int(round(L / 576.0)))
    for k in range(n):
        t = (k + 0.5) / n
        for off in (0, 96, -96, 192, -192, 288, -288):
            px = x0 + (x1 - x0) * t + (off if y0 == y1 else 0)
            py = y0 + (y1 - y0) * t + (off if x0 == x1 else 0)
            if not (min(x0, x1) + 48 <= px <= max(x0, x1) - 48 or x0 == x1) or not (min(y0, y1) + 48 <= py <= max(y0, y1) - 48 or y0 == y1):
                continue
            if water_ladder(px, py, face, "quay ladder %d,%d" % (px, py)):
                quay_ladders += 1
                BLOCKED.append((px - 64, py - 64, px + 64, py + 64))
                break
        else:
            quay_missed.append((x0, y0, x1, y1, face, k))
print("quay ladders: %d; not placed: %s" % (quay_ladders, quay_missed))

# bollards along the quays (low cover at the water's edge)
bollards = 0
for (x0, y0, x1, y1, face) in RUNS:
    f = OUT[face]
    L = max(abs(x1 - x0), abs(y1 - y0))
    for k in range(int(L // 384)):
        t = (k * 384 + 192) / L
        px, py = x0 + (x1 - x0) * t - f[0] * 40, y0 + (y1 - y0) * t - f[1] * 40
        b_ = box(px - 12, py - 12, 0, px + 12, py + 12, 28, STEEL, top="CSTRIKE_ME2DRST")
        if any(a - 24 <= px <= c + 24 and b - 24 <= py <= d + 24 for (a, b, c, d) in BLOCKED + RAIL_STRIPS) or clashes(b_):
            continue
        P(b_)
        bollards += 1

# (more of the high layer on foot: every roof with stairs up gets a ladder down outside, its second way)
ROOF_POINTS = [(p[0], p[1], p[2], p[3] if len(p) > 3 else ()) for p in ROOF_PTS]

roof_ladders, roof_missed = 0, []


def roof_under(x, y, z):
    best = None
    for b in REG:
        if b.group.startswith(EXEMPT) or getattr(b, "noclip", False) or getattr(b, "kind", None) in ("ladder", "treeclip", "foliage"):
            continue
        bd = b.bounds
        if bd[0] <= x <= bd[3] and bd[1] <= y <= bd[4] and abs(bd[5] - z) <= 24 and bd[5] - bd[2] <= 64 and \
                bd[3] - bd[0] >= 96 and bd[4] - bd[1] >= 96 and _inside(b.poly, x, y):
            if best is None or abs(bd[5] - z) < abs(best.bounds[5] - z):
                best = b
    if best is None:
        return None
    # (br_port) the whole roof: every piece of the same group at the same height round a stair hole
    class _Roof:
        pass
    r = _Roof()
    r.group = best.group
    t = best.bounds[5]
    parts = [b for b in REG if b.group == best.group and abs(b.bounds[5] - t) < 1 and b.bounds[5] - b.bounds[2] <= 64 and
             b.bounds[3] - b.bounds[0] >= 32 and b.bounds[4] - b.bounds[1] >= 32]
    r.bounds = (min(b.bounds[0] for b in parts), min(b.bounds[1] for b in parts), min(b.bounds[2] for b in parts),
                max(b.bounds[3] for b in parts), max(b.bounds[4] for b in parts), t)
    r.parts = parts
    return r


def cut_parapet(grp, side, ex, c, top, w=64):
    """take a w-wide gap out of a roof's parapet (PARAPET high on its edge) where a ladder comes up"""
    for b in list(world.brushes):
        if getattr(b, "group", None) != grp:
            continue
        bx0, by0, bz0, bx1, by1, bz1 = b.bounds
        if abs(bz0 - top) > 1 or abs(bz1 - top - PARAPET) > 1:
            continue
        if side in "ns":
            if min(abs(by0 - ex), abs(by1 - ex)) > 1 or not (bx0 < c + w / 2 and bx1 > c - w / 2):
                continue
            pieces = [(bx0, by0, c - w / 2, by1), (c + w / 2, by0, bx1, by1)]
        else:
            if min(abs(bx0 - ex), abs(bx1 - ex)) > 1 or not (by0 < c + w / 2 and by1 > c - w / 2):
                continue
            pieces = [(bx0, by0, bx1, c - w / 2), (bx0, c + w / 2, bx1, by1)]
        tex = b.faces[0][3]
        world.brushes.remove(b)
        REG.remove(b)
        for cell in _cells(b.bounds):
            if b in GRID.get(cell, []):
                GRID[cell].remove(b)
        keep = GROUP
        group(grp)
        for (a0, a1, a2, a3) in pieces:
            if a2 - a0 > 1 and a3 - a1 > 1:
                W(box(a0, a1, bz0, a2, a3, bz1, tex))
        group(keep)


def ladder_sides(doors_):
    """(pass 2) a fire ladder goes up the back (opposite the front door) or a side without a door, the door sides last"""
    if not doors_:
        return ("s", "e", "w", "n")
    back = {"s": "n", "n": "s", "e": "w", "w": "e"}[doors_[0]]
    rest = [d for d in ("s", "e", "w", "n") if d != back and d not in doors_]
    return tuple([back] + rest + [d for d in doors_ if d != back])


def try_roof_ladder(x, y, z, doors_=()):
    global roof_ladders
    rb = roof_under(x, y, z)
    if rb is None:
        return "no roof"
    if any(abs(c["top"][2] - rb.bounds[5]) < 40 and rb.bounds[0] - 40 <= c["top"][0] <= rb.bounds[3] + 40 and
           rb.bounds[1] - 40 <= c["top"][1] <= rb.bounds[4] + 40 for c in CONN if c["name"].startswith("roof ladder")):
        return None             # (this roof has one already)
    x0, y0, _, x1, y1, top = rb.bounds
    keep = GROUP
    for side in ladder_sides(doors_):
        f = OUT[side]
        a0, a1 = (x0, x1) if side in "ns" else (y0, y1)
        mid = (a0 + a1) / 2
        for off in sorted(range(int(a0) + 48 - int(mid), int(a1) - 48 - int(mid) + 1, 32), key=lambda o: -abs(o)):
            c = mid + off
            ex = {"n": y1, "s": y0, "e": x1, "w": x0}[side]
            # the ladder's foot: 64 out from the edge, 64 wide; level ground, no river, trench or structure there
            fx, fy = (c, ex + f[1] * 40) if side in "ns" else (ex + f[0] * 40, c)
            gs = [ground(fx + dx, fy + dy) for dx in (-32, 0, 32) for dy in (-32, 0, 32)]
            if max(gs) - min(gs) > 20 or any(KIND.get((ci(fx + dx), ci(fy + dy))) in ("sea", "steps") or (ci(fx + dx), ci(fy + dy)) in TRENCH_CELLS
                                                                    for dx in (-40, 40) for dy in (-40, 40)) or \
                    max(abs(fx), abs(fy)) > PLAY - 128:
                continue
            g0 = min(gs)
            if top - g0 < 96 or top - g0 > 640:
                continue
            room = box(fx - 32, fy - 32, g0 + 8, fx + 32, fy + 32, top + 64, "NULL")
            if clashes(room, grp="roof-ladder-room", allow=("tree", "bush", "rock", "boulder")):
                continue
            # (the step-off: on the roof, not in its stair hole)
            sx_, sy_ = (c, ex - f[1] * 24) if side in "ns" else (ex - f[0] * 24, c)
            if not any(p.bounds[0] <= sx_ - 16 and sx_ + 16 <= p.bounds[3] and p.bounds[1] <= sy_ - 16 and sy_ + 16 <= p.bounds[4] for p in rb.parts):
                continue
            group(rb.group)
            cut_parapet(rb.group, side, ex, c, top)
            if side in "ns":
                lb = (c - 24, ex if side == "n" else ex - 4, c + 24, ex + 4 if side == "n" else ex)
            else:
                lb = (ex if side == "e" else ex - 4, c - 24, ex + 4 if side == "e" else ex, c + 24)
            ladder(lb[0], lb[1], lb[2], lb[3], g0 - 8, top + 24, side, top_z=top, bottom_z=g0, name="roof ladder:%d,%d" % (x, y))
            BLOCKED.append((fx - 48, fy - 48, fx + 48, fy + 48))
            group(keep)
            roof_ladders += 1
            return None
    group(keep)
    return "no side with room"

for (x, y, z, dr_) in ROOF_POINTS:
    why = try_roof_ladder(x, y, z, dr_)
    if why:
        roof_missed.append((x, y, z, why))
print("roof ladders: %d added; not placed at %s" % (roof_ladders, roof_missed))

# ---------------------------------------------------------------------------------------
# cover in the open: rocks and trees on the hills, bushes; the port's clutter; street lamps


def steep(x, y, r=56):
    """too steep to stand on round x, y (cover there leaves ledges you can't step off onto the slope)"""
    zs = [ground(x + dx, y + dy) for dx in (-r, 0, r) for dy in (-r, 0, r)]
    return max(zs) - min(zs) > 0.66 * 2 * r


def blocked(x, y, m=0, pads=True):
    if abs(x) > PLAY - 192 or abs(y) > PLAY - 192:
        return True
    if steep(x, y):
        return True
    i, j = ci(x), ci(y)
    for di in (-1, 0, 1):
        for dj in (-1, 0, 1):
            k = KIND.get((i + di, j + dj)) or ""
            if k in ("sea", "cut", "steps") or (k.startswith("mesa") and (di or dj) and not (KIND.get((i, j)) or "").startswith("mesa")):
                return True
    if near_road(x, y, m):
        return True
    if pads:
        for name, x0, y0, x1, y1, z in PADS:
            if x0 - m <= x <= x1 + m and y0 - m <= y <= y1 + m:
                return True
    for (x0, y0, x1, y1) in BLOCKED:
        if x0 - m <= x <= x1 + m and y0 - m <= y <= y1 + m:
            return True
    return False


def rnd(seed):
    seed = (seed * 1103515245 + 12345) & 0x7FFFFFFF
    return seed, seed / 0x7FFFFFFF


seed = 11
trees = rocks = bushes = 0

# supply drop spots (open ground; cover keeps 160 clear of them)
DROPS = [(-2900, 120), (-640, 460), (880, 720), (-2200, 1380), (-2700, 2760), (2250, 2650), (1900, 220), (-2900, -900)]


def drop_ok(x, y):
    """a crate lands here and bots can stand beside it: no water, trench or steps under it or 96 round it, outside
    every structure's footprint, well back from the water, the ground even"""
    for dx in (-96, 0, 96):
        for dy in (-96, 0, 96):
            k = KIND.get((ci(x + dx), ci(y + dy))) or ""
            if k in ("sea", "cut", "steps"):
                return False
    if abs(x) > PLAY - 384 or abs(y) > PLAY - 384:
        return False
    if any(x0 - 48 <= x <= x1 + 48 and y0 - 48 <= y <= y1 + 48 for (x0, y0, x1, y1) in BLOCKED):
        return False
    if any(math.hypot(cx(i) + CELL / 2 - x, cx(j) + CELL / 2 - y) < 400 for (i, j) in SEA):
        return False
    if near_road(x, y, 16):
        return False
    zs = [ground(x + dx, y + dy) for dx in (-64, 0, 64) for dy in (-64, 0, 64)]
    return max(zs) - min(zs) <= 24


def dry(x, y):
    """the nearest spot to x, y where drop_ok holds (rings of 64)"""
    for r in range(0, 1281, 64):
        n = max(1, int(2 * math.pi * r / 64))
        for k in range(n):
            a = 2 * math.pi * k / n
            px, py = int(round((x + r * math.cos(a)) / 32) * 32), int(round((y + r * math.sin(a)) / 32) * 32)
            if drop_ok(px, py):
                return (px, py)
    raise SystemExit("no dry ground near the supply drop at %d %d" % (x, y))


_moved = [(d, dry(*d)) for d in DROPS]
for a, b in _moved:
    if a != b:
        print("supply drop %s moved to %s (water, a trench or a structure)" % (a, b))
DROPS = [b for _, b in _moved]


def near_drop(x, y, r):
    return any(math.hypot(x - dx, y - dy) < r + 160 for dx, dy in DROPS)
def tree(x, y, z, u, v):
    """a trunk and irregular foliage from head height up (blocks sight; walk round it)"""
    global trees
    r = 52 + 34 * u
    top = z + 168 + 90 * v
    trunk = box(x - 12, y - 12, ground4(x, y, 12) - 32, x + 12, y + 12, z + 64, "OUT_WD", top="OUT_WD")
    base = blob(x, y, r, 7, int(u * 1e6) + 3, turn=v * 3)
    leaves = prism([(px, py, top) for (px, py) in base], z + 48, "OUT_SHRB1", "OUT_SHRB1")      # (its room, for placing)
    group("tree")
    if near_drop(x, y, r) or clashes(trunk, allow=("tree", "rock", "bush", "boulder")) or clashes(leaves, allow=("tree", "rock", "bush", "boulder")):
        return
    # 40 of open ground between canopies (no slots to drop into between them, on a slope least of all)
    room = prism([(px, py, top) for (px, py) in blob(x, y, r + 40, 7, int(u * 1e6) + 3, turn=v * 3)], z - 32, "NULL", "NULL")
    group("tree-room")
    near = clashes(room, allow=("rock", "bush", "boulder"))
    group("tree")
    if any(o.group == "tree" for o in near):
        return
    # a pine: three tiers, each narrower, the top one to a point; the lowest starts at head height
    hgt = top - (z + 48)
    tiers = [(z + 48, z + 48 + 0.42 * hgt, 1.0, 0.62), (z + 40 + 0.36 * hgt, z + 48 + 0.72 * hgt, 0.78, 0.4), (z + 40 + 0.66 * hgt, top, 0.52, 0.0)]
    for (zb_, zt_, sc, st_) in tiers:
        tp = [(x + (px - x) * sc, y + (py - y) * sc) for (px, py) in base]
        fol = frustum(tp, zb_, zt_, st_, "OUT_SHRB1", scale=2)      # (scale 2: a quarter of the lightmap)
        NC(fol)
        fol.kind = "foliage"
    NC(trunk)
    trunk.prop = True
    # what you bump into: one box round the lowest tier, from the ground to the top
    xs_, ys_ = [p[0] for p in base], [p[1] for p in base]
    cb = prism([(px, py, top) for (px, py) in base], ground4(x, y, r) - 16, "CLIP", "CLIP")      # (the canopy's own outline)
    cb.kind = "treeclip"
    D(cb)
    BLOCKED.append((x - r - 8, y - r - 8, x + r + 8, y + r + 8))
    trees += 1


def poly_gap(pa, pb):
    """the smallest distance between two convex polygons' outlines (0 if they cross)"""
    def seg(p, a, b_):
        dx, dy = b_[0] - a[0], b_[1] - a[1]
        t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy or 1.0)))
        return math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy)
    if any(_inside(pb, *p) for p in pa) or any(_inside(pa, *p) for p in pb):
        return 0.0
    return min(min(seg(p, pb[k], pb[(k + 1) % len(pb)]) for k in range(len(pb)) for p in pa),
               min(seg(p, pa[k], pa[(k + 1) % len(pa)]) for k in range(len(pa)) for p in pb))


def rock(x, y, z, r, h, k, spire=False):
    """a boulder: an irregular block with a tilted top (spire: a top too steep to stand on: a tall outcrop
    nobody can be dropped onto and stuck on)"""
    global rocks
    poly = blob(x, y, r, 5 + k % 3, k, squash=0.65 + 0.35 * ((k * 7) % 10) / 10.0, turn=k * 0.7)
    ax, ay = (1.15 * math.cos(k), 1.15 * math.sin(k)) if spire else (0.25 * math.cos(k), 0.25 * math.sin(k * 1.7))
    b = prism([(px, py, z + h + ax * (px - x) + ay * (py - y)) for (px, py) in poly], z - 48, ROCK2, ROCK2)
    group("rock")
    if near_drop(x, y, r) or clashes(b, allow=("rock",)):
        return
    # rocks stand 40 apart: a near miss (or a V where two meet) leaves a slot a player drops into
    for c in _cells((b.bounds[0] - 48, b.bounds[1] - 48, 0, b.bounds[3] + 48, b.bounds[4] + 48, 0)):
        for o in GRID.get(c, ()):
            if o.group == "rock" and poly_gap(b.poly, o.poly) < 40:
                return
    D(b)
    b.prop = True
    BLOCKED.append((x - r - 24, y - r - 24, x + r + 24, y + r + 24))
    rocks += 1


def ground4(x, y, r):
    return min(ground(x - r, y - r), ground(x + r, y + r), ground(x - r, y + r), ground(x + r, y - r))


def level(x, y, r):
    zs = [ground(x + dx, y + dy) for dx in (-r, 0, r) for dy in (-r, 0, r)]
    return max(zs) - min(zs) < 0.22 * 2 * r      # (gentle ground only)


# rock outcrops and cypresses on the free hillsides (not on the pads: the town and the port have their own clutter)
for f in range(30):
    seed, u = rnd(seed)
    seed, v = rnd(seed)
    seed, w_ = rnd(seed)
    fx, fy = -PLAY + 300 + u * (2 * PLAY - 600), -PLAY + 300 + v * (2 * PLAY - 600)
    if blocked(fx, fy, 48):
        continue
    big = 80 + 60 * w_
    rock(fx, fy, ground4(fx, fy, big), big, 60 + 90 * w_, f * 13 + 5)
    for k in range(int(1.5 * w_)):
        seed, a = rnd(seed)
        seed, d = rnd(seed)
        x, y = fx + math.cos(a * 6.283) * (big + 70 + 90 * d), fy + math.sin(a * 6.283) * (big + 70 + 90 * d)
        if blocked(x, y, 24):
            continue
        r = 40 + 40 * d
        rock(x, y, ground4(x, y, r), r, 40 + 40 * a, f * 31 + k)
for (x, y, z) in EXTRA_TREES:          # (pass 2) the cemetery's cypresses, the villa's olives
    tree(x, y, ground(x, y) if z is None else z, 0.05, 0.5)
for t_ in range(60):
    seed, u = rnd(seed)
    seed, v = rnd(seed)
    x, y = -PLAY + 250 + u * (2 * PLAY - 500), -PLAY + 250 + v * (2 * PLAY - 500)
    if blocked(x, y, 64):
        continue
    tree(x, y, ground(x, y), 0.15 + 0.35 * u, 0.4 + 0.6 * v)
for b_ in range(260):
    seed, u = rnd(seed)
    seed, v = rnd(seed)
    x, y = -PLAY + 250 + u * (2 * PLAY - 500), -PLAY + 250 + v * (2 * PLAY - 500)
    if blocked(x, y, 40):
        continue
    z = ground(x, y)
    b = prism([(px, py, z + 52) for (px, py) in blob(x, y, 46, 6, b_ * 17 + 1)], ground4(x, y, 40) - 16, "OUT_SHRB1", "OUT_SHRB1", scale=2)
    group("bush")
    room = prism([(px, py, z + 140) for (px, py) in blob(x, y, 86, 6, b_ * 17 + 1)], z - 16, "NULL", "NULL")
    wide = prism([(px, py, z + 140) for (px, py) in blob(x, y, 130, 6, b_ * 17 + 1)], z - 16, "NULL", "NULL")
    if near_drop(x, y, 46) or clashes(b, allow=("bush",)) or clashes(room, allow=("bush",)) or \
            any(o.group == "tree" for o in clashes(wide, allow=("bush",))):
        continue
    D(b)
    b.prop = True
    BLOCKED.append((x - 70, y - 70, x + 70, y + 70))
    bushes += 1

# the port's clutter: stacks of crates, pallets and drums on the quays (cover on open concrete)
group("cover:port")
clutter = 0
for k, (x, y) in enumerate([(-3200, -1400), (-2700, -1450), (-2300, -880), (-1560, -1450), (-640, -1500), (-480, -1100),
                            (360, -1450), (760, -1500), (920, -1100), (1120, -1500), (1400, -700), (1800, -1200),
                            (-3000, -700), (-1900, -620), (600, -620), (2100, -1000)]):
    if k % 2:
        continue                # (every other one: the apron stays open)
    b_ = box(x - 48, y - 48, 0, x + 48, y + 48, 64, "SandCrtLrgSd" if k % 2 else "MltryCrteSd",
             top="SandCrtLrgTp" if k % 2 else "MltryCrteTp")
    room = box(x - 96, y - 96, 1, x + 96, y + 96, 120, "NULL")
    if near_drop(x, y, 48) or KIND.get((ci(x), ci(y))) or clashes(room, grp="clutter-room") or any(a - 40 <= x <= c + 40 and b - 40 <= y <= d + 40 for (a, b, c, d) in BLOCKED):
        continue
    P(b_)

    BLOCKED.append((x - 80, y - 80, x + 80, y + 80))
    clutter += 1

# street lamps along the streets and the quay road (evening: the town's lights are on)
group("lamps")
lamps_n = 0
for (w, tex, line) in ROADLINES:
    acc = 0.0
    for k in range(1, len(line)):
        (ax, ay), (bx_, by) = line[k - 1], line[k]
        acc += math.hypot(bx_ - ax, by - ay)
        if acc < 640:
            continue
        acc = 0.0
        tx, ty = bx_ - ax, by - ay
        L = math.hypot(tx, ty) or 1.0
        nx, ny = -ty / L, tx / L
        x, y = bx_ + nx * (w / 2 + 28), by + ny * (w / 2 + 28)
        if blocked(x, y, 8, pads=False) and not any(x0 <= x <= x1 and y0 <= y <= y1 for (_n, x0, y0, x1, y1, _z) in PADS):
            continue
        if any(a - 8 <= x <= c + 8 and b - 8 <= y <= d + 8 for (a, b, c, d) in BLOCKED) or KIND.get((ci(x), ci(y))) in ("sea", "cut", "steps"):
            continue
        post = box(x - 4, y - 4, ground(x, y) - 8, x + 4, y + 4, ground(x, y) + 176, "NULL")
        if clashes(post, grp="lamp-room"):
            continue
        lamp(x, y, ground(x, y), arm=(-nx * 24, -ny * 24))
        BLOCKED.append((x - 24, y - 24, x + 24, y + 24))
        lamps_n += 1
for (x, y) in [(-3300, -1300), (-2000, -1250), (-900, -1250), (-400, -1700), (500, -1250), (1000, -1700), (1500, -1300), (2000, -800)]:
    if not any(a - 8 <= x <= c + 8 and b - 8 <= y <= d + 8 for (a, b, c, d) in BLOCKED) and not clashes(box(x - 4, y - 4, -8, x + 4, y + 4, 240, "NULL"), grp="lamp-room"):
        lamp(x, y, 0, h=240, color="255 214 170", bright=180)
        BLOCKED.append((x - 24, y - 24, x + 24, y + 24))
        lamps_n += 1

# ---------------------------------------------------------------------------------------
# mode data: spawns, loot, floor weapons, supply drops, the zone


def spread(points, k, start):
    """farthest-point picks of k from points"""
    chosen = [start]
    while len(chosen) < k:
        best = max(points, key=lambda p: min((p[0] - c[0]) ** 2 + (p[1] - c[1]) ** 2 for c in chosen))
        chosen.append(best)
    return chosen


def open_spot(x, y, m=64):
    """level open ground (pads allowed: the port and the town are where people land): no water, trench or steps near,
    outside every footprint, flat within 24"""
    if abs(x) > PLAY - 256 or abs(y) > PLAY - 256 or steep(x, y):
        return None
    for di in (-1, 0, 1):
        for dj in (-1, 0, 1):
            if KIND.get((ci(x + di * m), ci(y + dj * m))) in ("sea", "cut", "steps"):
                return None
    if any(x0 - m <= x <= x1 + m and y0 - m <= y <= y1 + m for (x0, y0, x1, y1) in BLOCKED):
        return None
    zs = [ground(x + dx, y + dy) for dx in (-32, 32) for dy in (-32, 32)]
    if max(zs) - min(zs) > 24:
        return None
    return max(zs)


# (the BR plugin calls anything over the crates' median height + 200 "high": surface spots stay under that line)
_cz0 = sorted(z for (x, y, z, t, tb) in LOOT if z >= -250)
HIGH_LINE = _cz0[len(_cz0) // 2] + 200
cands = []
for xg in range(-PLAY + 384, PLAY - 383, 128):
    for yg in range(-PLAY + 384, PLAY - 383, 128):
        z = open_spot(xg, yg)
        if z is not None and z + 8 < HIGH_LINE - 48:
            cands.append((xg, yg, z))
picks = spread(cands, 28, min(cands, key=lambda p: abs(p[0]) + abs(p[1])))
for k, (x, y, z) in enumerate(picks):
    ang = int(math.degrees(math.atan2(-y, -x))) % 360        # face the middle
    point("ls_respawn_point", x, y, z + 36, protect_secs=3, angle=ang)
# drop-in landing spots (ls_marker kind=br_drop, tagged by layer): the respawn points on the surface; one just past
# each stair trench's top tagged below (the spot decides the layer a bot plays); the high ones on decks, roofs and
# booms (truly high: 272+ over the ground beside them), each with a gun beside it
DROP_BELOW = []
for (_n, i0, j0, i1, j1, d_) in TRENCHES:
    tx_, ty_ = {"s": ((cx(i0) + cx(i1)) / 2, cx(j1) + 160), "n": ((cx(i0) + cx(i1)) / 2, cx(j0) - 160),
                "w": (cx(i1) + 160, (cx(j0) + cx(j1)) / 2), "e": (cx(i0) - 160, (cx(j0) + cx(j1)) / 2)}[d_]
    for (ox, oy) in [(r * math.cos(a / 8.0 * math.pi), r * math.sin(a / 8.0 * math.pi)) for r in (0, 96, 160, 256, 352) for a in range(16)]:
        z = open_spot(tx_ + ox, ty_ + oy, m=32)
        if z is not None:
            DROP_BELOW.append((tx_ + ox, ty_ + oy, z))
            break
    else:
        print("no open ground by the trench %s's top" % _n)
DROP_BELOW.append((-680, -1980, SHIP_DECK))             # the ship's deck, by the companionway down into the holds
picks_drop = [(x, y, z, "surface") for (x, y, z) in picks] + [(x, y, z, "below") for (x, y, z) in DROP_BELOW] + \
             [(x, y, z, "high") for (x, y, z) in DROP_HIGH]
for (x, y, z, lay_) in picks_drop:
    point("ls_marker", x, y, z + 8, kind="br_drop", mode="br", layer=lay_)
# the game's own spawn points (it needs some per team; gm_components moves players to the above): spread
game_spawns = spread(cands, 32, cands[len(cands) // 3])
assert len(set(game_spawns)) == 32, len(set(game_spawns))
for k, (x, y, z) in enumerate(game_spawns):
    point("info_player_start" if k % 2 else "info_player_deathmatch", x, y, z + 36, angle=0)

# field crates and guns in the open (spread over the surface)
field = spread([c_ for c_ in cands if not any(math.hypot(c_[0] - p[0], c_[1] - p[1]) < 200 for p in picks)], 14, (0, 0, 0))[1:]
for k, (x, y, z) in enumerate(field):
    if k < 6:
        LOOT.append((x + 40, y + 40, z + 8, 1, "default"))
    else:
        WEAP.append((x - 40, y - 40, z + 8, "smgs" if k % 3 else "pistols", 2 if k % 3 else 1))
# a gun near every drop-in spot (a straight-line check here; the real walk is checked on the nav by navgen --check)
GUN_RUN = 2500


def gun_near(x, y, z, r, dz=100):
    return any(math.hypot(wx - x, wy - y) <= r and abs(wz - 8 - z) < dz for (wx, wy, wz, _t, _r) in WEAP)


added_guns = 0
for (x, y, z, _l) in picks_drop:
    if gun_near(x, y, z, GUN_RUN * 0.55, dz=80):
        continue
    for r_, a_ in [(r, a) for r in (160, 224, 288, 384, 480, 576, 672) for a in range(0, 360, 15)]:
        gx_, gy_ = x + r_ * math.cos(math.radians(a_)), y + r_ * math.sin(math.radians(a_))
        if open_spot(gx_, gy_, m=24) is not None and abs(ground(gx_, gy_) - z) < 48:
            WEAP.append((round(gx_), round(gy_), round(ground(gx_, gy_)) + 8, "pistols", 1))
            added_guns += 1
            break
    else:
        WEAP.append((x + 48, y, z + 8, "pistols", 1))
        added_guns += 1
# fewer floor guns (bench sims, brain on: 14-18 of 20 bots armed when the fight started against br_valley's 4-15, and
# games a little shorter): up to 12 low-tier guns on the open ground dropped where another gun is within 640, never
# leaving a drop-in spot without one within the gun_near reach above
thinned = 0
for w in sorted([w for w in WEAP if w[4] <= 2 and abs(w[2] - 8 - ground(w[0], w[1])) < 24], key=lambda w: (w[4], w[0], w[1])):
    if thinned >= 12:
        break
    rest = [o for o in WEAP if o is not w]
    if not any(math.hypot(o[0] - w[0], o[1] - w[1]) < 640 and abs(o[2] - w[2]) < 100 for o in rest):
        continue
    keep_ = WEAP
    WEAP = rest
    if all(gun_near(x, y, z, GUN_RUN * 0.55, dz=80) for (x, y, z, _l) in picks_drop
           if any(math.hypot(o[0] - x, o[1] - y) <= GUN_RUN * 0.55 and abs(o[2] - 8 - z) < 80 for o in keep_)):
        thinned += 1
    else:
        WEAP = keep_
print("floor guns thinned: %d (%d guns left)" % (thinned, len(WEAP)))
for (x, y, z, tier, table) in LOOT:
    point("ls_loot_container", x, y, z, table=table, tier=tier, items=3 if tier >= 4 else 2)
for (x, y, z, table, tier) in WEAP:
    point("ls_weapon_spawner", x, y, z, item="table:" + table, tier=tier, respawn_secs=0)
for (x, y) in DROPS:
    point("ls_supply_drop", x, y, ground(x, y) + 8, at=-1, table="drop", fall_secs=15)
# the zone: centered over the town, high up (the shrinker's random centers look for open air 64 over the zone's
# height, so it sits above every roof and tower), covering the whole play area
point("ls_safe_zone", 0, 0, 1536, radius=5100, damage=1, targetname="brzone")
point("ls_zone_shrinker", 0, 0, 1536, zone="brzone", start_delay=-1, random_center=1,
      stages="3400:75:55:1 2200:65:50:2 1300:55:45:4 700:45:35:6 300:35:30:10 0:30:30:15")
# one buy zone, out of reach high over the backdrop (a map without any gets one round every spawn point)
bz = Ent("func_buyzone", team=0)
bz.brushes.append(box(3680, 3680, 3360, 3744, 3744, 3424, "AAATRIGGER"))
ents.append(bz)

# ---------------------------------------------------------------------------------------
# light, fog and sound: a summer evening, the sun low in the west-south-west, a warm haze over the sea
point("light_environment", 0, 0, 2048, pitch=-24, angles="0 20 0", _light="255 186 128 250",
      _diffuse_light="120 136 180 110")
point("env_fog", 0, 0, 1536, density="0.00028", rendercolor="196 166 150", startdist=0)
point("ambient_generic", 0, 0, 900, message="ambience/wind1.wav", health=3, spawnflags=1, pitch=100)
point("ambient_generic", -1400, -2000, 64, message="ambience/rd_waves.wav", health=5, spawnflags=4, pitch=100)
point("ambient_generic", 600, -1900, 64, message="ambience/rd_waves.wav", health=5, spawnflags=4, pitch=95)
point("ambient_generic", -1000, 1500, 400, message="ambience/sparrow.wav", health=2, spawnflags=4, pitch=100)
point("ambient_generic", 400, 700, 300, message="ambience/dog3.wav", health=2, spawnflags=4, pitch=100)
point("ambient_generic", -2800, 300, 200, message="ambience/crow.wav", health=2, spawnflags=4, pitch=100)
# ---------------------------------------------------------------------------------------
# lights (v6): none inside a brush (a light in a solid gives nothing). Any that is gets moved to the nearest spot 24
# clear of every brush that stops light; the validator then refuses a light still inside one
_LB = {}
for b in world.brushes + detail.brushes + detail_nc.brushes:
    if blocks_light(b):
        for c in _cells(b.bounds):
            _LB.setdefault(c, []).append(b)


def _light_brushes(x, y, r=0):
    out, seen = [], set()
    for gx_ in range(int((x - r) // 256), int((x + r) // 256) + 1):
        for gy_ in range(int((y - r) // 256), int((y + r) // 256) + 1):
            for b in _LB.get((gx_, gy_), ()):
                if id(b) not in seen:
                    seen.add(id(b))
                    out.append(b)
    return out


def lights_inside():
    bad = []
    for e in ents:
        if e.keys["classname"] in ("light", "light_spot"):
            p = tuple(float(v) for v in e.keys["origin"].split())
            if any(in_brush(b, p, 0.5) for b in _light_brushes(p[0], p[1])):
                bad.append((e, p))
    return bad


# faces nobody sees (v6): a face of a detail brush (rocks, trees, props, posts) wholly under the ground is NULL (no
# lightmap, nothing for the compiler to keep)
nulled = 0
for b in detail.brushes + detail_nc.brushes:
    vs = getattr(b, "verts", None)
    if not vs:
        continue
    for k_, f_ in enumerate(b.faces):
        v_ = vs[k_] if k_ < len(vs) else None
        if not v_ or f_[3] in ("NULL", "CLIP") or max(abs(p_[0]) for p_ in v_) > PLAY or max(abs(p_[1]) for p_ in v_) > PLAY:
            continue
        if all(KIND.get((ci(p_[0]), ci(p_[1]))) not in ("sea", "cut", "steps") and SLAB_TOP + 1 <= p_[2] <= ground(p_[0], p_[1]) - 1 for p_ in v_) and \
                all(KIND.get((ci(p_[0]), ci(p_[1]))) == KIND.get((ci(v_[0][0]), ci(v_[0][1]))) for p_ in v_):
            b.faces[k_] = (f_[0], f_[1], f_[2], "NULL", f_[4], f_[5])
            nulled += 1
print("faces under the ground made NULL: %d" % nulled)

# spawns (v6): a player standing at every spawn point fits (the Checks found 6 of v6's first spawns stuck in a prop
# or with their feet in the slope); one that doesn't moves to the nearest spot where he does
def spawn_fits(x, y):
    """the feet height a player standing at x, y would have, if he fits there (ground under all of him, nothing in him)"""
    gs = [ground(x + dx, y + dy) for dx in (-16, 0, 16) for dy in (-16, 0, 16)]
    if max(gs) - min(gs) > 18 or KIND.get((ci(x), ci(y))) in ("sea", "cut", "steps") or max(abs(x), abs(y)) > PLAY - 64:
        return None
    feet = max(gs) + 1
    hull = box(x - 17, y - 17, feet, x + 17, y + 17, feet + 73, "NULL")
    if clashes(hull, grp="spawn-check"):
        return None
    if any(in_brush(b, (x + dx, y + dy, feet + dz), 0.5) for b in _light_brushes(x, y, 32) for dx in (-16, 0, 16)
           for dy in (-16, 0, 16) for dz in (2, 36, 70)):
        return None
    return feet


spawn_moved, spawn_bad = 0, []
for e in ents:
    if e.keys["classname"] in ("info_player_start", "info_player_deathmatch", "ls_respawn_point"):
        x, y, z = (float(v) for v in e.keys["origin"].split())
        if spawn_fits(x, y) is not None and abs(spawn_fits(x, y) + 36 - z) <= 3:
            continue
        for r in range(0, 512, 32):
            spot = next(((x + r * math.cos(a_), y + r * math.sin(a_)) for a_ in [k_ * math.pi / 8 for k_ in range(16)]
                         if spawn_fits(x + r * math.cos(a_), y + r * math.sin(a_)) is not None), None)
            if spot:
                e.keys["origin"] = "%d %d %d" % (spot[0], spot[1], spawn_fits(*spot) + 36)
                spawn_moved += 1
                break
        else:
            spawn_bad.append((x, y, z))
print("spawns: %d set to where a player fits (height, or moved), %d with nowhere near" % (spawn_moved, len(spawn_bad)))
if spawn_bad and not os.environ.get("ALLOW_OVERLAP"):
    raise SystemExit(1)

# crates and floor weapons (v6): room for the thing and a floor under it (the game's components check said three
# weren't: the guard room's crate on the trench's stairs, the armoury's on its steps, a field crate in a slope);
# one that hasn't moves to the nearest spot at the same height that has
_ALLB = {}
for b in world.brushes + detail.brushes + detail_nc.brushes:
    for c in _cells(b.bounds):
        _ALLB.setdefault(c, []).append(b)


def item_fits(x, y, z):
    near = [b for b in _ALLB.get((int(x // 256), int(y // 256)), ())]
    if any(in_brush(b, (x + dx, y + dy, z + dz), 0.5) for b in near for dx in (-8, 0, 8) for dy in (-8, 0, 8) for dz in (4, 24)):
        return False
    return any(in_brush(b, (x, y, z - dz_), 0) for b in near for dz_ in (12, 24, 40))     # (a crate on a slope may sit a little over it)


items_moved, items_bad = 0, []
for e in ents:
    if e.keys["classname"] in ("ls_loot_container", "ls_weapon_spawner"):
        x, y, z = (float(v) for v in e.keys["origin"].split())
        if item_fits(x, y, z):
            continue
        spot = next(((x + r * math.cos(k_ * math.pi / 8), y + r * math.sin(k_ * math.pi / 8), z + dz) for r in range(32, 288, 32)
                     for k_ in range(16) for dz in (0, 8, 16, -8)
                     if item_fits(x + r * math.cos(k_ * math.pi / 8), y + r * math.sin(k_ * math.pi / 8), z + dz)), None)
        if spot:
            e.keys["origin"] = "%d %d %d" % spot
            items_moved += 1
        else:
            items_bad.append((x, y, z))
print("crates and weapons: %d moved to room with a floor, %d with none near: %s" % (items_moved, len(items_bad), items_bad))

moved = 0
for e, p in lights_inside():
    spot = clear_spot(p[0], p[1], p[2], 24, _light_brushes(p[0], p[1], 340))
    if spot:
        e.keys["origin"] = "%d %d %d" % spot
        moved += 1
LBAD = lights_inside()
print("lights: %d moved out of a brush, %d still inside one" % (moved, len(LBAD)))
for e, p in LBAD:
    print("  LIGHT in a brush at %d %d %d" % p)
if LBAD and not os.environ.get("ALLOW_OVERLAP"):
    raise SystemExit(1)

# ---------------------------------------------------------------------------------------
# placement check: nothing may cut into anything else (props, stairs, piers, bridges, buildings)
BAD = check_placement()
for g1, g2, b1, b2 in BAD[:60]:
    print("OVERLAP %-22s %-22s %s %s" % (g1, g2, b1, b2))
if BAD and not os.environ.get("ALLOW_OVERLAP"):
    print("%d overlaps: fix the placements above (ALLOW_OVERLAP=1 writes the map anyway)" % len(BAD))
    raise SystemExit(1)
# ---------------------------------------------------------------------------------------
# the validator (before anything is written): connectors, props, landing spots; the layer pockets are
# checked on the compiled map by navgen.py --check (it walks the real collision hulls)
HEAD = 72


def _brushes_at(x, y):
    for b in GRID.get((int(x // 256), int(y // 256)), ()):
        if getattr(b, "kind", None) == "ladder":
            continue
        if b.bounds[0] - 0.01 <= x <= b.bounds[3] + 0.01 and b.bounds[1] - 0.01 <= y <= b.bounds[4] + 0.01 and _inside(b.poly, x, y):
            yield b


def top_at(b, x, y):
    (ax, ay, az), (bx_, by, bz), (cx_, cy, cz) = b.top3
    n = cross((bx_ - ax, by - ay, bz - az), (cx_ - ax, cy - ay, cz - az))
    return az - (n[0] * (x - ax) + n[1] * (y - ay)) / n[2] if abs(n[2]) > 1e-9 else b.bounds[5]


def floors_at(x, y):
    """every height a player could stand on at x, y: the ground (or the tunnel floor), and the tops of brushes"""
    out = []
    g = surface(x, y)
    if g is not None:
        out.append(g)
    if slab_open(x, y):
        out.append(slab_floor(x, y))
    for b in _brushes_at(x, y):
        out.append(top_at(b, x, y))
    return out


def solid_between(x, y, z0, z1):
    """is anything solid at x, y between heights z0 and z1 (a brush, the ground, the underground slab)?"""
    g = surface(x, y)
    if g is not None and z0 < g - 18 and z1 > SLAB_TOP:      # (a hull corner on a slope may be up to a step in it)
        return "ground"
    if z0 < SLAB_TOP - 1 and z1 > FLOOR_Z and not slab_open(x, y):
        return "rock"
    if slab_open(x, y) and z0 < slab_floor(x, y) - 1:
        return "rock"
    if z0 < SLAB_TOP - 1 and z1 > SLAB_TOP + 1 and (ci(x), ci(y)) not in SEA:      # (over the water there's no ceiling)
        return "ceiling"
    for b in _brushes_at(x, y):
        if getattr(b, "kind", None) == "foliage" or getattr(b, "noclip", False):
            continue
        if b.bounds[2] < z1 - 1 and top_at(b, x, y) > z0 + 1:
            return b.group
    return None


def stand(x, y, z, tol=18):
    """(floor, problem): the floor a player at about feet height z stands on at x, y, and whether there's room"""
    fl = [f for f in floors_at(x, y) if z - tol <= f <= z + tol]
    if not fl:
        return None, "nothing to stand on"
    f = max(fl)
    for dx, dy in ((0, 0), (-15, -15), (15, -15), (-15, 15), (15, 15)):
        w = solid_between(x + dx, y + dy, f + 1, f + HEAD)
        if w:
            return f, "no room to stand (%s)" % w
    return f, None


def check_connectors():
    """every stair, ladder, ramp and walkway: both ends meet a floor with room to stand, and the floor goes on
    past the end (no stairs into a wall, into the air, or to nowhere)"""
    bad = []
    for c in CONN:
        for end, dkey in (("bottom", "bdir"), ("top", "tdir")):
            x, y, z = c[end]
            f, why = stand(x, y, z)
            if why:
                bad.append((c["kind"], c["name"], end, (round(x), round(y), round(z)), why))
                continue
            dx, dy = c[dkey]
            # the floor goes on: straight on, or to the left or right (a landing you turn on)
            tries = [stand(x + ax * 32, y + ay * 32, f) for (ax, ay) in ((dx, dy), (-dy, dx), (dy, -dx))]
            if all(t[1] for t in tries):
                bad.append((c["kind"], c["name"], end, (round(x), round(y), round(z)), "goes nowhere: past the end, " + tries[0][1]))
    return bad


def check_props():
    """props (crates, cars, containers, hay, logs, sandbags, fences, carts, rocks, trees, bushes) sit on
    something: not floating (most of the footprint over air), not buried (the ground up over most of a box,
    or a rock or bush that barely shows)"""
    bad = []
    for b in REG:
        if not getattr(b, "prop", False):
            continue
        x0, y0, z0, x1, y1, z1 = b.bounds
        nx, ny = max(2, int((x1 - x0) // 16) + 1), max(2, int((y1 - y0) // 16) + 1)
        gaps, sunk, shows = [], [], []
        for ix in range(nx):
            for iy in range(ny):
                x = x0 + 2 + (x1 - x0 - 4) * ix / (nx - 1)
                y = y0 + 2 + (y1 - y0 - 4) * iy / (ny - 1)
                if not _inside(b.poly, x, y):
                    continue
                tb = top_at(b, x, y)
                g = surface(x, y)
                under = [v for v in (g, slab_floor(x, y)) if v is not None and v < tb] + [-99999]
                for o in _brushes_at(x, y):
                    if o is not b and getattr(o, "kind", None) != "foliage" and top_at(o, x, y) < tb:
                        under.append(top_at(o, x, y))
                sup = max(under)
                gaps.append(z0 - sup)
                g = (slab_floor(x, y) or TUN_Z) if (g is None or (z0 < SLAB_TOP and slab_open(x, y))) else g
                sunk.append(g - z0)
                shows.append(tb - g)
        if not gaps:
            continue
        gaps.sort()
        natural = b.group in ("rock", "tree", "bush", "boulder")
        if gaps[len(gaps) // 2] > 50000:
            bad.append((b.group, [round(v) for v in b.bounds], "buried: the ground is over its top"))
        elif gaps[len(gaps) // 2] > 6:
            bad.append((b.group, [round(v) for v in b.bounds], "floating: %d over what's under it" % gaps[len(gaps) // 2]))
        elif natural and max(shows) < 24:
            bad.append((b.group, [round(v) for v in b.bounds], "buried: shows only %d" % max(shows)))
        elif not natural and sum(1 for v in sunk if v > max(16, 0.3 * (z1 - z0))) > 0.3 * len(sunk):     # (a post's footing is fine)
            bad.append((b.group, [round(v) for v in b.bounds], "buried: the ground is %d up its side" % max(sunk)))
    return bad


def landing_top(x, y):
    """where something falling straight down from the sky at x, y lands"""
    return max(floors_at(x, y) + [b.bounds[5] for b in _brushes_at(x, y) if getattr(b, "kind", None) == "foliage"])


def check_landing():
    """drop-in spots (respawn points, br_drop markers) and supply drops land where they're meant to: on the
    ground at their own height, not on a roof, a tower or a tree over them"""
    bad = []
    for e in ents:
        k = e.keys["classname"]
        if k not in ("ls_respawn_point", "ls_marker", "ls_supply_drop"):
            continue
        x, y, z = (float(v) for v in e.keys["origin"].split())
        t = max(landing_top(x + dx, y + dy) for dx in (-16, 16) for dy in (-16, 16))
        if t > z + 8:
            bad.append((k, round(x), round(y), round(z), round(t)))
    return bad


def layer_of(x, y, z):
    """under (below ground, the ship's holds), high (more than 100 over the ground; over the water, over the quays'
    height) or the surface"""
    g = surface(x, y)
    if (ci(x), ci(y)) in SEA:
        g = QUAY_Z
    if z < SLAB_TOP or (g is not None and z < g - 100):
        return "under"
    if g is not None and z > g + 100:
        return "high"
    return "surface"


def check_guns():
    """every drop-in spot (br_drop markers, respawn points) has a gun on the ground within about 10 s"""
    bad = []
    for e in ents:
        if e.keys["classname"] in ("ls_marker", "ls_respawn_point"):
            x, y, z = (float(v) for v in e.keys["origin"].split())
            if not gun_near(x, y, z - 30 if e.keys["classname"] == "ls_respawn_point" else z - 2, GUN_RUN * 0.6):
                bad.append((e.keys["classname"], round(x), round(y)))
    return bad


GB = check_guns()
for row in GB:
    print("GUN %-18s at %d %d: no gun within a 10 s run" % row)
print("guns: %d pistols added by drop-in spots; %d spots without a gun near" % (added_guns, len(GB)))
CB = check_connectors()
for kind, name, end, pt, why in CB:
    print("CONNECTOR %-8s %-28s %-6s at %s: %s" % (kind, name, end, pt, why))
PB = check_props()
for grp, bd, why in PB[:80]:
    print("PROP %-22s %s: %s" % (grp, bd, why))
LAND = check_landing()
for row in LAND:
    print("LANDING %-18s at %d %d %d lands on %d" % row)
LAYER_LOOT = {}
for e in ents:
    if e.keys["classname"] in ("ls_loot_container", "ls_weapon_spawner"):
        x, y, z = (float(v) for v in e.keys["origin"].split())
        L_ = LAYER_LOOT.setdefault(layer_of(x, y, z - 8), {"crates": [], "weapons": []})
        L_["crates" if e.keys["classname"] == "ls_loot_container" else "weapons"].append(float(e.keys.get("tier", 1)))
for name in ("under", "surface", "high"):
    L_ = LAYER_LOOT.get(name, {"crates": [], "weapons": []})
    c, w = L_["crates"], L_["weapons"]
    print("LOOT %-8s %2d crates (tier avg %.1f, %d of tier 4-5), %2d weapons (tier avg %.1f)"
          % (name, len(c), sum(c) / max(1, len(c)), sum(1 for t in c if t >= 4), len(w), sum(w) / max(1, len(w))))
if (CB or PB or LAND or GB) and not os.environ.get("ALLOW_OVERLAP"):
    print("%d connectors, %d props, %d landing spots, %d drop-in spots without a gun to fix (ALLOW_OVERLAP=1 writes the map anyway)"
          % (len(CB), len(PB), len(LAND), len(GB)))
    raise SystemExit(1)
SUNK = check_ground()
for g1, b1, (x, y, d) in SUNK[:60]:
    print("GROUND %-22s %s: the ground is %d above its top at %d %d" % (g1, b1, d, x, y))
if SUNK and not os.environ.get("ALLOW_OVERLAP"):
    print("%d structures with the ground rising into them (ALLOW_OVERLAP=1 writes the map anyway)" % len(SUNK))
    raise SystemExit(1)


# the BR plugin's layers are by height (gm_battleroyale.sma): below = a crate under z -250; high = over the median
# of the other crates' heights + 200. The drop markers tagged high stand 272+ over the ground beside them
SHIP_PLACES = [["ship holds", SXB, SHIP_Y0 + 32, SHIP_X1 - 32, SHIP_Y1 - 32, HOLD_Z],
               ["ship strongroom", STRONG[0], STRONG[1], STRONG[2], STRONG[3], HOLD_Z]]
_cz = sorted(z for (x, y, z, t, tb) in LOOT if z >= -250)
MEDIAN_Z = _cz[len(_cz) // 2]
LBAD2 = []
for (x, y, z, lay_) in picks_drop:
    g_ = min(ground(x + dx, y + dy) if (ci(x + dx), ci(y + dy)) not in SEA else QUAY_Z for dx in (-160, 0, 160) for dy in (-160, 0, 160))
    if lay_ == "high" and (z - g_ < 272 or z + 8 <= MEDIAN_Z + 200):
        LBAD2.append(("high drop not high enough", x, y, z, round(g_), MEDIAN_Z))
    if lay_ != "high" and z + 8 > MEDIAN_Z + 200:
        LBAD2.append(("%s drop counts as high in the plugin" % lay_, x, y, z, round(g_), MEDIAN_Z))
for (x, y, z, t, tb) in LOOT:
    if -250 <= z < SLAB_TOP:
        LBAD2.append(("a crate below that the plugin calls surface", x, y, z, 0, 0))
print("BR layers: crates' median z %d (high over %d); drop spots: %d surface, %d below, %d high; %d problems"
      % (MEDIAN_Z, MEDIAN_Z + 200, sum(1 for p in picks_drop if p[3] == "surface"), sum(1 for p in picks_drop if p[3] == "below"),
         sum(1 for p in picks_drop if p[3] == "high"), len(LBAD2)))
for row in LBAD2:
    print("  LAYER %s at %d %d %d (ground %d, median %d)" % row)
# every texture from the three WADs (LS_WADTEX: a file of "wad name w h" lines, e.g. from the WADs' directories)
USED = sorted({f[3] for e in ents for b in e.brushes for f in b.faces})
if os.environ.get("LS_WADTEX"):
    have = {l.split()[1].upper() for l in open(os.environ["LS_WADTEX"]) if l.strip()}
    missing = [t for t in USED if t.upper() not in have and t not in ("NULL", "CLIP", "SKIP", "HINT", "ORIGIN", "SKY", "AAATRIGGER")]
    print("textures: %d used, missing from the WADs: %s" % (len(USED), missing or "none"))
    if missing and not os.environ.get("ALLOW_OVERLAP"):
        raise SystemExit(1)
if LBAD2 and not os.environ.get("ALLOW_OVERLAP"):
    raise SystemExit(1)

# (pass 3) railings can't be climbed onto: a clip cap 64 over every rail (a thin steel rail brush, posts aside), the
# shape of its top, out of a jump's reach (a clip brush's top is a floor too: navgen.py leaves thin tops out of the nav). The bench sims had bots crouch-jump onto railings 40-56 high and fall off them: the water tower's
# platform rail (7 falls of ~550 in 23 games), the cranes' deck rails and the scaffold spine, the trench rails.
# Clip stops players only: shots and grenades pass, and nothing changes to look at.
RAIL_CAPS = 0
for b in list(world.brushes) + list(detail.brushes):
    if getattr(b, "noclip", False) or not b.faces or any(f[3] != RAIL for f in b.faces):
        continue
    x0_, y0_, z0_, x1_, y1_, z1_ = b.bounds
    # (rails 40-56 high; not the low pipes and kerbs of the same steel)
    if min(x1_ - x0_, y1_ - y0_) > 16 or max(x1_ - x0_, y1_ - y0_) < 24 or z1_ - z0_ < 32:
        continue
    tops = [v for v, f in zip(b.verts, b.faces) if v and f[4][2] > 0.5]
    if not tops:
        continue
    world.brushes.append(prism([(p_[0], p_[1], p_[2] + 64) for p_ in tops[0]], min(p_[2] for p_ in tops[0]), "CLIP", "CLIP"))
    RAIL_CAPS += 1
print("rail caps: %d" % RAIL_CAPS)

here = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(here, NAME + ".map"), "w") as f:
    f.write("// %s: generated by build_map.py (edit that, or this in the map editor)\n" % NAME)
    for i, e in enumerate(ents):
        f.write(e.text(i) + "\n")
# the layer data for navgen.py --check (the checks on the compiled map): the connectors, the ground the
# layers are measured from (every 64; on a mesa its foot, in a trench its rim), the tree canopies
import json
GSTEP = 64
gnd = []
for gy in range(-PLAY, PLAY + 1, GSTEP):
    row = []
    for gx in range(-PLAY, PLAY + 1, GSTEP):
        x_, y_ = min(gx, PLAY - 1), min(gy, PLAY - 1)
        i_, j_ = ci(x_), ci(y_)
        k_ = KIND.get((i_, j_)) or ""
        if k_ == "sea":
            row.append(QUAY_Z)                  # (over the water the layers are measured from the quays: the deck is the surface)
        elif k_ == "cut":
            row.append(round(top_of(i_, j_)))
        elif k_ == "steps":
            row.append(round(sum(H[i_ + a_][j_ + b_] for a_ in (0, 1) for b_ in (0, 1)) / 4.0))
        else:
            row.append(round(surface(x_, y_)))
    gnd.append(row)
canopies = [[round(v) for v in b_.bounds] for b_ in REG if getattr(b_, "kind", None) in ("foliage", "treeclip")]
# solid things that block sight at eye height (for line-of-sight counts; not used by navgen)
sight = [[round(v) for v in b_.bounds] for b_ in REG if b_.group.startswith(("bld:", "rock", "poi:", "high:", "hatch:", "trench:", "ship", "crane", "steps", "breakwater", "fishing"))
         and not getattr(b_, "noclip", False) and b_.bounds[5] - b_.bounds[2] > 48 and b_.bounds[5] > -200]
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), NAME + ".layers.json"), "w") as f:
    dry = [[int(KIND.get((ci(min(gx, PLAY - 1)), ci(min(gy, PLAY - 1)))) != "sea") for gx in range(-PLAY, PLAY + 1, GSTEP)]
           for gy in range(-PLAY, PLAY + 1, GSTEP)]
    json.dump({"grid": {"x0": -PLAY, "y0": -PLAY, "step": GSTEP, "ground": gnd}, "dry": dry, "slab_top": SLAB_TOP,
               "connectors": CONN, "canopies": canopies, "sight": sight,
               "places": [[n_, x0_, y0_, x1_, y1_, fl_] for (n_, x0_, y0_, x1_, y1_, _s, fl_) in PLACES] + SHIP_PLACES,
               "supply_drops": [[x_, y_, round(ground(x_, y_))] for (x_, y_) in DROPS]}, f, separators=(",", ":"))
nb = sum(len(e.brushes) for e in ents)
print("%s.map: %d world brushes, %d detail brushes, %d brushes in all, %d entities, %d trees, %d rocks, %d bushes, %d lamps, %d loot, %d weapons"
      % (NAME, len(world.brushes), len(detail.brushes), nb, len(ents), trees, rocks, bushes, lamps_n, len(LOOT), len(WEAP)))

# ---------------------------------------------------------------------------------------
# preview.png: height colours, river, roads, pads, buildings, spawns (no lighting)
S = 4    # pixels per 32 units -> 7680/32*... keep it 960 px
PX = 960
img = [[(0, 0, 0)] * PX for _ in range(PX)]


def to_px(x, y):
    return int((x + E) / (2 * E) * PX), int((E - y) / (2 * E) * PX)


for py in range(PX):
    for px_ in range(PX):
        x = -E + (px_ + 0.5) / PX * 2 * E
        y = E - (py + 0.5) / PX * 2 * E
        i, j = ci(x), ci(y)
        if not (0 <= i < N and 0 <= j < N):
            continue
        k = KIND.get((i, j))
        if k == "sea":
            c = (60, 96, 120)
        elif k == "cut":
            c = (40, 40, 40)
        else:
            z = ground(x, y)
            t = max(0.0, min(1.0, (z + 160) / 900.0))
            c = (int(60 + 150 * t), int(120 + 100 * t), int(50 + 120 * t))
            if min(i, j, N - 1 - i, N - 1 - j) == 0:
                c = (110, 100, 95)
        img[py][px_] = c


def rect(x0, y0, x1, y1, c, fill=False):
    a, b = to_px(x0, y1)
    cc, d = to_px(x1, y0)
    for py in range(max(0, b), min(PX, d + 1)):
        for px_ in range(max(0, a), min(PX, cc + 1)):
            if fill or py in (b, d) or px_ in (a, cc):
                img[py][px_] = c


for name, x0, y0, x1, y1 in TUNNELS:
    rect(x0, y0, x1, y1, (200, 60, 200))
for w, tex, line in ROADLINES:
    for (x, y) in line:
        rect(x - w / 2, y - w / 2, x + w / 2, y + w / 2, (176, 156, 112) if tex == ROAD else (150, 125, 90), fill=True)
for b in BLOCKED:
    rect(*b, (40, 30, 30), fill=True)
for e in ents:
    o = e.keys.get("origin")
    if not o:
        continue
    x, y, _ = (float(v) for v in o.split())
    col = {"ls_respawn_point": (255, 255, 255), "ls_loot_container": (255, 200, 0), "ls_weapon_spawner": (255, 80, 0),
           "ls_supply_drop": (0, 200, 255)}.get(e.keys["classname"])
    if col:
        rect(x - 40, y - 40, x + 40, y + 40, col, fill=True)
raw = b"".join(b"\0" + bytes(v for p in row for v in p) for row in img)
png = b"\x89PNG\r\n\x1a\n"


def chunk(t, d):
    return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)


png += chunk(b"IHDR", struct.pack(">IIBBBBB", PX, PX, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
with open(os.path.join(here, "preview.png"), "wb") as f:
    f.write(png)
