# jstat.py <label>...: jump links taken in a run - by team and kind, made / missed
import sys, glob, os, re, collections
for lab in sys.argv[1:]:
    c = collections.Counter()
    for f in glob.glob(os.path.join(lab, 'L2026*.log')):
        for line in open(f, errors='replace'):
            m = re.search(r'JUMP (ok|missed) \d+ kind (\d) team (\d)', line)
            if m:
                c[(m.group(3), m.group(2), m.group(1))] += 1
    tot = {t: (sum(v for k, v in c.items() if k[0] == t and k[2] == 'ok'), sum(v for k, v in c.items() if k[0] == t)) for t in '12'}
    print('%-14s T %d/%d made  CT %d/%d made  by kind %s' % (lab, tot['1'][0], tot['1'][1], tot['2'][0], tot['2'][1],
          {k: (sum(v for kk, v in c.items() if kk[1] == k and kk[2] == 'ok'), sum(v for kk, v in c.items() if kk[1] == k)) for k in '1234'}))
