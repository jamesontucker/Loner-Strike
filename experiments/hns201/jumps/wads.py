import os, re, struct, sys, glob, json
have = set(sys.argv[1].lower().split(','))
need = {}
for f in glob.glob(r'F:\ls-dev\jumps201\bsp\*.bsp'):
    d = open(f, 'rb').read()
    o, l = struct.unpack_from('<ii', d, 4)
    ents = d[o:o + l].decode('latin-1')
    m = re.search(r'"wad"\s+"([^"]*)"', ents)
    if not m: continue
    for w in m.group(1).split(';'):
        w = w.strip().replace('\\', '/').split('/')[-1].lower()
        if w and w not in have:
            need.setdefault(w, []).append(os.path.basename(f)[:-4])
S = r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life'
found = {}
for w in need:
    for d in ['czero', 'cstrike', 'valve', 'cstrike_downloads', 'czero_downloads']:
        for p in glob.glob(os.path.join(S, d, '*.wad')):
            if os.path.basename(p).lower() == w:
                found[w] = p
for w in sorted(need):
    print(w, found.get(w, 'MISSING'), need[w][:4])
os.makedirs(r'F:\ls-dev\jumps201\dlwad', exist_ok=True)
import shutil
for w, p in found.items():
    shutil.copy(p, os.path.join(r'F:\ls-dev\jumps201\dlwad', os.path.basename(p)))
