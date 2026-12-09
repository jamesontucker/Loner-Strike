# castB.py <ids|all>: B's reference for each voice: the voice itself saying the loose line, a take that
# finished on its own (not cut by the length cap) and says all of its words (Whisper, in its language); ends on silence.
import os,sys,json,subprocess,shutil; os.environ['CUDA_VISIBLE_DEVICES']='-1'
import numpy as np,soundfile as sf,librosa,torch; torch.set_num_threads(4)
sys.path.insert(0,'F:/ls-tts'); import guard,goofy,abtest_lib as L; from loose import LOOSE; from exact import check,check_ref; from score import wer
R='F:/ls-tts'; C=R+'/out/cast'; V=json.load(open(C+'/voices.json')); ids=sorted(V) if sys.argv[1]=='all' else sys.argv[1].split(',')
CAP=300  # frames (12.5 a second): 24 s, far past any of these lines
for vid in ids:
    v=V[vid]; base=f'{C}/refs/{vid}'; nb=f'{C}/refs/{vid}L'
    if os.path.exists(nb+'.spk'): continue
    if not os.path.exists(base+'.spk'):
        shutil.copy(v['ref'],base+'.wav'); open(base+'.txt','w',encoding='utf-8').write(v['text'])
        subprocess.run([R+'/qt/b/qwen-codec.exe','--model',L.COD,'--device','CPU','-i',base+'.wav','--talker',L.TAL],capture_output=True,creationflags=0x40)
    text=LOOSE[v['lang']]; cand=[]
    os.makedirs(f'{C}/loose',exist_ok=True)
    for k in range(6):
        w=guard.why(True)
        if w: print('halted:',w); sys.exit(0)
        f=f'{C}/loose/{vid}_{k}.wav'
        if not os.path.exists(f):
            subprocess.run([R+'/qt/b/qwen-tts.exe','--model',L.TAL,'--codec',L.COD,'--device','CPU','--lang',v['lang'],'--ref-spk',base+'.spk','--ref-rvq',base+'.rvq','--ref-text',base+'.txt','--seed',str(2100+k),'--max-new',str(CAP),'--temp','1.0','--top-p','0.95','--sub-temp','0.95','-o',f],input=text.encode('utf-8'),capture_output=True,creationflags=0x40)
        a,sr=sf.read(f); d=len(a)/sr
        whole=d<CAP/12.5-1 and d>3
        h=''
        if whole: whole,h=check_ref(text,a,sr,v['lang'])
        e,info=L.even(a,sr); g=goofy.goof(goofy.feats(a,sr),v['feat'],v['sex'])
        print(vid,k,'whole' if whole else 'CUT/OFF',round(d,1),'s',info,'goof',round(g,2),('| '+h) if h else '',flush=True)
        if whole and d<16: cand.append((e+g+(2*wer(text,h) if h else 0),f))
    if not cand: print(vid,'NO WHOLE LOOSE REFERENCE: keeps its tidy one',flush=True); continue
    cand.sort(); a,sr=sf.read(cand[0][1],dtype='float32'); a,_=librosa.effects.trim(a,top_db=40); a=np.concatenate([a,np.zeros(int(.5*sr),np.float32)])
    sf.write(nb+'.wav',a,sr,subtype='PCM_16'); open(nb+'.txt','w',encoding='utf-8').write(text)
    subprocess.run([R+'/qt/b/qwen-codec.exe','--model',L.COD,'--device','CPU','-i',nb+'.wav','--talker',L.TAL],capture_output=True,creationflags=0x40)
    print(vid,'loose reference',os.path.basename(cand[0][1]),flush=True)
print('CASTB REFS')
