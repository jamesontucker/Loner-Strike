#!/usr/bin/env python3
"""ls_lab (v1): Kestrel Annex, a research lab overrun by its own experiments, at night. Last Stand.

Writes ls_lab.map (Valve 220, what our map editor reads and writes) next to this file.
    python3 build_map.py            (ALLOW_OVERLAP=1 writes the map even if the validator objects)
GoldSrc units, x east, y north, z up. README.md has the layout and the reasons.

FROZEN once the user has hand-edited the map in the editor: the edited file is the source from then
on. Don't run this over it (README.md, "Hand-edited source").

How it's built:
  volumes      every open space is a box in VOLUMES (rooms, doors, gates, yards, the atrium's shaft).
               Everything else inside the world box is solid: the generator cuts the world on the
               volumes' edges and merges the solid cells into as few brushes as it can, each face
               textured by the room it faces (NULL where it faces nothing). Walls are the gaps between
               rooms (32 thick), doors are small volumes through them.
  sky walls    a yard's walls above YARD_SKY (the helipad's above its parapet) are SKY: you see
               open sky over a roofline, and nothing can climb out.
  details      stairs, ladders, balconies, railings, props: func_detail boxes on top of that shell
               (stair steps don't clip; one CLIP ramp over each flight is what you walk on).
  validator    refuses (writes nothing) on overlaps, stairs or ladders that don't meet floors,
               floating or buried props, lights inside brushes, spawns in solids, unknown textures.
Textures only from cs_dust.wad, cstrike.wad (CS 1.6) and halflife.wad (every HL install).
"""
import bisect
import math
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WADS = ["cs_dust.wad", "cstrike.wad", "halflife.wad"]
WX0, WY0, WZ0, WX1, WY1 = -2560, -2048, -64, 2560, 2048
SKY_Z = 640                  # the sky brush's underside; yards and the atrium's light well reach it
SLAB, UP, UCEIL, ROOF = 176, 192, 352, 368   # ground ceiling, upper floor, upper ceiling, roof
SKYL = 448                   # the broken skylight over the atrium
YARD_SKY = 384               # yard walls above this are SKY (the roofline you see from outside)
PAD_Z = 64                   # the helipad's deck
GATE_W, GATE_H = 128, 96

# ---------------------------------------------------------------------------------------
# looks: wall / floor / ceiling textures and lightmap scale per kind of space
STYLES = {
    "atrium":  ("C1A1_W1", "C2A4_FLR1", "FIFTIES_CEIL01", 2),
    "gallery": ("C1A1_W1", "C1A1_FLR1", "FIFTIES_CEIL01", 2),
    "door":    ("LAB1_W8A2", "C1A1_FLR1", "LAB1_W8A2", 1),
    "gate":    ("LAB1_TRIM1", "C1A1_FLR1", "LAB1_W8A2", 1),
    "cargo":   ("CRETE4_WALL01", "CRETE4_FLR01", "CRETE3_CEIL01", 1),
    "lab":     ("FIFTIES_WALL03", "FIFTIES_FLR02", "FIFTIES_CEIL01", 1),
    "lab2":    ("C2A4_W1H", "C2A4_FLR1", "C1A1_C1", 1),
    "service": ("CRETE3_WALL01", "CRETE2_FLR01", "CRETE3_CEIL01", 1),
    "cafe":    ("FIFTIES_WALL12", "FIFTIES_FLR01", "FIFTIES_CEIL01", 1),
    "lobby":   ("C1A1_W1", "C2A4_FLR1", "C1A1_C1", 1),
    "office":  ("FIFTIES_WALL03", "LAB1_FLOOR2", "FIFTIES_CEIL01", 1),
    "contain": ("METAL_WALL04", "LAB1_FLOOR1", "DRKMTLT_CEIL01", 1),
    "armory":  ("LAB1_W1A", "C1A1_FLR1", "CRETE3_CEIL01", 1),
    "decon":   ("LAB1_W8A2", "DRKMTLT_FLR01", "C1A1_C1", 1),
    "control": ("DRKMTLT_WALL07", "DRKMTLT_FLR01", "DRKMTLT_CEIL01", 1),
    "server":  ("C3A1_W1", "LAB1_W8FLR1", "DRKMTLT_CEIL01", 1),
    "maint":   ("CRETE2_WALL01", "CRETE2_FLR01", "CRETE3_CEIL01", 1),
    "yard":    ("OUT_WALL7", "OUT_PAV3", "SKY", 2),
    "park":    ("CRETE3_WALL01", "OUT_PAV3", "SKY", 2),
    "svcyard": ("OUT_WALL7", "CRETE2_FLR02", "SKY", 2),
    "pad":     ("CRETE3_WALL01", "OUT_PAV3", "SKY", 2),
    "garage":  ("CRETE2_WALL02", "CRETE4_FLR01", "CRETE3_CEIL02A", 1),
    "hangar":  ("OUT_ROOF2", "CRETE4_FLR01", "OUT_ROOF2", 2),
    "boiler":  ("CRETE4_WALL01", "CRETE4_FLR03", "CRETE3_CEIL02A", 2),
    "cellblk": ("C3A1_W2", "CRETE2_FLR03", "CRETE3_CEIL01", 1),
    "cell":    ("LAB1_W6", "CRETE2_FLR03", "CRETE3_CEIL01", 1),
    "outfall": ("C3A1_W2", "OUT_MUD1", "CRETE3_CEIL02A", 1),
    "well":    ("C1A1_W1", "C1A1_W1", "SKY", 1),
}


class Vol:
    def __init__(self, name, x0, y0, z0, x1, y1, z1, style, sky="", sky_z=None, light=None, inside=False):
        assert x1 > x0 and y1 > y0 and z1 > z0, name
        self.name, self.b, self.style = name, (x0, y0, z0, x1, y1, z1), style
        self.sky, self.sky_z = sky, sky_z
        self.light = light           # (colour "r g b i", spacing, style) for lights placed by the generator
        self.inside = inside


VOLUMES = []


def V(*a, **k):
    v = Vol(*a, **k)
    VOLUMES.append(v)
    return v


WARM, COOL, GREEN, RED, BLUE, AMBER = "255 226 186", "200 220 255", "170 255 190", "255 60 40", "120 160 255", "255 170 80"
# --- the building: x -1152..1152, y -1024..1024, outer walls 32 thick -----------------------------
# ground floor (z 0..176). The atrium (base) is the open middle with an arcade round it under the
# gallery; the void over its middle goes up through the roof to the broken skylight.
V("void", -512, -352, 0, 512, 384, SKYL, "atrium", inside=True)
V("arcade", -704, -544, 0, 704, 576, SLAB, "atrium", light=(WARM + " 150", 300, 0), inside=True)
V("well", -512, -352, SKYL, 512, 384, SKY_Z, "well", sky="nsew", sky_z=SKYL)
# the cargo bay and the lobby each have a blast baffle across the middle (32 thick, -160..160): no straight
# line from the atrium through the gate to the yard (cover at the gate, and VIS keeps the yards out)
V("cargo", -1120, -256, 0, -944, 256, SLAB, "cargo", light=(AMBER + " 140", 320, 0), inside=True)
V("cargo_in", -912, -256, 0, -736, 256, SLAB, "cargo", light=(AMBER + " 140", 320, 0), inside=True)
V("cargo_n", -944, 160, 0, -912, 256, SLAB, "cargo", inside=True)
V("cargo_s", -944, -256, 0, -912, -160, SLAB, "cargo", inside=True)
V("d_cargo", -736, -192, 0, -704, 192, 144, "door", inside=True)
V("speclab", -1120, 288, 0, -736, 992, SLAB, "lab2", light=(GREEN + " 120", 300, 10), inside=True)
V("d_spec_a", -736, 384, 0, -704, 512, 112, "door", inside=True)
V("d_spec_c", -1024, 256, 0, -896, 288, 112, "door", inside=True)
V("lab_a", -1120, -992, 0, -736, -288, SLAB, "lab", light=(GREEN + " 120", 300, 0), inside=True)
V("d_laba_c", -1024, -288, 0, -896, -256, 112, "door", inside=True)
V("d_laba_a", -736, -480, 0, -704, -352, 112, "door", inside=True)
V("lab_b", -704, -992, 0, -160, -576, SLAB, "lab", light=(GREEN + " 120", 300, 10), inside=True)
V("d_labb_a", -480, -576, 0, -352, -544, 112, "door", inside=True)
V("d_labb_la", -736, -896, 0, -704, -768, 112, "door", inside=True)
V("service", -128, -992, 0, 128, -576, SLAB, "service", light=(WARM + " 110", 240, 10), inside=True)
V("d_svc", -96, -576, 0, 96, -544, 128, "door", inside=True)
V("cafe_s", 160, -992, 0, 704, -576, SLAB, "cafe", light=(WARM + " 120", 300, 0), inside=True)
V("cafe_e", 736, -992, 0, 1120, -288, SLAB, "cafe", light=(WARM + " 120", 300, 0), inside=True)
V("d_cafe", 704, -928, 0, 736, -640, 128, "door", inside=True)
V("d_cafe_a", 352, -576, 0, 480, -544, 112, "door", inside=True)
V("lobby", 944, -256, 0, 1120, 256, SLAB, "lobby", light=(COOL + " 130", 300, 0), inside=True)
V("lobby_in", 736, -256, 0, 912, 256, SLAB, "lobby", light=(COOL + " 130", 300, 0), inside=True)
V("lobby_n", 912, 160, 0, 944, 256, SLAB, "lobby", inside=True)
V("lobby_s", 912, -256, 0, 944, -160, SLAB, "lobby", inside=True)
V("d_lobby", 704, -192, 0, 736, 192, 144, "door", inside=True)
V("d_lobby_c", 864, -288, 0, 992, -256, 112, "door", inside=True)
V("records", 736, 288, 0, 1120, 992, SLAB, "office", light=(WARM + " 110", 320, 0), inside=True)
V("d_rec_l", 864, 256, 0, 992, 288, 112, "door", inside=True)
V("d_rec_a", 704, 384, 0, 736, 512, 112, "door", inside=True)
V("contain", -704, 608, 0, -416, 992, SLAB, "contain", light=(RED + " 140", 256, 0), inside=True)
V("d_contain", -640, 576, 0, -480, 608, 128, "door", inside=True)
V("armory", -384, 608, 0, 384, 928, SLAB, "armory", light=("255 244 220 200", 256, 0), inside=True)
V("d_armory", -64, 576, 0, 64, 608, 112, "door", inside=True)
V("decon", 416, 608, 0, 704, 992, SLAB, "decon", light=(BLUE + " 120", 256, 0), inside=True)
V("d_decon", 480, 576, 0, 640, 608, 112, "door", inside=True)
V("d_decon_r", 704, 800, 0, 736, 896, 112, "door", inside=True)
# upper floor (z 192..352): the gallery round the void, the control room (last stand) north
V("gallery", -704, -544, UP, 704, 576, UCEIL, "gallery", light=(WARM + " 130", 320, 0), inside=True)
V("control", -384, 608, UP, 384, 928, UCEIL, "control", light=(COOL + " 120", 256, 0), inside=True)
V("d_control", -64, 576, UP, 64, 608, 304, "door", inside=True)
V("w_control1", -320, 576, 240, -128, 608, 320, "door", inside=True)     # the window wall
V("w_control2", 128, 576, 240, 320, 608, 320, "door", inside=True)
V("offices", -1120, -224, UP, -736, 448, UCEIL, "office", light=(WARM + " 110", 300, 0), inside=True)
V("d_offices", -736, 96, UP, -704, 224, 304, "door", inside=True)
V("d_balc_w", -1152, 256, UP, -1120, 352, 304, "door", inside=True)     # out to the truck-yard balcony
V("archive", -1120, 480, UP, -736, 992, UCEIL, "office", light=(WARM + " 100", 320, 10), inside=True)
V("d_arch_o", -1024, 448, UP, -896, 480, 304, "door", inside=True)
V("d_arch_g", -736, 480, UP, -704, 560, 304, "door", inside=True)
V("maint", -1120, -992, UP, -736, -256, UCEIL, "maint", light=(AMBER + " 110", 280, 10), inside=True)
V("d_maint", -736, -480, UP, -704, -352, 304, "door", inside=True)
V("uplab", 736, -544, UP, 1120, 256, UCEIL, "lab2", light=(GREEN + " 110", 300, 0), inside=True)
V("d_uplab", 704, -96, UP, 736, 32, 304, "door", inside=True)
V("server", 736, 288, UP, 1120, 992, UCEIL, "server", light=(BLUE + " 130", 256, 0), inside=True)
V("d_server", 704, 352, UP, 736, 480, 304, "door", inside=True)
V("d_balc_e", 1120, 448, UP, 1152, 544, 304, "door", inside=True)      # out to the helipad balcony
# the six gates (an opening through the outer wall, closed by a barricade)
G = GATE_W // 2
V("g1", -1152, -G, 0, -1120, G, GATE_H, "gate")
V("g2", 1120, -G, 0, 1152, G, GATE_H, "gate")
V("g3", -G, -1024, 0, G, -992, GATE_H, "gate")
V("g4", -624, 992, 0, -496, 1024, GATE_H, "gate")
V("g5", 1120, 832, UP, 1152, 960, UP + GATE_H, "gate")
V("g6", -1152, -896, UP, -1120, -768, UP + GATE_H, "gate")
# the lobby's glass front either side of G2
V("glass_s", 1120, -224, 32, 1152, -96, 144, "door")
V("glass_n", 1120, 96, 32, 1152, 224, 144, "door")
# --- outside ----------------------------------------------------------------------------------------
# west: the truck yard (G1), its loading lane and garage (spawner W), the hangar, the boiler hall (G6)
V("truckyard", -1920, -640, 0, -1152, 512, SKY_Z, "yard", sky="nsw", sky_z=YARD_SKY)
V("tlane", -2432, -448, 0, -1920, -192, SKY_Z, "yard", sky="nsw", sky_z=YARD_SKY)
V("tgarage", -2432, -960, 0, -2176, -448, 192, "garage", light=(AMBER + " 70", 256, 0))
V("hangar", -1920, 544, 0, -1280, 1216, 512, "hangar", light=(COOL + " 140", 320, 0))
V("d_hangar", -1856, 512, 0, -1344, 544, 320, "door")
V("boiler", -1984, -1408, 0, -1152, -736, SKYL, "boiler", light=(AMBER + " 130", 300, 0))
V("d_boiler", -1824, -736, 0, -1696, -640, 128, "door")
# east: the parking lot (G2), its lane and garage (spawner E); the helipad (NE, G5)
V("parking", 1152, -768, 0, 1920, 320, SKY_Z, "park", sky="nse", sky_z=YARD_SKY)
V("plane", 1920, -768, 0, 2432, -512, SKY_Z, "park", sky="nse", sky_z=YARD_SKY)
V("pgarage", 2176, -1216, 0, 2432, -768, 192, "garage", light=(AMBER + " 70", 256, 0))
V("helipad", 1152, 384, PAD_Z, 1920, 1024, SKY_Z, "pad", sky="nse", sky_z=PAD_Z + 48)
# the helipad's service road north (v1 balance: its spawner sits at the far end, ~1,400 walking to G5, in line
# with the other spawners' 10-20 s approach; the user can shorten it in the hand edit)
V("heliroad", 1664, 1024, PAD_Z, 1920, 1856, SKY_Z, "pad", sky="new", sky_z=PAD_Z + 48)
# north: the containment block (G4): hall, cell corridor, the breached cells (spawner N)
V("cellhall", -752, 1024, 0, -368, 1312, 192, "cellblk", light=(RED + " 120", 256, 0))
V("cellrow", -1312, 1312, 0, -112, 1504, 192, "cellblk", light=(RED + " 110", 300, 10))
# the collapsed service tunnel off the cell corridor's west end (v1 balance: the north spawner is at its far end,
# ~1,300 walking to G4, not in a cell 800 from it; the user can change it in the hand edit)
V("celltunnel", -1888, 1344, 0, -1312, 1472, 160, "outfall", light=(GREEN + " 70", 300, 10))
CELLS = [(-1280, -1088), (-1024, -832), (-480, -288), (-224, -32)]
for i, (cx0, cx1) in enumerate(CELLS):
    V("cell%d" % i, cx0, 1536, 0, cx1, 1760, 160, "cell", light=(GREEN + " 80", 400, 10))
    V("d_cell%d" % i, cx0 + 48, 1504, 0, cx0 + 144, 1536, 112, "door")
# south: the service yard (G3), its lane and the sewer outfall (spawner S)
V("svcyard", -448, -1536, 0, 448, -1024, SKY_Z, "svcyard", sky="wse", sky_z=YARD_SKY)
V("slane", -1088, -1536, 0, -448, -1280, SKY_Z, "svcyard", sky="nsw", sky_z=YARD_SKY)
V("outfall", -1088, -1920, 0, -832, -1536, 176, "outfall", light=(GREEN + " 70", 256, 0))

# ---------------------------------------------------------------------------------------
# brushes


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
FACES = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]


def fmt(v):
    return ("%d" % v) if float(v).is_integer() else ("%.3f" % v)


class Brush:
    def __init__(self, faces, bounds, kind="prop", group=""):
        self.faces = faces          # [p0, p1, p2, tex, normal, scale]
        self.bounds = bounds        # x0 y0 z0 x1 y1 z1
        self.kind, self.group = kind, group
        self.prop = False
        self.noclip = False
        self.is_box = True

    def text(self):
        out = ["{"]
        for p0, p1, p2, tex, n, scale in self.faces:
            u, v = tex_axes(n)
            pts = " ".join("( %s %s %s )" % tuple(fmt(c) for c in p) for p in (p0, p1, p2))
            out.append("%s %s [ %d %d %d 0 ] [ %d %d %d 0 ] 0 %s %s" % (pts, tex, *u, *v, fmt(scale), fmt(scale)))
        out.append("}")
        return "\n".join(out)


def box6(x0, y0, z0, x1, y1, z1, tex, scale=1, kind="prop", group=""):
    """an axis-aligned box; tex maps each outward normal in FACES to a texture"""
    assert x1 > x0 and y1 > y0 and z1 > z0, (x0, y0, z0, x1, y1, z1)
    faces = []
    for n in FACES:
        a, b = TANG[n]
        p1 = (x1 if n[0] > 0 else x0, y1 if n[1] > 0 else y0, z1 if n[2] > 0 else z0)
        p0 = tuple(p1[i] + 64 * a[i] for i in range(3))
        p2 = tuple(p1[i] + 64 * b[i] for i in range(3))
        t = tex[n]
        faces.append([p0, p1, p2, t[0], n, t[1]] if isinstance(t, tuple) else [p0, p1, p2, t, n, scale])
    return Brush(faces, (x0, y0, z0, x1, y1, z1), kind, group)


def box(x0, y0, z0, x1, y1, z1, side, top=None, bottom=None, scale=1, hidden=(), kind="prop", group=""):
    top = top or side
    bottom = bottom or top
    tex = {n: ("NULL" if n in hidden else top if n == (0, 0, 1) else bottom if n == (0, 0, -1) else side) for n in FACES}
    return box6(x0, y0, z0, x1, y1, z1, tex, scale, kind, group)


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def ramp(x0, y0, x1, y1, zb, zlo, zhi, toward, tex="CLIP", group=""):
    """a wedge over x0..x1, y0..y1 from zb up to a slope rising from zlo to zhi toward n/s/e/w"""
    def h(x, y):
        t = {"n": (y - y0) / (y1 - y0), "s": (y1 - y) / (y1 - y0), "e": (x - x0) / (x1 - x0), "w": (x1 - x) / (x1 - x0)}[toward]
        return zlo + (zhi - zlo) * t
    top = [(x0, y0, h(x0, y0)), (x1, y0, h(x1, y0)), (x1, y1, h(x1, y1)), (x0, y1, h(x0, y1))]
    bot = [(x0, y0, zb), (x1, y0, zb), (x1, y1, zb), (x0, y1, zb)]
    c = ((x0 + x1) / 2, (y0 + y1) / 2, (zb + (zlo + zhi) / 2) / 2 + zb / 2)
    c = ((x0 + x1) / 2, (y0 + y1) / 2, zb + 0.25 * ((zlo + zhi) / 2 - zb))
    quads = [top, bot] + [[bot[i], bot[(i + 1) % 4], top[(i + 1) % 4], top[i]] for i in range(4)]
    faces = []
    for q in quads:
        pts = [p for k, p in enumerate(q) if p not in q[:k]]
        if len(pts) < 3:
            continue
        p0, p1, p2 = pts[0], pts[1], pts[2]
        n = cross(sub(p0, p1), sub(p2, p1))
        if abs(dot(n, n)) < 1e-6:
            if len(pts) > 3:
                p2 = pts[3]
                n = cross(sub(p0, p1), sub(p2, p1))
            if abs(dot(n, n)) < 1e-6:
                continue
        if dot(n, sub(p1, c)) < 0:
            p0, p2 = p2, p0
            n = (-n[0], -n[1], -n[2])
        ln = math.sqrt(dot(n, n))
        faces.append([p0, p1, p2, tex, (n[0] / ln, n[1] / ln, n[2] / ln), 1])
    b = Brush(faces, (x0, y0, zb, x1, y1, max(zlo, zhi)), "ramp", group)
    b.is_box = False
    return b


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


world = Ent("worldspawn", mapversion=220, wad=";".join(WADS), skyname="night",
            message="Kestrel Annex (Last Stand)", MaxRange=4096, sounds=1)
ents = [world]
detail = Ent("func_detail", zhlt_detaillevel=1)
detail_nc = Ent("func_detail", zhlt_detaillevel=1, zhlt_noclip=1)   # stair steps: shown, solid to bullets, not to movement
ents += [detail, detail_nc]
DETAIL = []          # every detail-like brush, for the validator: (brush, owner entity)
GROUP = [""]


def group(name):
    GROUP[0] = name


def D(b, kind=None):
    b.group = b.group or GROUP[0]
    if kind:
        b.kind = kind
    detail.brushes.append(b)
    DETAIL.append((b, detail))
    return b


def P(b):
    """a prop: has to sit on something (checked for floating and buried)"""
    D(b, "prop")
    b.prop = True
    return b


def NC(b):
    b.group = b.group or GROUP[0]
    b.noclip = True
    b.kind = "step"
    detail_nc.brushes.append(b)
    DETAIL.append((b, detail_nc))
    return b


def point(classname, x, y, z, **keys):
    e = Ent(classname, origin="%s %s %s" % (fmt(x), fmt(y), fmt(z)), **keys)
    ents.append(e)
    return e


def brush_ent(classname, brushes, **keys):
    e = Ent(classname, **keys)
    for b in brushes:
        b.group = b.group or GROUP[0]
    e.brushes += brushes
    ents.append(e)
    DETAIL.extend((b, e) for b in brushes)
    return e


# ---------------------------------------------------------------------------------------
# the shell: the world box cut on the volumes' edges; solid cells merged into brushes
xs = sorted({WX0, WX1} | {v.b[0] for v in VOLUMES} | {v.b[3] for v in VOLUMES})
ys = sorted({WY0, WY1} | {v.b[1] for v in VOLUMES} | {v.b[4] for v in VOLUMES})
zs = sorted({WZ0, SKY_Z} | {v.b[2] for v in VOLUMES} | {v.b[5] for v in VOLUMES} | {v.sky_z for v in VOLUMES if v.sky_z})
NX, NY, NZ = len(xs) - 1, len(ys) - 1, len(zs) - 1
owner = [-1] * (NX * NY * NZ)


def cid(i, j, k):
    return (k * NY + j) * NX + i


for vi in range(len(VOLUMES) - 1, -1, -1):          # the first volume in the list wins
    x0, y0, z0, x1, y1, z1 = VOLUMES[vi].b
    for k in range(zs.index(z0), zs.index(z1)):
        for j in range(ys.index(y0), ys.index(y1)):
            for i in range(xs.index(x0), xs.index(x1)):
                owner[cid(i, j, k)] = vi


def cell_at(x, y, z):
    """the cell holding a point (None outside the world)"""
    if not (WX0 <= x < WX1 and WY0 <= y < WY1 and WZ0 <= z < SKY_Z):
        return None
    return cid(bisect.bisect_right(xs, x) - 1, bisect.bisect_right(ys, y) - 1, bisect.bisect_right(zs, z) - 1)


def fill_solid(x, y, z):
    c = cell_at(x, y, z)
    return c is not None and owner[c] < 0


def vol_at(x, y, z):
    c = cell_at(x, y, z)
    return VOLUMES[owner[c]] if c is not None and owner[c] >= 0 else None


SIDE_OF = {(1, 0, 0): "w", (-1, 0, 0): "e", (0, 1, 0): "s", (0, -1, 0): "n"}
DIRS = {(1, 0, 0): (1, 0, 0), (-1, 0, 0): (-1, 0, 0), (0, 1, 0): (0, 1, 0), (0, -1, 0): (0, -1, 0), (0, 0, 1): (0, 0, 1), (0, 0, -1): (0, 0, -1)}


def face_tex(i, j, k, n):
    """what the face of solid cell (i,j,k) with outward normal n shows: (texture, scale) or None"""
    a, b, c = i + n[0], j + n[1], k + n[2]
    if not (0 <= a < NX and 0 <= b < NY and 0 <= c < NZ):
        return None
    o = owner[cid(a, b, c)]
    if o < 0:
        return None
    v = VOLUMES[o]
    wall, floor, ceil, scale = STYLES[v.style]
    if n == (0, 0, 1):
        return (floor, scale)
    if n == (0, 0, -1):
        return (ceil, scale)
    if v.sky and SIDE_OF[n] in v.sky and zs[k] >= v.sky_z:
        return ("SKY", scale)
    return (wall, scale)


solid_cells = [ix for ix in range(len(owner)) if owner[ix] < 0]
fkey = {}
for ix in solid_cells:
    k, r = divmod(ix, NX * NY)
    j, i = divmod(r, NX)
    fkey[ix] = tuple(face_tex(i, j, k, n) for n in FACES)     # +x -x +y -y +z -z
used = set()
FILL = []          # (x0 y0 z0 x1 y1 z1, faces)
PX, MX, PY, MY, PZ, MZ = range(6)
for k in range(NZ):
    for j in range(NY):
        for i in range(NX):
            s = cid(i, j, k)
            if owner[s] >= 0 or s in used:
                continue
            key = fkey[s]
            # along x: same y and z faces
            i1 = i
            while i1 + 1 < NX:
                c = cid(i1 + 1, j, k)
                if owner[c] >= 0 or c in used:
                    break
                kc = fkey[c]
                if (kc[PY], kc[MY], kc[PZ], kc[MZ]) != (key[PY], key[MY], key[PZ], key[MZ]) or key[PX] is not None:
                    break
                i1 += 1
            ends_x = (fkey[cid(i, j, k)][MX], fkey[cid(i1, j, k)][PX])
            # along y: whole rows with the same z faces, the same x end faces, one +y face
            j1 = j
            while j1 + 1 < NY:
                row = [cid(ii, j1 + 1, k) for ii in range(i, i1 + 1)]
                if any(owner[c] >= 0 or c in used for c in row):
                    break
                ks = [fkey[c] for c in row]
                if any((q[PZ], q[MZ]) != (key[PZ], key[MZ]) for q in ks):
                    break
                if (ks[0][MX], ks[-1][PX]) != ends_x or any(q[PY] != ks[0][PY] for q in ks):
                    break
                if any(fkey[cid(ii, j1, k)][PY] is not None for ii in range(i, i1 + 1)):
                    break
                j1 += 1
            # along z: whole layers with the same side faces and one +z face
            k1 = k
            while k1 + 1 < NZ:
                lay = [(ii, jj) for jj in range(j, j1 + 1) for ii in range(i, i1 + 1)]
                cs = [cid(ii, jj, k1 + 1) for ii, jj in lay]
                if any(owner[c] >= 0 or c in used for c in cs):
                    break
                if any(fkey[cid(ii, jj, k1)][PZ] is not None for ii, jj in lay):
                    break
                ok = True
                top = fkey[cs[0]][PZ]
                for (ii, jj), c in zip(lay, cs):
                    q, q0 = fkey[c], fkey[cid(ii, jj, k)]
                    if q[PZ] != top:
                        ok = False
                    if ii == i and q[MX] != q0[MX] or ii == i1 and q[PX] != q0[PX] or jj == j and q[MY] != q0[MY] or jj == j1 and q[PY] != q0[PY]:
                        ok = False
                    if not ok:
                        break
                if not ok:
                    break
                k1 += 1
            for kk in range(k, k1 + 1):
                for jj in range(j, j1 + 1):
                    for ii in range(i, i1 + 1):
                        used.add(cid(ii, jj, kk))
            faces = {
                (1, 0, 0): fkey[cid(i1, j, k)][PX], (-1, 0, 0): fkey[cid(i, j, k)][MX],
                (0, 1, 0): fkey[cid(i, j1, k)][PY], (0, -1, 0): fkey[cid(i, j, k)][MY],
                (0, 0, 1): fkey[cid(i, j, k1)][PZ], (0, 0, -1): fkey[cid(i, j, k)][MZ],
            }
            FILL.append(((xs[i], ys[j], zs[k], xs[i1 + 1], ys[j1 + 1], zs[k1 + 1]), faces))
for bb, faces in FILL:
    world.brushes.append(box6(*bb, {n: (f if f else "NULL") for n, f in faces.items()}, kind="shell"))
# the sky over everything
world.brushes.append(box(WX0, WY0, SKY_Z, WX1, WY1, SKY_Z + 16, "SKY", kind="sky"))

# ---------------------------------------------------------------------------------------
# details: stairs, ladders, raised blocks, railings
STAIRS, LADDERS = [], []
CONC, STEP_TOP, RAIL, METAL = "CRETE4_WALL01", "C1A1_FLR1", "CSTRIKE_ME4METL", "CSTRIKE_ME4METL"


def stairs(xa, ya, xb, yb, z0, z1, toward, side=CONC, top=STEP_TOP, name=""):
    """16-high steps filling xa..xb, ya..yb, rising from z0 to z1 toward n/s/e/w; the steps don't clip,
    a CLIP ramp over them is what everyone walks on (creatures too)"""
    group("stairs:" + name)
    n = int(round((z1 - z0) / 16.0))
    assert n * 16 == z1 - z0, name
    length = (yb - ya) if toward in "ns" else (xb - xa)
    d = length / n
    for i in range(n):
        h = z0 + 16 * (i + 1)
        b = {"n": (xa, ya + d * i, z0, xb, yb, h), "s": (xa, ya, z0, xb, yb - d * i, h),
             "e": (xa + d * i, ya, z0, xb, yb, h), "w": (xa, ya, z0, xb - d * i, yb, h)}[toward]
        NC(box(*b, side, top=top, hidden=((0, 0, -1),)))
    D(ramp(xa, ya, xb, yb, z0, z0, z1, toward), "ramp")
    mx, my = (xa + xb) / 2, (ya + yb) / 2
    foot = {"n": (mx, ya - 24), "s": (mx, yb + 24), "e": (xa - 24, my), "w": (xb + 24, my)}[toward]
    head = {"n": (mx, yb + 24), "s": (mx, ya - 24), "e": (xb + 24, my), "w": (xa - 24, my)}[toward]
    STAIRS.append((name, foot + (z0,), head + (z1,)))


def ladder(face, lo, hi, side, z_floor, z_top, name=""):
    """a ladder for defenders only, as on ls_outpost: on a face (x or y = face) from lo to hi along it,
    the climber on `side` (n/s/e/w) of it. A 40-high step at its foot (players hop on, creatures step 18),
    the ladder itself from 76 over the floor (over anything standing on the ground) to 24 over the top"""
    group("ladder:" + name)
    o = {"w": -1, "e": 1, "s": -1, "n": 1}[side]
    along_y = side in "we"

    def slab(d0, d1, a0, a1, z0, z1, tex, top=None, hidden=()):
        da, db = sorted((face + o * d0, face + o * d1))
        if along_y:
            return box(da, a0, z0, db, a1, z1, tex, top=top, hidden=hidden)
        return box(a0, da, z0, a1, db, z1, tex, top=top, hidden=hidden)
    back = {"w": (1, 0, 0), "e": (-1, 0, 0), "s": (0, 1, 0), "n": (0, -1, 0)}[side]
    P(slab(0, 40, lo - 8, hi + 8, z_floor, z_floor + 40, "MltryCrteSd", top="MltryCrteTp", hidden=(back, (0, 0, -1))))
    D(slab(0, 4, lo, hi, z_floor + 40, z_top, METAL, hidden=(back, (0, 0, -1))))
    brush_ent("func_wall", [slab(5, 7, lo + 4, hi - 4, z_floor + 48, z_top - 2, "{CSTRIKE_LE6LAD")], rendermode=4, renderamt=255)
    lb = slab(8, 24, lo, hi, z_floor + 76, z_top + 24, "AAATRIGGER")
    lb.kind = "trigger"
    brush_ent("func_ladder", [lb])
    D(slab(0, 6, lo - 4, lo, z_top + 4, z_top + 40, "+0~LAB1_CAU"))
    D(slab(0, 6, hi, hi + 4, z_top + 4, z_top + 40, "+0~LAB1_CAU"))
    m = (lo + hi) / 2
    foot = (face + o * 20, m) if along_y else (m, face + o * 20)
    head = (face - o * 24, m) if along_y else (m, face - o * 24)
    LADDERS.append((name, foot[0], foot[1], z_floor, z_floor + 40, z_floor + 76, head[0], head[1], z_top))


def rail(x0, y0, x1, y1, z, h=40, tex=RAIL):
    D(box(x0, y0, z, x1, y1, z + h, tex, hidden=((0, 0, -1),)))


# --- the atrium: stairs up to the gallery (SW and NE), the defenders' ladder (east), pillars, railing
stairs(-512, -352, -384, -64, 0, UP, "s", name="atrium SW")
stairs(384, 96, 512, 384, 0, UP, "n", name="atrium NE")
group("atrium")
for px, py in [(-544, -384), (512, -384), (-544, 384), (512, 384), (-544, -16), (-16, -384), (-16, 384)]:
    D(box(px, py, 0, px + 32, py + 32, SLAB, "LAB1_W8A2", hidden=((0, 0, 1), (0, 0, -1))))
D(box(512, 0, 0, 544, 64, SLAB, "LAB1_W8A2", hidden=((0, 0, 1), (0, 0, -1))))          # the ladder's pillar
ladder(512, 0, 64, "w", 0, UP, name="atrium")
group("railing")
rail(-520, -360, -512, 392, UP)                       # west edge
rail(-384, -360, 512, -352, UP)                       # south edge (the SW stair's top is open)
rail(-512, 384, 384, 392, UP)                         # north edge (the NE stair's top is open)
rail(512, -360, 520, 0, UP)                           # east edge (the ladder's top is open)
rail(512, 64, 520, 392, UP)
# the broken skylight: beams (two gone), CLIP at roof level keeps everyone in (fliers get the air under it)
group("skylight")
for bx in (-256, 0, 256):
    D(box(bx - 8, -352, SKYL - 16, bx + 8, 384, SKYL, METAL))
D(box(-512, 8, SKYL - 16, -256 - 8, 24, SKYL, METAL))
D(box(256 + 8, 8, SKYL - 16, 512, 24, SKYL, METAL))
D(box(-512, -352, SKYL, 512, 384, SKYL + 16, "CLIP"), "clip")
# the seating pit: benches round its floor (cover)
# the seating ring in the middle of the atrium floor: low benches round open floor. (It was a sunken pit; Last
# Stand's fall-back spot is lst_base's origin, 0 16 0, so the bots fell back into the lowest spot in the atrium.)
group("seating")
for bx0, by0, bx1, by1 in [(-48, -112, 48, -96), (-48, 128, 48, 144), (-136, -32, -120, 64), (120, -32, 136, 64)]:
    P(box(bx0, by0, 0, bx1, by1, 24, "FIFTIES_DSK1", top="FIFTIES_DSK1"))
# reception desk (by the lobby door), planters on the atrium's corners
group("atrium props")
P(box(256, -224, 0, 384, -192, 44, "FIFTIES_DSK1", top="C1A1_FLR1"))
P(box(352, -192, 0, 384, -96, 44, "FIFTIES_DSK1", top="C1A1_FLR1"))
for px, py in [(-448, 96), (416, -336), (-160, 288)]:
    P(box(px, py, 0, px + 64, py + 64, 40, "CRETE2_WALL01", top="OUT_GRVL2"))
for px, py in [(-288, -96), (192, 64)]:
    P(box(px, py, 0, px + 48, py + 48, 48, "MltryCrteSd", top="MltryCrteTp"))

# --- the armory: Barney's counter wall to wall (CLIP over it: you buy across it), lockers, the buy zone
group("armory")
P(box(-384, 800, 0, 384, 816, 40, METAL, top="CSTRIKE_FE2SQRS"))
D(box(-384, 800, 40, 384, 816, SLAB, "CLIP"), "clip")
P(box(-352, 904, 0, 352, 928, 112, "C1A1_LOCKER", hidden=((0, 1, 0),)))      # a row of lockers (one brush)
P(box(-368, 640, 0, -320, 688, 48, "MltryCrteSd", top="MltryCrteTp"))
P(box(288, 640, 0, 368, 688, 40, "LAB1_COMP3", top=METAL))           # the upgrade bench
for bx in (-80, 64):
    D(box(bx, 572, 0, bx + 16, 576, 112, "+0~LAB1_CAU", hidden=((0, 1, 0),)))
D(box(-64, 572, 116, 64, 576, 124, "~LIGHT5A", hidden=((0, 1, 0),)))
brush_ent("func_buyzone", [box(-384, 608, 0, 384, 928, SLAB, "AAATRIGGER", kind="trigger")], team=2)
point("info_target", 0, 864, 16, targetname="lst_shop")          # behind the counter

# --- the control room (the last stand): consoles on the back wall, a table, the window wall's sills
group("control")
for cx in (-352, -160, 32, 224):
    P(box(cx, 880, UP, cx + 128, 928, UP + 40, "~LAB1_COMP3", top=METAL, hidden=((0, 1, 0),)))
P(box(-64, 784, UP, 64, 832, UP + 36, "FIFTIES_DSK1", top="C1A1_FLR1"))

# --- the server room: racks with aisles (cover), its balcony door; the offices' desks
group("server")
for ry in (352, 512, 672, 832):
    P(box(800, ry, UP, 1024, ry + 32, UP + 96, "LAB3_W1A", top=METAL))
group("offices")
for ox, oy in [(-1056, -160), (-880, -160), (-1056, 96), (-880, 96), (-1056, 640), (-880, 800)]:
    P(box(ox, oy, UP, ox + 96, oy + 48, UP + 36, "FIFTIES_DSK1", top="FIFTIES_DSK1"))

# --- labs: lab benches (perk stations stand at them)
group("labs")
LAB_BENCHES = [(-1056, -704, -944, -656), (-560, -864, -432, -816), (-1056, 736, -944, 784), (840, -416, 1016, -368),
               (-640, -224, -592, -96)]
for bx0, by0, bx1, by1 in LAB_BENCHES[:4]:
    P(box(bx0, by0, 0 if bx0 < 700 else UP, bx1, by1, (0 if bx0 < 700 else UP) + 44, "LAB1_COMP3", top=METAL))
P(box(-688, -224, UP, -640, -96, UP + 44, "LAB1_COMP3", top=METAL))       # gallery west bench
P(box(-224, -528, UP, -96, -480, UP + 44, "LAB1_COMP3", top=METAL))       # gallery south bench
P(box(640, 448, 0, 688, 560, 44, "LAB1_COMP3", top=METAL))                 # arcade NE bench
# containment corridor: vats along the walls; decon (blue) room: shower stalls
group("containment")
for vy in (672, 800):
    P(box(-704, vy, 0, -640, vy + 64, 128, "C2A4_VAT1", top=METAL, hidden=((-1, 0, 0),)))
group("decon")
for dx in (448, 576):
    P(box(dx, 928, 0, dx + 96, 992, 96, "GLASS_MED", top=METAL, hidden=((0, 1, 0),)))
# cargo bay: crates, a shelving row; cafeteria tables; lobby benches
group("cargo")
for cx, cy, w, h in [(-1088, 128, 96, 64), (-1072, 16, 48, 48), (-848, 160, 64, 64)]:
    P(box(cx, cy, 0, cx + w, cy + w, h, "MltryCrteSd", top="MltryCrteTp"))
P(box(-1120, -192, 0, -1088, -96, 128, "CRETE2_WALL02", top=METAL, hidden=((-1, 0, 0),)))
group("cafe")
for tx, ty in [(256, -896), (480, -896), (256, -704), (480, -704), (832, -800), (976, -560)]:
    P(box(tx, ty, 0, tx + 96, ty + 64, 36, "FIFTIES_DSK1", top="FIFTIES_DSK1"))
group("lobby")
P(box(800, 128, 0, 832, 224, 24, "FIFTIES_DSK1"))
P(box(800, -224, 0, 832, -128, 24, "FIFTIES_DSK1"))

# --- outside, west: the truck-yard balcony (off the offices) and its ladder; containers, trucks
group("tbalcony")
D(box(-1280, 224, 0, -1152, 384, UP, CONC, top="C1A1_FLR1", hidden=((1, 0, 0), (0, 0, -1))))
ladder(-1280, 272, 336, "w", 0, UP, name="truck yard")
rail(-1280, 376, -1152, 384, UP)
rail(-1280, 224, -1152, 232, UP)
rail(-1280, 232, -1272, 272, UP)
rail(-1280, 336, -1272, 376, UP)
group("truckyard")
P(box(-1856, 256, 0, -1664, 352, 112, "OUT_BOXA", top="OUT_BOX2"))          # a container
P(box(-1440, -608, 0, -1248, -512, 96, "OUT_DMP2A", top="OUT_DMPLID"))      # the truck
P(box(-1792, -96, 0, -1728, -32, 64, "MltryCrteSd", top="MltryCrteTp"))
P(box(-1440, 416, 0, -1392, 464, 48, "OUT_TNK1", top=METAL))
group("hangar")
P(box(-1792, 864, 0, -1536, 1056, 144, "OUT_DMP3A", top="OUT_DMPLID"))     # a box van
P(box(-1408, 640, 0, -1344, 704, 64, "MltryCrteSd", top="MltryCrteTp"))
# the boiler hall: the maintenance platform up to G6 and its stairs, two boilers
group("boiler")
D(box(-1408, -928, 0, -1152, -736, UP, CONC, top="C1A1_FLR1", hidden=((1, 0, 0), (0, 1, 0), (0, 0, -1))))
stairs(-1696, -928, -1408, -800, 0, UP, "e", name="boiler")
# the boiler casing fills the strip between the stairs and the north wall: it was a dead end under the platform
# where creatures sent to guard G6 (gm_laststand's idle recall: a spot just outside the gate, on the platform)
# stopped at the nearest floor they could reach and stood (bench sims, 2026-12-11)
P(box(-1696, -800, 0, -1408, -736, SKYL, "CRETE4_WALL01", top=METAL, hidden=((0, 1, 0), (0, 0, 1))))
group("boiler props")
for bx, by in [(-1920, -1024), (-1920, -880)]:
    P(box(bx, by, 0, bx + 96, by + 96, 224, "C3A2A_TNK1", top=METAL, hidden=((-1, 0, 0),)))
P(box(-1536, -1344, 0, -1408, -1280, 64, "MltryCrteSd", top="MltryCrteTp"))

# --- outside, east: parked cars, the helipad (landing, its stairs, the balcony and its ladder)
group("parking")
for cx, cy in [(1344, -640), (1344, -320), (1600, -480), (1600, 128)]:
    P(box(cx, cy, 0, cx + 96, cy + 192, 56, "OUT_DMP1A", top="OUT_DMPLID"))
group("helipad")
D(box(1152, 768, PAD_Z, 1344, 1024, UP, CONC, top="C1A1_FLR1", hidden=((-1, 0, 0), (0, 1, 0), (0, 0, -1))))
stairs(1344, 832, 1536, 960, PAD_Z, UP, "w", name="helipad")
# walls flanking the stairs (the strips beside them were dead ends under the landing, where creatures sent to guard
# G5 stopped and stood, as at the boiler hall's stairs: bench sims, 2026-12-12)
for wy0, wy1 in ((768, 832), (960, 1024)):
    P(box(1344, wy0, PAD_Z, 1536, wy1, UP + 64, CONC, top=METAL, hidden=() if wy0 == 768 else ((0, 1, 0),)))
rail(1152, 768, 1344, 776, UP)
rail(1336, 776, 1344, 832, UP)
rail(1336, 960, 1344, 1024, UP)
D(box(1152, 416, PAD_Z, 1280, 576, UP, CONC, top="C1A1_FLR1", hidden=((-1, 0, 0), (0, 0, -1))))
ladder(1280, 464, 528, "e", PAD_Z, UP, name="helipad")
rail(1152, 568, 1280, 576, UP)
rail(1152, 416, 1280, 424, UP)
rail(1272, 424, 1280, 464, UP)
rail(1272, 528, 1280, 568, UP)
group("helipad props")
P(box(1680, 1312, PAD_Z, 1776, 1504, PAD_Z + 112, "OUT_DMP3A", top="OUT_DMPLID"))      # a van on the service road
P(box(1840, 1600, PAD_Z, 1904, 1664, PAD_Z + 64, "MltryCrteSd", top="MltryCrteTp"))
P(box(1536, 512, PAD_Z, 1792, 768, PAD_Z + 2, "LAB1_HELPAD"))
P(box(1824, 896, PAD_Z, 1888, 960, PAD_Z + 64, "MltryCrteSd", top="MltryCrteTp"))
# --- north: the cell block; south: the service yard's dumpster, the outfall's grate
group("cells")
P(box(-768, 1440, 0, -720, 1488, 64, "MltryCrteSd", top="MltryCrteTp"))
P(box(-176, 1440, 0, -112, 1504, 96, "C2A4_VAT1", top=METAL, hidden=((0, 1, 0),)))
group("svcyard")
P(box(256, -1504, 0, 416, -1408, 72, "OUT_DMP1A", top="OUT_DMPLID"))
P(box(-928, -1904, 0, -864, -1888, 96, "GRATE_RUST", hidden=((0, -1, 0),)))

# --- the trap looks at each gate (decon sprinklers, laser grid, steam vents: looks only)
group("trap looks")
for vx, vy in [(-1296, -40), (-1296, 24)]:                          # G1: steam vents in the yard floor
    P(box(vx, vy, 0, vx + 32, vy + 16, 2, "GRATE_RUST"))
for vx, vy in [(-40, -1184), (24, -1184)]:                           # G3: steam vents
    P(box(vx, vy, 0, vx + 16, vy + 32, 2, "GRATE_RUST"))
for py in (-112, 96):                                                # G2: laser grid emitters
    P(box(1200, py, 0, 1216, py + 16, 96, METAL))
    D(box(1216, py + 4, 80, 1220, py + 12, 88, "~SPOTRED", hidden=((-1, 0, 0),)))
for px in (-688, -448):                                              # G4: decon sprinklers (pipe overhead)
    D(box(px, 1056, 160, px + 16, 1216, 176, "C3A2A_PIPE1", hidden=((0, 0, 1),)))
for py in (816, 976):                                                # G5: laser emitters on the landing rails
    D(box(1176, py - 8, UP, 1184, py, UP + 64, METAL))
for vy in (-880, -784):                                              # G6: steam vents on the platform
    P(box(-1232, vy, UP, -1200, vy + 16, UP + 2, "GRATE_RUST"))
# lobby glass (solid; you see the lot through it)
for gy0, gy1 in [(-224, -96), (96, 224)]:
    brush_ent("func_wall", [box(1132, gy0, 32, 1140, gy1, 144, "GLASS_MED")], rendermode=2, renderamt=110)

# ---------------------------------------------------------------------------------------
# barricades: boards with gaps you see and shoot through + one CLIP brush across the opening (ls_outpost)


def barricade(label, ident, axis, out, inward, lo, hi, z0=0):
    """axis 'x': the opening spans y lo..hi and the wall's outer face is at x = out (inward +1/-1 toward
    inside); axis 'y': it spans x lo..hi, outer face y = out. The frame is recessed 4 into the opening,
    the boards 3 inside the frame's faces, the rail 1 under the lintel; faces touching jambs, floor,
    lintel or posts are NULL (no z-fighting)."""
    group("gate:" + ident)
    f0 = out + 4 * inward
    f1 = f0 + 12 * inward
    fa, fb = min(f0, f1), max(f0, f1)

    def slab(d0, d1, zz0, zz1, a0, a1, tex, top, hidden=()):
        if axis == "x":
            return box(d0, a0, zz0, d1, a1, zz1, tex, top=top, hidden=hidden)
        return box(a0, d0, zz0, a1, d1, zz1, tex, top=top, hidden=hidden)
    lo_n = (0, -1, 0) if axis == "x" else (-1, 0, 0)
    hi_n = (0, 1, 0) if axis == "x" else (1, 0, 0)
    up, down = (0, 0, 1), (0, 0, -1)
    D(slab(fa, fb, z0, z0 + GATE_H, lo, lo + 12, "TNNL_BRD1", "TNNL_BRD1B", hidden=(lo_n, up, down)))
    D(slab(fa, fb, z0, z0 + GATE_H, hi - 12, hi, "TNNL_BRD1", "TNNL_BRD1B", hidden=(hi_n, up, down)))
    for b0, b1 in [(6, 16), (32, 42), (58, 68), (84, 94)]:
        brush_ent("func_illusionary", [slab(fa + 3, fb - 3, z0 + b0, z0 + b1, lo + 8, hi - 8, "CRATE27", "TNNL_BRD1B",
                                            hidden=(lo_n, hi_n))], targetname=ident + "_boards")
    clip = slab(fa, fb, z0, z0 + GATE_H, lo + 12, hi - 12, "CLIP", "CLIP")
    clip.kind = "clip"
    brush_ent("ls_barricade", [clip, slab(fa + 2, fb - 2, z0 + GATE_H - 6, z0 + GATE_H - 1, lo + 10, hi - 10, "TNNL_BRD1B", "TNNL_BRD1B",
                                          hidden=(lo_n, hi_n))],
              targetname=ident, name=label, label=label, team=2, hp=800, repair_secs=3, repair_cost=100, blocks_bots=1,
              boards=ident + "_boards", see_through=1)


barricade("G1 Cargo bay", "g1", "x", -1152, 1, -G, G)
barricade("G2 Lobby", "g2", "x", 1152, -1, -G, G)
barricade("G3 Service corridor", "g3", "y", -1024, 1, -G, G)
barricade("G4 Containment", "g4", "y", 1024, -1, -624, -496)
barricade("G5 Roof door", "g5", "x", 1152, -1, 832, 960, z0=UP)
barricade("G6 Maintenance catwalk", "g6", "x", -1152, 1, -896, -768, z0=UP)

# ---------------------------------------------------------------------------------------
# entities
# 32 CT spawns: 14 on the atrium floor, 10 on the gallery, 8 in the control room
CT_SPAWNS = [(x, -256, 0, 90) for x in (-288, -192, -96, 0, 96, 192, 288)]
CT_SPAWNS += [(x, 256, 0, 270) for x in (-288, -192, -96, 0, 96, 192, 288)]
CT_SPAWNS += [(x, -448, UP, 90) for x in (-320, -192, -64, 64, 192)]
CT_SPAWNS += [(-608, -256, UP, 0), (-608, 0, UP, 0), (-608, 256, UP, 0), (608, -256, UP, 180), (608, 192, UP, 180)]
CT_SPAWNS += [(x, y, UP, 270) for y in (672, 752) for x in (-288, -160, 160, 288)]
assert len(CT_SPAWNS) == 32
for sx, sy, fz, yaw in CT_SPAWNS:
    point("info_player_start", sx, sy, fz + 36, angles="0 %d 0" % yaw)
# 32 T spawns (only when Last Stand runs without creatures: zombie bots are the Terrorists then):
# 16 in the truck yard's south-west part, 16 in the cell corridor
T_SPAWNS = [(x, y, 0, 0) for y in (-560, -464, -368, -272) for x in (-1856, -1760, -1664, -1568)]
T_SPAWNS += [(x, y, 0, 270) for y in (1360, 1456) for x in (-1248, -1120, -992, -864, -608, -480, -352, -224)]
assert len(T_SPAWNS) == 32
for sx, sy, fz, yaw in T_SPAWNS:
    point("info_player_deathmatch", sx, sy, fz + 36, angles="0 %d 0" % yaw)

wave = dict(team=1, radius=96, rate=1.2)
SPAWNERS = [("Cell tunnel", -1824, 1408, 0), ("Truck yard", -2304, -832, 0), ("Parking lot", 2304, -1088, 0),
            ("Sewer outfall", -960, -1792, 0), ("Helipad road", 1792, 1776, PAD_Z), ("Boiler hall", -1888, -1328, 0)]
for name, x, y, fz in SPAWNERS:
    point("ls_wave_spawner", x, y, fz + 8, name=name, **wave)
# air spawners (fliers only: the walkers all come from the ground ones above): under the broken skylight,
# in the atrium's void, so fliers drop in over the base; each one's spread (radius, 32 up and down) is open air
AIR_SPAWNERS = [("Skylight west", -250, -150, 330), ("Skylight east", 250, 180, 330)]
for name, x, y, z in AIR_SPAWNERS:
    point("ls_wave_spawner", x, y, z, name=name, team="t", air=1, radius=120, rate=1.2)
# stukabats roosting in the hangar's roof (they hang under it until someone comes in)
ROOST = [(-1760, 680, 400), (-1440, 760, 400), (-1680, 1120, 400), (-1400, 1088, 400)]
for x, y, z in ROOST:
    point("ls_creature", x, y, z, type="stukabat", behaviour="idle")
# supply drops: the helipad (up the stairs past G5's landing: risk for reward) and the truck yard
DROPS = [(-1536, 320, 0), (-1600, 64, 0), (1600, 640, PAD_Z), (1728, 864, PAD_Z)]
for x, y, fz in DROPS:
    point("ls_supply_drop", x, y, fz + 8, table="drop", fall_secs=12)
point("ls_loot_container", -1024, -96, 8, table="default", tier=2)
point("ls_loot_container", 0, 880, UP + 8, table="gear", tier=2)
point("ls_loot_container", -1440, 960, 8, table="default", tier=3)
point("ls_weapon_spawner", -288, 160, 8, item="table:pistols", tier=2, respawn_secs=30)
point("ls_weapon_spawner", -320, 480, UP + 8, item="table:snipers", tier=3, respawn_secs=60)
point("ls_weapon_spawner", -928, 0, UP + 8, item="table:rifles", tier=3, respawn_secs=60)
# the base for the overrun rule: the atrium and its arcade (and the gallery over it)
point("ls_damage_zone", 0, 16, 0, targetname="lst_base", name="Base", enabled=0, show=0, dmg=0, size="1408 1120 256")
# Last Stand's kit markers (W1): perks at lab benches, the upgrade bench in the armory, mystery box
# spots, one trap per gate just outside it, raised spots the bots like to hold
LS = dict(mode="laststand")
PERKS = [("tough", -1000, -616, 0), ("hands", -496, -776, 0), ("doubletap", -600, -160, UP), ("revive", 600, 504, 0),
         ("feet", -160, -440, UP)]
for perk, x, y, fz in PERKS:
    point("ls_marker", x, y, fz + 4, kind="lst_perk", perk=perk, **LS)
point("ls_marker", 328, 728, 4, kind="lst_bench", **LS)
BOXES = [(-608, -448, 0), (-224, 480, UP), (928, -640, 0)]
for x, y, fz in BOXES:
    point("ls_marker", x, y, fz + 4, kind="lst_box", **LS)
TRAPS = [(-1264, 0, 0, "192 192 96"), (1264, 0, 0, "192 192 96"), (0, -1136, 0, "192 192 96"), (-560, 1136, 0, "192 192 96"),
         (1248, 896, UP, "160 192 96"), (-1280, -832, UP, "192 160 96")]
for x, y, fz, size in TRAPS:
    point("ls_marker", x, y, fz + 4, kind="lst_trap", size=size, **LS)
# the spots defenders hold between fall-backs (gm_laststand: each goes to the nearest gate): the gallery's four
# corners, its west / east / south strips over the cargo bay, lobby and service doors, the control room's door and
# two inside it at the window wall; the server room (G5) and maintenance (G6) behind the upper gates
# (the gallery's spots stand 20 inside the railing: from further back a standing player can't see the atrium floor
# over its 40; the east one is off the ladder's top)
HOLDS = [(-540, -380, UP), (540, -380, UP), (-540, 412, UP), (540, 412, UP), (-540, 0, UP), (540, -128, UP), (0, -380, UP),
         (0, 412, UP), (-192, 720, UP), (192, 720, UP), (928, 896, UP), (-928, -640, UP)]
for x, y, fz in HOLDS:
    point("ls_marker", x, y, fz + 4, kind="lst_hold", **LS)

# light: a dim cold moon through the broken skylight; each room its own colour (some flicker)
point("light_environment", 0, 0, SKY_Z - 32, pitch=-60, angles="0 220 0", _light="110 130 190 70", _diffuse_light="40 50 90 25")
LIGHTS = []


def light(x, y, z, col, style=0):
    keys = {"_light": col}
    if style:
        keys["style"] = style
    LIGHTS.append((x, y, z))
    return point("light", x, y, z, **keys)


group("light fixtures")
for v in VOLUMES:
    if not v.light:
        continue
    col, spacing, style = v.light
    x0, y0, z0, x1, y1, z1 = v.b
    nx_, ny_ = max(1, int(round((x1 - x0) / spacing))), max(1, int(round((y1 - y0) / spacing)))
    for a in range(nx_):
        for b in range(ny_):
            lx, ly = x0 + (x1 - x0) * (a + 0.5) / nx_, y0 + (y1 - y0) * (b + 0.5) / ny_
            if v.name == "arcade" and -544 <= lx <= 544 and -384 <= ly <= 416:
                continue           # (under the void: the arcade's ring only)
            if v.name == "gallery" and -528 <= lx <= 528 and -368 <= ly <= 400:
                continue
            lx, ly = round(lx / 8) * 8, round(ly / 8) * 8
            # a flush panel: only its face shows (2 thick, the edges NULL: one polygon, not five)
            D(box(lx - 16, ly - 16, z1 - 2, lx + 16, ly + 16, z1, "NULL", bottom="~LIGHT3A", hidden=((0, 0, 1),)))
            light(lx, ly, z1 - 24, col, style if (a + b) % 2 == 0 else 0)
# the void: lamps on the shaft walls, the arcade pillars' lamps; outside: lamp posts, floodlights
for lx, ly in [(-496, 0), (496, -160), (0, -336), (0, 368)]:
    light(lx, ly, 420, WARM + " 140")
light(0, 16, 300, "180 200 255 90")
group("lamp posts")
POSTS = [(-1504, -160), (-1504, 448), (-1600, -1200), (1504, -160), (1856, -704), (0, -1280), (-704, -1408), (1856, 704),
         (-2304, -320), (2176, -640)]
for px, py in POSTS:
    zf = PAD_Z if 384 <= py <= 1024 and px > 1152 else 0
    P(box(px - 8, py - 8, zf, px + 8, py + 8, zf + 224, METAL))
    D(box(px - 24, py - 24, zf + 224, px + 24, py + 24, zf + 232, METAL, bottom="~LIGHT3A"))
    light(px + 32, py, zf + 208, ("255 190 120 200" if zf == 0 else "220 230 255 240"))
for lx, ly, lz, col in [(-1184, 1600, 120, GREEN + " 60"), (1792, 1200, PAD_Z + 180, AMBER + " 80"), (1792, 1700, PAD_Z + 160, AMBER + " 60"), (-960, -1700, 140, GREEN + " 60"), (2304, -1000, 160, AMBER + " 60"),
                        (-2304, -700, 160, AMBER + " 60"), (-1700, -1300, 380, AMBER + " 90"), (-1600, 900, 460, COOL + " 100")]:
    light(lx, ly, lz, col)

point("ambient_generic", 0, 16, 240, message="ambience/labdrone1.wav", health=4, spawnflags=1, pitch=100)
point("ambient_generic", 0, 760, 280, message="ambience/computalk1.wav", health=3, spawnflags=2, pitch=100)
point("ambient_generic", 928, 640, 280, message="ambience/techamb1.wav", health=3, spawnflags=4, pitch=100)
point("ambient_generic", -560, 1200, 96, message="ambience/labmoan.wav", health=4, spawnflags=4, pitch=90)
point("ambient_generic", -1600, -1100, 120, message="ambience/steamjet1.wav", health=4, spawnflags=4, pitch=100)
point("ambient_generic", -960, -1760, 96, message="ambience/drips.wav", health=4, spawnflags=4, pitch=100)
point("ambient_generic", -1536, 0, 160, message="ambience/wind2.wav", health=3, spawnflags=8, pitch=95)
point("ambient_generic", 1536, 0, 160, message="ambience/wind2.wav", health=3, spawnflags=8, pitch=90)

# ---------------------------------------------------------------------------------------
# the placement validator
ERR = []


def err(msg):
    ERR.append(msg)


SOLID_KINDS = ("prop", "shell", "clip", "ramp")
solid_detail = [b for b, e in DETAIL if e.keys["classname"] in ("func_detail", "func_wall", "ls_barricade") and not b.noclip
                and b.kind != "trigger" and not (e.keys["classname"] == "func_wall" and b.faces[0][3].startswith("{"))]
HASH = {}
HS = 128


def hkeys(bb):
    for i in range(int(bb[0] // HS), int(bb[3] // HS) + 1):
        for j in range(int(bb[1] // HS), int(bb[4] // HS) + 1):
            yield (i, j)


for b in solid_detail:
    for k in hkeys(b.bounds):
        HASH.setdefault(k, []).append(b)


def detail_solid(x, y, z, skip=None):
    for b in HASH.get((int(x // HS), int(y // HS)), ()):
        if b is skip:
            continue
        x0, y0, z0, x1, y1, z1 = b.bounds
        if x0 < x < x1 and y0 < y < y1 and z0 < z < z1:
            if b.is_box:
                return True
            # a ramp: under its slope
            if all(dot(f[4], sub((x, y, z), f[1])) < 0 for f in b.faces):
                return True
    return False


def solid(x, y, z, skip=None):
    return fill_solid(x, y, z) or detail_solid(x, y, z, skip)


def box_hits_fill(bb):
    x0, y0, z0, x1, y1, z1 = bb
    if x0 < WX0 or y0 < WY0 or z0 < WZ0 or x1 > WX1 or y1 > WY1 or z1 > SKY_Z:
        return True
    i0, i1 = bisect.bisect_right(xs, x0) - 1, bisect.bisect_left(xs, x1)
    j0, j1 = bisect.bisect_right(ys, y0) - 1, bisect.bisect_left(ys, y1)
    k0, k1 = bisect.bisect_right(zs, z0) - 1, bisect.bisect_left(zs, z1)
    for k in range(max(k0, 0), min(k1, NZ)):
        for j in range(max(j0, 0), min(j1, NY)):
            for i in range(max(i0, 0), min(i1, NX)):
                if owner[cid(i, j, k)] < 0:
                    return True
    return False


def shrink(bb, e=0.5):
    return (bb[0] + e, bb[1] + e, bb[2] + e, bb[3] - e, bb[4] - e, bb[5] - e)


def overlap(a, b):
    return a[0] < b[3] and b[0] < a[3] and a[1] < b[4] and b[1] < a[4] and a[2] < b[5] and b[2] < a[5]


# 1. overlaps: no detail brush inside the shell; none inside another (a gate's parts, a flight's ramp
#    and its steps, triggers excepted)
everything = [b for b, e in DETAIL if b.kind != "trigger"]
for b in everything:
    if b.is_box and box_hits_fill(shrink(b.bounds)):
        err("OVERLAP %s (%s) at %s goes into the walls/floor" % (b.kind, b.group, [fmt(c) for c in b.bounds]))
ALL_HASH = {}
for b in everything:
    for k in hkeys(b.bounds):
        ALL_HASH.setdefault(k, []).append(b)
seen = set()
for cell in ALL_HASH.values():
    for a in range(len(cell)):
        for c in range(a + 1, len(cell)):
            b1, b2 = cell[a], cell[c]
            if (id(b1), id(b2)) in seen:
                continue
            seen.add((id(b1), id(b2)))
            if b1.group == b2.group and (b1.group.startswith(("gate:", "stairs:", "ladder:"))):
                continue
            if overlap(shrink(b1.bounds), shrink(b2.bounds)):
                if not (b1.is_box and b2.is_box):
                    # a ramp's box: only a real problem if a corner of the other is under the slope
                    r, o = (b1, b2) if not b1.is_box else (b2, b1)
                    if not any(detail_solid(x, y, z) and r.faces and all(dot(f[4], sub((x, y, z), f[1])) < 0 for f in r.faces)
                               for x in (o.bounds[0] + 1, o.bounds[3] - 1) for y in (o.bounds[1] + 1, o.bounds[4] - 1)
                               for z in (o.bounds[2] + 1, o.bounds[5] - 1)):
                        continue
                err("OVERLAP %s (%s) and %s (%s) at %s" % (b1.kind, b1.group, b2.kind, b2.group, [fmt(v) for v in b1.bounds]))
# 2. stairs and ladders meet floors (room to stand at both ends, floor under it, the floor going on)


def stand_ok(x, y, z, skip_ramps=False):
    """a standing player fits at feet z (x, y) with floor under it"""
    if not any(solid(x + dx, y + dy, z - 2) for dx in (-12, 0, 12) for dy in (-12, 0, 12)):
        return "no floor"
    for dz in (2, 36, 70):
        for dx in (-15, 0, 15):
            for dy in (-15, 0, 15):
                if solid(x + dx, y + dy, z + dz):
                    return "no room"
    return None


for name, foot, head in STAIRS:
    for end, p in (("foot", foot), ("top", head)):
        w = stand_ok(*p)
        if w:
            err("STAIRS %s: its %s at %d %d z %d: %s" % (name, end, p[0], p[1], p[2], w))
for name, fx, fy, zf, zstep, zlad, hx, hy, ztop in LADDERS:
    if not solid(fx, fy, zstep - 2):
        err("LADDER %s: no step at its foot" % name)
    if zlad - zf < 76:
        err("LADDER %s: starts %d over the floor (creatures reach it under 76)" % (name, zlad - zf))
    if zlad - zstep > 72:
        err("LADDER %s: out of reach from its step" % name)
    w = stand_ok(hx, hy, ztop)
    if w:
        err("LADDER %s: its top at %d %d z %d: %s" % (name, hx, hy, ztop, w))
# 3. props: none floating (most of the footprint on something), none buried (checked as overlaps)
for b, e in DETAIL:
    if not b.prop:
        continue
    x0, y0, z0, x1, y1, z1 = b.bounds
    pts = [(x0 + (x1 - x0) * (a + 0.5) / 6, y0 + (y1 - y0) * (c + 0.5) / 6) for a in range(6) for c in range(6)]
    held = sum(1 for x, y in pts if solid(x, y, z0 - 1, skip=b))
    if held < len(pts) * 0.5:
        err("FLOATING prop (%s) at %s: %d of %d points under it on something" % (b.group, [fmt(v) for v in b.bounds], held, len(pts)))
# 4. lights: none inside a brush (it would give no light)
for x, y, z in LIGHTS:
    if any(solid(x + dx, y + dy, z + dz) for dx in (-2, 2) for dy in (-2, 2) for dz in (-2, 2)) or vol_at(x, y, z) is None:
        err("LIGHT at %d %d %d is inside a brush" % (x, y, z))
# 5. spawns: room to stand, a floor within 24 under the feet, none overlapping another
spawns = [(e.keys["classname"], tuple(float(v) for v in e.keys["origin"].split())) for e in ents
          if e.keys["classname"] in ("info_player_start", "info_player_deathmatch")]
for i, (c, o) in enumerate(spawns):
    feet = o[2] - 36
    if any(solid(o[0] + dx, o[1] + dy, feet + dz) for dx in (-15.5, 0, 15.5) for dy in (-15.5, 0, 15.5) for dz in (0.5, 36, 71.5)):
        err("SPAWN %s at %d %d %d: in a solid" % (c, o[0], o[1], o[2]))
    elif not any(solid(o[0], o[1], feet - d) for d in (1, 8, 16, 24)):
        err("SPAWN %s at %d %d %d: no floor within 24" % (c, o[0], o[1], o[2]))
    for c2, o2 in spawns[i + 1:]:
        if abs(o[0] - o2[0]) < 33 and abs(o[1] - o2[1]) < 33 and abs(o[2] - o2[2]) < 73:
            err("SPAWN %s at %d %d overlaps %s at %d %d" % (c, o[0], o[1], c2, o2[0], o2[1]))
# 6. things in the air: an air spawner's whole spread (radius, 32 up and down, a standing hull on top) is open
#    and 96+ over the floor; a roosting creature has room (48 cube) under a real ceiling (not sky), 96+ up


def box_open(bb):
    """no shell or solid detail brush in this box"""
    if box_hits_fill(bb):
        return False
    return not any(overlap(bb, b.bounds) for b in solid_detail)


def floor_under(x, y, z):
    for d in range(1, 1000, 4):
        if solid(x, y, z - d):
            return z - d
    return None


def ceiling_over(x, y, z):
    for d in range(1, 1000, 4):
        c = cell_at(x, y, z + d)
        if c is None:
            return None, "sky"
        if fill_solid(x, y, z + d):
            v = vol_at(x, y, z + d - 4)
            return z + d, (STYLES[v.style][2] if v else "?")
        hit = [b for b in HASH.get((int(x // HS), int(y // HS)), ()) if b.bounds[0] < x < b.bounds[3] and b.bounds[1] < y < b.bounds[4]
               and b.bounds[2] < z + d < b.bounds[5]]
        if hit:
            return z + d, hit[0].faces[0][3]
    return None, "none"


IN_AIR = set()
for e in ents:
    k, c = e.keys, e.keys["classname"]
    if "origin" not in k:
        continue
    x, y, z = (float(v) for v in k["origin"].split())
    if c == "ls_wave_spawner" and k.get("air") == "1":
        IN_AIR.add(id(e))
        r = float(k.get("radius", 96))
        if not box_open((x - r - 16, y - r - 16, z - 32 - 12, x + r + 16, y + r + 16, z + 32 + 60)):
            err("AIR SPAWNER %s at %d %d %d: its spread (radius %d, 32 up and down) runs into a brush" % (k.get("name"), x, y, z, r))
        f = floor_under(x, y, z)
        if f is None or z - f < 96:
            err("AIR SPAWNER %s at %d %d %d: under 96 over the floor" % (k.get("name"), x, y, z))
    elif c == "ls_creature":
        IN_AIR.add(id(e))
        if not box_open((x - 24, y - 24, z - 24, x + 24, y + 24, z + 24)):
            err("CREATURE %s at %d %d %d: no room (48 cube) round it" % (k.get("type"), x, y, z))
        f = floor_under(x, y, z)
        top, tex = ceiling_over(x, y, z)
        if f is None or z - f < 96:
            err("CREATURE %s at %d %d %d: under 96 over the floor" % (k.get("type"), x, y, z))
        if top is None or tex in ("SKY", "CLIP"):
            err("CREATURE %s at %d %d %d: no ceiling to roost under (%s)" % (k.get("type"), x, y, z, tex))
# 7. every other point entity in open space (markers, spawners, drops, crates, sounds)
for e in ents:
    if id(e) in IN_AIR:
        continue
    if "origin" in e.keys and e.keys["classname"] not in ("light", "light_environment", "info_player_start", "info_player_deathmatch"):
        x, y, z = (float(v) for v in e.keys["origin"].split())
        if any(solid(x + dx, y + dy, z) for dx in (-1, 1) for dy in (-1, 1)) or vol_at(x, y, z) is None:
            err("ENTITY %s at %d %d %d is inside a brush" % (e.keys["classname"], x, y, z))
        if e.keys["classname"] != "ambient_generic" and e.keys.get("targetname") != "lst_shop" and e.keys["classname"] != "ls_damage_zone":
            if not any(solid(x, y, z - d) for d in (1, 4, 8, 12, 16)):
                err("ENTITY %s at %d %d %d: not on a floor" % (e.keys["classname"], x, y, z))
# 8. textures: every one in the three WADs (when they're on this computer)
WAD_DIRS = [d for d in os.environ.get("LS_WAD_DIRS", "").split(os.pathsep) if d] + [
    os.path.expanduser("~/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Loner-Strike Servers/.base/valve"),
    os.path.expanduser("~/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Loner-Strike Servers/.base/cstrike")]
known = set()
found = []
for w in WADS:
    for d in WAD_DIRS:
        p = os.path.join(d, w)
        if os.path.isfile(p):
            data = open(p, "rb").read()
            _, n, off = struct.unpack_from("<4sii", data, 0)
            known |= {data[off + i * 32 + 16: off + i * 32 + 32].split(b"\0")[0].decode("latin-1").upper() for i in range(n)}
            found.append(w)
            break
used_tex = {f[3].upper() for e in ents for b in e.brushes for f in b.faces} - {"NULL", "SKY", "CLIP", "AAATRIGGER"}
if len(found) == 3:
    for t in sorted(used_tex - known):
        err("TEXTURE %s is in none of %s" % (t, ", ".join(WADS)))
else:
    print("(textures not checked: the WADs aren't on this computer; LS_WAD_DIRS=<dir>:<dir> to point at them)")

nworld = len(world.brushes)
ndet = len(detail.brushes) + len(detail_nc.brushes)
print("ls_lab.map: %d world brushes, %d detail brushes, %d entities, %d textures, %d lights" % (nworld, ndet, len(ents), len(used_tex), len(LIGHTS)))
print("validator: %d stairs, %d ladders, %d props, %d spawns checked" % (len(STAIRS), len(LADDERS), sum(1 for b, e in DETAIL if b.prop), len(spawns)))
if ERR:
    for m in ERR:
        print("  " + m)
    print("%d problem(s)%s" % (len(ERR), "; writing anyway (ALLOW_OVERLAP=1)" if os.environ.get("ALLOW_OVERLAP") else "; nothing written"))
    if not os.environ.get("ALLOW_OVERLAP"):
        sys.exit(1)
with open(os.path.join(HERE, "ls_lab.map"), "w") as f:
    f.write("// ls_lab: generated by build_map.py (edit that, or this in the map editor)\n")
    for i, e in enumerate(ents):
        f.write(e.text(i) + "\n")
print("wrote ls_lab.map")


def preview(path, scale=8):
    """a quick top-down: ground floor left, upper floor right (open space by kind, gates yellow, CT spawns
    blue, T spawns red, wave spawners magenta, supply drops cyan, ladders and stairs white)"""
    import zlib
    w, h = (WX1 - WX0) // scale, (WY1 - WY0) // scale
    W_ = 2 * w + 8
    img = bytearray(b"\x18\x1a\x16" * (W_ * h))

    def put(px, py, c):
        if 0 <= px < W_ and 0 <= py < h:
            img[(py * W_ + px) * 3:(py * W_ + px) * 3 + 3] = bytes(c)

    def rect(x0, y0, x1, y1, c, off):
        for py in range(int((WY1 - y1) / scale), int((WY1 - y0) / scale)):
            for px in range(int((x0 - WX0) / scale), int((x1 - WX0) / scale)):
                put(px + off, py, c)
    colour = {"yard": (74, 82, 65), "park": (74, 82, 65), "svcyard": (74, 82, 65), "pad": (95, 100, 80), "gate": (229, 202, 141),
              "hangar": (86, 94, 72), "boiler": (90, 80, 66), "garage": (70, 70, 64), "outfall": (60, 74, 60),
              "cellblk": (90, 75, 69), "cell": (80, 62, 58), "well": (184, 208, 229)}
    for off, lo, hi in ((0, -64, UP - 1), (w + 8, UP, SKY_Z)):
        for v in VOLUMES:
            if v.b[2] <= hi and v.b[5] > lo and not (v.name == "well"):
                c = colour.get(v.style, (93, 107, 82) if v.inside else (80, 90, 70))
                if v.name in ("void", "arcade", "gallery"):
                    c = (110, 130, 150)
                rect(v.b[0], v.b[1], v.b[3], v.b[4], c, off)
        for b, e in DETAIL:
            if b.kind in ("step", "ramp") or b.group.startswith("ladder:"):
                if b.bounds[2] <= hi and b.bounds[5] > lo:
                    rect(b.bounds[0], b.bounds[1], b.bounds[3], b.bounds[4], (220, 224, 216), off)
        for e in ents:
            if "origin" not in e.keys:
                continue
            x, y, z = (float(q) for q in e.keys["origin"].split())
            if not (lo <= z - 40 <= hi or lo <= z <= hi):
                continue
            c = {"info_player_start": (80, 160, 255), "info_player_deathmatch": (255, 80, 60), "ls_wave_spawner": (255, 0, 255),
                 "ls_supply_drop": (0, 230, 230)}.get(e.keys["classname"])
            if c:
                rect(x - 16, y - 16, x + 16, y + 16, c, off)
    raw = b"".join(b"\0" + bytes(img[y * W_ * 3:(y + 1) * W_ * 3]) for y in range(h))

    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", W_, h, 8, 2, 0, 0, 0))
                           + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


preview(os.path.join(HERE, "preview.png"))
print("wrote preview.png")
