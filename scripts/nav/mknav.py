"""mknav.py flood.json map.bsp out.nav : a nav made of where a body gets (flood.py)"""
import sys,json,struct,os
F=json.load(open(sys.argv[1])); C=F['cells']; M=F['moves']; G=25
# NODROP="x0,y0,x1,y1,zfrom,zto;..." : no drop from zfrom or higher to zto or lower in that box (off a bridge's open side)
for b in filter(None,os.environ.get('NODROP','').split(';')):
    x0,y0,x1,y1,zf,zt=map(float,b.split(','))
    M=[m for m in M if not (x0<=C[m[1]][0]<=x1 and y0<=C[m[1]][1]<=y1 and C[m[0]][2]>=zf and C[m[1]][2]<=zt)]
# DROP="x0,y0,z0,x1,y1,z1;..." : spots left out (a dead-end corner bots walk into)
for b in filter(None,os.environ.get('DROP','').split(';')):
    x0,y0,z0,x1,y1,z1=map(float,b.split(','))
    gone={i for i,c in enumerate(C) if x0<=c[0]<=x1 and y0<=c[1]<=y1 and z0<=c[2]<=z1}
    M=[m for m in M if m[0] not in gone and m[1] not in gone]
    for i in gone: C[i]=[999999,999999,-99999,1]
# hard jumps (over 30 up) only where there's no easier way there
hard={};easy={}
for a,b,k in M: (hard if C[b][2]-C[a][2]>30 else easy).setdefault(a,[]).append((a,b,k))
seen={0}|({int(x) for x in sys.argv[4:]}); keep=[]
def grow(q):
    while q:
        i=q.pop()
        for m in easy.get(i,()):
            keep.append(m) if m not in kept else None; kept.add(m)
            if m[1] not in seen: seen.add(m[1]); q.append(m[1])
M=[tuple(m) for m in M]; hard={a:[tuple(m) for m in v] for a,v in hard.items()}; easy={a:[tuple(m) for m in v] for a,v in easy.items()}
kept=set(); seen|={i for i,c in enumerate(C) if i<8}
E=[] if 'dw' not in sys.argv[2] else [i for i,c in enumerate(C) if (c[0],c[1]) in ((700,1850),(2700,1900))]; seen|=set(E)
grow(list(seen))
while True:
    new=[m for a in list(seen) for m in hard.get(a,()) if m[1] not in seen]
    if not new: break
    lo=min(C[m[1]][2]-C[m[0]][2] for m in new); pick=[m for m in new if C[m[1]][2]-C[m[0]][2]<=lo+2]
    tg=set()
    for m in pick: kept.add(m); tg.add(m[1])
    seen|=tg; grow(list(tg))
M=sorted(kept)
at={}
for i,c in enumerate(C): at.setdefault((c[0],c[1]),[]).append(i)
def cell(x,y,z,tol=1):
    for i in at.get((x,y),()):
        if abs(C[i][2]-z)<=tol: return i
area=[-1]*len(C); A=[]
walk={}
T={a for a,b,k in M if k=='t'}
for a,b,k in M:
    if k=='w': walk.setdefault(a,set()).add(b)
# flat rectangles, biggest first from each corner
order=sorted(range(len(C)),key=lambda i:(C[i][2],C[i][1],C[i][0]))
for i in order:
    if area[i]>=0 or C[i][0]==999999: continue
    x,y,z,h=C[i]
    def free(xx,yy):
        j=cell(xx,yy,z); return j if j is not None and area[j]<0 and C[j][3]==h and (j in T)==(i in T) else None
    w=1
    while w<16 and free(x+w*G,y) is not None and (cell(x+w*G,y,z) in walk.get(cell(x+(w-1)*G,y,z),())): w+=1
    d=1
    while d<16 and all((j:=free(x+k*G,y+d*G)) is not None and j in walk.get(cell(x+k*G,y+(d-1)*G,z),()) for k in range(w)): d+=1
    ids=[cell(x+k*G,y+l*G,z) for k in range(w) for l in range(d)]
    for j in ids: area[j]=len(A)
    A.append(dict(box=(x-12.5,y-12.5,x+(w-1)*G+12.5,y+(d-1)*G+12.5),z=z+1.0,crouch=h==3,dirs=[set(),set(),set(),set()]))
# ramps: 1-cell-wide strips keep their own height (a link of 18 or less is walked)
for a,b,k in M:
    p,q=area[a],area[b]
    if p==q or k=='l': continue   # (ladders: the game links them itself)
    dx,dy=C[b][0]-C[a][0],C[b][1]-C[a][1]
    d=0 if dy<0 else 2 if dy>0 else 1 if dx>0 else 3
    A[p]['dirs'][d].add(q)
# narrow ramps: walked down their middle (the brain's beam steering), nobody stopping on them
for n,r in enumerate(A):
    x0,y0,x1,y1=r['box']
    r['ramp']=os.environ.get('RAMPS','1')!='0' and min(x1-x0,y1-y0)<=25 and max(x1-x0,y1-y0)<=25 and sum(1 for d in r['dirs'] for q in d if 6<=abs(A[q]['z']-r['z'])<=20)>=2
print('ramp strips',[(tuple(round(v) for v in r['box']),round(r['z'])) for r in A if r['ramp']][:4],sum(r['ramp'] for r in A))
# (out to the walls: a body's middle gets up to a cell further than the last spot)
def none(x,y,z): return not any(C[i][2]-z<=40 for i in at.get((x,y),()))
for r in A:
    x0,y0,x1,y1=r['box']; z=r['z']
    xs=[int(x0+12.5)+G*k for k in range(int((x1-x0)/G))]; ys=[int(y0+12.5)+G*k for k in range(int((y1-y0)/G))]
    e=11.5
    r['box']=(x0-(e if all(none(xs[0]-G,y,z) for y in ys) else 0), y0-(e if all(none(x,ys[0]-G,z) for x in xs) else 0),
              x1+(e if all(none(xs[-1]+G,y,z) for y in ys) else 0), y1+(e if all(none(x,ys[-1]+G,z) for x in xs) else 0))
out=struct.pack('<IIIH',0xFEEDFACE,5,os.path.getsize(sys.argv[2]),0)+struct.pack('<I',len(A))
for n,r in enumerate(A):
    x0,y0,x1,y1=r['box']; z=r['z']
    out+=struct.pack('<IB8f',n+1,(1 if r['crouch'] else 0)|(4 if r['ramp'] else 0),x0,y0,z,x1,y1,z,z,z)
    for d in r['dirs']: out+=struct.pack('<I%dI'%len(d),len(d),*[q+1 for q in sorted(d)])
    out+=struct.pack('<BBIH',0,0,0,0)
open(sys.argv[3],'wb').write(out); print(len(A),'areas')
