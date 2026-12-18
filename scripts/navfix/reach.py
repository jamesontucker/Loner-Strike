# reach.py <map.bsp> <nav>...: areas reached from the spawns by each nav's links, its impossible links (navlinks.py 'none')
# left out - how much of the map the bots can walk to
import sys, os, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from navbsp import Bsp, read_nav, closest_on
from navlinks import classify
bsp = Bsp(sys.argv[1])
spawns = [tuple(float(v) for v in e['origin'].split()) for e in bsp.ents if e.get('classname') in ('info_player_start', 'info_player_deathmatch') and e.get('origin')]
for p in sys.argv[2:]:
    _, nav, recs = classify(p, sys.argv[1])
    A = nav['areas']; bad = {(r['src'], r['dst']) for r in recs if r['kind'] == 'none'}
    # (the nav's ladders aren't in the file: the game builds them at load from the func_ladders, joining the areas at their
    # foot and top - every area by a ladder taken as joined to every other by it)
    lad = {}
    for e in bsp.ents:
        if e.get('classname') == 'func_ladder' and bsp.ent_box(e):
            lo, hi = bsp.ent_box(e)
            # (the game's BuildLadders takes the area at the ladder's foot and the ones off its top, a step or two out)
            by = [a['id'] for a in A.values() if a['lo'][0] - 64 <= hi[0] and lo[0] <= a['hi'][0] + 64 and a['lo'][1] - 64 <= hi[1]
                  and lo[1] <= a['hi'][1] + 64 and lo[2] - 64 <= max(a['zs']) and min(a['zs']) <= hi[2] + 64]
            for i in by: lad.setdefault(i, set()).update(by)
    seen = set(); st = []
    for s in spawns:
        best = min(A.values(), key=lambda a: sum((u - v) ** 2 for u, v in zip(closest_on(a, (s[0], s[1], s[2] - 36)), (s[0], s[1], s[2] - 36))))
        if best['id'] not in seen: seen.add(best['id']); st.append(best['id'])
    while st:
        x = st.pop()
        for y in list(A[x]['con']) + list(lad.get(x, ())):
            if y in A and y not in seen and (x, y) not in bad: seen.add(y); st.append(y)
    print(os.path.basename(p), 'areas', len(A), 'reached from the spawns', len(seen), 'impossible links', len(bad))
