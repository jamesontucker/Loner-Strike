"""The slot-5 healing items' HUD icons (plugins/game/sprites/lsheal_hud1.spr: the entries and the
ammo-counter icons; lsheal_hud2.spr: the entries selected), drawn by draw.swift in Counter-Strike's
weapon-select style (gray, drawn additively in the HUD color). In a scratch folder:
  swiftc -O draw.swift -o draw && ./draw && python3 build.py preview.png
then copy lsheal1.spr / lsheal2.spr to plugins/game/sprites/lsheal_hud1.spr / lsheal_hud2.spr.
preview.png: the icons in the HUD's amber, at 1x and 2x."""
import struct, zlib, sys, math
W = H = 256
def spr(raw, out):
    hdr = struct.pack('<4siiifiiifi', b'IDSP', 2, 2, 1, math.hypot(W, H) / 2, W, H, 1, 0.0, 1)
    pal = struct.pack('<H', 256) + b''.join(bytes((i, i, i)) for i in range(256))
    frame = struct.pack('<iiiii', 0, -W // 2, H // 2, W, H) + raw
    open(out, 'wb').write(hdr + pal + frame)
def png(fn, w, h, rgb):
    rows = b''.join(b'\0' + bytes(rgb[y * w * 3:(y + 1) * w * 3]) for y in range(h))
    def ch(t, d): c = struct.pack('>I', len(d)) + t + d; return c + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(fn, 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(rows)) + ch(b'IEND', b''))
a = open('lsheal1.raw', 'rb').read(); b = open('lsheal2.raw', 'rb').read()
spr(a, 'lsheal1.spr'); spr(b, 'lsheal2.spr')
# preview: additive in the HUD's amber (255,160,0) on a dark scene; normal, selected, ammo icons; 1x then 2x
amber = (255, 160, 0); bg = (16, 18, 22)
cells = []  # (sheet, x, y, w, h)
for k in range(3): cells.append([(a, 0, k * 45, 170, 45), (b, 0, k * 45, 170, 45), (a, 176, k * 24, 24, 24)])
pad = 8
def compose(scale):
    w1 = (170 + 170 + 24 + pad * 4) ; h1 = 3 * (45 + pad) + pad
    Wp, Hp = w1 * scale, h1 * scale
    img = bytearray(bytes(bg) * (Wp * Hp))
    for r, row in enumerate(cells):
        x0 = pad
        for (sh, sx, sy, w, h) in row:
            y0 = pad + r * (45 + pad)
            for y in range(h * scale):
                for x in range(w * scale):
                    v = sh[(sy + y // scale) * W + sx + x // scale]
                    o = ((y0 * scale + y) * Wp + x0 * scale + x) * 3
                    for c in range(3): img[o + c] = min(255, bg[c] + amber[c] * v // 255)
            x0 += w + pad
    return Wp, Hp, img
w1, h1, i1 = compose(1); w2, h2, i2 = compose(2)
Wt, Ht = w2, h1 + h2 + 10
out = bytearray(bytes((40, 40, 40)) * (Wt * Ht))
for y in range(h1): out[y * Wt * 3:(y * Wt + w1) * 3] = i1[y * w1 * 3:(y + 1) * w1 * 3]
for y in range(h2): out[(h1 + 10 + y) * Wt * 3:((h1 + 10 + y) * Wt + w2) * 3] = i2[y * w2 * 3:(y + 1) * w2 * 3]
png(sys.argv[1], Wt, Ht, out)
