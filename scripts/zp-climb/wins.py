# wins.py <L*.log>...: Zombie Plague rounds won by the humans (CTs_Win) and by the zombies (Terrorists_Win)
import sys, re, collections
n = collections.Counter()
for p in sys.argv[1:]:
    for line in open(p, encoding='latin-1'):
        if 'triggered "CTs_Win"' in line: n['h'] += 1
        elif 'triggered "Terrorists_Win"' in line: n['z'] += 1
t = n['h'] + n['z']
print('rounds %d: humans won %d (%.0f%%), zombies %d' % (t, n['h'], 100.0 * n['h'] / max(1, t), n['z']))
