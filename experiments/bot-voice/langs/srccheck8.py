# srccheck8.py [codes]: before the card: every line of said8.json as spoken8.json writes it, said by its source voice alone
# (v8vc.py's Piper or NeonGecko voice, no voice conversion: the conversion can't mend words the source got wrong), heard by
# Whisper on the processor (v8lib's check). Lists the lines the source can't say right, to respell them in spoken8.json.
# Out: srccheck8.json.
import os, sys, json
os.environ.setdefault('V4_DEVICE', 'cpu'); os.environ.setdefault('V4_THREADS', '6')
sys.argv = [sys.argv[0], 'none'] + sys.argv[1:]
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import runpy
g = runpy.run_path(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'v8vc.py'), run_name='v8vc')
W = g['W']; SAID = json.load(open(W + '/said8.json', encoding='utf-8')); SP = json.load(open(W + '/spoken8.json', encoding='utf-8'))
codes = sys.argv[2].split(',') if len(sys.argv) > 2 else ['ro', 'bg', 'cs', 'sr', 'hr', 'lt', 'kk']
isnat = lambda i: '_' in i and i.split('_')[-1].isdigit() and not i.startswith('n_')
out = json.load(open(W + '/srccheck8.json', encoding='utf-8')) if os.path.exists(W + '/srccheck8.json') else {}
for code in codes:
    voices = [dict(name=f'{code}_m27', sex='m', group='cast')] + ([dict(name=f'{code}_f24', sex='f', group='cast')] if code in ('cs', 'kk') else [])
    res = out.setdefault(code, {})
    for lid, t in SP[code].items():
        if lid in res:
            continue
        r = []
        for v in voices:
            a, sr = g['source'](code, t, v, 0); x, xsr = g['finish'](a, sr)
            ok, info = g['check'](x, xsr, t, code, [], not isnat(lid), SAID[code][lid])
            r.append(dict(voice=v['sex'], ok=ok, heard=info['heard'], cer=info['cer'], why=info['why']))
        res[lid] = dict(text=t, takes=r)
        json.dump(out, open(W + '/srccheck8.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    bad = {k: v for k, v in res.items() if not any(x['ok'] for x in v['takes'])}
    print(code, len(res) - len(bad), 'of', len(res), 'said right by the source; not:', flush=True)
    for k, v in bad.items():
        print('   ', k, repr(v['text']), '->', ' / '.join(repr(x['heard']) for x in v['takes']), flush=True)
print('SRCCHECK DONE')
