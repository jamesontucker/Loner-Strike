# holdan.py <lstrace.csv>...: Zombie Plague humans (bots) - share of their zombie-time holding a holdout (zpdbg h ... holding)
import sys, collections
n = collections.Counter()
for p in sys.argv[1:]:
    for line in open(p, encoding='latin-1'):
        if not line.startswith('#why,') or 'zpdbg h ' not in line: continue
        t = line.split('zpdbg h ', 1)[1].split()
        n['all'] += 1; n['hold'] += t[1] == '1'
print('human bot samples %d (0.5 s each, zombies about), holding a holdout %.0f%%' % (n['all'], 100.0 * n['hold'] / max(1, n['all'])))
