#!/usr/bin/env python3
"""Checks the in-game help pages (plugins/configs/gamemodes/help/<lang>/<page>.txt).

gamemodes.sma shows a page as an HTML MOTD: its text, HTML-escaped, inside a fixed head and
tail (HELP_HEAD / HELP_TAIL below, the same as in the plugin). The game's MOTD holds about
1536 bytes and the plugin's buffer 1536 cells, so every page, put together like that, must
stay under LIMIT bytes in every language (Cyrillic and Chinese letters are 2-3 bytes each).

Also: every language has exactly English's pages, the files are UTF-8 without a byte order
mark, and the plugin's mode-to-page table names only pages that exist.

  python3 scripts/help-pages-check.py        # exit 1 on a problem
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HELP = os.path.join(ROOT, "plugins", "configs", "gamemodes", "help")
PLUGIN = os.path.join(ROOT, "plugins", "scripting", "gamemodes.sma")
LIMIT = 1400  # well under the MOTD's ~1536, so a line added later still fits

# keep in step with gamemodes.sma's HELP_HEAD / HELP_TAIL
HELP_HEAD = ("<html><head><meta charset=\"utf-8\"><style>body{background:#2C3124;color:#E9E3CF;margin:12px 16px}"
             "pre{font:14px/1.35 Consolas,'Courier New',monospace;white-space:pre-wrap}</style></head><body><pre>")
HELP_TAIL = "</pre></body></html>"


def shown_bytes(text: str) -> int:
    esc = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    return len((HELP_HEAD + esc + HELP_TAIL).encode("utf-8"))


def main() -> int:
    problems = []
    src = open(PLUGIN, encoding="utf-8").read()
    for name, text in (("HELP_HEAD", HELP_HEAD), ("HELP_TAIL", HELP_TAIL)):
        m = re.search(rf'#define {name}\s+"((?:[^"\\^]|\^.)*)"', src)
        pawn = m.group(1).replace('^"', '"') if m else None
        if pawn != text:
            problems.append(f"{name} in gamemodes.sma differs from this script's")
    en = sorted(f for f in os.listdir(os.path.join(HELP, "en")) if f.endswith(".txt"))
    for page in re.findall(r'\{ "[a-z0-9_]+", "([a-z0-9_]+)" \}', src.split("new const HELP_PAGES", 1)[-1].split("\n}\n", 1)[0] if "new const HELP_PAGES" in src else ""):
        if f"{page}.txt" not in en:
            problems.append(f"HELP_PAGES names {page}, which has no help/en/{page}.txt")
    worst = {}
    for lang in sorted(os.listdir(HELP)):
        d = os.path.join(HELP, lang)
        if not os.path.isdir(d):
            continue
        have = sorted(f for f in os.listdir(d) if f.endswith(".txt"))
        for f in sorted(set(en) - set(have)):
            problems.append(f"{lang}: no {f}")
        for f in sorted(set(have) - set(en)):
            problems.append(f"{lang}: {f} isn't one of English's pages")
        for f in have:
            raw = open(os.path.join(d, f), "rb").read()
            if raw.startswith(b"\xef\xbb\xbf"):
                problems.append(f"{lang}/{f}: byte order mark")
            try:
                text = raw.decode("utf-8")
            except UnicodeDecodeError:
                problems.append(f"{lang}/{f}: not UTF-8")
                continue
            n = shown_bytes(text)
            if n > LIMIT:
                problems.append(f"{lang}/{f}: {n} bytes shown, over {LIMIT}")
            if n > worst.get(lang, ("", 0))[1]:
                worst[lang] = (f, n)
    for lang, (f, n) in sorted(worst.items()):
        print(f"  {lang:4} largest {f:16} {n:5} bytes")
    for p in problems:
        print("PROBLEM", p)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
