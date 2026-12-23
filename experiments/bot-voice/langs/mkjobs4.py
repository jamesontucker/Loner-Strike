# mkjobs4.py <out.json> <codes> [voices] [lines]: the clip jobs for pack 2f's casts (v4vox.py / v4vc.py lines): every
# (voice, line) of said4.json, the line said as spoken4.json has it. voices / lines: comma lists to keep (the samples).
import os, sys, json
W = os.environ.get('V4_W', 'S:/ls-agents/voices4')
C = json.load(open(W + '/cast4.json', encoding='utf-8')); SAID = json.load(open(W + '/said4.json', encoding='utf-8'))
SP = json.load(open(W + '/spoken4.json', encoding='utf-8'))
isnat = lambda i: '_' in i and i.split('_')[-1].isdigit() and not i.startswith('n_')
ACCEPT = {'gg': ['gg', 'g g', 'gege', 'ge ge', 'gie gie', 'гг', 'ге ге', 'GG'], 'okay': ['ok', 'okay', 'okey', 'okej', 'okei', 'ок', 'окей'],
          'lol': ['lol', 'лол'], 'laugh': ['haha', 'hahaha', 'ha ha ha', 'ха ха'], 'uk_01': ['ок', 'окей', 'ok'], 'uk_04': ['ок', 'окей', 'ok', 'к']}
out, codes = sys.argv[1], sys.argv[2].split(',')
keepv = set(sys.argv[3].split(',')) if len(sys.argv) > 3 and sys.argv[3] else None
keepl = set(sys.argv[4].split(',')) if len(sys.argv) > 4 and sys.argv[4] else None
jobs = []
for code in codes:
    L = C['langs'][code]
    # (the kid and very old voices after the adults: whatever is done by the deadline is the cast's core)
    # (castspec4.py's order: whoever is done by the deadline ships; V4_SKIP..V4_TOP: that slice of it)
    voices = sorted(L['voices'], key=lambda v: v['prio'])[int(os.environ.get('V4_SKIP', '0')):int(os.environ.get('V4_TOP', '99'))]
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
