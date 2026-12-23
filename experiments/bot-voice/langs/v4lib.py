# v4lib: common parts of the voices4 jobs on the PC (pack 2f's lv pl tr uk casts): vlc2.py's guard (the owner's game,
# the GPU lock F:/gpu-lock and F:/gpu-want, the integration agent's voice gate), below-normal priority, and its
# Whisper checks (multilingual small, told the language: the app's Small model), character error rate, last word
# heard, clip stats; plus the clip finishing (silence tightened, loudness to the pack's made-ahead lines).
import os, sys, json, time, subprocess, unicodedata, re, ctypes
import numpy as np
try:
    sys.stdout.reconfigure(encoding='utf-8', errors='replace'); sys.stderr.reconfigure(encoding='utf-8', errors='replace')
except Exception:
    pass
W = os.environ.get('V4_W', 'S:/ls-agents/voices4')
LOCK = 'F:/gpu-lock'
ME = 'voices4 (lv pl tr uk bot voices)'
def low():
    """idle priority (0x40): the lowest (owner 2026-12-23: these voices take the card and the processor only when
    nobody else wants them)"""
    try:
        ctypes.windll.kernel32.SetPriorityClass(ctypes.windll.kernel32.GetCurrentProcess(), 0x40)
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
        elif others_busy():
            why = others_busy()
        elif commit_gb() > float(os.environ.get('V4_COMMIT_GB', '55')):
            why = 'memory: %.0f GB committed' % commit_gb()
        elif card_free_mb()[1] > int(os.environ.get('V4_BASE_MB', '3200')):
            why = 'the card is in use (%d MB taken)' % card_free_mb()[1]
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

# (training jobs only: the order agent's CPU checks, ls-intent on the processor, aren't on the card)
OTHERS = ('train_win', 'sft.py', 'dpo.py', 'lora.py', 'super.py', 'train.py', 'train_')
def others_busy():
    """lowest priority (owner 2026-12-23): the order model agent's (or anyone's) training or eval on the card, by its
    processes, or the card's memory taken beyond the desktop's ~1.8 GB before ours is loaded"""
    r = subprocess.run(['powershell', '-NoProfile', '-Command',
                        "Get-CimInstance Win32_Process -Filter \"Name='python.exe' or Name='pythonw.exe' or Name='wsl.exe'\" | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }"],
                       capture_output=True, text=True, creationflags=0x08000000)
    for l in r.stdout.splitlines():
        pid, _, cmd = l.partition('\t'); c = cmd.lower()
        if 'voices4' in c or not pid.strip().isdigit() or int(pid) == os.getpid():
            continue
        if any(k in c for k in OTHERS):
            return 'training: ' + cmd.strip()[:80]
    return None

_mine = [None]
def note_mine():
    """after our model is on the card: what the card holds now (ours and the desktop's)"""
    _mine[0] = card_free_mb()[1]

def card_grew():
    """someone else put something on the card since note_mine() (2.5 GB more than ours and the desktop's)"""
    return _mine[0] is not None and card_free_mb()[1] > _mine[0] + 2500 and 'the card filled up (someone else)'

def commit_gb():
    """the PC's committed memory (GB): the order model's training stalls near the ~73 GB limit (2026-12-23)"""
    class _PI(ctypes.Structure):
        _fields_ = [("cb", ctypes.c_ulong), ("CommitTotal", ctypes.c_size_t), ("CommitLimit", ctypes.c_size_t), ("CommitPeak", ctypes.c_size_t),
                    ("PhysicalTotal", ctypes.c_size_t), ("PhysicalAvailable", ctypes.c_size_t), ("SystemCache", ctypes.c_size_t), ("KernelTotal", ctypes.c_size_t),
                    ("KernelPaged", ctypes.c_size_t), ("KernelNonpaged", ctypes.c_size_t), ("PageSize", ctypes.c_size_t), ("HandleCount", ctypes.c_ulong),
                    ("ProcessCount", ctypes.c_ulong), ("ThreadCount", ctypes.c_ulong)]
    p = _PI(); p.cb = ctypes.sizeof(p); ctypes.windll.psapi.GetPerformanceInfo(ctypes.byref(p), p.cb)
    return p.CommitTotal * p.PageSize / 2**30

def card_free_mb():
    try:
        u, t = subprocess.check_output(['nvidia-smi', '--query-gpu=memory.used,memory.total', '--format=csv,noheader,nounits'], creationflags=0x08000000, timeout=30).decode().split(',')
        return int(t) - int(u), int(u)
    except Exception:
        return 0, 99999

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

_w = {}
import threading
_wlock = threading.Lock()
# where Whisper runs: the card (checks next to ls-tts) or the processor (next to the voice design model: the
# card's memory is shared with the installed app and the desktop, and a model that spills into system memory
# crawls)
WHISPER_DEV = 'cuda:0'
# Latvian is checked by Whisper large-v3-turbo (MIT): Whisper small hears Latvian badly whoever speaks it (28% of orders
# from Piper's own Latvian voice, docs/notes/VOICE-LANGUAGES.md), so it can't tell a good take from a bad one
BIG = os.environ.get('V4_WHISPER_BIG', W + '/whisper-turbo'); BIG_LANGS = ('lv',)
def whisper(code=None):
    with _wlock:
        p = BIG if code in BIG_LANGS and os.path.exists(BIG + '/model.safetensors') else os.environ.get('V4_WHISPER', 'F:/ls-tts/models/whisper-m')
        return _whisper(p)

def _whisper(p):
    if p not in _w:
        import torch
        from transformers import WhisperProcessor, WhisperForConditionalGeneration as WM
        dt = torch.float16 if WHISPER_DEV.startswith('cuda') else torch.float32
        if not WHISPER_DEV.startswith('cuda'):
            torch.set_num_threads(int(os.environ.get('V4_THREADS', '6')))
        _w[p] = (WhisperProcessor.from_pretrained(p), WM.from_pretrained(p, torch_dtype=dt).to(WHISPER_DEV).eval())
    return _w[p]

ZH_PROMPT = {'zh': '以下是普通话的句子。', 'zh-tw': '以下是普通話的句子。'}

def hear(a, sr, code, variant=None):
    """(language Whisper hears, its probability, P(told language), text heard told the language)
    code: Whisper's code; variant 'zh-tw' prompts traditional characters"""
    import torch, librosa
    pr, mo = whisper(code)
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

NO_LID = ('lv', 'uk')
LOUD = -23.6   # (agecheck.py: the median loudness of pack 2d's made-ahead lines, dB RMS)
def tighten(x, sr):
    """silence trimmed at the ends, pauses inside cut to 0.2 s (tts_live.py's)"""
    import librosa
    x, _ = librosa.effects.trim(x, top_db=40); iv = librosa.effects.split(x, top_db=38, frame_length=1024, hop_length=256)
    if len(iv) < 2:
        return x
    o = [x[iv[0][0]:iv[0][1]]]
    for (s0, e0), (s1, e1) in zip(iv, iv[1:]):
        o += [x[e0:e0 + min(s1 - e0, int(.2 * sr))], x[s1:e1]]
    return np.concatenate(o)

def finish(x, sr):
    """24 kHz mono, tightened, at the pack's loudness, peaks under 0.9 (the game's voice packets: lsv-encode takes 24 kHz)"""
    import librosa
    x = np.asarray(x, dtype=np.float32)
    if x.ndim > 1:
        x = x.mean(1)
    if sr != 24000:
        x = librosa.resample(x, orig_sr=sr, target_sr=24000); sr = 24000
    x = tighten(x, sr)
    x = np.concatenate([np.zeros(int(0.05 * sr), np.float32), x, np.zeros(int(0.08 * sr), np.float32)])
    rms = float(np.sqrt(np.mean(x * x))) + 1e-9
    x = x * (10 ** (LOUD / 20) / rms)
    pk = float(np.max(np.abs(x)))
    if pk > 0.9:
        x = x * (0.9 / pk)
    return x, sr

def verdict(s, det, pt, h, expect, wc, accept=(), english_ok=False, typed=None, h_en=None):
    """evalsay.py's rule on what Whisper heard (h; h_en: told English, for an English game phrase): the words (cer <= 0.5)
    and the last word heard; not silent or clipped; heard as that language unless it's a word or two (or an English game
    phrase; Latvian and Ukrainian: NO_LID). Two additions for these casts: the line as players type it counts as its words
    too ("1 хп" for "одне ха пе": Whisper writes what players type), and words nearly all right (cer <= 0.25) have their
    end (a cut-off end shows in the cer; "один на б" for "один на бе"). -> (ok, why, heard, cer, end_ok)"""
    def one(ref, hh, code):
        c = cer(ref, hh, code); e = end_ok(ref, hh, code) or c <= 0.25
        if len(norm(ref, code)) <= 3 and c <= 0.5 and hh.strip():
            e = True
        return c, e
    c, e = one(expect, h, wc)
    if typed and typed != expect:
        c2, e2 = one(typed, h, wc)
        if (c2 <= 0.5 and e2) and not (c <= 0.5 and e):
            c, e = c2, e2
    if english_ok and (c > 0.5 or not e) and wc != 'en' and h_en is not None:
        c2, e2 = one(expect, h_en, 'en')
        if c2 <= 0.5 and e2:
            h, c, e = h_en + ' (told English)', c2, e2
    if accept and norm(h, wc) in [norm(x, wc) for x in list(accept) + [expect]]:
        c, e = 0.0, True
    why = []
    if s['dur'] < 0.3 or s['rms_db'] < -45: why.append('silent/too short')
    if s['clipped_samples'] > 24: why.append('clipping')
    if c > 0.5: why.append('words off (cer %.2f)' % c)
    if not e: why.append('end missing')
    short = len(norm(expect, wc)) <= 6
    # (Latvian and Ukrainian: no language guess. Whisper small's guess on a one-second clip calls Ukrainian "ru" and
    # Latvian anything, while it writes the words right when told the language: "Бомба стоїть." heard as ru, 2026-12-23)
    if det != wc and pt < 0.2 and not short and not (english_ok and det == 'en') and wc not in NO_LID: why.append(f'heard as {det}')
    return not why, '; '.join(why), h, c, e

def check(a, sr, expect, wc, accept=(), english_ok=False, typed=None):
    """v4lib.verdict on a take: Whisper told the language (and told English for an English game phrase). -> (ok, info)"""
    s = audio_stats(a, sr)
    det, pd, pt, h = hear(a, sr, wc)
    h_en = None
    if english_ok and wc != 'en':
        c0 = cer(expect, h, wc)
        if c0 > 0.5 or not end_ok(expect, h, wc):
            h_en = hear(a, sr, 'en')[3]
    ok, why, h, c, e = verdict(s, det, pt, h, expect, wc, accept, english_ok, typed, h_en)
    return ok, dict(s, lang_heard=det, p_target=round(pt, 2), heard=h, cer=round(c, 2), end_ok=e, why=why)
