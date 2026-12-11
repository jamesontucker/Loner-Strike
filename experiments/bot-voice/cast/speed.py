# speed.py: lines made at the time, on this CPU (qwentts.cpp, model kept loaded): load, first sound, whole line
import os,sys,time,subprocess,threading,re,json; os.environ['CUDA_VISIBLE_DEVICES']='-1'
sys.path.insert(0,'F:/ls-tts'); import guard
R='F:/ls-tts'; C=R+'/out/cast'; vid=sys.argv[1]
L=["nah, they're stacked B, just go A.","he's in the tunnel, I think.","yeah, my bad, I thought you were still B.","dude, I hit him like four times. how is he not dead.",
   "I'll watch mid.","two down, still got this.","okay, I got B.","how did he know I was there.","wait, who's got the bomb?","lol, nice one, man."]
for size in ('0.6B','1.7B'):
    tal=f'{R}/gguf/qt-{size}-Base-Q8.gguf'; base=f'{C}/refs/{vid}-{size}'
    if not os.path.exists(base+'.spk'):
        import shutil; shutil.copy(f'{C}/refs/{vid}.wav',base+'.wav'); shutil.copy(f'{C}/refs/{vid}.txt',base+'.txt')
        subprocess.run([R+'/qt/b/qwen-codec.exe','--model',R+'/gguf/qt-codec.gguf','--device','CPU','-i',base+'.wav','--talker',tal],capture_output=True,creationflags=0x40)
    if guard.why(True): sys.exit('halted '+guard.why(True))
    t0=time.time(); p=subprocess.Popen([R+'/qt/b/qwen-tts.exe','--model',tal,'--codec',R+'/gguf/qt-codec.gguf','--device','CPU','--lang','English','--ref-spk',base+'.spk','--ref-rvq',base+'.rvq','--ref-text',base+'.txt','--seed','5','--max-new','80','--stream-by-line','-o','-'],
        stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=0x40)
    err=[]; ready=threading.Event()
    def rd():
        for l in p.stderr:
            l=l.decode('utf-8','replace'); err.append((time.time(),l))
            if 'ready' in l.lower() or '[Load]' in l: pass
    threading.Thread(target=rd,daemon=True).start(); threading.Thread(target=lambda:p.stdout.read(),daemon=True).start()
    for l in L: p.stdin.write((l+'\n').encode()); p.stdin.flush(); time.sleep(0.05)
    p.stdin.close(); p.wait(); t=time.time()-t0
    tt=[float(m.group(1)) for _,l in err for m in [re.search(r'TTFA ([\d.]+) ms',l)] if m]
    tot=[(float(m.group(1)),float(m.group(2))) for _,l in err for m in [re.search(r'Total ([\d.]+) ms.*audio ([\d.]+) s',l)] if m]
    gen=sum(x for x,_ in tot)/1000; load=t-gen
    print(size,f'load {load:.1f}s (first line includes warm-up)','| per line: ',[f'{x/1000:.1f}s for {a:.1f}s' for x,a in tot],'| first sound median',round(sorted(tt)[len(tt)//2]/1000,2),'s | work per second of speech',round(gen/sum(a for _,a in tot),2),flush=True)
    print('  ',[l.strip() for _,l in err if 'threads' in l.lower()][:1])
