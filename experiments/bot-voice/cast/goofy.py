# How over-acted a take is: measured against the voice's own calm reference (goof study, 2026-12-08:
# rejected clips sat higher in pitch, brighter, with wider and faster pitch swings).
import numpy as np,soundfile as sf,librosa
def feats(a,sr):
    a=np.asarray(a,dtype=np.float32); a=a if a.ndim==1 else a.mean(1)
    if sr!=24000: a=librosa.resample(a,orig_sr=sr,target_sr=24000); sr=24000
    a,_=librosa.effects.trim(a,top_db=35); h=256
    if len(a)<sr*0.15: return None
    r=librosa.feature.rms(y=a,frame_length=1024,hop_length=h)[0]; on=r>r.max()*.08
    f0,v,_=librosa.pyin(a,fmin=65,fmax=500,sr=sr,frame_length=2048,hop_length=h); ok=v&~np.isnan(f0)
    cen=float(np.median(librosa.feature.spectral_centroid(y=a,sr=sr,hop_length=h)[0][on]))
    if ok.sum()<4: return dict(hz=0,sd=0,slew=0,cen=cen,len=len(a)/sr)
    st=12*np.log2(f0[ok]/np.median(f0[ok])); d=np.abs(np.diff(12*np.log2(f0)))/(h/sr); d=d[ok[1:]&ok[:-1]]
    return dict(hz=float(np.median(f0[ok])),sd=float(np.std(np.clip(st,-12,12))),slew=float(np.percentile(d,90)) if len(d) else 0,cen=cen,len=len(a)/sr)
def goof(f,ref,sex,ceil=None):
    # ceil: the pitch past which a take counts as goofy (men 165, women 250; a kid's or a very old voice brings its own:
    # design.py, castspec_ages.py LIMITS)
    if f is None: return 9
    g=0
    if f['hz'] and ref['hz']: g+=max(0,12*np.log2(f['hz']/ref['hz'])-1.5)*.5
    g+=max(0,f['hz']-(ceil if ceil else 165 if sex=='m' else 250))*.03
    if f['len']>0.9:
        g+=max(0,f['sd']-(ref['sd']+1.0))*.8+max(0,f['slew']/max(ref['slew'],30)-1.3)*2
    g+=max(0,f['cen']/ref['cen']-1.2)*3
    return g
