#!/usr/bin/env python3
"""Find text in the wrong language in the translations (docs/TRANSLATING.md).

Several translators work at once, so a file can end up with another language's text or
English left in. For every translated string (app catalogs, Studio nodes, game files) this
flags:
  - English left in: the same text as English, or common English words in a sentence;
  - the wrong script: Chinese text without Chinese characters, Russian/Ukrainian without
    Cyrillic, Thai without Thai...; Simplified characters in Traditional Chinese (and back),
    Korean with Hanja, Japanese without kana, Arabic letters in Persian (and back);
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
    "ro": set("șță"),
    "cs": set("ěřů"),
    "hu": set("őű"),
    "lt": set("ėįų"),
    "az": set("ə"),
    "vi": set("ơưạảấầẩẫậắằẳẵặẹẻẽếềểễệỉịọỏốồổỗộớờởỡợụủứừửữựỳỵỷỹ"),
}
# letters a language uses itself, though another set above has them (Lithuanian ą ę ū, Azerbaijani
# ğ ı ş, Estonian and Vietnamese õ, Vietnamese ă ã, Croatian/Serbian/Polish ć, Slovak ľ ĺ...)
OWN = {
    "pl": LETTERS["pl"], "tr": LETTERS["tr"], "lv": LETTERS["lv"], "de": LETTERS["de"], "pt-BR": LETTERS["pt-BR"],
    "pt-PT": LETTERS["pt-BR"], "es": LETTERS["es"], "ro": LETTERS["ro"], "cs": LETTERS["cs"], "sk": set(),
    "hu": LETTERS["hu"], "lt": LETTERS["lt"] | set("ąęū"), "az": LETTERS["az"] | LETTERS["tr"],
    "vi": LETTERS["vi"] | set("ãõă"), "et": set("õ"), "hr": set("ć"), "sr": set("ć"), "fil": set("ñ"),
    "uz": set("ğ"),
}
# Cyrillic-script languages; letters each never uses (Russian ы э ъ ё in Ukrainian, и щ ъ in Belarusian...)
CYR_LANGS = {"ru", "uk", "bg", "kk", "mn", "be"}
NOT_IN = {
    "ru": set("іїєґўәғқңөұүһ"),
    "uk": set("ыэъёўәғқңөұүһ"),
    "be": set("ищъїєґәғқңөұүһ"),
    "bg": set("ыэёіїєґўәғқңөұүһ"),
    "mn": set("іїєґўәғқңұһ"),
    "kk": set("їєґў"),
}
CYR = re.compile(r"[Ѐ-ӿ]")
HAN = re.compile(r"[㐀-鿿]")
GREEK = re.compile(r"[Ͱ-Ͽἀ-῿]")
# Batch 2 and 3 (2026-12): languages in their own script, with the letters that script uses
SCRIPT = {
    "ka": ("Georgian", re.compile(r"[\u10A0-\u10FF\u1C90-\u1CBF\u2D00-\u2D2F]")),
    "hy": ("Armenian", re.compile(r"[\u0530-\u058F\uFB13-\uFB17]")),
    "zh-TW": ("Chinese characters", HAN),
    "ja": ("Japanese", re.compile(r"[\u3040-\u30FF\u3400-\u9FFF]")),
    "ko": ("Hangul", re.compile(r"[\uAC00-\uD7AF\u1100-\u11FF\u3130-\u318F]")),
    "th": ("Thai", re.compile(r"[\u0E00-\u0E7F]")),
    "hi": ("Devanagari", re.compile(r"[\u0900-\u097F]")),
    "fa": ("Persian script", re.compile(r"[\u0600-\u06FF\uFB50-\uFDFF]")),
    "ar": ("Arabic script", re.compile(r"[\u0600-\u06FF\uFB50-\uFDFF]")),
    "he": ("Hebrew", re.compile(r"[\u0590-\u05FF]")),
}
KANA = re.compile(r"[\u3040-\u30FF]")
HANGUL = SCRIPT["ko"][1]
# Simplified characters that have a different Traditional form (and the other way): the commonest
# in the app's text (settings, servers, bots, maps, kills...)
SIMPLIFIED = set("这说设们么门发个时会后过还进对开关机图东车为动战队网选线级认让应当从务页显种统视输无气长间览载枪弹击杀伤敌赢获胜启删创读该样边单处变层错误础")
TRADITIONAL = set("這說設們麼門發個時會後過還進對開關機圖東車為動戰隊網選線級認讓應當從務頁顯種統視輸無氣長間覽載槍彈擊殺傷敵贏獲勝啟刪創讀該樣邊單處變層錯誤礎")
# Persian writes ی ک (and پ چ ژ گ, which Arabic doesn't have); Arabic writes ي ك (and ة)
PERSIAN_ONLY = set("پچژگیک")
ARABIC_ONLY = set("يكة")
EASTERN_DIGITS = re.compile(r"[\u0660-\u0669\u06F0-\u06F9]")
# any script but Latin: in a Latin-script language it's someone else's text
NON_LATIN = re.compile(r"[\u0370-\u03FF\u0400-\u04FF\u0530-\u058F\u0590-\u05FF\u0600-\u06FF\u0900-\u097F\u0E00-\u0E7F\u10A0-\u10FF\u3040-\u30FF\u3400-\u9FFF\uAC00-\uD7AF]")
AMXX = {"uk": "ua", "pt-BR": "bp", "zh-CN": "cn", "cs": "cz", "pt-PT": "pt", "kk": "kz", "el": "gr", "fil": "tl", "zh-TW": "tw", "ja": "jp"}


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
    if lang == "zh-CN" and TRADITIONAL & set(plain):
        return f"Traditional characters ({''.join(sorted(TRADITIONAL & set(plain)))})"
    if lang in SCRIPT:
        name, rx = SCRIPT[lang]
        # (CJK and Thai have no spaces: a long run is one "word")
        if not rx.search(plain) and (len(words) >= 3 or len(plain.strip()) >= 16):
            return f"no {name}"
        if lang == "zh-TW" and SIMPLIFIED & set(plain):
            return f"Simplified characters ({''.join(sorted(SIMPLIFIED & set(plain)))})"
        if lang == "ja" and HANGUL.search(plain):
            return "Hangul in Japanese"
        if lang == "ja" and len(HAN.findall(plain)) >= 8 and not KANA.search(plain):
            return "no kana: Chinese?"
        if lang == "ko" and HAN.search(plain):
            return "Chinese characters in Korean"
        if lang == "fa" and ARABIC_ONLY & set(plain):
            return f"Arabic letters in Persian ({''.join(sorted(ARABIC_ONLY & set(plain)))}: write ی ک)"
        if lang == "ar" and PERSIAN_ONLY & set(plain):
            return f"Persian letters in Arabic ({''.join(sorted(PERSIAN_ONLY & set(plain)))})"
        if lang in ("fa", "ar") and EASTERN_DIGITS.search(plain):
            return "Eastern Arabic digits (the app writes 0-9: docs/i18n-glossary/<lang>.md)"
        others = [n for l, (n, r) in SCRIPT.items() if l != lang and r.search(plain) and r is not rx and not (lang in ("fa", "ar") and l in ("fa", "ar")) and not (lang == "ja" and l == "zh-TW")]
        if others and lang not in ("zh-TW",):
            return f"{others[0]} in {lang}"
        return None
    if lang in CYR_LANGS:
        if not CYR.search(plain) and len(words) >= 3:
            return "no Cyrillic"
        bad = NOT_IN.get(lang, set()) & set(plain.lower())
        if bad:
            return f"letters {lang} doesn't use ({''.join(sorted(bad))})"
        return None
    if lang == "el":
        if not GREEK.search(plain) and len(words) >= 3:
            return "no Greek"
        return None
    if lang != "zh-CN":
        own = OWN.get(lang, set())
        for other, letters in LETTERS.items():
            hit = (letters & set(plain.lower())) - own
            if other != lang and hit:
                return f"{other} letters ({''.join(sorted(hit))})"
        if NON_LATIN.search(plain):
            return "another script in a Latin-script language"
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
