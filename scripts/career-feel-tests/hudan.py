#!/usr/bin/env python3
"""HUD overlap analysis for the Career HUD plan (ls_hudplan.inc), from real client screenshots.

  hudan.py calib <shots dir>          each <src>.png against base_<src>.png -> calib.json
                                      (the text's pixels and box per source, screen fractions)
  hudan.py check <shots dir> <calib.json> <shot>...
                                      which sources show in each shot, and any two whose pixels
                                      (grown by 3 px) touch -> exit 1 on an overlap
  hudan.py sheet <shots dir> <calib.json> <out.png>   all boxes drawn on one picture

Text pixels: brighter/different than the base by more than a threshold (HUD text is additive and
bright); the bottom HUD row, the radar's sweep and other moving parts are cut out by comparing two
bases taken a moment apart (noise.png when present).
"""
import sys, os, json
from PIL import Image, ImageChops, ImageFilter, ImageDraw

TH = 48

def load(p):
    return Image.open(p).convert('RGB')

def mask(a, b, noise=None):
    d = ImageChops.difference(a, b).convert('L').point(lambda v: 255 if v > TH else 0)
    if noise is not None:
        d = ImageChops.subtract(d, noise)
    return d

def bbox_frac(m):
    bb = m.getbbox()
    if not bb:
        return None
    w, h = m.size
    return [round(bb[0] / w, 4), round(bb[1] / h, 4), round(bb[2] / w, 4), round(bb[3] / h, 4)]

def noise_mask(d):
    p = os.path.join(d, 'noise_a.png'), os.path.join(d, 'noise_b.png')
    if all(os.path.exists(x) for x in p):
        return mask(load(p[0]), load(p[1])).filter(ImageFilter.MaxFilter(5))
    return None

def calib(d):
    noise = noise_mask(d)
    out = {}
    for f in sorted(os.listdir(d)):
        if not f.endswith('.png') or f.startswith('base_') or f.startswith('noise') or f.startswith('m_') or f.startswith('all'):
            continue
        src = f[:-4]
        b = os.path.join(d, 'base_' + f)
        if not os.path.exists(b):
            continue
        m = mask(load(os.path.join(d, f)), load(b), noise)
        m.save(os.path.join(d, 'm_' + f))
        out[src] = {'box': bbox_frac(m), 'pixels': sum(1 for v in m.getdata() if v)}
    json.dump(out, open(os.path.join(d, 'calib.json'), 'w'), indent=1)
    for k, v in out.items():
        print('%-18s %s %d' % (k, v['box'], v['pixels']))

def check(d, cal, shots):
    C = json.load(open(cal))
    noise = noise_mask(d)
    bad = 0
    masks = {}
    for src in C:
        p = os.path.join(d, 'm_' + src + '.png')
        if os.path.exists(p) and C[src]['pixels'] > 20:
            masks[src] = Image.open(p).convert('L')
    for s in shots:
        img = load(os.path.join(d, s))
        base = load(os.path.join(d, 'base_all.png'))
        lit = mask(img, base, noise)
        shown = []
        for src, m in masks.items():
            both = ImageChops.multiply(lit, m)
            n = sum(1 for v in both.getdata() if v)
            if n >= 0.5 * C[src]['pixels']:
                shown.append(src)
        print('%s: showing %s' % (s, ', '.join(shown) or '-'))
        for i in range(len(shown)):
            for j in range(i + 1, len(shown)):
                a = masks[shown[i]].filter(ImageFilter.MaxFilter(7))
                b = masks[shown[j]].filter(ImageFilter.MaxFilter(7))
                n = sum(1 for v in ImageChops.multiply(a, b).getdata() if v)
                if n:
                    bad += 1
                    print('  OVERLAP %s x %s (%d px)' % (shown[i], shown[j], n))
    print('overlaps:', bad)
    return 1 if bad else 0

def sheet(d, cal, out):
    C = json.load(open(cal))
    base = load(os.path.join(d, 'base_all.png')) if os.path.exists(os.path.join(d, 'base_all.png')) else Image.new('RGB', (1024, 768))
    im = base.copy()
    dr = ImageDraw.Draw(im)
    w, h = im.size
    for k, v in C.items():
        if not v['box']:
            continue
        x0, y0, x1, y1 = v['box']
        col = (255, 80, 80) if not k.startswith('feel_') else (80, 255, 120)
        dr.rectangle([x0 * w, y0 * h, x1 * w, y1 * h], outline=col)
        dr.text((x0 * w + 2, y0 * h + 1), k, fill=col)
    im.save(out)

if __name__ == '__main__':
    if sys.argv[1] == 'calib':
        calib(sys.argv[2])
    elif sys.argv[1] == 'check':
        sys.exit(check(sys.argv[2], sys.argv[3], sys.argv[4:]))
    elif sys.argv[1] == 'sheet':
        sheet(sys.argv[2], sys.argv[3], sys.argv[4])
