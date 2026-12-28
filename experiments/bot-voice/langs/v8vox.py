# v8vox.py: pack 2g's VoxCPM2 part, v4vox.py's design for castspec8.py's casts (cast8.json -> design8.json, refs/): every
# voice says the Russian reference (none of the eight is VoxCPM2's; only its timbre is used: v8vc.py turns the native
# words into it). Run with the vx venv (read only, S:/ls-agents/voices4/vx). v4vox.py's notes:
# v4vox.py: pack 2f's VoxCPM2 part (the vx venv, on the card): 
#   design [codes] [names]: each voice's reference, made by VoxCPM2 voice design from its castspec4.py description:
#       Polish and Turkish voices say their language's reference sentence (it becomes the voice the lines are cloned
#       from), Latvian and Ukrainian voices a Russian one (only its timbre is used: Chatterbox's voice conversion turns
#       Piper's native Latvian/Ukrainian into it). 3 takes; kept: Whisper heard it, 4-14 s, pitch in the voice's window.
#   lines <jobs.json> <res.json>: Polish and Turkish lines cloned from the voice's own reference (its words as the
#       prompt: continuation, so the voice stays the same), each heard by Whisper (v4lib.check); up to 3 takes.
# The card: v4lib's guard (the owner's game, someone else's F:/gpu-lock or F:/gpu-want, the integration agent's voice
# gate); between items, a wanted card makes it save and exit 75 (v4chain.py runs it again once the card is free).
import os, sys, json, time, glob
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v8lib import *
low()
import soundfile as sf, torch
ROUTE = 'vx'
MODEL = os.environ.get('V4_VOX', 'F:/ls-tts/models/voxcpm2')
C = json.load(open(W + '/cast8.json', encoding='utf-8'))
VOX = {v['name']: dict(v, code=code, whisper=L['whisper'], lname=L['name'], how=L['how']) for code, L in C['langs'].items() for v in L['voices']}
REF = {'pl': 'no, nie wiem. chyba znowu pójdą na długą, tak jak ostatnio. możemy chwilę poczekać i zobaczyć. a kto w ogóle ma pakę?',
       'tr': 'ya, bilmiyorum. bence yine uzuna gidecekler, geçen sefer gibi. biraz bekleyip bakalım. bu arada bomba kimde?',
       'ru': 'да не знаю. по-моему, они опять на длину пойдут, как в прошлый раз. давай подождём немного, посмотрим. у кого бомба, кстати?'}
# pitch windows (Hz) by kind: castspec_ages.py LIMITS's, design.py's for adults
HZ = {'adultm': (75, 165), 'adultf': (150, 265), 'pre': (185, 320), 'crack': (115, 290), 'settling': (105, 215), 'girl': (195, 320),
      'gunsteady': (185, 320), 'oldm': (85, 175), 'oldf': (140, 250)}
def window(v):
    return HZ['adult' + v['sex']] if v['kind'] == 'adult' else HZ[v['kind']]
RD = W + '/refs'; os.makedirs(RD, exist_ok=True)
STATE = W + '/design8.json'; st = json.load(open(STATE, encoding='utf-8')) if os.path.exists(STATE) else {}
def save_state():
    tmp = STATE + '.tmp'; json.dump(st, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, STATE)

DEV = os.environ.get('V4_DEVICE', 'cuda')   # (cpu: the processor alone, no card, no lock; V4_THREADS threads, float32)
if DEV == 'cpu':
    import v4lib
    v4lib.WHISPER_DEV = 'cpu'; torch.set_num_threads(int(os.environ.get('V4_THREADS', '3')))

def routed(code):
    """pack 2g: route8.json (choose8.py, after the pilot) says which maker says each language's lines; none yet: all"""
    p = W + '/route8.json'
    return not os.path.exists(p) or json.load(open(p, encoding='utf-8')).get(code, ROUTE) == ROUTE   # (none yet for it: its pilot)

def card_wanted():
    if DEV == 'cpu':
        return stop_asked()
    return game() or foreign_lock() or integration_gpu() or gpu_wanted() or others_busy() or card_grew()

def load():
    if DEV != 'cpu' and not wait_clear(int(os.environ.get('V4_WAIT_MIN', '5'))):
        sys.exit(75)
    from voxcpm import VoxCPM
    # (bfloat16, the checkpoint's own, has no fast path on the 2080 Ti (Turing): ~2.7 steps a second. float16 runs there)
    import voxcpm.model.voxcpm2 as vm
    vm.pick_runtime_dtype = lambda device, dt: os.environ.get('V4_DTYPE', 'float32' if DEV == 'cpu' else 'float16')
    m = VoxCPM.from_pretrained(MODEL, load_denoiser=False, optimize=False, device=DEV)
    gen(m, 'test'); whisper()
    if DEV != 'cpu':
        torch.cuda.synchronize(); note_mine()
    log('VoxCPM2 ready, sample rate', m.tts_model.sample_rate)
    return m

def gen(m, text, **kw):
    with torch.no_grad():
        return m.generate(text=text, cfg_value=float(os.environ.get('V4_CFG', '2.0')), inference_timesteps=int(os.environ.get('V4_STEPS', '10')), **kw)

def design(m, names):
    import goofy
    sr = m.tts_model.sample_rate; n = 0
    for name in names:
        v = VOX[name]
        if st.get(name, {}).get('ref'):
            continue
        n += 1
        if n > 1 and card_wanted():
            save_state(); drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        rl = v['code'] if v['how'] == 'voxcpm' else 'ru'; text = REF[rl]; lo, hi = window(v); takes = []
        for k in range(int(os.environ.get('V4_TAKES', '3'))):
            t0 = time.time(); a = gen(m, f"({v['en']}){text}"); ms = (time.time() - t0) * 1000
            f = f'{RD}/{name}_t{k}.wav'; sf.write(f, a, sr)
            ok, info = check(a, sr, text, rl); ft = goofy.feats(a, sr); d = len(a) / sr
            hz = ft['hz'] if ft else 0
            why = [info['why']] if info['why'] else []
            if not (4.0 <= d <= 14.0): why.append('length %.1f s' % d)
            if not (lo <= hz <= hi): why.append('pitch %d Hz (want %d-%d)' % (hz, lo, hi))
            # (the closer to the window's middle and the cleaner the words, the better)
            mid = (lo * hi) ** 0.5; score = len(why) * 10 + info['cer'] + abs(np.log2(max(hz, 1) / mid))
            takes.append(dict(file=f, ok=not why, why='; '.join(why), hz=round(hz), sd=round(ft['sd'], 2) if ft else 0, dur=round(d, 1), cer=info['cer'], heard=info['heard'], ms=round(ms), score=round(score, 2)))
            log(name, 'take', k, 'ok' if not why else why, 'hz %d' % hz, '%.1f s' % d, '%d ms' % ms)
            if not why and k >= 1:
                break
        best = min(takes, key=lambda t: t['score'])
        st[name] = dict(takes=takes, ref=best['file'] if best['ok'] else None, ref_text=text, ref_lang=rl, hz=best['hz'], why=None if best['ok'] else best['why'])
        if best['ok']:
            os.replace(best['file'], f'{RD}/{name}.wav'); st[name]['ref'] = f'{RD}/{name}.wav'
        save_state()
    log('DESIGN DONE', sum(1 for n in names if st.get(n, {}).get('ref')), 'of', len(names), 'with a reference')

def lines(m, jf, rf, out='wav'):
    """(pack 2g: out, the folder in V8_W the takes go to: a comparison run keeps its own)"""
    J = json.load(open(jf, encoding='utf-8')); res = json.load(open(rf, encoding='utf-8')) if os.path.exists(rf) else {}
    sr = m.tts_model.sample_rate; OUT = W + '/' + out; n = 0; errors = [0]
    def save():
        tmp = rf + '.tmp'; json.dump(res, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, rf)
    todo = [j for j in J['jobs'] if routed(j['code']) and not (res.get(j['id']) or {}).get('done') and st.get(j['voice'], {}).get('ref')]
    log(len(todo), 'lines to make')
    for j in todo:
        n += 1
        if n % 8 == 0:
            save()
            if card_wanted():
                drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        s = st[j['voice']]; tries = []; best = None
        for k in range(j.get('tries', 3)):
            try:
                t0 = time.time()
                a = gen(m, j['text'], prompt_wav_path=s['ref'], prompt_text=s['ref_text'], reference_wav_path=s['ref'])
                ms = (time.time() - t0) * 1000
                x, xsr = finish(a, sr)
                ok, info = check(x, xsr, j['expect'], j['whisper'], j.get('accept', []), j.get('english_ok', False), j.get('typed'))
                info.update(try_=k, ms=round(ms), ok=ok); tries.append(info)
                sc = (0 if ok else 10) + info['cer']
                if best is None or sc < best[0]:
                    best = (sc, info)
                    os.makedirs(f"{OUT}/{j['voice']}", exist_ok=True); sf.write(f"{OUT}/{j['voice']}/{j['line']}.wav", x, xsr, subtype='PCM_16')
                if ok:
                    break
            except Exception as e:   # (one line that breaks the model is that line's take, not the run's end)
                import traceback; log(j['id'], 'ERROR', repr(e)[:200]); traceback.print_exc(); sys.stdout.flush()
                if 'CUDA' in str(e):
                    res[j['id']] = dict(j, tries=tries, ok=False, done=True, error=repr(e)[:200]); save(); sys.exit(75)
                errors[0] += 1
                if errors[0] >= 5:
                    save(); log('5 errors in a row: stopping'); sys.exit(1)
                continue
            errors[0] = 0
        if best is None:
            res[j['id']] = dict(j, tries=tries, ok=False, done=False, error=True); continue
        log(j['id'], 'ok' if best[1]['ok'] else 'NO ' + best[1]['why'], '|', best[1]['heard'], '| %d ms' % tries[0]['ms'])
        res[j['id']] = dict(j, tries=tries, ok=best[1]['ok'], done=True)
    save(); log('LINES DONE', sum(1 for r in res.values() if r.get('ok')), 'of', len(res), 'pass')

# (pack 2g: the eight languages' calm preview lines, v8vc.py's)
BAKE8 = {'ro': 'da, deci, cred că jucăm runda asta liniștit. n-au bani, așa că, ă, probabil vin direct peste noi.',
         'bg': 'да, значи, мисля, че играем този рунд спокойно. нямат пари, така че, ъъ, сигурно направо ще ни нападнат.',
         'cs': 'jo, takže, myslím, že tohle kolo hrajeme v klidu. nemají peníze, takže, ehm, asi na nás prostě poběží.',
         'sr': 'da, znači, mislim da ovu rundu igramo polako. nemaju para, tako da, ovaj, verovatno će samo da nam utrče.',
         'hr': 'da, znači, mislim da ovu rundu igramo polako. nemaju novca, tako da, ovaj, vjerojatno će nam samo utrčati.',
         'lt': 'taip, žodžiu, manau, šitą raundą žaidžiam ramiai. jie neturi pinigų, tai, ee, turbūt tiesiog bėgs ant mūsų.',
         'kk': 'иә, жалпы, менің ойымша, бұл раундты асықпай ойнаймыз. оларда ақша жоқ, сондықтан, ээ, бізге тура жүгіріп келеді.',
         'hu': 'igen, szóval, szerintem ezt a kört nyugisan játsszuk. nincs pénzük, úgyhogy, ö, valószínűleg csak ránk rohannak.'}
BAKE = {**BAKE8, 'pl': 'no dobra, myślę, że gramy tę rundę spokojnie. nie mają kasy, więc, yyy, pewnie po prostu na nas ruszą.',
        'tr': 'evet, yani, bence bu eli yavaş oynayalım. paraları yok, o yüzden, ıı, herhalde direkt üstümüze koşacaklar.'}
def bake(m, codes):
    """each Polish and Turkish voice's preview (preview/<voice>.wav): a calm line cloned from its reference, heard right"""
    os.makedirs(W + '/preview', exist_ok=True); sr = m.tts_model.sample_rate; n = 0
    for name, v in sorted(VOX.items(), key=lambda kv: kv[1]['prio']):
        s = st.get(name) or {}
        if v['code'] not in codes or not routed(v['code']) or not s.get('ref') or os.path.exists(f'{W}/preview/{name}.wav'):
            continue
        n += 1
        if n > 1 and card_wanted():
            drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        best = None
        for k in range(3):
            a = gen(m, BAKE[v['code']], prompt_wav_path=s['ref'], prompt_text=s['ref_text'], reference_wav_path=s['ref']); x, xsr = finish(a, sr)
            ok, info = check(x, xsr, BAKE[v['code']], v['whisper'])
            if best is None or (ok, -info['cer']) > (best[0], -best[1]['cer']):
                best = (ok, info, x)
            if ok:
                break
        sf.write(f'{W}/preview/{name}.wav', best[2], 24000, subtype='PCM_16'); log(name, 'preview', 'ok' if best[0] else best[1]['why'])
    log('BAKE DONE')

if __name__ == '__main__':
    mode = sys.argv[1]
    try:
        if mode == 'design':
            codes = sys.argv[2].split(',') if len(sys.argv) > 2 and sys.argv[2] else list(C['langs'])
            only = sys.argv[3].split(',') if len(sys.argv) > 3 else None
            names = [n for n, v in VOX.items() if v['code'] in codes and (only is None or n in only)]
            if all(st.get(n, {}).get('ref') for n in names):
                log('DESIGN DONE (nothing to do)'); sys.exit(0)
            design(load(), names)
        elif mode == 'bake':
            bake(load(), sys.argv[2].split(','))
        elif mode == 'lines':
            lines(load(), sys.argv[2], sys.argv[3], *sys.argv[4:5])
    finally:
        if DEV != 'cpu':
            drop_lock()
