# voicemap.py: which voice a bot gets, from what gm_people already knows about it (its name, age,
# region, temper, humor). The same bot always gets the same voice; two bots on a server never share one.
import hashlib,json,sys
LANG={'de':'German','ru':'Russian','ua':'Russian','by':'Russian','kz':'Russian','br':'Portuguese','pt':'Portuguese','fr':'French','es':'Spanish','it':'Italian'}
BAND={'kid':(18,21),'teen':(18,23),'adult':(22,41),'old':(40,60)}
MOOD={'01':'a','02':'a','03':'b','04':'a','05':'b','06':'b','07':'c','08':'a','09':'d','10':'e','11':'b','12':'c','13':'b','14':'a','15':'d','16':'e'}
def h(s): return int(hashlib.sha1(s.encode()).hexdigest()[:8],16)
def wants(bot):
    m={'tilty':'a','chill':'calm'}.get(bot.get('temper'),'')
    return m or {'goofy':'d','troll':'b','dry':'calm'}.get(bot.get('humor'),'')
def pick(bot,voices,taken):
    """bot: name, woman (gm_people's people_get "woman", by the Bots page's Men / Women slider), age,
    region, temper, humor. voices: id -> sex, age, lang, mood. -> voice id"""
    sex='f' if bot.get('woman') else 'm'
    lo,hi=BAND[bot.get('age','adult')]; lang=LANG.get(bot.get('region'),'English')
    def ok(v,sx,lg,slack): return v['sex']==sx and v['lang']==lg and lo-slack<=v['age']<=hi+slack
    for sx in (sex,):          # (a woman never gets a man's voice: the cast has women of every age band)
        for lg,slack in ((lang,0),(lang,8),('English',0),('English',10),('English',40)):
            c=[i for i,v in voices.items() if ok(v,sx,lg,slack) and i not in taken]
            if c:
                c.sort(key=lambda i:(MOOD.get(i,voices[i].get('mood'))!=wants(bot),h(bot['name']+i)))
                return c[0]
    return None
if __name__=='__main__':
    V=json.load(open(sys.argv[1]))
    import cast2; [V[v['id']].update(mood=v['mood']) for v in cast2.NEW if v['id'] in V]
    import random; r=random.Random(7); taken=set()
    for n in range(20):
        b=dict(name=f'bot{n}',woman=r.random()<0.1,age=r.choices(['kid','teen','adult','old'],[7,35,46,12])[0],region=r.choices(['us','uk','de','se','pl','ru','br','fr','nl','es','au','fi','dk'],[25,12,10,6,7,6,6,5,5,5,4,4,5])[0],
               temper=r.choice(['chill','normal','tilty']),humor=r.choice(['none','dry','goofy','troll']))
        v=pick(b,V,taken); taken.add(v); print(b['age'],b['region'],b['temper'],b['humor'],'->',v,V[v]['sex'],V[v]['age'],V[v]['lang'])
