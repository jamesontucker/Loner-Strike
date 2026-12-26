#!/usr/bin/env python3
"""Collect the app's translatable messages (Msg::new("key", "English") and
Msg::plural("key", "one", "other") in app/src-tauri/src)
into the panel's English catalog, app/ui/src/locales/en/server.json (docs/TRANSLATING.md).

  python3 scripts/i18n-rust.py           # rewrite server.json
  python3 scripts/i18n-rust.py --check   # exit 1 when server.json is out of date, or a key
                                         # is used twice with different English text

Keys are dotted ("phone.portBusy"); server.json nests them like the other namespaces.
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "app", "src-tauri", "src")
OUT = os.path.join(ROOT, "app", "ui", "src", "locales", "en", "server.json")
CALL = re.compile(r'Msg::new\(\s*"([A-Za-z0-9_.]+)"\s*,\s*"((?:[^"\\]|\\.)*)"\s*,?\s*\)', re.S)
# Msg::plural("key", "one form", "other form"): key_one and key_other
PLURAL = re.compile(r'Msg::plural\(\s*"([A-Za-z0-9_.]+)"\s*,\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"\s*,?\s*\)', re.S)


def unescape(s):
    s = re.sub(r"\\u\{([0-9a-fA-F]{1,6})\}", lambda m: chr(int(m.group(1), 16)), s)
    return s.replace('\\"', '"').replace("\\\\", "\\").replace("\\n", "\n")


def collect():
    found, problems = {}, []
    for d, dirs, files in os.walk(SRC):
        dirs[:] = [x for x in dirs if x not in ("target", "__pycache__")]
        for f in sorted(files):
            if not f.endswith(".rs") or f == "i18n.rs":
                continue
            path = os.path.join(d, f)
            text = open(path, encoding="utf-8").read()
            found_here = [(m, m.group(1), unescape(m.group(2))) for m in CALL.finditer(text)]
            for m in PLURAL.finditer(text):
                found_here.append((m, m.group(1) + "_one", unescape(m.group(2))))
                found_here.append((m, m.group(1) + "_other", unescape(m.group(3))))
            for m, key, en in found_here:
                where = f"{os.path.relpath(path, ROOT)}:{text.count(chr(10), 0, m.start()) + 1}"
                if key in found and found[key][0] != en:
                    problems.append(f"{where}: {key} already has other text ({found[key][1]})")
                found.setdefault(key, (en, where))
    tree = {}
    for key in sorted(found):
        at = tree
        *path, last = key.split(".")
        for p in path:
            at = at.setdefault(p, {})
            if not isinstance(at, dict):
                problems.append(f"{key}: {p} is both a message and a group")
                break
        else:
            at[last] = found[key][0]
    return tree, problems


def main():
    tree, problems = collect()
    text = json.dumps(tree, ensure_ascii=False, indent=2) + "\n"
    for p in problems:
        print(p, file=sys.stderr)
    if "--check" in sys.argv:
        current = open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        if current != text:
            print(f"{os.path.relpath(OUT, ROOT)} is out of date: run python3 scripts/i18n-rust.py", file=sys.stderr)
            return 1
        return 1 if problems else 0
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(text)
    print(f"wrote {os.path.relpath(OUT, ROOT)}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
