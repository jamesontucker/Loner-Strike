"""cov.py <py dir> <flood.json> <map.nav> : spots a body gets to (flood.py) that no nav area covers - where a human hides
that no bot can walk to. Clusters of uncovered spots more than 40 from any area at their height, biggest first."""
import sys,json,collections
sys.path.insert(0,sys.argv[1]); import navin
F=json.load(open(sys.argv[2])); C=F['cells']; M=F['moves']
R,_=navin.parse(sys.argv[3]); G=64
grid=collections.defaultdict(list)
for r in R:
    for gx in range(int((r['lo'][0]-48)//G),int((r['hi'][0]+48)//G)+1):
        for gy in range(int((r['lo'][1]-48)//G),int((r['hi'][1]+48)//G)+1): grid[(gx,gy)].append(r)
def zat(r,x,y):
    (x0,y0),(x1,y1)=r['lo'],r['hi']; z1,ne,z2,sw=r['zs']   # nw, ne, se, sw corners
    u=0 if x1==x0 else min(1,max(0,(x-x0)/(x1-x0))); v=0 if y1==y0 else min(1,max(0,(y-y0)/(y1-y0)))
    return (z1*(1-u)+ne*u)*(1-v)+(sw*(1-u)+z2*u)*v
def covered(x,y,f,tol):
    for r in grid[(int(x//G),int(y//G))]:
        dx=max(r['lo'][0]-x,0,x-r['hi'][0]); dy=max(r['lo'][1]-y,0,y-r['hi'][1])
        if dx<=tol and dy<=tol and abs(zat(r,min(max(x,r['lo'][0]),r['hi'][0]),min(max(y,r['lo'][1]),r['hi'][1]))-f)<=34: return True
    return False
un=[i for i,c in enumerate(C) if not covered(c[0],c[1],c[2],40)]
U=set(un); adj=collections.defaultdict(list)
for a,b,k in M:
    if a in U and b in U: adj[a].append(b); adj[b].append(a)
seen=set(); cl=[]
for i in un:
    if i in seen: continue
    q=[i]; seen.add(i); g=[]
    while q:
        j=q.pop(); g.append(j)
        for n in adj[j]:
            if n not in seen: seen.add(n); q.append(n)
    cl.append(g)
cl.sort(key=len,reverse=True)
big=[g for g in cl if len(g)>=4]
print('spots %d, uncovered %d (%.1f%%), holes of 4+ spots: %d'%(len(C),len(un),100.0*len(un)/max(1,len(C)),len(big)))
for g in big[:12]:
    xs=[C[i][0] for i in g]; ys=[C[i][1] for i in g]; zs=[C[i][2] for i in g]; cr=sum(C[i][3]==3 for i in g)
    print('  %4d spots (%d crouch) x %d..%d y %d..%d z %d..%d'%(len(g),cr,min(xs),max(xs),min(ys),max(ys),min(zs),max(zs)))
