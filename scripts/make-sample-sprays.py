#!/usr/bin/env python3
"""Makes Loner-Strike's own sample bot sprays (plugins/game/sprites/lonerstrike/sprays/ls_*.spr).

Original drawings made here with Pillow (no third-party art): each is drawn big, then
scripts/make-spray.py turns it into a 64x64 oriented, alpha-tested sprite like the logo spray.
The app's Bots page names them (botsprays.rs SAMPLES). Run it again after changing a drawing:

    python3 scripts/make-sample-sprays.py
"""

import math
import os
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "plugins", "game", "sprites", "lonerstrike", "sprays")
S = 256


def outlined(img, w):
    """A dark edge around everything drawn (so it reads on any wall)."""
    from PIL import ImageFilter
    edge = img.getchannel("A").filter(ImageFilter.MaxFilter(w * 2 + 1))
    out = Image.new("RGBA", img.size, (0, 0, 0, 0))
    out.paste((20, 20, 20, 255), mask=edge)
    out.alpha_composite(img)
    return out


def canvas():
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    return img, ImageDraw.Draw(img)


def gg():
    img, d = canvas()
    font = ImageFont.load_default(size=150)
    for dx, dy, col in [(10, 10, (20, 20, 20, 255)), (0, 0, (255, 196, 0, 255))]:
        d.text((S / 2 + dx, S / 2 + dy), "GG", font=font, anchor="mm", fill=col, stroke_width=10, stroke_fill=(20, 20, 20, 255))
    # paint drips under the letters
    for x, n in [(70, 40), (120, 65), (180, 30)]:
        d.rounded_rectangle((x, 190, x + 12, 190 + n), radius=6, fill=(255, 196, 0, 255))
    return img


def skull():
    rows = [
        "....XXXXXXXX....",
        "..XXXXXXXXXXXX..",
        ".XXXXXXXXXXXXXX.",
        ".XXXXXXXXXXXXXX.",
        "XXX....XX....XXX",
        "XXX....XX....XXX",
        "XXX....XX....XXX",
        "XXXXXXXXXXXXXXXX",
        ".XXXXXX..XXXXXX.",
        "..XXXXXXXXXXXX..",
        "...XX.XX.XX.XX..",
        "...XXXXXXXXXXX..",
        "....XX.XX.XX....",
    ]
    img, d = canvas()
    cell = S // 16
    top = (S - len(rows) * cell) // 2
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c == "X":
                d.rectangle((x * cell, top + y * cell, x * cell + cell - 1, top + y * cell + cell - 1), fill=(235, 235, 225, 255))
    return outlined(img, 8)


def star():
    img, d = canvas()
    pts = []
    for i in range(10):
        r = 118 if i % 2 == 0 else 50
        a = -math.pi / 2 + i * math.pi / 5
        pts.append((S / 2 + r * math.cos(a), S / 2 + 8 + r * math.sin(a)))
    d.polygon(pts, fill=(255, 200, 40, 255), outline=(20, 20, 20, 255), width=8)
    return img


def crosshair():
    img, d = canvas()
    c = S / 2
    d.ellipse((24, 24, S - 24, S - 24), outline=(40, 220, 90, 255), width=16)
    for a, b in [((c - 8, 4), (c + 8, 90)), ((c - 8, S - 90), (c + 8, S - 4)), ((4, c - 8), (90, c + 8)), ((S - 90, c - 8), (S - 4, c + 8))]:
        d.rectangle((a, b), fill=(40, 220, 90, 255))
    d.ellipse((c - 14, c - 14, c + 14, c + 14), fill=(40, 220, 90, 255))
    return outlined(img, 6)


def heart():
    img, d = canvas()
    pts = []
    for k in range(200):
        t = 2 * math.pi * k / 200
        x = 16 * math.sin(t) ** 3
        y = 13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t)
        pts.append((S / 2 + x * 7, S / 2 - 10 - y * 7))
    d.polygon(pts, fill=(225, 30, 90, 255), outline=(20, 20, 20, 255), width=10)
    d.ellipse((70, 80, 100, 110), fill=(255, 170, 200, 255))
    return img


DRAWINGS = {"ls_gg": gg, "ls_skull": skull, "ls_star": star, "ls_crosshair": crosshair, "ls_heart": heart}


def main():
    os.makedirs(OUT, exist_ok=True)
    maker = os.path.join(ROOT, "scripts", "make-spray.py")
    with tempfile.TemporaryDirectory() as tmp:
        for name, draw in DRAWINGS.items():
            png = os.path.join(tmp, name + ".png")
            draw().save(png)
            subprocess.run([sys.executable, maker, png, os.path.join(OUT, name + ".spr")], check=True)


if __name__ == "__main__":
    main()
