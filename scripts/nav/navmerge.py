"""navmerge.py <py dir> <flood.json> <in.nav> <out.nav> [min spots] [map.bsp]: areas added to a nav (learned or made) where a body
gets to and no area is - linked to the areas around them - everything else in the file kept as it was."""
import sys,json,struct,collections
sys.path.insert(0,sys.argv[1]); import cov_lib as L
F=json.load(open(sys.argv[2])); C=F['cells']; M=F['moves']; G=25
data=open(sys.argv[3],'rb').read(); MIN=int(sys.argv[5]) if len(sys.argv)>5 else 4
# --- read the nav, keeping each area's bytes
p=0
def u(fm):
    global p
    v=struct.unpack_from('<'+fm,data,p); p+=struct.calcsize('<'+fm); return v
magic,ver=u('II'); assert magic==0xFEEDFACE and ver==5,(hex(magic),ver)
(bsz,)=u('I'); (pc,)=u('H')
for _ in range(pc):
    (l,)=u('H'); p+=l
headEnd=p; (na,)=u('I'); A=[]
for _ in range(na):
    s0=p; (i,)=u('I'); (fl,)=u('B'); x1,y1,z1,x2,y2,z2=u('6f'); ne,sw=u('2f'); c0=p; D=[]
    for d in range(4):
        (n,)=u('I'); D.append(list(u('%dI'%n)) if n else [])
    c1=p; (h,)=u('B'); p+=h*17; (a,)=u('B'); p+=a*14; (s,)=u('I')
    for _ in range(s): p+=10; (q,)=u('B'); p+=q*5
    u('H')
    A.append(dict(id=i,fl=fl,lo=(min(x1,x2),min(y1,y2)),hi=(max(x1,x2),max(y1,y2)),zs=(z1,ne,z2,sw),D=D,head=data[s0:c0],rest=data[c1:p]))
tail=data[p:]
R=[dict(id=a['id'],lo=a['lo'],hi=a['hi'],zs=a['zs']) for a in A]
idx=L.Index(R)
# --- the spots nobody's nav reaches
un=[i for i,c in enumerate(C) if not idx.covering(c[0],c[1],c[2],40)]
U=set(un); adj=collections.defaultdict(set)
for a,b,k in M:
    if a in U and b in U and k!='l': adj[a].add(b); adj[b].add(a)
K=set(); seen=set()
for i in un:
    if i in seen: continue
    q=[i]; seen.add(i); g=[]
    while q:
        j=q.pop(); g.append(j)
        for n in adj[j]:
            if n not in seen: seen.add(n); q.append(n)
    if len(g)>=MIN: K|=set(g)
# --- NOWATER=1: no spots in a water brush (a surface swum on): for a brain that doesn't swim
water=[]
if len(sys.argv)>6:
    import ents
    _,_,E,_=ents.load(sys.argv[6])
    water=[(e['_lo'],e['_hi']) for e in E if e.get('classname')=='func_water' and e.get('skin')=='-3' and '_lo' in e]
import os
if os.environ.get('NOWATER')=='1':
    wet=lambda c:any(w[0][0]<=c[0]<=w[1][0] and w[0][1]<=c[1]<=w[1][1] and w[0][2]-10<=c[2]+36<=w[1][2]+40 for w in water)
    K={i for i in K if not wet(C[i])}
# --- rectangles over them (as mknav)
at={}
for i in K: at.setdefault((C[i][0],C[i][1]),[]).append(i)
def cell(x,y,z):
    for i in at.get((x,y),()):
        if abs(C[i][2]-z)<=1: return i
walk=collections.defaultdict(set)
for a,b,k in M:
    if k=='w' and a in K and b in K: walk[a].add(b)
area={}; NEW=[]; nid=max(a['id'] for a in A)+1
for i in sorted(K,key=lambda i:(C[i][2],C[i][1],C[i][0])):
    if i in area: continue
    x,y,z,h=C[i]
    def free(xx,yy):
        j=cell(xx,yy,z); return j if j is not None and j not in area and C[j][3]==h else None
    w=1
    while w<16 and free(x+w*G,y) is not None and cell(x+w*G,y,z) in walk[cell(x+(w-1)*G,y,z)]: w+=1
    d=1
    while d<16 and all((j:=free(x+k*G,y+d*G)) is not None and j in walk[cell(x+k*G,y+(d-1)*G,z)] for k in range(w)): d+=1
    for k in range(w):
        for l in range(d): area[cell(x+k*G,y+l*G,z)]=len(NEW)
    NEW.append(dict(id=nid+len(NEW),box=(x-12.5,y-12.5,x+(w-1)*G+12.5,y+(d-1)*G+12.5),z=z+1.0,crouch=h==3,D=[set(),set(),set(),set()]))
def dirof(a,b):
    dx,dy=C[b][0]-C[a][0],C[b][1]-C[a][1]
    return 0 if dy<0 else 2 if dy>0 else 1 if dx>0 else 3
byid={a['id']:a for a in A}; added=0
for a,b,k in M:
    if k=='l': continue
    ina,inb=a in K,b in K
    if ina and inb:
        if area[a]!=area[b]: NEW[area[a]]['D'][dirof(a,b)].add(NEW[area[b]]['id'])
    elif ina or inb:
        o=idx.covering(C[b if ina else a][0],C[b if ina else a][1],C[b if ina else a][2],40)
        if not o: continue
        if ina: NEW[area[a]]['D'][dirof(a,b)].add(o['id'])
        else:
            d=dirof(a,b); t=NEW[area[b]]['id']
            if t not in byid[o['id']]['D'][d]: byid[o['id']]['D'][d].append(t); added+=1
# --- water: a surface area over a floor in the same water is linked both ways (swum up, sunk down)
swum=0
if os.environ.get('NOWATER')=='1': water=[]
for r in NEW:
    x0,y0,x1,y1=r['box']; cx,cy=(x0+x1)/2,(y0+y1)/2
    box=[w for w in water if w[0][0]<=cx<=w[1][0] and w[0][1]<=cy<=w[1][1] and w[0][2]<=r['z']+40<=w[1][2]+40]
    if not box: continue
    lo,hi=box[0]
    for a in A:
        if a['lo'][0]<=x1 and a['hi'][0]>=x0 and a['lo'][1]<=y1 and a['hi'][1]>=y0:
            az=sum(a['zs'])/4
            if lo[2]-40<=az<r['z']-30:
                if r['id'] not in a['D'][0]: a['D'][0].append(r['id'])
                r['D'][0].add(a['id']); swum+=1
print('%d water links (a surface over its floor)'%swum)
out=bytearray(data[:headEnd])+struct.pack('<I',len(A)+len(NEW))
for a in A:
    out+=a['head']
    for d in a['D']: out+=struct.pack('<I%dI'%len(d),len(d),*d)
    out+=a['rest']
for r in NEW:
    x0,y0,x1,y1=r['box']; z=r['z']
    out+=struct.pack('<IB8f',r['id'],1 if r['crouch'] else 0,x0,y0,z,x1,y1,z,z,z)
    for d in r['D']: out+=struct.pack('<I%dI'%len(d),len(d),*sorted(d))
    out+=struct.pack('<BBIH',0,0,0,0)
out+=tail
open(sys.argv[4],'wb').write(out)
print('%d areas kept, %d added over %d spots that had none (%d holes of %d+), %d links into them from the old areas'%(len(A),len(NEW),len(K),len([1 for _ in []]) or 0,MIN,added))
