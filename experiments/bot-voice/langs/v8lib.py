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
v4lib.NO_LID = ('lv', 'uk', 'ro', 'bg', 'cs', 'sr', 'hr', 'lt', 'kk', 'uz', 'hu')   # (hu: 2026-12-27, "Mindegy!" was failed as heard as another language)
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

# Who is really on the card (2026-12-26): v4lib's integration_gpu() counted any ls-tts-vk / ls-voice-vk / llama-server /
# ls-intent-vk under \ls-dev\ as a card user, and others_busy() any python whose command line looks like training, so a
# llama-server running on the processor (srvlang201's) made this job stop about 25 times with nobody waiting. Now a process
# counts only when the card lists it (nvidia-smi's compute apps: a program with a context on the card); F:/gpu-want lines,
# the owner's game and a foreign F:/gpu-lock count as before.
import subprocess as _sp
def card_pids():
    try:
        out = _sp.check_output(['nvidia-smi', '--query-compute-apps=pid', '--format=csv,noheader'], creationflags=0x08000000, timeout=30).decode()
        return {int(x) for x in out.split() if x.strip().isdigit()}
    except Exception:
        return None   # (can't tell: the old checks decide)

_integration4, _others4 = v4lib.integration_gpu, v4lib.others_busy
def integration_gpu():
    if not _integration4():
        return False
    pids = card_pids()
    if pids is None:
        return True
    r = _sp.run(['powershell', '-NoProfile', '-Command',
                 "Get-Process ls-tts-vk,ls-voice-vk,llama-server,ls-intent-vk -ErrorAction SilentlyContinue | ForEach-Object { \"$($_.Id)`t$($_.Path)\" }"],
                capture_output=True, text=True, creationflags=0x08000000)
    for l in r.stdout.splitlines():
        pid, _, path = l.partition('\t'); p = path.lower()
        if pid.strip().isdigit() and int(pid) in pids and any(k in p for k in ('\\ls-dev\\', '\\integration\\aisrv', '\\aispeed\\')):
            return True
    return False

def others_busy():
    why = _others4()
    if not why:
        return None
    pids = card_pids()
    if pids is None:
        return why
    r = _sp.run(['powershell', '-NoProfile', '-Command',
                 "Get-CimInstance Win32_Process -Filter \"Name='python.exe' or Name='pythonw.exe' or Name='wsl.exe'\" | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }"],
                capture_output=True, text=True, creationflags=0x08000000)
    for l in r.stdout.splitlines():
        pid, _, cmd = l.partition('\t'); c = cmd.lower()
        if 'voices4' in c or 'voices8' in c or not pid.strip().isdigit() or int(pid) == os.getpid():
            continue
        # (WSL training runs on the card through the Windows host: wsl.exe itself never holds a context, so it counts
        # as before)
        if any(k in c for k in v4lib.OTHERS) and (int(pid) in pids or 'wsl' in c):
            return 'training on the card: ' + cmd.strip()[:80]
    return None

v4lib.integration_gpu, v4lib.others_busy = integration_gpu, others_busy
