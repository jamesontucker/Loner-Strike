# ages_voices.py: after design.py's 2.0 age run (CAST=cast_ages.json STATE=design_ages.json), on the processor:
#   1. distinct: each kid / very old voice must be a voice of its own. Centered cosine (distinct.py's way) within its
#      language and sex, against pack 2d's voices of that language (the native cast; for English the pack's English
#      voices) and the age voices kept before it; > 0.75 to any of them -> "dropped" in design_ages.json.
#   2. voices-after: pack 2d's voices-after (its run's folder: the native casts + the check voices) copied, then the
#      kept age voices' rows "name sex age Language id" (+ " native" outside English) and their voice.spk / voice.txt.
# Prints per language and group what was made, kept and dropped.
import os, sys, json, shutil, collections
import numpy as np
W = os.environ.get('VR_W', 'S:/ls-agents/voiceremake'); OLD = 'S:/ls-agents/voicelangs2'
PACK = W + '/pack2d/gm_botvoice'   # (voices.ini + every */voice.spk of pack 2d)
LIMIT = 0.75
C = json.load(open(W + '/cast_ages.json', encoding='utf-8')); D = json.load(open(W + '/design_ages.json', encoding='utf-8'))
spk = lambda p: np.fromfile(p, dtype='<f4') if os.path.exists(p) else None
LANG = {'English': 'en', 'German': 'de', 'Spanish': 'es', 'French': 'fr', 'Italian': 'it', 'Japanese': 'ja', 'Korean': 'ko', 'Portuguese': 'pt', 'Russian': 'ru', 'Chinese': 'zh'}
# pack 2d's voices by language code (natives by their cast; the rest by the language they speak: English for most)
pool = collections.defaultdict(dict)
for l in open(PACK + '/voices.ini', encoding='utf-8'):
    f = l.split()
    if len(f) < 5 or l.startswith(';'):
        continue
    code = f[0].split('_')[0] if f[-1] == 'native' else LANG.get(f[3])
    if code is None or (f[-1] != 'native' and code != 'en'):
        continue   # (2c's regional voices that speak another language: not in the English pool, not a native cast)
    x = spk(f'{PACK}/{f[0]}/voice.spk')
    if x is not None:
        pool[code][f[0]] = (f[1], x)
age = {}
for code, L in C['langs'].items():
    for v in L['voices']:
        x = spk(f"{W}/voices/{v['name']}/voice.spk")
        if x is not None and not (D.get(v['name']) or {}).get('gave_up') and not (D.get(v['name']) or {}).get('no_bake'):
            age[v['name']] = dict(v, code=code, model=L['model'], x=x)
kept_age = []; report = collections.defaultdict(lambda: collections.Counter())
for code in C['langs']:
    mine = sorted((n for n in age if age[n]['code'] == code), key=lambda n: age[n]['id'])
    allx = [x for _, x in pool[code].values()] + [age[n]['x'] for n in mine]
    mean = np.stack(allx).mean(0)
    cen = lambda x: (x - mean) / (np.linalg.norm(x - mean) + 1e-9)
    kept = {n: (s, cen(x)) for n, (s, x) in pool[code].items()}
    for n in mine:
        v = age[n]; cv = cen(v['x'])
        close = max(((float(cv @ kx), k) for k, (ks, kx) in kept.items() if ks == v['sex']), default=(-1, None))
        D.setdefault(n, {})
        if close[0] > LIMIT:
            D[n]['dropped'] = f'{close[1]} ({close[0]:.2f})'; report[code][v['group'] + '_dropped'] += 1
            print('dropped', n, 'too close to', close[1], '%.2f' % close[0])
        else:
            D[n].pop('dropped', None); kept[n] = (v['sex'], cv); kept_age.append(n); report[code][v['group']] += 1
            print('kept', n, 'nearest', close[1], '%.2f' % close[0])
json.dump(D, open(W + '/design_ages.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
# voices-after: 2d's run folder + the kept age voices
VA = W + '/voices-after'
if os.path.isdir(VA):
    shutil.rmtree(VA)
shutil.copytree(OLD + '/voices-after', VA)
rows = []
for n in kept_age:
    v = age[n]
    os.makedirs(f'{VA}/{n}', exist_ok=True)
    for fn in ('voice.spk', 'voice.txt'):
        shutil.copy(f'{W}/voices/{n}/{fn}', f'{VA}/{n}/{fn}')
    rows.append(f"{n} {v['sex']} {v['age']} {v['model']} {v['id']}" + ('' if v['code'] == 'en' else ' native'))
with open(VA + '/voices.ini', 'a', encoding='utf-8') as f:
    f.write('; 2.0 age groups: kids 12-15 and very old 75-90 (castspec_ages.py)\n' + '\n'.join(rows) + '\n')
# voices-all: every voice that isn't a native cast's (pack 2d's English / regional voices and the kept English age
# voices), for callset.py's jobs (ls-tts --voices)
VALL = W + '/voices-all'
if os.path.isdir(VALL):
    shutil.rmtree(VALL)
os.makedirs(VALL)
arows = []
for l in open(PACK + '/voices.ini', encoding='utf-8'):
    f = l.split()
    if len(f) >= 5 and not l.startswith(';') and f[-1] != 'native' and os.path.exists(f'{PACK}/{f[0]}/voice.spk'):
        os.makedirs(f'{VALL}/{f[0]}')
        for fn in ('voice.spk', 'voice.txt'):
            if os.path.exists(f'{PACK}/{f[0]}/{fn}'):
                shutil.copy(f'{PACK}/{f[0]}/{fn}', f'{VALL}/{f[0]}/{fn}')
        arows.append(l.strip())
for r in rows:
    if not r.endswith(' native'):
        n = r.split()[0]; shutil.copytree(f'{VA}/{n}', f'{VALL}/{n}'); arows.append(r)
open(VALL + '/voices.ini', 'w', encoding='utf-8').write('; voices-all: the non-native voices (callset.py)\n' + '\n'.join(arows) + '\n')
print(len(arows), 'voices in voices-all')
made = collections.Counter(age[n]['code'] for n in age)
print('AGES VOICES DONE', len(kept_age), 'kept of', len(age), 'baked of', sum(len(L['voices']) for L in C['langs'].values()))
for code in C['langs']:
    print(' ', code, 'baked', made[code], dict(report[code]))
