# v8uz.py: pack 2g's Uzbek lines (the uzv venv: F:/ls-dev/voices8/uzv, transformers 4.46.3 and peft 0.17.1 as the adapter
# was trained with, the cb venv's torch read under it), on the card. UAzimov/Uzbek-tts-chatterbox (MIT: a LoRA on
# Resemble AI's Chatterbox, MIT; trained on ISSAI's Uzbek Speech Corpus, CC-BY-4.0, Common Voice Uzbek, CC0, and
# YouTube-derived sets published as Apache-2.0; the owner OK'd this source 2026-12-24) says each line as the invented
# voice: the voice's VoxCPM2-designed reference (v8vox.py) is the clone prompt, so no voice conversion is needed. The
# adapter is loaded the way its docs/ADAPTER_RECONSTRUCTION.md says (gokhaneraslan/chatterbox-finetuning's code,
# Apache-2.0: Chatterbox English with the multilingual grapheme vocabulary, 2454 tokens). Its own advice: ASCII
# apostrophes, repetition_penalty 2.0, temperature 0.8, exaggeration 0.5, cfg_weight 0.5, the first ~0.2 s trimmed.
# Each take heard by Whisper (v8lib); up to 3 takes.
#   lines <jobs.json> <res.json>    bake
# Uzbek's takes are their own files (res_uz*.json, wav/uz_*): dropping Uzbek drops them and nothing else.
import os, sys, json, time, re, random
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v8lib import *
low()
import soundfile as sf, torch
C = json.load(open(W + '/cast8.json', encoding='utf-8'))
VOX = {v['name']: dict(v, code=code, whisper=L['whisper']) for code, L in C['langs'].items() for v in L['voices'] if code == 'uz'}
st = json.load(open(W + '/design8.json', encoding='utf-8')) if os.path.exists(W + '/design8.json') else {}
UZ = W + '/models/uz'
BAKE = "ha, xullas, menimcha bu raundni sekin o'ynaymiz. ularda pul yo'q, shuning uchun, e, to'g'ri ustimizga yugurishadi."

def ascii_apos(t):
    return re.sub("[\u02bb\u02bc\u2018\u2019`]", "'", t)

def card_wanted():
    return game() or foreign_lock() or integration_gpu() or gpu_wanted() or others_busy() or card_grew()

def load():
    if not wait_clear(int(os.environ.get('V4_WAIT_MIN', '5'))):
        sys.exit(75)
    sys.path.append(W + '/models/toolkit')   # (last: the toolkit's code never shadows an installed package)
    from src.chatterbox_.tts import ChatterboxTTS
    from src.chatterbox_.models.t3.t3 import T3
    from src.model import resize_and_load_t3_weights
    from peft import PeftModel
    eng = ChatterboxTTS.from_local(UZ + '/base', device='cpu')
    hp = eng.t3.hp; hp.text_tokens_dict_size = 2454
    if hasattr(hp, 'use_cache'):
        hp.use_cache = False
    t3 = resize_and_load_t3_weights(T3(hp=hp), eng.t3.state_dict())
    t3 = PeftModel.from_pretrained(t3, UZ + '/adapter', is_trainable=False).merge_and_unload()
    eng.t3 = t3.to('cuda').eval(); eng.s3gen.to('cuda'); eng.ve.to('cuda'); eng.device = 'cuda'
    if eng.conds is not None:
        eng.conds = eng.conds.to('cuda')
    whisper(); note_mine(); log('Uzbek Chatterbox ready')
    return eng

def say(eng, text, ref, k):
    with torch.no_grad():
        w = eng.generate(ascii_apos(text), audio_prompt_path=ref, repetition_penalty=2.0, temperature=0.8 if k < 2 else 0.7,
                         exaggeration=0.5, cfg_weight=0.5)
    a = w.squeeze(0).cpu().numpy().astype(np.float32)
    return a[int(0.15 * eng.sr):], eng.sr

def lines(eng, jf, rf, out='wav'):
    """out: the folder in V8_W the takes go to (a comparison run keeps its own)"""
    J = json.load(open(jf, encoding='utf-8')); res = json.load(open(rf, encoding='utf-8')) if os.path.exists(rf) else {}
    OUT = W + '/' + out; n = 0; errors = [0]
    def save():
        tmp = rf + '.tmp'; json.dump(res, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, rf)
    todo = [j for j in J['jobs'] if j['code'] == 'uz' and not (res.get(j['id']) or {}).get('done') and (st.get(j['voice']) or {}).get('ref')]
    log(len(todo), 'lines to make')
    for j in todo:
        n += 1
        if n % 8 == 0:
            save()
            if card_wanted():
                drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        tries = []; best = None
        for k in range(j.get('tries', 3)):
            try:
                t0 = time.time()
                y, ysr = say(eng, j['text'], st[j['voice']]['ref'], k)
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

def bake(eng):
    os.makedirs(W + '/preview', exist_ok=True)
    for name, v in sorted(VOX.items(), key=lambda kv: kv[1]['prio']):
        if not (st.get(name) or {}).get('ref') or os.path.exists(f'{W}/preview/{name}.wav'):
            continue
        if card_wanted():
            drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        best = None
        for k in range(3):
            y, ysr = say(eng, BAKE, st[name]['ref'], k); x, xsr = finish(y, ysr)
            ok, info = check(x, xsr, BAKE, 'uz')
            if best is None or (ok, -info['cer']) > (best[0], -best[1]['cer']):
                best = (ok, info, x)
            if ok:
                break
        sf.write(f'{W}/preview/{name}.wav', best[2], 24000, subtype='PCM_16'); log(name, 'preview', 'ok' if best[0] else best[1]['why'])
    log('BAKE DONE')

if __name__ == '__main__':
    try:
        if sys.argv[1] == 'lines':
            lines(load(), sys.argv[2], sys.argv[3], *sys.argv[4:5])
        elif sys.argv[1] == 'bake':
            bake(load())
    finally:
        drop_lock()
