# distinct.py: each native voice must be a voice of its own (HANDOVER-voices "Distinctness": Qwen's raw fingerprint
# cosine is squeezed, so it's measured centered on the whole cast's mean fingerprint, pack 2c's voices and the
# casts together; a voice is kept only if its centered similarity to every kept voice of its sex is <= 0.75).
# The listening test's 15 go first, then the rest by language and age; a dropped voice is marked in design.json
# ("dropped": the voice it's too close to) and stays out of the pack.
import os, json, numpy as np
W = 'S:/ls-agents/voicelangs2'
PACK = 'C:/Users/Jameson/AppData/Local/gg.lonerstrike.app/data/bot-voices/pack-2c/gm_botvoice'
LIMIT = 0.75
D = json.load(open(W + '/design.json', encoding='utf-8')); C = json.load(open(W + '/cast.json', encoding='utf-8'))
def spk(p):
    return np.fromfile(p, dtype='<f4') if os.path.exists(p) else None
pack = {}
for l in open(PACK + '/voices.ini', encoding='utf-8'):
    f = l.split()
    if len(f) >= 5 and not l.startswith(';'):
        v = spk(f'{PACK}/{f[0]}/voice.spk')
        if v is not None:
            pack[f[0]] = (f[1], v)
native = {}
for code, L in C['langs'].items():
    for n in L['kept']:
        native[n] = (n.split('_')[1][0], spk(f'{W}/voices/{n}/voice.spk'), 0)
    for v in L['voices']:
        x = spk(f"{W}/voices/{v['name']}/voice.spk")
        if x is not None:
            native[v['name']] = (v['sex'], x, 1)
allv = np.stack([v for _, v in pack.values()] + [v for _, v, _ in native.values()])
mean = allv.mean(0)
def c(v):
    v = v - mean; return v / (np.linalg.norm(v) + 1e-9)
kept = {}; dropped = {}
order = sorted(native, key=lambda n: (native[n][2], n))
for n in order:
    sex, v, _ = native[n]; cv = c(v)
    close = max(((float(cv @ c(kv)), k) for k, (ks, kv) in kept.items() if ks == sex), default=(-1, None))
    if close[0] > LIMIT:
        dropped[n] = close
    else:
        kept[n] = (sex, v)
# (and how close each kept one is to pack 2c's nearest voice: reported, not a rule: other languages)
near2c = {n: max(float(c(v) @ c(pv)) for ps, pv in pack.values() if ps == s) for n, (s, v) in kept.items()}
for n, (sim, k) in dropped.items():
    D.setdefault(n, {})['dropped'] = f'{k} ({sim:.2f})'
for n in kept:
    if n in D:
        D[n].pop('dropped', None)
json.dump(D, open(W + '/design.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
by = {}
for n in kept:
    by.setdefault(n.split('_')[0], []).append(n)
print('kept', len(kept), 'dropped', len(dropped), {n: f'{k} {s:.2f}' for n, (s, k) in dropped.items()})
print({k: (len(v), sum(1 for n in v if kept[n][0] == 'm'), sum(1 for n in v if kept[n][0] == 'f')) for k, v in sorted(by.items())})
print('nearest pack 2c voice (centered): median %.2f max %.2f' % (float(np.median(list(near2c.values()))), max(near2c.values())))
