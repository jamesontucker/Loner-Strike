import sys,struct
sys.path.insert(0,__file__.rsplit('/',1)[0]); import ents
class B:
    def __init__(s,f):
        s.d,L,s.ents,s.models=ents.load(f); d=s.d
        o,n=L[1]; s.pl=[struct.unpack_from('<4fi',d,o+i*20) for i in range(n//20)]
        o,n=L[5]; s.nodes=[struct.unpack_from('<I2h',d,o+i*24) for i in range(n//24)]
        o,n=L[10]; s.leafc=[struct.unpack_from('<i',d,o+i*28)[0] for i in range(n//28)]
        o,n=L[9]; s.clip=[struct.unpack_from('<I2h',d,o+i*8) for i in range(n//8)]
    def pt(s,p,head=None):
        n=s.models[0][9] if head is None else head
        while n>=0:
            q,a,b=s.nodes[n]; P=s.pl[q]; n=a if P[0]*p[0]+P[1]*p[1]+P[2]*p[2]-P[3]>=0 else b
        return s.leafc[-1-n]
    def hull(s,p,h,head=None): # h=1 stand,3 crouch
        n=s.models[0][9+h] if head is None else head
        while n>=0:
            q,a,b=s.clip[n]; P=s.pl[q]; n=a if P[0]*p[0]+P[1]*p[1]+P[2]*p[2]-P[3]>=0 else b
        return n
