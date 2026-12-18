#!/usr/bin/env python3
"""Check that every text key the app's code names has US English text (docs/TRANSLATING.md).

A key without English shows to players as the raw key ("editor:extras.dropItOnTheMap"), and
a merge that replaces a whole JSON object can drop keys without anyone noticing: this finds
them. It reads app/ui/src for literal keys:

  tr("ns:key" ...)  t("ns:key" ...)  <Trans k="ns:key" ...>   (a namespace named in the key)
  t("key" ...)  <Trans k="key" ...>   in a file whose only useT(...) is useT("ns")  (useT() is "common")

and looks each up in app/ui/src/locales/en/<ns>.json. A key counts when it, or a plural
form of it (key_one, key_other, key_ordinal_other ...), is there. Keys built at run time
(template strings, variables) can't be read and aren't checked.

  python3 scripts/i18n-keys-check.py        # list keys without English; exit 1 if any
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "app", "ui", "src")
EN = os.path.join(SRC, "locales", "en")

PLURAL = re.compile(r"(?:_ordinal)?_(zero|one|two|few|many|other)$")
# (a key: letters, digits, _ - . and one ns: prefix; no spaces, so plain strings like t("Save") that
#  aren't keys still get looked up but sentences don't match)
KEY = r"[A-Za-z0-9_][A-Za-z0-9_.\-]*"
CALL = r"""(?:\btr?\s*\(\s*|<Trans\b[^<>]*?\sk\s*=\s*\{?\s*)(["'])"""
QUALIFIED = re.compile(CALL + "(" + KEY + "):(" + KEY + r")\1")
PLAIN = re.compile(r"""(?:\bt\s*\(\s*|<Trans\b[^<>]*?\sk\s*=\s*\{?\s*)(["'])(""" + KEY + r""")\1""")
USE_T = re.compile(r"""\buseT\(\s*(?:(["'])([A-Za-z0-9_]+)\1)?\s*\)""")
# (strings first, so "https://..." isn't read as a comment)
COMMENT = re.compile(r"""("(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|`(?:\\.|[^`\\])*`)|//[^\n]*|/\*.*?\*/""", re.S)


def flat(d, pre=""):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from flat(v, f"{pre}{k}.")
        else:
            yield f"{pre}{k}"


def catalogs():
    out = {}
    for f in os.listdir(EN):
        if f.endswith(".json") and f != "_meta.json":
            with open(os.path.join(EN, f), encoding="utf-8") as fh:
                keys = set(flat(json.load(fh)))
            out[f[:-5]] = keys | {PLURAL.sub("", k) for k in keys}
    return out


def sources():
    for dirpath, dirs, files in os.walk(SRC):
        dirs[:] = [d for d in dirs if d != "locales"]
        for f in files:
            if f.endswith((".ts", ".tsx")) and not f.endswith(".d.ts"):
                yield os.path.join(dirpath, f)


def uses(text):
    """(namespace, key, offset) for every literal key in one file's code."""
    code = COMMENT.sub(lambda m: m.group(1) or re.sub(r"[^\n]", " ", m.group(0)), text)
    for m in QUALIFIED.finditer(code):
        yield m.group(2), m.group(3), m.start()
    spaces = {m.group(2) or "common" for m in USE_T.finditer(code)}
    if len(spaces) == 1:
        ns = spaces.pop()
        for m in PLAIN.finditer(code):
            yield ns, m.group(2), m.start()


def main():
    cats = catalogs()
    bad = []
    checked = 0
    for path in sorted(sources()):
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
        for ns, key, at in uses(text):
            if ns not in cats:
                # (not one of the app's namespaces: a "host:port"-like string, not a key)
                continue
            checked += 1
            if key not in cats[ns]:
                line = text.count("\n", 0, at) + 1
                bad.append(f"{os.path.relpath(path, ROOT)}:{line}: {ns}:{key}")
    for b in bad:
        print(b)
    print(f"{checked} literal key uses checked: " + (f"{len(bad)} without English text" if bad else "every one has English text"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
