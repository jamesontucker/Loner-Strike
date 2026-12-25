# choose8.py: after pack 2g's pilot (2 voices a language, every line, each route): which maker says each language's lines
# in the full run, by the share of lines heard right (v8lib's check): vc (the free native voice + Chatterbox voice
# conversion, v8vc.py), vx (VoxCPM2 saying it from the designed voice, v8vox.py), mtl (Chatterbox Multilingual in Polish
# letters, v8mtl.py: Serbian, Croatian, Lithuanian). Uzbek is always v8uz.py. Out: route8.json, pilot8.json (the table);
# the chosen route's pilot takes become the full run's (res_<route>.json, wav/), so they aren't made again.
import os, sys, json, shutil, collections
W = os.environ.get('V8_W', 'F:/ls-dev/voices8')
ROUTES = {'vc': 'pilot_vc.json', 'vx': 'pilot_vx.json', 'mtl': 'pilot_mtl.json', 'uz': 'pilot_uz.json'}
P = {r: json.load(open(f'{W}/{f}', encoding='utf-8')) for r, f in ROUTES.items() if os.path.exists(f'{W}/{f}')}
rate = collections.defaultdict(dict)
for r, res in P.items():
    by = collections.defaultdict(lambda: [0, 0])
    for x in res.values():
        if x.get('done'):
            by[x['code']][0] += bool(x.get('ok')); by[x['code']][1] += 1
    for code, (ok, n) in by.items():
        rate[code][r] = (ok, n)
route = {}
for code, rs in sorted(rate.items()):
    best = max(rs, key=lambda r: (rs[r][0] / max(1, rs[r][1]), r == 'vc'))
    route[code] = best
    print(code, ' '.join(f'{r} {ok}/{n} ({100 * ok // max(1, n)}%)' for r, (ok, n) in sorted(rs.items())), '->', best)
json.dump(route, open(W + '/route8.json', 'w', encoding='utf-8'), indent=1)
json.dump({c: {r: list(v) for r, v in rs.items()} for c, rs in rate.items()}, open(W + '/pilot8.json', 'w', encoding='utf-8'), indent=1)
# the chosen pilot takes into the full run
moved = 0
for code, r in route.items():
    rf = f'{W}/res_{r}.json'; full = json.load(open(rf, encoding='utf-8')) if os.path.exists(rf) else {}
    for k, x in P[r].items():
        if x['code'] != code or not x.get('done') or k in full:
            continue
        src = f"{W}/wav_p_{r}/{x['voice']}/{x['line']}.wav"
        if not os.path.exists(src):
            continue
        os.makedirs(f"{W}/wav/{x['voice']}", exist_ok=True); shutil.copyfile(src, f"{W}/wav/{x['voice']}/{x['line']}.wav")
        full[k] = dict(x, route=r); moved += 1
    json.dump(full, open(rf, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('CHOSEN', route, moved, 'pilot takes kept')
