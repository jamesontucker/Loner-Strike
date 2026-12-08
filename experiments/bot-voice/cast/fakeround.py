# fakeround.py: one team's voice chat over a round of de_dust2, as it would sound in the game.
import sys as _s; _s.path.insert(0,'F:/ls-tts'); import guard as _g
if _g.why(True): print('halted:',_g.why(True)); _s.exit(0)
# Made-ahead clips ("clip") and lines made at the time ("live", here made the same way, best of 3).
import os,sys,json,subprocess,re,numpy as np,soundfile as sf,librosa; os.environ['CUDA_VISIBLE_DEVICES']='-1'
sys.path.insert(0,'F:/ls-tts'); import goofy,guard; from game import game,real; from score import hear,wer; from exact import check; import abtest_lib as Lb
R='F:/ls-tts'; C=R+'/out/cast'; V=json.load(open(C+'/voices.json'))
WHO={'Ozzy':('08','headset'),'Dad':('01','ok'),'Kai':('33','cheap'),'Mel':('14','ok')}
# (seconds, who, kind, clip id or words)  freeze time, the push, a death, a clutch (quiet), the end
T=[(0.5,'Ozzy','live',"okay, I got B."),(2.3,'Dad','live',"yeah, I'll go with you."),(5.2,'Mel','live',"I can drop somebody an M4, I've got money."),
(8.4,'Kai','clip','thanks'),(16.5,'Ozzy','live',"two B. two B, upper tunnels."),(18.0,'Dad','clip','omw'),(22.6,'Ozzy','clip','fuck'),
(23.6,'Ozzy','clip','heslow'),(26.0,'Mel','clip','nicetry'),(31.0,'Kai','clip','oneleft'),(33.2,'Dad','live',"he's in the tunnel, I think. I'll wait for him."),
(46.5,'Mel','clip','omg'),(47.1,'Ozzy','clip','niceone'),(48.6,'Kai','clip','laugh'),(50.4,'Dad','live',"ha, okay. I'm too old for this."),(53.8,'Ozzy','live',"nice, let's go.")]
def live(vid,text,n):
    base=f'{C}/refs/{vid}L'; best=None
    for k in range(6):
        if guard.why(): sys.exit('halted '+str(guard.why()))
        o=f'{R}/out/fake/{vid}_{n}_{k}.wav'
        if not os.path.exists(o):
            p=subprocess.run([R+'/qt/b/qwen-tts.exe','--model',R+'/gguf/qt-1.7B-Base-Q8.gguf','--codec',R+'/gguf/qt-codec.gguf','--device','CPU','--lang','English','--ref-spk',base+'.spk','--ref-rvq',base+'.rvq','--ref-text',base+'.txt','--seed',str(40+k),'--max-new','80','--temp','1.0','--top-p','0.95','--sub-temp','0.95','-o',o],input=text.encode(),capture_output=True,creationflags=0x40)
        a,sr=sf.read(o); ok,h=check(text,a,sr)
        if not ok: continue
        f=goofy.feats(a,sr); b=goofy.goof(f,V[vid]['feat'],V[vid]['sex'])+4*wer(text,h)+Lb.even(a,sr)[0]
        if best is None or b<best[0]: best=(b,o)
    if best is None: sys.exit(f'no clean take of: {text}')
    return best[1]
os.makedirs(R+'/out/fake',exist_ok=True)
out=np.zeros(24000*60,dtype=np.float32); log=[]
for n,(t,who,kind,what) in enumerate(T):
    vid,mic=WHO[who]; f=live(vid,what,n) if kind=='live' else f'{C}/bestB/{vid}/{what}.wav'
    a,sr=sf.read(f,dtype='float32'); a=a if sr==24000 else librosa.resample(a,orig_sr=sr,target_sr=24000)
    a,_=librosa.effects.trim(a,top_db=38); a=a/max(1e-4,np.sqrt((a**2).mean()))*.08
    a,_=Lb.lightmic(a,24000); b,s=real(a,24000)
    i=int(t*24000); out[i:i+len(b)]+=b[:len(out)-i]; log.append(f'{t:5.1f}s  {who:5} ({kind}) {what if kind=="live" else open(R+"/lines.py").read().split(chr(39)+what+chr(39))[1].split(chr(39))[1]}')
out=out[:int(24000*57)]; out=np.clip(out/max(.2,np.abs(out).max()/0.9),-1,1)
sf.write(R+'/out/fake/fake-round.wav',out,24000); open(R+'/out/fake/fake-round.txt','w').write('\n'.join(log)); print('\n'.join(log)); print('FAKE DONE')
