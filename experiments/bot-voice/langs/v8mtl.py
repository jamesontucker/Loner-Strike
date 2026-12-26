# v8mtl.py: pack 2g's lines by Resemble AI's Chatterbox Multilingual (MIT; the nv venv, its chatterbox read from the cb
# venv) for languages it doesn't list, read in a close language's letters: Serbian and Croatian (and Lithuanian, to
# compare) written the way Polish spells the same sounds ("povlačim se" -> "powlaczim se"), said with language "pl", cloned
# from each voice's VoxCPM2-designed reference (v8vox.py), so no voice conversion. For when NeonGecko's Common Voice VITS
# drops the first sounds of short lines (srccheck8.py: Serbian 8 of 59, Croatian 11 of 66 said right). Each take heard by
# Whisper told the real language (v8lib); up to 3 takes.
#   lines <jobs.json> <res.json> [out folder]    bake
import os, sys, json, time, re
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v8lib import *
low()
import soundfile as sf, torch
ROUTE = 'mtl'
C = json.load(open(W + '/cast8.json', encoding='utf-8'))
st = json.load(open(W + '/design8.json', encoding='utf-8')) if os.path.exists(W + '/design8.json') else {}

def bcs_pl(t):
    t = t.lower()
    for a, b in (('dž', 'dż'), ('lj', 'li'), ('nj', 'ni'), ('č', 'cz'), ('š', 'sz'), ('ž', 'ż'), ('đ', 'dź'), ('h', 'ch'), ('v', 'w')):
        t = t.replace(a, b)
    return t

def lt_pl(t):
    t = t.lower()
    for a, b in (('dž', 'dż'), ('š', 'sz'), ('ž', 'ż'), ('č', 'cz'), ('v', 'w'), ('ė', 'e'), ('ę', 'e'), ('ą', 'a'), ('į', 'i'), ('y', 'i'), ('ų', 'u'), ('ū', 'u')):
        t = t.replace(a, b)
    return re.sub(r'(?<!c)h', 'ch', t)

READ = {'sr': ('pl', bcs_pl), 'hr': ('pl', bcs_pl), 'lt': ('pl', lt_pl)}

def routed(code):
    """pack 2g: route8.json (choose8.py, after the pilot) says which maker says each language's lines; none yet: all"""
    p = W + '/route8.json'
    return not os.path.exists(p) or json.load(open(p, encoding='utf-8')).get(code, ROUTE) == ROUTE   # (none yet for it: its pilot)

def card_wanted():
    return game() or foreign_lock() or integration_gpu() or gpu_wanted() or others_busy() or card_grew()

def load():
    if not wait_clear(int(os.environ.get('V4_WAIT_MIN', '5'))):
        sys.exit(75)
    from chatterbox.mtl_tts import ChatterboxMultilingualTTS
    import chatterbox.models.t3.inference.alignment_stream_analyzer as asa
    step = asa.AlignmentStreamAnalyzer.step
    def safe(self, logits, *a, **k):
        try:
            return step(self, logits, *a, **k)
        except IndexError:   # (a line of a few letters: the analyzer's window is empty; chatterbox 0.1.7)
            return logits
    asa.AlignmentStreamAnalyzer.step = safe
    m = ChatterboxMultilingualTTS.from_local(W + '/models/mtl', 'cuda')
    # (chatterbox 0.1.7's multilingual generate drops only the stop tokens: a take that ends in another special token
    # (7363 > 6561, 2026-12-25) reached s3gen's flow and its index ran off the table, a device-side assert that left the
    # card unusable for the rest of the run. Its English generate keeps the speech tokens only (< 6561): the same here)
    inference = m.s3gen.inference
    def speech_only(*a, **k):
        t = k.get('speech_tokens')
        if t is not None:
            k['speech_tokens'] = t[t < 6561]
        return inference(*a, **k)
    m.s3gen.inference = speech_only
    whisper(); note_mine(); log('Chatterbox Multilingual ready')
    return m

def lines(m, jf, rf, out='wav'):
    J = json.load(open(jf, encoding='utf-8')); res = json.load(open(rf, encoding='utf-8')) if os.path.exists(rf) else {}
    OUT = W + '/' + out; n = 0; errors = [0]
    def save():
        tmp = rf + '.tmp'; json.dump(res, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, rf)
    todo = [j for j in J['jobs'] if j['code'] in READ and routed(j['code']) and not (res.get(j['id']) or {}).get('done') and (st.get(j['voice']) or {}).get('ref')]
    log(len(todo), 'lines to make')
    for j in todo:
        n += 1
        if n % 8 == 0:
            save()
            if card_wanted():
                drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
        lang, conv = READ[j['code']]; tries = []; best = None
        for k in range(j.get('tries', 3)):
            try:
                t0 = time.time()
                with torch.no_grad():
                    w = m.generate(conv(j['text']), language_id=lang, audio_prompt_path=st[j['voice']]['ref'], exaggeration=0.5,
                                   cfg_weight=0.5, temperature=0.8 if k < 2 else 0.65)
                ms = (time.time() - t0) * 1000
                x, xsr = finish(w.squeeze(0).cpu().numpy().astype(np.float32), m.sr)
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
                    # (the card's context is gone: this line is marked failed and the run starts again (exit 75: the chain
                    # runs it again) rather than every line after it failing)
                    res[j['id']] = dict(j, tries=tries, ok=False, done=True, error=repr(e)[:200]); save(); sys.exit(75)
                errors[0] += 1
                if errors[0] >= 5:
                    save(); log('5 errors in a row: stopping'); sys.exit(1)
                continue
            errors[0] = 0
        if best is None:
            res[j['id']] = dict(j, tries=tries, ok=False, done=False, error=True); continue
        log(j['id'], 'ok' if best[1]['ok'] else 'NO ' + best[1]['why'], '|', best[1]['heard'], '| %d ms' % tries[0]['ms'])
        res[j['id']] = dict(j, tries=tries, ok=best[1]['ok'], done=True, how='mtl-' + lang)
    save(); log('LINES DONE', sum(1 for r in res.values() if r.get('ok')), 'of', len(res), 'pass')

BAKE = {'sr': 'da, znači, mislim da ovu rundu igramo polako. nemaju para, tako da, ovaj, verovatno će samo da nam utrče.',
        'hr': 'da, znači, mislim da ovu rundu igramo polako. nemaju novca, tako da, ovaj, vjerojatno će nam samo utrčati.',
        'lt': 'taip, žodžiu, manau, šitą raundą žaidžiam ramiai. jie neturi pinigų, tai, ee, turbūt tiesiog bėgs ant mūsų.'}

def bake(m):
    """each routed voice's preview (preview/<voice>.wav): the calm line, best of 3 by Whisper"""
    os.makedirs(W + '/preview', exist_ok=True)
    for code, L in C['langs'].items():
        if code not in READ or not routed(code):
            continue
        lang, conv = READ[code]
        for v in sorted(L['voices'], key=lambda v: v['prio']):
            name = v['name']
            if not (st.get(name) or {}).get('ref') or os.path.exists(f'{W}/preview/{name}.wav'):
                continue
            if card_wanted():
                drop_lock(); log('the card is wanted: stopping (75)'); sys.exit(75)
            best = None
            for k in range(3):
                with torch.no_grad():
                    w = m.generate(conv(BAKE[code]), language_id=lang, audio_prompt_path=st[name]['ref'], exaggeration=0.5, cfg_weight=0.5)
                x, xsr = finish(w.squeeze(0).cpu().numpy().astype(np.float32), m.sr)
                ok, info = check(x, xsr, BAKE[code], L['whisper'])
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
