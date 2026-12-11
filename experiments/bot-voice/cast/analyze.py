# analyze.py <wav>...: level, peak, clipping, where the sound ends (bandwidth), energy by band
import sys,numpy as np,soundfile as sf,librosa
print(f"{'file':34} {'rms dB':>7} {'peak dB':>7} {'clip%':>6} {'bw kHz':>6} {'0-1k':>6} {'1-3k':>6} {'3-6k':>6} {'6-12k':>6}")
for f in sys.argv[1:]:
    a,sr=sf.read(f); a=a if a.ndim==1 else a.mean(1); a=a.astype(np.float64)
    r=librosa.feature.rms(y=a,frame_length=1024,hop_length=256)[0]; act=r[r>r.max()*.1]
    S=np.abs(librosa.stft(a,n_fft=2048))**2; fr=librosa.fft_frequencies(sr=sr,n_fft=2048); p=S.mean(1); tot=p.sum()
    band=lambda lo,hi:10*np.log10(p[(fr>=lo)&(fr<hi)].sum()/tot+1e-12)
    cum=np.cumsum(p)/tot; bw=fr[np.searchsorted(cum,.999)]/1000
    print(f"{f.split('/')[-1][:34]:34} {20*np.log10(np.sqrt(np.mean(act**2))):7.1f} {20*np.log10(np.abs(a).max()+1e-9):7.1f} {100*np.mean(np.abs(a)>.98):6.2f} {bw:6.1f} {band(0,1000):6.1f} {band(1000,3000):6.1f} {band(3000,6000):6.1f} {band(6000,12000):6.1f}")
