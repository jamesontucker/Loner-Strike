# v4vc.py: pack 2f's Latvian and Ukrainian lines (the cb venv, on the card): Piper's CC0 native voices say the line
# (Latvian: aivars; Ukrainian: ukrainian_tts's lada, mykyta, tetiana, the speaker of the voice's sex), and Chatterbox's
# voice conversion (MIT) turns it into the invented voice (its VoxCPM2-designed reference, v4vox.py design): the words
# and the accent stay native, the voice is the cast's. Each take heard by Whisper (v4lib.check); up to 3 takes.
#   lines <jobs.json> <res.json>    the cast's lines (jobs as v4vox.py's)
#   bake <codes>                    each voice's preview line (preview/<voice>.wav)
# The card: as v4vox.py (exit 75 when it's wanted).
import os, sys, json, time, io, wave, random
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v4lib import *
low()
import soundfile as sf, torch
C = json.load(open(W + '/cast4.json', encoding='utf-8'))
VOX = {v['name']: dict(v, code=code, whisper=L['whisper']) for code, L in C['langs'].items() for v in L['voices']}
st = json.load(open(W + '/design4.json', encoding='utf-8')) if os.path.exists(W + '/design4.json') else {}
PIPER = {'lv': ('lv_LV-aivars-medium', {'m': [None], 'f': [None]}),
         'uk': ('uk_UA-ukrainian_tts-medium', {'m': [1], 'f': [0, 2]})}   # (lada 0, mykyta 1, tetiana 2)
BAKE = {'lv': 'jā, nu, man liekas, šo raundu spēlējam mierīgi. viņiem nav naudas, tāpēc, ē, viņi droši vien vienkārši skries virsū.',
        'uk': 'так, ну, я думаю, цей раунд граємо спокійно. у них немає грошей, тож, е-е, вони, мабуть, просто побіжать на нас.'}

def pace(v):
    base = 1.12 if v['group'] == 'old' else 0.95 if v['group'] == 'kid' else 1.0
    return base * random.Random(v['name']).uniform(0.94, 1.06)

_pv = {}
def piper(code, text, v, k):
    from piper import PiperVoice, SynthesisConfig
    name, spk = PIPER[code]
    if code not in _pv:
        _pv[code] = PiperVoice.load(f'{W}/piper/{name}.onnx')
    pick = spk[v['sex']]; s = pick[random.Random(v['name']).randrange(len(pick))]
    cfg = SynthesisConfig(speaker_id=s, length_scale=pace(v) * (1 + 0.04 * (k % 2)), noise_scale=0.667, noise_w_scale=0.8)
    b = io.BytesIO()
    with wave.open(b, 'wb') as w:
        _pv[code].synthesize_wav(text, w, syn_config=cfg)
    b.seek(0); a, sr = sf.read(b, dtype='float32')
    return a, sr

DEV = os.environ.get('V4_DEVICE', 'cuda')   # (cpu: the processor alone, no card, no lock; V4_THREADS threads)
if DEV == 'cpu':
    import v4lib
    v4lib.WHISPER_DEV = 'cpu'; torch.set_num_threads(int(os.environ.get('V4_THREADS', '3')))

def card_wanted():
    if DEV == 'cpu':
        return stop_asked()
    return game() or foreign_lock() or integration_gpu() or gpu_wanted() or others_busy() or card_grew()

def load():
    if DEV != 'cpu' and not wait_clear(int(os.environ.get('V4_WAIT_MIN', '5'))):
        sys.exit(75)
    from chatterbox.vc import ChatterboxVC
    vc = ChatterboxVC.from_pretrained(DEV)
    whisper()
    if DEV != 'cpu':
        note_mine()
    log('Chatterbox VC ready')
    return vc

def convert(vc, a, sr, ref):
    tmp = f'{W}/tmp/vc_src_{os.getpid()}.wav'; sf.write(tmp, a, sr)
    with torch.no_grad():
        w = vc.generate(tmp, target_voice_path=ref)
    return w.squeeze(0).cpu().numpy().astype(np.float32), vc.sr

def lines(vc, jf, rf):
    J = json.load(open(jf, encoding='utf-8')); res = json.load(open(rf, encoding='utf-8')) if os.path.exists(rf) else {}
    OUT = W + '/wav'; n = 0
    def save():
        tmp = rf + '.tmp'; json.dump(res, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, rf)
    todo = [j for j in J['jobs'] if not (res.get(j['id']) or {}).get('done') and (st.get(j['voice']) or {}).get('ref')]
    log(len(todo), 'lines to make')
    for j in todo:
        n += 1
        if n % 10 == 0:
            save()
            if card_wanted():
                drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        v = VOX[j['voice']]; tries = []; best = None
        for k in range(j.get('tries', 3)):
            t0 = time.time()
            a, sr = piper(v['code'], j['text'], v, k)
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
        log(j['id'], 'ok' if best[1]['ok'] else 'NO ' + best[1]['why'], '|', best[1]['heard'], '| %d ms' % tries[0]['ms'])
        res[j['id']] = dict(j, tries=tries, ok=best[1]['ok'], done=True)
    save(); log('LINES DONE', sum(1 for r in res.values() if r.get('ok')), 'of', len(res), 'pass')

def bake(vc, codes):
    os.makedirs(W + '/preview', exist_ok=True)
    for name, v in VOX.items():
        if v['code'] not in codes or not (st.get(name) or {}).get('ref') or os.path.exists(f'{W}/preview/{name}.wav'):
            continue
        a, sr = piper(v['code'], BAKE[v['code']], v, 0)
        y, ysr = convert(vc, a, sr, st[name]['ref']); x, xsr = finish(y, ysr)
        sf.write(f'{W}/preview/{name}.wav', x, xsr, subtype='PCM_16'); log(name, 'preview %.1f s' % (len(x) / xsr))
    log('BAKE DONE')

if __name__ == '__main__':
    try:
        if sys.argv[1] == 'lines':
            lines(load(), sys.argv[2], sys.argv[3])
        elif sys.argv[1] == 'bake':
            bake(load(), sys.argv[2].split(','))
    finally:
        if DEV != 'cpu':
            drop_lock()
