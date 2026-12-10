# phase5w.py (PC GPU, CustomVoice): the made-ahead lines for every kept voice: each line its own mood instruction
# worded for a quick, casual pace; best of 4 (batched), word check, goofiness against the voice's own bake, pace;
# silence trimmed and long pauses shortened. Out: out/v2/lines/<voice>/<line>.wav (24 kHz) + picks.json
import os,sys,json,re; sys.path.insert(0,'F:/ls-tts'); os.environ.pop('CUDA_VISIBLE_DEVICES',None)
import numpy as np,soundfile as sf,torch,goofy,score,exact; from vlib import *
import importlib.util; sp=importlib.util.spec_from_file_location('lines',B+'/lines.py'); L=importlib.util.module_from_spec(sp); sp.loader.exec_module(L)
PACE=" Quick, casual pace, talking to friends on a headset."
MOOD={'fuck':"Frustrated, a short outburst.",'fuck2':"Annoyed, under the breath.",'noway':"Shocked disbelief.",'nice':"Pleased, casual.",
'niceone':"Impressed and happy.",'nt':"Sympathetic, encouraging.",'nicetry':"Sympathetic, encouraging.",'omg':"Excited disbelief.",
'dude':"Exasperated.",'bro':"Exasperated, disbelieving.",'what':"Confused, surprised.",'ugh':"Annoyed groan.",'comeon':"Frustrated.",
'serious':"Annoyed disbelief.",'laugh':"Laughing.",'laugh2':"Amused, a little laugh.",'sigh':"Tired sigh, resigned.",'lol':"Amused, deadpan.",
'howwhat':"Confused and surprised.",'close':"Disappointed, it almost worked.",
'omw':"Casual and relaxed.",'gotit':"Casual and relaxed.",'okay':"Casual and relaxed.",'yeah':"Casual and relaxed.",'copy':"Calm and focused.",
'holdb':"Calm and focused.",'holda':"Calm and focused.",'gob':"Calm and focused.",'goa':"Calm and focused.",'rotate':"Calm and focused.",
'oneb':"Alert and urgent, calling it out.",'twoa':"Alert and urgent, calling it out.",'oneleft':"Focused and quiet.",'hesone':"Urgent, quick.",
'heslow':"Urgent, quick.",'imlow':"Tense, quick.",'bombdown':"Alert, calling it out.",'planting':"Focused, quick.",'defusing':"Focused, quick.",
'coverme':"Urgent.",'wait':"Quick and firm.",'watchout':"Urgent warning.",'sorry':"Apologetic, casual.",'mybad':"Apologetic, casual.",
'thanks':"Casual, a little quiet.",'gg':"Relaxed and friendly.",'backup':"Urgent, a bit stressed.",
'n_fuck':"Frustrated, a short outburst.",'n_dude':"Exasperated, disbelieving."}
NNO={'German':"Firm, annoyed.",'Russian':"Resigned, it's over.",'Portuguese':"Happy, impressed.",'French':"Impressed, friendly.",'Spanish':"Dismissive.",'Italian':"Impressed, friendly."}
N=4; BS=int(os.environ.get("VBATCH5","10")); KEEP=json.load(open(V2+'/voices.json')); FP=torch.load(V2+'/fp.pt')
first=['dad','ozzy','mel','kai']; names=[n for n in first if KEEP.get(n,{}).get('keep')]+sorted([n for n,v in KEEP.items() if v.get('keep') and n not in first],key=lambda n:(KEEP[n]['kind']!='blend',n))
FILL=os.path.basename(sys.argv[0]).startswith('phase5fill')
ALT={'bombdown':"the bomb's down.",'defusing':"I'm defusing.",'hesone':"he's one hp.",'twoa':"two on A.",'laugh':"ha ha ha ha."}
if len(sys.argv)>1: names=[n for n in names if n in sys.argv[1].split(',')]
stop()
from qwen_tts import Qwen3TTSModel
cv=Qwen3TTSModel.from_pretrained(B+'/models/1.7B-CustomVoice',device_map='cuda:0',dtype=torch.float16,attn_implementation='sdpa')
def say(xv,items,seed):
    """items: (text, instruct, language) -> [(wav, sr)] in one batch"""
    torch.manual_seed(seed); ids=cv._tokenize_texts([cv._build_assistant_text(t) for t,_,_ in items]); ins=[cv._tokenize_texts([cv._build_instruct_text(i)])[0] for _,i,_ in items]
    n=len(items); e=xv.to(cv.model.device).to(torch.float16)
    vcp=dict(ref_spk_embedding=[e]*n,x_vector_only_mode=[True]*n,ref_code=[None]*n,icl_mode=[False]*n)
    codes,_=cv.model.generate(input_ids=ids,instruct_ids=ins,languages=[l for _,_,l in items],voice_clone_prompt=vcp,non_streaming_mode=True,**cv._merge_generate_kwargs(temperature=0.7,subtalker_temperature=0.7,max_new_tokens=90))
    w,sr=cv.model.speech_tokenizer.decode([{"audio_codes":c} for c in codes]); return [(x,sr) for x in w]
syl=lambda t:sum(max(1,len(re.findall(r'[aeiouyäöüéèàáíóúãõâêôœ]+',w))) for w in re.findall(r"[^\W\d_']+",t.lower()))
for vn in names:
    v=KEEP[vn]; D=f'{V2}/lines/{vn}'
    lang=v['lang']; ref=v['feat']; sex=v['sex']
    todo=[(i,t,c,'English',MOOD[i]) for i,t,c in L.ALL]+[(i,t,1,lang,MOOD.get(i) or NNO[lang]) for i,t in L.NATIVE.get(lang,[])]
    best={}; tries={}
    if FILL:
        if not os.path.exists(D+'/picks.json'): continue
        old=json.load(open(D+'/picks.json',encoding='utf-8'))
        if not old['missing'] or old.get('filled'): continue
        miss=set(old['missing']); todo=[(i,ALT.get(i,t),c,lg,m) for i,t,c,lg,m in todo if i in miss]
    elif os.path.exists(D+'/picks.json'): continue
    os.makedirs(D,exist_ok=True)
    for rnd in range(6 if FILL else 3):
        left=[x for x in todo if x[0] not in best]
        if not left: break
        jobs=[(x,k) for k in range(N) for x in left]
        for bi in range(0,len(jobs),BS):
            stop(); chunk=jobs[bi:bi+BS]
            outs=say(FP[vn],[(x[1],x[4]+PACE,x[3]) for x,k in chunk],5000+rnd*100+bi)
            for ((lid,text,chk,lg,mood),k),(a,sr) in zip(chunk,outs):
                a=tighten(np.asarray(a,dtype=np.float32),sr); d=len(a)/sr; tries[lid]=tries.get(lid,0)+1
                if not 0.25<=d<=3.2: continue
                h=''
                if chk:
                    ok,h=exact.check(text,a,sr,lg)
                    if not ok: continue
                ft=goofy.feats(a,sr); g=goofy.goof(ft,ref,sex)
                if g>1.5: continue
                rate=syl(text)/max(.2,d); sc=g+(4*score.wer(text,h) if h else 0)+max(0,4.2-rate)*0.8*(syl(text)>2)
                if lid not in best or sc<best[lid][0]: best[lid]=(sc,a,h,round(d,2))
    for lid,(sc,a,h,d) in best.items(): sf.write(f'{D}/{lid}.wav',a,24000)
    miss=[x[0] for x in todo if x[0] not in best]
    pk={k:dict(score=round(b[0],2),heard=b[2],sec=b[3]) for k,b in best.items()}
    if FILL: pk={**old['picked'],**pk}; tries={k:old['tries'].get(k,0)+tries.get(k,0) for k in set(old['tries'])|set(tries)}
    json.dump(dict(picked=pk,missing=miss,tries=tries,filled=FILL),open(D+'/picks.json','w',encoding='utf-8'),ensure_ascii=False,indent=0)
    print(vn,lang,sex,'lines',len(best),'/',len(todo),'missing',miss,flush=True)
print('PHASE5F DONE' if FILL else 'PHASE5W DONE')
