# qc_remake.py: the remake's quality check, per language x group (the 2d casts, kids, very old), from evalsay.py's
# results (every take was heard back by Whisper told the language: words, last word, language heard; and measured:
# length, loudness, peak, clipped samples), set against pack 2d's own made-ahead lines (its res_pack.json, same
# checks). Plus the age voices' references and bakes (pitch, swing: design_ages.json) and a speech-rate outlier
# check (a take far slower or faster than its line's peers reads as a glitch: stretched words, a stall, a cut).
# Writes qc.json and a listening set listen\<lang>\<group>\ (3 clips a voice group a language, plus each age voice's
# preview) with listen\LIST.txt (line, what Whisper heard).
import os, sys, json, glob, random, shutil, statistics as S, collections, itertools
W = os.environ.get('VR_W', 'S:/ls-agents/voiceremake'); OLD = 'S:/ls-agents/voicelangs2'
load = lambda p: json.load(open(p, encoding='utf-8')) if os.path.exists(p) else {}
RN = load(W + '/res_nat.json'); RE = load(W + '/res_ages_en.json'); R2 = load(OLD + '/res_pack.json')
DA = load(W + '/design_ages.json'); C = load(W + '/cast_ages.json')
AGE = {v['name']: dict(v, code=code) for code, L in C['langs'].items() for v in L['voices']}
grp = lambda v: AGE[v]['group'] if v in AGE else 'cast'

def final(r):
    t = [x for x in r.get('tries', []) if x.get('file') == r.get('final')]
    return t[0] if t else None

def rows(R, tag):
    out = []
    for r in R.values():
        f = final(r)
        out.append(dict(set=tag, lang=r['voice'].split('_')[0] if '_' in r['voice'] else 'en', group=grp(r['voice']), voice=r['voice'], line=r.get('line'),
                        text=r['text'], ok=bool(r.get('ok')), tries=len(r.get('tries', [])), dur=f and f.get('dur'), rms=f and f.get('rms_db'),
                        peak=f and f.get('peak'), clip=f and f.get('clipped_samples'), cer=f and f.get('cer'), heard=f and f.get('heard'),
                        file=r.get('final'), res=tag))
    return out

new = rows(RN, 'new') + rows(RE, 'new_en'); old = rows(R2, '2d')
# speech rate: seconds per character of the line, against the median of the same line in the same language
by_line = collections.defaultdict(list)
for x in old + new:
    if x['ok'] and x['dur']:
        by_line[(x['lang'], x['text'])].append(x['dur'])
for x in new:
    m = S.median(by_line[(x['lang'], x['text'])]) if by_line.get((x['lang'], x['text'])) else None
    x['rate_x'] = round(x['dur'] / m, 2) if (m and x['dur']) else None

def summary(xs):
    ok = [x for x in xs if x['ok']]
    q = lambda k: [x[k] for x in ok if x[k] is not None]
    return dict(n=len(xs), passed=len(ok), pass_pct=round(100 * len(ok) / max(1, len(xs)), 1),
                dur_med=round(S.median(q('dur')), 2) if q('dur') else None, rms_med=round(S.median(q('rms')), 1) if q('rms') else None,
                rms_lo=round(min(q('rms')), 1) if q('rms') else None, peak_max=round(max(q('peak')), 3) if q('peak') else None,
                clipped=sum(1 for c in q('clip') if c and c > 0), silent=sum(1 for x in ok if x['dur'] < 0.3 or (x['rms'] or -99) < -45),
                cer_med=round(S.median(q('cer')), 2) if q('cer') else None,
                rate_odd=sum(1 for x in ok if x.get('rate_x') and (x['rate_x'] > 1.8 or x['rate_x'] < 0.5)))
qc = {'by': {}, 'old2d': {}, 'ages': {}, 'odd': []}
gb = collections.defaultdict(list); go = collections.defaultdict(list)
for x in new:
    gb[f"{x['lang']}/{x['group']}"].append(x)
for x in old:
    go[x['lang']].append(x)
for k in sorted(gb):
    qc['by'][k] = summary(gb[k])
for k in sorted(go):
    qc['old2d'][k] = summary(go[k])
# the age voices themselves
for n, v in AGE.items():
    s = DA.get(n) or {}
    best = [t for t in s.get('tries', []) if t.get('ok')]
    pick = min(best, key=lambda t: t.get('calm', 9)) if best else None
    qc['ages'][n] = dict(lang=v['code'], group=v['group'], sex=v['sex'], age=v['age'], kind=v.get('kind'), window=v['limits']['hz'],
                         ref=bool(s.get('ref')), bake=bool(s.get('bake')), bake_hz=s.get('bake_hz'), dropped=s.get('dropped'),
                         gave_up=s.get('gave_up'), no_bake=s.get('no_bake'), ref_hz=pick and pick.get('hz'), ref_sd=pick and pick.get('sd'),
                         ref_slew=pick and pick.get('slew'), rounds=len(s.get('rounds', [])))
qc['odd'] = [x for x in new if x['ok'] and x.get('rate_x') and (x['rate_x'] > 1.8 or x['rate_x'] < 0.5)][:200]
json.dump(qc, open(W + '/qc.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('== new takes by language/group (n, passed %, median length s, median loudness dB, clipped, silent, odd rate)')
for k, s in qc['by'].items():
    print(f"  {k:10s} n {s['n']:5d} pass {s['pass_pct']:5.1f}% dur {s['dur_med']} rms {s['rms_med']} (lowest {s['rms_lo']}) peak {s['peak_max']} clipped {s['clipped']} silent {s['silent']} cer {s['cer_med']} odd-rate {s['rate_odd']}")
print('== pack 2d natives (same checks)')
for k, s in qc['old2d'].items():
    print(f"  {k:10s} n {s['n']:5d} pass {s['pass_pct']:5.1f}% dur {s['dur_med']} rms {s['rms_med']} peak {s['peak_max']} clipped {s['clipped']} silent {s['silent']}")
print('== age voices: made / kept per language and group')
agg = collections.defaultdict(collections.Counter)
for n, a in qc['ages'].items():
    k = f"{a['lang']}/{a['group']}/{a['sex']}"; agg[k]['asked'] += 1
    agg[k]['baked'] += a['bake']; agg[k]['kept'] += bool(a['bake'] and not a['dropped'])
for k in sorted(agg):
    print(' ', k, dict(agg[k]))
# the listening set
L = W + '/listen'
if os.path.isdir(L):
    shutil.rmtree(L)
rnd = random.Random(20)
lst = []
for k in qc['by']:
    lang, g = k.split('/')
    xs = [x for x in new if x['lang'] == lang and x['group'] == g and x['ok']]
    for x in rnd.sample(xs, min(3 if g == 'cast' else 6, len(xs))):
        d = f'{L}/{lang}/{g}'; os.makedirs(d, exist_ok=True)
        src = f"{W}/out/{'res_nat' if x['res'] == 'new' else 'res_ages_en'}/{x['file']}"
        if os.path.exists(src):
            dst = f"{d}/{x['voice']}__{x['line']}.ogg"; shutil.copy(src, dst)
            age = AGE.get(x['voice'], {}).get('age', '')
            lst.append(f"{lang}/{g}/{os.path.basename(dst)}\tage {age}\tline: {x['text']}\theard: {x['heard']}")
for n, a in qc['ages'].items():
    s = DA.get(n) or {}
    if s.get('bake') and not a['dropped']:
        d = f"{L}/{a['lang']}/{a['group']}/preview"; os.makedirs(d, exist_ok=True); shutil.copy(s['bake'], f'{d}/{n}_age{a["age"]}.wav')
        lst.append(f"{a['lang']}/{a['group']}/preview/{n}_age{a['age']}.wav\tage {a['age']} {a['sex']} {a.get('kind')}\tbake (calm line), ref pitch {a['ref_hz']} Hz")
if lst:
    os.makedirs(L, exist_ok=True)
    open(L + '/LIST.txt', 'w', encoding='utf-8').write('\n'.join(lst) + '\n')
print('QC DONE', len(lst), 'files in the listening set')
