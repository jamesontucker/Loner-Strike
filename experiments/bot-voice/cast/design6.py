import os,sys,time,subprocess; os.environ['CUDA_VISIBLE_DEVICES']='-1'
sys.path.insert(0,'F:/ls-tts'); import cast2,guard
R='F:/ls-tts'; O=R+'/out/cast'; os.makedirs(O,exist_ok=True); takes=int(sys.argv[1])
for k in range(takes):
    for v in cast2.NEW:
        g=f"{O}/ref_{v['id']}_{k}.wav"
        if os.path.exists(g): continue
        w=guard.why(True)
        if w: print('halted:',w); sys.exit(0)
        t=time.time(); p=subprocess.Popen([R+'/qt/b/qwen-tts.exe','--model',R+'/gguf/qt-vd-Q8.gguf','--codec',R+'/gguf/qt-codec.gguf','--device','CPU','--lang',v['lang'],'--instruct',v['desc']+cast2.N,'--seed',str(900+k*41+int(v['id'])),'--max-new','170','-o',g+'.t.wav'],stdin=subprocess.PIPE,stdout=subprocess.DEVNULL,stderr=open(R+'/qt.log','w'),creationflags=0x40)
        p.stdin.write(cast2.ref_text(v).encode('utf-8')); p.stdin.close()
        while p.poll() is None:
            time.sleep(2); w=guard.why()
            if w: p.kill(); p.wait(); print('halted:',w); sys.exit(0)
        if p.returncode==0: os.replace(g+'.t.wav',g); print(v['id'],k,round((os.path.getsize(g)-44)/48000,1),'s in',round(time.time()-t),'free %.1f'%guard.free(),flush=True)
        else: print(v['id'],k,'code',p.returncode,open(R+'/qt.log',errors='replace').read()[-300:],flush=True)
print('ALL MADE')
