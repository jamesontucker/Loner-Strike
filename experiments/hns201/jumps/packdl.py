# packdl.py <outdir> <map>...: each map's bsp and the files its .res names (models, sprites, gfx only; .mdl .spr .tga .bmp .wad;
# never a path with a drive, '..' or outside its folder) into outdir
import os, sys, shutil
out = sys.argv[1]; maps = sys.argv[2:]
roots = [r'S:\ls-agents\hns201\tpl\cstrike', r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life\cstrike',
         r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life\czero', r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life\cstrike_downloads',
         r'C:\Program Files (x86)\Steam\steamapps\common\Half-Life\valve']
EXTS = ('.mdl', '.spr', '.tga', '.bmp', '.wad')

def safe(rel):
    """a .res line as a path under models, sprites or gfx: no drive, no absolute path, no '..', an allowed extension"""
    if not rel or ':' in rel or rel.startswith(('\\', '/')) or os.path.isabs(rel):
        return None
    parts = [x for x in rel.replace('/', '\\').split('\\') if x]
    if not parts or parts[0].lower() not in ('models', 'sprites', 'gfx') or any(x in ('.', '..') for x in parts):
        return None
    if not parts[-1].lower().endswith(EXTS):
        return None
    return os.path.join(*parts)

def under(path, root):
    return os.path.commonpath([os.path.realpath(path), os.path.realpath(root)]) == os.path.realpath(root)

def find(rel):
    for r in roots:
        p = os.path.join(r, rel)
        if os.path.exists(p) and under(p, r): return p
for m in maps:
    os.makedirs(os.path.join(out, 'maps'), exist_ok=True)
    shutil.copy(os.path.join(r'F:\ls-dev\jumps201\bsp', m + '.bsp'), os.path.join(out, 'maps', m + '.bsp'))
    res = find(os.path.join('maps', m + '.res'))
    n = miss = 0
    if res:
        for line in open(res, errors='replace'):
            rel = safe(line.split('//')[0].strip())
            if not rel: continue
            p = find(rel)
            dest = os.path.join(out, rel)
            if p and under(dest, out):
                os.makedirs(os.path.dirname(dest), exist_ok=True); shutil.copy(p, dest); n += 1
            else: miss += 1
    print(m, 'res' if res else 'no res', n, 'copied', miss, 'missing')
