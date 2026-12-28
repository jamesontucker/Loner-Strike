# sttcer8.py <clips dir> <out dir> <models dir> <ls-voice.exe> [langs] [sizes]: voice to text in the eight 2.0.1 languages,
# measured the app's way: ls-voice --files (Whisper with the app's prompt for the language, then its cleanup), the models
# the app ships (base = ggml-base.bin, small = ggml-small-q5_1.bin), 4 threads, below normal. <clips dir>/refs.json:
# {code: {clip: words}} (fleurs8.py, or pack clips). Prints and writes cer.json: character error rate a language and
# size over all clips, of Whisper's words and of the line that goes to the bots, and the median time a clip.
import os, sys, json, subprocess, unicodedata, statistics
CL, OUT, MD, EXE = sys.argv[1:5]
LANGS = sys.argv[5].split(',') if len(sys.argv) > 5 and sys.argv[5] else ['ro', 'bg', 'cs', 'sr', 'hr', 'lt', 'kk', 'uz']
SIZES = sys.argv[6].split(',') if len(sys.argv) > 6 else ['base', 'small']
FILE = {'base': 'ggml-base.bin', 'small': 'ggml-small-q5_1.bin'}
SR = dict(zip('абвгдђежзијклљмнњопрстћуфхцчџш', ['a', 'b', 'v', 'g', 'd', 'đ', 'e', 'ž', 'z', 'i', 'j', 'k', 'l', 'lj', 'm', 'n', 'nj', 'o', 'p', 'r', 's', 't', 'ć', 'u', 'f', 'h', 'c', 'č', 'dž', 'š']))
UZ = dict(zip('абвгдеёжзийклмнопрстуфхцчшъьэюяўқғҳ', ['a', 'b', 'v', 'g', 'd', 'e', 'yo', 'j', 'z', 'i', 'y', 'k', 'l', 'm', 'n', 'o', 'p', 'r', 's', 't', 'u', 'f', 'x', 's', 'ch', 'sh', "'", '', 'e', 'yu', 'ya', "o'", 'q', "g'", 'h']))
def script(t, code):
    t = unicodedata.normalize('NFKC', t).lower()
    if code == 'sr':
        t = ''.join(SR.get(c, c) for c in t)
    if code == 'uz':
        t = ''.join(UZ.get(c, c) for c in t)
    return t
def norm(t, code):
    t = script(t, code)
    # (accents folded, except in Thai, whose vowel and tone marks are combining letters: they're the words)
    if code != 'th':
        t = ''.join(ch for ch in unicodedata.normalize('NFKD', t) if not unicodedata.combining(ch))
    return ''.join(c for c in t if c.isalnum())
def dist(a, b):
    d = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        p, d[0] = d[0], i
        for j, y in enumerate(b, 1):
            p, d[j] = d[j], min(d[j] + 1, d[j - 1] + 1, p + (x != y))
    return d[-1]
refs = json.load(open(CL + '/refs.json', encoding='utf-8'))
os.makedirs(OUT, exist_ok=True)
res = json.load(open(OUT + '/cer.json', encoding='utf-8')) if os.path.exists(OUT + '/cer.json') else {}
for code in LANGS:
    clips = sorted(refs.get(code, {}))
    if not clips:
        continue
    for size in SIZES:
        args = [EXE, '--files', '--model', f'{MD}/{FILE[size]}', '--language', code, '--threads', '4', '--names', 'Derek S.,Gill,Kale,Andre F.']
        p = subprocess.run(args + [f'{CL}/{code}/{c}.wav' for c in clips], capture_output=True, creationflags=0x4000)
        rows = [l.split('\t') for l in p.stdout.decode('utf-8', 'replace').splitlines() if l.count('\t') >= 3]
        open(f'{OUT}/{code}_{size}.tsv', 'w', encoding='utf-8').write('\n'.join('\t'.join(r) for r in rows) + '\n')
        e_heard = e_line = n = 0; ms = []; per = []; cyr = 0
        for r in rows:
            c = os.path.basename(r[0]).rsplit('.', 1)[0]; ref = norm(refs[code][c], code)
            heard = r[2]; line = '' if r[3] == '-' else r[3]
            cyr += any('\u0400' <= ch <= '\u04ff' for ch in heard)
            a, b = dist(ref, norm(heard, code)), dist(ref, norm(line, code))
            e_heard += a; e_line += b; n += len(ref); ms.append(int(r[1])); per.append(a / max(1, len(ref)))
        k = f'{code}_{size}'
        res[k] = dict(clips=len(rows), cer_heard=round(e_heard / max(1, n), 3), cer_line=round(e_line / max(1, n), 3),
                      clips_cer_le_20=sum(x <= 0.2 for x in per), median_ms=int(statistics.median(ms)) if ms else 0, cyrillic=cyr,
                      err=p.stderr.decode('utf-8', 'replace')[-300:] if p.returncode else '')
        print(k, res[k], flush=True)
        json.dump(res, open(OUT + '/cer.json', 'w', encoding='utf-8'), indent=1)
print('CER DONE')
