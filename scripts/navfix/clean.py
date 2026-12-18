# clean.py <in.nav> <map.bsp> <out.nav> [--with-boost] [--falls] [--keep pairs.txt]: the nav with its links up that nothing a player does makes taken
# out (navlinks.py's 'none'; boosts too with --with-boost; falls that kill from full health with nothing to catch them,
# 'fall-deadly', with --falls), byte for byte the same otherwise, then checked: the out nav's
# areas (ids, corners, places, hiding spots) are the in nav's, only those links are gone, and a second look finds none.
# The .lsv's key is the areas' ids and centers, so the map's .lsv stays valid with the out nav. --keep: links measured to
# stand for a real move the rules misread, left in (from to, a line; ze_blackmesa_cave's pool: keep/ze_blackmesa_cave.txt).
import sys, os, subprocess, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from navlinks import classify
from navbsp import read_nav
here = os.path.dirname(os.path.abspath(__file__))
src, bsp, dst = sys.argv[1:4]; boost = '--with-boost' in sys.argv; falls = '--falls' in sys.argv
keep = set()
if '--keep' in sys.argv:
    keep = {tuple(map(int, l.split()[:2])) for l in open(sys.argv[sys.argv.index('--keep') + 1]) if l.strip() and not l.startswith('#')}
name, nav, recs = classify(src, bsp)
bad = lambda r: r['kind'] == 'none' or (boost and r['kind'] == 'boost') or (falls and r['kind'] == 'fall-deadly')
drop = [(r['src'], r['dst']) for r in recs if bad(r) and (r['src'], r['dst']) not in keep]
with tempfile.NamedTemporaryFile('w', suffix='.txt', delete=False) as f:
    f.write(''.join('%d %d\n' % p for p in drop)); pairs = f.name
out = subprocess.run([sys.executable, '-I', os.path.join(here, 'unlink.py'), src, pairs, dst], capture_output=True, text=True)
os.remove(pairs)
if out.returncode: sys.exit(out.stderr)
a, b = read_nav(src)['areas'], read_nav(dst)['areas']
assert list(a) == list(b), 'area ids changed'
dropset = set(drop)
for i in a:
    for k in ('x1', 'y1', 'x2', 'y2', 'z1', 'z2', 'nez', 'swz', 'attr', 'place'):
        assert a[i][k] == b[i][k], ('area changed', i, k)
    kept = [(c, d) for c, d in zip(a[i]['con'], a[i]['dirs']) if (i, c) not in dropset]
    assert kept == list(zip(b[i]['con'], b[i]['dirs'])), ('links changed beyond the list', i)
_, _, again = classify(dst, bsp)
left = sum(1 for r in again if bad(r) and (r['src'], r['dst']) not in keep)
assert left == 0, ('still there', left)
print(name, 'links taken out', len(drop), 'kept by --keep', len(keep), out.stdout.strip(), '- checked: areas the same, nothing else changed, none left')
