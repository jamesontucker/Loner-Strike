#!/usr/bin/env python3
"""Career HUD plan check from the server's side (ls_hudplan.inc), without a game window.

  hudsim.py <amxx log with [feelhud] lines>... [--res 800x600,1024x768,1920x1080] [--png out_dir]

gm_careerfeel logs every line it shows (+localinfo ls_feel_log 1): region, when, until, text.
This lays each one out the way the GoldSrc client lays out HUD text (a fixed ~13 px face, 20 px a
line, measured on a real client: see FONT) at each resolution, together with everything else that
can be on the screen at that moment:
  - the game's own text that can appear at any time (chat's 5 lines, the radar, hints at 0.65,
    the center print from 0.35, the kill feed when someone died in that window),
  - what the plugin waits for (admin say lines, host lines, the welcome, Quake sounds rows), from
    the "occupied" lines of the same log (it must never show over one of them),
  - its own other regions (two regions showing at once must not touch; one region never shows
    two things at once).
Exit 1 on any overlap. --png draws one picture per resolution with every box of the night.

What isn't measured on a real client yet is marked ASSUMED below (the visual check confirms it).
"""
import sys, re, os, json
from PIL import ImageFont, Image, ImageDraw

FONT = ImageFont.truetype('/System/Library/Fonts/Supplemental/Verdana.ttf', 13)
WSCALE = 169 / 165          # measured: "Rozkaz: Zostać w celach" = 169 px in game, 165 px here
LINE = 20                   # measured line step of HUD text (px)
GLYPH = 15                  # a line's ink height (px)
STEP = 0.036                # LSR_STEP
REG = {0: (-1.0, 0.115), 1: (-1.0, 0.235), 2: (-1.0, 0.555), 3: (0.015, 0.235)}
NAMES = {0: 'BANNER', 1: 'MATCH', 2: 'TOAST', 3: 'CORNER'}

def tw(s):
    return FONT.getlength(s) * WSCALE

def lines_rects(x, y, lines, W, H, step_px=LINE):
    out = []
    for i, s in enumerate(lines):
        if not s:
            continue
        w = tw(s)
        top = y * H + i * step_px
        left = (W - w) / 2 if x < 0 else x * W
        out.append((left, top, left + w, top + GLYPH))
    return out

def region_rects(r, lines, W, H):
    x, y = REG[r]
    if r == 3:   # the corner is one HUD message: lines LINE apart
        return lines_rects(x, y, lines, W, H)
    if r in (0, 1):   # two channel messages: the first line, then the rest from y + STEP (LINE apart)
        out = lines_rects(x, y, lines[:1], W, H)
        out += lines_rects(x, y + STEP, [l for l in lines[1:]], W, H)
        return out
    return lines_rects(x, y, lines, W, H, step_px=STEP * H)

def static_occupants(W, H):
    """What the game can draw at any moment (name, rects)."""
    occ = []
    occ.append(('radar', [(0, 0, 135, 135)]))                       # measured: fixed px
    L = 17.5 + (H - 768) * 0.0106                                    # measured at 768 and 1050
    top = H - (153 + (H - 768) * 0.067)
    occ.append(('chat', [(8, top + i * L, 8 + 0.62 * W, top + i * L + GLYPH) for i in range(5)]))
    occ.append(('hint', lines_rects(-1.0, 0.65, ['Press the BUY key to purchase items such as weapons, ammo and equipment.', 'Hint text line two of a long hint', 'line three'], W, H)))  # titles.txt -1 0.65
    occ.append(('centerprint', lines_rects(-1.0, 0.35, ['The bomb has been planted!', 'Counter-Terrorists Win!'], W, H)))  # ASSUMED: engine center print from 0.35
    occ.append(('hudrow', [(0, H - 42, W, H)]))                      # health, money, timer
    return occ

def feed_rects(W, H):
    return [(W - 10 - 300, 28 + i * 22, W - 10, 28 + i * 22 + 18) for i in range(5)]   # ASSUMED: up to 5 lines, 300 px

OCC_BOX = {   # LSO_BOX in ls_hudplan.inc (screen fractions)
    0: (0.10, 0.330, 0.90, 0.480), 1: (0.10, 0.640, 0.90, 0.780), 2: (0.20, 0.700, 0.80, 0.920), 3: (0.55, 0.000, 1.00, 0.250),
    4: (0.00, 0.150, 0.50, 0.850), 5: (0.04, 0.630, 0.85, 0.760), 6: (0.10, 0.180, 0.90, 0.320), 7: (0.10, 0.280, 0.90, 0.420),
    8: (0.10, 0.780, 0.90, 0.920), 9: (0.10, 0.290, 0.90, 0.380), 10: (0.10, 0.170, 0.90, 0.300), 11: (0.04, 0.240, 0.96, 0.560),
    12: (0.10, 0.290, 0.90, 0.340)}

def meet(a, b, pad=2):
    return a[0] < b[2] + pad and b[0] < a[2] + pad and a[1] < b[3] + pad and b[1] < a[3] + pad

def parse(paths):
    shows, occs, corners = [], [], []
    for p in paths:
        for l in open(p, encoding='latin-1'):
            m = re.search(r'\[feelhud\] show r=(\d) t=([\d.]+) until=([\d.]+) box=\S+ text=(.*)$', l)
            if m:
                shows.append(dict(r=int(m[1]), t=float(m[2]), u=float(m[3]), lines=m[4].rstrip('\r\n').split('|')))
                continue
            m = re.search(r'\[feelhud\] yield r=(\d) t=([\d.]+)', l)
            if m:
                for s in reversed(shows):
                    if s['r'] == int(m[1]):
                        s['u'] = min(s['u'], float(m[2]))
                        break
                continue
            m = re.search(r'\[feelhud\] occupied o=(\d+) p=(\d+) t=([\d.]+) until=([\d.]+)', l)
            if m:
                occs.append(dict(o=int(m[1]), p=int(m[2]), t=float(m[3]), u=float(m[4])))
                continue
            m = re.search(r'\[feelhud\] corner p=(\d+) t=([\d.]+) box=\S+ text=(.*)$', l)
            if m:
                corners.append(dict(t=float(m[2]), lines=m[3].rstrip('\r\n').split('^n')))
    return shows, occs, corners

def check(shows, occs, corners, res, outdir=None):
    bad = 0
    for W, H in res:
        stat = static_occupants(W, H)
        img = Image.new('RGB', (W, H), (40, 40, 40)) if outdir else None
        dr = ImageDraw.Draw(img) if img else None
        for name, rs in stat:
            for r in rs:
                dr and dr.rectangle(r, outline=(120, 120, 120))
        for i, s in enumerate(shows):
            rs = region_rects(s['r'], s['lines'], W, H)
            for r in rs:
                dr and dr.rectangle(r, outline=(80, 255, 120))
            # the game's own text
            for name, ors in stat:
                if any(meet(a, b) for a in rs for b in ors):
                    bad += 1
                    print('%dx%d OVERLAP %s "%s" x %s' % (W, H, NAMES[s['r']], s['lines'][0], name))
            # the kill feed, when someone died while it showed (or just before)
            if any(o['o'] == 3 and o['t'] < s['u'] and o['u'] > s['t'] for o in occs):
                if any(meet(a, b) for a in rs for b in feed_rects(W, H)):
                    bad += 1
                    print('%dx%d OVERLAP %s "%s" x kill feed' % (W, H, NAMES[s['r']], s['lines'][0]))
            # what it waits for: never active when it starts
            for o in occs:
                if o['o'] in (0, 1, 2, 3, 4) or not (o['t'] < s['u'] and s['t'] < o['u']):
                    continue
                bx = OCC_BOX[o['o']]
                b = (bx[0] * W, bx[1] * H, bx[2] * W, bx[3] * H)
                if any(meet(a, b) for a in rs):
                    bad += 1
                    print('%dx%d OVERLAP %s "%s" shown over occupant %d' % (W, H, NAMES[s['r']], s['lines'][0], o['o']))
            # its own regions
            for j, s2 in enumerate(shows):
                if j <= i or not (s2['t'] < s['u'] and s['t'] < s2['u']):
                    continue
                if s2['r'] == s['r']:
                    bad += 1
                    print('%dx%d SAME REGION twice at once: %s / %s' % (W, H, s['lines'][0], s2['lines'][0]))
                    continue
                rs2 = region_rects(s2['r'], s2['lines'], W, H)
                if any(meet(a, b) for a in rs for b in rs2):
                    bad += 1
                    print('%dx%d OVERLAP %s x %s' % (W, H, s['lines'][0], s2['lines'][0]))
        # the corner (only while alive and without a menu: not in the spectator bars or menus)
        for c in corners:
            rs = region_rects(3, c['lines'], W, H)
            for r in rs:
                dr and dr.rectangle(r, outline=(255, 200, 80))
            for name, ors in stat:
                if any(meet(a, b) for a in rs for b in ors):
                    bad += 1
                    print('%dx%d OVERLAP CORNER "%s" x %s' % (W, H, c['lines'][0], name))
            for s in shows:
                if s['t'] <= c['t'] < s['u'] and any(meet(a, b) for a in rs for b in region_rects(s['r'], s['lines'], W, H)):
                    bad += 1
                    print('%dx%d OVERLAP CORNER x %s' % (W, H, s['lines'][0]))
        if img:
            img.save(os.path.join(outdir, 'hudsim-%dx%d.png' % (W, H)))
    return bad

if __name__ == '__main__':
    args = sys.argv[1:]
    res = [(800, 600), (1024, 768), (1280, 960), (1680, 1050), (1920, 1080)]
    out = None
    if '--res' in args:
        i = args.index('--res'); res = [tuple(map(int, r.split('x'))) for r in args[i + 1].split(',')]; del args[i:i + 2]
    if '--png' in args:
        i = args.index('--png'); out = args[i + 1]; del args[i:i + 2]
    shows, occs, corners = parse(args)
    print('%d lines shown, %d occupants, %d corner texts' % (len(shows), len(occs), len(corners)))
    bad = check(shows, occs, corners, res, out)
    print('overlaps:', bad)
    sys.exit(1 if bad else 0)
