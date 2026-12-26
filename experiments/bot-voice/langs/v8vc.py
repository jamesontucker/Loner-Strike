# v8vc.py: pack 2g's lines for the casts whose words come from a free native voice (the nv venv: F:/ls-dev/voices8/nv,
# Coqui for the NeonGecko voices, with the cb venv's torch, chatterbox and piper read under it), on the card:
#   ro  Piper ro_RO-mihai-medium              bg  Piper bg_BG-dimitar-medium
#   cs  Piper cs_CZ-jirka-medium (men), cs_CZ-kasandra-medium (women)
#   kk  Piper kk_KZ-issai-high (men: speakers 0 1; women: 2 3 4 5)
#   hu  Piper hu_HU-imre-medium (men), hu_HU-anna-medium and hu_HU-berta-medium (women)
#   hr  NeonGecko tts-vits-cv-hr               sr  the same Croatian voice saying the Serbian line (Latin letters)
#   lt  NeonGecko tts-vits-cv-lt
# then Chatterbox's voice conversion (MIT) into the invented voice (v8vox.py's design: its reference speaks Russian; only
# its timbre is used), so the words and accent stay the source's and the voice is the cast's. Each take heard by
# Whisper (v8lib: v4lib.check told the language); up to 3 takes, the pace and the source's noise varied between them.
#   lines <jobs.json> <res.json>    the cast's lines (mkjobs8.py)
#   bake <codes>                    each voice's preview line (preview/<voice>.wav)
# The card: as v4vc.py (exit 75 when someone else wants it).
import os, sys, json, time, io, wave, random
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v8lib import *
low()
import soundfile as sf, torch
ROUTE = 'vc'
C = json.load(open(W + '/cast8.json', encoding='utf-8'))
VOX = {v['name']: dict(v, code=code, whisper=L['whisper']) for code, L in C['langs'].items() for v in L['voices']}
st = json.load(open(W + '/design8.json', encoding='utf-8')) if os.path.exists(W + '/design8.json') else {}
PIPER = {'ro': {'m': [('ro_RO-mihai-medium', None)], 'f': [('ro_RO-mihai-medium', None)]},
         'bg': {'m': [('bg_BG-dimitar-medium', None)], 'f': [('bg_BG-dimitar-medium', None)]},
         'cs': {'m': [('cs_CZ-jirka-medium', None)], 'f': [('cs_CZ-kasandra-medium', None)]},
         'kk': {'m': [('kk_KZ-issai-high', 0), ('kk_KZ-issai-high', 1)], 'f': [('kk_KZ-issai-high', s) for s in (2, 3, 4, 5)]},
         'hu': {'m': [('hu_HU-imre-medium', None)], 'f': [('hu_HU-anna-medium', None), ('hu_HU-berta-medium', None)]}}
NEON = {'hr': 'hr', 'sr': 'hr', 'lt': 'lt'}
BAKE = {'ro': 'da, deci, cred că jucăm runda asta liniștit. n-au bani, așa că, ă, probabil vin direct peste noi.',
        'bg': 'да, значи, мисля, че играем този рунд спокойно. нямат пари, така че, ъъ, сигурно направо ще ни нападнат.',
        'cs': 'jo, takže, myslím, že tohle kolo hrajeme v klidu. nemají peníze, takže, ehm, asi na nás prostě poběží.',
        'sr': 'da, znači, mislim da ovu rundu igramo polako. nemaju para, tako da, ovaj, verovatno će samo da nam utrče.',
        'hr': 'da, znači, mislim da ovu rundu igramo polako. nemaju novca, tako da, ovaj, vjerojatno će nam samo utrčati.',
        'lt': 'taip, žodžiu, manau, šitą raundą žaidžiam ramiai. jie neturi pinigų, tai, ee, turbūt tiesiog bėgs ant mūsų.',
        'kk': 'иә, жалпы, менің ойымша, бұл раундты асықпай ойнаймыз. оларда ақша жоқ, сондықтан, ээ, бізге тура жүгіріп келеді.',
        'hu': 'igen, szóval, szerintem ezt a kört nyugisan játsszuk. nincs pénzük, úgyhogy, ö, valószínűleg csak ránk rohannak.'}

def pace(v):
    base = 1.12 if v['group'] == 'old' else 0.95 if v['group'] == 'kid' else 1.0
    return base * random.Random(v['name']).uniform(0.94, 1.06)

_pv = {}
def piper(code, text, v, k):
    from piper import PiperVoice, SynthesisConfig
    pick = PIPER[code][v['sex']]; name, spk = pick[random.Random(v['name']).randrange(len(pick))]
    if name not in _pv:
        _pv[name] = PiperVoice.load(f'{W}/models/piper/{name}.onnx')
        _pv[name + '/inf'] = json.load(open(f'{W}/models/piper/{name}.onnx.json', encoding='utf-8')).get('inference', {})
    # (the takes: the voice's own settings (its model card's: noise 0.5, noise_w 0.333 for mihai, dimitar, jirka), then
    # Piper's usual livelier ones, then the first a little slower: a Romanian test, 2026-12-24, had them about even, so
    # the takes differ)
    inf = _pv[name + '/inf']; ns, nw = inf.get('noise_scale', 0.667), inf.get('noise_w', 0.8)
    ns, nw, ls = [(ns, nw, 1.0), (0.667, 0.8, 1.0), (ns, nw, 1.08)][k % 3]
    cfg = SynthesisConfig(speaker_id=spk, length_scale=pace(v) * ls, noise_scale=ns, noise_w_scale=nw)
    b = io.BytesIO()
    with wave.open(b, 'wb') as w:
        _pv[name].synthesize_wav(text, w, syn_config=cfg)
    b.seek(0); a, sr = sf.read(b, dtype='float32')
    return a, sr

_nv = {}
def neon(code, text, v, k):
    """NeonGecko's Common Voice VITS (config8.json: the checkpoint's speaker embedding, which its own config leaves out)"""
    from TTS.utils.synthesizer import Synthesizer
    m = NEON[code]; d = f'{W}/models/neon/{m}'
    if m not in _nv:
        _nv[m] = Synthesizer(tts_checkpoint=f'{d}/model_file.pth.tar', tts_config_path=f'{d}/config8.json', use_cuda=False)
    s = _nv[m]; s.tts_model.length_scale = pace(v) * (1 + 0.05 * (k % 2)); s.tts_model.inference_noise_scale = 0.667 if k < 2 else 0.5
    # (the line as a sentence: VITS trained on read sentences says a capitalized, ended line more clearly)
    t = text[:1].upper() + text[1:]
    if t[-1:] not in '.!?':
        t += '.'
    w = s.tts(t, speaker_name=m)
    return np.asarray(w, dtype=np.float32), s.output_sample_rate

def source(code, text, v, k):
    return neon(code, text, v, k) if code in NEON else piper(code, text, v, k)

DEV = os.environ.get('V4_DEVICE', 'cuda')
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
    from chatterbox.vc import ChatterboxVC
    vc = ChatterboxVC.from_local(W + '/models/uz/base', DEV)   # (Resemble AI's s3gen + conds, get8.py)
    whisper()
    if DEV != 'cpu':
        note_mine()
    log('Chatterbox VC ready')
    return vc

def convert(vc, a, sr, ref):
    os.makedirs(f'{W}/tmp', exist_ok=True); tmp = f'{W}/tmp/vc_src_{os.getpid()}.wav'; sf.write(tmp, a, sr)
    with torch.no_grad():
        w = vc.generate(tmp, target_voice_path=ref)
    return w.squeeze(0).cpu().numpy().astype(np.float32), vc.sr

def lines(vc, jf, rf, out='wav'):
    """out: the folder in V8_W the takes go to (a comparison run keeps its own)"""
    J = json.load(open(jf, encoding='utf-8')); res = json.load(open(rf, encoding='utf-8')) if os.path.exists(rf) else {}
    OUT = W + '/' + out; n = 0; errors = [0]
    def save():
        tmp = rf + '.tmp'; json.dump(res, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, rf)
    todo = [j for j in J['jobs'] if routed(j['code']) and not (res.get(j['id']) or {}).get('done') and (st.get(j['voice']) or {}).get('ref')]
    log(len(todo), 'lines to make')
    for j in todo:
        n += 1
        if n % 10 == 0:
            save()
            if card_wanted():
                drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        v = VOX[j['voice']]; tries = []; best = None
        for k in range(j.get('tries', 3)):
            try:
                t0 = time.time()
                a, sr = source(v['code'], j['text'], v, k)
                y, ysr = convert(vc, a, sr, st[j['voice']]['ref'])
                ms = (time.time() - t0) * 1000
                x, xsr = finish(y, ysr)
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

def bake(vc, codes):
    os.makedirs(W + '/preview', exist_ok=True); n = 0
    for name, v in sorted(VOX.items(), key=lambda kv: kv[1]['prio']):
        if v['code'] not in codes or not routed(v['code']) or not (st.get(name) or {}).get('ref') or os.path.exists(f'{W}/preview/{name}.wav'):
            continue
        n += 1
        if n % 10 == 0 and card_wanted():
            drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        a, sr = source(v['code'], BAKE[v['code']], v, 0)
        y, ysr = convert(vc, a, sr, st[name]['ref']); x, xsr = finish(y, ysr)
        sf.write(f'{W}/preview/{name}.wav', x, xsr, subtype='PCM_16'); log(name, 'preview %.1f s' % (len(x) / xsr))
    log('BAKE DONE')

if __name__ == '__main__':
    try:
        if sys.argv[1] == 'lines':
            lines(load(), sys.argv[2], sys.argv[3], *sys.argv[4:5])
        elif sys.argv[1] == 'bake':
            bake(load(), sys.argv[2].split(','))
    finally:
        if DEV != 'cpu':
            drop_lock()
