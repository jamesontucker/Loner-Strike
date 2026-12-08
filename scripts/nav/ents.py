import struct,re
def load(f):
    d=open(f,'rb').read()
    L=[struct.unpack_from('<ii',d,4+i*8) for i in range(15)]
    e=d[L[0][0]:L[0][0]+L[0][1]].decode('latin1')
    models=[struct.unpack_from('<3f3f3f4iiii',d,L[14][0]+i*64) for i in range(L[14][1]//64)]
    ents=[]
    for b in re.findall(r'\{([^}]*)\}',e):
        kv=dict(re.findall(r'"([^"]*)"\s+"([^"]*)"',b)); m=kv.get('model','')
        if m.startswith('*'):
            x=models[int(m[1:])]; kv['_lo']=tuple(round(v) for v in x[0:3]); kv['_hi']=tuple(round(v) for v in x[3:6])
        ents.append(kv)
    return d,L,ents,models
