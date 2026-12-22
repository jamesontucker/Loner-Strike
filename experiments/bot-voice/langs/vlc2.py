# vlc2: common parts of the voicelangs-120 jobs on the PC (the listening test's vlc.py, every model language):
# guard (the user's game, other GPU work), below-normal priority, Whisper multilingual small on the GPU (told
# the language), text checks (character error rate, last word heard) and clip stats.
import os, sys, json, time, subprocess, unicodedata, re, ctypes
import numpy as np
try:
    sys.stdout.reconfigure(encoding='utf-8', errors='replace'); sys.stderr.reconfigure(encoding='utf-8', errors='replace')
except Exception:
    pass
W = os.environ.get('VR_W', 'S:/ls-agents/voiceremake')
# (pykakasi, zhconv: the voicelangs run's copies)
sys.path.insert(0, 'S:/ls-agents/voicelangs2/pylib')
LOCK = 'F:/gpu-lock'
ME = 'voiceremake (2.0 bot voice remake)'
# Whisper's codes for the model's languages (and the game's names for them)
CODE = {'German': 'de', 'Spanish': 'es', 'Portuguese': 'pt', 'Russian': 'ru', 'Chinese': 'zh', 'English': 'en',
        'French': 'fr', 'Italian': 'it', 'Japanese': 'ja', 'Korean': 'ko'}

def low():
    """below normal priority (0x4000)"""
    try:
        ctypes.windll.kernel32.SetPriorityClass(ctypes.windll.kernel32.GetCurrentProcess(), 0x4000)
    except Exception:
        pass

def log(*a):
    print(time.strftime('%H:%M:%S'), *a, flush=True)

def game():
    """the user's game: hl.exe from a Steam library (an agent's test copy elsewhere isn't)"""
    r = subprocess.run(['powershell', '-NoProfile', '-Command', "(Get-Process hl -ErrorAction SilentlyContinue | ForEach-Object { $_.Path }) -join ';'"],
                       capture_output=True, text=True, creationflags=0x08000000)
    return 'steamapps' in r.stdout.lower()

def foreign_lock():
    if not os.path.exists(LOCK):
        return None
    try:
        t = open(LOCK, encoding='utf-8', errors='replace').read()
    except Exception:
        return 'unreadable'
    return None if ME in t else t.strip()[:120]

def take_lock():
    try:
        fd = os.open(LOCK, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
        os.write(fd, f'{ME} pid {os.getpid()} since {time.ctime()}\n'.encode()); os.close(fd)
        return True
    except FileExistsError:
        return foreign_lock() is None

def drop_lock():
    try:
        if os.path.exists(LOCK) and foreign_lock() is None:
            os.remove(LOCK)
    except Exception:
        pass

def integration_gpu():
    """the integration agent's (or a speed test's) AI/voice programs on the card right now: it has priority"""
    r = subprocess.run(['powershell', '-NoProfile', '-Command',
                        "(Get-Process ls-tts-vk,ls-voice-vk,llama-server,ls-intent-vk -ErrorAction SilentlyContinue | ForEach-Object { $_.Path }) -join ';'"],
                       capture_output=True, text=True, creationflags=0x08000000)
    p = r.stdout.lower()
    return any(k in p for k in ('\\ls-dev\\', '\\integration\\aisrv', '\\aispeed\\'))

def wait_clear(deadline_min=90):
    """waits while the user's game runs or another job holds the GPU lock (or asks for it: F:/gpu-want);
    gives up after deadline_min minutes (False). Holds the lock when it returns True."""
    t0 = time.time()
    while True:
        why = None
        if game():
            why = 'the game is running'
        elif integration_gpu():
            why = "the integration agent's test is using the card"
        elif foreign_lock():
            why = 'gpu-lock: ' + foreign_lock()
        elif os.path.exists('F:/gpu-want') and ME not in open('F:/gpu-want', encoding='utf-8', errors='replace').read():
            why = 'gpu-want: ' + open('F:/gpu-want', encoding='utf-8', errors='replace').read().strip()[:100]
        if not why and take_lock():
            return True
        # (YIELD_EXIT: the chain runs this step again once it's clear. Waiting here would keep the step's model on the
        # card, and the integration agent's voice gate measures latency on an idle card)
        # (the lock stays this job's until its process has left the card: the step's finally drops it, and so does the
        # chain once the step's process is gone)
        if why and os.environ.get('YIELD_EXIT'):
            log('yielding:', why); return False
        if time.time() - t0 > deadline_min * 60:
            log('giving up waiting:', why); return False
        log('waiting:', why); drop_lock(); time.sleep(30)

def gpu_wanted():
    """someone else asked for the card (F:/gpu-want)"""
    try:
        return os.path.exists('F:/gpu-want') and ME not in open('F:/gpu-want', encoding='utf-8', errors='replace').read()
    except OSError:
        return True

class YieldNow(Exception):
    """raised between a step's model calls when someone else needs the card (YIELD_EXIT)"""

def yield_check():
    """YIELD_EXIT: raise YieldNow when the owner's game or someone else's F:/gpu-want shows up (between model calls:
    the card is free within a chunk's time, ~30 s, not a whole batch's)"""
    if os.environ.get('YIELD_EXIT') and (gpu_wanted() or game()):
        log('yielding mid-batch:', 'the game is running' if game() else 'gpu-want'); raise YieldNow()

def stop_asked():
    return os.path.exists(W + '/STOP')

_w = None
import threading
_wlock = threading.Lock()
# where Whisper runs: the card (checks next to ls-tts) or the processor (next to the voice design model: the
# card's memory is shared with the installed app and the desktop, and a model that spills into system memory
# crawls)
WHISPER_DEV = 'cuda:0'
def whisper():
    global _w
    with _wlock:
        return _whisper()

def _whisper():
    global _w
    if _w is None:
        import torch
        from transformers import WhisperProcessor, WhisperForConditionalGeneration as WM
        p = 'F:/ls-tts/models/whisper-m'
        dt = torch.float16 if WHISPER_DEV.startswith('cuda') else torch.float32
        if not WHISPER_DEV.startswith('cuda'):
            torch.set_num_threads(6)
        _w = (WhisperProcessor.from_pretrained(p), WM.from_pretrained(p, torch_dtype=dt).to(WHISPER_DEV).eval())
    return _w

ZH_PROMPT = {'zh': '以下是普通话的句子。', 'zh-tw': '以下是普通話的句子。'}

def hear(a, sr, code, variant=None):
    """(language Whisper hears, its probability, P(told language), text heard told the language)
    code: Whisper's code; variant 'zh-tw' prompts traditional characters"""
    import torch, librosa
    pr, mo = whisper()
    dev = WHISPER_DEV; dt = torch.float16 if dev.startswith('cuda') else torch.float32
    x = pr(librosa.resample(np.asarray(a, dtype=np.float32), orig_sr=sr, target_sr=16000), sampling_rate=16000, return_tensors='pt').input_features.to(dev, dt)
    gc = mo.generation_config; l2i = gc.lang_to_id
    with torch.no_grad():
        dec = torch.tensor([[gc.decoder_start_token_id]], device=dev)
        lg = mo(input_features=x, decoder_input_ids=dec).logits[0, -1].float()
        keys = list(l2i.keys()); ids = torch.tensor([l2i[k] for k in keys], device=dev); p = torch.softmax(lg[ids], 0)
        top = int(p.argmax()); det = keys[top].strip('<|>'); pdet = float(p[top]); ptgt = float(p[keys.index(f'<|{code}|>')])
        kw = dict(language=code, task='transcribe')
        prompt = ZH_PROMPT.get(variant or code) if code == 'zh' else None
        if prompt:
            kw['prompt_ids'] = torch.tensor(pr.get_prompt_ids(prompt), device=dev)
        txt = pr.batch_decode(mo.generate(x, max_new_tokens=120, **kw), skip_special_tokens=True)[0]
    for p_ in ZH_PROMPT.values():
        txt = txt.replace(p_, '')
    return det, pdet, ptgt, txt.strip()

_kks = None
def _kana(t):
    global _kks
    if _kks is None:
        import pykakasi
        _kks = pykakasi.kakasi()
    return ''.join(x['hira'] for x in _kks.convert(t))

def norm(t, code=None):
    t = unicodedata.normalize('NFKC', t).lower().replace('ё', 'е')
    # (accents folded outside Chinese, Japanese and Korean: players type "ahi", "la bas", "nao", Whisper writes "ahí",
    # "là-bas", "não"; the same word either way)
    if code not in ('zh', 'ja', 'ko'):
        t = ''.join(ch for ch in unicodedata.normalize('NFKD', t) if not unicodedata.combining(ch))
    if code == 'zh':
        import zhconv
        t = zhconv.convert(t, 'zh-cn')
    if code == 'ja':
        t = _kana(t)
    return ''.join(c for c in t if c.isalnum())

def cer(ref, hyp, code=None):
    a, b = norm(ref, code), norm(hyp, code)
    if not a:
        return 0.0
    d = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        p, d[0] = d[0], i
        for j, y in enumerate(b, 1):
            p, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, p + (x != y))
    return d[-1] / len(a)

NUM = {'four', 'vier', 'cuatro', 'quatro', 'четыре', 'quattre', 'quatre', 'quattro'}

def end_ok(ref, hyp, code):
    """the line's last word (last character for Chinese and Japanese) is near the end of what was heard"""
    if code in ('zh', 'ja'):
        r = norm(ref, code); h = norm(hyp, code)
        return bool(h) and bool(r) and r[-1:] in h[-3:]
    # (hyphens split words too: "là-bas" is "la bas")
    rw = [norm(w, code) for w in re.split(r'[\s\-]+', ref) if norm(w, code)]
    hw = [norm(w, code) for w in re.split(r'[\s\-]+', hyp) if norm(w, code)]
    if not rw or not hw:
        return False
    last = rw[-1]
    k = 2 if code == 'ko' else 3
    return any(w == last or (len(last) >= k and len(w) >= k and w[:k] == last[:k]) or (last.isdigit() and w in NUM) for w in hw[-2:])

def audio_stats(a, sr):
    a = np.asarray(a, dtype=np.float32); dur = len(a) / sr
    rms = float(np.sqrt(np.mean(a * a))) if len(a) else 0.0; peak = float(np.max(np.abs(a))) if len(a) else 0.0
    clip = int(np.sum(np.abs(a) >= 0.999))
    return dict(dur=round(dur, 2), rms_db=round(20 * np.log10(rms + 1e-9), 1), peak=round(peak, 3), clipped_samples=clip)
