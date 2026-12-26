#!/bin/bash
: "${PC:=pc}" "${BENCH:=C:\bb-bench}" "${BENCH_SCP:=C:/bb-bench}" "${RCON:=bench}"  # the bench PC's ssh name, its folder, the servers' rcon_password
# gatesum.sh <srv|srv2> <label> [warmup]: the gate's rounds since its start (gates.txt)
S=$1; LBL=$2; W=${3:-6}
T0=$(grep "^$LBL start" gates.txt | tail -1 | sed "s/^$LBL start //")
ssh "$PC" "powershell -NoProfile -ExecutionPolicy Bypass -File $BENCH\\gs.ps1 -srv $S -pat \"round over|this round|has a|has an|no hard door|no crawl door|way in, slot [0-9]: builders|the plan's base\"" | python3 -c "
import sys, re, collections
t0, W = sys.argv[1], int(sys.argv[2])
L = [l for l in sys.stdin if l.startswith('L ') and l[2:23] > t0]
rounds = []; cur = {'base': None, 'kind': None, 'layered': False, 'built': None}
for l in L:
    m = re.search(r'base (\d+) this round: (layered|a \w+ door)', l)
    if m:
        if m.group(2) == 'layered': cur['layered'] = True
        else: cur['base'] = m.group(1); cur['kind'] = m.group(2)
        continue
    if 'has a' in l or 'no hard door' in l or 'no crawl door' in l:
        cur['built'] = 'yes' if 'has a' in l else 'no'; continue
    m = re.search(r'way in, slot 0: builders (\d+) of (\d+) tries, zombies (\d+) of (\d+)', l)
    if m:
        cur['way'] = tuple(map(int, m.groups())); continue
    m = re.search(r'round over .* the (builders|zombies) won', l)
    if m:
        cur['win'] = m.group(1); rounds.append(cur); cur = {'base': None, 'kind': None, 'layered': False, 'built': None}
R = rounds[W:]
bw = sum(1 for r in R if r['win'] == 'builders')
n = len(R)
import math
p = bw / n if n else 0
print('rounds %d (after %d warm-up): builders won %d (%.0f%% +- %.0f)' % (n, W, bw, 100 * p, 100 * math.sqrt(p * (1 - p) / n) if n else 0))
print('bases', collections.Counter(r['base'] for r in R).most_common())
print('doors', collections.Counter(r['kind'] for r in R).most_common(), 'built', collections.Counter(r['built'] for r in R).most_common())
print('layered', sum(r['layered'] for r in R))
for k in set(r['kind'] for r in R):
    rr = [r for r in R if r['kind'] == k]
    w = [r.get('way') for r in rr if r.get('way')]
    print('  %s: builders won %d of %d; builders in by the way %d of %d tries, zombies %d of %d' % (k, sum(r['win'] == 'builders' for r in rr), len(rr), sum(x[0] for x in w), sum(x[1] for x in w), sum(x[2] for x in w), sum(x[3] for x in w)))
" "$T0" "$W"
