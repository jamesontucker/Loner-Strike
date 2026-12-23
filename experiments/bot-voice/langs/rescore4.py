# rescore4.py <res.json>...: v4lib.verdict as the rule is now (no language guess for Latvian and Ukrainian, the typed line
# as words too, nearly-right words have their end) on what Whisper already heard of each kept take (the closest take;
# rejudge4.py's hearing when there is one): no audio is heard again. The first verdict stays as "ok_was".
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v4lib import verdict
for f in sys.argv[1:]:
    d = json.load(open(f, encoding='utf-8')); n = 0
    for r in d.values():
        if r['ok']:
            continue
        t = r.get('rejudged') or min(r['tries'], key=lambda t: t['cer'])
        h = t['heard'].replace(' (told English)', '')
        ok, why, h2, c, e = verdict(t, t['lang_heard'], t['p_target'], h, r['expect'], r['whisper'], r.get('accept', []), False, r.get('typed'))
        if ok:
            r.setdefault('ok_was', False); r['ok'] = True; r['rescored'] = dict(heard=h2, cer=round(c, 2)); n += 1
    tmp = f + '.tmp'; json.dump(d, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, f)
    print(os.path.basename(f), n, 'now pass;', sum(r['ok'] for r in d.values()), 'of', len(d))
