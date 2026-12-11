# tts_live.py: live bot lines for gm_botvoice (gm_botvoice_live host:port), where the voice model is installed.
# One request per connection: "SAY\tvoice\tlanguage\ttext\n" -> "OK\t<base64 of the .lsv>\n" or "ERR\twhy\n".
# The voice's fingerprint (fp.pt) goes into 1.7B-CustomVoice in place of a built-in speaker, a mood instruction
# from the line, the quick casual pace; two takes in one batch, the more ordinary one kept (pitch/brightness against
# the voice's own bake, length); silence trimmed; then lsv-encode (Opus 24 kHz 32 kbps), like the made-ahead lines.
#   python tts_live.py --pack F:/ls-tts/out/v2 --enc F:/ls-tts/enc/target/release/lsv-encode.exe [--port 27240] [--host 0.0.0.0]
import argparse,base64,json,os,re,socketserver,subprocess,sys,tempfile,threading,time
import numpy as np,soundfile as sf,torch,librosa
ap=argparse.ArgumentParser(); ap.add_argument('--pack',required=True); ap.add_argument('--enc',required=True)
ap.add_argument('--model',default='F:/ls-tts/models/1.7B-CustomVoice'); ap.add_argument('--port',type=int,default=27240); ap.add_argument('--host',default='127.0.0.1')
ap.add_argument('--log',default=''); a=ap.parse_args()
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import goofy
V=json.load(open(a.pack+'/voices.json')); FP=torch.load(a.pack+'/fp.pt'); ID={n:i+1 for i,n in enumerate(sorted(n for n,v in V.items() if v.get('keep')))}
from qwen_tts import Qwen3TTSModel
dev='cuda:0' if torch.cuda.is_available() else 'cpu'; dt=torch.float16 if dev!='cpu' else torch.float32
cv=Qwen3TTSModel.from_pretrained(a.model,device_map=dev,dtype=dt,attn_implementation='sdpa'); lock=threading.Lock()
PACE=" Quick, casual pace, talking to friends on a headset."
def mood(t):
    l=t.lower()
    if re.search(r'\b(lol|haha|lmao|xd)\b',l): return "Amused, a little laugh."
    if re.search(r'\b(fuck|shit|wtf|ffs|ugh|bs)\b',l) or t.count('!')>=2: return "Frustrated, a short outburst."
    if re.search(r'\b(nice|gg|wp|ty|thanks|good)\b',l): return "Friendly and casual."
    if t.rstrip().endswith('?'): return "Curious, casual question."
    if re.search(r'\b(rush|go|help|back|low|bomb|plant|defus|watch|careful)\b',l): return "Alert and quick, calling it out."
    return "Casual and relaxed."
def tighten(x,sr):
    x,_=librosa.effects.trim(x,top_db=40); iv=librosa.effects.split(x,top_db=38,frame_length=1024,hop_length=256)
    if len(iv)<2: return x
    o=[x[iv[0][0]:iv[0][1]]]
    for (s0,e0),(s1,e1) in zip(iv,iv[1:]): o+=[x[e0:e0+min(s1-e0,int(.2*sr))],x[s1:e1]]
    return np.concatenate(o)
def make(voice,text):
    v=V[voice]; e=FP[voice].to(cv.model.device).to(dt); n=2; ins=mood(text)+PACE
    ids=cv._tokenize_texts([cv._build_assistant_text(text)]*n); ii=[cv._tokenize_texts([cv._build_instruct_text(ins)])[0]]*n
    vcp=dict(ref_spk_embedding=[e]*n,x_vector_only_mode=[True]*n,ref_code=[None]*n,icl_mode=[False]*n)
    mx=int(min(240,max(40,len(text)*1.2)))
    with lock, torch.no_grad():
        codes,_=cv.model.generate(input_ids=ids,instruct_ids=ii,languages=['auto']*n,voice_clone_prompt=vcp,non_streaming_mode=True,**cv._merge_generate_kwargs(temperature=0.7,subtalker_temperature=0.7,max_new_tokens=mx))
        w,sr=cv.model.speech_tokenizer.decode([{"audio_codes":c} for c in codes])
    best=None; expect=max(0.4,len(re.findall(r'[aeiouy]+',text.lower()))/5.0)
    for x in w:
        x=tighten(np.asarray(x,dtype=np.float32),sr); d=len(x)/sr
        if d<0.2: continue
        g=goofy.goof(goofy.feats(x,sr),v['feat'],v['sex'])+abs(np.log(d/expect))
        if best is None or g<best[0]: best=(g,x)
    if best is None: raise RuntimeError('no usable take')
    with tempfile.TemporaryDirectory() as td:
        wav,lsv=td+'/l.wav',td+'/l.lsv'; sf.write(wav,best[1],24000,subtype='PCM_16')
        subprocess.run([a.enc,wav,lsv,str(ID.get(voice,1))],check=True,capture_output=True)
        return open(lsv,'rb').read()
class H(socketserver.StreamRequestHandler):
    def handle(s):
        t0=time.time()
        try:
            line=s.rfile.readline(2048).decode('utf-8','replace').rstrip('\r\n'); f=line.split('\t')
            if len(f)<4 or f[0]!='SAY' or f[1] not in V or not f[3].strip(): raise ValueError('bad request')
            data=make(f[1],f[3][:180]); s.wfile.write(b'OK\t'+base64.b64encode(data)+b'\n')
            msg=f'{f[1]}: {f[3]!r} {len(data)} B in {time.time()-t0:.2f} s'
        except Exception as ex:
            s.wfile.write(('ERR\t%s\n'%str(ex)[:100]).encode()); msg=f'error {ex}'
        print(msg,flush=True)
        if a.log: open(a.log,'a',encoding='utf-8').write(time.strftime('%H:%M:%S ')+msg+'\n')
class S(socketserver.ThreadingTCPServer): allow_reuse_address=True; daemon_threads=True
make(next(iter(ID)),"okay.")  # warm up
print(f'tts_live on {a.host}:{a.port}, {len(ID)} voices, {dev}',flush=True)
S((a.host,a.port),H).serve_forever()
