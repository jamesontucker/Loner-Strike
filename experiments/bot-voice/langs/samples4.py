# samples4.py: the voices4 samples' table (4 voices x 6 lines a language): each clip as Ogg in F:/ls-voices4/samples/<lang>/,
# Whisper's round trip (v4vox.py / v4vc.py's check: Whisper small, the app's Small model, told the language), the word
# error rate against the line as said, and whether the order's key words came through. Writes F:/ls-voices4/samples/table.md.
import os, sys, json, re, subprocess
W = 'S:/ls-agents/voices4'; OUT = 'F:/ls-voices4/samples'; FF = 'C:/ffmpeg/bin/ffmpeg.exe'
sys.path.insert(0, W)
from v4lib import norm
KEY = {'pl': {'rushb': [['rasz', 'rush', 'rash', 'rus'], ['b', 'be', 'bee']], 'pl_57': [['wycof']], 'pl_59': [['za'], ['mna', 'mnom']], 'pl_52': [['osłan', 'oslan']], 'pl_51': [['pak']], 'pl_55': [['drop']]},
       'tr': {'tr_56': [['geri'], ['cekil']], 'tr_58': [['takip']], 'tr_52': [['kolla']], 'tr_51': [['bomba'], ['kurul']], 'tr_64': [['b', 'be', 'bede'], ['bir', '1']], 'tr_65': [['bir', '1'], ['kald']]},
       'lv': {'lv_75': [['b', 'be'], ['ras', 'rash', 'rus']], 'lv_57': [['atkap']], 'lv_59': [['sekoj'], ['man']], 'lv_52': [['nosedz', 'nosegz']], 'lv_51': [['bumb'], ['nolik']], 'lv_55': [['drop']]},
       'uk': {'uk_76': [['раш'], ['б', 'бе']], 'uk_57': [['відход', 'видход']], 'uk_59': [['за'], ['мною']], 'uk_52': [['прикри']], 'uk_51': [['бомб'], ['сто']], 'uk_55': [['дроп']]}}
def words(t, c):
    return [norm(w, c) for w in re.split(r"[\s\-,.!?']+", t) if norm(w, c)]
def wer(r, h, c):
    a, b = words(r, c), words(h, c)
    d = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        p, d[0] = d[0], i
        for j, y in enumerate(b, 1):
            p, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, p + (x != y))
    return d[-1] / max(1, len(a))
def keys_ok(code, lid, heard):
    hw = words(heard.replace(' (told English)', ''), code); joined = ''.join(hw)
    return all(any(any(w.startswith(norm(k, code)) for w in hw) or (len(k) > 3 and norm(k, code) in joined) for k in alts) for alts in KEY[code][lid])
res = {}
for f in ('res_s_vox.json', 'res_s_vc.json'):
    if os.path.exists(f'{W}/{f}'):
        res.update(json.load(open(f'{W}/{f}', encoding='utf-8')))
rows = []; per = {}
for jid, r in sorted(res.items()):
    code = r['code']; src = f"{W}/wav/{r['voice']}/{r['line']}.wav"
    if not os.path.exists(src):
        continue
    d = f'{OUT}/{code}'; os.makedirs(d, exist_ok=True); dst = f"{d}/{r['voice']}__{r['line']}.ogg"
    subprocess.run([FF, '-v', 'error', '-y', '-i', src, '-c:a', 'libopus', '-b:a', '32k', dst], creationflags=0x08000000)
    # (the kept take's latest verdict: rejudge4.py's when there is one, Latvian by Whisper large-v3-turbo)
    best = r.get('rejudged') or next((t for t in r['tries'] if t['ok']), min(r['tries'], key=lambda t: t['cer']))
    w = wer(r['expect'], best['heard'].replace(' (told English)', ''), r['whisper']); k = keys_ok(code, r['line'], best['heard'])
    rows.append((code, r['voice'], r['line'], r['expect'], best['heard'], round(w, 2), k, r['ok'], len(r['tries'])))
    p = per.setdefault(code, dict(n=0, ok=0, keys=0, wer=0.0)); p['n'] += 1; p['ok'] += r['ok']; p['keys'] += k; p['wer'] += w
md = ['| lang | clips | heard right (cer<=0.5 + last word) | order key words | mean WER |', '|---|---|---|---|---|']
for c, p in sorted(per.items()):
    md.append(f"| {c} | {p['n']} | {p['ok']}/{p['n']} | {p['keys']}/{p['n']} | {p['wer'] / p['n'] * 100:.0f}% |")
md += ['', '| lang | voice | line | said | Whisper heard | WER | keys | ok | takes |', '|---|---|---|---|---|---|---|---|---|']
md += [f'| {a} | {b} | {c} | {d} | {e} | {f:.2f} | {"yes" if g else "no"} | {"yes" if h else "no"} | {i} |' for a, b, c, d, e, f, g, h, i in rows]
os.makedirs(OUT, exist_ok=True)
open(f'{OUT}/table.md', 'w', encoding='utf-8').write('\n'.join(md) + '\n')
print('\n'.join(md[:2 + len(per)]))
