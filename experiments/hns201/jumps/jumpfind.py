#!/usr/bin/env python3
"""Jump routes a map's learned nav mesh leaves out, found by simulating the jumps over the map's own collision hulls.

  jumpfind.py <map.bsp> <map.nav> <out.jmp> [--procs N]

For every pair of areas a short hop apart (16-300 across, the far floor up to 60 above and 300 below) with no walk
between them nearly as short, it flies GoldSrc's jump (pm_shared: gravity 800, a jump's 268.3 up, no air input) from
the near area's edge toward the far one: a running jump (250), a duck jump (250, ducked in the air: the feet come up
18 - a "high jump"), a long jump (275, ducked: a prestrafed run-up) and a count jump (295, ducked). The cheapest kind
that lands on the far area's floor from 8 or more of 10 noisy tries (yaw +-2.5 deg, speed +-6, takeoff +-4, duck
+-0.05 s) is kept, with its run-up checked clear and floored behind it, its success share and how far down a miss
falls at worst.

Then each kept link is flown again as the game's bot brain checks it at map load (cs_bot_ls_jumps.cpp RunUp + Fly: 0.02 s
steps over the standing then the ducked hull, from the takeoff and from 4 units either side; its run-up clear and
floored): a link the brain would drop isn't written. The map's solid brush entities count as they stand at map start:
doors (shut, or open if they start open), breakables, walls, trains, buttons and the rest; passable and not-solid ones
don't (spawnflags as ReGameDLL reads them). A takeoff too tight for the side flights is tried again a little along the
edge. The worst miss fall written is also at least the deepest floor under the flight (the game's own jump_under /
Under(): the plugin and the brain take the larger), so the file says what the game will judge.

  --oldsolid: the first finder's solids (doors and breakables taken out, as Hide and Seek does) and no brain check -
  for before/after counts.

Output (.jmp, text, one link a line; # comments):
  <from area id> <to area id> <kind 1 jump|2 duck|3 long|4 count> <x> <y> <z: standing origin at takeoff> <yaw>
  <speed> <duck 0/1> <run-up> <successes of 10> <worst miss fall (9999: none landed)> <landing x> <y> <z>
"""
import math, os, random, struct, sys, re, heapq
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import surfsim as S

JUMPV = math.sqrt(2 * 800.0 * 45.0)
MAX_FILE = 1024                  # (gm_botnav's MAX_JUMPS)
KINDS = [(1, 250.0, False, 40.0), (2, 250.0, True, 40.0), (3, 275.0, True, 120.0), (4, 295.0, True, 160.0)]
# --zombie (Zombie Plague / Escape maps): zombie classes run at 155-225 and some fall lighter (0.75, zp5's specials 0.5).
# After the player kinds at full gravity, slower running and duck jumps at full gravity; then a light-gravity pass
# (600, then 400: kinds 1 and 2 at 250 and 190) for pairs up to 100 above. A 16th column says the most gravity the jump
# allows (1.00, 0.75, 0.50) - gm_botnav reads it, its other readers take 15 and ignore it. The speed column is the speed
# that lands at full gravity when one does.
ZOMBIE = '--zombie' in sys.argv
Z_SLOW = [(1, 190.0, False, 40.0), (2, 190.0, True, 40.0), (1, 155.0, False, 40.0), (2, 155.0, True, 40.0)]
LIGHT = [(1, 250.0, False, 40.0), (2, 250.0, True, 40.0), (1, 190.0, False, 40.0), (2, 190.0, True, 40.0)]
# --scoutz (Scoutz & Knivez: sv_gravity 210, sv_airaccelerate 100 - a jump rises ~3.8 times as high and carries far):
# a pass at 210 for pairs up to 160 above and 600 across, marked 0.26 in the 16th column (the air control doesn't
# matter here: the flights take no air input)
SCOUTZ = '--scoutz' in sys.argv
STRICT = '--lenient' not in sys.argv
S_KINDS = [(1, 250.0, False, 40.0), (2, 250.0, True, 40.0)]
# (gravity factor, sv_gravity, kinds, the most a far floor may be above, the most across)
PASSES = [(1.0, 800.0, KINDS + (Z_SLOW if ZOMBIE else []), 60.0, 300.0)] + ([(0.75, 600.0, LIGHT, 100.0, 300.0), (0.5, 400.0, LIGHT, 100.0, 300.0)] if ZOMBIE else []) \
    + ([(0.26, 210.0, S_KINDS, 160.0, 600.0)] if SCOUTZ else [])
MAX_UP = max(p[3] for p in PASSES)
MAX_GAP = max(p[4] for p in PASSES)
OLD_SOLID = ('func_wall', 'func_wall_toggle', 'func_conveyor', 'func_train', 'func_plat', 'func_tracktrain', 'func_rotating',
             'func_pushable', 'func_guntarget')    # (the first finder's: Hide and Seek takes doors and breakables out)
# Brush entities a player bumps into at map start (SOLID_BSP), with the spawnflag that makes one not solid (ReGameDLL:
# doors.h SF_DOOR_PASSABLE, bmodels.h SF_WALL_TOOGLE_START_OFF / SF_CONVEYOR_NOTSOLID / SF_BRUSH_ROTATE_NOT_SOLID /
# SF_PENDULUM_PASSABLE, buttons.h SF_ROTBUTTON_NOTSOLID, plats.h SF_TRAIN_PASSABLE, trains.h SF_TRACKTRAIN_PASSABLE)
SOLID = {'func_wall': 0, 'func_wall_toggle': 1, 'func_door': 8, 'func_door_rotating': 8, 'func_breakable': 0,
         'func_pushable': 0, 'func_button': 0, 'func_rot_button': 1, 'momentary_rot_button': 0, 'func_conveyor': 2,
         'func_rotating': 64, 'func_pendulum': 8, 'func_train': 8, 'func_plat': 0, 'func_platrot': 0,
         'func_tracktrain': 8, 'func_trackchange': 0, 'func_trackautochange': 0, 'func_vehicle': 0, 'func_guntarget': 0,
         'func_healthcharger': 0, 'func_recharge': 0, 'func_tank': 0, 'func_tanklaser': 0, 'func_tankrocket': 0,
         'func_tankmortar': 0}
OLD = '--oldsolid' in sys.argv


def solid_ents(ents):
    """(classname, model index, origin) of each brush entity solid at map start"""
    out = []
    for e in re.findall(r'\{[^{}]*\}', ents):
        kv = dict(re.findall(r'"([^"]+)" "([^"]*)"', e))
        c = kv.get('classname', '')
        if not kv.get('model', '').startswith('*'):
            continue
        if OLD:
            if c not in OLD_SOLID:
                continue
        else:
            if c not in SOLID:
                continue
            sf = int(float(kv.get('spawnflags', '0') or 0))
            if SOLID[c] and sf & SOLID[c]:
                continue
            if c == 'func_door' and int(float(kv.get('skin', '0') or 0)) != 0:
                continue                    # (water and other contents: not solid)
        out.append((c, int(kv['model'][1:]), [float(v) for v in kv.get('origin', '0 0 0').split()], kv))
    return out


def door_open_shift(kv, b):
    """A func_door that starts open stands at its far end: movedir * (size along it - lip)"""
    ang = [float(v) for v in kv.get('angles', '0 0 0').split()]
    if 'angle' in kv:
        ang = [0.0, float(kv['angle']), 0.0]
    if ang == [0.0, -1.0, 0.0]:
        md = (0.0, 0.0, 1.0)
    elif ang == [0.0, -2.0, 0.0]:
        md = (0.0, 0.0, -1.0)
    else:
        p, y = math.radians(ang[0]), math.radians(ang[1])
        md = (math.cos(p) * math.cos(y), math.cos(p) * math.sin(y), -math.sin(p))
    size = [b[3] - b[0], b[4] - b[1], b[5] - b[2]]
    dist = sum(abs(md[i] * (size[i] - 2)) for i in range(3)) - float(kv.get('lip', '0') or 0)
    return [md[i] * dist for i in range(3)]


class Hull(S.Hull):
    def __init__(self, path, hull):
        super().__init__(path)
        d = open(path, 'rb').read()
        lump = lambda i: struct.unpack_from('<ii', d, 4 + i * 8)
        mo, ml = lump(14)
        self.head = struct.unpack_from('<4i', d, mo + 36)[hull]
        self._head = self.head
        o, l = lump(0)
        ents = d[o:o + l].decode('latin-1')
        mbox = [struct.unpack_from('<6f', d, mo + i * 64) for i in range(ml // 64)]
        half = 36 if hull == 1 else 18
        self.solids = []
        for c, mi, og, kv in solid_ents(ents):
            head = struct.unpack_from('<4i', d, mo + mi * 64 + 36)[hull]
            b = mbox[mi]
            if c == 'func_door' and not OLD and int(float(kv.get('spawnflags', '0') or 0)) & 1:
                sh = door_open_shift(kv, b)
                og = [og[i] + sh[i] for i in range(3)]
            self.solids.append((head, og, [b[0] + og[0] - 16, b[1] + og[1] - 16, b[2] + og[2] - half,
                                           b[3] + og[0] + 16, b[4] + og[1] + 16, b[5] + og[2] + half]))
        if not OLD:
            # (deadly ground as gm_botnav's mark_deadly takes it: always-on trigger_hurt of 50+ - not one that starts off
            # or that something switches: Zombie Escape maps' end-of-round nukes cover the whole map)
            self.hurts = []
            for e in re.findall(r'\{[^{}]*\}', ents):
                kv = dict(re.findall(r'"([^"]+)" "([^"]*)"', e))
                if kv.get('classname') != 'trigger_hurt' or not kv.get('model', '').startswith('*'):
                    continue
                if float(kv.get('dmg', 10) or 10) < 50 or int(float(kv.get('spawnflags', '0') or 0)) & 2 or kv.get('targetname'):
                    continue
                b = mbox[int(kv['model'][1:])]; og = [float(v) for v in kv.get('origin', '0 0 0').split()]
                self.hurts.append([b[0] + og[0], b[1] + og[1], b[2] + og[2], b[3] + og[0], b[4] + og[1], b[5] + og[2]])

    def solid_at(self, p):
        """In the world or in a solid brush entity (the hull's own clip trees)"""
        if self.contents(self.head, p) == -2:
            return True
        for head, og, bx in ([] if OLD else self.solids):
            if bx[0] <= p[0] <= bx[3] and bx[1] <= p[1] <= bx[4] and bx[2] <= p[2] <= bx[5] \
                    and self.contents(head, [p[i] - og[i] for i in range(3)]) == -2:
                return True
        return False


class Point:
    """The map's point hull (hull 0: the BSP's nodes and leafs), for the game's TraceLine checks: world and the solid
    brush entities, as UTIL_TraceLine with ignore_monsters sees them"""
    def __init__(self, path):
        d = open(path, 'rb').read()
        lump = lambda i: struct.unpack_from('<ii', d, 4 + i * 8)
        o, l = lump(1)
        self.planes = [struct.unpack_from('<4fi', d, o + i * 20) for i in range(l // 20)]
        o, l = lump(5)
        self.nodes = [struct.unpack_from('<ihh', d, o + i * 24) for i in range(l // 24)]
        o, l = lump(10)
        self.leafs = [struct.unpack_from('<i', d, o + i * 28)[0] for i in range(l // 28)]
        mo, ml = lump(14)
        self.head = struct.unpack_from('<4i', d, mo + 36)[0]
        mbox = [struct.unpack_from('<6f', d, mo + i * 64) for i in range(ml // 64)]
        o, l = lump(0)
        ents = d[o:o + l].decode('latin-1')
        self.solids = []
        for c, mi, og, kv in solid_ents(ents):
            b = mbox[mi]
            if c == 'func_door' and not OLD and int(float(kv.get('spawnflags', '0') or 0)) & 1:
                sh = door_open_shift(kv, b)
                og = [og[i] + sh[i] for i in range(3)]
            self.solids.append((struct.unpack_from('<4i', d, mo + mi * 64 + 36)[0], og,
                                [b[0] + og[0], b[1] + og[1], b[2] + og[2], b[3] + og[0], b[4] + og[1], b[5] + og[2]]))

    def _contents(self, n, p):
        while n >= 0:
            pn, c0, c1 = self.nodes[n]
            pl = self.planes[pn]
            dd = (p[pl[4]] - pl[3]) if pl[4] < 3 else (pl[0] * p[0] + pl[1] * p[1] + pl[2] * p[2] - pl[3])
            n = c0 if dd >= 0 else c1
        return self.leafs[-1 - n]

    def solid(self, p):
        if self._contents(self.head, p) == -2:
            return True
        for head, og, bx in self.solids:
            if bx[0] <= p[0] <= bx[3] and bx[1] <= p[1] <= bx[4] and bx[2] <= p[2] <= bx[5] \
                    and self._contents(head, [p[i] - og[i] for i in range(3)]) == -2:
                return True
        return False

    def down(self, p, depth, step=2.0):
        """How far down from p the first solid is (None: none within depth)"""
        z = 0.0
        while z <= depth:
            if self.solid([p[0], p[1], p[2] - z]):
                if z == 0.0:
                    return 0.0
                lo = z - step
                while z - lo > 0.25:
                    mid = (lo + z) / 2
                    if self.solid([p[0], p[1], p[2] - mid]):
                        z = mid
                    else:
                        lo = mid
                return z
            z += step
        return None


def read_nav(path):
    nav = open(path, 'rb').read()
    p = 0
    def u(f):
        nonlocal p
        v = struct.unpack_from('<' + f, nav, p); p += struct.calcsize('<' + f); return v
    magic, ver = u('II'); assert magic == 0xFEEDFACE and ver == 5, ver
    u('I')
    (cnt,) = u('H')
    for _ in range(cnt):
        (ln,) = u('H'); p += ln
    (na,) = u('I')
    areas = []
    for _ in range(na):
        (aid,) = u('I'); u('B')
        x1, y1, z1, x2, y2, z2 = u('6f'); zne, zsw = u('2f')
        links = []
        for d in range(4):
            (c,) = u('I')
            links += list(u('%dI' % c)) if c else []
        (hc,) = u('B')
        for _ in range(hc): u('I'); u('3f'); u('B')
        (ap,) = u('B'); p += ap * 14
        (se,) = u('I')
        for _ in range(se):
            u('I'); u('B'); u('I'); u('B'); (sc,) = u('B'); p += sc * 5
        u('H')
        areas.append(dict(id=aid, x0=min(x1, x2), y0=min(y1, y2), x1=max(x1, x2), y1=max(y1, y2),
                          znw=z1, zse=z2, zne=zne, zsw=zsw, links=links))
    for a in areas:
        a['cx'] = (a['x0'] + a['x1']) / 2; a['cy'] = (a['y0'] + a['y1']) / 2; a['cz'] = area_z(a, a['cx'], a['cy'])
    return areas


def area_z(a, x, y):
    # (CNavArea::GetZ: the two triangles of its corners)
    w = max(a['x1'] - a['x0'], 1e-3); h = max(a['y1'] - a['y0'], 1e-3)
    u = min(max((x - a['x0']) / w, 0), 1); v = min(max((y - a['y0']) / h, 0), 1)
    north = a['znw'] + u * (a['zne'] - a['znw'])
    south = a['zsw'] + u * (a['zse'] - a['zsw'])
    return north + v * (south - north)


def gap(a, b):
    dx = max(0.0, b['x0'] - a['x1'], a['x0'] - b['x1'])
    dy = max(0.0, b['y0'] - a['y1'], a['y0'] - b['y1'])
    return math.hypot(dx, dy)


def walk_dist(areas, byid, a, b, limit):
    """Walk along the mesh's own links (centres), up to limit; inf when farther or none"""
    best = {a['id']: 0.0}; q = [(0.0, a['id'])]
    while q:
        d, i = heapq.heappop(q)
        if i == b['id']:
            return d
        if d > best.get(i, 1e18) or d > limit:
            continue
        x = byid[i]
        for j in x['links']:
            y = byid.get(j)
            if y is None:
                continue
            nd = d + math.hypot(y['cx'] - x['cx'], y['cy'] - x['cy']) + abs(y['cz'] - x['cz']) * 0.5
            if nd < best.get(j, 1e18) and nd <= limit:
                best[j] = nd; heapq.heappush(q, (nd, j))
    return math.inf


def fly(hs, hd, o, v, duck_at, secs=2.0, grav=800.0):
    """A jump's flight from origin o with velocity v (standing hull), ducked from duck_at s (None: not). Returns
    (landed, origin, feet z, ducked, hit something deadly)"""
    p = S.Player(hs, o, 0.0); p.v = list(v); p.onground = False
    ducked = False; t = 0.0
    while t < secs:
        if duck_at is not None and not ducked and t >= duck_at:
            p.h = hd; ducked = True       # (in the air the hull shrinks around the origin: the feet come up 18)
        p.v[2] -= grav * 0.5 * S.DT
        p.fly_move()
        p.h.trace  # noqa
        # (on the ground: a floor under it, moving down)
        if p.v[2] <= 0:
            frac, end, n, alls, starts = p.h.trace(p.o, [p.o[0], p.o[1], p.o[2] - 2])
            if frac < 1.0 and n[2] >= 0.7 and not starts:
                feet = end[2] - (18 if ducked else 36)
                return True, end, feet, ducked, False
        p.v[2] -= grav * 0.5 * S.DT
        for bx in hs.hurts:
            if p.in_box(bx):
                return False, p.o, p.o[2] - 36, ducked, True
        t += S.DT
    return False, p.o, p.o[2] - (18 if ducked else 36), ducked, False


def floored_runup(hs, o, yaw, length):
    """Clear (standing box) and floored (within 20 below) for length behind o, against yaw"""
    bx, by = -math.cos(math.radians(yaw)), -math.sin(math.radians(yaw))
    end = [o[0] + bx * length, o[1] + by * length, o[2]]
    frac = hs.trace(o, end)[0]
    if frac < 1.0:
        return False
    for t in range(16, int(length) + 1, 16):
        q = [o[0] + bx * t, o[1] + by * t, o[2]]
        if hs.trace(q, [q[0], q[1], q[2] - 20])[0] >= 1.0:
            return False
    return True


def margin_clear(h, o, b):
    """A landing in the 8-unit margin outside the far area's box counts only with nothing solid between it and the area (the
    brain's check from 2026-12-28: scoutzdeaglez links 118/214 "landed" against a wall with area 247 behind it)"""
    if b['x0'] <= o[0] <= b['x1'] and b['y0'] <= o[1] <= b['y1']:
        return True
    ins = [min(max(o[0], b['x0'] + 1.0), b['x1'] - 1.0), min(max(o[1], b['y0'] + 1.0), b['y1'] - 1.0), o[2] + 2.0]
    frac, end, n, alls, starts = h.trace([o[0], o[1], o[2] + 2.0], ins)
    return not starts and frac >= 1.0


def try_jump(hs, hd, a, b, o, yaw, speed, duck, noise=None, grav=800.0):
    if noise:
        yaw += noise[0]; speed += noise[1]
        o = [o[0] - math.sin(math.radians(yaw)) * noise[2], o[1] + math.cos(math.radians(yaw)) * noise[2], o[2]]
    v = [math.cos(math.radians(yaw)) * speed, math.sin(math.radians(yaw)) * speed, JUMPV]
    duck_at = (0.1 + (noise[3] if noise else 0.0)) if duck else None
    landed, end, feet, ducked, deadly = fly(hs, hd, o, v, duck_at, secs=2.0 * max(1.0, 800.0 / grav) ** 0.5 * 1.5 if grav < 800 else 2.0, grav=grav)
    inb = landed and b['x0'] - 8 <= end[0] <= b['x1'] + 8 and b['y0'] - 8 <= end[1] <= b['y1'] + 8 \
        and abs(feet - area_z(b, end[0], end[1])) < 24
    if inb and STRICT:
        inb = margin_clear(hd if ducked else hs, end, b)
    return inb, end, feet, deadly


def brain_runup(hs, pt, o, yaw, run):
    """cs_bot_ls_jumps.cpp RunUp: a standing body fits at the takeoff, and some run-up (8+) behind it is clear and
    floored (a point trace 22 down from 2 over the feet, each 16)"""
    if hs.solid_at(o):
        return False
    dx, dy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    r = run + 8.0
    while r >= 16.0:
        st = [o[0] - dx * r, o[1] - dy * r, o[2]]
        frac, end, n, alls, starts = hs.trace(o, st)
        if frac >= 1.0 and not alls:
            t = 16.0; floored = True
            while t <= r and floored:
                q = [o[0] - dx * t, o[1] - dy * t, o[2] - 36.0 + 2.0]
                floored = pt.down(q, 22.0, 1.0) is not None
                t += 16.0
            if floored:
                return r - 8.0 >= 8.0
        r -= 8.0
    return False


def brain_fly(hs, hd, b, o0, yaw, speed, duck, land, side=0.0, dyaw=0.0, dspeed=0.0, grav=800.0):
    """cs_bot_ls_jumps.cpp Fly: the flight from the takeoff (a unit under the file's), side units off the line, 0.02 s
    steps, one hull trace a step, ducked from 0.1 s; landed on a floor (normal z 0.7+, falling) in the far area's box
    (+-8, feet within 24 of its floor); with --lenient also within 48 of the landing (the brain before ls34-jumps 2026-12-27)"""
    y = math.radians(yaw + dyaw)
    dx, dy = math.cos(y), math.sin(y)
    o = [o0[0] - dy * side, o0[1] + dx * side, o0[2] - 1.0]
    v = [dx * (speed + dspeed), dy * (speed + dspeed), JUMPV]
    if hs.solid_at(o):
        return False
    ducked = False; t = 0.0
    for _ in range(100 if grav >= 800 else int(100 * 1.5 * (800.0 / grav) ** 0.5)):
        if duck and not ducked and t >= 0.1 - 1e-6:
            ducked = True
        v[2] -= grav / 2 * 0.02
        e = [o[i] + v[i] * 0.02 for i in range(3)]
        frac, end, n, alls, starts = (hd if ducked else hs).trace(o, e)
        if alls:
            return False
        o = list(end)
        v[2] -= grav / 2 * 0.02
        if frac < 1.0:
            if n[2] >= 0.7 and v[2] <= 0.0:
                feet = o[2] - (18.0 if ducked else 36.0)
                inb = b['x0'] - 8 < o[0] < b['x1'] + 8 and b['y0'] - 8 < o[1] < b['y1'] + 8 and abs(feet - area_z(b, o[0], o[1])) < 24
                if inb and STRICT:
                    inb = margin_clear(hd if ducked else hs, o, b)
                # (on the far area only, as the brain now checks: "within 48 of the landing" took flights that came down short)
                return inb if STRICT else (inb or (math.hypot(o[0] - land[0], o[1] - land[1]) < 48 and abs(feet - area_z(b, land[0], land[1])) < 24))
            back = v[0] * n[0] + v[1] * n[1] + v[2] * n[2]
            v = [v[i] - n[i] * back for i in range(3)]
        t += 0.02
    return False


def brain_keeps(hs, hd, pt, a, b, o, yaw, speed, duck, run, land, grav=800.0):
    """What the brain's check at map load keeps (Load's area test, RunUp, Fly from the takeoff and 4 either side)"""
    if box_gap_pt(a, o) > 24 or box_gap_pt(b, land) > 24 or abs(area_z(a, o[0], o[1]) + 37.0 - o[2]) > 30:
        return False
    return brain_runup(hs, pt, o, yaw, run) and all(brain_fly(hs, hd, b, o, yaw, speed, duck, land, s, grav=grav) for s in (0.0, -4.0, 4.0))


def box_gap_pt(a, p):
    dx = max(0.0, a['x0'] - p[0], p[0] - a['x1'])
    dy = max(0.0, a['y0'] - p[1], p[1] - a['y1'])
    return math.hypot(dx, dy)


def under(pt, o, land):
    """The game's jump_under / Under(): the deepest floor under the flight line below the takeoff's feet (2000: none
    within 1000)"""
    deep = 0.0
    for k in range(1, 8):
        f = k / 8.0
        p = [o[0] + (land[0] - o[0]) * f, o[1] + (land[1] - o[1]) * f, o[2]]
        z = pt.down(p, 1036.0)
        deep = max(deep, 2000.0 if z is None else z - 36.0)
    return deep


def find_for(args):
    path_bsp, areas, pairs = args
    hs = Hull(path_bsp, 1); hd = Hull(path_bsp, 3)
    pt = None if OLD else Point(path_bsp)
    byid = {a['id']: a for a in areas}
    out = []
    stats = {'tried': 0, 'flew': 0, 'brain_drop': 0, 'side_saved': 0}
    rnd = random.Random(1)
    for ai, bi in pairs:
        a = byid[ai]; b = byid[bi]
        # (from a's edge nearest b, toward a point 24 into b)
        bx = min(max(a['cx'], b['x0']), b['x1']); by = min(max(a['cy'], b['y0']), b['y1'])
        ax = min(max(bx, a['x0']), a['x1']); ay = min(max(by, a['y0']), a['y1'])
        tx = min(max(bx + (b['cx'] - bx) * 0.3, b['x0'] + 8), b['x1'] - 8) if b['x1'] - b['x0'] > 16 else b['cx']
        ty = min(max(by + (b['cy'] - by) * 0.3, b['y0'] + 8), b['y1'] - 8) if b['y1'] - b['y0'] > 16 else b['cy']
        yaw = math.degrees(math.atan2(ty - ay, tx - ax))
        # (4 back from a's edge, on it)
        ax -= math.cos(math.radians(yaw)) * 4; ay -= math.sin(math.radians(yaw)) * 4
        stats['tried'] += 1
        # (a takeoff too tight for the brain's side flights: a little along the edge, staying on a)
        shifts = (0.0,) if OLD else (0.0, 8.0, -8.0, 16.0, -16.0)
        flew = False
        for sh in shifts:
            sx = ax - math.sin(math.radians(yaw)) * sh; sy = ay + math.cos(math.radians(yaw)) * sh
            if sh and not (a['x0'] <= sx <= a['x1'] and a['y0'] <= sy <= a['y1']):
                continue
            az = area_z(a, sx, sy)
            o = [sx, sy, az + 37.0]
            if hs.solid_at(o):
                continue
            link = None
            for gfac, grav, kinds, up, across in PASSES:
                if link or b['cz'] - a['cz'] > up or gap(a, b) > across:
                    continue
                for kind, speed, duck, runup in kinds:
                    ok, end, feet, deadly = try_jump(hs, hd, a, b, o, yaw, speed, duck, grav=grav)
                    if not ok:
                        continue
                    if not floored_runup(hs, o, yaw, runup):
                        continue
                    wins = 0; worst = 0.0
                    for k in range(10):
                        n = (rnd.uniform(-2.5, 2.5), rnd.uniform(-6, 6), rnd.uniform(-4, 4), rnd.uniform(-0.05, 0.05))
                        ok2, e2, f2, dl = try_jump(hs, hd, a, b, o, yaw, speed, duck, n, grav=grav)
                        if ok2:
                            wins += 1
                        else:
                            worst = max(worst, 9999.0 if dl else (az - f2))
                    if wins < 8:
                        continue
                    flew = True
                    if not OLD and not brain_keeps(hs, hd, pt, a, b, o, yaw, speed, duck, runup, end, grav=grav):
                        continue
                    if not OLD and worst < 9999.0:
                        worst = max(worst, under(pt, o, end))
                    link = (a['id'], b['id'], kind, round(o[0], 1), round(o[1], 1), round(o[2], 1), round(yaw, 1), speed,
                            1 if duck else 0, runup, wins, round(worst, 1), round(end[0], 1), round(end[1], 1), round(end[2], 1))
                    if ZOMBIE or SCOUTZ:
                        link += ('%.2f' % gfac,)
                    break
            if link:
                out.append(link)
                stats['flew'] += 1
                stats['side_saved'] += sh != 0.0
                break
        else:
            if flew:
                stats['flew'] += 1; stats['brain_drop'] += 1
    return out, stats


def main():
    bsp, navp, outp = sys.argv[1:4]
    procs = int(sys.argv[sys.argv.index('--procs') + 1]) if '--procs' in sys.argv else 1
    areas = read_nav(navp)
    byid = {a['id']: a for a in areas}
    pairs = []
    for a in areas:
        for b in areas:
            if a is b or b['id'] in a['links']:
                continue
            g = gap(a, b)
            if g < 16 or g > MAX_GAP or b['cz'] - a['cz'] > MAX_UP or a['cz'] - b['cz'] > 300:
                continue
            w = walk_dist(areas, byid, a, b, max(400.0, 3.0 * g))
            if w < math.inf:
                continue
            pairs.append((a['id'], b['id']))
    print('%s: %d areas, %d pairs to try' % (os.path.basename(bsp), len(areas), len(pairs)), flush=True)
    chunks = [pairs[i::procs] for i in range(procs)]
    if procs > 1:
        import multiprocessing as mp
        with mp.Pool(procs) as pool:
            res = pool.map(find_for, [(bsp, areas, c) for c in chunks])
    else:
        res = [find_for((bsp, areas, pairs))]
    links = sorted(x for r, st in res for x in r)
    st = {k: sum(r[1][k] for r in res) for k in res[0][1]}
    if len(links) > MAX_FILE:
        # (gm_botnav reads 1024: links anyone makes before ones only light classes make, then the cheapest kinds, the
        # surest, the shortest)
        links = sorted(sorted(links, key=lambda x: (-float(x[15]) if len(x) > 15 else -1.0, x[2], -x[10], math.hypot(x[12] - x[3], x[13] - x[4])))[:MAX_FILE])
    import hashlib
    navsha = hashlib.sha256(open(navp, 'rb').read()).hexdigest()
    with open(outp, 'w', newline='\n') as f:
        f.write('# jump links: from to kind x y z yaw speed duck runup wins/10 worstmissfall lx ly lz%s\n' % (' maxgravity' if ZOMBIE or SCOUTZ else ''))
        f.write('# nav sha256 %s\n' % navsha)
        f.write('# jumpfind %s: %d pairs tried, %d flew, %d dropped by the brain check, %d from a takeoff moved along the edge\n'
                % ('1 (old solids)' if OLD else '3 (zombie speeds and gravities)' if ZOMBIE else '3 (Scoutz gravity 210)' if SCOUTZ else '2', st['tried'], st['flew'], st['brain_drop'], st['side_saved']))
        for x in links:
            f.write(' '.join(str(v) for v in x) + '\n')
    kinds = {}
    for x in links:
        kinds[x[2]] = kinds.get(x[2], 0) + 1
    print('%d links (by kind %s); %s' % (len(links), kinds, st), flush=True)


if __name__ == '__main__':
    main()
