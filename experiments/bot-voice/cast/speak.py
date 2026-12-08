# speak.py: how a bot chat line gets spoken. Run it to see the rules on sample lines.
# A line is spoken from the text gm_botchat picked BEFORE the typing style (caps, typos, "u", "kkkk")
# is applied, then: a made-ahead clip if it is one, else made now ("live"), else shown as text only.
import re,sys
sys.path.insert(0,'F:/ls-tts'); sys.path.insert(0,'.')
from lines import ALL
CLIP={re.sub(r'[^a-z ]','',t.lower()).strip():i for i,t,_ in ALL}
CLIP.update({'nt':'nt','gg':'gg','ty':'thanks','thx':'thanks','np':'okay','k':'okay','ok':'okay','kk':'okay','yes':'yeah','ya':'yeah','sry':'sorry',
 'mb':'mybad','wtf':'what','omfg':'omg','lmao':'laugh','haha':'laugh','hahaha':'laugh','xd':'laugh','kkkkk':'laugh','jajaja':'laugh','ffs':'comeon','noooo':'noway','nooo':'noway','nice shot':'niceone','ns':'niceone','gj':'niceone','wp':'niceone'})
NUM={'1':'one','2':'two','3':'three','4':'four','5':'five'}
EXP={r'\bill\b':"I'll",r'\bi\b':'I',r'\bprob\b':'probably',r'\bthru\b':'through',r'\bu\b':'you',r'\bur\b':'your',r'\br\b':'are',r'\b2\b':'to',r'\bplz\b':'please',r'\bpls\b':'please',r'\bnt\b':'nice try',r'\bgg\b':'G G',r'\bwp\b':'well played',
 r'\bomg\b':'oh my god',r'\bwtf\b':'what the fuck',r'\bffs\b':'for fuck sake',r'\bidk\b':"I don't know",r'\bim\b':"I'm",r'\bdont\b':"don't",r'\bcant\b':"can't",
 r'\bits\b':"it's",r'\bhes\b':"he's",r'\bthx\b':'thanks',r'\bty\b':'thanks',r'\bbtw\b':'by the way',r'\bafk\b':'A F K',r'\bct\b':'C T',r'\bcts\b':'C Ts',r'\bawp\b':'A W P',
 r'\bhp\b':'H P',r'\bb\b':'B',r'\ba\b(?= site|$)':'A',r'\bmid\b':'mid'}
PLACE={'BombsiteA':'A site','BombsiteB':'B site','CTSpawn':'CT spawn','TSpawn':'T spawn','LongA':'long','ShortA':'short','Tunnels':'tunnels','UpperTunnel':'upper tunnel'}
def spoken(line,team=True,dead=False,alltalk=False):
    """(kind, what): kind is clip / live / text"""
    t=line.strip()
    teamline=t.startswith('@'); t=t.lstrip('@')
    t=re.sub(r'\s*>\w+','',t)                     # (gm_botchat's follow-up marks)
    if not (teamline or alltalk or dead): return ('text','all chat to the other team: typed, not spoken')
    w=re.sub(r'[^a-z ]','',t.lower()).strip()
    if not w or re.fullmatch(r'[:;xX=][\-]?[\)\(DPp]|\?+|!+|l33t|1337',t): return ('text','nothing to say')
    if w in CLIP: return ('clip',CLIP[w])
    if re.fullmatch(r'(ha)+|k{3,}|ja(ja)+|lo+l',w): return ('clip','laugh')
    if len(w.split())>14: return ('text','too long for voice')
    if t.isupper() and len(t)>3: t=t.lower()            # caps = shouting in text; the voice clip carries it
    t=re.sub(r'\b([1-5])(?= (down|left|A|B|a|b|mid|long|short|in|here|there|on|lit|guys)\b)',lambda m:NUM[m.group(1)],t)
    for a,b in PLACE.items(): t=t.replace(a,b)
    for a,b in EXP.items(): t=re.sub(a,b,t,flags=re.I)
    t=re.sub(r'[:;]-?[\)\(DPp]|<3|\bxd\b','',t,flags=re.I).strip()
    return ('live',t[0].upper()+t[1:] if t else t)
if __name__=='__main__':
    for l in ['@nt','@ty','lol','@kkkkk','@{other} is hot, trade','@ill watch b','@2 down, still got this','u r so bad','@wtf was that','@go go go','HACKER',
              '@how do i get money','@BombsiteB low','@thru the wall and still head',':)','@k','@SO CLOSE ffs','@idk where he is, prob mid','@just me?']:
        print(f'{l!r:40} -> {spoken(l)}')
