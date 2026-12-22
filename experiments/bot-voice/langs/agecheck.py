# agecheck.py: the remake's strict gate before the pack (owner, 2026-12-20: no person listens to the kid and very old
# voices, the automated checks are the bar; a voice that fails is dropped, not shipped). On the processor, after
# evalsay's runs (res_nat.json, res_ages_en.json):
#   every new clip (native remakes and age voices) is kept only if Whisper heard it right (evalsay "ok"), it isn't
#   clipped (no sample at full scale), it's not near-silent (loudness >= -40 dB), its loudness is within 8 dB of pack
#   2d's made-ahead lines (median -23.6 dB), and its length is within 0.5-1.8x of the same line said by the other
#   voices of its language (a take that drags, stalls or got cut);
#   every kid / very old voice is kept only if
#     - its lines pass about as often as the adult voices' same lines (within 12 points, and at least half: a voice
#       the model can't say its lines in is a broken voice),
#     - the pitch of its passing lines together sits in its age window (castspec_ages.py LIMITS bake_hz: a kid that
#       came out like a small child or like an adult, an 85-year-old that came out like a 40-year-old, is out),
#     - its pitch swing across its lines isn't wild (sd within its window + 1.5: the cracks are wanted, warbling isn't).
# Out: agecheck.json {voices: {name: {ok, why, ...}}, bad_clips: [clip ids]}; pack2e.py leaves out what it drops.
import os, sys, json, io, subprocess, statistics as S, collections
import numpy as np, soundfile as sf
W = os.environ.get('VR_W', 'S:/ls-agents/voiceremake'); OLD = 'S:/ls-agents/voicelangs2'
sys.path.insert(0, W)
import goofy
FF = 'C:/ffmpeg/bin/ffmpeg.exe'
load = lambda p: json.load(open(p, encoding='utf-8')) if os.path.exists(p) else {}
RN = load(W + '/res_nat.json'); RE = load(W + '/res_ages_en.json'); R2 = load(OLD + '/res_pack.json')
RC = load(W + '/res_calls_en.json'); RNC = load(W + '/res_natcore.json')
C = load(W + '/cast_ages.json'); DA = load(W + '/design_ages.json')
AGE = {v['name']: dict(v, code=code) for code, L in C['langs'].items() for v in L['voices']}
LOUD_REF = -23.6; LOUD_TOL = 8.0
# (a voice's lines are held to what the cast's adult voices manage on the same lines in its language - pack 2d's
# casts, this run's retries and core lines, the English voices' calls - not a flat rate: Whisper mishears short words
# ("nö", "Stopp bitte") in every voice, and a language's hard core lines would drop most of its kids and grandpas.
# A voice is out when it passes 12 points under that, or under half its lines)
SLACK = 0.12; FLOOR = 0.5; DEFAULT_LINE = 0.85

def final(r):
    t = [x for x in r.get('tries', []) if x.get('file') == r.get('final')]
    return t[0] if t else None

def decode(path):
    r = subprocess.run([FF, '-v', 'error', '-i', path, '-f', 'wav', '-ar', '24000', '-ac', '1', 'pipe:1'], capture_output=True, creationflags=0x08000000)
    try:
        return sf.read(io.BytesIO(r.stdout), dtype='float32')
    except Exception:
        return np.zeros(0, np.float32), 24000

def take(name, f):
    """a take's file: evalsay's folder is its results file's name (par.py's parts: <name>_p0, _p1)"""
    for d in (name, name + '_p0', name + '_p1'):
        p = f'{W}/out/{d}/{f}'
        if os.path.exists(p):
            return p
    return None

# the same line's length across voices of a language (2d's and this run's passing takes)
durs = collections.defaultdict(list)
for R in (R2, RN, RE, RC, RNC):
    for r in R.values():
        f = final(r)
        if r.get('ok') and f and f.get('dur'):
            durs[(r['code'], r['text'])].append(f['dur'])
# the adult voices' pass rate on each line of each language
adult = collections.defaultdict(lambda: [0, 0])
for R in (R2, RN, RC, RNC):
    for r in R.values():
        if r['voice'] in AGE or not r.get('done', True):
            continue
        k = ((r.get('code') or 'en')[:2], r.get('line')); adult[k][0] += 1; adult[k][1] += bool(r.get('ok'))
def line_rate(code, line):
    n, ok = adult.get(((code or 'en')[:2], line), (0, 0))
    return ok / n if n >= 3 else DEFAULT_LINE
bad = []; per_voice = collections.defaultdict(lambda: dict(n=0, ok=0, files=[], expect=0.0))
for name, R in (('res_nat', RN), ('res_ages_en', RE), ('res_calls_en', RC), ('res_natcore', RNC)):
    for jid, r in R.items():
        f = final(r); v = r['voice']; why = []
        if not r.get('ok') or not f:
            why.append('whisper/evalsay')
        else:
            if (f.get('peak') or 0) >= 0.999 or (f.get('clipped_samples') or 0) > 0: why.append('clipped')
            if (f.get('rms_db') or -99) < -40: why.append('near-silent')
            if abs((f.get('rms_db') or -99) - LOUD_REF) > LOUD_TOL: why.append('loudness %.1f dB' % (f.get('rms_db') or -99))
            m = S.median(durs[(r['code'], r['text'])]) if durs.get((r['code'], r['text'])) else None
            if m and f.get('dur') and len(durs[(r['code'], r['text'])]) >= 4 and not (0.5 <= f['dur'] / m <= 1.8): why.append('length %.2fx' % (f['dur'] / m))
        if v in AGE:
            per_voice[v]['n'] += 1; per_voice[v]['expect'] += line_rate(r.get('code'), r.get('line'))
        if why:
            bad.append(dict(id=jid, voice=v, line=r.get('line'), why=why))
        elif v in AGE:
            per_voice[v]['ok'] += 1
            p = take(name, r['final'])
            if p:
                per_voice[v]['files'].append(p)
bad_ids = {b['id'] for b in bad}
voices = {}
for n, a in AGE.items():
    s = DA.get(n) or {}
    if not s.get('bake'):
        voices[n] = dict(ok=False, why='no reference/bake passed the design checks (%s)' % ('gave up' if s.get('gave_up') else 'no bake' if s.get('no_bake') else 'not made'))
        continue
    if s.get('dropped'):
        voices[n] = dict(ok=False, why='too close to ' + s['dropped'])
        continue
    pv = per_voice.get(n, dict(n=0, ok=0, files=[], expect=0.0))
    rate = pv['ok'] / pv['n'] if pv['n'] else 0
    expect = pv['expect'] / pv['n'] if pv['n'] else DEFAULT_LINE
    why = []
    if pv['n'] == 0:
        why.append('no lines made')
    elif rate < FLOOR or rate < expect - SLACK:
        why.append('only %d of %d lines pass (%.0f%%; the adult voices manage %.0f%% of the same lines)' % (pv['ok'], pv['n'], 100 * rate, 100 * expect))
    hz = sd = None
    if pv['files']:
        xs = [decode(p)[0] for p in pv['files'][:40]]
        joined = np.concatenate([np.concatenate([x, np.zeros(2400, np.float32)]) for x in xs if len(x)])
        ft = goofy.feats(joined, 24000)
        if ft and ft['hz']:
            hz, sd = round(ft['hz']), round(ft['sd'], 2)
            lo, hi = a['limits']['bake_hz']
            if not (lo <= hz <= hi): why.append(f'lines at {hz} Hz, outside {lo}-{hi} Hz for {a["group"]} {a["age"]}')
            if sd > a['limits']['sd'] + 1.5: why.append(f'pitch swing {sd} over {a["limits"]["sd"] + 1.5}')
        else:
            why.append('no pitch found in its lines')
    voices[n] = dict(ok=not why, why='; '.join(why), lines=pv['n'], passed=pv['ok'], pass_rate=round(rate, 3), adult_rate=round(expect, 3), hz=hz, sd=sd,
                     window=a['limits']['bake_hz'], group=a['group'], age=a['age'], sex=a['sex'], lang=a['code'])
json.dump(dict(voices=voices, bad_clips=sorted(bad_ids), bad=bad), open(W + '/agecheck.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
why_n = collections.Counter(w for b in bad for w in b['why'])
print('clips left out:', len(bad_ids), dict(why_n))
for n, v in sorted(voices.items()):
    print(('  kept   ' if v['ok'] else '  DROPPED'), n, v.get('why', ''), {k: v.get(k) for k in ('passed', 'lines', 'hz', 'sd')})
print('AGECHECK DONE', sum(v['ok'] for v in voices.values()), 'of', len(voices), 'age voices kept')
