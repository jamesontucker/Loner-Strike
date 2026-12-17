# zpcan.py <zpc.log>... : per climb spot - rounds, rounds a zombie got up to the person ("near": at its level, in a knife's
# reach), rounds a zombie's knife hit it at all (from below too), median times from the turn, zombie time waiting below it
import sys, re, collections, statistics as st
R = []; cur = None
for path in sys.argv[1:]:
    for line in open(path, encoding='latin-1'):
        m = re.search(r'ZPC (\w+) (.*)', line)
        if not m: continue
        k, a = m.group(1), m.group(2).split()
        if k == 'round':
            if cur is not None and cur.get('n') == a[0] and cur['map'] == a[1]: continue
            cur = dict(n=a[0], map=a[1], spot=int(a[3]), at=' '.join(a[4:7]), turn=None, near=[], hit=[], z=collections.Counter(), h=collections.Counter()); R.append(cur)
        elif cur is None: continue
        elif k == 'turn': cur['turn'] = float(a[0])
        elif k == 'reach': cur['near' if a[2] == 'near' else 'hit'].append(float(a[0]))
        elif k == 'z':
            d, d2, dz = float(a[2]), float(a[3]), float(a[4])
            cur['z']['all'] += 1
            if d2 < 400 and dz < -40: cur['z']['below'] += 1
        elif k == 'h':
            cur['h']['all'] += 1; cur['h']['roof'] += int(a[5]); cur['h']['high'] += float(a[6]) > 40
by = collections.defaultdict(list)
for r in R:
    if r['turn'] is None or not r['z']['all']: continue
    by[(r['map'], r['at'])].append(r)
T = collections.Counter(); tn = []; ta = []
med = lambda v: ('%.0f s' % st.median(v)) if v else '-'
for k, rs in sorted(by.items()):
    near = [min(r['near']) for r in rs if r['near']]
    anyr = [min(r['near'] + r['hit']) for r in rs if r['near'] or r['hit']]
    zb = sum(r['z']['below'] for r in rs); za = sum(r['z']['all'] for r in rs)
    print('%-15s %-16s rounds %d  up to it %d (%s)  knifed at all %d (%s)  zombie time below it %.0f%%' % (k[0], k[1], len(rs), len(near), med(near), len(anyr), med(anyr), 100.0 * zb / max(1, za)))
    T['rounds'] += len(rs); T['near'] += len(near); T['any'] += len(anyr); T['zb'] += zb; T['za'] += za; tn += near; ta += anyr
print('ALL: rounds %d; up to it %d (%.0f%%, median %s); knifed at all %d (%.0f%%, median %s); zombie time waiting below %.0f%%' % (T['rounds'], T['near'], 100.0 * T['near'] / max(1, T['rounds']), med(tn),
    T['any'], 100.0 * T['any'] / max(1, T['rounds']), med(ta), 100.0 * T['zb'] / max(1, T['za'])))
h = collections.Counter()
for r in R: h.update(r['h'])
if h['all']: print('humans: %d bot-seconds, under a roof %.0f%%, on high ground (a 40+ drop beside) %.0f%%' % (h['all'], 100.0 * h['roof'] / h['all'], 100.0 * h['high'] / h['all']))
