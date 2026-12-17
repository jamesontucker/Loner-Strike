# hman.py <zpc.log>...: human bots once zombies are out (each second each) - under a roof, on high ground (a 40+ drop a step
# out), and where they stand most (the 10 most-used 128-unit cells)
import sys, re, collections
n = collections.Counter(); cells = collections.Counter()
for p in sys.argv[1:]:
    for line in open(p, encoding='latin-1'):
        m = re.search(r'ZPC h (\S+) (\d+) (\S+) (\S+) (\S+) (\d) (\S+)', line)
        if not m: continue
        x, y, z, roof, drop = float(m.group(3)), float(m.group(4)), float(m.group(5)), int(m.group(6)), float(m.group(7))
        n['all'] += 1; n['roof'] += roof; n['high'] += drop > 40; n['high80'] += drop > 80
        cells[(round(x / 128) * 128, round(y / 128) * 128, round(z / 64) * 64)] += 1
a = max(1, n['all'])
print('human bot-seconds %d: under a roof %.0f%%, high ground (40+ drop beside) %.0f%%, (80+) %.0f%%' % (n['all'], 100.0 * n['roof'] / a, 100.0 * n['high'] / a, 100.0 * n['high80'] / a))
print('most used spots:', ', '.join('%d %d %d (%d%%)' % (k[0], k[1], k[2], 100 * v // a) for k, v in cells.most_common(6)))
