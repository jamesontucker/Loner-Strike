# how ordinary a take sounds: words right, pace, pitch movement, pauses
import re,numpy as np,librosa,torch
_w={}
LANG={'German':'de','Russian':'ru','Portuguese':'pt','French':'fr','Spanish':'es','Italian':'it'}
def hear(a,sr,lang='English'):
    """what Whisper hears: small.en for English, multilingual small (told the language) for the rest"""
    m='en' if lang in (None,'English') else LANG[lang]
    if m not in _w:
        from transformers import WhisperProcessor,WhisperForConditionalGeneration as W
        p='F:/ls-tts/models/whisper' if m=='en' else 'F:/ls-tts/models/whisper-m'
        _w[m]=(WhisperProcessor.from_pretrained(p),W.from_pretrained(p,torch_dtype=torch.float32))
    pr,mo=_w[m]; x=pr(librosa.resample(np.asarray(a,dtype=np.float32),orig_sr=sr,target_sr=16000),sampling_rate=16000,return_tensors='pt').input_features
    kw={} if m=='en' else dict(language=m,task='transcribe')
    return pr.batch_decode(mo.generate(x,max_new_tokens=80,**kw),skip_special_tokens=True)[0]
FILL={'uh','um','ah','oh','heh','hah','ha','pff','pfft','mm','hmm','mhm','äh','ähm','э','ээ','э-э','euh','eh','ehm','é','hm'}
N=lambda t:[w for w in re.sub(r"[^\w' ]",' ',t.lower().replace('’',"'").replace('okay','ok').replace('gonna','going to').replace('ё','е')).split() if w not in FILL]
def wer(a,b):
    a,b=N(a),N(b); d=list(range(len(b)+1))
    for i,x in enumerate(a,1):
        p,d[0]=d[0],i
        for j,y in enumerate(b,1): p,d[j]=d[j],min(d[j]+1,d[j-1]+1,p+(x!=y))
    return d[-1]/max(1,len(a))
syl=lambda t:sum(max(1,len(re.findall(r'[aeiouy]+',re.sub(r'e$','',w)))) for w in re.findall(r"[a-z']+",t.lower()))
def score(a,sr,text,words=True):
    a=np.asarray(a,dtype=np.float32); r=librosa.feature.rms(y=a,frame_length=1024,hop_length=256)[0]; on=r>r.max()*.06; ix=np.where(on)[0]
    if len(ix)<5: return dict(bad=99)
    L=(ix[-1]-ix[0])*256/sr; gap=0;run=0
    for v in on[ix[0]:ix[-1]]: run=0 if v else run+1; gap=max(gap,run*256/sr)
    rate=syl(text)/max(.2,L-max(0,gap-.25))
    f,v,_=librosa.pyin(a,fmin=65,fmax=450,sr=sr,frame_length=2048,hop_length=512); f=f[v&~np.isnan(f)]; s=12*np.log2(f/np.median(f)) if len(f)>5 else np.zeros(2); sd=float(np.std(np.clip(s,-10,10))); up=float(np.percentile(s,97))
    db=20*np.log10(r[ix]+1e-5); dyn=float(np.percentile(db,90)-np.percentile(db,20))
    o=dict(len=round(L,2),rate=round(rate,1),sd=round(sd,1),up=round(up,1),gap=round(gap,2),hz=round(float(np.median(f)) if len(f) else 0))
    bad=max(0,rate-6)*.8+max(0,3.8-rate)*.9+max(0,sd-3)*.9+max(0,1.2-sd)*.8+max(0,up-7)*.25+max(0,gap-.55)*1.5
    if words: o['wer']=round(wer(text,hear(a,sr)),2); bad+=o['wer']*4
    o['bad']=round(bad,2); return o
