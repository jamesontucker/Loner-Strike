# clips.py <takes> <voice ids|all> [B]: (B: the loose reference, loose sampling, lower-case lines, out/cast/clipsB)
# every made-ahead line in each voice, several takes (qwentts.cpp, CPU)
import os,sys,time,json,glob,subprocess,threading,re; os.environ['CUDA_VISIBLE_DEVICES']='-1'
sys.path.insert(0,'F:/ls-tts'); import cast,cast2,guard,lines
R='F:/ls-tts'; C=R+'/out/cast'; os.makedirs(C+'/clips',exist_ok=True); os.makedirs(C+'/clipsB',exist_ok=True)
TALK=R+'/gguf/qt-1.7B-Base-Q8.gguf'; CODEC=R+'/gguf/qt-codec.gguf'
V=json.load(open(C+'/voices.json'))          # id -> {ref, text, sex, lang}
ids=sorted(V) if sys.argv[2]=='all' else sys.argv[2].split(',')
BM=len(sys.argv)>3 and sys.argv[3]=='B'; CD='clipsB' if BM else 'clips'
LOOSEARGS=['--temp','1.0','--top-p','0.95','--sub-temp','0.95'] if BM else []
def enc(v,i):
    base=f'{C}/refs/{i}'; os.makedirs(C+'/refs',exist_ok=True)
    if not os.path.exists(base+'.spk'):
        import shutil; shutil.copy(v['ref'],base+'.wav'); open(base+'.txt','w',encoding='utf-8').write(v['text'])
        subprocess.run([R+'/qt/b/qwen-codec.exe','--model',CODEC,'--device','CPU','-i',base+'.wav','--talker',TALK],capture_output=True,creationflags=0x40)
    return base
def run(base,lang,texts,seed,out,ids_):
    if all(os.path.exists(f'{out}/{x}.wav') for x in ids_): return []
    p=subprocess.Popen([R+'/qt/b/qwen-tts.exe','--model',TALK,'--codec',CODEC,'--device','CPU','--lang',lang,'--ref-spk',base+'.spk','--ref-rvq',base+'.rvq','--ref-text',base+'.txt','--seed',str(seed),'--max-new','60',*LOOSEARGS,'--stream-by-line','-o','-'],
        stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=0x40)
    err=[]; threading.Thread(target=lambda:err.extend(p.stderr.read().decode('utf-8','replace').splitlines()),daemon=True).start()
    halt=[]
    def watch():
        while p.poll() is None:
            w=guard.why()
            if w: halt.append(w); p.kill(); return
            time.sleep(2)
    threading.Thread(target=watch,daemon=True).start()
    def feed():
        p.stdin.write(('\n'.join(texts)+'\n').encode('utf-8')); p.stdin.close()
    threading.Thread(target=feed,daemon=True).start()
    data=p.stdout.read(); p.wait()
    if halt: print('halted:',halt[0],flush=True); sys.exit(0)
    parts=[m.start() for m in re.finditer(b'RIFF',data)]
    if len(parts)!=len(texts): print('split mismatch',len(parts),len(texts),err[-3:],flush=True); return err
    for x,a,b in zip(ids_,parts,parts[1:]+[len(data)]):
        w=bytearray(data[a:b]); n=len(w)-44; w[4:8]=(n+36).to_bytes(4,'little'); w[40:44]=n.to_bytes(4,'little'); open(f'{out}/{x}.wav','wb').write(w)
    return err
perf=[]
for k in range(int(sys.argv[1])):
    for i in ids:
        v=V[i]; w=guard.why(True)
        if w: print('halted:',w); sys.exit(0)
        base=enc(v,i)
        if BM:
            if not os.path.exists(base+'L.spk'): print(i,'no loose reference yet: skipped'); continue
            base=base+'L'
        out=f'{C}/{CD}/{i}/{k}'; os.makedirs(out,exist_ok=True); t=time.time()
        e=run(base,'English',[(t.lower() if BM else t) for _,t,_ in lines.ALL],300+k*7+int(i),out,[x for x,_,_ in lines.ALL])
        if v['lang']!='English': e+=run(base,v['lang'],[t for _,t in lines.NATIVE[v['lang']]],300+k*7+int(i),out,[x for x,_ in lines.NATIVE[v['lang']]])
        tt=[float(m.group(1)) for l in e for m in [re.search(r'TTFA ([\d.]+) ms',l)] if m]; tot=[(float(m.group(1)),float(m.group(2))) for l in e for m in [re.search(r'Total ([\d.]+) ms.*audio ([\d.]+) s',l)] if m]
        if tot: perf.append((i,k,tt,tot)); print(i,k,'lines',len(tot),'in',round(time.time()-t),'s; per line median',round(sorted(x for x,_ in tot)[len(tot)//2]/1000,2),'s, first sound',round(sorted(tt)[len(tt)//2]/1000,2) if tt else '-','s, free %.1f'%guard.free(),flush=True)
json.dump(perf,open(f'{C}/perf-{int(time.time())}.json','w'))
print('ALL CLIPS')
