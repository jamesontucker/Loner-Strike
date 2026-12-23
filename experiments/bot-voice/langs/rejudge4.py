# rejudge4.py <codes> <res.json>...: v4lib.check again on each kept take (wav/<voice>/<line>.wav) of these languages, as the
# rule is now (Latvian: Whisper large-v3-turbo; lv/uk: no language guess). "ok" is the new verdict, the old one "ok_was".
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import v4lib
from v4lib import *
import soundfile as sf
if os.environ.get('V4_DEVICE') == 'cpu':
    v4lib.WHISPER_DEV = 'cpu'
low()
codes = sys.argv[1].split(',')
for f in sys.argv[2:]:
    d = json.load(open(f, encoding='utf-8')); n = 0; m = 0
    for r in d.values():
        if r['code'] not in codes:
            continue
        p = f"{W}/wav/{r['voice']}/{r['line']}.wav"
        if not os.path.exists(p):
            continue
        a, sr = sf.read(p, dtype='float32')
        ok, info = check(a, sr, r['expect'], r['whisper'], r.get('accept', []), r.get('english_ok', False), r.get('typed'))
        r.setdefault('ok_was', r['ok']); r['ok'] = ok; r['rejudged'] = info; n += 1; m += ok
    tmp = f + '.tmp'; json.dump(d, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, f)
    print(os.path.basename(f), n, 'rejudged,', m, 'pass')
