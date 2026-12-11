# phase3w.py (PC GPU, VoiceDesign): new ORIGINAL women's references, made the casting way: calm, plain physical
# description, native language, 7-10 s, kept only when whole (Whisper) and calm (pitch sd/slew, not high-pitched)
import os,sys,json; sys.path.insert(0,'F:/ls-tts'); os.environ.pop('CUDA_VISIBLE_DEVICES',None)
import soundfile as sf,torch,goofy,vlib; import guard; from exact import check_ref
B='F:/ls-tts'; O=B+'/out/mac/neww'; os.makedirs(O,exist_ok=True)
N=" Calm, relaxed, normal volume, close to a headset microphone, talking to friends."
TX={'English':"yeah, I don't know. I think they're, uh, they're probably just gonna go long again. we can wait a bit and see, I guess. who's got the bomb, by the way?",
'Russian':"да не знаю. по-моему, они опять на длину пойдут, как в прошлый раз. давай подождём немного, посмотрим. у кого бомба, кстати?",
'Portuguese':"ah, sei lá. acho que eles vão pro longo de novo, que nem da última vez. dá pra esperar um pouco e ver, né? quem tá com a bomba, aliás?",
'German':"ja, keine Ahnung. ich glaub, die gehen wieder lang, so wie letztes Mal. wir können ja kurz warten und schauen. wer hat eigentlich die Bombe?",
'French':"ouais, je sais pas. je pense qu'ils vont encore aller en long, comme la dernière fois. on peut attendre un peu et voir. qui a la bombe, au fait?",
'Spanish':"sí, no sé. creo que van a ir por largo otra vez, como la última vez. podemos esperar un poco y ver. ¿quién tiene la bomba, por cierto?",
'Italian':"sì, boh. secondo me vanno di nuovo lunga, come l'altra volta. possiamo aspettare un attimo e vedere. chi ha la bomba, tra l'altro?"}
NAT={'German':'German','Russian':'Russian','Portuguese':'Brazilian','French':'French','Spanish':'Spanish','Italian':'Italian'}
TIM=[("Medium-low pitch, soft.","Low pitch for a woman, slightly husky.","Medium-low pitch, clear, a little nasal.","Low pitch for a woman, warm, slightly raspy.")]
NEW=[]; i=63
for lang in ['German','Russian','Portuguese','French','Spanish','Italian']:
    for age,tim in zip((21,24,33,37),TIM[0]):
        NEW.append((str(i),'f',age,lang,f"Female, about {age} years old, {NAT[lang]}. {tim} Medium pace.",TX[lang])); i+=1
for age,tim in [(19,"Medium-low pitch, a bit breathy."),(45,"Medium-low pitch, slightly hoarse."),(48,"Medium-low pitch, warm."),
                (55,"Low pitch for a woman, a little gravelly."),(58,"Medium-low pitch, slightly raspy."),(23,"Medium-low pitch, flat."),(40,"Medium-low pitch, slightly husky.")]:
    NEW.append((str(i),'f',age,'English',f"Female, about {age} years old. {tim} Medium pace.",TX['English'])); i+=1
# men (2026-12-09 evening): the men's pool came out thinner (59 voices: blends crowd each other, lighter men go
# too high); more originals the same way, ids 94+, in the languages and ages that are short
MODE=sys.argv[1] if len(sys.argv)>1 else ''
if MODE.startswith('men'):
    NEW=[]; i=94
    MT=["Medium-low pitch.","Low pitch, slightly hoarse.","Medium pitch, a little raspy.","Medium-low pitch, soft.","Low pitch, warm.","Medium pitch, a little nasal.","Medium-low pitch, flat.","Low pitch, a bit breathy."]
    # (second set, coordinator 12-10: at least as many men as women, ages 16-55; regions without a Qwen language,
    # Swedish/Finnish/Danish/Polish..., speak English with friends in the map, so more English men of every age)
    for lang,ages in [('Italian',(22,26,35,48)),('French',(20,28,45)),('Spanish',(25,38,50)),('Portuguese',(22,40)),('German',(21,30,40)),('Russian',(24,45)),('English',(18,20,27,33,40,55,60)),
                      ('English',(16,17,19,21,23,24,26,29,31,35,37,42,45,48,52,55)),('German',(18,25,35,50)),('Russian',(19,30,38,52)),('Portuguese',(18,30,48)),('French',(33,52)),('Spanish',(19,30)),('Italian',(18,42))]:
        for j,age in enumerate(ages):
            nat=(", "+NAT[lang]) if lang!='English' else ''
            NEW.append((str(i),'m',age,lang,f"Male, about {age} years old{nat}. {MT[(i+j)%len(MT)]} Medium pace.",TX[lang])); i+=1
def stop():
    w=guard.why()
    if w: print('halted:',w,flush=True); sys.exit(0)
stop()
from qwen_tts import Qwen3TTSModel
m=Qwen3TTSModel.from_pretrained(B+'/models/1.7B-VoiceDesign',device_map='cuda:0',dtype=torch.float16,attn_implementation='sdpa')
out=json.load(open(O+'/new.json',encoding='utf-8')) if os.path.exists(O+'/new.json') else {}
RETRY=len(sys.argv)>1 and sys.argv[1].endswith('retry')   # a second round for the ones with no usable reference: new seeds, even intonation asked for
KS=range(0,14) if RETRY else range(6)
for vid,sex,age,lang,desc,text in NEW:
    if vid in out: continue
    best=None
    for k in KS:
        if best and best[0]<=0.25 and k>=KS[0]+2: break
        f=f'{O}/{vid}_{k}.wav'
        if not os.path.exists(f):
            stop(); torch.manual_seed(2300+k*11+int(vid)); w,sr=m.generate_voice_design(text=text,language=lang,instruct=desc+(' Even, steady intonation.' if RETRY else '')+N,max_new_tokens=300); sf.write(f,w[0],sr)
        a,sr=sf.read(f); d=len(a)/sr; ok,h=check_ref(text,a,sr,lang); ft=goofy.feats(a,sr)
        hz=(245 if age<35 else (225 if age<50 else 210)) if sex=='f' else (150 if age<35 else 135)
        SD=(4.2 if sex=='f' else 3.6) if RETRY else 3.4   # (women's references the user passed in casting ran to sd 4.4-4.5: 13, 48)
        calm=max(0,ft['sd']-(SD-0.6 if RETRY else 3.4))+max(0,ft['slew']-56)/20+max(0,ft['hz']-hz)/30
        print(vid,k,'whole' if ok else 'CUT/OFF',round(d,1),'s sd %.1f slew %d hz %d -> %.2f'%(ft['sd'],ft['slew'],ft['hz'],calm),flush=True)
        if ok and 6.5<=d<=(12.5 if RETRY else 11.5) and ft['sd']<=SD and ft['slew']<=56 and ft['hz']<=hz+15 and (best is None or calm<best[0]): best=(calm,f,ft)
    if not best: print(vid,'no usable reference',flush=True); continue
    os.replace(best[1],f'{O}/{vid}.wav'); out[vid]=dict(sex=sex,age=age,lang=lang,text=text,desc=desc,feat=best[2])
    json.dump(out,open(O+'/new.json','w',encoding='utf-8'),ensure_ascii=False,indent=1); print(vid,'kept',os.path.basename(best[1]),flush=True)
print('kept',len([v for v in NEW if v[0] in out]),'of',len(NEW)); print({'':'PHASE3W DONE','retry':'PHASE3R DONE','men':'PHASE3M DONE','menretry':'PHASE3MR DONE'}[MODE])
