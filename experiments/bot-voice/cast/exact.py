# exact.py: does a take say the line, and nothing before or after it? (Whisper small.en; fillers ignored)
import re
from score import hear,N,wer
NUM={'one':'1','two':'2','three':'3','four':'4','five':'5'}
def words(t): return [NUM.get(w,w) for w in N(t.replace('-',' '))]
def same(a,b): return a==b or (len(a)>3 and len(b)>3 and (a.startswith(b[:4]) or b.startswith(a[:4]))) or {a,b}<= {'b','be','bee'} or {a,b}<={'a','eh','ay'}
def check(text,a,sr,lang='English'):
    """(ok, what Whisper heard): ok when the first and last words match the line's and few words differ"""
    h=hear(a,sr,lang); hw,tw=words(h),words(text)
    if not hw or not tw: return False,h
    ok=same(hw[0],tw[0]) and same(hw[-1],tw[-1]) and wer(text,h)<=0.25 and abs(len(hw)-len(tw))<=1
    return ok,h

def check_ref(text,a,sr,lang='English'):
    """A reference clip: all of it said, nothing cut off. Whisper drops deliberate restarts ("I- I")
    and spells some words its own way ("kinda" -> "kind of"), so: the first and the last words match
    and most words do (the end is what a cut-off clip loses)."""
    h=hear(a,sr,lang); hw,tw=words(h),words(text)
    if not hw or not tw: return False,h
    end=any(same(x,tw[-1]) for x in hw[-2:]) and any(same(x,tw[-2]) for x in hw[-3:])
    return same(hw[0],tw[0]) and end and wer(text,h)<=0.35,h
