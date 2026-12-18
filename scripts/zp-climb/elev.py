# elev.py <nav> <bsp>: raised nav areas (crate tops, ledges, roofs) and crouch areas; reach from spawns by the nav's links
import sys, re, struct, math
sys.path.insert(0, __file__.rsplit('/',1)[0])
from nav import read_nav, near, reach
A = read_nav(sys.argv[1]); d = open(sys.argv[2],'rb').read(); off,ln = struct.unpack_from('<ii',d,4); e = d[off:off+ln].decode('latin1')
sp = []
for m in re.finditer(r'\{[^}]*\}', e):
    b = m.group(0); c = re.search(r'"classname" "([^"]+)"', b); o = re.search(r'"origin" "([^"]+)"', b)
    if c and o and c.group(1) in ('info_player_start','info_player_deathmatch'): sp.append(tuple(float(v) for v in o.group(1).split()))
R = set()
for s in sp:
    a,_ = near(A,(s[0],s[1],s[2]-36)); R |= reach(A,a['id'])
inc = {k:[] for k in A}
for a in A.values():
    for b in a['con']:
        if b in inc: inc[b].append(a['id'])
def ov(a,b,m=40):
    return a['lo'][0]-m<=b['hi'][0] and b['lo'][0]-m<=a['hi'][0] and a['lo'][1]-m<=b['hi'][1] and b['lo'][1]-m<=a['hi'][1]
print('areas',len(A),'spawns',len(sp),'reached from spawns',len(R),'unreached',len(A)-len(R))
rows=[]
for a in A.values():
    low=[b for b in A.values() if b is not a and ov(a,b) and a['z']-b['z']>=40 and a['z']-b['z']<300]
    if not low: continue
    rise=a['z']-min(b['z'] for b in low)
    ups=[b for b in inc[a['id']] if a['z']-A[b]['z']>20]
    rows.append((a['id'],a['c'],rise,(a['hi'][0]-a['lo'][0])*(a['hi'][1]-a['lo'][1]),a['id'] in R,len(ups),a['attr']))
rows.sort(key=lambda r:-r[2])
for r in rows[:int(sys.argv[3]) if len(sys.argv)>3 else 40]:
    print('raised #%d at %.0f %.0f %.0f rise %.0f size %.0f reached %s ups %d attr %x'%(r[0],r[1][0],r[1][1],r[1][2],r[2],r[3],r[4],r[5],r[6]))
cr=[a for a in A.values() if a['attr']&1]
print('crouch areas',len(cr),'unreached',sum(1 for a in cr if a['id'] not in R))
for a in cr[:30]: print('crouch #%d at %.0f %.0f %.0f reached %s'%(a['id'],*a['c'],a['id'] in R))
