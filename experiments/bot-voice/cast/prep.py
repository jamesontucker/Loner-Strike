# prep.py <in dir> <out dir>: a clean clip made ready for the game's voice chat: 24 kHz mono, trimmed,
# a gentle low cut (80 Hz, a headset doesn't carry rumble), active speech at -20 dBFS RMS (a normal
# player's mic level), peaks held under -3 dBFS by a soft limiter (no clipping). No fake "voice chat"
# filter: the game's own Opus path gives the sound.
import sys,os,glob,numpy as np,soundfile as sf,librosa,scipy.signal as sg
def prep(a,sr):
    a=np.asarray(a,dtype=np.float64); a=a if a.ndim==1 else a.mean(1)
    if sr!=24000: a=librosa.resample(a,orig_sr=sr,target_sr=24000,res_type='soxr_vhq'); sr=24000
    a,_=librosa.effects.trim(a,top_db=40); pad=np.zeros(int(.08*sr)); a=np.concatenate([pad,a,pad])
    a=sg.sosfiltfilt(sg.butter(2,80,'highpass',fs=sr,output='sos'),a)
    r=librosa.feature.rms(y=a,frame_length=1024,hop_length=256)[0]; act=r[r>r.max()*.1]
    a*=10**(-20/20)/max(1e-6,np.sqrt(np.mean(act**2)))
    lim=10**(-3/20); a=np.where(np.abs(a)>lim*.8,np.sign(a)*(lim*.8+(lim*.2)*np.tanh((np.abs(a)-lim*.8)/(lim*.2))),a)
    return a.astype(np.float32),sr
if __name__=='__main__':
    os.makedirs(sys.argv[2],exist_ok=True)
    for f in sorted(glob.glob(sys.argv[1]+'/*.wav')):
        a,sr=sf.read(f); b,s=prep(a,sr); sf.write(os.path.join(sys.argv[2],os.path.basename(f)),b,s,subtype='PCM_16')
    print('PREPPED')
