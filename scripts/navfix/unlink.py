# (from the zpclimb agent's scripts/zp-climb/unlink.py)
# unlink.py <in.nav> <pairs file> <out.nav>: the nav with the listed area links (from to, a pair a line) taken out - byte for
# byte the same otherwise (the .lsv's key is the areas' ids and centers: it stays valid)
import sys, struct
nav=open(sys.argv[1],'rb').read()
drop=set(tuple(map(int,l.split())) for l in open(sys.argv[2]) if l.strip())
out=bytearray(); p=0; last=0; removed=0
def u(fmt):
    global p
    v=struct.unpack_from('<'+fmt,nav,p); p+=struct.calcsize('<'+fmt); return v
_,ver=u('II')
if ver>=4: u('I')
if ver>=5:
    (cnt,)=u('H')
    for _ in range(cnt):
        (ln,)=u('H'); p+=ln
(na,)=u('I')
for _ in range(na):
    (aid,)=u('I'); u('B' if ver<=8 else 'H'); u('6f'); u('2f')
    for _ in range(4):
        start=p; (c,)=u('I'); ids=list(struct.unpack_from('<%dI'%c,nav,p)); p+=4*c
        keep=[b for b in ids if (aid,b) not in drop]
        if len(keep)!=len(ids):
            removed+=len(ids)-len(keep)
            out+=nav[last:start]; out+=struct.pack('<I%dI'%len(keep),len(keep),*keep); last=p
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
out+=nav[last:]
open(sys.argv[3],'wb').write(out)
print('removed',removed,'of',len(drop),'listed; bytes',len(nav),'->',len(out))
