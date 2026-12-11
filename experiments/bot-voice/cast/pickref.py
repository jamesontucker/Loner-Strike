# pickref.py: one reference per voice -> out/cast/voices.json (the 16 from round 3 keep theirs)
import sys as _s; _s.path.insert(0,'F:/ls-tts'); import guard as _g
if _g.why(True): print('halted:',_g.why(True)); _s.exit(0)
import os,sys,glob,json; os.environ['CUDA_VISIBLE_DEVICES']='-1'
import soundfile as sf,torch; torch.set_num_threads(4)
sys.path.insert(0,'F:/ls-tts'); import cast,cast2,goofy; from score import score
C='F:/ls-tts/out/cast'; V={}
MILD="I mean, yeah, I was shooting him, it just didn't hit. whatever, it's fine. just, uh, just watch that side next round, okay?"
V['01']=dict(ref=cast.B+'ref_1dad_mild_1.wav',text=MILD,sex='m',lang='English',age=45)
V['02']=dict(ref=cast.B+'ref_4guy_mild_0.wav',text=MILD,sex='m',lang='English',age=27)
V['03']=dict(ref=cast.B+'3guy_A_2_1.wav',text="dude, I hit him like four times. how is he not dead.",sex='m',lang='English',age=22)
r3=json.load(open('F:/ls-tts/out/r3/refsel.json'))
ages={'04':22,'05':22,'06':19,'07':24,'08':26,'09':29,'10':33,'11':38,'12':21,'13':24,'14':27,'15':31,'16':36}
for n,s,who,x in cast.C: V[n]=dict(ref=r3[n][0],text=r3[n][1],sex=s,lang='English',age=ages[n])
for v in cast2.NEW:
    q=[]
    for f in sorted(glob.glob(f"{C}/ref_{v['id']}_?.wav")):
        a,sr=sf.read(f); d=len(a)/sr
        if not 3<d<11.5: continue
        z=score(a,sr,cast2.ref_text(v),words=v['lang']=='English'); g=goofy.goof(goofy.feats(a,sr),dict(hz=0,sd=3,slew=50,cen=1600),v['sex'])
        q.append((float(z['bad'])+g,f,z,g))
    q.sort(key=lambda z:z[0])
    if not q: print(v['id'],'NO USABLE REFERENCE'); continue
    V[v['id']]=dict(ref=q[0][1],text=cast2.ref_text(v),sex=v['sex'],lang=v['lang'],age=v['age'])
    print(v['id'],v['lang'],os.path.basename(q[0][1]),'goof',round(q[0][3],2),{k:float(x) for k,x in q[0][2].items() if k in('len','rate','hz','wer','bad')},'| others',[round(z[0],1) for z in q[1:]],flush=True)
for i,v in V.items(): v['feat']=goofy.feats(*sf.read(v['ref']))
json.dump(V,open(C+'/voices.json','w'),indent=1); print('VOICES',len(V))
