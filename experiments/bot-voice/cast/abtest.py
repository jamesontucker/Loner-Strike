# abtest.py: same lines, two voices: A = current method, B = the most natural version (see notes)
import os,sys,json,glob,subprocess,shutil; os.environ['CUDA_VISIBLE_DEVICES']='-1'
import numpy as np,soundfile as sf,librosa,scipy.signal as sg,torch; torch.set_num_threads(4)
sys.path.insert(0,'F:/ls-tts'); import guard,goofy; from game import real; from score import hear,wer
R='F:/ls-tts'; C=R+'/out/cast'; O=R+'/out/ab'; os.makedirs(O,exist_ok=True)
TAL=R+'/gguf/qt-1.7B-Base-Q8.gguf'; COD=R+'/gguf/qt-codec.gguf'; V=json.load(open(C+'/voices.json'))
VOICES=['08','14']
A=["Nah, they're stacked B. Just go A.","Dude, I hit him like four times. How is he not dead?","Yeah, my bad, I thought you were still B."]
B=["nah man, they're like... stacked B. just go A.","dude I hit him like, four times. how's he not dead","yeah my bad, I- I thought you were still B."]
LOOSE="yeah, no, I- I don't know, man. I think they're, uh... they're just gonna go long again, like every round. we can, like, wait a sec and see, I guess."
def tts(base,text,seed,out,loose):
    if os.path.exists(out): return
    w=guard.why(True)
    if w: sys.exit('halted: '+w)
    x=['--temp','1.0','--top-p','0.95','--sub-temp','0.95'] if loose else []
    subprocess.run([R+'/qt/b/qwen-tts.exe','--model',TAL,'--codec',COD,'--device','CPU','--lang','English','--ref-spk',base+'.spk','--ref-rvq',base+'.rvq','--ref-text',base+'.txt','--seed',str(seed),'--max-new','90',*x,'-o',out],input=text.encode(),capture_output=True,creationflags=0x40)
def even(a,sr):
    """how un-human-ly even a take is: flat pitch, evenly spaced syllables, flat loudness (higher = more AI-like)"""
    a=np.asarray(a,dtype=np.float32); a,_=librosa.effects.trim(a,top_db=35)
    f0,v,_=librosa.pyin(a,fmin=65,fmax=450,sr=sr,frame_length=2048,hop_length=256); f=f0[v&~np.isnan(f0)]
    sd=float(np.std(12*np.log2(f/np.median(f)))) if len(f)>5 else 0
    on=librosa.onset.onset_detect(y=a,sr=sr,hop_length=256,units='time'); iv=np.diff(on); cv=float(np.std(iv)/np.mean(iv)) if len(iv)>2 else 0
    r=librosa.feature.rms(y=a,hop_length=256)[0]; r=r[r>r.max()*.05]; ev=float(np.std(20*np.log10(r+1e-6)))
    return max(0,2.4-sd)*1.0+max(0,0.45-cv)*3+max(0,6-ev)*.3, dict(sd=round(sd,1),cv=round(cv,2),ev=round(ev,1))
def pick(files,text,ref,sex,natural):
    best=None
    for f in files:
        a,sr=sf.read(f); ft=goofy.feats(a,sr)
        if ft is None: continue
        g=goofy.goof(ft,ref,sex); e,info=even(a,sr); w=wer(text,hear(a,sr))
        b=g+3*w+(e if natural else 0)+max(0,ft['len']-(0.6+0.42*len(text.split())))*1.5
        print('  ',os.path.basename(f),'goof',round(g,2),'even',round(e,2),info,'wer',round(w,2),'->',round(b,2),flush=True)
        if best is None or b<best[0]: best=(b,f)
    return best[1]
def lightmic(a,sr):
    """a cheap headset in a room: 120 Hz - 7 kHz, a little compression, a faint noise floor"""
    a=np.asarray(a,dtype=np.float64); a=sg.sosfilt(sg.butter(2,[120,7000],'bandpass',fs=sr,output='sos'),a)
    a=a/max(1e-6,np.abs(a).max()); a=np.tanh(a*1.6)/np.tanh(1.6)
    n=np.random.default_rng(1).normal(size=len(a)); n=sg.sosfilt(sg.butter(1,2500,'lowpass',fs=sr,output='sos'),n); a=a+n/np.std(n)*10**(-52/20)
    return a.astype(np.float32),sr
for vid in VOICES:
    v=V[vid]; base=f'{C}/refs/{vid}'
    # B's reference: the same voice, made to say a loose, hesitant line (6 takes, the least even one kept)
    nb=f'{O}/ref_{vid}_loose'
    if not os.path.exists(nb+'.spk'):
        for k in range(6): tts(base,LOOSE,700+k,f'{O}/loose_{vid}_{k}.wav',True)
        best=None
        for k in range(6):
            a,sr=sf.read(f'{O}/loose_{vid}_{k}.wav'); d=len(a)/sr
            if not 5<d<14: continue
            e,info=even(a,sr); g=goofy.goof(goofy.feats(a,sr),v['feat'],v['sex']); w=wer(LOOSE,hear(a,sr)); b=e+g+2*w
            print('loose ref',vid,k,info,'goof',round(g,2),'wer',round(w,2),'->',round(b,2),flush=True)
            if best is None or b<best[0]: best=(b,k)
        shutil.copy(f'{O}/loose_{vid}_{best[1]}.wav',nb+'.wav'); open(nb+'.txt','w').write(LOOSE)
        subprocess.run([R+'/qt/b/qwen-codec.exe','--model',COD,'--device','CPU','-i',nb+'.wav','--talker',TAL],capture_output=True,creationflags=0x40)
    for i,(ta,tb) in enumerate(zip(A,B)):
        for k in range(3): tts(base,ta,800+k,f'{O}/A_{vid}_{i}_{k}.wav',False)
        for k in range(6): tts(nb,tb,900+k,f'{O}/B_{vid}_{i}_{k}.wav',True)
        print(vid,i,'A',flush=True); fa=pick(sorted(glob.glob(f'{O}/A_{vid}_{i}_?.wav')),ta,v['feat'],v['sex'],False)
        print(vid,i,'B',flush=True); fb=pick(sorted(glob.glob(f'{O}/B_{vid}_{i}_?.wav')),tb,v['feat'],v['sex'],True)
        shutil.copy(fa,f'{O}/pick_A_{vid}_{i}.wav'); shutil.copy(fb,f'{O}/pick_B_{vid}_{i}.wav')
# one file per line and version: both voices, a short gap between; A: the game's path; B: light mic, then the game's path
os.makedirs(O+'/final',exist_ok=True)
for i in range(3):
    for m in 'AB':
        parts=[]
        for vid in VOICES:
            a,sr=sf.read(f'{O}/pick_{m}_{vid}_{i}.wav',dtype='float32')
            if m=='B': a,sr=lightmic(a,sr)
            b,s=real(a,sr); parts+=[b,np.zeros(int(.9*s),np.float32)]
        sf.write(f'{O}/final/{i+1}{m}.wav',np.concatenate(parts),24000)
print('AB DONE')
