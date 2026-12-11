#!/usr/bin/env python3
"""Makes the Career trophy (plugins/game/models/lonerstrike/career/trophy.mdl).

An original GoldSrc studio model (version 10), written byte by byte here: no studiomdl, no
third-party compiler, no Valve assets. A classic cup trophy about 40 units tall standing on
its origin: a two-tier dark plinth with a gold band and an engraved plate on the front (+x),
a stem with a knop, a cup with two handles (along +y and -y).

    python3 scripts/career-feel-assets/make_trophy.py [out.mdl]

Needs Python 3 and numpy. Seeded: running it again writes the same bytes.

What's in the file (the layout of GoldSrc's studio.h, all little-endian):
- one bone "root", one hitbox, one sequence "idle" (1 frame, fps 1, looping) in one sequence
  group, no bone controllers, attachments or sounds;
- one body part with one model and two meshes: gold (cup, handles, band; skin ref 0) and the
  plinth (skin ref 1);
- three 8-bit textures: gold 128x128, plinth 64x64, silver 128x128 (the gold's pixels with a
  silver palette); two skin families: 0 = gold, 1 = silver (finalists); flags 0;
- the textures' pixels and palettes come last (texturedataindex), after everything else,
  because the engine may drop what follows that offset once the textures are uploaded;
- each mesh's normals are contiguous and in mesh order (the engine lights them mesh by mesh),
  triangles are wound the way GoldSrc draws them (clockwise seen from outside), s/t in texels.
"""

import math
import os
import struct
import sys

import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, "plugins", "game", "models", "lonerstrike", "career", "trophy.mdl")
SEED = 20041210
SEGMENTS = 24  # around the cup
GOLD_W = GOLD_H = 128
PLINTH_W = PLINTH_H = 64

# ---------------------------------------------------------------------------------------
# Geometry: a list of triangles per mesh, each corner (position, normal, s, t)
# ---------------------------------------------------------------------------------------


def norm(v):
    v = np.asarray(v, dtype=np.float64)
    n = np.linalg.norm(v)
    return v / n if n > 0 else v


class Mesh:
    def __init__(self, skin_ref):
        self.skin_ref = skin_ref
        self.tris = []  # [(pos, normal, s, t)] * 3

    def tri(self, a, b, c):
        """Adds a triangle; corners in any order (it's wound from the corners' normals)."""
        pa, pb, pc = (np.asarray(x[0], dtype=np.float64) for x in (a, b, c))
        face = np.cross(pb - pa, pc - pa)
        if np.linalg.norm(face) < 1e-9:
            return  # degenerate
        hint = norm(a[1]) + norm(b[1]) + norm(c[1])
        # GoldSrc draws triangles that are clockwise seen from outside
        if np.dot(face, hint) > 0:
            b, c = c, b
        self.tris.append((a, b, c))

    def quad(self, a, b, c, d):
        """a b c d around the quad (either direction)."""
        self.tri(a, b, c)
        self.tri(a, c, d)


def elevation_t(n, height):
    """The gold texture's rows go by where the surface faces: up at the top, down at the
    bottom (a reflection baked in object space, so the horizon wraps the bowl)."""
    nz = max(-1.0, min(1.0, float(norm(n)[2])))
    return (1.0 - nz) * 0.5 * (height - 1)


# The cup's profile, (radius, height, sharp): from the foot up the outside, over the lip and
# down the inside to the centre of the bowl.
PROFILE = [
    (4.30, 11.50, True),
    (4.30, 12.10, True),
    (3.60, 12.75, False),
    (2.30, 13.70, False),
    (1.40, 14.90, False),
    (2.15, 16.15, False),  # knop
    (1.40, 17.40, False),
    (1.20, 18.60, False),
    (2.10, 20.30, False),
    (3.80, 21.55, False),
    (5.70, 23.00, False),
    (7.20, 25.20, False),
    (8.25, 28.20, False),
    (8.90, 31.60, False),
    (9.35, 35.00, False),
    (10.05, 38.40, False),  # the lip flares out
    (10.05, 39.35, False),
    (9.55, 39.55, True),  # flat top of the rim
    (9.20, 38.60, False),
    (8.55, 34.80, False),
    (7.70, 30.60, False),
    (5.60, 27.40, False),
    (0.00, 26.40, False),
]


def lathe(mesh):
    n = SEGMENTS
    pts = [(r, z) for r, z, _ in PROFILE]
    # each profile segment's outward normal in (r, z)
    seg_n = []
    for i in range(len(pts) - 1):
        dr, dz = pts[i + 1][0] - pts[i][0], pts[i + 1][1] - pts[i][1]
        seg_n.append(norm((dz, -dr)))

    def vnorm(i, seg):
        """Normal at profile point i for the band `seg` (i or i-1)."""
        sharp = PROFILE[i][2]
        if sharp or i == 0 or i == len(pts) - 1:
            return seg_n[seg]
        return norm(seg_n[i - 1] + seg_n[i])

    for i in range(len(pts) - 1):
        for j in range(n):
            corners = []
            for (pi, jj) in ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)):
                r, z = pts[pi]
                th = math.pi + 2 * math.pi * jj / n  # the seam at the back (-x)
                nr, nz = vnorm(pi, i)
                p = (r * math.cos(th), r * math.sin(th), z)
                nn = norm((nr * math.cos(th), nr * math.sin(th), nz))
                if r == 0.0:  # the bowl's centre: the normal points straight up
                    p, nn = (0.0, 0.0, z), np.array([0.0, 0.0, 1.0])
                s = jj * GOLD_W / n
                corners.append((p, nn, s, elevation_t(nn, GOLD_H)))
            a, b, c, d = corners
            if pts[i + 1][0] == 0.0:
                mesh.tri(a, b, c)  # c and d are the same centre point
            else:
                mesh.quad(a, b, c, d)


def bezier(p0, p1, p2, p3, u):
    v = 1 - u
    return v ** 3 * p0 + 3 * v * v * u * p1 + 3 * v * u * u * p2 + u ** 3 * p3


def handle(mesh, side):
    """A C-shaped tube from the upper bowl out and down to the lower bowl, in the y-z plane
    (side = +1 or -1). Its ends sit inside the bowl, so they need no caps."""
    p0 = np.array([0.0, 8.9 * side, 34.4])  # inside the wall, between its outer and inner faces
    p1 = np.array([0.0, 13.6 * side, 36.2])
    p2 = np.array([0.0, 14.4 * side, 26.6])
    p3 = np.array([0.0, 6.9 * side, 25.9])
    steps, sides, rad = 10, 8, 0.78
    ring = []
    for k in range(steps + 1):
        u = k / steps
        c = bezier(p0, p1, p2, p3, u)
        tan = norm(bezier(p0, p1, p2, p3, min(1, u + 1e-3)) - bezier(p0, p1, p2, p3, max(0, u - 1e-3)))
        bi = np.array([1.0, 0.0, 0.0])  # the plane's normal
        nm = norm(np.cross(bi, tan))
        row = []
        for q in range(sides + 1):
            a = 2 * math.pi * q / sides
            nn = norm(math.cos(a) * nm + math.sin(a) * bi)
            # a little flatter across the plane: it reads as a cast handle, not a pipe
            p = c + rad * math.cos(a) * nm + rad * 0.8 * math.sin(a) * bi
            s = k * GOLD_W / steps
            row.append((p, nn, s, elevation_t(nn, GOLD_H)))
        ring.append(row)
    for k in range(steps):
        for q in range(sides):
            mesh.quad(ring[k][q], ring[k][q + 1], ring[k + 1][q + 1], ring[k + 1][q])


def frustum_sides(mesh, z0, z1, h0, h1, tex, front_plate=False):
    """The four sides between a square of half-width h0 at z0 and h1 at z1."""
    corners = [(1, 1), (-1, 1), (-1, -1), (1, -1)]
    for k in range(4):
        (ax, ay), (bx, by) = corners[k], corners[(k + 1) % 4]
        q = [(ax * h0, ay * h0, z0), (bx * h0, by * h0, z0), (bx * h1, by * h1, z1), (ax * h1, ay * h1, z1)]
        qa = [np.array(p) for p in q]
        out = norm(np.cross(qa[1] - qa[0], qa[3] - qa[0]))
        mid = (qa[0] + qa[2]) / 2
        if np.dot(out, mid - np.array([0, 0, mid[2]])) < 0:
            out = -out
        facing_front = out[0] > 0.9
        cs = []
        for idx, p in enumerate(q):
            u = 0.0 if idx in (0, 3) else 1.0
            v = 1.0 if idx in (0, 1) else 0.0  # v = 0 at the top edge
            if tex == "plinth":
                w = PLINTH_W
                if front_plate and facing_front:
                    s, t = u * w, 32 + v * 31  # the plate half of the texture
                else:
                    s, t = u * w, v * 31
            else:  # gold band: a horizon line across it
                s = u * GOLD_W
                nz_eq = 0.35 - 0.7 * v
                t = (1 - nz_eq) * 0.5 * (GOLD_H - 1)
            cs.append((p, out, s, t))
        mesh.quad(*cs)


def flat_ring(mesh, z, h_out, h_in, up, tex):
    """A flat square ring (or a full square when h_in is 0) facing up or down."""
    nn = np.array([0.0, 0.0, 1.0 if up else -1.0])
    corners = [(1, 1), (-1, 1), (-1, -1), (1, -1)]

    def st(x, y):
        if tex == "plinth":
            return (x / (2 * h_out) + 0.5) * PLINTH_W, (y / (2 * h_out) + 0.5) * 31
        return (x / (2 * h_out) + 0.5) * GOLD_W, elevation_t(nn, GOLD_H)

    def c(x, y):
        s, t = st(x, y)
        return ((x, y, z), nn, s, t)

    if h_in <= 0:
        mesh.quad(*[c(ax * h_out, ay * h_out) for ax, ay in corners])
        return
    for k in range(4):
        (ax, ay), (bx, by) = corners[k], corners[(k + 1) % 4]
        mesh.quad(c(ax * h_out, ay * h_out), c(bx * h_out, by * h_out), c(bx * h_in, by * h_in), c(ax * h_in, ay * h_in))


def build_geometry():
    gold, plinth = Mesh(0), Mesh(1)
    # plinth: lower tier, a bevel, the gold band, the upper tier with the plate, a bevel
    flat_ring(plinth, 0.0, 7.6, 0, False, "plinth")
    frustum_sides(plinth, 0.0, 4.4, 7.6, 7.6, "plinth")
    frustum_sides(plinth, 4.4, 5.0, 7.6, 7.0, "plinth")
    flat_ring(plinth, 5.0, 7.0, 6.4, True, "plinth")
    frustum_sides(gold, 5.0, 6.0, 6.4, 6.4, "gold")
    flat_ring(gold, 6.0, 6.4, 5.8, True, "gold")
    frustum_sides(plinth, 6.0, 11.0, 5.8, 5.8, "plinth", front_plate=True)
    frustum_sides(plinth, 11.0, 11.5, 5.8, 5.3, "plinth")
    flat_ring(plinth, 11.5, 5.3, 0, True, "plinth")
    lathe(gold)
    handle(gold, 1)
    handle(gold, -1)
    return [gold, plinth]


# ---------------------------------------------------------------------------------------
# Textures: 8-bit indices into a 256-colour ramp
# ---------------------------------------------------------------------------------------


def ramp(keys):
    """256 RGB colours through (index, (r, g, b)) keys."""
    idx = np.arange(256)
    out = np.zeros((256, 3))
    ks = [k for k, _ in keys]
    for ch in range(3):
        out[:, ch] = np.interp(idx, ks, [c[ch] for _, c in keys])
    return np.clip(np.round(out), 0, 255).astype(np.uint8)


GOLD_PAL = ramp([(0, (26, 13, 2)), (50, (82, 47, 8)), (110, (156, 102, 22)), (170, (214, 160, 50)),
                 (215, (246, 205, 100)), (240, (255, 236, 160)), (255, (255, 251, 222))])
SILVER_PAL = ramp([(0, (14, 16, 20)), (70, (62, 66, 74)), (140, (122, 127, 138)), (200, (176, 181, 192)),
                   (240, (222, 226, 234)), (255, (246, 248, 252))])
# plinth: 0..191 dark lacquered wood, 192..255 the brass plate
PLINTH_PAL = np.concatenate([
    ramp([(0, (6, 5, 5)), (120, (38, 27, 22)), (191, (86, 62, 48)), (255, (86, 62, 48))])[:192],
    ramp([(0, (52, 34, 8)), (100, (140, 98, 30)), (200, (226, 186, 96)), (255, (252, 228, 160))])[::4][:64],
])


def smooth_noise(rng, h, w, cells_y, cells_x):
    """Value noise (bilinear between random cells), wrapping in x."""
    g = rng.random((cells_y + 1, cells_x))
    y = np.linspace(0, cells_y, h, endpoint=False)
    x = np.linspace(0, cells_x, w, endpoint=False)
    y0, x0 = np.floor(y).astype(int), np.floor(x).astype(int)
    fy, fx = (y - y0)[:, None], (x - x0)[None, :]
    fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
    x1 = (x0 + 1) % cells_x
    a, b = g[y0][:, x0], g[y0][:, x1]
    c, d = g[y0 + 1][:, x0], g[y0 + 1][:, x1]
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy


def gold_pixels(rng):
    h, w = GOLD_H, GOLD_W
    e = 1 - 2 * (np.arange(h) + 0.5) / h  # +1 faces up, -1 faces down
    eh = -0.30  # a soft horizon across the middle of the bowl (which faces a bit down)
    up = np.clip((e - eh) / (1 - eh), 0, 1)
    lum = 0.52 + 0.16 * np.tanh((e - eh) / 0.18) + 0.16 * up ** 0.6
    # a band of window light just above the horizon, a soft darker line below it
    lum += 0.11 * np.exp(-((e - (eh + 0.13)) / 0.07) ** 2)
    lum -= 0.05 * np.exp(-((e - (eh - 0.06)) / 0.05) ** 2)
    u = (np.arange(w) + 0.5) / w  # 0.5 is the front (+x)
    streaks = 0.13 * np.exp(-((u - 0.40) / 0.025) ** 2) + 0.08 * np.exp(-((u - 0.57) / 0.035) ** 2)
    back = -0.07 * np.cos(2 * np.pi * (u - 0.5)) ** 2 * (np.abs(u - 0.5) > 0.25)
    img = lum[:, None] + streaks[None, :] + back[None, :]
    img += 0.025 * (smooth_noise(rng, h, w, 6, 24) - 0.5)  # a faint brushed unevenness
    img += 0.004 * (rng.random((h, w)) - 0.5)  # dither: no banding between ramp steps
    return np.clip(np.round(img * 255), 0, 255).astype(np.uint8)


def plinth_pixels(rng):
    h, w = PLINTH_H, PLINTH_W
    y, x = np.mgrid[0:h, 0:w].astype(np.float64)
    # wood grain: wavy stripes along the width, a little noise
    warp = 3.0 * smooth_noise(rng, h, w, 4, 4)
    grain = 0.5 + 0.5 * np.sin((y + warp * 4) * 0.9 + 2.0 * smooth_noise(rng, h, w, 8, 2))
    base = 70 + 38 * grain ** 3 + 18 * (smooth_noise(rng, h, w, 16, 16) - 0.5) + 6 * (rng.random((h, w)) - 0.5)
    img = np.clip(base, 0, 191)
    # polished edge highlights at the top and bottom of each half
    for row, add in ((0, 40), (1, 18), (31, 22), (32, 40), (33, 18), (63, 22)):
        img[row] = np.clip(img[row] + add, 0, 191)
    # the plate (front of the upper tier): brass with a bevel and engraved lines
    x0, x1, y0, y1 = 9, 55, 38, 58
    plate = np.zeros((h, w), dtype=bool)
    plate[y0:y1, x0:x1] = True
    p = 192 + 30 + 18 * (smooth_noise(rng, h, w, 4, 8) - 0.5) + 10 * (1 - (y - y0) / (y1 - y0))
    p[y0, x0:x1] = 253  # the lit top bevel
    p[y0:y1, x0] = 192 + 52
    p[y1 - 1, x0:x1] = 192 + 6  # shadowed bottom and right bevels
    p[y0:y1, x1 - 1] = 192 + 10
    # engraved "text": a title line and two smaller lines, broken into words
    for row, (a, b), word_len in ((43, (14, 50), 7), (44, (14, 50), 7), (49, (17, 47), 5), (53, (20, 44), 4)):
        cx = a
        k = 0
        while cx < b:
            n = word_len + (k * 5) % 4 - 1
            p[row, cx:min(cx + n, b)] = 192 + 2
            p[row + 1, cx:min(cx + n, b)] = 192 + 44  # the engraving's lit lower edge
            cx += n + 2
            k += 1
    img = np.where(plate, np.clip(p, 192, 255), img)
    # a thin dark recess around the plate
    border = np.zeros_like(plate)
    border[y0 - 1:y1 + 1, x0 - 1:x1 + 1] = True
    border &= ~plate
    img = np.where(border, 8, img)
    return np.clip(np.round(img), 0, 255).astype(np.uint8)


# ---------------------------------------------------------------------------------------
# The file
# ---------------------------------------------------------------------------------------


def name_bytes(s, n):
    b = s.encode("ascii")
    assert len(b) < n
    return b + b"\0" * (n - len(b))


def q4(v):
    return round(v * 1e4) / 1e4


def build_model(meshes, textures, skins):
    """meshes: [Mesh]; textures: [(name, w, h, pixels, palette)]; skins: [[tex index per ref]]."""
    # shared vertices; normals grouped per mesh, in mesh order
    verts, vert_ix = [], {}
    norms, mesh_cmds, mesh_norm_counts = [], [], []
    lo, hi = np.full(3, 1e9), np.full(3, -1e9)
    for m in meshes:
        norm_ix = {}
        first = len(norms)
        cmds = []
        for tri in m.tris:
            cs = []
            for p, n, s, t in tri:
                kp = tuple(q4(float(c)) for c in p)
                if kp not in vert_ix:
                    vert_ix[kp] = len(verts)
                    verts.append(kp)
                kn = tuple(q4(float(c)) for c in norm(n))
                if kn not in norm_ix:
                    norm_ix[kn] = len(norms)
                    norms.append(kn)
                cs.append((vert_ix[kp], norm_ix[kn], int(round(s)), int(round(t))))
                lo, hi = np.minimum(lo, kp), np.maximum(hi, kp)
            cmds.append(cs)
        mesh_cmds.append(cmds)
        mesh_norm_counts.append((first, len(norms) - first))
    assert len(verts) <= 2048 and len(norms) <= 2048, (len(verts), len(norms))  # MAXSTUDIOVERTS
    lo = [math.floor(v * 10) / 10 for v in lo]
    hi = [math.ceil(v * 10) / 10 for v in hi]
    radius = max(math.sqrt(x * x + y * y + z * z) for x, y, z in verts)

    out = bytearray(244)

    def here():
        return len(out)

    def align():
        while len(out) % 4:
            out.append(0)

    # bones (112): name, parent, flags, controllers (-1 = none), value[6], scale[6]
    bone_at = here()
    out += name_bytes("root", 32) + struct.pack("<ii", -1, 0) + struct.pack("<6i", *[-1] * 6)
    out += struct.pack("<6f", 0, 0, 0, 0, 0, 0)
    out += struct.pack("<6f", 0.002, 0.002, 0.002, 0.0001, 0.0001, 0.0001)
    # hitbox (32): bone, group, bbmin, bbmax
    hitbox_at = here()
    out += struct.pack("<ii3f3f", 0, 0, *lo, *hi)
    # animation: one bone, six offsets, all 0 (the bone's own values)
    anim_at = here()
    out += struct.pack("<6H", *[0] * 6)
    align()
    # sequence (176)
    seq_at = here()
    seq = bytearray(176)
    seq[0:32] = name_bytes("idle", 32)
    struct.pack_into("<fiii", seq, 32, 1.0, 1, 1, 1)  # fps, flags (looping), ACT_IDLE, weight
    struct.pack_into("<ii", seq, 48, 0, 0)  # events
    struct.pack_into("<i", seq, 56, 1)  # frames
    struct.pack_into("<ii", seq, 60, 0, 0)  # pivots
    struct.pack_into("<ii", seq, 68, 0, 0)  # motion type, motion bone
    struct.pack_into("<3f3f", seq, 96, *lo, *hi)
    struct.pack_into("<ii", seq, 120, 1, anim_at)  # blends, anim offset
    struct.pack_into("<2i2f2f", seq, 128, 0, 0, 0.0, 0.0, 1.0, 1.0)  # blend types, starts, ends
    struct.pack_into("<iiiiii", seq, 152, 0, 0, 0, 0, 0, 0)  # blend parent, group 0, nodes, next
    out += seq
    # sequence group (104): label, name, cache, data (0: the animations are in this file)
    group_at = here()
    out += name_bytes("default", 32) + b"\0" * 64 + struct.pack("<ii", 0, 0)

    # vertices, their bones, normals, their bones
    vert_at = here()
    for v in verts:
        out += struct.pack("<3f", *v)
    vbone_at = here()
    out += bytes(len(verts))
    align()
    norm_at = here()
    for n in norms:
        out += struct.pack("<3f", *n)
    nbone_at = here()
    out += bytes(len(norms))
    align()

    # triangle commands: one 3-corner strip per triangle; each corner vertex, normal, s, t
    cmd_at = []
    for cmds in mesh_cmds:
        cmd_at.append(here())
        for cs in cmds:
            out += struct.pack("<h", 3)
            for v, n, s, t in cs:
                out += struct.pack("<HHhh", v, n, s, t)
        out += struct.pack("<h", 0)
        align()

    # meshes (20): tris, tri offset, skin ref, normals, normal offset
    mesh_at = here()
    for m, cmds, at, (nfirst, ncount) in zip(meshes, mesh_cmds, cmd_at, mesh_norm_counts):
        out += struct.pack("<iiiii", len(cmds), at, m.skin_ref, ncount, norm_at + nfirst * 12)
    # model (112)
    model_at = here()
    out += name_bytes("trophy", 64)
    out += struct.pack("<if", 0, radius)
    out += struct.pack("<ii", len(meshes), mesh_at)
    out += struct.pack("<iii", len(verts), vbone_at, vert_at)
    out += struct.pack("<iii", len(norms), nbone_at, norm_at)
    out += struct.pack("<ii", 0, 0)
    # body part (76)
    part_at = here()
    out += name_bytes("trophy", 64) + struct.pack("<iii", 1, 1, model_at)

    # texture headers (80), the skin table, then every texture's pixels and palette
    tex_at = here()
    tex_hdr_at = []
    for name, w, h, _, _ in textures:
        tex_hdr_at.append(here())
        out += name_bytes(name, 64) + struct.pack("<iiii", 0, w, h, 0)
    skin_at = here()
    for fam in skins:
        out += struct.pack("<%dH" % len(fam), *fam)
    align()
    data_at = here()
    for (name, w, h, pixels, palette), hdr in zip(textures, tex_hdr_at):
        struct.pack_into("<i", out, hdr + 76, here())
        assert pixels.shape == (h, w) and palette.shape == (256, 3)
        out += pixels.astype(np.uint8).tobytes() + palette.astype(np.uint8).tobytes()
    align()

    # header (244)
    struct.pack_into("<4si", out, 0, b"IDST", 10)
    out[8:72] = name_bytes("lonerstrike/career/trophy.mdl", 64)
    struct.pack_into("<i", out, 72, len(out))
    struct.pack_into("<3f", out, 76, 0.0, 0.0, 30.0)  # eye position
    struct.pack_into("<3f3f", out, 88, *lo, *hi)  # hull
    struct.pack_into("<3f3f", out, 112, *lo, *hi)  # clipping box
    struct.pack_into("<i", out, 136, 0)  # flags
    struct.pack_into("<ii", out, 140, 1, bone_at)
    struct.pack_into("<ii", out, 148, 0, 0)  # bone controllers
    struct.pack_into("<ii", out, 156, 1, hitbox_at)
    struct.pack_into("<ii", out, 164, 1, seq_at)
    struct.pack_into("<ii", out, 172, 1, group_at)
    struct.pack_into("<iii", out, 180, len(textures), tex_at, data_at)
    struct.pack_into("<iii", out, 192, len(skins[0]), len(skins), skin_at)
    struct.pack_into("<ii", out, 204, 1, part_at)
    struct.pack_into("<ii", out, 212, 0, 0)  # attachments
    struct.pack_into("<ii", out, 220, 0, 0)  # sounds
    struct.pack_into("<ii", out, 228, 0, 0)  # sound groups
    struct.pack_into("<ii", out, 236, 0, 0)  # transitions
    tri_count = sum(len(c) for c in mesh_cmds)
    return bytes(out), {"tris": tri_count, "verts": len(verts), "norms": len(norms), "bbox": (lo, hi)}


def main():
    out_path = sys.argv[1] if len(sys.argv) > 1 else OUT
    rng = np.random.default_rng(SEED)
    meshes = build_geometry()
    gold = gold_pixels(rng)
    plinth = plinth_pixels(rng)
    textures = [
        ("trophy_gold.bmp", GOLD_W, GOLD_H, gold, GOLD_PAL),
        ("trophy_plinth.bmp", PLINTH_W, PLINTH_H, plinth, PLINTH_PAL),
        ("trophy_silver.bmp", GOLD_W, GOLD_H, gold, SILVER_PAL),
    ]
    skins = [[0, 1], [2, 1]]  # family 0 gold, family 1 silver; ref 0 metal, ref 1 plinth
    data, info = build_model(meshes, textures, skins)
    os.makedirs(os.path.dirname(out_path), exist_ok=True)
    with open(out_path, "wb") as f:
        f.write(data)
    print(f"{out_path}: {len(data)} bytes, {info['tris']} triangles, {info['verts']} vertices, "
          f"{info['norms']} normals, bbox {info['bbox']}")


if __name__ == "__main__":
    main()
