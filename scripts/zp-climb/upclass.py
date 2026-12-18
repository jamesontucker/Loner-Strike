# upclass.py <nav> <bsp>: the nav's links up more than a crouch-jump, by kind - out of an area a trigger_teleport touches
# (a teleport the learner walked through), up a ladder (func_ladder by it), or neither (no way a body goes)
import sys, re, struct
src=open(__file__.rsplit('/',1)[0]+'/nav.py').read().split('if __name__')[0].replace("place=place,attr=attr,","place=place,attr=attr,lad=lad,zs=(z1,z2,nez,swz),")
exec(compile(src,'nav2','exec'))
A=read_nav(sys.argv[1]); d=open(sys.argv[2],'rb').read()
eo,el=struct.unpack_from('<ii',d,4); ents=d[eo:eo+el].decode('latin1')
mo,ml=struct.unpack_from('<ii',d,4+14*8)
def box(n):
    v=struct.unpack_from('<9f',d,mo+n*64); return v[0:3],v[3:6]
tele=[];lad=[]
for m in re.finditer(r'\{[^}]*\}',ents):
    b=m.group(0); c=re.search(r'"classname" "([^"]+)"',b); md=re.search(r'"model" "\*(\d+)"',b)
    if c and md:
        if c.group(1)=='trigger_teleport': tele.append(box(int(md.group(1))))
        elif c.group(1)=='func_ladder': lad.append(box(int(md.group(1))))
def touches(a,bx,m=24):
    lo,hi=bx
    return a['lo'][0]-m<=hi[0] and lo[0]<=a['hi'][0]+m and a['lo'][1]-m<=hi[1] and lo[1]<=a['hi'][1]+m and min(a['zs'])-80<=hi[2] and lo[2]<=max(a['zs'])+80
k={'teleport':0,'ladder':0,'none':0}; bad=[]
for a in A.values():
    for b in a['con']:
        if b not in A: continue
        if min(A[b]['zs'])-max(a['zs'])<=66: continue
        if any(touches(a,t) for t in tele): k['teleport']+=1
        elif any(touches(a,l) or touches(A[b],l) for l in lad): k['ladder']+=1
        else: k['none']+=1; bad.append((a['id'],b))
print(sys.argv[1].rsplit('/',1)[-1], 'teleports',len(tele),'ladders',len(lad), k)
if len(sys.argv)>3:
    open(sys.argv[3],'w').write('\n'.join('%d %d'%p for p in bad)+'\n')
