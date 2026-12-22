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
RC = load(W + '/res_calls_en.json'); RNC = load(W + '/res_natcore.json')
DA = load(W + '/design_ages.json'); C = load(W + '/cast_ages.json'); AC = load(W + '/agecheck.json').get('voices', {})
AGE = {v['name']: dict(v, code=code) for code, L in C['langs'].items() for v in L['voices']}
grp = lambda v: AGE[v]['group'] if v in AGE else 'cast'

def final(r):
    t = [x for x in r.get('tries', []) if x.get('file') == r.get('final')]
    return t[0] if t else None

def rows(R, tag):
    out = []
    for r in R.values():
        f = final(r)
        g = grp(r['voice'])
        if g == 'cast' and tag in ('calls_en', 'natcore'):
            g = 'calls' if tag == 'calls_en' else 'core'
        out.append(dict(set=tag, lang=(r.get('code') or 'en')[:2], group=g, voice=r['voice'], line=r.get('line'),
                        text=r['text'], ok=bool(r.get('ok')), tries=len(r.get('tries', [])), dur=f and f.get('dur'), rms=f and f.get('rms_db'),
                        peak=f and f.get('peak'), clip=f and f.get('clipped_samples'), cer=f and f.get('cer'), heard=f and f.get('heard'),
                        file=r.get('final'), res=tag))
    return out

new = rows(RN, 'new') + rows(RE, 'new_en') + rows(RC, 'calls_en') + rows(RNC, 'natcore'); old = rows(R2, '2d')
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
# the listening set (the owner's review: do the kids and the very old sound their age?): every kept kid and very old
# voice, its preview (the calm bake line it was made from, ~6 s) and 3 of its made-ahead lines (passing takes, short
# and longer ones), as listen\<lang>\<kid|old>\<voice>_<sex><age>__*.ogg; plus 2 lines of the 2d casts a language
# for comparison (listen\<lang>\cast). LIST.tsv: file, voice, sex, age, kind, what it says, what Whisper heard.
L = W + '/listen'
if os.path.isdir(L):
    shutil.rmtree(L)
rnd = random.Random(20)
lst = ['file\tvoice\tsex\tage\tkind\tdescription / line\twhisper heard']
import soundfile as sf
def take_src(x):
    n = dict(new='res_nat', new_en='res_ages_en', calls_en='res_calls_en', natcore='res_natcore')[x['res']]
    for d in (n, n + '_p0', n + '_p1'):
        if os.path.exists(f"{W}/out/{d}/{x['file']}"):
            return f"{W}/out/{d}/{x['file']}"
    return f"{W}/out/{n}/{x['file']}"
for n, a in sorted(qc['ages'].items()):
    s = DA.get(n) or {}
    if not s.get('bake') or a['dropped'] or not (AC.get(n) or {}).get('ok'):
        continue
    d = f"{L}/{a['lang']}/{a['group']}"; os.makedirs(d, exist_ok=True); tag = f"{n}_{a['sex']}{a['age']}"
    au, sr = sf.read(s['bake']); sf.write(f'{d}/{tag}__0_preview.ogg', au[:int(sr * 6)], sr, format='OGG', subtype='VORBIS')
    lst.append(f"{a['lang']}/{a['group']}/{tag}__0_preview.ogg\t{n}\t{a['sex']}\t{a['age']}\t{a.get('kind')}\t{AGE[n]['en']}\t(bake line)")
    xs = sorted((x for x in new if x['voice'] == n and x['ok'] and os.path.exists(take_src(x))), key=lambda x: len(x['text']))
    pick = ([xs[0], xs[len(xs) // 2], xs[-1]] if len(xs) >= 3 else xs)
    for k, x in enumerate(pick, 1):
        dst = f"{d}/{tag}__{k}_{x['line']}.ogg"; shutil.copy(take_src(x), dst)
        lst.append(f"{a['lang']}/{a['group']}/{os.path.basename(dst)}\t{n}\t{a['sex']}\t{a['age']}\t{a.get('kind')}\t{x['text']}\t{x['heard']}")
for lang in sorted({x['lang'] for x in new}):
    xs = [x for x in new if x['lang'] == lang and x['group'] == 'cast' and x['ok'] and os.path.exists(take_src(x))]
    for x in rnd.sample(xs, min(2, len(xs))):
        d = f'{L}/{lang}/cast'; os.makedirs(d, exist_ok=True); dst = f"{d}/{x['voice']}__{x['line']}.ogg"; shutil.copy(take_src(x), dst)
        lst.append(f"{lang}/cast/{os.path.basename(dst)}\t{x['voice']}\t\t\tadult (pack 2d cast)\t{x['text']}\t{x['heard']}")
os.makedirs(L, exist_ok=True)
open(L + '/LIST.tsv', 'w', encoding='utf-8').write('\n'.join(lst) + '\n')
print('QC DONE', len(lst) - 1, 'files in the listening set')
