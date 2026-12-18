"""flood.py <py dir> <map.bsp> [x y z ...seeds]: where a player's body gets on foot from the spawns (25-unit grid): steps, crouch-jumps, drops, teleports.
Writes flood.json: cells [x,y,z,crouch], moves [[a,b,kind]]"""
import sys,json; sys.path.insert(0,sys.argv[1]); from bsp import B
b=B(sys.argv[2]); G=25
OX=0
import os; OX=int(os.environ.get('OX','0'))   # the grid's own x offset (a hole only so wide)
EXTRA=set(os.environ.get('SOLID','').split())   # brush entities that are floors (a bridge): SOLID='*6 *53'
# SOLIDALL=1: every brush entity a body can't walk through now counts (doors a trigger opens, breakables, walls that
# toggle, movers) - only a door that opens to a touch is walked through: what's reachable in play from the start
ALL=os.environ.get('SOLIDALL')=='1'
def blocks(k):
    c=k.get('classname','')
    if c=='func_wall' or k.get('model') in EXTRA: return True
    if not ALL or not k.get('model','').startswith('*'): return False
    if c.startswith('func_door'): return bool(k.get('targetname'))
    return c in('func_breakable','func_wall_toggle','func_train','func_tracktrain','func_plat','func_platrot','func_pushable','func_vehicle','func_button','func_rot_button','func_rotating','func_pendulum','func_guntarget','func_mortar_field','func_conveyor')
sol=[(k['_lo'],k['_hi'],b.models[int(k['model'][1:])]) for k in b.ents if blocks(k)]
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
    sw=[hi[2]//2*2-44 for lo,hi in water if lo[0]<=x<=hi[0] and lo[1]<=y<=hi[1] and f>=lo[2]]
    while f-z<lim:
        if sw and z in sw and fits(x,y,z,h): return z   # (swum: near the top of the water)
        if solid(x,y,z+H[h]-1,h): return z
        z-=2
    return None
water=[(k['_lo'],k['_hi']) for k in b.ents if k.get('classname')=='func_water' and k['_hi'][2]-k['_lo'][2]>100]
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
lad=[(k['_lo'],k['_hi']) for k in b.ents if k.get('classname')=='func_ladder']
def clear(x,y,f,nx,ny,z):
    # up (or down) beside the ladder, then across
    a,c=sorted((f,z))
    if not all(fits(x,y,u,3) for u in range(a+(a%2),c+1,8)): return False
    n=max(1,int(max(abs(nx-x),abs(ny-y))/6))
    return all(fits(x+(nx-x)*i/n,y+(ny-y)*i/n,z,3) for i in range(n+1))
def climbs(x,y,f):
    for lo,hi in lad:
        if not(lo[0]-44<=x<=hi[0]+44 and lo[1]-44<=y<=hi[1]+44 and lo[2]-60<=f<=hi[2]+20): continue
        x0,x1,y0,y1=[round(v/G)*G for v in(lo[0]-50-OX,hi[0]+50-OX,lo[1]-50,hi[1]+50)]; x0+=OX; x1+=OX
        for nx in range(x0,x1+1,G):
            for ny in range(y0,y1+1,G):
                for z in range(int(lo[2])//2*2,int(hi[2])//2*2+22,8):
                    for h in(1,3):
                        if fits(nx,ny,z,h):
                            d=down(nx,ny,z,h,40)
                            if d is not None and abs(d-f)>18 and clear(x,y,f,nx,ny,z): yield (nx,ny,d,h)
                            break
def snap(p):
    x,y=round((p[0]-OX)/G)*G+OX,round(p[1]/G)*G
    z=int(p[2])//2*2
    for dz in range(0,60,2):
        if fits(x,y,z-36+dz,1): 
            d=down(x,y,z-36+dz,1)
            if d is not None: return (x,y,d,1)
seeds=[] if os.environ.get('NOSPAWN') else [snap(tuple(map(float,k['origin'].split()))) for k in b.ents if k.get('classname') in ('info_player_start','info_player_deathmatch')][:int(os.environ.get('NSEED','8'))]
a=list(map(float,sys.argv[3:])); seeds+= [snap(a[i:i+3]) for i in range(0,len(a),3)]
# LIMIT="x0,y0,z0,x1,y1,z1": spots outside the box aren't gone on from (a part of a map flooded on its own, from a seed in
# it, to merge into the nav it has: he_kart-race's lower course past the ramp's kart jump)
LIM=tuple(map(float,os.environ['LIMIT'].split(','))) if os.environ.get('LIMIT') else None
def inside(c): return LIM is None or (LIM[0]<=c[0]<=LIM[3] and LIM[1]<=c[1]<=LIM[4] and LIM[2]<=c[2]<=LIM[5])
idx={};cells=[];mv=[]
def add(c):
    key=(c[0],c[1],round(c[2]/12))
    for d in(0,-1,1):
        if (c[0],c[1],key[2]+d) in idx: return idx[(c[0],c[1],key[2]+d)]
    idx[key]=len(cells); cells.append(c); return idx[key]
q0=q=[add(s) for s in seeds if s]; i=0
while i<len(cells) and len(cells)<int(os.environ.get('MAXC','60000')):
    x,y,f,h=cells[i]
    if not inside(cells[i]): i+=1; continue
    hit=[t for t in tele if t[0][0]-16<=x<=t[1][0]+16 and t[0][1]-16<=y<=t[1][1]+16 and f<=t[1][2] and f+72>=t[0][2]]
    if hit:
        s=snap(hit[0][2])
        if s: mv.append((i,add(s),'t'))
    else:
        for c,k in moves(x,y,f): mv.append((i,add(c),k))
        for c in climbs(x,y,f): mv.append((i,add(c),'l'))
    i+=1
json.dump(dict(cells=cells,moves=mv,seeds=sorted({c for c in q0})),open('flood.json','w'))
xs=[c[0] for c in cells];ys=[c[1] for c in cells];zs=[c[2] for c in cells]
print(len(cells),'spots',min(xs),max(xs),min(ys),max(ys),min(zs),max(zs),'teleports used',len({m[1] for m in mv if m[2]=='t'}))
