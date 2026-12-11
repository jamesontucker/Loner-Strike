# phase4w.py (PC GPU, Base): (1) fingerprints of the new women's references; per-sex centers and the cast's own
# age (old - young) and depth (low - high pitch) directions; (2) women's blends within language/age, baked;
# (3) age/depth variants of every blend, baked; a voice is kept only when it is whole (word check), calm and not
# goofy, and its centered fingerprint stays <= 0.75 to every kept voice of its sex (greedy, the fake-round four first)
import os,sys,json; sys.path.insert(0,'F:/ls-tts'); os.environ.pop('CUDA_VISIBLE_DEVICES',None)
import numpy as np,soundfile as sf,torch,goofy; from vlib import *
LIM=0.75; stop()
X=torch.load(O+'/xvec.pt'); C=json.load(open(O+'/cand.json')); NW=json.load(open(O+'/neww/new.json',encoding='utf-8'))
DROP={'01','03','04','05','38','40'}
bk=Baker()
for k,v in NW.items():
    if k not in X: X[k]=bk.xvec(ref_path(k)); C[k]=dict(sex=v['sex'],lang=v['lang'],age=v['age'])
torch.save(X,V2+'/xvec_all.pt'); json.dump(C,open(V2+'/cand_all.json','w'))
ok=[k for k in C if k not in DROP and k in X]
FT={k:goofy.feats(*sf.read(ref_path(k))) for k in ok}
x=lambda k:X[k].ravel().float()
mean=lambda L:torch.stack([x(k) for k in L]).mean(0)
MU={s:mean([k for k in ok if C[k]['sex']==s]) for s in 'mf'}
AX={}
for s in 'mf':
    S=[k for k in ok if C[k]['sex']==s]; Y=[k for k in S if C[k]['age']<=24]; Ol=[k for k in S if C[k]['age']>=40]
    A=mean(Ol)-mean(Y); gap=np.mean([C[k]['age'] for k in Ol])-np.mean([C[k]['age'] for k in Y])
    H=sorted(S,key=lambda k:FT[k]['hz']); t=len(H)//3; D=mean(H[:t])-mean(H[-t:])
    AX[s]=dict(A=A,gap=float(gap),D=D)
    print(s,'young',len(Y),'old',len(Ol),'|A| %.2f for %.0f years, |D| %.2f (%.0f vs %.0f Hz)'%(A.norm(),gap,D.norm(),np.mean([FT[k]['hz'] for k in H[:t]]),np.mean([FT[k]['hz'] for k in H[-t:]])),flush=True)
# (frozen after the first run: new originals must not move the centers the kept voices were judged by)
if os.path.exists(V2+'/space.pt'): SPc=torch.load(V2+'/space.pt'); MU,AX=SPc['MU'],SPc['AX']
else: torch.save(dict(MU=MU,AX=AX),V2+'/space.pt')
# the cast so far: the 54 baked blends (pairs.json), then women's blends
P=json.load(open(O+'/pairs.json')); BK=torch.load(O+'/baked2.pt')
VO=json.load(open(V2+'/voices.json')) if os.path.exists(V2+'/voices.json') else {}
FP=torch.load(V2+'/fp.pt') if os.path.exists(V2+'/fp.pt') else {}
def save(): torch.save(FP,V2+'/fp.pt'); json.dump(VO,open(V2+'/voices.json','w'),indent=0)
for name,a,b,sex,lang,age in P:
    if name in BK and name not in VO:
        VO[name]=dict(kind='blend',src=[a,b],sex=sex,lang=lang,age=age,feat=goofy.feats(*sf.read(f'{O}/bake2/{name}.wav')),bake=f'{O}/bake2/{name}.wav'); FP[name]=BK[name].ravel().float()
save()
done={tuple(sorted(v['src'])) for v in VO.values() if v['kind']=='blend'}; tried=set(json.load(open(V2+'/tried.json'))) if os.path.exists(V2+'/tried.json') else set()
# new blends: women (any pair), men only with a new original in it (the old men's pairs are pairs.json)
cands=sorted([(abs(C[a]['age']-C[b]['age']),a,b) for sx in 'fm' for W in [[k for k in ok if C[k]['sex']==sx]] for i,a in enumerate(W) for b in W[i+1:] if C[a]['lang']==C[b]['lang'] and abs(C[a]['age']-C[b]['age'])<=12 and tuple(sorted((a,b))) not in done and (sx=='f' or a in NW or b in NW) and f'{a}{b}' not in tried])
print('new blend candidates',len(cands),flush=True)
def fits(e,sex,skip=()):
    w=[csim(e,FP[n],MU[sex]) for n,v in VO.items() if v['sex']==sex and v.get('keep',True) and n not in skip]
    return (max(w) if w else -1)
jobs=[]
for _,a,b in cands:
    sx=C[a]['sex']; name=f'{"w" if sx=="f" else "n"}{a}{b}'
    if name in VO: continue
    e=blend(X[a],X[b]); s=fits(e,sx); tried.add(f'{a}{b}')
    if s>LIM+0.03: print('skip',name,'too close %.2f'%s,flush=True); continue
    jobs.append((name,e,C[a]['lang'],sx,None,a,b))
json.dump(sorted(tried),open(V2+'/tried.json','w'))
for i in range(0,len(jobs),8):
    ch=jobs[i:i+8]; R=bk.bake_many([j[:5] for j in ch])
    for name,e,lang,sex,_,a,b in ch:
        r=R[name]
        if not r: print('bake',name,'no clean take',flush=True); continue
        fp,ft=r; s=fits(fp,sex)
        VO[name]=dict(kind='blend',src=[a,b],sex=sex,lang=lang,age=round((C[a]['age']+C[b]['age'])/2),feat=ft,bake=f'{V2}/bake/{name}.wav',keep=s<=LIM,near=round(s,3))
        FP[name]=fp.ravel().float(); save(); print('bake',name,lang,VO[name]['age'],'nearest %.2f'%s,'KEEP' if s<=LIM else 'too close',flush=True)
# the 54 older blends: greedy, the fake-round four first
order=['dad','ozzy','mel','kai']+[p[0] for p in P if p[0] not in ('dad','ozzy','mel','kai')]
todo=[n for n in order if n in VO and 'near' not in VO[n]]
for n in todo: VO[n]['keep']=False
for n in todo: s=fits(FP[n],VO[n]['sex']); VO[n]['keep']=s<=LIM; VO[n]['near']=round(s,3)
save(); print('blends kept',sum(v['keep'] for v in VO.values()),'of',len(VO),flush=True)
# variants: 8 moves (older/younger x deeper/lighter and each alone), the smallest step that leaves the parent
MOVES=[(1,0),(-1,0),(0,1),(0,-1),(1,1),(-1,-1),(1,-1),(-1,1)]
TAG={(1,0):'old',(-1,0):'yng',(0,1):'deep',(0,-1):'lite',(1,1):'oldd',(-1,-1):'ynl',(1,-1):'oldl',(-1,1):'yngd'}
parents=[n for n in order if n in VO]+[n for n,v in VO.items() if v['kind']=='blend' and n not in order]
for n in parents:
    pv=VO[n]; sex=pv['sex']; ax=AX[sex]; e=FP[n]; jobs=[]
    for a,d in MOVES:
        vn=f'{n}_{TAG[(a,d)]}'
        if vn in VO: continue
        pick=None
        for k in (0.5,0.7,0.9,1.1,1.3):
            age=pv['age']+a*k*0.65*ax['gap']
            if not 17<=age<=66: break
            v=move(e,k*(a*0.65*ax['A']+d*1.0*ax['D']))
            if csim(v,e,MU[sex])<=0.72: pick=(k,v,round(age)); break
        if not pick or fits(pick[1],sex)>LIM+0.03: continue
        jobs.append((vn,pick[1],pv['lang'],sex,pv['feat'],a,d,pick[0],pick[2]))
    if not jobs: continue
    R=bk.bake_many([j[:5] for j in jobs],seed=900)
    for vn,v,lang,sex,_,a,d,k,age in jobs:
        r=R[vn]
        if not r: print('variant',vn,'no clean take',flush=True); VO[vn]=dict(kind='variant',failed=True,sex=sex,keep=False); FP[vn]=v; save(); continue
        fp,ft=r
        dirok=(d==0) or (d>0 and ft['hz']<pv['feat']['hz']*0.97) or (d<0 and ft['hz']>pv['feat']['hz']*1.03)
        s=fits(fp,sex); keep=s<=LIM and dirok
        VO[vn]=dict(kind='variant',parent=n,move=[a,d,k],sex=sex,lang=lang,age=age,feat=ft,bake=f'{V2}/bake/{vn}.wav',keep=keep,near=round(s,3))
        FP[vn]=fp.ravel().float(); save()
        print('variant',vn,'age',age,'hz %d->%d'%(pv['feat']['hz'],ft['hz']),'nearest %.2f'%s,'KEEP' if keep else ('pitch did not move' if not dirok else 'too close'),flush=True)
K=[n for n,v in VO.items() if v.get('keep')]
print('KEPT',len(K),'men',sum(VO[n]['sex']=='m' for n in K),'women',sum(VO[n]['sex']=='f' for n in K)); print('PHASE4W DONE')
