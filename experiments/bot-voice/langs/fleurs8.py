# fleurs8.py <out dir> [langs]: the eval clips for voice to text in the eight 2.0.1 languages: FLEURS (google/fleurs,
# CC-BY-4.0, eval only) dev split, the N shortest recordings a language (short lines are what players say), streamed
# from the tar without keeping it. Out: <out>/<code>/<id>.wav and <out>/refs.json ({code: {id: transcription}}).
import os, sys, csv, json, tarfile, urllib.request, io
OUT = sys.argv[1]; N = int(os.environ.get('V8_N', '40'))
CODES = {'ro': 'ro_ro', 'bg': 'bg_bg', 'cs': 'cs_cz', 'sr': 'sr_rs', 'hr': 'hr_hr', 'lt': 'lt_lt', 'kk': 'kk_kz', 'uz': 'uz_uz',
         # (shipped languages, to compare: Polish and Ukrainian, where Base is poor, German, where it's fine; Latvian, poor with both)
         'pl': 'pl_pl', 'uk': 'uk_ua', 'de': 'de_de', 'lv': 'lv_lv',
         # (2.0.1, later: Hungarian and Thai)
         'hu': 'hu_hu', 'th': 'th_th'}
DEFAULT = ['ro', 'bg', 'cs', 'sr', 'hr', 'lt', 'kk', 'uz']
want = sys.argv[2].split(',') if len(sys.argv) > 2 else DEFAULT
BASE = 'https://huggingface.co/datasets/google/fleurs/resolve/main/data/'
refs = json.load(open(OUT + '/refs.json', encoding='utf-8')) if os.path.exists(OUT + '/refs.json') else {}
csv.field_size_limit(10 ** 7)
for code in want:
    f = CODES[code]; os.makedirs(f'{OUT}/{code}', exist_ok=True)
    if len(refs.get(code, {})) >= N:
        continue
    tsv = urllib.request.urlopen(BASE + f + '/dev.tsv', timeout=120).read().decode('utf-8')
    rows = [r for r in csv.reader(io.StringIO(tsv), delimiter='\t', quoting=csv.QUOTE_NONE) if len(r) >= 6]
    # (id, file, raw text, normalized text, phonemes, samples, gender); one recording a sentence: the shortest
    best = {}
    for r in rows:
        n = int(r[5]); words = len(r[2].split())
        if r[0] not in best or n < best[r[0]][0]:
            best[r[0]] = (n, r[1], r[2], words)
    pick = sorted(best.values())[:N]
    files = {p[1]: p[2] for p in pick}
    with urllib.request.urlopen(BASE + f + '/audio/dev.tar.gz', timeout=600) as resp:
        with tarfile.open(fileobj=resp, mode='r|gz') as t:
            got = 0
            for m in t:
                name = os.path.basename(m.name)
                if name in files and m.isfile():
                    data = t.extractfile(m).read()
                    stem = name.rsplit('.', 1)[0]
                    open(f'{OUT}/{code}/{stem}.wav', 'wb').write(data)
                    refs.setdefault(code, {})[stem] = files[name]; got += 1
                    if got >= len(files):
                        break
    json.dump(refs, open(OUT + '/refs.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    secs = [p[0] / 16000 for p in pick]
    print(code, got, 'clips, %.1f-%.1f s' % (min(secs), max(secs)), flush=True)
print('FLEURS DONE')
