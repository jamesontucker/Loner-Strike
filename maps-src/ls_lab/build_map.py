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
# looks: wall / floor / ceiling textures and lightmap scale per kind of space.
# Pass 2 (2026-12-12): a Half-Life-style research facility from halflife.wad (every CS 1.6 and CZ install has it:
# Steam's shared GoldSrc base depot). Walls are banded by height (absolute z): the ground floor's 176 is a 160-high
# panel texture from the floor up plus a 16 trim under the ceiling; the upper floor's 160 is one panel exactly. Each
# face's texture starts at the corner of the room it faces (no half panels at corners, bands at the right height).
# A wall entry is a texture, or a list of (z top, texture) bands, the last one with None for "everything above".
def BANDS(low, up=None, high=None):
    """(z top, texture, z where the texture's top row sits): the ground floor's 176 shows a 160-high panel from the
    floor up (its bottom rows, a kick plate or grille, repeat as a strip under the ceiling); the slab edge seen from
    the atrium; the upper floor's 160 exactly; the atrium's shaft over the gallery"""
    return [(176, low, 160), (192, "C1A1_TRIM2", 192), (352, up or low, 352), (None, high or up or low, None)]


STYLES = {
    "atrium":  (BANDS("C1A0_W1D1", "C1A0_W1D4", "C1A1_W1"), "LAB1_FLR4", "FIFTIES_CEIL01", 1),
    "gallery": (BANDS("C1A0_W1D1", "C1A0_W1D4", "C1A1_W1"), "C1A0_LABFLRB", "FIFTIES_CEIL01", 1),
    "door":    ("LAB1_PANEL1C", "C1A1_FLR1", "LAB1_PANEL1D", 1),
    "gate":    ("C2A3_GAR1", "C1A1_FLR1", "LAB1_PANEL1D", 1),
    "cargo":   (BANDS("C3A1B_W1"), "GENERIC015V2", "BABTECH_CEIL01", 1),
    "lab":     (BANDS("C1A0_LABW5"), "C1A0_LABFLR", "FIFTIES_CEIL01", 1),
    "lab2":    (BANDS("LAB5_W1A"), "DRKMTLT_FLR01", "LAB1_W8CEIL1", 1),
    "service": (BANDS("C2A4E_W1"), "C1A1_FLR2A", "C1A0_C1", 1),
    "cafe":    (BANDS("C1A0_W1D3"), "FIFTIES_FLR03", "FIFTIES_CEIL01", 1),
    "lobby":   (BANDS("C1A0_W1D1"), "LAB1_FLR4", "FIFTIES_CEIL01", 1),
    "office":  (BANDS("C1A0_W1D5"), "LAB1_FLR9", "FIFTIES_CEIL01", 1),
    "contain": (BANDS("FREEZERC2"), "DRKMTLT_FLR01", "LAB1_W8CEIL1", 1),
    "armory":  (BANDS("C3A1B_W3"), "C1A1_FLR1", "BABTECH_CEIL02", 1),
    "decon":   (BANDS("C1A3WALL06"), "LAB1_W8FLR1C", "LAB1_W8CEIL1A", 1),
    "control": ("DRKMTLT_WALL07", "DRKMTLT_FLR01", "DRKMTLT_CEIL01", 1),
    "server":  ("DRKMTLT_WALL07A", "C2A4_FLR1", "DRKMTLT_CEIL01B", 1),
    "maint":   (BANDS("C3A1B_W3"), "GENERIC015V", "BABTECH_CEIL01", 1),
    "yard":    ("OUT_WALL7", "OUT_PAV3", "SKY", 2),
    "park":    ("CRETE3_WALL01", "OUT_PAV3", "SKY", 2),
    "svcyard": ("OUT_WALL7", "CRETE2_FLR02", "SKY", 2),
    "pad":     ("CRETE3_WALL01", "OUT_PAV3", "SKY", 2),
    "garage":  ("CRETE2_WALL02", "CRETE4_FLR01", "CRETE3_CEIL02A", 1),
    "hangar":  ("SILO2_COR", "GENERIC015V", "SILO2_COR", 2),
    "boiler":  ("C1A4TNNL1", "GENERIC015V", "BABTECH_CEIL03", 2),
    "cellblk": ("C1A3WALL05", "DRKMTLT_FLR01", "LAB1_W8CEIL1", 1),
    "cell":    ("FREEZERC2", "DRKMTLT_FLR01", "LAB1_W8CEIL1", 1),
    "outfall": ("C3A1_W2", "OUT_MUD1", "CRETE3_CEIL02A", 1),
    "well":    ("C1A1_W1", "C1A1_W1", "SKY", 1),
}


def wall_band(style, z, room_top):
    """the wall texture at height z, and the z of its top row (texture alignment)"""
    w = STYLES[style][0]
    if isinstance(w, str):
        return w, room_top
    for top, t, row0 in w:
        if top is None or z < top:
            return t, (min(row0, room_top) if row0 is not None else room_top)
    return w[-1][1], room_top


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
    """Valve 220 axes for a face with outward normal n: floors and ceilings x right / y up; walls with u to the
    right of someone facing the wall (so signs and screens read the right way round on every side)"""
    ax = max(range(3), key=lambda i: abs(n[i]))
    if ax == 2:
        return (1, 0, 0), (0, -1, 0)
    if ax == 0:
        return (0, 1 if n[0] > 0 else -1, 0), (0, 0, -1)
    return (-1 if n[1] > 0 else 1, 0, 0), (0, 0, -1)


# texture sizes (from the WADs when they're on this computer, else from texsizes.json written by the last run)
TEXSIZE = {}
WAD_DIRS = [d for d in os.environ.get("LS_WAD_DIRS", "").split(os.pathsep) if d] + [
    os.path.expanduser("~/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Loner-Strike Servers/.base/valve"),
    os.path.expanduser("~/Library/Application Support/CrossOver/Bottles/Steam/drive_c/Loner-Strike Servers/.base/cstrike")]
WAD_FOUND = []
for _w in WADS:
    for _d in WAD_DIRS:
        _p = os.path.join(_d, _w)
        if os.path.isfile(_p):
            _data = open(_p, "rb").read()
            _, _n, _off = struct.unpack_from("<4sii", _data, 0)
            for _i in range(_n):
                _e = _off + _i * 32
                _fo, _dsz, _sz, _typ = struct.unpack_from("<iiib", _data, _e)
                _name = _data[_e + 16:_e + 32].split(b"\0")[0].decode("latin-1").upper()
                if _typ == 0x43:
                    TEXSIZE.setdefault(_name, struct.unpack_from("<II", _data, _fo + 16))
            WAD_FOUND.append(_w)
            break
TEXSIZE_FILE = os.path.join(HERE, "texsizes.json")
if len(WAD_FOUND) < len(WADS) and os.path.isfile(TEXSIZE_FILE):
    import json as _json
    TEXSIZE.update({k: tuple(v) for k, v in _json.load(open(TEXSIZE_FILE)).items()})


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
        for f in self.faces:
            p0, p1, p2, tex, n, scale = f[:6]
            off = f[6] if len(f) > 6 and f[6] else (0, 0)
            su, sv = scale if isinstance(scale, tuple) else (scale, scale)
            u, v = tex_axes(n)
            ou, ov = off
            w, h = TEXSIZE.get(tex.upper(), (0, 0))
            if w:
                ou %= w
            if h:
                ov %= h
            pts = " ".join("( %s %s %s )" % tuple(fmt(c) for c in p) for p in (p0, p1, p2))
            out.append("%s %s [ %s %s %s %s ] [ %s %s %s %s ] 0 %s %s" % (pts, tex, *(fmt(c) for c in u), fmt(round(ou, 3)),
                                                                     *(fmt(c) for c in v), fmt(round(ov, 3)), fmt(round(su, 5)), fmt(round(sv, 5))))
        out.append("}")
        return "\n".join(out)


def tex_spec(t, scale=1):
    """a face's look: "TEX", (tex, scale), (tex, scale, (uoff, voff)); scale may be (su, sv)"""
    if isinstance(t, tuple):
        return t[0], (t[1] if len(t) > 1 else scale), (t[2] if len(t) > 2 else None)
    return t, scale, None


def box6(x0, y0, z0, x1, y1, z1, tex, scale=1, kind="prop", group=""):
    """an axis-aligned box; tex maps each outward normal in FACES to a texture (see tex_spec)"""
    assert x1 > x0 and y1 > y0 and z1 > z0, (x0, y0, z0, x1, y1, z1)
    faces = []
    for n in FACES:
        a, b = TANG[n]
        p1 = (x1 if n[0] > 0 else x0, y1 if n[1] > 0 else y0, z1 if n[2] > 0 else z0)
        p0 = tuple(p1[i] + 64 * a[i] for i in range(3))
        p2 = tuple(p1[i] + 64 * b[i] for i in range(3))
        t, s, off = tex_spec(tex[n], scale)
        faces.append([p0, p1, p2, t, n, s, off])
    return Brush(faces, (x0, y0, z0, x1, y1, z1), kind, group)


def face_rect(bb, n):
    """a box face's extent along its texture axes: (u0, u1, v0, v1) in texture-axis coordinates (P . axis)"""
    x0, y0, z0, x1, y1, z1 = bb
    u, v = tex_axes(n)
    cs = [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]
    us = [dot(c, u) for c in cs]
    vs = [dot(c, v) for c in cs]
    return min(us), max(us), min(vs), max(vs)


def fit(tex, bb, n, tiles=(1, 1), size=None):
    """the texture stretched to fill exactly this box face (tiles across u, v): signs, screens, panels"""
    w, h = size or TEXSIZE.get(tex.upper(), (64, 64))
    u0, u1, v0, v1 = face_rect(bb, n)
    su, sv = (u1 - u0) / (w * tiles[0]), (v1 - v0) / (h * tiles[1])
    return (tex, (su, sv), (-u0 / su, -v0 / sv))


def at(tex, bb, n, scale=1):
    """the texture at its own size, starting at this box face's corner (top left)"""
    u0, u1, v0, v1 = face_rect(bb, n)
    return (tex, scale, (-u0 / scale, -v0 / scale))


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
    room = v.b
    u_ax, v_ax = tex_axes(n)
    u0 = min(dot(c, u_ax) for c in ((room[0], room[1], 0), (room[3], room[4], 0)))
    if n == (0, 0, 1) or n == (0, 0, -1):
        v0 = min(dot(c, v_ax) for c in ((room[0], room[1], 0), (room[3], room[4], 0)))
        return (floor if n[2] > 0 else ceil, scale, (round(-u0 / scale, 3), round(-v0 / scale, 3)))
    if v.sky and SIDE_OF[n] in v.sky and zs[k] >= v.sky_z:
        return ("SKY", scale)
    tex, top = wall_band(v.style, zs[k], room[5])
    return (tex, scale, (round(-u0 / scale, 3), round(top / scale, 3)))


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
CONC, STEP_TOP, RAIL, METAL = "C1A4TNNL1", "C1A1_FLR1", "LAB1_GDPNL5", "METAL_BORD01"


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
    P(slab(0, 40, lo - 8, hi + 8, z_floor, z_floor + 40, ("C2A3_GAR3", 0.625), top="GENERIC015V", hidden=(back, (0, 0, -1))))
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
    """a railing: solid (40 high, as before); horizontal bars on the sides, a flat metal cap"""
    bb = (x0, y0, z, x1, y1, z + h)
    t = {n: at(tex, bb, n) for n in FACES}
    t[(0, 0, 1)] = "METAL_BORD01"
    t[(0, 0, -1)] = "NULL"
    D(box6(*bb, t))


# ---------------------------------------------------------------------------------------
# pass 2 helpers: decoration, convex shapes, wall decals and screens, tanks, models
deco = Ent("func_detail", zhlt_detaillevel=1, zhlt_noclip=1)   # decoration: drawn, solid to bullets, not to movement
ents.append(deco)


def DC(b):
    """decoration: signs, screens, pipes and ducts overhead, trim (not in the clip hulls)"""
    b.group = b.group or GROUP[0]
    b.noclip = True
    b.kind = "deco"
    deco.brushes.append(b)
    DETAIL.append((b, deco))
    return b


def convex(quads, tex, bounds, kind="prop"):
    """a convex brush from its faces (each a list of 3+ corner points); tex: one texture spec or a function of the
    face's outward normal"""
    c = tuple(sum(p[i] for q in quads for p in q) / sum(len(q) for q in quads) for i in range(3))
    faces = []
    for q in quads:
        p0, p1, p2 = q[0], q[1], q[2]
        n = cross(sub(p0, p1), sub(p2, p1))
        if dot(n, sub(p1, c)) < 0:
            p0, p2 = p2, p0
            n = (-n[0], -n[1], -n[2])
        ln = math.sqrt(dot(n, n))
        n = tuple(round(v / ln, 6) for v in n)
        n = tuple(int(v) if abs(v) in (0.0, 1.0) else v for v in n)
        t, s, off = tex_spec(tex(n) if callable(tex) else tex)
        faces.append([p0, p1, p2, t, n, s, off])
    b = Brush(faces, bounds, kind)
    b.is_box = False
    return b


def octagon(r):
    if r <= 6:          # a thin pipe: a square (four faces, not eight)
        return [(r, -r), (r, r), (-r, r), (-r, -r)]
    k = round(r * 0.41421)
    return [(r, -k), (r, k), (k, r), (-k, r), (-r, k), (-r, -k), (-k, -r), (k, -r)]


def prism(cx, cy, cz, r, length, side, cap=None, axis="z", cap2=None, kind="prop"):
    """an octagonal prism (tanks, pipes, posts) of radius r: axis z from cz up, axis x / y from (cx|cy) along +x / +y
    with (cx, cy, cz) the start of its centre line"""
    cap = cap or side
    cap2 = cap2 or cap
    ring = octagon(r)

    def P3(a, b, t):
        if axis == "z":
            return (cx + a, cy + b, cz + t)
        if axis == "x":
            return (cx + t, cy + a, cz + b)
        return (cx + a, cy + t, cz + b)
    lo = [P3(a, b, 0) for a, b in ring]
    hi = [P3(a, b, length) for a, b in ring]
    m = len(ring)
    quads = [[lo[i], lo[(i + 1) % m], hi[(i + 1) % m], hi[i]] for i in range(m)] + [hi[:], lo[:]]
    axv = {"z": (0, 0, 1), "x": (1, 0, 0), "y": (0, 1, 0)}[axis]

    def tex(n):
        d = dot(n, axv)
        return cap if d > 0.9 else cap2 if d < -0.9 else side
    pts = lo + hi
    bb = tuple(min(p[i] for p in pts) for i in range(3)) + tuple(max(p[i] for p in pts) for i in range(3))
    return convex(quads, tex, bb, kind)


DECALS, SUPPORT = [], []      # wall decals (checked: a wall behind them), things standing on desks (checked: something under)


def decal(tex, wall, at_xy, z0, w, h, n, depth=1, tiles=(1, 1), natural=False, solid=False):
    """a sign / panel / screen flat on a wall: the wall's face at x or y = wall, facing n (the room side), centred at
    at_xy along the wall, from z0 up, w wide and h high; the texture fills it (or at its own size if natural)"""
    a0, a1 = at_xy - w / 2, at_xy + w / 2
    if n[0]:
        x0, x1 = (wall, wall + depth) if n[0] > 0 else (wall - depth, wall)
        bb = (x0, a0, z0, x1, a1, z0 + h)
    else:
        y0, y1 = (wall, wall + depth) if n[1] > 0 else (wall - depth, wall)
        bb = (a0, y0, z0, a1, y1, z0 + h)
    face = at(tex, bb, n) if natural else fit(tex, bb, n, tiles)
    DECALS.append((bb, n, tex))
    t = {k: "NULL" for k in FACES}
    t[n] = face
    b = box6(*bb, t)
    return D(b) if solid else DC(b)


def screen(tex, x, y, z, n, w=24, h=18, depth=5, base=False):
    """a monitor standing on a desk at (x, y, z): its screen faces n; a stand under it if base"""
    if n[0]:
        bb = (x - depth / 2, y - w / 2, z + (4 if base else 0), x + depth / 2, y + w / 2, z + (4 if base else 0) + h)
    else:
        bb = (x - w / 2, y - depth / 2, z + (4 if base else 0), x + w / 2, y + depth / 2, z + (4 if base else 0) + h)
    t = {k: "FIFTIES_MON1B" if k == (-n[0], -n[1], -n[2]) else "METAL_BORD01" for k in FACES}
    t[n] = fit(tex, bb, n)
    t[(0, 0, -1)] = "NULL" if not base else "METAL_BORD01"
    DC(box6(*bb, t))
    SUPPORT.append(("screen", x, y, z))
    if base:
        DC(box(x - 4, y - 4, z, x + 4, y + 4, z + 4, "METAL_BORD01", hidden=((0, 0, -1),)))


def keyboard(x, y, z, n, w=32):
    """a flat keyboard on a desk in front of a screen facing n"""
    if n[0]:
        bb = (x - 6, y - w / 2, z, x + 6, y + w / 2, z + 1)
    else:
        bb = (x - w / 2, y - 6, z, x + w / 2, y + 6, z + 1)
    t = {k: "NULL" for k in FACES}
    t[(0, 0, 1)] = fit("FIFTIES_KEY", bb, (0, 0, 1))
    SUPPORT.append(("keyboard", x, y, z))
    DC(box6(*bb, t))


def stripes(x0, y0, x1, y1, z=0, tex="STRIPES1"):
    """hazard stripes on the floor (a 1-high decal)"""
    bb = (x0, y0, z, x1, y1, z + 1)
    t = {k: "NULL" for k in FACES}
    t[(0, 0, 1)] = (tex, 0.5)
    DC(box6(*bb, t))


def frame(wall, a0, a1, z0, z1, n, jamb="C2A3_GAR1", head="C2A3_GAR2", w=16, depth=2):
    """a hazard-striped frame round an opening in a wall (the wall's face at x|y = wall, facing n)"""
    for c in (a0 - w / 2, a1 + w / 2):
        decal(jamb, wall, c, z0, w, z1 - z0, n, depth)
    decal(head, wall, (a0 + a1) / 2, z1, a1 - a0 + 2 * w, 16, n, depth)


TANKS = []
LIGHTS = []


def shrink(bb, e=0.5):
    return (bb[0] + e, bb[1] + e, bb[2] + e, bb[3] - e, bb[4] - e, bb[5] - e)


def overlap(a, b):
    return a[0] < b[3] and b[0] < a[3] and a[1] < b[4] and b[1] < a[4] and a[2] < b[5] and b[2] < a[5]


def light(x, y, z, col, style=0):
    keys = {"_light": col}
    if style:
        keys["style"] = style
    LIGHTS.append((x, y, z))
    return point("light", x, y, z, **keys)



def tank(cx, cy, z, specimen=None, broken=False, r=30, h=112, liquid="!TOXICGRN", top=None, pipe=True, open_dir=(1, 0)):
    """a specimen tank: a metal base, a glass cylinder (func_wall, see-through, solid), coloured liquid inside, a cap
    and a feed pipe up to the ceiling (top); a specimen model floating in it. Broken: the glass is gone but a stub,
    no liquid, shards on the floor"""
    prev = GROUP[0]
    group("tank:%d,%d" % (cx, cy))
    rb = r + 6
    D(prism(cx, cy, z, rb, 16, "C2A4_VAT1BRD", cap=fit("TRRM_VATA", (cx - rb, cy - rb, z, cx + rb, cy + rb, z + 16), (0, 0, 1))))
    if broken:
        brush_ent("func_wall", [prism(cx, cy, z + 16, r, 20, "GLASSGREEN")], rendermode=2, renderamt=90)
        D(prism(cx, cy, z + h, rb, 16, "C2A4_VAT1BRD", cap="METAL_BORD01"))
    else:
        brush_ent("func_wall", [prism(cx, cy, z + 16, r, h - 16, "GLASSGREEN")], rendermode=2, renderamt=70)
        brush_ent("func_illusionary", [prism(cx, cy, z + 18, r - 4, h - 34, liquid)], rendermode=2, renderamt=140)
        D(prism(cx, cy, z + h, rb, 16, "C2A4_VAT1BRD", cap="METAL_BORD01"))
    if pipe and top and top > z + h + 16:
        DC(prism(cx, cy, z + h + 16, 6, top - (z + h + 16), "METAL_BORD01"))
    TANKS.append((cx, cy, z, r, h, broken))
    if specimen and not broken:
        mdl, seq, fps, dz = specimen
        model(mdl, cx, cy, z + dz, yaw=(cx * 7 + cy * 3) % 360, seq=seq, fps=fps, rest="tank")
    if broken and open_dir:
        ox, oy = open_dir
        d = r + 50
        model("models/glassgibs.mdl", cx + ox * d + oy * 0, cy + oy * d - ox * 22, z + 3, yaw=40 if ox else 130, body=(cx // 32) % 8)
        model("models/glassgibs.mdl", cx + ox * (d + 30) + oy * 26, cy + oy * (d + 30) + ox * 26, z + 3, yaw=200, body=(cy // 32 + 3) % 8)
    group(prev)


# models: every one is in Steam's shared GoldSrc base (valve/models: halflife's own) or in cstrike/models, which
# both CS 1.6 and Condition Zero (fallback_dir cstrike) load. Shown as env_sprite (not solid); the big ones get a
# NULL brush round their body so players and bullets meet something (from 1 over the floor: the floor under it keeps
# its face, which the model's lighting samples). Bounds per sequence, read from the .mdl files.
MODEL_BB = {
    ("models/scientist.mdl", 37): ((-34, -15, -2), (37, 26, 16)),
    ("models/scientist.mdl", 38): ((-34, -25, -1), (37, 18, 10)),
    ("models/scientist.mdl", 39): ((-10, -13, -4), (36, 15, 32)),
    ("models/scientist.mdl", 40): ((-20, -25, -4), (30, 19, 28)),
    ("models/scientist.mdl", 41): ((-41, -28, -1), (14, 22, 46)),
    ("models/barnacle.mdl", 2): ((-19, -24, -114), (19, 23, 15)),
    ("models/headcrab.mdl", 0): ((-11, -10, 0), (15, 9, 15)),
    ("models/floater.mdl", 0): ((-19, -9, 1), (22, 9, 50)),
    ("models/leech.mdl", 3): ((-7, -3, -1), (7, 3, 6)),
    ("models/crystal.mdl", 0): ((-27, -27, 0), (26, 27, 94)),
    ("models/sat_globe.mdl", 0): ((-73, -72, -45), (63, 72, 65)),
    ("models/filecabinet.mdl", 0): ((-15, -12, 0), (14, 10, 62)),
    ("models/forklift.mdl", 0): ((-44, -30, 0), (143, 30, 113)),
    ("models/loader.mdl", 0): ((-109, -109, 0), (221, 109, 167)),
    ("models/w_isotopebox.mdl", 0): ((-15, -19, 0), (17, 19, 26)),
    ("models/can.mdl", 0): ((-6, -4, 0), (7, 3, 7)),
    ("models/glassgibs.mdl", 0): ((-23, -37, -3), (23, 37, 8)),
    ("models/computergibs.mdl", 0): ((-25, -28, -1), (27, 19, 10)),
    ("models/ceilinggibs.mdl", 0): ((-7, -6, 0), (7, 6, 1)),
    ("models/office_gibs.mdl", 0): ((-20, -27, -1), (19, 18, 3)),
    ("models/metalplategibs.mdl", 0): ((-14, -18, -4), (16, 17, 12)),
    ("models/pallet_with_bags.mdl", 0): ((-27, -28, -22), (22, 27, 29)),
    ("sprites/glow01.spr", 0): ((-4, -4, -4), (4, 4, 4)),
}
MODELS = []


def model_bounds(mdl, seq, x, y, z, yaw):
    (a0, b0, c0), (a1, b1, c1) = MODEL_BB[(mdl, seq)]
    co, si = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    xs_ = [x + a * co - b * si for a in (a0, a1) for b in (b0, b1)]
    ys_ = [y + a * si + b * co for a in (a0, a1) for b in (b0, b1)]
    return (min(xs_), min(ys_), z + c0, max(xs_), max(ys_), z + c1)


def model(mdl, x, y, z, yaw=0, seq=0, body=0, skin=0, fps=0, rest="floor", collide=False, **keys):
    """a stock model as a prop (env_sprite). rest: floor (most of its footprint on something), ceiling (hangs from
    one), tank (floats in a specimen tank's liquid), wall (a glow on a lamp). collide: a NULL brush round its body"""
    k = dict(model=mdl, angles="0 %d 0" % yaw, rendermode=0, renderamt=255, scale=1, spawnflags=1)
    if seq:
        k["sequence"] = seq
    if body:
        k["body"] = body
    if skin:
        k["skin"] = skin
    k["framerate"] = fps
    k.update(keys)
    e = point("env_sprite", x, y, z, **k)
    bb = model_bounds(mdl, seq, x, y, z, yaw)
    own = None
    if isinstance(collide, tuple):           # a core box in the model's own frame (yaw 0): (x0, y0, x1, y1, height)
        cx0, cy0, cx1, cy1, ch = collide
        own = D(box(x + cx0, y + cy0, bb[2] + 1, x + cx1, y + cy1, bb[2] + ch, "NULL"), "collide")
    elif collide:
        own = D(box(bb[0] + 3, bb[1] + 3, bb[2] + 1, bb[3] - 3, bb[4] - 3, bb[5] - 4, "NULL"), "collide")
    MODELS.append(dict(e=e, mdl=mdl, seq=seq, bb=bb, rest=rest, own=own, group=GROUP[0], at=(x, y, z)))
    return e


def glow(x, y, z, colour="255 40 30", amt=150, scale=0.35):
    """a glow sprite on a lamp (env_sprite, glow mode)"""
    model("sprites/glow01.spr", x, y, z, rest="wall", rendermode=3, renderamt=amt, rendercolor=colour, scale=scale, fps=10)


def hanging_panel(x0, y0, zc, w=48, l=64, drop=40, along="x", tex="FIFTIES_CEIL01"):
    """a ceiling tile hanging down from one edge (hinged at x0|y0 on the ceiling at zc, its free end drop lower), and
    the hole it left (a broken-tile patch flush under the ceiling)"""
    prev = GROUP[0]
    group("panel:%d,%d" % (x0, y0))
    run = math.sqrt(max(l * l - drop * drop, 1))
    if along == "x":
        hx, fx = x0, x0 + run
        top = [(hx, y0, zc), (hx, y0 + w, zc), (fx, y0 + w, zc - drop), (fx, y0, zc - drop)]
        bot = [(p[0], p[1], p[2] - 2) for p in top]
        bb = (x0, y0, zc - drop - 2, x0 + run, y0 + w, zc)
        hole = (x0, y0, zc - 1, x0 + l, y0 + w, zc)
    else:
        hy, fy = y0, y0 + run
        top = [(x0, hy, zc), (x0 + w, hy, zc), (x0 + w, fy, zc - drop), (x0, fy, zc - drop)]
        bot = [(p[0], p[1], p[2] - 2) for p in top]
        bb = (x0, y0, zc - drop - 2, x0 + w, y0 + run, zc)
        hole = (x0, y0, zc - 1, x0 + w, y0 + l, zc)
    quads = [top, bot] + [[top[i], top[(i + 1) % 4], bot[(i + 1) % 4], bot[i]] for i in range(4)]
    t = {k: "NULL" for k in FACES}
    t[(0, 0, -1)] = fit("FIFTIES_CEIL01C", hole, (0, 0, -1))
    DC(box6(*hole, t))
    DC(convex(quads, lambda n: tex if abs(n[2]) > 0.5 else "METAL_BORD01", bb))
    group(prev)


# --- the atrium: stairs up to the gallery (SW and NE), the defenders' ladder (east), pillars, railing
stairs(-512, -352, -384, -64, 0, UP, "s", name="atrium SW")
stairs(384, 96, 512, 384, 0, UP, "n", name="atrium NE")
group("atrium")
N_, S_, E_, W_, UPN, DNN = (0, 1, 0), (0, -1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)


def pillar(px, py, z0=0, z1=SLAB, w=32):
    """a lobby pillar: a 160-high panel with a trim band over it (the walls' bands)"""
    lo = (px, py, z0, px + w, py + w, z0 + 160)
    D(box6(*lo, {n: (at("C2A4_TRIM2", lo, n) if n[2] == 0 else "NULL") for n in FACES}))
    if z1 > z0 + 160:
        hi = (px, py, z0 + 160, px + w, py + w, z1)
        D(box6(*hi, {n: (at("C1A1_TRIM1", hi, n) if n[2] == 0 else "NULL") for n in FACES}))


def crate(x0, y0, x1, y1, h, z=0, tex=None):
    """a stack of Black-Mesa-style crates: each face a whole crate side (96x64 sides where the face is 3:2, square
    ones otherwise, as many as fit without stretching)"""
    bb = (x0, y0, z, x1, y1, z + h)
    t = {}
    for n in FACES:
        u0, u1, v0, v1 = face_rect(bb, n)
        w, hh = u1 - u0, v1 - v0
        if tex:
            t[n] = fit(tex, bb, n)
        elif abs(w / hh - 1.5) < 0.2:
            t[n] = fit("XCRATE5A", bb, n)
        elif abs(hh / w - 1.5) < 0.2:
            t[n] = fit("XCRATE7B", bb, n)
        else:
            t[n] = fit("XCRATE5B", bb, n, tiles=(max(1, round(w / hh)), max(1, round(hh / w))))
    t[DNN] = "NULL"
    return P(box6(*bb, t))


for px, py in [(-544, -384), (512, -384), (-544, 384), (512, 384), (-544, -16), (-16, -384), (-16, 384)]:
    pillar(px, py)
pillar(512, 0, w=32)                       # the ladder's pillar (512..544, 0..32) and its extension north to 64
D(box6(512, 32, 0, 544, 64, 160, {n: (at("C2A4_TRIM2", (512, 32, 0, 544, 64, 160), n) if n[2] == 0 else "NULL") for n in FACES}))
D(box6(512, 32, 160, 544, 64, SLAB, {n: (at("C1A1_TRIM1", (512, 32, 160, 544, 64, SLAB), n) if n[2] == 0 else "NULL") for n in FACES}))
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
# the lobby's centrepiece: the orbital-survey globe hangs on a cable from the middle beam, slowly turning (a stock
# model, not solid: it's over everyone's heads, out of the fliers' spawn spread)
group("globe")
DC(box(-1, -121, 366, 1, -119, SKYL - 16, "METAL_BORD01", hidden=((0, 0, 1), (0, 0, -1))))
model("models/sat_globe.mdl", 0, -120, 300, yaw=30, fps=0.4, rest="hang")
# the seating ring in the middle of the atrium floor: low benches round open floor (Last Stand's fall-back spot is
# lst_base's origin, 0 16 0); slatted seats on steel
group("seating")
for bx0, by0, bx1, by1 in [(-48, -112, 48, -96), (-48, 128, 48, 144), (-136, -32, -120, 64), (120, -32, 136, 64)]:
    P(box(bx0, by0, 0, bx1, by1, 24, "METAL_BORD01", top="LAB1_FLOOR6", hidden=(DNN,)))
# reception desk (by the lobby door): screens and a keyboard on it; planters on the atrium's corners
group("atrium props")
P(box(256, -224, 0, 384, -192, 44, "C2A4_W1A", top="FIFTIES_TBL1", hidden=(DNN,)))
P(box(352, -192, 0, 384, -96, 44, "C2A4_W1A", top="FIFTIES_TBL1", hidden=(DNN,)))
screen("LAB1_CMPM5", 300, -212, 44, S_, w=28, h=20)
screen("+0~LAB_CRT2", 372, -150, 44, W_, w=24, h=18)
keyboard(300, -202, 44, S_)
for px, py in [(-448, 96), (416, -336), (-160, 288)]:
    P(box(px, py, 0, px + 64, py + 64, 40, "C2A4_W1A", top="OUT_GRVL2", hidden=(DNN,)))
# equipment cases dragged in as cover
for px, py in [(-288, -96), (192, 64)]:
    crate(px, py, px + 48, py + 48, 48)
# the lift (out of order): doors on both floors at the same place on the south wall, a call panel, a warning
group("lift")
for zf in (0, UP):
    decal("ELEV1", -544, -280, zf, 112, 126, N_)
    decal("ELEV1_TRIM", -544, -340, zf, 8, 140, N_)
    decal("ELEV1_TRIM", -544, -220, zf, 8, 140, N_)
    decal("LAB1_ELEV", -544, -280, zf + 128, 40, 24, N_)
    decal("+0ELEV_UP", -544, -204, zf + 44, 12, 24, N_)
decal("C2A2A_SIGN4", -544, -404, UP + 52, 48, 32, N_)
# wayfinding and warnings on the arcade walls
group("atrium signs")
decal("C1A3_SIGN2", 576, 0, 128, 80, 40, S_)                       # over the armory door: secure storage
decal("C1A3_SIGN1", -544, 560, 56, 32, 32, N_)                     # in case of fire (south wall, east end)
decal("C1A3_SIGN1", 576, 680, 56, 32, 32, S_)
# the overrun: hanging ceiling tiles, pieces on the floor, a body by the cargo door
group("atrium overrun")
hanging_panel(-688, 424, SLAB, along="y", drop=36)
hanging_panel(560, -528, SLAB, along="x", drop=44)
hanging_panel(-656, -192, UCEIL, along="y", drop=40)
model("models/ceilinggibs.mdl", -664, 470, 0, yaw=20, body=1)
model("models/ceilinggibs.mdl", 600, -500, 0, yaw=75, body=2)
model("models/ceilinggibs.mdl", -632, -150, UP, yaw=140, body=3)
model("models/scientist.mdl", -640, -300, 0, yaw=200, seq=37, body=2)

# --- the armory: the counter wall to wall (CLIP over it: you buy across it), lockers, the buy zone
group("armory")
P(box(-384, 800, 0, 384, 816, 40, METAL, top="CSTRIKE_FE2SQRS", hidden=(DNN,)))
D(box(-384, 800, 40, 384, 816, SLAB, "CLIP"), "clip")
lk = (-352, 904, 0, 352, 928, 128)
P(box6(*lk, {n: (at("C1A1_LOCKER", lk, n) if n == S_ else "METAL_BORD01" if n[2] == 0 else "NULL") for n in FACES}))
crate(-368, 640, -320, 688, 48)
ub = (288, 640, 0, 368, 688, 40)
P(box6(*ub, {n: (fit("LAB1_COMP3", ub, n) if n[2] == 0 else METAL if n[2] > 0 else "NULL") for n in FACES}))   # the upgrade bench
screen("+0~LAB_CRT5", 328, 676, 40, S_, w=24, h=18)
for bx in (-80, 64):
    D(box(bx, 572, 0, bx + 16, 576, 112, "+0~LAB1_CAU", hidden=((0, 1, 0),)))
D(box(-64, 572, 116, 64, 576, 124, "~LIGHT5A", hidden=((0, 1, 0),)))
decal("C1A3SECDR02", -384, 872, 0, 64, 96, E_)                     # the strongroom door behind the counter
decal("C1A3VENTDR01", 384, 870, 40, 48, 60, W_)
brush_ent("func_buyzone", [box(-384, 608, 0, 384, 928, SLAB, "AAATRIGGER", kind="trigger")], team=2)
point("info_target", 0, 864, 16, targetname="lst_shop")          # behind the counter
frame(608, -64, 64, 0, 112, N_)                                   # the armory door, inside

# --- the control room (the last stand): consoles on the back wall with screens over them, a table, the window wall
group("control")
for i, cx in enumerate((-352, -160, 32, 224)):
    lo = (cx, 880, UP, cx + 128, 928, UP + 24)
    P(box6(*lo, {n: (at("DRKMTLT_WALL07", lo, n) if n[2] == 0 else "NULL") for n in FACES}))
    hi = (cx, 880, UP + 24, cx + 128, 928, UP + 40)
    D(box6(*hi, {n: (at("C1A4_PAN2A", hi, n, 0.5) if n == S_ else "DRKMTLT_CEIL01" if n == UPN else "METAL_BORD01" if n[2] == 0 else "NULL")
                 for n in FACES}), "prop")
    screen(["+0~LAB_CRT2", "~LAB_CRT3", "+0~LAB_CRT5", "~LAB_CRT4"][i], cx + 40, 912, UP + 40, S_)
    screen(["~LAB_CRT9A", "+0~LAB_CRT7", "~LAB_CRT9B", "+0~LAB_CRT8"][i], cx + 88, 912, UP + 40, S_)
    decal(["LAB1_RADSCRN2", "LAB1_MAP1", "LAB1_RADSCRN2", "~LAB_CRT11A"][i], 928, cx + 64, UP + 64, [110, 88, 110, 110][i],
          88, S_)
P(box(-64, 784, UP, 64, 832, UP + 36, "METAL_BORD01", top="FIFTIES_TBL1", hidden=(DNN,)))
screen("LAB1_CMPM6", -20, 808, UP + 36, S_, w=24, h=18)
model("models/scientist.mdl", 0, 690, UP, yaw=110, seq=38, body=1)

# --- the server room: racks with aisles (cover), cable trays over them, the cooling bank, its balcony door
group("server")
for i, ry in enumerate((352, 512, 672, 832)):
    rk = (800, ry, UP, 1024, ry + 32, UP + 96)
    face = "LAB1_COMP10D" if i % 2 == 0 else "FIFTIES_CMP4A"
    P(box6(*rk, {n: (at(face, rk, n, 0.75) if n[1] != 0 else "DRKMTLT_BORD10" if n[0] != 0 else "DRKMTLT_CEIL01" if n[2] > 0 else "NULL")
                 for n in FACES}))
    tray = (816, ry + 8, UCEIL - 30, 1008, ry + 24, UCEIL - 24)
    DC(box6(*tray, {n: ("GENERIC008" if n[2] == 0 else "GENERIC007" if n[2] < 0 else "NULL") for n in FACES}))
    for tx in (840, 976):
        DC(box(tx, ry + 15, UCEIL - 24, tx + 2, ry + 17, UCEIL, "METAL_BORD01", hidden=((0, 0, 1), (0, 0, -1))))
cool = (800, 960, UP, 1056, 992, UP + 112)
P(box6(*cool, {n: (at("DRKMTLT_WALL08", cool, n) if n == S_ else "DRKMTLT_BORD10" if n[2] == 0 else "DRKMTLT_CEIL01" if n[2] > 0 else "NULL")
               for n in FACES}))
decal("LAB1_SKR6", 736, 640, UP + 64, 60, 48, E_)
frame(1120, 832, 960, UP, UP + GATE_H, W_)                         # G5, inside
model("models/computergibs.mdl", 760, 600, UP, yaw=10, body=3)
model("models/computergibs.mdl", 1060, 450, UP, yaw=120, body=7)

# --- offices (upper W) and the archive: desks with screens, filing cabinets, shelves; a body at a desk
group("offices")
DESKS = [(-1056, -160), (-880, -160), (-1056, 96), (-880, 96), (-1056, 640), (-880, 800)]
for ox, oy in DESKS:
    P(box(ox, oy, UP, ox + 96, oy + 48, UP + 36, "FIFTIES_DSK1", top="FIFTIES_DSK1", hidden=(DNN,)))
    screen("+0~LAB_CRT2" if ox < -1000 else "~LAB_CRT6", ox + 30, oy + 36, UP + 36, S_)
    keyboard(ox + 30, oy + 20, UP + 36, S_, w=28)
model("models/scientist.mdl", -846, 70, UP, yaw=270, seq=39, body=3)        # slumped against the desk's south side
for i, fy in enumerate((-200, -168, -136, -104)):
    model("models/filecabinet.mdl", -752, fy, UP, yaw=180, collide=False)
D(box(-764, -214, UP + 1, -738, -90, UP + 58, "NULL"), "collide")
model("models/office_gibs.mdl", -960, 20, UP, yaw=30, body=5)
model("models/office_gibs.mdl", -1000, 300, UP, yaw=160, body=9)
hanging_panel(-1080, 150, UCEIL, along="x", drop=38)
model("models/ceilinggibs.mdl", -1050, 180, UP, yaw=10, body=0)
group("archive")
sh = (-1120, 520, UP, -1100, 960, UP + 112)
P(box6(*sh, {n: (at("PFAB_BKS1A", sh, n) if n == E_ else "FIFTIES_DSK1" if n[2] >= 0 else "NULL") for n in FACES}))
for i, fx in enumerate((-1060, -1028, -996, -964, -932, -900)):
    model("models/filecabinet.mdl", fx, 978, UP, yaw=270)
D(box(-1076, 965, UP + 1, -884, 991, UP + 58, "NULL"), "collide")
model("models/office_gibs.mdl", -980, 700, UP, yaw=75, body=2)

# --- labs: lab benches (perk stations stand at them) with screens and sample cases; computer banks, lockers, tanks
group("labs")
LAB_BENCHES = [(-1056, -704, -944, -656), (-560, -864, -432, -816), (-1056, 736, -944, 784), (840, -416, 1016, -368),
               (-640, -224, -592, -96)]


def bench(x0, y0, x1, y1, z, h=44, face="LAB1_COMP3"):
    bb = (x0, y0, z, x1, y1, z + h)
    sc = h / TEXSIZE.get(face.upper(), (64, 32))[1]
    return P(box6(*bb, {n: (at(face, bb, n, sc) if n[2] == 0 else METAL if n[2] > 0 else "NULL") for n in FACES}))


for bx0, by0, bx1, by1 in LAB_BENCHES[:4]:
    bench(bx0, by0, bx1, by1, 0 if bx0 < 700 else UP)
bench(-688, -224, -640, -96, UP)       # gallery west bench
bench(-224, -528, -96, -480, UP)       # gallery south bench
bench(640, 448, 688, 560, 0)           # arcade NE bench
# their dressing (on top: screens, sample cases; a body on the specimen lab's bench and the upper lab's)
screen("~LAB_CRT10A", -1030, -666, 44, S_)
model("models/w_isotopebox.mdl", -970, -680, 44, yaw=90)
screen("~LAB_CRT10B", -520, -826, 44, S_)
model("models/w_isotopebox.mdl", -460, -840, 44, yaw=0)
model("models/scientist.mdl", -1000, 760, 44, yaw=0, seq=40, body=1)
screen("~LAB_CRT10C", 870, -378, UP + 44, S_)
model("models/scientist.mdl", 960, -392, UP + 44, yaw=180, seq=40, body=0)
screen("~LAB_CRT10D", -664, -112, UP + 44, W_)
screen("+0~LAB_CRT5", -132, -490, UP + 44, S_)
screen("~LAB_CRT9C", 664, 540, 44, W_)
# lab A: a computer bank on the west wall, a second bench on the south wall, lockers, a tank in the corner
cb = (-1120, -900, 0, -1088, -740, 96)
P(box6(*cb, {n: (at("+0~LAB1_CMP2", cb, n, 0.75) if n == E_ else "METAL_BORD01" if n[2] == 0 else "DRKMTLT_CEIL01" if n[2] > 0 else "NULL")
             for n in FACES}))
bench(-1056, -992, -880, -952, 0, face="LAB1_COMP8")
screen("~LAB_CRT10D", -1010, -968, 44, N_)
keyboard(-1010, -958, 44, N_)
model("models/w_isotopebox.mdl", -920, -972, 44, yaw=0)
lka = (-1120, -320, 0, -1056, -288, 128)
P(box6(*lka, {n: (at("C1A1_LOCKER", lka, n) if n == S_ else "METAL_BORD01" if n[2] == 0 else "NULL") for n in FACES}))
tank(-772, -956, 0, specimen=("models/headcrab.mdl", 0, 0.3, 46), top=SLAB)
hanging_panel(-1090, -560, SLAB, along="y", drop=40)
model("models/ceilinggibs.mdl", -1066, -520, 0, yaw=60, body=2)
# lab B: a computer bank on the south wall, lockers on the east wall, a tank, a body against the west wall
cbb = (-400, -992, 0, -208, -960, 96)
P(box6(*cbb, {n: (at("FIFTIES_CMP4A", cbb, n, 0.75) if n == N_ else "METAL_BORD01" if n[2] == 0 else "DRKMTLT_CEIL01" if n[2] > 0 else "NULL")
              for n in FACES}))
lkb = (-192, -720, 0, -160, -592, 128)
P(box6(*lkb, {n: (at("C1A1_LOCKER", lkb, n) if n == W_ else "METAL_BORD01" if n[2] == 0 else "NULL") for n in FACES}))
tank(-664, -956, 0, specimen=("models/leech.mdl", 3, 1, 50), top=SLAB)
model("models/scientist.mdl", -690, -660, 0, yaw=0, seq=39, body=0)
model("models/computergibs.mdl", -300, -900, 0, yaw=200, body=11)

# --- the specimen lab (NW): tanks along the west wall (one burst), the breached test chamber behind observation glass
# at the north end (a crystal sample on its pedestal under the emitter), a computer bank, the bench
group("speclab")
tank(-1072, 420, 0, specimen=("models/floater.mdl", 0, 0, 22), top=SLAB)
tank(-1072, 540, 0, broken=True, top=SLAB)
tank(-1072, 660, 0, specimen=("models/headcrab.mdl", 0, 0.2, 48), top=SLAB)
# the chamber: glass (see-through, solid) wall to wall but for the breach, steel mullions, its sample and emitter
group("set:glass")
# (each pane ends 4 inside the breach's mullion: ending flush with it put the glass's end face on the mullion's own
# face, the two flickering - the editor Checks' z-fighting at -976 / -880 852 88)
for gx0, gx1 in ((-1120, -980), (-876, -736)):
    brush_ent("func_wall", [box(gx0, 848, 0, gx1, 856, SLAB, "GLASSBLUE1")], rendermode=2, renderamt=80)
for mx in (-1048, -984, -880, -808):
    D(box(mx, 846, 0, mx + 8, 858, SLAB, "METAL_BORD01"))
stripes(-976, 832, -880, 872)
model("models/glassgibs.mdl", -930, 860, 3, yaw=90, body=2)
group("set:chamber")
D(prism(-928, 930, 0, 32, 32, "C2A4_VAT1BRD", cap="METAL_BORD01"))
model("models/crystal.mdl", -928, 930, 32, yaw=20, rest="floor")
em = (-952, 906, SLAB - 20, -904, 954, SLAB)
DC(box6(*em, {n: (fit("LAB1_GEAR3", em, n) if n == DNN else "METAL_BORD01" if n[2] == 0 else "NULL") for n in FACES}))
decal("C3A2SIGN06", 992, -1040, 96, 96, 48, S_)
model("models/barnacle.mdl", -1060, 940, SLAB - 2, yaw=0, seq=2, fps=1, rest="ceiling")
light(-928, 930, 150, GREEN + " 90")
group("speclab")
sb = (-768, 560, 0, -736, 752, 96)
P(box6(*sb, {n: (at("LAB1_COMP7", sb, n, 0.75) if n == W_ else "METAL_BORD01" if n[2] == 0 else "DRKMTLT_CEIL01" if n[2] > 0 else "NULL")
             for n in FACES}))
screen("~LAB_CRT10C", -752, 600, 96, W_)
screen("~LAB_CRT10A", -752, 700, 96, W_)
decal("C3A2SIGN04", -736, 448, 132, 72, 24, W_)                     # over the atrium door, inside
model("models/scientist.mdl", -860, 815, 0, yaw=10, seq=38, body=3)

# --- the containment corridor (N): specimen tanks where the vats were (one burst), the blast door's warnings, a
# barnacle on the ceiling, a broken vent
group("containment")
tank(-668, 704, 0, specimen=("models/floater.mdl", 0, 0, 24), top=SLAB)
tank(-668, 832, 0, broken=True, top=SLAB)
frame(992, -624, -496, 0, GATE_H, S_)
decal("C2A2_DR", 992, -446, 24, 56, 56, S_)
decal("DUCT_BREAK", -416, 912, 112, 64, 48, W_)
model("models/barnacle.mdl", -470, 800, SLAB - 2, yaw=90, seq=2, fps=1, rest="ceiling")
for ly in (680, 960):
    decal("FLATBED_TLITE1", -416, ly, 140, 16, 16, W_)
    glow(-421, ly, 148)
model("models/metalplategibs.mdl", -560, 900, 4, yaw=70, body=4)

# --- decontamination (blue): glassed shower stalls on the back wall, the decon arch at the records door, sprinkler
# lines on the ceiling
group("decon")
for dx in (448, 576):
    set_ = "set:shower%d" % dx
    group(set_)
    for sx in (dx, dx + 88):
        P(box(sx, 928, 0, sx + 8, 992, 112, "FREEZER_PAN2", hidden=(DNN,)))
    brush_ent("func_wall", [box(dx + 8, 928, 0, dx + 88, 932, 112, "GLASS_MED")], rendermode=2, renderamt=90)
    DC(box(dx + 44, 984, 96, dx + 52, 992, 104, "METAL_BORD01"))
    DC(box(dx + 40, 976, 92, dx + 56, 992, 96, "LAB1_GEAR3"))
group("decon")
for py0, py1 in ((776, 800), (896, 920)):
    arch = (672, py0, 0, 704, py1, 128)
    P(box6(*arch, {n: (at("LAB1_SLOT7", arch, n) if n[2] == 0 else "METAL_BORD01" if n[2] > 0 else "NULL")
                   for n in FACES}))
D(box(672, 776, 128, 704, 920, 144, "METAL_BORD01", top="METAL_BORD01"))
for sy in (700, 850):
    DC(prism(416, sy, SLAB - 12, 4, 288, "C3A2A_TNK1B", axis="x"))
decal("C3A2SIGN04", 608, 560, 120, 96, 32, N_)                     # on the decon side of the arcade door: hazardous bay

# --- records (NE ground, an office): filing cabinets, desks with screens, a body
group("records")
for fx in range(768, 1100, 32):
    model("models/filecabinet.mdl", fx, 978, 0, yaw=270)
D(box(752, 965, 1, 1096, 991, 58, "NULL"), "collide")
for ox, oy in [(800, 560), (960, 560), (800, 720)]:
    P(box(ox, oy, 0, ox + 96, oy + 48, 32, "FIFTIES_DSK1", top="FIFTIES_DSK1", hidden=(DNN,)))
    screen("~LAB_CRT6", ox + 30, oy + 36, 32, S_)
    keyboard(ox + 30, oy + 20, 32, S_, w=28)
model("models/scientist.mdl", 1010, 530, 0, yaw=270, seq=39, body=2)
model("models/office_gibs.mdl", 900, 850, 0, yaw=30, body=3)
hanging_panel(1000, 820, SLAB, along="x", drop=36)

# --- the service corridor (S): a duct along the ceiling, pipes along the walls, fuse boxes
group("service")
dct = (48, -992, SLAB - 24, 96, -720, SLAB)
DC(box6(*dct, {n: ("DUCT_WALL01" if n[2] == 0 else "DUCT_FLR01" if n[2] < 0 else "NULL") for n in FACES}))
DC(box6(48, -704, SLAB - 24, 96, -576, SLAB, {n: ("DUCT_WALL01" if n[2] == 0 else "DUCT_FLR01" if n[2] < 0 else "NULL") for n in FACES}))
for px_, tx_ in ((-120, "C3A2A_TNK1B"), (-104, "C3A2A_TNK2B")):
    DC(prism(px_, -992, SLAB - 12 - (8 if px_ == -104 else 0), 5, 416, tx_, axis="y"))
decal("+0FUSEBOX", 128, -800, 48, 32, 64, W_)
decal("+0FUSEBOX", 128, -860, 48, 32, 64, W_)
frame(-992, -64, 64, 0, GATE_H, N_)                                # G3, inside

# --- the cafeteria: vending machines, the coffee counter, tables with cans
group("cafe")
for tx, ty in [(256, -896), (480, -896), (256, -704), (480, -704), (832, -800), (976, -560)]:
    P(box(tx, ty, 0, tx + 96, ty + 64, 36, "METAL_BORD01", top="FIFTIES_TBL1", hidden=(DNN,)))
    model("models/can.mdl", tx + 30 + (tx % 3) * 10, ty + 30, 36, yaw=(tx + ty) % 360)
for vx, vt in ((576, "GENERIC107"), (640, "GENERIC106")):
    vb = (vx, -992, 0, vx + 64, -960, 96)
    P(box6(*vb, {n: (at(vt, vb, n) if n == N_ else "GENERIC105A" if n[0] != 0 else "METAL_BORD01" if n[2] > 0 else "NULL") for n in FACES}))
ct = (160, -800, 0, 208, -608, 40)
P(box6(*ct, {n: (at("FIFTIES_DSK5B", ct, n) if n[2] == 0 else "FIFTIES_TBL1" if n[2] > 0 else "NULL") for n in FACES}))
cm = (160, -720, 40, 176, -680, 88)
DC(box6(*cm, {n: (fit("GENERIC102", cm, n) if n == E_ else "METAL_BORD01" if n[2] != -1 else "NULL") for n in FACES}))
model("models/scientist.mdl", 900, -420, 0, yaw=135, seq=37, body=1)

# --- the cargo bay (W): crates, the shelving, pallets, the loading dock's markings and sign
group("cargo")
for cx, cy, w, h in [(-1088, 128, 96, 64), (-1072, 16, 48, 48), (-848, 160, 64, 64)]:
    crate(cx, cy, cx + w, cy + w, h)
crate(-1120, -192, -1088, -96, 128, tex="C1A1_CRATE1")      # the shelving (crates to the top)
model("models/pallet_with_bags.mdl", -1050, -226, 22, yaw=0, collide=True)
stripes(-1120, -64, -1104, 64)
frame(-1120, -64, 64, 0, GATE_H, E_)
decal("C1A3_SIGN6", -1120, 0, 120, 144, 36, E_)
decal("C2A2_DR", -944, 0, 32, 64, 64, W_)                           # the blast baffle, both sides
decal("C2A2_DR", -912, 0, 32, 64, 64, E_)

# --- the lobby (E): benches, the glass front's frame, the baffle's warnings
group("lobby")
P(box(800, 128, 0, 832, 224, 24, "METAL_BORD01", top="LAB1_FLOOR6", hidden=(DNN,)))
P(box(800, -224, 0, 832, -128, 24, "METAL_BORD01", top="LAB1_FLOOR6", hidden=(DNN,)))
frame(1120, -64, 64, 0, GATE_H, W_)
decal("C2A2_DR", 944, 0, 32, 64, 64, E_)
decal("C2A2_DR", 912, 0, 32, 64, 64, W_)

# --- the upper lab (E): tanks on the east wall, a computer bank on the south wall
group("uplab")
tank(1080, -100, UP, specimen=("models/leech.mdl", 3, 1, 56), top=UCEIL)
tank(1080, 60, UP, specimen=("models/floater.mdl", 0, 0, 26), top=UCEIL)
ul = (800, -544, UP, 1056, -512, UP + 96)
P(box6(*ul, {n: (at("+0~LAB1_CMP2", ul, n, 0.75) if n == N_ else "METAL_BORD01" if n[2] == 0 else "DRKMTLT_CEIL01" if n[2] > 0 else "NULL")
             for n in FACES}))
decal("LAB1_RADSCRN2", 736, -300, UP + 48, 100, 80, E_)

# --- maintenance (upper SW, behind G6): a pump set in the corner, pipes up the walls, fuse boxes
group("maint")
pm = (-1120, -320, UP, -1024, -256, UP + 96)
P(box6(*pm, {n: (fit("SILO2_GAD1", pm, n) if n[1] != 0 else at("C1A1_W1", pm, n) if n[0] != 0 else "METAL_BORD01" if n[2] > 0 else "NULL")
             for n in FACES}))
for vx, vy in ((-760, -976), (-760, -272)):
    DC(prism(vx, vy, UP, 6, UCEIL - UP, "C3A2A_TNK2B"))
decal("+0FUSEBOX", -736, -560, UP + 48, 32, 64, W_)
frame(-1120, -896, -768, UP, UP + GATE_H, E_)                      # G6, inside

# --- outside, west: the truck-yard balcony (off the offices) and its ladder; containers, trucks, a forklift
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
crate(-1792, -96, -1728, -32, 64)
P(box(-1440, 416, 0, -1392, 464, 48, "OUT_TNK1", top=METAL))
model("models/forklift.mdl", -1350, -300, 1, yaw=90, collide=True)
group("hangar")
P(box(-1792, 864, 0, -1536, 1056, 144, "OUT_DMP3A", top="OUT_DMPLID"))     # a box van
crate(-1408, 640, -1344, 704, 64)
model("models/loader.mdl", -1700, 700, 1, yaw=0, fps=0.5, collide=(-60, -70, 140, 70, 160))
# the boiler hall (the machine room): the maintenance platform up to G6 and its stairs, a railing on its open edge,
# two boilers with flues to the roof, a catwalk along the west wall overhead
group("boiler")
D(box(-1408, -928, 0, -1152, -736, UP, CONC, top="GENERIC015V", hidden=((1, 0, 0), (0, 1, 0), (0, 0, -1))))
stairs(-1696, -928, -1408, -800, 0, UP, "e", name="boiler")
# the boiler casing fills the strip between the stairs and the north wall: it was a dead end under the platform
# where creatures sent to guard G6 (gm_laststand's idle recall: a spot just outside the gate, on the platform)
# stopped at the nearest floor they could reach and stood (bench sims, 2026-12-11)
P(box(-1696, -800, 0, -1408, -736, SKYL, ("C3A2A_TNK1", 1), top=METAL, hidden=((0, 1, 0), (0, 0, 1))))
group("boiler props")
for bx, by in [(-1920, -1024), (-1920, -880)]:
    P(prism(bx + 48, by + 48, 0, 44, 224, "C3A2A_TNK1", cap=fit("TRRM_VATB", (bx + 4, by + 4, 0, bx + 92, by + 92, 1), (0, 0, 1))))
    DC(prism(bx + 48, by + 48, 224, 10, SKYL - 224, "METAL_BORD01"))
crate(-1536, -1344, -1408, -1280, 64)
group("catwalk")
cw = (-1984, -1408, 304, -1936, -736, 312)
D(box6(*cw, {n: ("GENERIC015V" if n[2] != 0 else "METAL_BORD01") for n in FACES}))
rail(-1944, -1408, -1936, -736, 312)
for cy_ in (-1200, -960):
    DC(box(-1962, cy_, 312, -1958, cy_ + 4, SKYL, "METAL_BORD01", hidden=((0, 0, 1), (0, 0, -1))))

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
crate(1840, 1600, 1904, 1664, 64, z=PAD_Z)
P(box(1536, 512, PAD_Z, 1792, 768, PAD_Z + 2, "LAB1_HELPAD"))
crate(1824, 896, 1888, 960, 64, z=PAD_Z)
# --- north: the cell block (a crate, a burst tank, a barnacle in the corridor); south: the service yard's dumpster,
# the outfall's grate
group("cells")
crate(-768, 1440, -720, 1488, 48)
tank(-144, 1472, 0, broken=True, r=24, h=96, top=192, open_dir=None)
model("models/barnacle.mdl", -960, 1408, 190, yaw=45, seq=2, fps=1, rest="ceiling")
model("models/scientist.mdl", -480, 1150, 0, yaw=60, seq=38, body=0)
# the breached cells: a body, the burst observation glass, a barnacle, the vent the last one left by
model("models/scientist.mdl", -1184, 1660, 0, yaw=30, seq=37, body=3)
model("models/glassgibs.mdl", -928, 1580, 3, yaw=0, body=4)
model("models/barnacle.mdl", -384, 1700, 158, yaw=200, seq=2, fps=1, rest="ceiling")
decal("DUCT_BREAK", 1760, -128, 96, 64, 48, S_)
model("models/metalplategibs.mdl", -120, 1700, 4, yaw=15, body=6)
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
    inside); axis 'y': it spans x lo..hi, outer face y = out. The frame sits at the INNER end of the 32-deep
    opening (16..28 in, 4 short of the inside face), so the barricade's centre is nearer the base's floor than
    the yard's: the bots resolve "the gate" to the nearest nav, and with the frame at the outer end (v1, 4..16
    in) that was the yard - pass 2's c10 sims had defenders climb out by the balcony ladders and stand outside
    G1/G2 for minutes. The boards are 3 inside the frame's faces, the rail 1 under the lintel; faces touching
    jambs, floor, lintel or posts are NULL (no z-fighting)."""
    group("gate:" + ident)
    f0 = out + 16 * inward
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
group("light fixtures")
# each room's fixture: lab light panels, office troffers, white tubes in service spaces
FIXTURE = {"lab": "LITEPANEL1", "lab2": "LITEPANEL1", "contain": "LITEPANEL1", "decon": "LITEPANEL1", "cell": "LITEPANEL1",
           "cellblk": "~LIGHT3F", "atrium": "+0~FIFTS_LGHT01", "gallery": "+0~FIFTS_LGHT01", "office": "+0~FIFTS_LGHT01",
           "cafe": "+0~FIFTS_LGHT01", "lobby": "+0~FIFTS_LGHT01", "armory": "+0~FIFTS_LGHT06", "control": "~LIGHT5A",
           "server": "~LIGHT5A"}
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
            # a flush fixture at its texture's own size: only its face shows (2 thick, the edges NULL: one polygon)
            ft = FIXTURE.get(v.style, "~LIGHT3F")
            fw, fh = TEXSIZE.get(ft.upper(), (64, 16))
            # (nudged off anything already at the ceiling there: a pillar's top, the counter's CLIP)
            for dx, dy in ((0, 0), (0, -40), (0, 40), (-40, 0), (40, 0), (-40, -40), (40, 40), (40, -40), (-40, 40)):
                fb = (lx + dx - fw / 2, ly + dy - fh / 2, z1 - 2, lx + dx + fw / 2, ly + dy + fh / 2, z1)
                if not any(overlap(shrink(fb), b.bounds) for b, e in DETAIL if b.kind != "trigger"):
                    lx, ly = lx + dx, ly + dy
                    break
            ftex = {n: "NULL" for n in FACES}
            ftex[(0, 0, -1)] = at(ft, fb, (0, 0, -1))
            D(box6(*fb, ftex))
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
    D(box(px - 24, py - 24, zf + 224, px + 24, py + 24, zf + 232, METAL, bottom="~LIGHT3F"))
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
            if b1.group == b2.group and (b1.group.startswith(("gate:", "stairs:", "ladder:", "tank:", "panel:", "set:"))):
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
    if id(e) in IN_AIR or e.keys["classname"] == "env_sprite":
        continue
    if "origin" in e.keys and e.keys["classname"] not in ("light", "light_environment", "info_player_start", "info_player_deathmatch"):
        x, y, z = (float(v) for v in e.keys["origin"].split())
        if any(solid(x + dx, y + dy, z) for dx in (-1, 1) for dy in (-1, 1)) or vol_at(x, y, z) is None:
            err("ENTITY %s at %d %d %d is inside a brush" % (e.keys["classname"], x, y, z))
        if e.keys["classname"] != "ambient_generic" and e.keys.get("targetname") != "lst_shop" and e.keys["classname"] != "ls_damage_zone":
            if not any(solid(x, y, z - d) for d in (1, 4, 8, 12, 16)):
                err("ENTITY %s at %d %d %d: not on a floor" % (e.keys["classname"], x, y, z))
# 8. models (env_sprite props): resting on what their rest says, not buried in walls or props, not on a spawn
def any_brush_at(x, y, z):
    return any(b.bounds[0] <= x <= b.bounds[3] and b.bounds[1] <= y <= b.bounds[4] and b.bounds[2] <= z <= b.bounds[5]
               for b, e in DETAIL if b.kind != "trigger")


for m in MODELS:
    x0, y0, z0, x1, y1, z1 = m["bb"]
    mx, my, mz = m["at"]
    name = "%s (%s) at %d %d %d" % (m["mdl"].split("/")[-1], m["group"], mx, my, mz)
    if m["rest"] == "floor":
        pts = [(x0 + (x1 - x0) * (a + 0.5) / 4, y0 + (y1 - y0) * (c + 0.5) / 4) for a in range(4) for c in range(4)]
        held = sum(1 for x, y in pts if solid(x, y, z0 - 2))
        if held < len(pts) * 0.5:
            err("MODEL %s floats: %d of %d points under it on something" % (name, held, len(pts)))
    elif m["rest"] == "ceiling":
        if not any(solid(mx, my, mz + d) or fill_solid(mx, my, mz + d) for d in range(2, 20, 2)):
            err("MODEL %s: no ceiling to hang from" % name)
    elif m["rest"] == "hang":
        if not any_brush_at(mx, my, z1 + 1):
            err("MODEL %s: nothing it hangs from" % name)
    elif m["rest"] == "tank":
        if not any((mx - tx) ** 2 + (my - ty) ** 2 < (tr - 8) ** 2 and tz + 16 < z0 and z1 < tz + th for tx, ty, tz, tr, th, br in TANKS if not br):
            err("MODEL %s: not inside a tank" % name)
    elif m["rest"] == "wall":
        if not any(solid(mx + dx, my + dy, mz) or fill_solid(mx + dx, my + dy, mz) for dx, dy in ((8, 0), (-8, 0), (0, 8), (0, -8))):
            err("MODEL %s: no lamp or wall beside it" % name)
    if m["rest"] in ("tank", "wall"):
        continue
    top_cut = 18 if m["rest"] == "ceiling" else 4
    inner = (x0 + 4, y0 + 4, z0 + 4, x1 - 4, y1 - 4, z1 - top_cut)
    if inner[0] < inner[3] and inner[1] < inner[4] and inner[2] < inner[5]:
        if box_hits_fill(inner):
            err("MODEL %s goes into the walls/floor/ceiling" % name)
        hit = [b for b in solid_detail if b.kind != "collide" and overlap(inner, b.bounds)]
        if hit:
            err("MODEL %s goes into %s (%s)" % (name, hit[0].kind, hit[0].group))
    for c, o in spawns:
        if x0 < o[0] + 16 and o[0] - 16 < x1 and y0 < o[1] + 16 and o[1] - 16 < y1 and z0 < o[2] + 36 and o[2] - 36 < z1:
            err("MODEL %s is on a spawn (%s at %d %d)" % (name, c, o[0], o[1]))
# 9. decals: a wall right behind every one; screens and keyboards on a desk
for bb, n, tex in DECALS:
    x0, y0, z0, x1, y1, z1 = bb
    pts = []
    for a in range(3):
        for c in range(3):
            fz = z0 + 1 + (z1 - z0 - 2) * c / 2
            if n[0]:
                bx = x0 - 1 if n[0] > 0 else x1 + 1
                pts.append((bx, y0 + 1 + (y1 - y0 - 2) * a / 2, fz))
            else:
                by = y0 - 1 if n[1] > 0 else y1 + 1
                pts.append((x0 + 1 + (x1 - x0 - 2) * a / 2, by, fz))
    held = sum(1 for p in pts if fill_solid(*p) or detail_solid(*p))
    if held < len(pts):
        err("DECAL %s at %s: %d of %d points behind it on a wall" % (tex, [fmt(v) for v in bb], held, len(pts)))
for what, x, y, z in SUPPORT:
    if not solid(x, y, z - 1):
        err("%s at %d %d %d stands on nothing" % (what.upper(), x, y, z))
# 10. textures: every one in the three WADs (when they're on this computer)
known = set(TEXSIZE)
found = WAD_FOUND
used_tex = {f[3].upper() for e in ents for b in e.brushes for f in b.faces} - {"NULL", "SKY", "CLIP", "AAATRIGGER"}
if len(found) == len(WADS):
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
if len(found) == len(WADS):
    import json
    json.dump({t: TEXSIZE[t] for t in sorted(used_tex) if t in TEXSIZE}, open(TEXSIZE_FILE, "w"), indent=0, sort_keys=True)
print("models: %d props from %d model files" % (len(MODELS), len({m["mdl"] for m in MODELS})))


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
