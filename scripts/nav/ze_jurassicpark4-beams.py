#!/usr/bin/env python3
"""ze_jurassicpark4's bot nav: the two beams over the canyon pool as one chain of areas each.

The learner left both beams in scraps (25 units wide, corners touching, gaps between): no way over
beam 1 at all, so every path north went down into the pool, whose only way out is one ladder back
to the side it came from. Everyone ended up in the pit.

  ze_jurassicpark4-beams.py <in.nav> <out.nav>

The scraps' areas are kept (same ids), laid end to end along each beam's middle, narrower than the
beam, with three new ones where beam 1 had none; linked to each other and to the rock and ledges
at the ends, both ways, and to nothing else (no links off the side into the pool). They're marked
"precise" and "no jump". Beam middles measured from the BSP with a standing player's hull (beam 1 is
64 units across for a player's middle, beam 2 88). The map knowledge (.lsv) is made anew after this.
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
