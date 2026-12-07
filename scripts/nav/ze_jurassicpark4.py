#!/usr/bin/env python3
"""ze_jurassicpark4's bot nav, mended by hand. Run on the learned nav:

  ze_jurassicpark4.py <in.nav> <out.nav>

1. The two beams over the canyon pool, one chain of areas each. The learner left both in scraps (25 units
   wide, corners touching, gaps between): no way over beam 1 at all, so every path north went down into the
   pool, whose only way out is one ladder back to the side it came from. Everyone ended up in the pit. The
   scraps' areas are kept (same ids), laid end to end along each beam's middle, narrower than the beam, with
   new ones where beam 1 had none, linked to each other and the ends only (no links off the side). They're
   marked "precise" and "no jump": the bot brain walks those down the middle (bot_ls_ze_beam).
2. The hole under the rail onto the bridge (24 units wide for a crouched player's middle, x 1254-1278): two
   areas of the same kind, crouched.
3. The rock steps up to the bridge (-576, -528, -480, -448, then -400, -352), each a jump: where they really
   are, linked one to the next.
4. Links up anything higher than a crouch-jump taken out (not out of the river, where a player swims up): bots
   ran at those walls, and boosted each other up them, for minutes. The ones through the bridge's wall too.

Places measured from the BSP with a player's hull. The map knowledge (.lsv) is made anew after this.
"""
import struct, sys

PRECISE, NO_JUMP = 4, 8
N, EAST, S, W = range(4)


def parse(nav):
    p = 0

    def u(f):
        nonlocal p
        v = struct.unpack_from('<' + f, nav, p)
        p += struct.calcsize('<' + f)
        return v
    magic, ver = u('II')
    assert magic == 0xFEEDFACE and ver == 5
    u('I')
    for _ in range(u('H')[0]):
        n, = u('H')
        p += n
    count_at = p
    recs = []
    for _ in range(u('I')[0]):
        aid, attr = u('IB')
        box = u('8f')
        dirs = []
        for _ in range(4):
            n, = u('I')
            dirs.append(list(u('%dI' % n)))
        tail_at = p
        n, = u('B')
        p += n * 17
        n, = u('B')
        p += n * 14
        n, = u('I')
        for _ in range(n):
            p += 10
            k, = u('B')
            p += k * 5
        place, = u('H')
        recs.append(dict(id=aid, attr=attr, box=box, dirs=dirs, tail=nav[tail_at:p], place=place))
    assert p == len(nav)
    return nav[:count_at], recs


def main():
    head, recs = parse(open(sys.argv[1], 'rb').read())
    by = {r['id']: r for r in recs}
    nxt = max(by) + 1
    place = by[471]['place']
    chains = [
        # ids (None: a new area) south ledge to rock, y from, y to, the middle's x at y, the floor at y, half width, ends
        dict(ids=[913, None, 912, None, 911, None], y0=-875.0, y1=-425.0, x=lambda y: 2896.0 - 0.17 * (y + 880.0),
             z=lambda y: -570.5 - 10.0 * (y + 875.0) / 415.0, half=20.0, start=[1722, 1737], end=[1686, 1693]),
        # rock to north ledge
        dict(ids=[1680, 961, 960, 959, 958, 1679, 910, 1314, 914, 1359, 3127], y0=-200.0, y1=250.0,
             x=lambda y: 2916.0 + 0.677 * (y + 152.0), z=lambda y: -581.0 + 14.0 * (y + 200.0) / 450.0, half=24.0,
             start=[1688], end=[1313]),
    ]
    mine = set()
    for c in chains:
        for i, aid in enumerate(c['ids']):
            if aid is None:
                aid = c['ids'][i] = nxt
                nxt += 1
                r = dict(id=aid, attr=0, box=None, dirs=None, tail=struct.pack('<BBIH', 0, 0, 0, place), place=place)
                recs.append(r)
                by[aid] = r
            mine.add(aid)
    # nothing else leads onto a beam, nor off it
    for r in recs:
        r['dirs'] = [[], [], [], []] if r['id'] in mine else [[j for j in d if j not in mine] for d in r['dirs']]
    for c in chains:
        n = len(c['ids'])
        step = (c['y1'] - c['y0']) / n
        for i, aid in enumerate(c['ids']):
            a, b = c['y0'] + i * step, c['y0'] + (i + 1) * step
            m = c['x']((a + b) / 2)
            za, zb = c['z'](a), c['z'](b)
            r = by[aid]
            r['box'] = (m - c['half'], a, za, m + c['half'], b, zb, za, zb)  # (nw corner, se corner, ne z, sw z)
            r['attr'] = PRECISE | NO_JUMP
            # (hiding and approach spots from the scrap: a beam is no place to wait)
            r['tail'] = struct.pack('<BBIH', 0, 0, 0, r['place'])
            before = c['start'] if i == 0 else [c['ids'][i - 1]]
            after = c['end'] if i == n - 1 else [c['ids'][i + 1]]
            r['dirs'][N] = list(before)
            r['dirs'][S] = list(after)
        for o in c['start']:
            by[o]['dirs'][S].append(c['ids'][0])
        for o in c['end']:
            by[o]['dirs'][N].append(c['ids'][-1])
    # the hole under the rail
    def box(aid, x0, y0, x1, y1, z0, z1=None, attr=0):
        z1 = z0 if z1 is None else z1
        by[aid]['box'] = (x0, y0, z0, x1, y1, z1, z0, z1)
        by[aid]['attr'] = attr

    def new(x0, y0, x1, y1, z0, attr=0):
        nonlocal nxt
        r = dict(id=nxt, attr=attr, box=None, dirs=[[], [], [], []], tail=struct.pack('<BBIH', 0, 0, 0, place), place=place)
        recs.append(r)
        by[nxt] = r
        box(nxt, x0, y0, x1, y1, z0, attr=attr)
        nxt += 1
        return nxt - 1

    def cut(a, b):
        by[a]['dirs'] = [[j for j in d if j != b] for d in by[a]['dirs']]

    def link(a, d, b):
        cut(a, b)
        by[a]['dirs'][d].append(b)

    CROUCH = 1
    for r in recs:
        r['dirs'] = [[j for j in d if j not in (3248, 3010)] for d in r['dirs']]
    by[3248]['dirs'] = [[], [], [], []]
    by[3010]['dirs'] = [[], [], [], []]
    cut(691, 3009)
    cut(3009, 691)
    box(3248, 1257, 2286, 1275, 2307, -351.0, attr=CROUCH | PRECISE | NO_JUMP)
    hole = new(1257, 2307, 1275, 2328, -351.0, attr=CROUCH | PRECISE | NO_JUMP)
    box(691, 1234, 2196, 1326, 2286, -351.0)
    box(3009, 1234, 2328, 1300, 2350, -383.0)
    for a, b in ((691, 3248), (3248, hole), (hole, 3009)):
        link(a, S, b)
        link(b, N, a)
    # the step up to it (-448 to -400 to -352)
    box(3010, 1234, 2146, 1280, 2196, -399.0)
    box(850, 1284, 2150, 1325, 2196, -447.0)
    for a, d, b in ((3651, S, 3010), (3010, N, 3651), (850, W, 3010), (3010, EAST, 850), (3010, S, 691), (691, N, 3010)):
        link(a, d, b)
    # the steps at the pile's south end, their real width
    box(3014, 1234, 1625, 1275, 1650, -575.0, -527.0, attr=2)
    box(3013, 1234, 1650, 1275, 1675, -527.0)
    box(3012, 1234, 1675, 1275, 1700, -527.0, -479.0, attr=2)
    # (the bridge's wall)
    for a, b in ((3571, 415), (3571, 3486)):
        cut(a, b)

    # out of the lake onto the pier (y -3072 to -2928, 32 over the water): up at its side, not from under it
    piers = [r['id'] for r in recs if r['box'] and abs(r['box'][2] + 895) < 4 and -3060 < r['box'][1] and r['box'][4] < -2940 and r['box'][0] > -3000 and r['box'][3] < -700]
    ways = 0
    for r in list(recs):
        if not r['box'] or r['box'][2] > -1000:
            continue
        for p in [j for d in r['dirs'] for j in d if j in piers]:
            cut(r['id'], p)
            P, A = by[p]['box'], r['box']
            x0, x1 = max(P[0], A[0]), min(P[3], A[3])
            if x1 - x0 < 60:
                continue
            for y0, y1, d in ((-3135.0, -3094.0, S), (-2906.0, -2865.0, N)):
                if A[1] <= y0 and A[4] >= y1:
                    w = new(x0, y0, x1, y1, A[2] + 1.0)
                    link(r['id'], d, w)
                    link(w, d, p)
                    ways += 1
    print(ways, 'ways up onto the pier')

    # links up what nobody climbs
    def z_at(r, x, y):
        x0, y0, zw, x1, y1, ze, zne, zsw = r['box']
        u, v = (x - x0) / max(1.0, x1 - x0), (y - y0) / max(1.0, y1 - y0)
        return (zw * (1 - u) + zne * u) * (1 - v) + (zsw * (1 - u) + ze * u) * v

    def rise(a, b):
        A, B = a['box'], b['box']
        mx, my = (max(A[0], B[0]) + min(A[3], B[3])) / 2, (max(A[1], B[1]) + min(A[4], B[4])) / 2
        clamp = lambda r: (min(max(mx, r[0]), r[3]), min(max(my, r[1]), r[4]))
        return z_at(b, *clamp(B)) - z_at(a, *clamp(A))
    dropped = 0
    for r in recs:
        lake = r['box'][0] < -700 and r['box'][1] < -1200 and r['box'][2] < -880
        for d in range(4):
            # (out of the lake: what stands no more than a hop over its water)
            keep = [j for j in r['dirs'][d] if j not in by or rise(r, by[j]) <= 62.0 or (lake and by[j]['box'][2] < -890.0)]
            dropped += len(r['dirs'][d]) - len(keep)
            r['dirs'][d] = keep
    print(dropped, 'links up walls taken out')
    out = bytearray(head) + struct.pack('<I', len(recs))
    for r in recs:
        out += struct.pack('<IB8f', r['id'], r['attr'], *r['box'])
        for d in r['dirs']:
            out += struct.pack('<I%dI' % len(d), len(d), *d)
        out += r['tail']
    open(sys.argv[2], 'wb').write(out)
    print(f'{len(recs)} areas, {len(mine)} on the beams')


if __name__ == '__main__':
    main()
