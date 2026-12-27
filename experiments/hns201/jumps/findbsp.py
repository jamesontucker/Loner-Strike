# findbsp.py <list.json> <outdir> <root>...: each pack map's .bsp (name case-insensitive, size = list's "bsp") from the roots, copied to outdir
import json, os, sys, shutil
lst, out, roots = sys.argv[1], sys.argv[2], sys.argv[3:]
os.makedirs(out, exist_ok=True)
want = {x['map'].lower(): x for x in json.load(open(lst))['maps']}
found = {}
for r in roots:
    for dp, dn, fn in os.walk(r):
        for f in fn:
            if f.lower().endswith('.bsp'):
                k = f[:-4].lower()
                if k in want and k not in found:
                    p = os.path.join(dp, f)
                    try:
                        if os.path.getsize(p) == want[k]['bsp']:
                            found[k] = p
                    except OSError:
                        pass
for k, p in found.items():
    shutil.copy(p, os.path.join(out, want[k]['map'] + '.bsp'))
miss = sorted(set(want) - set(found))
print('found %d, missing %d: %s' % (len(found), len(miss), ' '.join(miss)))
with open(os.path.join(out, 'SOURCES.txt'), 'w') as f:
    for k in sorted(found): f.write('%s %s\n' % (k, found[k]))
