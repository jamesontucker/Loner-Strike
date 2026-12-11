# vlib.py: shared helpers for the 2.0 voice cast (PC GPU): Whisper on the GPU, blends, centered similarity,
# the bake (Base, x-vector-only prompt with the fingerprint swapped in), silence tightening
import os,sys,ast,re,json; sys.path.insert(0,'F:/ls-tts')
import numpy as np,soundfile as sf,librosa,torch,goofy,score,exact,guard
B='F:/ls-tts'; O=B+'/out/mac'; V2=B+'/out/v2'; os.makedirs(V2,exist_ok=True)
_w={}
def hear(a,sr,lang='English'):
    m='en' if lang in (None,'English') else score.LANG[lang]
    if m not in _w:
        from transformers import WhisperProcessor,WhisperForConditionalGeneration as W
        p=B+'/models/whisper' if m=='en' else B+'/models/whisper-m'
        _w[m]=(WhisperProcessor.from_pretrained(p),W.from_pretrained(p,torch_dtype=torch.float16).to('cuda:0').eval())
    pr,mo=_w[m]; x=pr(librosa.resample(np.asarray(a,dtype=np.float32),orig_sr=sr,target_sr=16000),sampling_rate=16000,return_tensors='pt').input_features.to('cuda:0',torch.float16)
    kw={} if m=='en' else dict(language=m,task='transcribe')
    with torch.no_grad(): return pr.batch_decode(mo.generate(x,max_new_tokens=80,**kw),skip_special_tokens=True)[0]
exact.hear=hear; score.hear=hear
def stop():
    w=guard.why()
    if w: print('halted:',w,flush=True); sys.exit(0)
def _lit(path,name):
    for n in ast.parse(open(path,encoding='utf-8').read()).body:
        if isinstance(n,ast.Assign) and getattr(n.targets[0],'id','')==name: return ast.literal_eval(n.value)
BAKE=_lit(B+'/phase4pc.py','BAKE')
def blend(a,b,t=0.5):
    a,b=a.ravel().float(),b.ravel().float(); x=(1-t)*a+t*b; return x/x.norm()*((1-t)*a.norm()+t*b.norm())
def move(e,d):
    e=e.ravel().float(); x=e+d; return x/x.norm()*e.norm()
def csim(a,b,mu): return float(torch.nn.functional.cosine_similarity(a.ravel().float()-mu,b.ravel().float()-mu,dim=0))
def ref_path(k):
    for p in (f'{O}/neww/{k}.wav',f'{O}/new/{k}.wav',f'{B}/out/macpack/refs/{k}.wav'):
        if os.path.exists(p): return p
def tighten(a,sr):
    a,_=librosa.effects.trim(a,top_db=40); iv=librosa.effects.split(a,top_db=38,frame_length=1024,hop_length=256)
    if len(iv)<2: return a
    out=[a[iv[0][0]:iv[0][1]]]
    for (s0,e0),(s1,e1) in zip(iv,iv[1:]): out+=[a[e0:e0+min(s1-e0,int(.2*sr))],a[s1:e1]]
    return np.concatenate(out)
BATCH=int(os.environ.get("VBATCH","6"))
HZ={'m':(78,165),'f':(150,262)}
class Baker:
    def __init__(s):
        from qwen_tts import Qwen3TTSModel
        s.m=Qwen3TTSModel.from_pretrained(B+'/models/1.7B-Base',device_map='cuda:0',dtype=torch.float16,attn_implementation='sdpa')
        s.tmpl=s.m.create_voice_clone_prompt(ref_audio=f'{B}/out/macpack/refs/08.wav',x_vector_only_mode=True)
    def xvec(s,path): return s.m.create_voice_clone_prompt(ref_audio=path,x_vector_only_mode=True)[0].ref_spk_embedding.float().cpu()
    def bake(s,name,e,lang,sex,parent=None,tries=3,seed=700):
        return s.bake_many([(name,e,lang,sex,parent)],tries,seed)[name]
    def bake_many(s,jobs,tries=3,seed=700):
        """jobs: (name, fingerprint, language, sex, parent feats or None); every take of every job in one batch ->
        {name: (fingerprint, feats) of its best whole, calm, not goofy take, or None}"""
        import copy
        os.makedirs(V2+'/bake',exist_ok=True); todo=[]
        done=lambda name:os.path.exists(f'{V2}/bake/{name}.wav') and not os.path.exists(f'{V2}/bake/{name}_0.wav')
        for name,e,lang,sex,parent in jobs:
            for k in range(tries):
                f=f'{V2}/bake/{name}_{k}.wav'
                if not done(name) and not os.path.exists(f):
                    it=copy.copy(s.tmpl[0]); r=it.ref_spk_embedding; it.ref_spk_embedding=e.reshape(r.shape).to(r.dtype).to(r.device); todo.append((f,BAKE[lang],lang,it))
        for i in range(0,len(todo),BATCH):
            stop(); ch=todo[i:i+BATCH]; torch.manual_seed(seed+i)
            w,sr=s.m.generate_voice_clone(text=[t for _,t,_,_ in ch],language=[l for _,_,l,_ in ch],voice_clone_prompt=[it for _,_,_,it in ch],max_new_tokens=220)
            for (f,_,_,_),x in zip(ch,w): sf.write(f,x,sr)
        out={}
        for name,e,lang,sex,parent in jobs:
            t=BAKE[lang]; best=None
            if done(name): f=f'{V2}/bake/{name}.wav'; out[name]=(s.xvec(f),goofy.feats(*sf.read(f))); continue
            for k in range(tries):
                f=f'{V2}/bake/{name}_{k}.wav'; au,sr=sf.read(f); ok,h=exact.check(t,au,sr,lang)
                if not ok: continue
                ft=goofy.feats(au,sr)
                if not ft or not (HZ[sex][0]<=ft['hz']<=HZ[sex][1]) or ft['sd']>3.9 or ft['slew']>62: continue
                g=goofy.goof(ft,parent,sex) if parent else 0
                if g>1.0: continue
                sc=max(0,ft['sd']-3.4)+max(0,ft['slew']-56)/20+4*score.wer(t,h)+g
                if best is None or sc<best[0]: best=(sc,f,ft)
            if not best: out[name]=None; continue
            os.replace(best[1],f'{V2}/bake/{name}.wav')
            for k in range(tries):
                try: os.remove(f'{V2}/bake/{name}_{k}.wav')
                except OSError: pass
            out[name]=(s.xvec(f'{V2}/bake/{name}.wav'),best[2])
        return out
