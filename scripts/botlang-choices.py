#!/usr/bin/env python3
"""Writes the bots' language choices into every in-game dictionary (loner_*.txt):
GMS_GM_BOTLANG_V and GMS_GM_BOTLANG_OTHER_V are "Same as the app" / "English|Any" in that language
(GMS_GM_BOTLANG_SAME, GMS_GM_BOTLANG_ANY) followed by each language's own name, in the order of
ls_botlang.inc (gamemodes.sma builds the same list: setting_choices). Run it after adding a language
to ls_botlang.inc, then scripts/i18n-game-to-app.py.

    python3 scripts/botlang-choices.py [--check]
"""
import os, re, sys
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INC = os.path.join(ROOT, "plugins/scripting/include/ls_botlang.inc")
GAME = os.path.join(ROOT, "plugins/game/addons/amxmodx/data/lang")
src = open(INC, encoding="utf-8").read()
names = re.findall(r'"([^"]*)"', re.search(r"LS_LANG_NAME\[LS_LANGS\]\[\] = \{(.*?)\}", src, re.S).group(1))
check = "--check" in sys.argv
bad = 0
for f in sorted(os.listdir(GAME)):
    if not re.fullmatch(r"loner_\w+\.txt", f):
        continue
    p = os.path.join(GAME, f)
    lines = open(p, encoding="utf-8").read().split("\n")
    d = {l.split(" = ", 1)[0]: l.split(" = ", 1)[1] for l in lines if " = " in l}
    same = d.get("GMS_GM_BOTLANG_SAME") or (d.get("GMS_GM_BOTLANG_V", "").split("|")[0]) or "Same as the app"
    anyw = d.get("GMS_GM_BOTLANG_ANY") or (d.get("GMS_GM_BOTLANG_OTHER_V", "|").split("|")[1] if "|" in d.get("GMS_GM_BOTLANG_OTHER_V", "") else "") or "Any"
    want = {
        "GMS_GM_BOTLANG_SAME": same,
        "GMS_GM_BOTLANG_ANY": anyw,
        "GMS_GM_BOTLANG_V": "|".join([same] + names),
        "GMS_GM_BOTLANG_OTHER_V": "|".join([names[0], anyw] + names[1:]),
    }
    out, done = [], set()
    for l in lines:
        k = l.split(" = ", 1)[0] if " = " in l else None
        if k in want:
            if k not in done:
                out.append(f"{k} = {want[k]}")
                done.add(k)
            continue
        out.append(l)
        # (missing ones go after the setting they belong to)
        if k == "GMS_GM_BOTLANG" and "GMS_GM_BOTLANG_V" not in d:
            out.append(f"GMS_GM_BOTLANG_V = {want['GMS_GM_BOTLANG_V']}"); done.add("GMS_GM_BOTLANG_V")
        if k == "GMS_GM_BOTLANG_OTHER":
            for kk in ("GMS_GM_BOTLANG_OTHER_V", "GMS_GM_BOTLANG_SAME", "GMS_GM_BOTLANG_ANY"):
                if kk not in d:
                    out.append(f"{kk} = {want[kk]}"); done.add(kk)
    if "GMS_GM_BOTLANG" not in d:
        print(f"{f}: no GMS_GM_BOTLANG yet (the language's setting names), skipped")
        continue
    text = "\n".join(out)
    if text != "\n".join(lines):
        if check:
            print(f"{f}: out of date"); bad += 1
        else:
            open(p, "w", encoding="utf-8").write(text)
            print(f"{f}: written")
sys.exit(1 if bad else 0)
