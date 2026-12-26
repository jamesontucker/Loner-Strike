# rejudge8.py <codes> <res.json>...: v8lib.check again on each kept take (wav/<voice>/<line>.wav) of these languages with
# the judge as it is now (Uzbek: BuzzASR/uzbek, v8lib JUDGE). "ok" is the new verdict, the old one "ok_was". Runs on the
# card when V4_DEVICE isn't cpu (it holds no lock: run it as a chain step).
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import v8lib, v4lib
from v8lib import *
import soundfile as sf
if os.environ.get('V4_DEVICE') == 'cpu':
    v4lib.WHISPER_DEV = 'cpu'
low()
codes = sys.argv[1].split(',')
if os.environ.get('V4_DEVICE') != 'cpu' and not wait_clear(int(os.environ.get('V4_WAIT_MIN', '5'))):
    sys.exit(75)
try:
    for f in sys.argv[2:]:
        d = json.load(open(f, encoding='utf-8')); n = m = 0
        for r in d.values():
            if r['code'] not in codes or not r.get('done'):
                continue
            p = f"{W}/wav/{r['voice']}/{r['line']}.wav"
            if not os.path.exists(p):
                continue
            a, sr = sf.read(p, dtype='float32')
            ok, info = check(a, sr, r['expect'], r['whisper'], r.get('accept', []), r.get('english_ok', False), r.get('typed'))
            r.setdefault('ok_was', r['ok']); r['ok'] = ok; r['rejudged'] = info; n += 1; m += ok
            if n % 100 == 0:
                log(n, 'rejudged,', m, 'pass')
        tmp = f + '.tmp'; json.dump(d, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, f)
        log(os.path.basename(f), n, 'rejudged,', m, 'pass')
finally:
    drop_lock()
