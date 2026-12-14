# sample2.py <takes dir> <pack1 voices.ini> <out dir>: ~20 random pack-2 clips across sex/age/language, decoded as
# the game plays them (lsv-encode --decoded), each heard again by a different Whisper (multilingual small, CPU)
import os,sys,random,subprocess,ast,re
sys.path.insert(0,'F:/ls-tts')
import numpy as np,soundfile as sf,librosa,torch
TAKES,VINI,OUT=sys.argv[1:4]; os.makedirs(OUT,exist_ok=True)
torch.set_num_threads(4)
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'pack2.py'),encoding='utf-8').read()
NEW=ast.literal_eval(src[src.index('NEW=[')+4:src.index(']\ndev=')+1]); TEXT={i:t for i,t,_ in NEW}
from transformers import WhisperProcessor,WhisperForConditionalGeneration as W
pr=WhisperProcessor.from_pretrained('F:/ls-tts/models/whisper-m'); mo=W.from_pretrained('F:/ls-tts/models/whisper-m').eval()
def hear(a,sr):
    x=pr(librosa.resample(a,orig_sr=sr,target_sr=16000),sampling_rate=16000,return_tensors='pt').input_features
    with torch.no_grad(): ids=mo.generate(x,max_new_tokens=40,language='en',task='transcribe')
    return pr.batch_decode(ids,skip_special_tokens=True)[0].strip()
V=[l.split() for l in open(VINI,encoding='utf-8') if l.strip() and not l.startswith((';','#'))]
random.seed(20261213)
groups={}
for v in V:
    age=int(v[2]); band='16-24' if age<25 else '25-39' if age<40 else '40-55'
    groups.setdefault((v[1],v[3]!='English',band),[]).append(v)
picks=[]
keys=sorted(groups); random.shuffle(keys)
while len(picks)<20:
    for k in keys:
        if len(picks)>=20: break
        v=random.choice(groups[k]); have=[f[:-4] for f in os.listdir(os.path.join(TAKES,v[0])) if f.endswith('.lsv')]
        used={p[1] for p in picks}
        lid=random.choice([h for h in have if h not in used] or have); picks.append((v,lid))
N=lambda s:re.sub(r"[^a-z0-9' ]","",s.lower()).split()
rows=[]
for n,(v,lid) in enumerate(picks,1):
    name=f"{n:02d}_{v[0]}_{'woman' if v[1]=='f' else 'man'}_{v[2]}_{v[3]}_{lid}.wav"
    subprocess.run(['F:/ls-tts/lsv-encode.exe',os.path.join(TAKES,v[0],lid+'.lsv'),'--decoded',os.path.join(OUT,name)],check=True,capture_output=True)
    a,sr=sf.read(os.path.join(OUT,name),dtype='float32')
    h=hear(a,sr); ok=N(h)==N(TEXT[lid])
    rows.append(f"{name}\tsays: {TEXT[lid]}\theard: {h}\t{'same' if ok else 'DIFFERENT'}\t{len(a)/sr:.1f} s")
    print(rows[-1],flush=True)
open(os.path.join(OUT,'transcripts.txt'),'w',encoding='utf-8').write('\n'.join(rows)+'\n')
