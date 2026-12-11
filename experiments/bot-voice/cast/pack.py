# pack.py (PC, CPU): the game's voice pack from the made-ahead lines: lsv-encode (Opus 24 kHz 32 kbps) every
# picked line of every kept voice, voices.ini (name sex age language id), lines.ini (what bot chat types -> line),
# <voice>/voice.spk (the baked fingerprint, for live lines)
import os,sys,json,subprocess,shutil; sys.path.insert(0,'F:/ls-tts')
B='F:/ls-tts'; V2=B+'/out/v2'; TEST=os.environ.get('PACKTEST')=='1'; OUT=B+('/out/packtest/gm_botvoice' if TEST else '/out/pack/gm_botvoice'); ENC=B+'/lsv-encode.exe'
import importlib.util; sp=importlib.util.spec_from_file_location('lines',B+'/lines.py'); L=importlib.util.module_from_spec(sp); sp.loader.exec_module(L)
VO=json.load(open(V2+'/voices.json')); kept=sorted(n for n,v in VO.items() if v.get('keep')); ID={n:i+1 for i,n in enumerate(kept)}
PH={'fuck':"fuck|fk|fck|fuuck|fuuuck|fuck this",'fuck2':"ah fuck|ahh fuck|ah fk|aah fuck",'noway':"no way|no wayy|noway",
'nice':"nice|nicee|niice|niiice",'niceone':"nice one|n1|nice shot|ns|nice 1",'nt':"nt|nt nt|ntnt",'nicetry':"nice try|unlucky|unlucky man",
'omg':"omg|oh my god|omfg|omgg",'dude':"dude|dudee",'bro':"bro|broo|brooo",'what':"what|wat|wtf|what the|wtff",'ugh':"ugh|ughh|uggh|ugh man",
'comeon':"come on|cmon|c'mon|oh come on|cmonn",'serious':"are you serious|r u serious|you serious|seriously|are u serious",
'laugh':"haha|hahaha|ahaha|hahah|lmao|lmfao|xd|ahahaha",'laugh2':"ha ok|haha ok|lol ok|ha okay|haha okay",'sigh':"sigh|ok then|okay then",
'lol':"lol|lul|lool|lolol",'howwhat':"what how|how|howw|how did he|wtf how|what how did",'close':"so close|close|almost|so closee",
'omw':"omw|on my way|coming|comin",'gotit':"got it|gotcha|ok got it|got it man",'okay':"ok|okay|k|kk|okk|okey",'yeah':"yeah|ya|yea|yep|yes|ye|yup|yeh",
'copy':"copy|copy that|roger|rgr",'holdb':"holding b|i hold b|im holding b|i'm holding b",'holda':"holding a|i hold a|im holding a|i'm holding a",
'gob':"going b|go b|lets go b|let's go b|im going b|i'm going b",'goa':"going a|go a|lets go a|let's go a|im going a|i'm going a",
'rotate':"rotating|rotate|im rotating|i'm rotating",'oneb':"one b|1 b|1b|one at b",'twoa':"two a|2 a|2a|two at a",
'oneleft':"one left|1 left|last one",'hesone':"he's one|hes one|hes 1|he's 1|1 hp|one hp",'heslow':"he's low|hes low|low|hes lit|he's lit",
'imlow':"i'm low|im low|low hp|im 1 hp",'bombdown':"bomb's down|bomb down|bombs down|bomb dropped",'planting':"planting|im planting|i'm planting",
'defusing':"defusing|im defusing|i'm defusing",'coverme':"cover me|cover|cover pls|cover me pls",'wait':"wait|wait wait|w8|hold on",
'watchout':"watch out|careful|watch out man",'sorry':"sorry|sry|soz|srry",'mybad':"my bad|mb|myb|my b",
'thanks':"thanks|ty|thx|tyty|thank you|ty man|thanks man|ty bro|thx man",'gg':"gg|ggs|gg wp|ggwp|gg all",'backup':"need backup|backup|need help|help",
'n_fuck':"scheiße|scheisse|блин|caralho|putain|joder|cazzo",'n_dude':"alter|да ладно|nossa|non mais|venga|dai",'n_no':"nein|ну всё|ну все|boa|bien joué|bien joue|qué va|que va|bravo"}
ids=[i for i,_,_ in L.ALL]+['n_fuck','n_dude','n_no']; assert set(ids)==set(PH),set(ids)^set(PH)
if os.path.exists(OUT): shutil.rmtree(OUT)
os.makedirs(OUT); jobs=[]; rows=[]
import torch; FP=torch.load(V2+'/fp.pt')
for n in kept:
    D=f'{V2}/lines/{n}'
    if not os.path.exists(D+'/picks.json'): continue
    os.makedirs(f'{OUT}/{n}',exist_ok=True); v=VO[n]
    for lid in json.load(open(D+'/picks.json',encoding='utf-8'))['picked']: jobs.append(f'{D}/{lid}.wav {OUT}/{n}/{lid}.lsv {ID[n]}')
    rows.append(f"{n} {v['sex']} {v['age']} {v['lang']} {ID[n]}")
    # the voice's baked fingerprint (2048 little-endian floats): what ls-tts speaks live lines with
    FPV=FP[n].float().cpu().numpy().astype('<f4').reshape(-1); assert FPV.size==2048; FPV.tofile(f'{OUT}/{n}/voice.spk')
    # and its calm pitch (goofy.py's median f0 of the bake), which ls-tts holds a live take against
    if (v.get('feat') or {}).get('hz'): open(f'{OUT}/{n}/voice.txt','w').write(f"hz {v['feat']['hz']:.1f}\n")
open(B+'/tmp/pack.txt','w').write('\n'.join(jobs)+'\n')
r=subprocess.run([ENC,'--batch',B+'/tmp/pack.txt'],capture_output=True,text=True); bad=[l for l in r.stderr.splitlines() if l.startswith('FAILED')]
open(f'{OUT}/voices.ini','w',encoding='utf-8').write("; gm_botvoice voices: name sex age language id (invented voices, Qwen3-TTS; see docs)\n"+'\n'.join(rows)+'\n')
open(f'{OUT}/lines.ini','w',encoding='utf-8').write("; line = what bot chat types for it (lowercase, no punctuation), | between\n"+'\n'.join(f'{k} = {PH[k]}' for k in ids)+'\n')
# previews (the voice's calm bake line, Ogg) for pickers; retired.ini for voices an older pack had
import soundfile as sf,torch,numpy as np
os.makedirs(OUT+'/preview',exist_ok=True)
for n in kept:
    if os.path.exists(f'{V2}/lines/{n}/picks.json'):
        a,sr=sf.read(VO[n]['bake']); sf.write(f'{OUT}/preview/{n}.ogg',a[:int(sr*6)],sr,format='OGG',subtype='VORBIS')
H=B+'/out/pack_history.json'; hist=json.load(open(H)) if os.path.exists(H) else {}
FP=torch.load(V2+'/fp.pt'); SP=torch.load(V2+'/space.pt'); now={r.split()[0] for r in rows}
ret=[]
for old,meta in hist.items():
    if old in now: continue
    mu=SP['MU'][meta['sex']]; c=lambda a,b:float(torch.nn.functional.cosine_similarity(a-mu,b-mu,dim=0))
    best=max((n for n in now if VO[n]['sex']==meta['sex']),key=lambda n:c(FP[old],FP[n]) if old in FP else -abs(VO[n]['age']-meta['age']))
    ret.append(f'{old} {best}')
open(f'{OUT}/retired.ini','w').write('; old new: voices an older pack had, and the closest voice now (by fingerprint)\n'+'\n'.join(ret)+'\n')
for n in now: hist[n]=dict(sex=VO[n]['sex'],age=VO[n]['age'],lang=VO[n]['lang'])
if not TEST: json.dump(hist,open(H,'w'))
size=sum(os.path.getsize(os.path.join(dp,f)) for dp,_,fs in os.walk(OUT) for f in fs); nfiles=sum(len(fs) for _,_,fs in os.walk(OUT))
print('voices',len(rows),'clips',len(jobs)-len(bad),'failed',len(bad),'pack %.1f MB'%(size/2**20),'files',nfiles)
if bad: print('\n'.join(bad[:20]))
