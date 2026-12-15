# summarize.py <res_before.json> <res_after.json> [res_cast.json] [res_unsup_before.json] [res_unsup_after.json]:
# per language: clean clips (the best of up to 4 tries passes every check), refused takes ("no usable take"),
# first-try time median and p90; the cast's clean clips; the unspoken languages before and after.
import sys, json, statistics, collections
ORDER = ['de', 'es', 'fr', 'it', 'ja', 'ko', 'pt-BR', 'pt-PT', 'ru', 'zh-CN', 'zh-TW', 'en']

def load(p):
    try:
        return json.load(open(p, encoding='utf-8'))
    except Exception:
        return {}

def p90(xs):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(round(0.9 * (len(xs) - 1))))] if xs else None

def stats(R, key='lang'):
    g = collections.defaultdict(list)
    for r in R.values():
        g[r[key]].append(r)
    out = {}
    for k, rs in g.items():
        ms = [r['first_ms'] for r in rs if r.get('first_ms') is not None and r['tries'] and r['tries'][0].get('file')]
        out[k] = dict(n=len(rs), clean=sum(1 for r in rs if r.get('ok')), refused=sum(r.get('refused', 0) for r in rs),
                      refused_lines=sum(1 for r in rs if r.get('refused')), med=round(statistics.median(ms)) if ms else None, p90=p90(ms),
                      first_clean=sum(1 for r in rs if r['tries'] and r['tries'][0].get('ok')),
                      langs_heard=collections.Counter(t.get('lang_heard') for r in rs for t in r['tries'][:1] if t.get('lang_heard')).most_common(2),
                      errs=collections.Counter((t.get('why') or '')[:40] for r in rs for t in r['tries'] if not t.get('ok')).most_common(4))
    return out

if __name__ == '__main__':
    B, A = stats(load(sys.argv[1])), stats(load(sys.argv[2]))
    print('| Language | Before: clean | refused takes | median ms | p90 ms | After: clean | refused takes | median ms | p90 ms |')
    print('|---|---|---|---|---|---|---|---|---|')
    for k in ORDER:
        b, a = B.get(k, {}), A.get(k, {})
        print(f"| {k} | {b.get('clean')}/{b.get('n')} | {b.get('refused')} | {b.get('med')} | {b.get('p90')} | {a.get('clean')}/{a.get('n')} | {a.get('refused')} | {a.get('med')} | {a.get('p90')} |")
    if len(sys.argv) > 3:
        C = stats(load(sys.argv[3]))
        print('\ncast (every native voice, 4 lines):')
        for k in ORDER:
            if k in C:
                c = C[k]; print(f"  {k}: clean {c['clean']}/{c['n']}, first try clean {c['first_clean']}, refused {c['refused']}, median {c['med']} p90 {c['p90']}, errors {c['errs']}")
    if len(sys.argv) > 5:
        UB, UA = load(sys.argv[4]), load(sys.argv[5])
        print('\nlanguages the model does not speak (today vs this branch):')
        g = collections.defaultdict(list)
        for r in UB.values():
            g[r['lang']].append(r)
        for k, rs in sorted(g.items()):
            cers = [t.get('cer') for r in rs for t in r['tries'][:1] if t.get('cer') is not None]
            ua = [r for r in UA.values() if r['lang'] == k]
            refused = sum(1 for r in ua if r['tries'] and "don't speak" in (r['tries'][0].get('why') or ''))
            heard = collections.Counter(t.get('lang_heard') for r in rs for t in r['tries'][:1]).most_common(3)
            print(f"  {k}: today first take clean {sum(1 for r in rs if r['tries'] and r['tries'][0].get('ok'))}/{len(rs)}, best of 4 clean {sum(1 for r in rs if r.get('ok'))}/{len(rs)}, "
                  f"median cer {statistics.median(cers) if cers else None:.2f}, heard as {heard}; this branch: refused {refused}/{len(ua)}")
