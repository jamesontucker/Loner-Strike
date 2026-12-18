# uplinks.py <nav>...: nav links that rise more than a crouch-jump (the target's lowest corner over the source's highest), no ladder
import sys
src=open(__file__.rsplit('/',1)[0]+'/nav.py').read().split('if __name__')[0].replace("place=place,attr=attr,","place=place,attr=attr,lad=lad,zs=(z1,z2,nez,swz),")
exec(compile(src,'nav2','exec'))
for p in sys.argv[1:]:
    A=read_nav(p); n=0; ex=[]
    for a in A.values():
        for b in a['con']:
            if b not in A: continue
            r=min(A[b]['zs'])-max(a['zs'])
            if r>66: n+=1; ex.append((round(r),a['id'],b))
    ex.sort(reverse=True)
    print(p.rsplit('/',2)[-2]+'/'+p.rsplit('/',1)[-1], 'areas',len(A),'up-links >66:',n, ex[:4])
