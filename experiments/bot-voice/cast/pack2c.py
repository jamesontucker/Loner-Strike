# pack2c.py <pack-1 gm_botvoice> <2b takes dir> <out takes dir> <ls-tts port>: voice pack 2c. The 2b takes as they
# are, plus "ez" and "brb" for the voices 2b had none of, said from other input text as players say them on a mic:
# ez as "E Z", "ee-zee" or "easy", brb as "B R B" or "be right back" (each form 3 tries, in that order; a voice's
# take is the first form that passes, so it says one form). A take is kept only when both Whispers (small.en and
# multilingual small) hear the line. Resumable; exits 75 between voices when the GPU is wanted (F:\gpu-want) or the
# user's game runs.
import os,sys,socket,base64,subprocess,time,json,shutil,ast
sys.path.insert(0,'F:/ls-tts')
import numpy as np,soundfile as sf,librosa,torch
SRC,OLD,OUT,PORT=sys.argv[1],sys.argv[2],sys.argv[3],int(sys.argv[4])
FORMS={'ez':['E Z','ee-zee','easy'],'brb':['B R B','be right back']}
# (what counts as hearing the line, by its letters)
HEARD={'ez':r'(ez|eez|ezz|eezee|ezee|eeze|eezy|easy|eazy)','brb':r'(brb|berightback)'}
ENC='F:/ls-tts/lsv-encode.exe'
here=os.path.dirname(os.path.abspath(__file__))
s=open(os.path.join(here,'pack2.py'),encoding='utf-8').read()
NEW=ast.literal_eval(s[s.index('NEW=[')+4:s.index(']\ndev=')+1])
# (the known mishearings, by their letters alone: "Fulbye", "FULL BY" and "Ful-bye" are one mishearing spelled three ways)
import re
ALIAS={'ez':r'(easy|ez|eez|ezz)','brb':r'(brb|berightback)','rusha':r'(russia|rusha|rushay|rusheh)',
       'fullbuy':r'ful{1,2}(bye|by|buy)','eco':r'(echo|eco|ecco|ekko|eko)thisround'}
dev='cuda:0'; dt=torch.float16
from transformers import WhisperProcessor,WhisperForConditionalGeneration as W
def load(p): return WhisperProcessor.from_pretrained(p),W.from_pretrained(p,torch_dtype=dt).to(dev).eval()
p1,m1=load('F:/ls-tts/models/whisper'); p2,m2=load('F:/ls-tts/models/whisper-m')
def run(pr,mo,a,sr,**kw):
    x=pr(librosa.resample(np.asarray(a,dtype=np.float32),orig_sr=sr,target_sr=16000),sampling_rate=16000,return_tensors='pt').input_features.to(dev,dt)
    with torch.no_grad(): return pr.batch_decode(mo.generate(x,max_new_tokens=60,**kw),skip_special_tokens=True)[0]
hear1=lambda a,sr,lang='English':run(p1,m1,a,sr)
hear2=lambda a,sr:run(p2,m2,a,sr,language='en',task='transcribe')
import score,exact; score.hear=hear1; exact.hear=hear1
from score import wer
def says(text,h):
    hw,tw=exact.words(h),exact.words(text)
    return bool(hw and tw) and exact.same(hw[0],tw[0]) and exact.same(hw[-1],tw[-1]) and wer(' '.join(tw),' '.join(hw))<=0.25 and abs(len(hw)-len(tw))<=1
def alias(lid,h): return lid in ALIAS and re.fullmatch(ALIAS[lid],re.sub(r'[^a-z]','',h.lower())) is not None
def judge(lid,lsv):
    f=f'{OUT}/_tmp/t.lsv'; open(f,'wb').write(lsv); w=f'{OUT}/_tmp/t.wav'
    subprocess.run([ENC,f,'--decoded',w],check=True,capture_output=True)
    a,sr=sf.read(w,dtype='float32')
    h1=hear1(a,sr); h2=hear2(a,sr)
    ok=lambda h: re.fullmatch(HEARD[lid],re.sub(r'[^a-z]','',h.lower())) is not None
    return ok(h1) and ok(h2),h1,h2
def say(voice,lang,text):
    s=socket.create_connection(('127.0.0.1',PORT),timeout=40); s.sendall(f'SAY\t{voice}\t{lang}\t{text}\n'.encode()); b=b''
    while not b.endswith(b'\n'):
        c=s.recv(65536)
        if not c: break
        b+=c
    s.close(); a=b.decode(errors='replace').strip()
    if not a.startswith('OK\t'): raise RuntimeError(a[:120])
    return base64.b64decode(a[3:])
def want_gpu_back():
    if os.path.exists('F:/gpu-want') and 'voice pack 2c agent' not in open('F:/gpu-want',errors='replace').read(): return True
    r=subprocess.run(['tasklist','/FI','IMAGENAME eq hl.exe','/V','/FO','CSV','/NH'],capture_output=True,text=True)
    return 'hl.exe' in r.stdout.lower()
V=[l.split() for l in open(SRC+'/voices.ini',encoding='utf-8') if l.strip() and not l.startswith((';','#'))]
os.makedirs(OUT+'/_tmp',exist_ok=True); log=open(OUT+'/_pack2c.log','a',buffering=1)
c={}; t0=time.time()
for vi,row in enumerate(V):
    name,lang=row[0],row[3]
    if want_gpu_back(): print('YIELD',vi,flush=True); sys.exit(75)
    for lid in FORMS:
        dst=f'{OUT}/{name}/{lid}.lsv'
        if os.path.exists(dst) or os.path.exists(dst+'.none'): continue
        st=None; h1=h2=''; form=''
        for form in FORMS[lid]:
            for k in range(3):
                try: data=say(name,lang,form)
                except Exception as e: h1=str(e); continue
                good,h1,h2=judge(lid,data)
                if good: open(dst,'wb').write(data); st='new'; break
            if st: break
        if not st: st='FAIL'; form=''; open(dst+'.none','w',encoding='utf-8').write(h1+' | '+h2)
        log.write(f'{name}\t{lid}\t{st}\t{form}\t{h1.strip()[:50]}\t{h2.strip()[:50]}\n')
        c[(lid,st,form)]=c.get((lid,st,form),0)+1
    print(f'{vi+1}/{len(V)} {name} {c} {time.time()-t0:.0f}s',flush=True)
json.dump({'lines':[[i,t,p] for i,t,p in NEW]},open(OUT+'/_new_lines.json','w'))
print('ALL DONE',c,flush=True)
