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

Output (.jmp, text, one link a line; # comments):
  <from area id> <to area id> <kind 1 jump|2 duck|3 long|4 count> <x> <y> <z: standing origin at takeoff> <yaw>
  <speed> <duck 0/1> <run-up> <successes of 10> <worst miss fall (9999: none landed)> <landing x> <y> <z>
"""
import math, os, random, struct, sys, re, heapq
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import surfsim as S

JUMPV = math.sqrt(2 * 800.0 * 45.0)
KINDS = [(1, 250.0, False, 40.0), (2, 250.0, True, 40.0), (3, 275.0, True, 120.0), (4, 295.0, True, 160.0)]
SOLID = ('func_wall', 'func_wall_toggle', 'func_conveyor', 'func_train', 'func_plat', 'func_tracktrain', 'func_rotating',
         'func_pushable', 'func_guntarget')        # (Hide and Seek takes doors and breakables out)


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
        for e in re.findall(r'\{[^{}]*\}', ents):
            kv = dict(re.findall(r'"([^"]+)" "([^"]*)"', e))
            if kv.get('classname') in SOLID and kv.get('model', '').startswith('*'):
                mi = int(kv['model'][1:])
                head = struct.unpack_from('<4i', d, mo + mi * 64 + 36)[hull]
                og = [float(v) for v in kv.get('origin', '0 0 0').split()]
                b = mbox[mi]
                self.solids.append((head, og, [b[0] + og[0] - 16, b[1] + og[1] - 16, b[2] + og[2] - half,
                                               b[3] + og[0] + 16, b[4] + og[1] + 16, b[5] + og[2] + half]))

    def solid_at(self, p):
        return self.contents(self.head, p) == -2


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


def fly(hs, hd, o, v, duck_at, secs=2.0):
    """A jump's flight from origin o with velocity v (standing hull), ducked from duck_at s (None: not). Returns
    (landed, origin, feet z, ducked, hit something deadly)"""
    p = S.Player(hs, o, 0.0); p.v = list(v); p.onground = False
    ducked = False; t = 0.0
    while t < secs:
        if duck_at is not None and not ducked and t >= duck_at:
            p.h = hd; ducked = True       # (in the air the hull shrinks around the origin: the feet come up 18)
        p.v[2] -= S.GRAV * 0.5 * S.DT
        p.fly_move()
        p.h.trace  # noqa
        # (on the ground: a floor under it, moving down)
        if p.v[2] <= 0:
            frac, end, n, alls, starts = p.h.trace(p.o, [p.o[0], p.o[1], p.o[2] - 2])
            if frac < 1.0 and n[2] >= 0.7 and not starts:
                feet = end[2] - (18 if ducked else 36)
                return True, end, feet, ducked, False
        p.v[2] -= S.GRAV * 0.5 * S.DT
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


def try_jump(hs, hd, a, b, o, yaw, speed, duck, noise=None):
    if noise:
        yaw += noise[0]; speed += noise[1]
        o = [o[0] - math.sin(math.radians(yaw)) * noise[2], o[1] + math.cos(math.radians(yaw)) * noise[2], o[2]]
    v = [math.cos(math.radians(yaw)) * speed, math.sin(math.radians(yaw)) * speed, JUMPV]
    duck_at = (0.1 + (noise[3] if noise else 0.0)) if duck else None
    landed, end, feet, ducked, deadly = fly(hs, hd, o, v, duck_at)
    inb = landed and b['x0'] - 8 <= end[0] <= b['x1'] + 8 and b['y0'] - 8 <= end[1] <= b['y1'] + 8 \
        and abs(feet - area_z(b, end[0], end[1])) < 24
    return inb, end, feet, deadly


def find_for(args):
    path_bsp, areas, pairs = args
    hs = Hull(path_bsp, 1); hd = Hull(path_bsp, 3)
    byid = {a['id']: a for a in areas}
    out = []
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
        az = area_z(a, ax, ay)
        o = [ax, ay, az + 37.0]
        if hs.solid_at(o):
            continue
        for kind, speed, duck, runup in KINDS:
            ok, end, feet, deadly = try_jump(hs, hd, a, b, o, yaw, speed, duck)
            if not ok:
                continue
            if not floored_runup(hs, o, yaw, runup):
                continue
            wins = 0; worst = 0.0
            for k in range(10):
                n = (rnd.uniform(-2.5, 2.5), rnd.uniform(-6, 6), rnd.uniform(-4, 4), rnd.uniform(-0.05, 0.05))
                ok2, e2, f2, dl = try_jump(hs, hd, a, b, o, yaw, speed, duck, n)
                if ok2:
                    wins += 1
                else:
                    worst = max(worst, 9999.0 if dl else (az - f2))
            if wins >= 8:
                out.append((a['id'], b['id'], kind, round(o[0], 1), round(o[1], 1), round(o[2], 1), round(yaw, 1), speed,
                            1 if duck else 0, runup, wins, round(worst, 1), round(end[0], 1), round(end[1], 1), round(end[2], 1)))
                break
    return out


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
            if g < 16 or g > 300 or b['cz'] - a['cz'] > 60 or a['cz'] - b['cz'] > 300:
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
    links = sorted(x for r in res for x in r)
    with open(outp, 'w') as f:
        f.write('# jump links: from to kind x y z yaw speed duck runup wins/10 worstmissfall lx ly lz\n')
        for x in links:
            f.write(' '.join(str(v) for v in x) + '\n')
    kinds = {}
    for x in links:
        kinds[x[2]] = kinds.get(x[2], 0) + 1
    print('%d links (by kind %s)' % (len(links), kinds), flush=True)


if __name__ == '__main__':
    main()
