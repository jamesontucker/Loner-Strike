# packdl.py <outdir> <map>...: each map's bsp and the files its .res names (models, sprites, gfx; no sounds/wads) into outdir
import os, sys, shutil
out = sys.argv[1]; maps = sys.argv[2:]
roots = [r'S:\ls-agents\hns201\tpl\cstrike', r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life\cstrike',
         r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life\czero', r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life\cstrike_downloads',
         r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life\valve']
def find(rel):
    for r in roots:
        p = os.path.join(r, rel)
        if os.path.exists(p): return p
for m in maps:
    os.makedirs(os.path.join(out, 'maps'), exist_ok=True)
    shutil.copy(os.path.join(r'F:\ls-dev\jumps201\bsp', m + '.bsp'), os.path.join(out, 'maps', m + '.bsp'))
    res = find(os.path.join('maps', m + '.res'))
    n = miss = 0
    if res:
        for line in open(res, errors='replace'):
            rel = line.split('//')[0].strip().replace('/', '\\')
            if not rel or not rel.lower().startswith(('models', 'sprites', 'gfx')): continue
            p = find(rel)
            if p:
                os.makedirs(os.path.dirname(os.path.join(out, rel)), exist_ok=True); shutil.copy(p, os.path.join(out, rel)); n += 1
            else: miss += 1
    print(m, 'res' if res else 'no res', n, 'copied', miss, 'missing')
