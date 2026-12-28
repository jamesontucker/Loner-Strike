# rescore8.py <codes> <res.json>...: v8lib's verdict as the rule is now (no language guess for any of the 2g languages)
# on what the judge already heard of each kept take (the closest take; rejudge8.py's hearing when there is one): no audio
# is heard again, nothing needs the card. The first verdict stays as "ok_was".
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v8lib import verdict
codes = sys.argv[1].split(',')
for f in sys.argv[2:]:
    d = json.load(open(f, encoding='utf-8')); n = 0
    for r in d.values():
        if r['code'] not in codes or r.get('ok') or not r.get('done') or not r.get('tries'):
            continue
        t = r.get('rejudged') or min(r['tries'], key=lambda t: t['cer'])
        h = t['heard'].replace(' (told English)', '')
        ok, why, h2, c, e = verdict(t, t['lang_heard'], t['p_target'], h, r['expect'], r['whisper'], r.get('accept', []), False, r.get('typed'))
        if ok:
            r.setdefault('ok_was', False); r['ok'] = True; r['rescored'] = dict(heard=h2, cer=round(c, 2)); n += 1
    tmp = f + '.tmp'; json.dump(d, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, f)
    print(os.path.basename(f), n, 'now pass;', sum(r['ok'] for r in d.values() if r['code'] in codes), 'of', sum(1 for r in d.values() if r['code'] in codes))
