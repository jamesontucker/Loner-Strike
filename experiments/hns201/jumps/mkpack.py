# mkpack.py <newdir> <chkdir>...: pack-jumps-all = pack-jumps (hard links) + the stuck201 navs (de_mirage, de_cpl_mill,
# de_clan1_mill: their entries folded in), each map's checked .jmp from the first chkdir that has it (HnS maps keep
# pack-jumps' own), jmp_sha256 for every map with links (none: no field). Prints the list's sha256 and the per-map counts.
import json, os, sys, hashlib, shutil
B = '/Users/jameson/loner-strike-bench'
src, dst, stuck = B + '/hns201-navs/pack-jumps', B + '/hns201-navs/pack-jumps-all', B + '/stuck201/pack'
new, chks = sys.argv[1], sys.argv[2:]
REDONE = set(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'redone.txt')).read().split())
UNCHECKABLE = {'jail_healbrake': 'too many models for Hide and Seek, its plugins pause', 'de_prodigy_cz': 'the test server stops loading it'}
rows_note = ''
os.makedirs(dst, exist_ok=True)
for f in os.listdir(dst):
    if f.endswith('.jmp'):
        os.remove(os.path.join(dst, f))
sentries = {e['map']: e for e in json.load(open(stuck + '/list-entries.json'))['maps']}
for f in os.listdir(src):
    if f.endswith('.jmp') or f == 'list.json':
        continue
    stem = f.rsplit('.', 1)[0]
    if stem in sentries and f.endswith(('.nav', '.lsv')):
        # (the stuck-spots agent's files, as they are now)
        if os.path.exists(os.path.join(dst, f)): os.remove(os.path.join(dst, f))
        shutil.copy(os.path.join(stuck, f), os.path.join(dst, f))
    elif not os.path.exists(os.path.join(dst, f)):
        os.link(os.path.join(src, f), os.path.join(dst, f))
lst = json.load(open(src + '/list.json'))
rows = []
for i, m in enumerate(lst['maps']):
    name = m['map']
    if name in sentries:
        e = dict(sentries[name]); lst['maps'][i] = m = e
        for k in ('nav', 'lsv'):
            assert hashlib.sha256(open('%s/%s.%s' % (dst, name, k), 'rb').read()).hexdigest() == e['%s_sha256' % k], name
    m.pop('jmp_sha256', None)
    if name.lower().startswith(('hns_', 'hnsbr_', 'hnscn_')):
        p = os.path.join(src, name + '.jmp')
        if os.path.exists(p):
            shutil.copy(p, os.path.join(dst, name + '.jmp'))
            b = open(p, 'rb').read(); m['jmp_sha256'] = hashlib.sha256(b).hexdigest()
            rows.append((name, sum(1 for l in b.decode().splitlines() if l.strip() and not l.startswith('#')), 0, 'HnS: kept (pack-jumps)'))
        continue
    found = 0
    nf = os.path.join(new, name + '.jmp')
    found = sum(1 for l in open(nf) if l.strip() and not l.startswith('#')) if os.path.exists(nf) else -1
    # (maps redone with the zombie / Scoutz passes: only checks of those files count)
    cands = [c for c in chks if os.path.basename(c.rstrip('/')) in ('chk-m', 'chk-pc2')] if name in REDONE else chks
    p = next((os.path.join(c, name + '.jmp') for c in cands if os.path.exists(os.path.join(c, name + '.json'))), None)
    if not p and name in REDONE:
        # (the zombie pass's file wasn't jumped in the engine in time: the earlier, checked player-speed file)
        p = next((os.path.join(c, name + '.jmp') for c in chks if os.path.basename(c.rstrip('/')) not in ('chk-m', 'chk-pc2') and os.path.exists(os.path.join(c, name + '.json'))), None)
        if p:
            found = sum(1 for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'new', name + '.jmp')) if l.strip() and not l.startswith('#')) if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'new', name + '.jmp')) else found
            rows_note = 'earlier check, player speeds only (the zombie pass not jumped in time)'
    if not p and name in UNCHECKABLE:
        p = nf
        rows_note = 'offline + brain-flight check only (not jumped in the engine: %s)' % UNCHECKABLE[name]
    if found == -1:
        rows.append((name, 0, 0, 'no .bsp anywhere')); continue
    if found == 0:
        rows.append((name, 0, 0, 'finder found none')); continue
    if not p:
        rows.append((name, 0, found, 'NOT CHECKED')); continue
    b = open(p, 'rb').read()
    n = sum(1 for l in b.decode().splitlines() if l.strip() and not l.startswith('#'))
    if n == 0:
        rows.append((name, 0, found, 'none jumped twice')); continue
    shutil.copy(p, os.path.join(dst, name + '.jmp'))
    m['jmp_sha256'] = hashlib.sha256(b).hexdigest()
    rows.append((name, n, found, rows_note if (p == nf or rows_note.startswith('earlier')) else os.path.basename(os.path.dirname(p))))
    rows_note = ''
out = json.dumps(lst, indent=1) + '\n'
open(dst + '/list.json', 'w').write(out)
print('list.json sha256', hashlib.sha256(out.encode()).hexdigest())
for r in rows:
    print('%-28s %5d of %5d %s' % r)
print('maps with links', sum(1 for r in rows if r[1] > 0), 'of', len(rows), '; links', sum(r[1] for r in rows), 'of', sum(r[2] for r in rows), 'found')
