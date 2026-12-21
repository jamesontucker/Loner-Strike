# design.py: the native casts, made the listening test's way (vl_design2.py), many voices per model call.
#   1. VoiceDesign reference in the language: round 0 the description in that language, rounds 1-2 English plus
#      the nationality, rounds 3-4 that plus "Even, steady intonation." (Russian has it from the start: its men's
#      references were too lively without it); kept only when whole, calm and at a plausible pitch (ref_check).
#   2. Base fingerprint (x-vector) of the reference, a bake (Base says a calm line from it), the bake's
#      fingerprint = voice.spk (and voice.txt: its pitch). Portuguese men get the looser pitch-swing limit.
# State: design.json (resumable). Stop: create <W>/STOP.
# The 2.0 age groups (castspec_ages.py): CAST=cast_ages.json STATE=design_ages.json python design.py. Each voice there
# brings its own check limits ("limits": pitch window, pitch sd, slew; "even": False for the breaking voices, which
# never get "Even, steady intonation."), English among the languages (not a native cast).
import os, sys, json, copy, time, glob
sys.path.insert(0, 'F:/ls-tts'); sys.path.insert(0, os.environ.get('VR_W', 'S:/ls-agents/voiceremake'))
from vlc2 import *
import vlc2
low()
import torch, soundfile as sf, goofy
# (the card's memory is shared with the installed app's ls-tts and the desktop (WDDM pages idle ones out). The model and
# its batch stay under this, Whisper runs on the processor, and a call that would go past it is split)
vlc2.WHISPER_DEV = 'cpu'
# (VR_FRAC / VR_CHUNK: a card that's mostly taken by other programs (the installed app's helpers, a browser) pages a
# model that doesn't fit into system memory and crawls; a smaller share and smaller chunks keep it all on the card)
torch.cuda.set_per_process_memory_fraction(float(os.environ.get('VR_FRAC', '0.6')), 0)
C = json.load(open(W + '/' + os.environ.get('CAST', 'cast.json'), encoding='utf-8')); R = W + '/refs'; V = W + '/voices'
os.makedirs(R, exist_ok=True); os.makedirs(V, exist_ok=True)
STATE = W + '/' + os.environ.get('STATE', 'design.json'); st = json.load(open(STATE, encoding='utf-8')) if os.path.exists(STATE) else {}
def save(): json.dump(st, open(STATE, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
EVEN = ' Even, steady intonation.'
EVEN_RU = ' Ровная, спокойная интонация.'
BATCH = 3   # voices per model call (3 takes each)
VOX = {}
for code, Lg in C['langs'].items():
    for v in Lg['voices']:
        VOX[v['name']] = dict(v, code=code, model=Lg['model'], wcode=Lg['whisper'])

import gc
from concurrent.futures import ThreadPoolExecutor
POOL = ThreadPoolExecutor(3)   # the checks (Whisper and pitch on the processor) run while the card makes the next batch
CHUNK = {'design': int(os.environ.get('VR_CHUNK', '5')), 'bake': int(os.environ.get('VR_CHUNK', '5'))}

def chunked(kind, call, n):
    """call(a, b) for the items a..b in chunks that fit the card (a chunk that runs out of its memory: one smaller,
    for the rest of the run)"""
    out, sr, a = [], None, 0
    while a < n:
        yield_check()
        b = min(n, a + CHUNK[kind]); failed = False
        try:
            w, sr = call(a, b)
        except torch.cuda.OutOfMemoryError:
            if CHUNK[kind] <= 1:
                raise
            failed = True
        if failed:
            # (out of the except block: its traceback holds the failed call's tensors until then)
            gc.collect(); torch.cuda.empty_cache(); CHUNK[kind] -= 1; log('out of card memory:', kind, 'chunks of', CHUNK[kind])
            continue
        torch.cuda.empty_cache(); out += list(w); a = b
    return out, sr

def ref_check(f, v, text):
    a, sr = sf.read(f); d = len(a) / sr; det, pd, pt, h = hear(a, sr, v['wcode']); c = cer(text, h, v['wcode']); ft = goofy.feats(a, sr)
    sex, age = v['sex'], v['age']
    hzmax = ((245 if age < 35 else 225) if sex == 'f' else (150 if age < 35 else 135)) + 15; hzmin = 150 if sex == 'f' else 75
    sdmax = 4.2 if sex == 'f' else 3.6
    lm = v.get('limits')
    if lm:   # (a kid's or a very old voice: its own window, castspec_ages.py LIMITS)
        hzmin, hzmax = lm['hz']; sdmax = lm['sd']
    lim = 0.35 if v['wcode'] in ('ja', 'zh', 'ko') else 0.3   # (scripts Whisper may spell another way: kanji/kana, spacing)
    # (Mandarin's tones swing the pitch fast in any calm voice: its takes' median slew was 66, every other language's
    # 47; its limit sits that much higher, as Portuguese men's bakes got a looser one)
    slewmax = 72 if v['code'] == 'zh' else 58
    if lm:
        slewmax = lm['slew'] + (14 if v['code'] == 'zh' else 0)
    ok = c <= lim and end_ok(text, h, v['wcode']) and 6.0 <= d <= 13.5 and ft and ft['sd'] <= sdmax and ft['slew'] <= slewmax and hzmin <= ft['hz'] <= hzmax and det == v['wcode']
    calm = (max(0, ft['sd'] - 3.4) + max(0, ft['slew'] - 56) / 20 + max(0, ft['hz'] - hzmax + 15) / 30 + c) if ft else 9
    return bool(ok), calm, dict(dur=round(d, 1), cer=round(c, 2), heard=h, lang=det, hz=round(ft['hz']) if ft else 0, sd=round(ft['sd'], 2) if ft else 0, slew=round(ft['slew']) if ft else 0)

def instruct(v, rnd):
    L = C['langs'][v['code']]; ru = v['code'] == 'ru'
    even = (v.get('limits') or {}).get('even', True)
    if rnd == 0:
        return v['native'] + (EVEN_RU if ru and even else '') + L['calm']
    return v['en'] + (EVEN if (rnd >= 3 or ru) and even else '') + C['calm_en']

def designs():
    todo = [n for n in VOX if not (st.get(n) or {}).get('ref') and not (st.get(n) or {}).get('gave_up')]
    if not todo:
        return
    from qwen_tts import Qwen3TTSModel
    vd = Qwen3TTSModel.from_pretrained('F:/ls-tts/models/1.7B-VoiceDesign', device_map='cuda:0', dtype=torch.float16, attn_implementation='sdpa')

    def check(n, k, rnd, f):
        v = VOX[n]; ok, calm, info = ref_check(f, v, C['langs'][v['code']]['ref'])
        info.update(take=f'{rnd}{k}', native_description=rnd == 0, ok=ok, calm=round(calm, 2))
        return n, k, rnd, f, ok, calm, info

    def finish(group, rnd, futs):
        best = {}
        for fu in futs:
            n, k, r, f, ok, calm, info = fu.result()
            v = VOX[n]; s = st.setdefault(n, dict(lang=v['code'], sex=v['sex'], age=v['age'], rounds=[], tries=[]))
            s['tries'].append(info); log(n, info)
            if ok and (n not in best or calm < best[n][0]):
                best[n] = (calm, f, r)
        for n in group:
            v = VOX[n]; s = st.setdefault(n, dict(lang=v['code'], sex=v['sex'], age=v['age'], rounds=[], tries=[])); s['rounds'].append(rnd)
            if n in best:
                os.replace(best[n][1], f'{R}/{n}.wav'); s['ref'] = f'{R}/{n}.wav'; s['native_description'] = best[n][2] == 0
                s['desc'] = instruct(VOX[n], best[n][2])
            elif rnd == 4:
                s['gave_up'] = True; log(n, 'NO REFERENCE after 5 rounds')
        save()

    # (Chinese takes made before its slew limit was set: checked again under it, as vl_design2 rechecked its takes)
    redo = [(n, f) for n in VOX if VOX[n]['code'] == 'zh' and not (st.get(n) or {}).get('ref') and not st.get(n, {}).get('rechecked')
            for f in sorted(glob.glob(f'{R}/{n}_[0-9][0-9].wav'))]
    if redo:
        res = list(POOL.map(lambda nf: (nf[0], nf[1], ref_check(nf[1], VOX[nf[0]], C['langs']['zh']['ref'])), redo))
        best = {}
        for n, f, (ok, calm, info) in res:
            log(n, 'recheck', os.path.basename(f), ok, info)
            if ok and (n not in best or calm < best[n][0]):
                best[n] = (calm, f)
        for n in {n for n, _ in redo}:
            st[n]['rechecked'] = True
            if n in best:
                rnd = int(os.path.basename(best[n][1])[-6]); os.replace(best[n][1], f'{R}/{n}.wav')
                st[n]['ref'] = f'{R}/{n}.wav'; st[n]['native_description'] = rnd == 0; st[n]['desc'] = instruct(VOX[n], rnd)
        save()
    try:
        for rnd in range(5):
            need = [n for n in VOX if not (st.get(n) or {}).get('ref') and not (st.get(n) or {}).get('gave_up') and rnd not in (st.get(n) or {}).get('rounds', [])]
            prev = None
            for i in range(0, len(need), BATCH):
                if stop_asked() or not wait_clear(240):
                    if prev:
                        finish(*prev)
                    return 'stop'
                group = need[i:i + BATCH]
                texts, langs, ins, who = [], [], [], []
                for n in group:
                    v = VOX[n]
                    for k in range(3):
                        texts.append(C['langs'][v['code']]['ref']); langs.append(v['model']); ins.append(instruct(v, rnd)); who.append((n, k))
                torch.manual_seed(4100 + rnd * 97 + i); t0 = time.time()
                try:
                    w, sr = chunked('design', lambda a, b: vd.generate_voice_design(text=texts[a:b], language=langs[a:b], instruct=ins[a:b], max_new_tokens=320), len(texts))
                except YieldNow:
                    if prev:
                        finish(*prev)
                    return 'stop'
                log('round', rnd, 'batch', i // BATCH, 'of', (len(need) + BATCH - 1) // BATCH, len(texts), 'takes in %.1f s' % (time.time() - t0))
                futs = []
                for (n, k), x in zip(who, w):
                    f = f'{R}/{n}_{rnd}{k}.wav'; sf.write(f, x, sr); futs.append(POOL.submit(check, n, k, rnd, f))
                if prev:
                    finish(*prev)
                prev = (group, rnd, futs)
            if prev:
                finish(*prev)
    finally:
        del vd; gc.collect(); torch.cuda.empty_cache()

def bakes():
    todo = [n for n, s in st.items() if n in VOX and s.get('ref') and not os.path.exists(f'{V}/{n}/voice.spk') and not s.get('no_bake')]
    if not todo:
        return
    from qwen_tts import Qwen3TTSModel
    base = Qwen3TTSModel.from_pretrained('F:/ls-tts/models/1.7B-Base', device_map='cuda:0', dtype=torch.float16, attn_implementation='sdpa')
    xvec = lambda p: base.create_voice_clone_prompt(ref_audio=p, x_vector_only_mode=True)[0].ref_spk_embedding.float().cpu()
    HZ = {'m': (75, 165), 'f': (150, 265)}
    reff = {}

    def check(n, rnd, k, f, x, sr):
        v = VOX[n]; t = C['langs'][v['code']]['bake']
        det, pd, pt, h = hear(x, sr, v['wcode']); c = cer(t, h, v['wcode']); ft = goofy.feats(x, sr)
        g = goofy.goof(ft, reff[n], v['sex'], v['limits']['bake_hz'][1] - 30 if v.get('limits') else None) if ft and reff.get(n) else 9
        # (the listening test's final bakes (vl_design2.py) took 76 for every voice: 62, first for Portuguese men, threw
        # out most deep men's bakes, where the pitch tracker's octave slips read as fast swings)
        slew = 76
        lim = 0.3 if v['wcode'] in ('ja', 'zh', 'ko') else 0.25
        hz, sdb = HZ[v['sex']], 3.9
        if v.get('limits'):   # (a kid's or a very old voice: its own window, its waver)
            hz, sdb, slew = v['limits']['bake_hz'], v['limits']['sd'] + 0.3, max(slew, v['limits']['slew'] + 12)
        ok = c <= lim and end_ok(t, h, v['wcode']) and ft and hz[0] <= ft['hz'] <= hz[1] and ft['sd'] <= sdb and ft['slew'] <= slew and g <= 1.0
        sc = (max(0, ft['sd'] - 3.4) + max(0, ft['slew'] - 56) / 20 + 4 * c + g) if ft else 9
        log(n, 'bake', rnd, k, 'ok' if ok else 'no', 'cer %.2f' % c, 'hz %d sd %.2f slew %d goof %.2f' % (ft['hz'], ft['sd'], ft['slew'], g) if ft else '', h)
        return n, f, bool(ok), sc, ft

    def finish(group, futs, last):
        best = {}
        for fu in futs:
            n, f, ok, sc, ft = fu.result()
            if ok and (n not in best or sc < best[n][0]):
                best[n] = (sc, f, ft)
        for n, b in best.items():
            os.replace(b[1], f'{R}/{n}_bake.wav'); fp = xvec(f'{R}/{n}_bake.wav').numpy().astype('<f4').reshape(-1); assert fp.size == 2048
            os.makedirs(f'{V}/{n}', exist_ok=True); fp.tofile(f'{V}/{n}/voice.spk'); open(f'{V}/{n}/voice.txt', 'w').write(f"hz {b[2]['hz']:.1f}\n")
            st[n]['bake'] = f'{R}/{n}_bake.wav'; st[n]['bake_hz'] = round(b[2]['hz'], 1); log(n, 'baked')
        if last:
            for n in group:
                if n not in best:
                    st[n]['no_bake'] = True; log(n, 'NO BAKE')
        save()
        return set(best)

    try:
        left = list(todo)
        for rnd in range(2):
            prev = None; done = set()
            for i in range(0, len(left), BATCH):
                if stop_asked() or not wait_clear(240):
                    if prev:
                        finish(*prev)
                    return 'stop'
                group = left[i:i + BATCH]
                texts, langs, prompts, who = [], [], [], []
                for n in group:
                    v = VOX[n]; s = st[n]
                    tmpl = base.create_voice_clone_prompt(ref_audio=s['ref'], x_vector_only_mode=True)
                    it = copy.copy(tmpl[0]); r = it.ref_spk_embedding; it.ref_spk_embedding = xvec(s['ref']).reshape(r.shape).to(r.dtype).to(r.device)
                    reff[n] = goofy.feats(*sf.read(s['ref']))
                    # (VR_BAKE_TAKES: takes a voice a round; the second round is there for one with none passing)
                    for k in range(int(os.environ.get('VR_BAKE_TAKES', '3'))):
                        texts.append(C['langs'][v['code']]['bake']); langs.append(v['model']); prompts.append(it); who.append((n, k))
                torch.manual_seed(700 + rnd * 31 + i); t0 = time.time()
                try:
                    w, sr = chunked('bake', lambda a, b: base.generate_voice_clone(text=texts[a:b], language=langs[a:b], voice_clone_prompt=prompts[a:b], max_new_tokens=280), len(texts))
                except YieldNow:
                    if prev:
                        done |= finish(*prev)
                    return 'stop'
                log('bake round', rnd, 'batch', i // BATCH, 'of', (len(left) + BATCH - 1) // BATCH, len(texts), 'takes in %.1f s' % (time.time() - t0))
                futs = []
                for (n, k), x in zip(who, w):
                    f = f'{R}/{n}_bake{rnd}{k}.wav'; sf.write(f, x, sr); futs.append(POOL.submit(check, n, rnd, k, f, x, sr))
                if prev:
                    done |= finish(*prev)
                prev = (group, futs, rnd == 1)
            if prev:
                done |= finish(*prev)
            left = [n for n in left if n not in done]
    finally:
        del base; gc.collect(); torch.cuda.empty_cache()

whisper()   # (loaded once, before the check threads use it)
stopped = False
try:
    stopped = designs() == 'stop' or bakes() == 'stop'
finally:
    drop_lock()
log('DESIGN STOPPED (run it again to go on)' if stopped else 'DESIGN DONE', sum(1 for n, s in st.items() if n in VOX and os.path.exists(f'{V}/{n}/voice.spk')), 'of', len(VOX), 'voices baked;',
    sum(1 for s in st.values() if s.get('gave_up')), 'no reference;', sum(1 for s in st.values() if s.get('no_bake')), 'no bake')
