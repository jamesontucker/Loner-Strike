#!/usr/bin/env python3
"""Write the app's catalog of mode setting names from the game's dictionary.

The Rules page shows the Game Mode Menu's settings (gamemodes.sma's SETTINGS table: a name
and "|"-separated choice labels per cvar). Their translations live in one place, the in-game
dictionary, as GMS_<CVAR> (the name) and GMS_<CVAR>_V (the choices), so translators write
them once. This copies them into the app:

  plugins/game/addons/amxmodx/data/lang/loner_<amxx>.txt
    -> app/ui/src/locales/<lang>/modeSettings.json

  { "<cvar>": { "name": "Bot chatter", "options": { "0": "Normal", "1": "Minimal", ... } } }

<lang> is the locale folder whose _meta.json has that "amxx" code (or the same name);
English comes from loner_en.txt. The options are numbered in the order of the setting's
values; a translation whose choices aren't as many as English's keeps only its name (as the
game does). The app shows these by cvar, with the text the game sends as the fallback.

  python3 scripts/i18n-game-to-app.py           # write the files
  python3 scripts/i18n-game-to-app.py --check   # exit 1 when a file is out of date

Never edit modeSettings.json by hand: translate the GMS_* lines in loner_<amxx>.txt and run
this again.
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APP = os.path.join(ROOT, "app", "ui", "src", "locales")
GAME = os.path.join(ROOT, "plugins", "game", "addons", "amxmodx", "data", "lang")
SMA = os.path.join(ROOT, "plugins", "scripting", "gamemodes.sma")
OUT = "modeSettings.json"


def dictionary(path):
    """KEY = text lines of an AMX Mod X dictionary (first section only)."""
    out = {}
    for line in open(path, encoding="utf-8-sig").read().splitlines():
        line = line.strip()
        if not line or line.startswith(";") or line.startswith("//") or line.startswith("["):
            continue
        if "=" in line:
            k, v = line.split("=", 1)
            out[k.strip()] = v.strip()
    return out


def folders():
    """amxx code -> app locale folder (en: en)."""
    out = {"en": "en"}
    for lang in sorted(os.listdir(APP)):
        meta = os.path.join(APP, lang, "_meta.json")
        if lang == "en" or not os.path.exists(meta):
            continue
        code = json.load(open(meta, encoding="utf-8")).get("amxx") or lang
        out[code] = lang
    return out


def catalog(words, english):
    """{cvar: {name, options}} for the GMS_* keys English has, in English's order."""
    out = {}
    for key, en in english.items():
        if not key.startswith("GMS_") or (key.endswith("_V") and key[:-2] in english):
            continue
        cvar = key[4:].lower()
        entry = {}
        if words.get(key):
            entry["name"] = words[key]
        en_v = english.get(f"{key}_V")
        v = words.get(f"{key}_V")
        if en_v and v and v.count("|") == en_v.count("|"):
            entry["options"] = {str(i): label.strip() for i, label in enumerate(v.split("|"))}
        if entry:
            out[cvar] = entry
    return out


def sma_rows():
    """gamemodes.sma's SETTINGS rows: cvar -> (name, labels)."""
    src = open(SMA, encoding="latin-1").read()
    start = src.find("new const SETTINGS[][SettingData] =")
    rows = {}
    for line in src[start:].splitlines()[2:]:
        line = line.strip()
        if line == "}":
            break
        if line.startswith("{"):
            q = line.split('"')[1::2]
            if len(q) >= 4:
                rows[q[0]] = (q[1], q[3].split("|") if "|" in q[3] else q[3].split())
    return rows


def main(argv):
    check = "--check" in argv
    problems = []
    english = dictionary(os.path.join(GAME, "loner_en.txt"))
    # the English dictionary must match the plugin's own table (its fallback text)
    rows = sma_rows()
    for cvar, (name, labels) in rows.items():
        key = f"GMS_{cvar.upper()}"
        if english.get(key) != name:
            problems.append(f"loner_en.txt {key} is {english.get(key)!r}, gamemodes.sma says {name!r}")
        if labels and f"{key}_V" in english and english[f"{key}_V"].split("|") != labels:
            problems.append(f"loner_en.txt {key}_V doesn't match gamemodes.sma's labels {labels}")
    to_app = folders()
    expected = {}
    for f in sorted(os.listdir(GAME)):
        m = re.fullmatch(r"loner_(\w+)\.txt", f)
        if not m:
            continue
        lang = to_app.get(m.group(1))
        if not lang:
            print(f"  {f}: no app locale has \"amxx\": \"{m.group(1)}\" in its _meta.json, skipped")
            continue
        expected[lang] = catalog(dictionary(os.path.join(GAME, f)), english)
    # a generated file whose dictionary is gone
    for lang in sorted(os.listdir(APP)):
        if os.path.exists(os.path.join(APP, lang, OUT)) and lang not in expected:
            problems.append(f"{lang}/{OUT} has no loner_*.txt behind it any more (delete it)")
    for lang, cat in expected.items():
        path = os.path.join(APP, lang, OUT)
        text = json.dumps(cat, indent=2, ensure_ascii=False) + "\n"
        old = open(path, encoding="utf-8").read() if os.path.exists(path) else None
        if old == text:
            continue
        if check:
            problems.append(f"{lang}/{OUT} is out of date: run python3 scripts/i18n-game-to-app.py")
        else:
            open(path, "w", encoding="utf-8").write(text)
            print(f"  wrote {lang}/{OUT} ({len(cat)} settings)")
    for p in problems:
        print("PROBLEM", p, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
