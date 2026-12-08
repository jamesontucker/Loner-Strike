"""flood.py <py dir> <map.bsp> [x y z ...seeds]: where a player's body gets on foot from the spawns (25-unit grid): steps, crouch-jumps, drops, teleports.
Writes flood.json: cells [x,y,z,crouch], moves [[a,b,kind]]"""
import sys,json; sys.path.insert(0,sys.argv[1]); from bsp import B
b=B(sys.argv[2]); G=25
sol=[(k['_lo'],k['_hi'],b.models[int(k['model'][1:])]) for k in b.ents if k.get('classname') in('func_wall',)]
from functools import lru_cache
@lru_cache(None)
def solid(x,y,z,h):
    if b.hull((x,y,z),h)==-2: return True
    for lo,hi,m in sol:
        if lo[0]-17<=x<=hi[0]+17 and lo[1]-17<=y<=hi[1]+17 and lo[2]-40<=z<=hi[2]+40 and b.hull((x,y,z),h,m[9+h])==-2: return True
    return False
H={1:36,3:18}
def fits(x,y,f,h): return not solid(x,y,f+H[h]+1,h)
def down(x,y,f,h,lim=700):
    # floor under feet height f (a multiple of 2)
    z=f
    while f-z<lim:
        if solid(x,y,z+H[h]-1,h): return z
        z-=2
    return None
def moves(x,y,f):
    for dx,dy in((G,0),(-G,0),(0,G),(0,-G)):
        nx,ny=x+dx,y+dy; mx,my=x+dx//2,y+dy//2
        for up,kind in((0,'w'),(18,'w'),(44,'j'),(60,'j')):
            got=None
            for h in(1,3):
                if up and not all(fits(x,y,f+u,h) for u in range(0,up+1,6)): continue
                if fits(nx,ny,f+up,h) and fits(mx,my,f+up,h):
                    d=down(nx,ny,f+up,h)
                    if d is not None: got=(nx,ny,d,h)
                    break
            if got:
                dz=got[2]-f
                yield got,('d' if dz<-60 else kind if dz>18 or got[3]==3 or up<44 else 'w')
                break
tele=[]
for k in b.ents:
    if k.get('classname')=='trigger_teleport':
        t=[e for e in b.ents if e.get('targetname')==k.get('target') and 'origin' in e]
        if t: tele.append((k['_lo'],k['_hi'],tuple(map(float,t[0]['origin'].split()))))
def snap(p):
    x,y=round(p[0]/G)*G,round(p[1]/G)*G
    z=int(p[2])//2*2
    for dz in range(0,60,2):
        if fits(x,y,z-36+dz,1): 
            d=down(x,y,z-36+dz,1)
            if d is not None: return (x,y,d,1)
seeds=[snap(tuple(map(float,k['origin'].split()))) for k in b.ents if k.get('classname')=='info_player_start'][:8]
a=list(map(float,sys.argv[3:])); seeds+= [snap(a[i:i+3]) for i in range(0,len(a),3)]
idx={};cells=[];mv=[]
def add(c):
    key=(c[0],c[1],round(c[2]/12))
    for d in(0,-1,1):
        if (c[0],c[1],key[2]+d) in idx: return idx[(c[0],c[1],key[2]+d)]
    idx[key]=len(cells); cells.append(c); return idx[key]
q=[add(s) for s in seeds if s]; i=0
while i<len(cells) and len(cells)<60000:
    x,y,f,h=cells[i]
    hit=[t for t in tele if t[0][0]-16<=x<=t[1][0]+16 and t[0][1]-16<=y<=t[1][1]+16 and f<=t[1][2] and f+72>=t[0][2]]
    if hit:
        s=snap(hit[0][2])
        if s: mv.append((i,add(s),'t'))
    else:
        for c,k in moves(x,y,f): mv.append((i,add(c),k))
    i+=1
json.dump(dict(cells=cells,moves=mv),open('flood.json','w'))
xs=[c[0] for c in cells];ys=[c[1] for c in cells];zs=[c[2] for c in cells]
print(len(cells),'spots',min(xs),max(xs),min(ys),max(ys),min(zs),max(zs),'teleports used',len({m[1] for m in mv if m[2]=='t'}))
