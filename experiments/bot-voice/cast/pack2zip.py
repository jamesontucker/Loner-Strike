# pack2zip.py <pack-1 gm_botvoice> <pack2 takes dir> <out zip>: gm_botvoice-2.zip: pack 1 as it is, plus the new takes
# (each voice's <line>.lsv that passed) and lines.ini with the new lines; prints the size and sha256 for pack.rs
import os,sys,json,zipfile,hashlib
SRC,TAKES,ZIP=sys.argv[1:4]
new=json.load(open(TAKES+'/_new_lines.json'))['lines']
lines=open(SRC+'/lines.ini',encoding='utf-8').read().rstrip('\n')+'\n; pack 2: the chat lines bots type most that pack 1 had no line for\n'+''.join(f'{i} = {p}\n' for i,_,p in new)
with zipfile.ZipFile(ZIP,'w',zipfile.ZIP_DEFLATED) as z:
    for root,dirs,files in os.walk(SRC):
        for f in files:
            p=os.path.join(root,f); rel=os.path.relpath(p,SRC).replace('\\','/')
            # (the app's own marks and a game's files never go in the pack)
            if rel=='lines.ini' or rel in ('complete','pack.txt','assigned.ini','mic.ini'): continue
            z.write(p,'gm_botvoice/'+rel)
    z.writestr('gm_botvoice/lines.ini',lines)
    n=0
    for v in sorted(os.listdir(TAKES)):
        d=os.path.join(TAKES,v)
        if not os.path.isdir(d) or v.startswith('_'): continue
        for f in sorted(os.listdir(d)):
            if f.endswith('.lsv'): z.write(os.path.join(d,f),f'gm_botvoice/{v}/{f}'); n+=1
h=hashlib.sha256(open(ZIP,'rb').read()).hexdigest()
print('new takes',n,'bytes',os.path.getsize(ZIP),'sha256',h)
open(ZIP+'.sha256','w').write(f'{h}  {os.path.basename(ZIP)}\n')
