# pack2.py <pack-1 gm_botvoice dir> <out gm_botvoice dir> <ls-tts port> [voices...]: the voice pack's version 2 takes:
# the chat lines bots type most that pack 1 has no line for (from the bench's Play and Career nights, 2026-12-11), in
# every voice, by ls-tts (Qwen3-TTS CustomVoice with the voice's own fingerprint, as live lines are made), each take
# decoded as the game plays it (lsv-encode --decoded) and checked by Whisper (F:/ls-tts exact.check: first and last
# words, few differences); up to 3 tries, a voice with none passing skips that line. Resumable (a voice/line already
# made is kept). Exits 75 between voices when the GPU is wanted elsewhere (F:\gpu-want) or the user's game runs.
import os,sys,socket,base64,subprocess,time,json
sys.path.insert(0,'F:/ls-tts')
import numpy as np,soundfile as sf,librosa,torch
SRC,OUT,PORT=sys.argv[1],sys.argv[2],int(sys.argv[3]); ONLY=sys.argv[4:]
ENC='F:/ls-tts/lsv-encode.exe'
NEW=[ # id, what's said, the phrases bot chat types for it
 ('lit',"lit","lit|he's lit|hes lit|tagged|tagged him|hit him|i hit him|hit|tagg|lit him|one shot|1 shot"),
 ('planted',"planted","planted|bomb planted|its planted|it's planted|planted a|planted b"),
 ('rushb',"rush b","rush b|b rush|rushing b|lets rush b|let's rush b|all b"),
 ('rusha',"rush a","rush a|a rush|rushing a|lets rush a|let's rush a|all a"),
 ('fallback',"fall back","fall back|falling back|back back|go back"),
 ('flash',"flash out","flash|flashing|flash out|flashbang|flash in"),
 ('smoke',"smoke out","smoke|smoking|smoke out|smoke mid"),
 ('eco',"eco this round","eco|eco round|eco this round|lets eco|let's eco|save|saving|save it"),
 ('fullbuy',"full buy","full buy|buy|buy up|force|force buy|lets buy|let's buy"),
 ('dropme',"can someone drop me","drop me|need a drop|drop pls|can someone drop|someone drop|can someone drop me|drop me an ak|drop awp|need drop"),
 ('wp',"well played","wp|well played|nice round|nice spray|nice shots|wp all"),
 ('ez',"ez","ez|easy|too easy|ez game|ez round"),
 ('lucky',"so lucky","lucky|so lucky|lucky shot|lucky wallbang|lucky bastard"),
 ('reload',"reloading","reloading|reload|im reloading|i'm reloading"),
 ('there',"right there","there|there there|right there|he's there|hes there|over there"),
 ('where',"where are they","where|where are they|where is he|where were they|idk where they were|wheres the bomb|where's the bomb"),
 ('behind',"behind you","behind you|behind|behind us|he's behind you|hes behind you"),
 ('followme',"follow me","follow me|with me|on me|stick with me|stack with me"),
 ('push',"go go go","push|lets push|let's push|push push|go go go|go go|push in|lets go|let's go"),
 ('insane',"that was insane","insane|sick|clean|so clean|beast|what a shot|nice flick"),
 ('hacker',"he's hacking","hacker|hacks|aimbot|wallhack|he's hacking|hes hacking|how do u even aim|how do you even aim"),
 ('brb',"brb","brb|be right back|gtg|gotta go|afk"),
 ('lag',"so laggy","lag|lagging|im lagging|i'm lagging|so laggy|reg is so bad|this reg|lag spike"),
 ('noob',"what a noob","noob|nub|newbie|what a noob|what a bot"),
 ('camper',"stop camping","camper|camping|stop camping|he's camping|hes camping"),
 ('idk',"i don't know","idk|i dont know|i don't know|no idea|dunno"),
 ('nice2',"nice one man","nice one man|nice one bro|nice one dude"),
 ('stillone',"still one there","still one|still one there|one more there|one still there"),
]
dev='cuda:0' if torch.cuda.is_available() else 'cpu'; dt=torch.float16 if dev!='cpu' else torch.float32
from transformers import WhisperProcessor,WhisperForConditionalGeneration as W
pr=WhisperProcessor.from_pretrained('F:/ls-tts/models/whisper'); mo=W.from_pretrained('F:/ls-tts/models/whisper',torch_dtype=dt).to(dev).eval()
def hear(a,sr,lang='English'):
    x=pr(librosa.resample(np.asarray(a,dtype=np.float32),orig_sr=sr,target_sr=16000),sampling_rate=16000,return_tensors='pt').input_features.to(dev,dt)
    with torch.no_grad(): return pr.batch_decode(mo.generate(x,max_new_tokens=60),skip_special_tokens=True)[0]
import score,exact; score.hear=hear; exact.hear=hear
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
    if os.path.exists('F:/gpu-want'): return True
    r=subprocess.run(['tasklist','/FI','IMAGENAME eq hl.exe','/V','/FO','CSV','/NH'],capture_output=True,text=True)
    return 'hl.exe' in r.stdout.lower()
V=[l.split() for l in open(SRC+'/voices.ini',encoding='utf-8') if l.strip() and not l.startswith((';','#'))]
tmp=OUT+'/_tmp'; os.makedirs(tmp,exist_ok=True); log=open(OUT+'/_pack2.log','a',buffering=1)
done=fail=0; t0=time.time()
for vi,row in enumerate(V):
    name,lang=row[0],row[3]
    if ONLY and name not in ONLY: continue
    if want_gpu_back(): print('YIELD',vi,flush=True); sys.exit(75)
    os.makedirs(f'{OUT}/{name}',exist_ok=True)
    for lid,text,_ in NEW:
        dst=f'{OUT}/{name}/{lid}.lsv'
        if os.path.exists(dst) or os.path.exists(dst+'.none'): continue
        ok=False; heard=''
        for k in range(3):
            try: data=say(name,lang,text)
            except Exception as e: heard=str(e); continue
            f=f'{tmp}/t.lsv'; open(f,'wb').write(data)
            w=f'{tmp}/t.wav'; subprocess.run([ENC,f,'--decoded',w],check=True,capture_output=True)
            a,sr=sf.read(w,dtype='float32'); good,heard=exact.check(text,a,sr)
            if good: open(dst,'wb').write(data); ok=True; break
        if ok: done+=1
        else: fail+=1; open(dst+'.none','w').write(heard)
        log.write(f'{name}\t{lid}\t{"ok" if ok else "FAIL"}\t{heard.strip()[:60]}\n')
    print(f'{vi+1}/{len(V)} {name} ok {done} fail {fail} {time.time()-t0:.0f}s',flush=True)
json.dump({'lines':[[i,t,p] for i,t,p in NEW]},open(OUT+'/_new_lines.json','w'))
print('ALL DONE',done,fail,flush=True)
