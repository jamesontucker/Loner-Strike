# abfix.py: B again with a reference that says all of its transcript, and every take checked word for word
import os,sys,json,glob,subprocess,shutil; os.environ['CUDA_VISIBLE_DEVICES']='-1'
import numpy as np,soundfile as sf,librosa,torch; torch.set_num_threads(4)
sys.path.insert(0,'F:/ls-tts'); import guard,goofy,abtest_lib as L; from exact import check; from game import real; from score import wer
R='F:/ls-tts'; C=R+'/out/cast'; O=R+'/out/ab'; V=json.load(open(C+'/voices.json'))
for vid in L.VOICES:
    v=V[vid]; base=f'{C}/refs/{vid}'; nb=f'{O}/ref_{vid}_loose2'
    if not os.path.exists(nb+'.spk'):
        cand=[]
        for k in range(8):
            f=f'{O}/loose2_{vid}_{k}.wav'; L.tts(base,L.LOOSE,1700+k,f,True,maxnew=260)
            a,sr=sf.read(f); ok,h=check(L.LOOSE,a,sr); e,info=L.even(a,sr); g=goofy.goof(goofy.feats(a,sr),v['feat'],v['sex'])
            print('ref',vid,k,'whole' if ok else 'CUT/OFF',round(len(a)/sr,1),'s',info,'goof',round(g,2),'|',h,flush=True)
            if ok: cand.append((e+g+2*wer(L.LOOSE,h),f,h))
        if not cand: sys.exit('no whole reference for '+vid)
        cand.sort(); _,f,h=cand[0]
        a,sr=sf.read(f,dtype='float32'); a,_=librosa.effects.trim(a,top_db=40); a=np.concatenate([a,np.zeros(int(.5*sr),np.float32)])
        sf.write(nb+'.wav',a,sr,subtype='PCM_16'); open(nb+'.txt','w').write(L.LOOSE)
        print('ref',vid,'kept',os.path.basename(f),flush=True)
        subprocess.run([R+'/qt/b/qwen-codec.exe','--model',R+'/gguf/qt-codec.gguf','--device','CPU','-i',nb+'.wav','--talker',L.TAL],capture_output=True,creationflags=0x40)
    for i,tb in enumerate(L.B):
        best=None
        for k in range(8):
            f=f'{O}/B2_{vid}_{i}_{k}.wav'; L.tts(nb,tb,1900+k,f,True)
            a,sr=sf.read(f); ok,h=check(tb,a,sr)
            ft=goofy.feats(a,sr); g=goofy.goof(ft,v['feat'],v['sex']); e,info=L.even(a,sr)
            b=g+e+3*wer(tb,h)+max(0,ft['len']-(0.6+0.42*len(tb.split())))*1.5
            print(vid,i,k,'OK ' if ok else 'BAD',round(b,2),info,'|',h,flush=True)
            if ok and (best is None or b<best[0]): best=(b,f,h)
        if not best: sys.exit(f'no clean take for {vid} line {i}')
        shutil.copy(best[1],f'{O}/pick_B2_{vid}_{i}.wav'); print(vid,i,'kept',os.path.basename(best[1]),'heard:',best[2],flush=True)
for i in range(3):
    parts=[]
    for vid in L.VOICES:
        a,sr=sf.read(f'{O}/pick_B2_{vid}_{i}.wav',dtype='float32'); a,sr=L.lightmic(a,sr); b,s=real(a,sr); parts+=[b,np.zeros(int(.9*s),np.float32)]
    sf.write(f'{O}/final/{i+1}B2.wav',np.concatenate(parts),24000)
print('B2 DONE')
