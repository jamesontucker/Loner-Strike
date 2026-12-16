import collections
G=64
def zat(r,x,y):
    (x0,y0),(x1,y1)=r['lo'],r['hi']; z1,ne,z2,sw=r['zs']
    u=0 if x1==x0 else min(1,max(0,(x-x0)/(x1-x0))); v=0 if y1==y0 else min(1,max(0,(y-y0)/(y1-y0)))
    return (z1*(1-u)+ne*u)*(1-v)+(sw*(1-u)+z2*u)*v
class Index:
    def __init__(s,R):
        s.g=collections.defaultdict(list)
        for r in R:
            for gx in range(int((r['lo'][0]-48)//G),int((r['hi'][0]+48)//G)+1):
                for gy in range(int((r['lo'][1]-48)//G),int((r['hi'][1]+48)//G)+1): s.g[(gx,gy)].append(r)
    def covering(s,x,y,f,tol):
        best=None;bd=1e9
        for r in s.g[(int(x//G),int(y//G))]:
            dx=max(r['lo'][0]-x,0,x-r['hi'][0]); dy=max(r['lo'][1]-y,0,y-r['hi'][1])
            if dx<=tol and dy<=tol:
                dz=abs(zat(r,min(max(x,r['lo'][0]),r['hi'][0]),min(max(y,r['lo'][1]),r['hi'][1]))-f)
                if dz<=34 and dx+dy+dz<bd: best=r;bd=dx+dy+dz
        return best
