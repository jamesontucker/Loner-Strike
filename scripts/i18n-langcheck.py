#!/usr/bin/env python3
"""Find text in the wrong language in the translations (docs/TRANSLATING.md).

Several translators work at once, so a file can end up with another language's text or
English left in. For every translated string (app catalogs, Studio nodes, game files) this
flags:
  - English left in: the same text as English, or common English words in a sentence;
  - the wrong script: Chinese text without Chinese characters, Russian/Ukrainian without
    Cyrillic;
  - another language's letters: Ukrainian і ї є ґ in Russian, Russian ы э ъ ё in Ukrainian,
    and letters only Polish, Turkish, Latvian, German or Portuguese/Spanish use, in another
    Latin-script language.
It's a heuristic: read each hit, some are names or deliberate English (CS terms).

  python3 scripts/i18n-langcheck.py              # all languages
  python3 scripts/i18n-langcheck.py uk ru        # some
  python3 scripts/i18n-langcheck.py --max 40     # hits shown per language (default 25)
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APP = os.path.join(ROOT, "app", "ui", "src", "locales")
GAME = os.path.join(ROOT, "plugins", "game", "addons", "amxmodx", "data", "lang")

MARKS = re.compile(r"\{\{[^}]*\}\}|<[^>]*>|%[-+#0]*\d*(?:\.\d+)?[sdifcxXLn]|\^[0-9nt]|\\[yrwd]|https?://\S+|`[^`]*`")
WORD = re.compile(r"[^\W\d_]+", re.U)
ENGLISH = {"the", "and", "with", "from", "this", "that", "your", "you", "is", "are", "was", "were", "it's",
           "isn't", "don't", "can't", "won't", "when", "which", "there", "their", "them", "have", "has",
           "into", "onto", "will", "would", "should", "could", "been", "only", "every", "here", "what"}
# letters that belong to one language family and are unlikely in the others
LETTERS = {
    "pl": set("łąęśźżćń"),
    "tr": set("ğış"),
    "lv": set("āēīūķļņģ"),
    "de": set("ß"),
    "pt-BR": set("ãõ"),
    "es": set("ñ¿¡"),
}
# languages where a letter of another set is normal (Turkish and German share ö ü; Latvian
# and Polish/Czech share š ž č... not in the sets above)
CYR = re.compile(r"[Ѐ-ӿ]")
HAN = re.compile(r"[㐀-鿿]")
UK_ONLY = set("іїєґІЇЄҐ")
RU_ONLY = set("ыэъёЫЭЪЁ")
AMXX = {"uk": "ua", "pt-BR": "bp", "zh-CN": "cn"}


def flat(d, pre=""):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from flat(v, f"{pre}{k}.")
        elif isinstance(v, str):
            yield f"{pre}{k}", v


def app_strings(lang):
    out = {}
    d = os.path.join(APP, lang)
    for f in sorted(os.listdir(d)):
        if f.endswith(".json") and f != "_meta.json":
            out.update({f"{f[:-5]}:{k}": v for k, v in flat(json.load(open(os.path.join(d, f), encoding="utf-8")))})
    nodes = os.path.join(d, "studio", "nodes.json")
    if os.path.exists(nodes):
        out.update({f"nodes:{k}": v for k, v in flat(json.load(open(nodes, encoding="utf-8")))})
    return out


def game_strings(code):
    path = os.path.join(GAME, f"loner_{code}.txt")
    out = {}
    if os.path.exists(path):
        for line in open(path, encoding="utf-8"):
            if "=" in line and not line.startswith("["):
                k, v = line.split("=", 1)
                out[f"game:{k.strip()}"] = v.strip()
    return out


def problems(lang, text, en):
    plain = MARKS.sub(" ", text)
    words = WORD.findall(plain)
    if len(words) < 2 and len(plain.strip()) < 12:
        return None
    if en is not None and text == en and len(words) >= 3:
        return "same as English"
    lower = [w.lower() for w in words]
    eng = [w for w in lower if w in ENGLISH and not (lang == "de" and w in ("was", "will", "here"))]
    if len(eng) >= 2 and len(eng) * 5 >= len(lower):
        return f"English words: {' '.join(sorted(set(eng)))}"
    if lang == "zh-CN" and not HAN.search(plain) and len(words) >= 3:
        return "no Chinese characters"
    if lang in ("ru", "uk") and not CYR.search(plain) and len(words) >= 3:
        return "no Cyrillic"
    if lang == "ru" and UK_ONLY & set(plain):
        return "Ukrainian letters in Russian"
    if lang == "uk" and RU_ONLY & set(plain):
        return "Russian letters in Ukrainian"
    if lang not in ("ru", "uk", "zh-CN"):
        for other, letters in LETTERS.items():
            if other != lang and letters & set(plain.lower()):
                # Turkish ş also in nothing else we have; Latvian/Polish share none above
                return f"{other} letters ({''.join(sorted(letters & set(plain.lower())))})"
        if CYR.search(plain) or HAN.search(plain):
            return "Cyrillic or Chinese in a Latin-script language"
    return None


def main(argv):
    show = 25
    if "--max" in argv:
        i = argv.index("--max")
        show = int(argv[i + 1])
        argv = argv[:i] + argv[i + 2:]
    en = app_strings("en")
    en.update(game_strings("en"))
    langs = argv or sorted(l for l in os.listdir(APP) if l != "en" and os.path.isdir(os.path.join(APP, l)))
    total = 0
    for lang in langs:
        strings = app_strings(lang)
        strings.update(game_strings(AMXX.get(lang, lang)))
        hits = [(k, why, v) for k, v in strings.items() if (why := problems(lang, v, en.get(k)))]
        total += len(hits)
        print(f"{lang}: {len(hits)} to look at")
        for k, why, v in hits[:show]:
            print(f"  {k}  [{why}]  {v[:110]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
