import struct, sys, math, heapq
NAMES=[]
def read_nav(path):
    nav=open(path,"rb").read(); p=0
    def u(fmt):
        nonlocal p
        v=struct.unpack_from("<"+fmt,nav,p); p+=struct.calcsize("<"+fmt); return v
    _,ver=u("II")
    if ver>=4: u("I")
    if ver>=5:
        (cnt,)=u("H")
        for _ in range(cnt):
            (ln,)=u("H"); NAMES.append(nav[p:p+ln].rstrip(b"\0").decode()); p+=ln
    (na,)=u("I"); areas={}
    for _ in range(na):
        (aid,)=u("I"); attr=u("B" if ver<=8 else "H")[0]
        x1,y1,z1,x2,y2,z2=u("6f"); nez,swz=u("2f")
        con=[]
        for _ in range(4):
            (c,)=u("I"); con+=list(struct.unpack_from("<%dI"%c,nav,p)); p+=4*c
        (hc,)=u("B")
        for _ in range(hc): u("I"); u("3f"); u("B")
        (ap,)=u("B"); p+=ap*14 if ver>=3 else 0
        (se,)=u("I")
        for _ in range(se):
            u("I"); u("B"); u("I"); u("B"); (sc,)=u("B"); p+=sc*5
        place=u("H")[0] if ver>=5 else 0
        lad=[]
        if ver>=6:
            for _ in range(2):
                (c,)=u("I"); lad+=list(struct.unpack_from("<%dI"%c,nav,p)); p+=4*c
        areas[aid]=dict(id=aid,lo=(min(x1,x2),min(y1,y2)),hi=(max(x1,x2),max(y1,y2)),z=(z1+z2+nez+swz)/4,con=con,place=place,attr=attr,c=((x1+x2)/2,(y1+y2)/2,(z1+z2+nez+swz)/4))
    return areas
def near(areas,pt):
    best=None;bd=1e18
    for a in areas.values():
        cx=min(max(pt[0],a['lo'][0]),a['hi'][0]); cy=min(max(pt[1],a['lo'][1]),a['hi'][1])
        d=(cx-pt[0])**2+(cy-pt[1])**2+(a['z']-pt[2])**2
        if d<bd: bd=d;best=a
    return best,math.sqrt(bd)
def reach(areas,start):
    seen={start};st=[start]
    while st:
        x=st.pop()
        for y in areas[x]['con']:
            if y in areas and y not in seen: seen.add(y);st.append(y)
    return seen
if __name__=="__main__":
    A=read_nav(sys.argv[1])
    tsp,_=near(A,(-700,-800,130)); csp,_=near(A,(250,2300,-120))
    rt=reach(A,tsp['id']); rc=reach(A,csp['id'])
    print("areas",len(A),"reach from T",len(rt),"from CT",len(rc))
    for s in sys.argv[2:]:
        x,y,z=map(float,s.split(','))
        a,d=near(A,(x,y,z))
        print(s,"area",a['id'],"z%.0f"%a['z'],"d%.0f"%d,"T" if a['id'] in rt else "-","CT" if a['id'] in rc else "-", "out",len(a['con']), "in",sum(1 for b in A.values() if a['id'] in b['con']))
def path(areas,a,b):
    import heapq,math
    D={a:0};P={};h=[(0,a)]
    while h:
        d,x=heapq.heappop(h)
        if x==b: break
        if d>D[x]: continue
        for y in areas[x]['con']:
            if y not in areas: continue
            nd=d+math.dist(areas[x]['c'],areas[y]['c'])
            if nd<D.get(y,1e18): D[y]=nd;P[y]=x;heapq.heappush(h,(nd,y))
    out=[b]
    while out[-1]!=a and out[-1] in P: out.append(P[out[-1]])
    return out[::-1],D.get(b)
