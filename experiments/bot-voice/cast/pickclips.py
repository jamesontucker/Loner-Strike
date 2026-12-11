# pickclips.py <ids|all> [B]: (B: from clipsB into bestB, too-even takes marked down, every checked line heard word for word)
# the best take of each line per voice -> out/cast/best/<id>/<line>.wav, report of what was thrown out
import sys as _s; _s.path.insert(0,'F:/ls-tts'); import guard as _g
if _g.why(True): print('halted:',_g.why(True)); _s.exit(0)
import os,sys,glob,json,shutil; os.environ['CUDA_VISIBLE_DEVICES']='-1'
import soundfile as sf,torch; torch.set_num_threads(4)
sys.path.insert(0,'F:/ls-tts'); import goofy,lines,abtest_lib as Lb; from score import score,hear,wer; from exact import check
C='F:/ls-tts/out/cast'; V=json.load(open(C+'/voices.json')); ids=sorted(V) if sys.argv[1]=='all' else sys.argv[1].split(',')
BM=len(sys.argv)>2 and sys.argv[2]=='B'; CD,BD=('clipsB','bestB') if BM else ('clips','best')
L={x:(t,c) for x,t,c in lines.ALL}; L.update({x:(t,1) for v in lines.NATIVE.values() for x,t in v})
rep={}
for i in ids:
    v=V[i]; ref=v['feat']; os.makedirs(f'{C}/{BD}/{i}',exist_ok=True); n_bad=0
    for x,(t,check) in L.items():
        check_=__import__('exact').check
        q=[]
        for f in sorted(glob.glob(f'{C}/{CD}/{i}/*/{x}.wav')):
            a,sr=sf.read(f); ft=goofy.feats(a,sr)
            if ft is None: continue
            g=goofy.goof(ft,ref,v['sex']); words=len(t.split())
            b=g+max(0,ft['len']-(0.7+0.45*words))*1.5          # drawn out
            if check:
                if BM:
                    ok,h=check_(t,a,sr,v['lang'] if x.startswith('n_') else 'English')
                    if not ok: continue          # extra or missing words: never kept
                    b+=4*wer(t,h)
                else: b+=4*wer(t,hear(a,sr,v['lang'] if x.startswith('n_') else 'English'))
            if BM: b+=Lb.even(a,sr)[0]
            q.append((b,f,g))
        if not q: continue
        q.sort(key=lambda z:z[0]); shutil.copy(q[0][1],f'{C}/{BD}/{i}/{x}.wav')
        rep.setdefault(i,{})[x]=[round(z[0],2) for z in q]; n_bad+=q[0][0]>1.5
    print(i,'lines',len(rep.get(i,{})),'best still doubtful',n_bad,flush=True)
json.dump(rep,open(f'{C}/{BD}/report.json','w'))
print('PICKED')
