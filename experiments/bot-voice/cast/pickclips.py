# pickclips.py <ids|all>: the best take of each line per voice -> out/cast/best/<id>/<line>.wav, report of what was thrown out
import sys as _s; _s.path.insert(0,'F:/ls-tts'); import guard as _g
if _g.why(True): print('halted:',_g.why(True)); _s.exit(0)
import os,sys,glob,json,shutil; os.environ['CUDA_VISIBLE_DEVICES']='-1'
import soundfile as sf,torch; torch.set_num_threads(4)
sys.path.insert(0,'F:/ls-tts'); import goofy,lines; from score import score,hear,wer
C='F:/ls-tts/out/cast'; V=json.load(open(C+'/voices.json')); ids=sorted(V) if sys.argv[1]=='all' else sys.argv[1].split(',')
L={x:(t,c) for x,t,c in lines.ALL}; L.update({x:(t,0) for v in lines.NATIVE.values() for x,t in v})
rep={}
for i in ids:
    v=V[i]; ref=v['feat']; os.makedirs(f'{C}/best/{i}',exist_ok=True); n_bad=0
    for x,(t,check) in L.items():
        q=[]
        for f in sorted(glob.glob(f'{C}/clips/{i}/*/{x}.wav')):
            a,sr=sf.read(f); ft=goofy.feats(a,sr)
            if ft is None: continue
            g=goofy.goof(ft,ref,v['sex']); words=len(t.split())
            b=g+max(0,ft['len']-(0.7+0.45*words))*1.5          # drawn out
            if check: b+=4*wer(t,hear(a,sr))
            q.append((b,f,g))
        if not q: continue
        q.sort(key=lambda z:z[0]); shutil.copy(q[0][1],f'{C}/best/{i}/{x}.wav')
        rep.setdefault(i,{})[x]=[round(z[0],2) for z in q]; n_bad+=q[0][0]>1.5
    print(i,'lines',len(rep.get(i,{})),'best still doubtful',n_bad,flush=True)
json.dump(rep,open(C+'/best/report.json','w'))
print('PICKED')
