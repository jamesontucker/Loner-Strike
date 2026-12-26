# v8lib: v4lib for pack 2g's eight casts (ro bg cs sr hr lt kk uz): the same guard (the owner's game, F:/gpu-lock and
# F:/gpu-want, someone else's training on the card), Whisper checks and clip finishing, with these changes:
#   - this job's own name on the lock and in F:/gpu-want (ME), its workspace V8_W (F:/ls-dev/voices8)
#   - Serbian is compared in Latin letters (Whisper writes it in Cyrillic, the lines are Latin), Uzbek in Latin too
#   - no language guess for any of the eight (NO_LID): on a one-second clip Whisper calls Serbian "hr" or "bs",
#     Bulgarian "ru" or "mk", Kazakh "ru", Uzbek "tr", while it writes the words right when told the language
#   - the languages Whisper small hears badly whoever speaks (sttcer8.py on FLEURS: V8_BIG) are judged by
#     large-v3-turbo, as Latvian was in 2f
import os, sys, time
os.environ.setdefault('V4_W', os.environ.get('V8_W', 'F:/ls-dev/voices8'))
os.environ.setdefault('V4_WHISPER_BIG', 'S:/ls-agents/voices4/whisper-turbo')
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import v4lib
from v4lib import *
W = v4lib.W
ME = v4lib.ME = 'voices8 (pack 2g bot voices: ro bg cs sr hr lt kk uz)'
WANT = 'F:/gpu-want'
v4lib.NO_LID = ('lv', 'uk', 'ro', 'bg', 'cs', 'sr', 'hr', 'lt', 'kk', 'uz')
v4lib.BIG_LANGS = tuple(os.environ.get('V8_BIG', 'lv,kk,uz').split(','))
NO_LID = v4lib.NO_LID

SR = dict(zip('абвгдђежзијклљмнњопрстћуфхцчџш', ['a', 'b', 'v', 'g', 'd', 'đ', 'e', 'ž', 'z', 'i', 'j', 'k', 'l', 'lj', 'm', 'n', 'nj', 'o', 'p', 'r', 's', 't', 'ć', 'u', 'f', 'h', 'c', 'č', 'dž', 'š']))
UZ = dict(zip('абвгдеёжзийклмнопрстуфхцчшъьэюяўқғҳ', ['a', 'b', 'v', 'g', 'd', 'e', 'yo', 'j', 'z', 'i', 'y', 'k', 'l', 'm', 'n', 'o', 'p', 'r', 's', 't', 'u', 'f', 'x', 's', 'ch', 'sh', "'", '', 'e', 'yu', 'ya', "o'", 'q', "g'", 'h']))
_norm4 = v4lib.norm
def norm(t, code=None):
    if code in ('sr', 'uz'):
        m = SR if code == 'sr' else UZ
        t = ''.join(m.get(c, c) for c in t.lower())
    return _norm4(t, code)
v4lib.norm = norm

def want_card():
    """this job in the queue for the card (F:/gpu-want: one line a job, whoever wants it next)"""
    try:
        t = open(WANT, encoding='utf-8', errors='replace').read() if os.path.exists(WANT) else ''
        if ME not in t:
            open(WANT, 'a', encoding='utf-8').write(f'{ME} since {time.ctime()}\n')
    except OSError:
        pass

def unwant_card():
    """off the queue (once the lock is ours, or the job is over): the file goes when it was only this job's line"""
    try:
        if not os.path.exists(WANT):
            return
        rest = [l for l in open(WANT, encoding='utf-8', errors='replace').read().splitlines() if l.strip() and ME not in l]
        if rest:
            open(WANT, 'w', encoding='utf-8').write('\n'.join(rest) + '\n')
        else:
            os.remove(WANT)
    except OSError:
        pass

def gpu_wanted():
    """someone else in F:/gpu-want"""
    try:
        return os.path.exists(WANT) and any(l.strip() and ME not in l for l in open(WANT, encoding='utf-8', errors='replace').read().splitlines())
    except OSError:
        return True
v4lib.gpu_wanted = gpu_wanted

# The Uzbek takes' judge: BuzzASR/uzbek (MIT; Whisper large-v3 fine-tuned for Uzbek: FLEURS CER 6.6%, Common Voice 2.7%)
# instead of Whisper itself, whose Uzbek is 46% (Small) to 28% (large-v3) of characters wrong: with Whisper as the ear,
# "heard right" measured Whisper, and good Uzbek takes were thrown out (coordinator, 2026-12-25). get8.py --buzz.
JUDGE = {'uz': os.environ.get('V8_BUZZ_UZ', 'S:/ls-agents/voices8/models/buzz-uz')}
_whisper4 = v4lib.whisper
def whisper(code=None):
    p = JUDGE.get(code)
    if p and os.path.exists(p + '/model.safetensors'):
        with v4lib._wlock:
            return v4lib._whisper(p)
    return _whisper4(code)
v4lib.whisper = whisper
