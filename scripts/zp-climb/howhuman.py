# howhuman.py <lstrace.csv> <zpc.log>: how people-like the climbs were - zombies that looked for a way first, how many
# different ways up a pack took to the person a round, the highest single jump a way asked for, the humans' holdout leaves
import sys, re, collections
trace, zlog = sys.argv[1], sys.argv[2]
rounds = []
for line in open(zlog, encoding='latin-1'):
    m = re.search(r'(\d\d):(\d\d):(\d\d): ZPC round', line)
    if m: rounds.append(int(m.group(1)) * 3600 + int(m.group(2)) * 60 + int(m.group(3)))
look = 0; ways = collections.defaultdict(set); jumps = []; fell = collections.Counter(); r = 0
first = None
looks = set()
for line in open(trace, encoding='latin-1'):
    if 'zp: looking for a way up' in line and not line.startswith('#'):
        q = line.split(',')
        looks.add((q[1], int(float(q[0]) / 5)))
    if not line.startswith('#why,'): continue
    p = line.rstrip('\n').split(',', 7)
    t = float(p[1]); note = p[7]
    m = re.search(r'zp: climbing to Person from step \d+ of \d+: (.*)', note)
    if m:
        pts = m.group(1).split()
        ways[round(t / 150)].add(pts[0])
        zs = [float(x.split('/')[2].rstrip('cL')) for x in pts if x.count('/') == 2]
        jumps += [b - a for a, b in zip(zs, zs[1:])]
    m = re.search(r'LS_ZP base .*why=(\w+)', note)
    if m: fell[m.group(1)] += 1
n = [len(v) for v in ways.values()]
print('zombies that stopped to look for a way up: %d times (5 s each); ways up per chase: %s (mean %.1f); highest step a way asked for %.0f' % (
    len(looks), collections.Counter(n).most_common(), sum(n) / max(1, len(n)), max(jumps) if jumps else 0))
