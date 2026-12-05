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

It also writes locales/<lang>/gameText.json: the built-in modes' names and descriptions and
add-ons' names and descriptions, which modes.ini / addons.ini hold in English and the
dictionary as GM_MODE_NAME_<ID>, GM_MODE_DESC_<ID>, GM_ADDON_NAME_<ID> and GM_ADDON_DESC_<ID>
(the game shows the descriptions and add-ons per player), and the built-in presets' names and
descriptions (presets.ini; GM_PRESET_NAME_<ID>, GM_PRESET_DESC_<ID>):

  { "modes": { "<id>": "description" }, "modeNames": { "<id>": "name" },
    "addons": { "<id>": { "name": ..., "desc": ... } }, "presets": { "<id>": { "name": ..., "desc": ... } } }

The app (gameText.ts) shows a translation only while the config's English is still the
dictionary's English, so a host's own wording stays as written.

Never edit modeSettings.json or gameText.json by hand: translate the GMS_* / GM_MODE_NAME_* /
GM_MODE_DESC_* / GM_ADDON_NAME_* / GM_ADDON_DESC_* / GM_PRESET_NAME_* / GM_PRESET_DESC_* lines in loner_<amxx>.txt and run this again.
"""
import shlex
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APP = os.path.join(ROOT, "app", "ui", "src", "locales")
GAME = os.path.join(ROOT, "plugins", "game", "addons", "amxmodx", "data", "lang")
SMA = os.path.join(ROOT, "plugins", "scripting", "gamemodes.sma")
OUT = "modeSettings.json"
OUT_TEXT = "gameText.json"
MODE_INC = os.path.join(ROOT, "plugins", "scripting", "include", "ls_modenames.inc")
CFG = os.path.join(ROOT, "plugins", "configs", "gamemodes")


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


def game_text(words, english):
    """{modes: {id: desc}, modeNames: {id: name}, addons: {id: {name, desc}}, presets: {id: {name, desc}}}
    for the keys English has."""
    modes, names, addons, presets = {}, {}, {}, {}
    for key in english:
        if not words.get(key):
            continue
        if key.startswith("GM_MODE_DESC_"):
            modes[key[len("GM_MODE_DESC_"):].lower()] = words[key]
        elif key.startswith("GM_MODE_NAME_"):
            names[key[len("GM_MODE_NAME_"):].lower()] = words[key]
        elif key.startswith("GM_ADDON_NAME_"):
            addons.setdefault(key[len("GM_ADDON_NAME_"):].lower(), {})["name"] = words[key]
        elif key.startswith("GM_ADDON_DESC_"):
            addons.setdefault(key[len("GM_ADDON_DESC_"):].lower(), {})["desc"] = words[key]
        elif key.startswith("GM_PRESET_NAME_"):
            presets.setdefault(key[len("GM_PRESET_NAME_"):].lower(), {})["name"] = words[key]
        elif key.startswith("GM_PRESET_DESC_"):
            presets.setdefault(key[len("GM_PRESET_DESC_"):].lower(), {})["desc"] = words[key]
    return {"modes": modes, "modeNames": names, "addons": addons, "presets": presets}


def ini_rows(name):
    """modes.ini / addons.ini / presets.ini rows as lists of fields."""
    rows = []
    for line in open(os.path.join(CFG, name), encoding="latin-1"):
        line = line.strip()
        if line and line[0] not in ";/":
            rows.append(shlex.split(line))
    return rows


def sma_rows():
    """gamemodes.sma's SETTINGS rows: cvar -> (name, labels)."""
    src = open(SMA, encoding="utf-8", errors="replace").read()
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
    # amx_language's choices live in LANG_LABELS ("@lang" in the table: too long for its row)
    for cvar, (name, labels) in rows.items():
        if labels == ["@lang"]:
            i = src.find("new const LANG_LABELS[] = ")
            rows[cvar] = (name, src[i:].split('"')[1].split("|"))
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
    # the dictionary's English must be the configs' own (the app compares them)
    for r in ini_rows("modes.ini"):
        key = f"GM_MODE_DESC_{r[0].upper()}"
        if len(r) > 2 and english.get(key) != r[2]:
            problems.append(f"loner_en.txt {key} is {english.get(key)!r}, modes.ini says {r[2]!r}")
        key = f"GM_MODE_NAME_{r[0].upper()}"
        if len(r) > 1 and english.get(key) != r[1]:
            problems.append(f"loner_en.txt {key} is {english.get(key)!r}, modes.ini says {r[1]!r}")
    for r in ini_rows("addons.ini"):
        for key, want in ((f"GM_ADDON_NAME_{r[0].upper()}", r[1]), (f"GM_ADDON_DESC_{r[0].upper()}", r[3] if len(r) > 3 else "")):
            if want and english.get(key) != want:
                problems.append(f"loner_en.txt {key} is {english.get(key)!r}, addons.ini says {want!r}")
    for r in ini_rows("presets.ini"):
        for key, want in ((f"GM_PRESET_NAME_{r[0].upper()}", r[1]), (f"GM_PRESET_DESC_{r[0].upper()}", r[2] if len(r) > 2 else "")):
            if want and english.get(key) != want:
                problems.append(f"loner_en.txt {key} is {english.get(key)!r}, presets.ini says {want!r}")
    to_app = folders()
    expected = {}
    texts = {}
    for f in sorted(os.listdir(GAME)):
        m = re.fullmatch(r"loner_(\w+)\.txt", f)
        if not m:
            continue
        lang = to_app.get(m.group(1))
        if not lang:
            print(f"  {f}: no app locale has \"amxx\": \"{m.group(1)}\" in its _meta.json, skipped")
            continue
        words = dictionary(os.path.join(GAME, f))
        expected[lang] = catalog(words, english)
        texts[lang] = game_text(words, english)
    # a generated file whose dictionary is gone
    for lang in sorted(os.listdir(APP)):
        if os.path.exists(os.path.join(APP, lang, OUT)) and lang not in expected:
            problems.append(f"{lang}/{OUT} has no loner_*.txt behind it any more (delete it)")
    files = [(lang, OUT, cat, f"{len(cat)} settings") for lang, cat in expected.items()]
    files += [(lang, OUT_TEXT, t, f"{len(t['modes'])} modes, {len(t['modeNames'])} mode names, {len(t['addons'])} add-ons, {len(t['presets'])} presets") for lang, t in texts.items()]
    for lang, out, cat, what in files:
        path = os.path.join(APP, lang, out)
        text = json.dumps(cat, indent=2, ensure_ascii=False) + "\n"
        old = open(path, encoding="utf-8").read() if os.path.exists(path) else None
        if old == text:
            continue
        if check:
            problems.append(f"{lang}/{out} is out of date: run python3 scripts/i18n-game-to-app.py")
        else:
            open(path, "w", encoding="utf-8").write(text)
            print(f"  wrote {lang}/{out} ({what})")
    # the plugins' copy of the built-in modes' English names (ls_mode_name translates a name only
    # while modes.ini still has it, so a host's own name stays as written)
    ids = [r[0] for r in ini_rows("modes.ini") if len(r) > 1 and english.get(f"GM_MODE_NAME_{r[0].upper()}") == r[1]]
    text = (
        "/* The built-in modes' English names, as modes.ini and loner_en.txt (GM_MODE_NAME_<ID>) have\n"
        " * them. Written by scripts/i18n-game-to-app.py: don't edit. ls_mode_name (ls_lang.inc) shows\n"
        " * a mode's name in the player's language only while modes.ini still has this English. */\n"
        "#if defined _ls_modenames_included\n  #endinput\n#endif\n#define _ls_modenames_included\n\n"
        "stock const LS_MODE_EN_ID[][] = {\n" + ",\n".join(f'\t"{i}"' for i in ids) + "\n};\n"
        "stock const LS_MODE_EN_NAME[][] = {\n" + ",\n".join(f'\t"{english[f"GM_MODE_NAME_{i.upper()}"]}"' for i in ids) + "\n};\n"
    )
    old = open(MODE_INC, encoding="utf-8").read() if os.path.exists(MODE_INC) else None
    if old != text:
        if check:
            problems.append("plugins/scripting/include/ls_modenames.inc is out of date: run python3 scripts/i18n-game-to-app.py")
        else:
            open(MODE_INC, "w", encoding="utf-8").write(text)
            print(f"  wrote ls_modenames.inc ({len(ids)} modes)")
    for p in problems:
        print("PROBLEM", p, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
