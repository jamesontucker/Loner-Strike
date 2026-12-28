# mkjobs8.py <out.json> <codes> [voices] [lines]: mkjobs4.py for pack 2g's casts (v8vc.py / v8uz.py lines): every
# (voice, line) of said8.json, the line said as spoken8.json has it. voices / lines: comma lists to keep (the samples).
import os, sys, json
W = os.environ.get('V8_W', 'F:/ls-dev/voices8')
C = json.load(open(W + '/cast8.json', encoding='utf-8')); SAID = json.load(open(W + '/said8.json', encoding='utf-8'))
SP = json.load(open(W + '/spoken8.json', encoding='utf-8'))
isnat = lambda i: '_' in i and i.split('_')[-1].isdigit() and not i.startswith('n_')
ACCEPT = {'gg': ['gg', 'g g', 'gege', 'ge ge', 'gie gie', 'гг', 'ге ге', 'GG', 'gé gé', 'gė gė', 'гэ гэ', 'гэгэ', 'джи джи', 'gi gi', 'ghe ghe', 'ge-ge'], 'okay': ['ok', 'okay', 'okey', 'okej', 'okei', 'ок', 'окей'],
          'lol': ['lol', 'лол'], 'laugh': ['haha', 'hahaha', 'ha ha ha', 'ха ха'], 'uk_01': ['ок', 'окей', 'ok'], 'uk_04': ['ок', 'окей', 'ok', 'к'],
          'bg_02': ['ок', 'окей', 'ok', 'okay'], 'bg_11': ['ок', 'окей', 'ok', 'okay'], 'kk_01': ['ок', 'окей', 'ok', 'okay'], 'kk_13': ['ок', 'окей', 'ok', 'okay'],
          'cs_04': ['oki', 'oky', 'okej', 'ok'],
          # (the English game phrase written as English: the right words, heard)
          'niceone': ['nice shot', 'nice one'], 'nt': ['nice try'], 'wp': ['well played'], 'fullbuy': ['full buy'],
          'glhf': ['good luck have fun', 'gl hf', 'glhf'], 'kk_16': ['гг', 'гэ гэ', 'gg'], 'kk_02': ['лол', 'lol']}
out, codes = sys.argv[1], sys.argv[2].split(',')
# (voices: "top=N" for the first N with a reference, instead of names)
TOP = int(sys.argv[3][4:]) if len(sys.argv) > 3 and sys.argv[3].startswith('top=') else int(os.environ.get('V4_TOP', '99'))
keepv = set(sys.argv[3].split(',')) if len(sys.argv) > 3 and sys.argv[3] and not sys.argv[3].startswith('top=') else None
keepl = set(sys.argv[4].split(',')) if len(sys.argv) > 4 and sys.argv[4] else None
jobs = []
for code in codes:
    L = C['langs'][code]
    # (the kid and very old voices after the adults: whatever is done by the deadline is the cast's core)
    # (castspec4.py's order: whoever is done by the deadline ships; V4_SKIP..V4_TOP: that slice of it)
    # (pack 2g: the first V4_TOP voices that have a designed reference, so a voice whose design failed leaves room for the
    # next one; codes "uz" only in its own job file, v8uz.py's)
    voices = sorted(L['voices'], key=lambda v: v['prio'])
    if os.path.exists(W + '/design8.json'):
        D = json.load(open(W + '/design8.json', encoding='utf-8'))
        voices = [v for v in voices if (D.get(v['name']) or {}).get('ref')]
    voices = voices[int(os.environ.get('V4_SKIP', '0')):TOP]
    for v in voices:
        if keepv and v['name'] not in keepv:
            continue
        for lid in SAID[code]:
            if keepl and lid not in keepl:
                continue
            t = SP[code][lid]
            jobs.append(dict(id=f"{v['name']}__{lid}", code=code, whisper=L['whisper'], voice=v['name'], line=lid, text=t, expect=t,
                             typed=SAID[code][lid], accept=ACCEPT.get(lid, []), english_ok=not isnat(lid)))
json.dump(dict(jobs=jobs), open(out, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print(len(jobs), 'jobs ->', out)
