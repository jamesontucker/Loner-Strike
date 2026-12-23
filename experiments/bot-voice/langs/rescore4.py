# rescore4.py <res.json>...: v4lib.check's rule as it is now, on takes already made (Latvian and Ukrainian: no language
# guess, see v4lib NO_LID): a line whose kept take (the closest one) now passes is "ok". The old verdict stays as "ok_was".
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v4lib import NO_LID
for f in sys.argv[1:]:
    d = json.load(open(f, encoding='utf-8')); n = 0
    for r in d.values():
        if r['ok'] or r['whisper'] not in NO_LID:
            continue
        t = min(r['tries'], key=lambda t: t['cer'])
        why = [w for w in t['why'].split('; ') if w and not w.startswith('heard as')]
        if not why:
            r['ok_was'] = False; r['ok'] = True; n += 1
    tmp = f + '.tmp'; json.dump(d, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, f)
    print(os.path.basename(f), n, 'now pass;', sum(r['ok'] for r in d.values()), 'of', len(d))
