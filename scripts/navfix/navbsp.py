# navbsp.py: read a GoldSrc .nav (version 5, as the brain saves them) and what a nav link check needs from the map's .bsp -
# entities with their brush boxes, point contents (world water) and the player hulls (standing 1, crouched 3) - for navlinks.py.
# Pure reading; no game needed. Run the callers with python3 -I (the maps and navs are downloaded data).
import struct, re, math

def read_nav(path):
    nav = open(path, 'rb').read(); p = 0
    def u(fmt):
        nonlocal p
        v = struct.unpack_from('<' + fmt, nav, p); p += struct.calcsize('<' + fmt); return v
    magic, ver = u('II')
    bsp = u('I')[0] if ver >= 4 else 0
    names = []
    if ver >= 5:
        (cnt,) = u('H')
        for _ in range(cnt):
            (ln,) = u('H'); names.append(nav[p:p + ln].rstrip(b'\0').decode('latin1')); p += ln
    (na,) = u('I'); areas = {}
    for _ in range(na):
        (aid,) = u('I'); attr = u('B' if ver <= 8 else 'H')[0]
        x1, y1, z1, x2, y2, z2 = u('6f'); nez, swz = u('2f')
        con = []; dirs = []
        for d in range(4):
            (c,) = u('I'); ids = list(struct.unpack_from('<%dI' % c, nav, p)); p += 4 * c
            con += ids; dirs += [d] * c
        (hc,) = u('B')
        for _ in range(hc): u('I'); u('3f'); u('B')
        (ap,) = u('B'); p += ap * 14 if ver >= 3 else 0
        (se,) = u('I')
        for _ in range(se):
            u('I'); u('B'); u('I'); u('B'); (sc,) = u('B'); p += sc * 5
        place = u('H')[0] if ver >= 5 else 0
        if ver >= 6:
            for _ in range(2):
                (c,) = u('I'); p += 4 * c
        # corners: nw (x1,y1,z1), ne (x2,y1,nez), se (x2,y2,z2), sw (x1,y2,swz)
        areas[aid] = dict(id=aid, attr=attr, x1=x1, y1=y1, x2=x2, y2=y2, z1=z1, z2=z2, nez=nez, swz=swz,
                          lo=(min(x1, x2), min(y1, y2)), hi=(max(x1, x2), max(y1, y2)), zs=(z1, z2, nez, swz),
                          con=con, dirs=dirs, place=place,
                          c=((x1 + x2) / 2, (y1 + y2) / 2, (z1 + z2 + nez + swz) / 4))
    return dict(ver=ver, bsp=bsp, areas=areas)

def area_z(a, x, y):
    # the brain's CNavArea::GetZ: bilinear over the four corners
    dx = a['x2'] - a['x1']; dy = a['y2'] - a['y1']
    u = 0.0 if dx == 0 else min(max((x - a['x1']) / dx, 0.0), 1.0)
    v = 0.0 if dy == 0 else min(max((y - a['y1']) / dy, 0.0), 1.0)
    north = a['z1'] + u * (a['nez'] - a['z1'])
    south = a['swz'] + u * (a['z2'] - a['swz'])
    return north + v * (south - north)

def closest_on(a, pt):
    x = min(max(pt[0], a['lo'][0]), a['hi'][0]); y = min(max(pt[1], a['lo'][1]), a['hi'][1])
    return (x, y, area_z(a, x, y))

class Bsp:
    def __init__(self, path):
        d = self.d = open(path, 'rb').read()
        self.version = struct.unpack_from('<i', d, 0)[0]
        lump = lambda i: struct.unpack_from('<ii', d, 4 + 8 * i)
        eo, el = lump(0); self.ent_text = d[eo:eo + el].decode('latin1')
        po, pl = lump(1); self.planes = [struct.unpack_from('<4f', d, po + 20 * i) for i in range(pl // 20)]
        no, nl = lump(5); self.nodes = [struct.unpack_from('<i2h', d, no + 24 * i) for i in range(nl // 24)]
        co, cl = lump(9); self.clip = [struct.unpack_from('<i2h', d, co + 8 * i) for i in range(cl // 8)]
        lo, ll = lump(10); self.leafs = [struct.unpack_from('<i', d, lo + 28 * i)[0] for i in range(ll // 28)]
        mo, ml = lump(14)
        self.models = []
        for i in range(ml // 64):
            v = struct.unpack_from('<9f4i', d, mo + 64 * i)
            self.models.append(dict(mins=v[0:3], maxs=v[3:6], origin=v[6:9], heads=v[9:13]))
        self.ents = []
        for m in re.finditer(r'\{([^}]*)\}', self.ent_text):
            kv = dict(re.findall(r'"([^"]*)"\s*"([^"]*)"', m.group(1)))
            self.ents.append(kv)

    def ent_box(self, e):
        # an entity's brush box in the world (model *N, plus its origin), or None
        mdl = e.get('model', '')
        if not mdl.startswith('*'): return None
        try: m = self.models[int(mdl[1:])]
        except (ValueError, IndexError): return None
        o = [float(x) for x in e.get('origin', '0 0 0').split()[:3]] if e.get('origin') else [0.0, 0.0, 0.0]
        return ([m['mins'][k] + o[k] for k in range(3)], [m['maxs'][k] + o[k] for k in range(3)])

    def contents(self, p):
        # the world's point contents (hull 0): -1 empty, -2 solid, -3 water, -4 slime, -5 lava, -6 sky
        n = self.models[0]['heads'][0]
        while n >= 0:
            pl, c0, c1 = self.nodes[n]
            a, b, c, dist, = self.planes[pl][:4]
            n = c0 if a * p[0] + b * p[1] + c * p[2] - dist >= 0 else c1
        return self.leafs[-(n + 1)] if -(n + 1) < len(self.leafs) else -2

    def model_contents(self, p, model):
        # point contents of a brush model (hull 0), its origin taken as 0 (brush entities in the BSP sit in world space)
        n = self.models[model]['heads'][0]
        while n >= 0:
            pl, c0, c1 = self.nodes[n]
            a, b, c, dist, = self.planes[pl][:4]
            n = c0 if a * p[0] + b * p[1] + c * p[2] - dist >= 0 else c1
        return self.leafs[-(n + 1)] if -(n + 1) < len(self.leafs) else -2

    def solid_any(self, p, classes=('func_wall', 'func_breakable', 'func_door', 'func_door_rotating', 'func_wall_toggle', 'func_plat', 'func_train')):
        # solid at p in the world or in a solid brush entity (lines hit those too: a beam, a grate's bar, a wall entity)
        if self.contents(p) == -2: return True
        if not hasattr(self, '_solids'):
            self._solids = []
            for e in self.ents:
                if e.get('classname') in classes and e.get('model', '').startswith('*') and not e.get('origin'):
                    try: mi = int(e['model'][1:])
                    except ValueError: continue
                    m = self.models[mi]; self._solids.append((mi, m['mins'], m['maxs']))
        for mi, lo, hi in self._solids:
            if lo[0] <= p[0] <= hi[0] and lo[1] <= p[1] <= hi[1] and lo[2] <= p[2] <= hi[2] and self.model_contents(p, mi) == -2: return True
        return False

    def hull_solid(self, p, hull=1, model=0):
        # player hull point test (hull 1 standing 32x32x72, 3 crouched 32x32x36): True if a player's center can't be there
        n = self.models[model]['heads'][hull]
        while n >= 0:
            pl, c0, c1 = self.clip[n]
            a, b, c, dist = self.planes[pl][:4]
            n = c0 if a * p[0] + b * p[1] + c * p[2] - dist >= 0 else c1
        return n == -2

    def hull_floor(self, x, y, ztop, zbot, hull=1, step=1.0):
        # the feet height a player's hull comes to rest at dropping straight down from ztop (feet) to zbot: None if it
        # starts in solid or falls through. Hull 1's center is 36 over the feet, hull 3's 18
        off = 36.0 if hull == 1 else 18.0
        z = ztop
        if self.hull_solid((x, y, z + off), hull): return None
        while z > zbot:
            nz = z - step
            if self.hull_solid((x, y, nz + off), hull):
                return z
            z = nz
        return None

    def hull_clear_line(self, a, b, hull=1, step=4.0):
        # a player's hull moved along a straight line (centers) touches nothing solid
        dist = math.dist(a, b); n = max(1, int(dist / step))
        for i in range(n + 1):
            t = i / n
            if self.hull_solid((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t), hull):
                return False
        return True
