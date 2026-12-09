# ab2.py: X = B as it is now; Y = B with better references (emotional, mid-sentence clips of the voice
# itself, the most natural kept) and looser, unfinished lines with small non-speech sounds
import os,sys,json,glob,subprocess,shutil; os.environ['CUDA_VISIBLE_DEVICES']='-1'
import numpy as np,soundfile as sf,librosa,torch; torch.set_num_threads(4)
sys.path.insert(0,'F:/ls-tts'); import guard,goofy,abtest_lib as L; from exact import check,check_ref; from game import real; from score import wer; from loose import LOOSE
R='F:/ls-tts'; C=R+'/out/cast'; O=R+'/out/ab2'; os.makedirs(O,exist_ok=True); V=json.load(open(C+'/voices.json'))
VOICES=['08','14','02']
XL=["nah man, they're like... stacked B. just go A.","dude I hit him like, four times. how's he not dead","yeah my bad, I- I thought you were still B."]
YL=["nah man they're like... stacked B, just go A","dude I hit him like four times, how's he not dead","heh, yeah my bad, I- I thought you were still B"]
EMO={'e1':"no, dude, like- he was literally right there, and I just... pff, I don't know, man. my mouse just died or something. whatever.",
     'e2':"ha, okay, no, that was- that was actually so dumb. why did I even peek that. oh my god, I'm so bad.",
     'e3':"mm, yeah, I'm kinda dead honestly. like, one more map and then I'm- I'm actually going to bed."}
def enc(wav,txt,dst):
    if os.path.exists(dst+'.spk'): return
    a,sr=sf.read(wav,dtype='float32'); a,_=librosa.effects.trim(a,top_db=40); a=np.concatenate([a,np.zeros(int(.5*sr),np.float32)])
    sf.write(dst+'.wav',a,sr,subtype='PCM_16'); open(dst+'.txt','w').write(txt)
    subprocess.run([R+'/qt/b/qwen-codec.exe','--model',L.COD,'--device','CPU','-i',dst+'.wav','--talker',L.TAL],capture_output=True,creationflags=0x40)
def score_take(f,text,v,natural=True):
    a,sr=sf.read(f); ok,h=check(text,a,sr)
    if not ok: return None,h
    ft=goofy.feats(a,sr); return goofy.goof(ft,v['feat'],v['sex'])+(L.even(a,sr)[0] if natural else 0)+3*wer(text,h)+max(0,ft['len']-(0.6+0.42*len(text.split())))*1.5,h
def best_of(base,text,seed0,n,tag,v):
    best=None
    for k in range(n):
        f=f'{O}/{tag}_{k}.wav'; L.tts(base,text,seed0+k,f,True)
        b,h=score_take(f,text,v)
        print('  ',tag,k,'BAD' if b is None else round(b,2),'|',h,flush=True)
        if b is not None and (best is None or b<best[0]): best=(b,f,h)
    return best
for vid in VOICES:
    v=V[vid]; lb=f'{C}/refs/{vid}L'
    if not os.path.exists(lb+'.spk'):
        r=subprocess.run([sys.executable,R+'/castB.py',vid],capture_output=True,text=True,encoding='utf-8',errors='replace'); print(r.stdout[-600:],flush=True)
        if not os.path.exists(lb+'.spk'): sys.exit('halted: no loose reference for '+vid)
    # Y's references: three emotional clips of the same voice, the two most natural whole ones kept
    refs=[]
    for e,t in EMO.items():
        for k in range(4):
            f=f'{O}/ref_{vid}_{e}_{k}.wav'
            if not os.path.exists(f): L.tts(lb,t,3100+k,f,True,maxnew=300)
            a,sr=sf.read(f); ok,h=check_ref(t,a,sr); d=len(a)/sr
            if not ok or d>13: print('  ref',vid,e,k,'not whole |',h,flush=True); continue
            ev,info=L.even(a,sr); g=goofy.goof(goofy.feats(a,sr),v['feat'],v['sex'])
            print('  ref',vid,e,k,round(ev+g,2),info,'goof',round(g,2),flush=True); refs.append((ev+g,f,t,f'{e}{k}'))
    refs.sort(); keep=refs[:2]
    for _,f,t,name in keep: enc(f,t,f'{O}/R_{vid}_{name}')
    print(vid,'new references:',[n for *_,n in keep],flush=True)
    for i,(xt,yt) in enumerate(zip(XL,YL)):
        x=best_of(lb,xt,4100,6,f'X_{vid}_{i}',v)
        ys=[best_of(f'{O}/R_{vid}_{name}',yt,5100,4,f'Y_{vid}_{i}_{name}',v) for *_,name in keep]
        ys=[y for y in ys if y]
        if not x or not ys: sys.exit(f'halted: no clean take {vid} {i}')
        y=min(ys); shutil.copy(x[1],f'{O}/pick_X_{vid}_{i}.wav'); shutil.copy(y[1],f'{O}/pick_Y_{vid}_{i}.wav')
        print(vid,i,'X',os.path.basename(x[1]),round(x[0],2),'|',x[2],'  Y',os.path.basename(y[1]),round(y[0],2),'|',y[2],flush=True)
os.makedirs(O+'/final',exist_ok=True)
for i in range(3):
    for m in 'XY':
        parts=[]
        for vid in VOICES:
            a,sr=sf.read(f'{O}/pick_{m}_{vid}_{i}.wav',dtype='float32'); a,sr=L.lightmic(a,sr); b,s=real(a,sr); parts+=[b,np.zeros(int(.9*s),np.float32)]
        sf.write(f'{O}/final/{i+1}{m}.wav',np.concatenate(parts),24000)
print('AB2 DONE')
