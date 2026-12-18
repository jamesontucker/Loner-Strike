# navlinks.py <nav> <bsp> [--pairs out.txt] [--json out.json] [--list N]
# Sorts a nav's links that go up more than a player gets (the target's lowest corner more than 66 over the source's highest:
# no part of the target within a crouch-jump of any part of the source) by what can make the move:
#   ladder    a func_ladder by either end (the learner climbed it)
#   teleport  the source area by a trigger_teleport (the learner walked into it and came out there)
#   push      the source area by a trigger_push (pushed up)
#   mover     a lift, door, platform, train or vehicle whose travel takes in both ends (ridden up)
#   water     the source end under water that comes up to within 30 of the target's floor (swum up and climbed out)
#   navz      the nav's heights are off: a player's hull set down at each end stands within a crouch-jump (a grate, a slope)
#   boost     (ze_ maps only) up to 132: a player off a teammate's head - the Zombie Escape brain's boost skill takes these
#   none      nothing a player's body does: the learner's impossible link
# and links down more than a fall that kills from full health (756): fall-water, fall-teleport, fall-ladder, fall-mover, or
# fall-deadly (reported, not taken out by clean.py)
# --pairs writes the 'none' links (from to, a line) for unlink.py; boost ones with --with-boost too.
import sys, os, json, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from navbsp import read_nav, Bsp, closest_on, area_z

JUMP = 63.0        # a person's crouch-jump (the brain's JumpCrouchHeight is 58; 63 with the tuck)
CORNER = 66.0      # the cut used throughout: lowest target corner over highest source corner
BOOST = 132.0      # a standing base plus a crouch-jump (ZE's boost cap)
FALL = 756.0       # a fall that kills from full health (PLAYER_FATAL_FALL_SPEED 1100: 1100^2 / (2 * 800))

def touches(a, box, m=24.0, zm=80.0):
    lo, hi = box
    return (a['lo'][0] - m <= hi[0] and lo[0] <= a['hi'][0] + m and a['lo'][1] - m <= hi[1] and lo[1] <= a['hi'][1] + m
            and min(a['zs']) - zm <= hi[2] and lo[2] <= max(a['zs']) + zm)

def movers(bsp):
    # swept boxes of everything that carries a player: lifts, doors, platforms, trains, vehicles
    out = []
    byname = {}
    for e in bsp.ents:
        if e.get('targetname'): byname.setdefault(e['targetname'], []).append(e)
    for e in bsp.ents:
        cls = e.get('classname', '')
        box = bsp.ent_box(e)
        if not box: continue
        lo, hi = list(box[0]), list(box[1])
        size = [hi[k] - lo[k] for k in range(3)]
        # (a crusher carries nobody: ze_mario_tower_lg's 'trampa_mario', a func_door with dmg 9999, stood beside learned links
        # 760 up)
        if float(e.get('dmg', 0) or 0) >= 100: continue
        if cls in ('func_door', 'func_door_rotating'):
            ang = [float(x) for x in e.get('angles', '0 0 0').split()[:3]] if e.get('angles') else [0, float(e.get('angle', 0) or 0), 0]
            if cls == 'func_door_rotating':
                out.append((cls, lo, hi)); continue
            if ang[1] == -1: md = (0, 0, 1)
            elif ang[1] == -2: md = (0, 0, -1)
            else:
                y = math.radians(ang[1]); p = math.radians(ang[0])
                md = (math.cos(y) * math.cos(p), math.sin(y) * math.cos(p), -math.sin(p))
            lip = float(e.get('lip', 0) or 0)
            travel = abs(md[0] * size[0]) + abs(md[1] * size[1]) + abs(md[2] * size[2]) - lip
            sf = int(e.get('spawnflags', 0) or 0)
            sgn = -1 if sf & 1 else 1   # (starts open: travels back)
            mv = [md[k] * travel * sgn for k in range(3)]
            out.append((cls, [min(lo[k], lo[k] + mv[k]) for k in range(3)], [max(hi[k], hi[k] + mv[k]) for k in range(3)]))
        elif cls in ('func_plat', 'func_platrot'):
            h = float(e.get('height', 0) or 0) or (size[2] - 8)
            out.append((cls, [lo[0], lo[1], lo[2] - h], hi))
        elif cls in ('func_train', 'func_tracktrain'):
            pts = []; t = e.get('target', ''); seen = set()
            while t and t not in seen and t in byname:
                seen.add(t); pc = byname[t][0]
                if pc.get('origin'): pts.append([float(x) for x in pc['origin'].split()[:3]])
                t = pc.get('target', '')
            lo2, hi2 = lo[:], hi[:]
            for p in pts:
                for k in range(3):
                    lo2[k] = min(lo2[k], p[k] - size[k] / 2 - (size[2] if k == 2 else 0)); hi2[k] = max(hi2[k], p[k] + size[k] / 2 + (size[2] if k == 2 else 0))
            out.append((cls, lo2, hi2))
        elif cls in ('func_vehicle', 'func_pushable'):
            out.append((cls, [lo[0] - 200, lo[1] - 200, lo[2]], [hi[0] + 200, hi[1] + 200, hi[2] + 200]))
    return out

def grid_in(area, inset=16.0, step=8.0):
    x0, y0 = area['lo']; x1, y1 = area['hi']
    ix = min(inset, (x1 - x0) / 2); iy = min(inset, (y1 - y0) / 2)
    xs = [x0 + ix]; ys = [y0 + iy]
    while xs[-1] + step <= x1 - ix: xs.append(xs[-1] + step)
    while ys[-1] + step <= y1 - iy: ys.append(ys[-1] + step)
    return [(x, y) for x in xs for y in ys]

def rect_dist(p, area, pad=0.0):
    dx = max(area['lo'][0] - pad - p[0], 0, p[0] - area['hi'][0] - pad)
    dy = max(area['lo'][1] - pad - p[1], 0, p[1] - area['hi'][1] - pad)
    return math.hypot(dx, dy)

def floor_spot(bsp, area, other, toward=None, tries=10):
    # the floor a player's hull stands on in this area, at the spots nearest the other area (not under it) or a point
    pts = grid_in(area)
    if other is not None:
        free = [p for p in pts if rect_dist(p, other, 16.0) > 0]
        pts = free or pts
        pts.sort(key=lambda p: rect_dist(p, other))
    else:
        pts.sort(key=lambda p: math.dist(p, toward[:2]))
    for q in pts[:tries]:
        z = area_z(area, *q)
        for h in (1, 3):
            f = bsp.hull_floor(q[0], q[1], z + 8, z - 40, h)
            if f is not None and abs(f - z) <= 24: return f, q
    return None, (pts[0] if pts else None)

def classify(navp, bspp, ze=None):
    nav = read_nav(navp); A = nav['areas']; bsp = Bsp(bspp)
    mapname = os.path.basename(navp)[:-4]
    if ze is None: ze = mapname.lower().startswith('ze_')
    boxes = {k: [] for k in ('trigger_teleport', 'func_ladder', 'trigger_push', 'func_water')}
    for e in bsp.ents:
        c = e.get('classname', '')
        if c in boxes:
            b = bsp.ent_box(e)
            if b: boxes[c].append(b)
    mv = movers(bsp)
    def wet(p):
        if bsp.contents(p) in (-3, -4, -5): return True
        for lo, hi in boxes['func_water']:
            if lo[0] < p[0] < hi[0] and lo[1] < p[1] < hi[1] and lo[2] < p[2] < hi[2]: return True
        return False
    out = []
    for a in A.values():
        for b_id, d in zip(a['con'], a['dirs']):
            b = A.get(b_id)
            if not b: continue
            corner = min(b['zs']) - max(a['zs'])
            drop = min(a['zs']) - max(b['zs'])
            if drop > FALL:
                # (a fall that kills from full health - unless it ends in water, a teleport catches it, or a ladder or a
                # lift takes the body down)
                rec = dict(src=a['id'], dst=b_id, rise=-round(drop), pa=[round(v) for v in a['c']], pb=[round(v) for v in b['c']])
                land = closest_on(b, a['c'])
                kind = None
                if wet((land[0], land[1], land[2] + 8)) or wet((b['c'][0], b['c'][1], b['c'][2] + 8)): kind = 'fall-water'
                elif any(touches(a, t, 24, drop + 80) or touches(b, t, 24, 80) for t in boxes['trigger_teleport']): kind = 'fall-teleport'
                elif any(touches(a, l) or touches(b, l) for l in boxes['func_ladder']): kind = 'fall-ladder'
                elif any(touches(a, (lo, hi), 32, 40) and touches(b, (lo, hi), 32, 40) for _, lo, hi in mv): kind = 'fall-mover'
                rec['kind'] = kind or 'fall-deadly'
                out.append(rec)
                continue
            if corner <= CORNER: continue
            pa = closest_on(a, b['c']); pb = closest_on(b, pa)
            rec = dict(src=a['id'], dst=b_id, rise=round(corner), pa=[round(v) for v in pa], pb=[round(v) for v in pb])
            # (where a player stands at each end: spots on the source not under the target (a platform on a big floor area),
            # nearest the target, then spots on the target nearest that; each where a hull dropped from just over the nav's
            # height comes to rest within 24 of it - a hull at an area's very edge can overlap the wall it runs up to)
            fa, qa = floor_spot(bsp, a, b)
            fb, qb = floor_spot(bsp, b, None, toward=qa if qa else a['c'])
            za = area_z(a, *(qa or pa[:2])); zb = area_z(b, *(qb or pb[:2]))
            qa = qa or pa[:2]; qb = qb or pb[:2]
            if fa is None or fb is None: rec['unsure'] = 1
            fa_ = fa if fa is not None else za; fb_ = fb if fb is not None else zb
            rec['hull_rise'] = round(fb_ - fa_)
            kind = None
            # (a ladder by the near area - where you get on it - that spans the climb (jail_rehab's floor under its cage wall, 200 off the cage ladder, was linked up to the cage; the game's own nav ladders, built at load, take the bots up a ladder anyway): its foot within a player's reach over the near area's floor (a standing hull is 72 tall, and a jump), its top near the far one's -
            # not a ladder that starts at the far floor and goes on up, zm_deko2's at (-2130 -708), which a learned link
            # 312 up from the floor under that floor stood beside)
            if any(touches(a, l, 40) and l[0][2] <= max(a['zs']) + 110 and l[1][2] >= min(b['zs']) - 64 for l in boxes['func_ladder']): kind = 'ladder'
            elif any(touches(a, t) for t in boxes['trigger_teleport']): kind = 'teleport'
            elif any(touches(a, t) for t in boxes['trigger_push']): kind = 'push'
            else:
                for cls, lo, hi in mv:
                    if touches(a, (lo, hi), 32, 40) and touches(b, (lo, hi), 32, 40):
                        kind = 'mover'; rec['mover'] = cls; break
            if not kind:
                # (swum up: water (slime, lava) over the source end, and a player at its surface climbs out onto a floor up to
                # about 36 over it - PM_CheckWaterJump: a wall at the waist (8 over the origin, at the surface: a face just under
                # or just over the water - a grate's bar over a pool counts), clear at the head - or the target end wet too;
                # 40 taken, a func_water's top being its surface give or take a few units)
                if wet((qa[0], qa[1], fa_ + 8)):
                    s = fa_ + 8
                    while s < fb_ + 40 and wet((qa[0], qa[1], s + 1)): s += 1
                    mid = ((qa[0] + qb[0]) / 2, (qa[1] + qb[1]) / 2)
                    while s < fb_ + 40 and wet((mid[0], mid[1], s + 1)): s += 1
                    rec['surface'] = round(s)
                    # (and a face under the target's edge to climb out against, as the brain's check: the ledge solid down to
                    # under the surface at the target's spot or just in from it; a deck over the water on posts -
                    # ze_jurassicpark4's pier - has none, and nobody gets back on it)
                    ins = [qb] + [(qb[0] + ox, qb[1] + oy) for ox, oy in ((8, 0), (-8, 0), (0, 8), (0, -8), (16, 0), (-16, 0), (0, 16), (0, -16))]
                    face = any(bsp.solid_any((q[0], q[1], z)) for q in ins for z in (s - 6, s + 8))
                    if not face:
                        # (or a face between: the line from the near spot toward the far one meets something solid at the waist
                        # - a grate's bar, a beam, as the brain's own check traces: ze_blackmesa_cave's pool under its grate)
                        dx, dy = qb[0] - qa[0], qb[1] - qa[1]; L = math.hypot(dx, dy) or 1.0
                        face = any(bsp.solid_any((qa[0] + dx / L * t, qa[1] + dy / L * t, z)) for t in range(0, 81, 4) for z in (s - 6, s + 8))
                    if wet((qb[0], qb[1], fb_ + 8)) or (fb_ <= s + 40 and face): kind = 'water'
            if not kind and fb_ - fa_ <= JUMP + 1: kind = 'navz'
            if not kind and ze and fb_ - fa_ <= BOOST: kind = 'boost'
            rec['kind'] = kind or 'none'
            out.append(rec)
    return mapname, nav, out

if __name__ == '__main__':
    args = sys.argv[1:]
    opt = {}
    pos = []
    i = 0
    while i < len(args):
        if args[i].startswith('--'):
            if args[i] == '--with-boost': opt['with-boost'] = True; i += 1; continue
            opt[args[i][2:]] = args[i + 1]; i += 2
        else: pos.append(args[i]); i += 1
    name, nav, recs = classify(pos[0], pos[1])
    k = {}
    for r in recs: k[r['kind']] = k.get(r['kind'], 0) + 1
    print(name, 'areas', len(nav['areas']), 'links', sum(len(a['con']) for a in nav['areas'].values()), 'up>66', sum(1 for r in recs if r['rise'] > 0), json.dumps(k, sort_keys=True))
    if 'pairs' in opt:
        drop = [r for r in recs if r['kind'] == 'none' or (opt.get('with-boost') and r['kind'] == 'boost')]
        open(opt['pairs'], 'w').write(''.join('%d %d\n' % (r['src'], r['dst']) for r in drop))
    if 'json' in opt:
        json.dump(recs, open(opt['json'], 'w'))
    for r in sorted(recs, key=lambda r: -r['rise'])[:int(opt.get('list', 0))]:
        print(' ', r)
