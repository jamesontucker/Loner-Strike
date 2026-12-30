# reshape.py <in.nav> <area id> <x1> <x2> <y1> <y2> <out.nav>: one area's corners moved (x/y only, in or out), its center kept to
# the unit - byte for byte the same otherwise (the .lsv's key is the areas' ids and integer centers: it stays valid)
import sys, struct
nav=bytearray(open(sys.argv[1],'rb').read()); aidw=int(sys.argv[2]); nx1,nx2,ny1,ny2=map(float,sys.argv[3:7])
p=0
def u(fmt):
    global p
    v=struct.unpack_from('<'+fmt,nav,p); p+=struct.calcsize('<'+fmt); return v
_,ver=u('II')
if ver>=4: u('I')
if ver>=5:
    (cnt,)=u('H')
    for _ in range(cnt):
        (ln,)=u('H'); p+=ln
(na,)=u('I'); done=0
for _ in range(na):
    (aid,)=u('I'); u('B' if ver<=8 else 'H'); ext=p; x1,y1,z1,x2,y2,z2=u('6f'); u('2f')
    if aid==aidw:
        assert int((x1+x2)/2)==int((nx1+nx2)/2) and int((y1+y2)/2)==int((ny1+ny2)/2), 'center moves'
        assert nx1<nx2 and ny1<ny2, 'corners'
        struct.pack_into('<6f',nav,ext,nx1,ny1,z1,nx2,ny2,z2); done+=1
    for _ in range(4):
        (c,)=u('I'); p+=4*c
    (hc,)=u('B')
    for _ in range(hc): u('I'); u('3f'); u('B')
    (ap,)=u('B'); p+=ap*14 if ver>=3 else 0
    (se,)=u('I')
    for _ in range(se):
        u('I'); u('B'); u('I'); u('B'); (sc,)=u('B'); p+=sc*5
    if ver>=5: u('H')
    if ver>=6:
        for _ in range(2):
            (c,)=u('I'); p+=4*c
assert done==1, 'area not found'
open(sys.argv[7],'wb').write(nav); print('area',aidw,'now x %g..%g y %g..%g'%(nx1,nx2,ny1,ny2))
