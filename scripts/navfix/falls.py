# falls.py <nav> <bsp>: each link down a fall that kills from full health with nothing to catch it (navlinks.py 'fall-deadly'),
# and what is at its landing: a trigger_hurt that is on from the start or one a trap button turns on there (a fall into a
# trap: deliberate - a deathrun trap, a ZE suicide pit), or a floor the map walks on (how many links lead in and out: the
# learner's mistake). A hurt as big as the map (a round's end kill) is no trap.
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from navlinks import classify
from navbsp import Bsp
name, nav, recs = classify(sys.argv[1], sys.argv[2]); A = nav['areas']; bsp = Bsp(sys.argv[2])
wlo = [min(a['lo'][0] for a in A.values()), min(a['lo'][1] for a in A.values())]; whi = [max(a['hi'][0] for a in A.values()), max(a['hi'][1] for a in A.values())]
hurts = []
for e in bsp.ents:
    if e.get('classname') != 'trigger_hurt' or not bsp.ent_box(e): continue
    lo, hi = bsp.ent_box(e)
    mapwide = (hi[0] - lo[0]) * (hi[1] - lo[1]) > 0.5 * (whi[0] - wlo[0]) * (whi[1] - wlo[1])
    hurts.append((e.get('targetname', ''), float(e.get('dmg', 0) or 0), int(e.get('spawnflags', 0) or 0), lo, hi, mapwide))
inn = {}
for a in A.values():
    for b in a['con']: inn[b] = inn.get(b, 0) + 1
n = {'mistake': 0, 'deliberate': 0}
for r in recs:
    if r['kind'] != 'fall-deadly': continue
    b = A[r['dst']]; c = b['c']
    at = [h for h in hurts if h[3][0] - 16 <= c[0] <= h[4][0] + 16 and h[3][1] - 16 <= c[1] <= h[4][1] + 16 and h[3][2] - 40 <= c[2] + 36 <= h[4][2] + 40]
    trap = [h for h in at if not h[5] and h[1] >= 50]
    v = 'deliberate' if trap else 'mistake'
    n[v] += 1
    print('%s #%d (%.0f %.0f %.0f) -> #%d (%.0f %.0f %.0f) %d down: %s - landing %s, %d links in, %d out' % (name, r['src'], *A[r['src']]['c'], r['dst'], *c, -r['rise'], v,
          ('in ' + ', '.join('%s dmg %.0f%s' % (h[0] or 'hurt', h[1], ' (map-wide)' if h[5] else '') for h in at)) if at else 'on no hurt', inn.get(r['dst'], 0), len(b['con'])))
print(name, n)
