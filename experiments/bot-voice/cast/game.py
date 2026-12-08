# game.py in.wav out.wav [mic] : what a bot's line sounds like in the game: a cheap mic, Speex narrow band (the old 1.6 codec), then the Opus packets the game client takes today
import sys,subprocess,os,numpy as np,soundfile as sf,tempfile
FF='C:/ffmpeg/bin/ffmpeg.exe'
MIC={ # highpass, lowpass, drive, noise(dBFS), speex quality
 'headset':(220,3600,2.2,-52,5),'cheap':(300,3300,4.0,-44,3),'hot':(250,3500,6.5,-50,4),'ok':(150,3800,1.6,-58,7)}
def game(a,sr,mic):
    hp,lp,dr,nz,q=MIC[mic]; a=np.asarray(a,dtype=np.float32); a=a/max(1e-4,np.sqrt((a**2).mean()))*0.12
    rng=np.random.default_rng(len(a)); n=np.cumsum(rng.normal(size=len(a)));n-=np.convolve(n,np.ones(400)/400,'same');n/=n.std()
    a=np.tanh((a+n*10**(nz/20)/dr)*dr)*0.8
    d=tempfile.mkdtemp(dir='F:/ls-tts/tmp'); w=d+'/a.wav';sf.write(w,a,sr)
    r=lambda *x:subprocess.run([FF,'-v','error','-y',*x],check=True)
    r('-i',w,'-af',f'highpass=f={hp},highpass=f={hp},lowpass=f={lp}','-ar','8000','-ac','1','-c:a','libspeex','-q:a',str(q),d+'/b.ogg')
    r('-i',d+'/b.ogg','-ar','24000','-c:a','libopus','-b:a','24k','-application','voip','-frame_duration','20',d+'/c.opus')
    r('-i',d+'/c.opus','-ar','24000','-ac','1',d+'/d.wav')
    b,s=sf.read(d+'/d.wav',dtype='float32'); 
    for f in os.listdir(d): os.remove(d+'/'+f)
    os.rmdir(d); return b,s
if __name__=='__main__':
    a,sr=sf.read(sys.argv[1],dtype='float32'); b,s=game(a,sr,sys.argv[3] if len(sys.argv)>3 else 'headset'); sf.write(sys.argv[2],b,s)

# the real path (2026-12-08): what the game plays from a clean clip (prep.py's level, then the game's
# own Opus at 24 kHz, 32 kbps, 20 ms frames; HL25 voice is Opus, wideband). game() above is the old
# pre-Steam 1.6 sound and narrows everything to 3.5 kHz: not what players hear any more.
def real(a,sr):
    import prep as _p
    a,sr=_p.prep(a,sr); d=tempfile.mkdtemp(dir='F:/ls-tts/tmp'); w=d+'/a.wav'; sf.write(w,a,sr)
    r=lambda *x:subprocess.run([FF,'-v','error','-y',*x],check=True)
    r('-i',w,'-c:a','libopus','-b:a','32k','-application','voip','-frame_duration','20','-ar','24000',d+'/c.opus'); r('-i',d+'/c.opus','-ar','24000','-ac','1',d+'/d.wav')
    b,s=sf.read(d+'/d.wav',dtype='float32')
    for f in os.listdir(d): os.remove(d+'/'+f)
    os.rmdir(d); return b,s
