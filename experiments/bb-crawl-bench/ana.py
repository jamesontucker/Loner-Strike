import sys, re, collections
# ana.py bbt.log : the last bunker's run - per zombie: seconds near, ducked, stuck pressing, standing at the mouth, IN
L = open(sys.argv[1], encoding='latin-1').read().splitlines()
start = max(i for i, l in enumerate(L) if ' bunker ' in l)
print(L[start][25:])
def t(l):
    h, m, s = l[15:23].split(':'); return int(h) * 3600 + int(m) * 60 + int(s)
t0 = t(L[start])
end = next((i for i in range(start+1, len(L)) if 'round start' in L[i] and t(L[i]) - t0 > 30), None)
if '--done' in sys.argv:
    sys.exit(0 if end is not None else 1)
L = L[:end] if end else L
Z = collections.defaultdict(lambda: collections.Counter())
POS = collections.defaultdict(collections.Counter)
first = {}
ins = []
for l in L[start + 1:]:
    if ': IN ' in l:
        ins.append(l[25:]); continue
    m = re.search(r': Z (\d+) (-?\d+) (-?\d+) (-?\d+) d(\d+) fl(\d+) btn(\d+) v(\d+)', l)
    if not m: continue
    z, x, y, zz, d, fl, btn, v = map(int, m.groups())
    c = Z[z]; c['near'] += 0.5
    POS[z][(round(x/16)*16, round(y/16)*16, zz, 'D' if fl & 16384 else 'S', 'J' if btn & 2 else '')] += 0.5
    first.setdefault(z, t(l) - t0)
    if fl & 16384: c['ducked'] += 0.5
    if (btn & 8) and v < 15: c['stuck_fwd'] += 0.5
    if (btn & 2): c['jump_btn'] += 0.5
    if d < 140: c['<140'] += 0.5
    if y > 1020 and y < 1300 and 2090 < x < 2170 and not (fl & 16384): c['mouth_standing'] += 0.5
print('last line at +%ds' % (t(L[-1]) - t0))
for z in sorted(Z):
    print(z, 'first +%ds' % first[z], dict(Z[z]))
print('\n'.join(ins))
inz = set(int(x.split()[1]) for x in ins)
for z in sorted(Z):
    if z not in inz:
        print('NOTIN', z, POS[z].most_common(4))
ts=sorted(float(re.search(r' t([0-9.]+) ', x).group(1)) - 60.0 for x in ins)
near=len(Z)
med = ts[len(ts)//2] if ts else None
print('SUMMARY zombies near %d, got in %d, median s after release %s' % (near, len(ts), ('%.0f' % med) if med is not None else '-'))
