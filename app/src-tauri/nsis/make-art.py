#!/usr/bin/env python3
"""The Windows installer's pictures (tauri.conf.json: bundle > windows > nsis), made from the brand's own
files: the logo tile (app/brand/logo-square-512.png), the app icon (src-tauri/icons/icon.png) and the
wordmark's font (ui/public/fonts/counter-strike.ttf, as the app's sidebar shows "Loner-Strike").

  sidebar.bmp  164x314  the Welcome and Finish pages (the installer's and the uninstaller's)
  header.bmp   150x57   the top right of the other pages, on the window's white header

  python3 app/src-tauri/nsis/make-art.py      (needs Pillow; writes both next to this file)

NSIS wants 24-bit BMPs at exactly these sizes (bigger ones are squashed, not scaled).
"""
import os

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.dirname(os.path.dirname(HERE))
TILE = os.path.join(APP, "brand", "logo-square-512.png")
ICON = os.path.join(APP, "src-tauri", "icons", "icon.png")
FONT = os.path.join(APP, "ui", "public", "fonts", "counter-strike.ttf")

# the logo tile's own gradient (logo.svg: #2b3124 to #171a12), and the app's bone (styles.css --bone)
TOP, BOTTOM = (0x2B, 0x31, 0x24), (0x17, 0x1A, 0x12)
BONE = (0xD8, 0xDE, 0xD3)
SIGNAL = (0xD9, 0xCF, 0x8D)


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def fit_font(text, width, start):
    size = start
    while size > 6:
        f = ImageFont.truetype(FONT, size)
        if f.getbbox(text)[2] - f.getbbox(text)[0] <= width:
            return f
        size -= 1
    return ImageFont.truetype(FONT, size)


def centered(d, img_w, y, text, font, fill):
    l, t, r, b = font.getbbox(text)
    d.text(((img_w - (r - l)) / 2 - l, y - t), text, font=font, fill=fill)
    return y + (b - t)


def sidebar():
    w, h = 164, 314
    img = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(img)
    # the tile's gradient carries on down the whole strip
    for y in range(h):
        d.line([(0, y), (w, y)], fill=mix(TOP, BOTTOM, y / (h - 1)))
    # the logo tile, full width at the top (its top edge is the gradient's start: it blends in)
    tile = Image.open(TILE).convert("RGB").resize((w, w), Image.LANCZOS)
    # (its lower edge fades into the strip, not a hard line)
    mask = Image.new("L", (w, w), 255)
    md = ImageDraw.Draw(mask)
    for y in range(w - 24, w):
        md.line([(0, y), (w, y)], fill=round(255 * (w - y) / 24))
    img.paste(tile, (0, 0), mask)
    # the wordmark, as the app's sidebar shows it, and a thin signal line under it
    y = centered(d, w, 186, "Loner-Strike", fit_font("Loner-Strike", w - 20, 22), BONE)
    d.line([(w / 2 - 24, y + 12), (w / 2 + 24, y + 12)], fill=SIGNAL, width=2)
    img.save(os.path.join(HERE, "sidebar.bmp"))


def header():
    w, h = 150, 57
    img = Image.new("RGB", (w, h), (255, 255, 255))
    d = ImageDraw.Draw(img)
    # the app icon (its rounded tile, on the header's white) at the right, the wordmark beside it
    s = 45
    icon = Image.open(ICON).convert("RGBA").resize((s, s), Image.LANCZOS)
    img.paste(icon, (w - s - 4, (h - s) // 2), icon)
    font = fit_font("Loner-Strike", w - s - 14, 15)
    l, t, r, b = font.getbbox("Loner-Strike")
    d.text((w - s - 10 - (r - l) - l, (h - (b - t)) / 2 - t), "Loner-Strike", font=font, fill=TOP)
    img.save(os.path.join(HERE, "header.bmp"))


if __name__ == "__main__":
    sidebar()
    header()
    print("wrote sidebar.bmp and header.bmp")
