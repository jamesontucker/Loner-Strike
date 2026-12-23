#!/usr/bin/env python3
"""Check the translations against the US English source (docs/TRANSLATING.md).

App: app/ui/src/locales/<lang>/<namespace>.json against locales/en, and the Game Mode
Studio's nodes, locales/<lang>/studio/nodes.json, against locales/en/studio/nodes.json.
In game: plugins/game/addons/amxmodx/data/lang/loner_<code>.txt against loner_en.txt.

The app's modeSettings.json (mode setting names) is generated from the game's GMS_* lines,
so it's left out here; `python3 scripts/i18n-game-to-app.py --check` checks it.

For each language: how much is translated, keys English doesn't have (stale), and texts
whose {{placeholders}} / <tags> (app) or %s %d %n (game) differ from English's, which would
break at run time (a tag is markup when Trans reads it: <br/>, or <b>...</b> with its closing
tag; a lone <name> in an example command is text the translator may translate), or whose "|"-separated choices (GMS_*_V and the like) aren't as many as
English's. Plural forms (key_one, key_few ...; key_ordinal_two ...) count as their base key.
A one-character English value is a setting, not text (RC_PLACE "-": keep English's way);
a translation may set it to its own pattern (RC_PLACE "%d."), so it isn't compared.

  python3 scripts/i18n-check.py          # report; exit 1 on broken placeholders or bad files
  python3 scripts/i18n-check.py uk lv    # only these languages
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APP = os.path.join(ROOT, "app", "ui", "src", "locales")
GAME = os.path.join(ROOT, "plugins", "game", "addons", "amxmodx", "data", "lang")
# (app keys: key_one; game keys: KEY_ONE, picked by ls_pkey in ls_lang.inc)
PLURAL = re.compile(r"(?:_ordinal)?_(zero|one|two|few|many|other)$|_(ZERO|ONE|TWO|FEW|MANY|OTHER)$")
APP_MARKS = re.compile(r"\{\{\s*[\w.]+\s*\}\}|</?\w+\s*/?>")
GAME_MARKS = re.compile(r"%[-+#0]*\d*(?:\.\d+)?[sdifcxXLn%]|\^[0-9nt]")  # (no space flag: "+25% damage" is text)


def flat(d, pre=""):
    out = {}
    for k, v in d.items():
        if isinstance(v, dict):
            out.update(flat(v, f"{pre}{k}."))
        else:
            out[f"{pre}{k}"] = v
    return out


def base(key):
    return PLURAL.sub("", key)


def marks(rx, s):
    found = [m.strip() for m in rx.findall(s) if m.strip() != "%%"]
    if rx is APP_MARKS:
        # an opening tag without its closing tag ("/report <name> <what happened>") isn't
        # markup: Trans shows it as text
        found = [m for m in found if not re.fullmatch(r"<(\w+)>", m) or f"</{m[1:-1]}>" in s]
        found = [m for m in found if not re.fullmatch(r"</(\w+)>", m) or f"<{m[2:-1]}>" in s]
    return sorted(found)


def app_catalog(lang):
    d = os.path.join(APP, lang)
    out = {}
    for f in sorted(os.listdir(d)):
        # modeSettings.json is written from the game's dictionary (scripts/i18n-game-to-app.py):
        # it's counted there, under In game
        if not f.endswith(".json") or f in ("_meta.json", "modeSettings.json"):
            continue
        with open(os.path.join(d, f), encoding="utf-8") as fh:
            for k, v in flat(json.load(fh)).items():
                out[f"{f[:-5]}:{k}"] = v
    return out


def game_catalog(path):
    out = {}
    raw = open(path, "rb").read()
    if raw.startswith(b"\xef\xbb\xbf"):
        raise ValueError("starts with a byte order mark (AMX Mod X reads it as part of the first line)")
    for line in raw.decode("utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith(";") or line.startswith("//") or line.startswith("["):
            continue
        if "=" in line:
            k, v = line.split("=", 1)
            out[k.strip()] = v.strip()
    return out


def compare(name, en, other, rx, problems):
    en_bases = {base(k) for k in en}
    # (an empty value counts: a piece the language doesn't need)
    done = {base(k) for k in other if other[k] != "" or en.get(k) == ""} | {base(k) for k in other if other[k] == ""}
    stale = sorted(k for k in other if base(k) not in en_bases)
    groups = {}
    for f in en:
        if f != base(f):
            groups.setdefault(base(f), []).append(en[f])
    for k, v in other.items():
        src = en.get(k) or en.get(f"{base(k)}_other") or en.get(base(k))
        # (a list value is a set of chat lines, any number of them: nothing to compare)
        if src is None or not v or not isinstance(src, str) or not isinstance(v, str) or len(src.strip()) <= 1:
            continue
        forms = groups.get(base(k), [])
        if forms:
            # a plural: a form may leave out {{count}} ("one map") or add it (Ukrainian "one"
            # also covers 21, 31...), but it can't bring in anything English's forms don't
            # have, and must keep what every English form has besides the count
            allowed = set().union(*(marks(rx, f) for f in forms))
            needed = set.intersection(*(set(marks(rx, f)) for f in forms)) - {"{{count}}"}
            mine = set(marks(rx, v))
            if not mine <= allowed | {"{{count}}"} or not needed <= mine:
                problems.append(f"{name} {k}: {sorted(mine)} but English's forms have {sorted(allowed)}")
        elif marks(rx, src) != marks(rx, v):
            problems.append(f"{name} {k}: {marks(rx, v)} but English has {marks(rx, src)}")
        if "|" in src and src.count("|") != v.count("|"):
            problems.append(f"{name} {k}: {v.count('|') + 1} choices separated by | but English has {src.count('|') + 1}")
    have = len(done & en_bases)
    pct = 100 * have // max(1, len(en_bases))
    line = f"  {name:<10} {have:>5}/{len(en_bases):<5} {pct:>3}%"
    if stale:
        line += f"  ({len(stale)} not in English any more, e.g. {stale[0]})"
    print(line)


def amxx_of(langs):
    """The AMX Mod X codes of app languages (zh-CN -> cn), from their _meta.json."""
    out = set()
    for lang in langs:
        try:
            out.add(json.load(open(os.path.join(APP, lang, "_meta.json"), encoding="utf-8")).get("amxx", lang))
        except (OSError, ValueError):
            pass
    return out


def main(argv):
    # (flags like --check are the gate's habit, not language codes: a "--check" taken as one
    # checked no language at all and always passed)
    only = {a for a in argv if not a.startswith("-")}
    problems = []
    print("App (app/ui/src/locales):")
    en = app_catalog("en")
    for lang in sorted(os.listdir(APP)):
        if lang == "en" or not os.path.isdir(os.path.join(APP, lang)) or (only and lang not in only):
            continue
        meta_path = os.path.join(APP, lang, "_meta.json")
        try:
            json.load(open(meta_path, encoding="utf-8"))
        except (OSError, ValueError) as e:
            problems.append(f"{lang}: no readable _meta.json ({e})")
        try:
            compare(lang, en, app_catalog(lang), APP_MARKS, problems)
        except ValueError as e:
            problems.append(f"{lang}: {e}")
    # the Game Mode Studio's nodes: locales/<lang>/studio/nodes.json against the English
    # template scripts/i18n-studio-nodes.py writes
    nodes_en = os.path.join(APP, "en", "studio", "nodes.json")
    if os.path.exists(nodes_en):
        print("Studio nodes (locales/<lang>/studio/nodes.json):")
        en_nodes = flat(json.load(open(nodes_en, encoding="utf-8")))
        for lang in sorted(os.listdir(APP)):
            path = os.path.join(APP, lang, "studio", "nodes.json")
            if lang == "en" or not os.path.exists(path) or (only and lang not in only):
                continue
            try:
                compare(lang, en_nodes, flat(json.load(open(path, encoding="utf-8"))), APP_MARKS, problems)
            except ValueError as e:
                problems.append(f"{lang} studio/nodes.json: {e}")
    if os.path.isdir(GAME):
        print("In game (data/lang):")
        en_path = os.path.join(GAME, "loner_en.txt")
        en_game = game_catalog(en_path) if os.path.exists(en_path) else {}
        for f in sorted(os.listdir(GAME)):
            m = re.fullmatch(r"loner_(\w+)\.txt", f)
            if not m or m.group(1) == "en" or (only and m.group(1) not in only and m.group(1) not in amxx_of(only)):
                continue
            try:
                compare(m.group(1), en_game, game_catalog(os.path.join(GAME, f)), GAME_MARKS, problems)
            except (ValueError, UnicodeDecodeError) as e:
                problems.append(f"{f}: {e}")
    for p in problems:
        print("PROBLEM", p, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
