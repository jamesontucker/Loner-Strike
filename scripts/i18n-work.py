#!/usr/bin/env python3
"""Helpers for a translation pass over scripts/i18n-delta.py's work files.

A work file W.json gets a translator's answer in W.out.json (or parts W.out.1.json,
W.out.2.json ... when it's too long for one write), then each validator's fixes in
W.v1.json and W.v2.json ({"fixes": {key: text or [lines]}, "themes": [...], "notes": "..."}).

  python3 scripts/i18n-work.py check W.json     # the answer (parts + fixes so far): every item
                                                # answered, placeholders/markup/|-choices/plural
                                                # forms kept, bot chat lines well formed
  python3 scripts/i18n-work.py view W.json      # key / English / translation (or "(missing)"): what
                                                # to translate, and what a validator reads
  python3 scripts/i18n-work.py view-out W.json  # the same with the translator's answer only (no
                                                # validator's fixes): for two independent validators
  python3 scripts/i18n-work.py final W.json     # write W.final.json (parts, then v1, then v2)
                                                # after a clean check; i18n-delta --apply reads it
"""
import glob
import importlib.util
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("i18ncheck", os.path.join(HERE, "i18n-check.py"))
C = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(C)
BC_PH = re.compile(r"\{\w+\}")


def stem(path):
    return path[:-5] if path.endswith(".json") else path


def answer(path, upto="v2"):
    """The merged answer: out parts, then v1 fixes, then v2 fixes (as far as upto)."""
    s = stem(path)
    out = {}
    parts = sorted(glob.glob(s + ".out.json") + glob.glob(s + ".out.*.json"))
    for p in parts:
        out.update(json.load(open(p, encoding="utf-8")))
    if upto == "out":
        return out
    for v in ("v1", "v2"):
        p = f"{s}.{v}.json"
        if os.path.exists(p):
            out.update(json.load(open(p, encoding="utf-8")).get("fixes", {}))
        if v == upto:
            break
    return out


def expected(item, layer):
    """{final key: English text} an item needs answered."""
    k = item["k"]
    if layer == "botchat":
        return {k: item["en"]}
    if item.get("plural"):
        en = item["en"]
        mid = "_ordinal_" if item["plural"] == "ordinal" else "_"
        out = {}
        for f in item["forms"]:
            src = en.get(f.lower()) or en.get("other") or next(iter(en.values()))
            out[f"{k}{mid}{f}"] = src
        return out
    return {k: item["en"]}


def check(path, quiet=False):
    w = json.load(open(path, encoding="utf-8"))
    layer, ans = w["layer"], answer(path)
    rx = C.GAME_MARKS if layer == "game" else C.APP_MARKS
    problems, warns, want = [], [], {}
    for it in w["items"]:
        exp = expected(it, layer)
        want.update(exp)
        for key, src in exp.items():
            if key not in ans:
                problems.append(f"{key}: not answered")
                continue
            v = ans[key]
            if layer == "botchat":
                problems += [f"{key}: {p}" for p in check_botchat(it, v)]
                want_n = len(it.get("add") or it["en"])
                if isinstance(v, list) and len(v) * 2 < want_n:
                    problems.append(f"{key}: {len(v)} lines for {want_n} English ones (write about as many)")
                continue
            if isinstance(src, list):  # (a list of chat lines: any number of them, each a string)
                if not isinstance(v, list) or not v or not all(isinstance(x, str) and x for x in v):
                    problems.append(f"{key}: English is a list of lines; answer a list of strings")
                continue
            if not isinstance(v, str):
                problems.append(f"{key}: not a string")
                continue
            if v == "" and src != "":
                problems.append(f"{key}: empty")
            if it.get("plural"):
                allowed = set().union(*(C.marks(rx, f) for f in it["en"].values()))
                needed = set.intersection(*(set(C.marks(rx, f)) for f in it["en"].values())) - {"{{count}}", "%d"}
                mine = set(C.marks(rx, v))
                if not mine <= allowed | {"{{count}}"} or not needed <= mine:
                    problems.append(f"{key}: marks {sorted(mine)}, English's forms have {sorted(allowed)}")
            elif len(src.strip()) > 1 and C.marks(rx, src) != C.marks(rx, v):
                problems.append(f"{key}: marks {C.marks(rx, v)}, English has {C.marks(rx, src)}")
            if "|" in src and len(src.strip()) > 1 and src.count("|") != v.count("|"):
                problems.append(f"{key}: {v.count('|') + 1} |-choices, English has {src.count('|') + 1}")
            if "\n" in v and "\n" not in src:
                problems.append(f"{key}: has a line break English doesn't")
            if layer == "game" and len(v.encode()) > max(190, len(src.encode()) * 2):
                warns.append(f"{key}: {len(v.encode())} bytes (chat stops at ~190)")
    extra = [k for k in ans if k not in want]
    if extra:
        problems.append(f"keys no item asks for: {extra[:8]}{' ...' if len(extra) > 8 else ''} ({len(extra)})")
    if not quiet:
        for p in problems:
            print("PROBLEM", p)
        for x in warns[:20]:
            print("warn", x)
        print(f"{os.path.basename(path)}: {len(want)} keys, {len([k for k in want if k in ans])} answered, {len(problems)} problems")
    return problems


def check_botchat(it, lines):
    out = []
    if not isinstance(lines, list) or not lines:
        return ["not a non-empty list of lines"]
    en_lines = it["en"]
    en_ph = set(BC_PH.findall(" ".join(en_lines)))
    en_tags = {l.rsplit(">", 1)[1].strip() for l in en_lines if ">" in l.split("|", 1)[-1]}
    for l in lines:
        if not isinstance(l, str) or "|" not in l:
            out.append(f"line without 'cond|': {l!r}")
            continue
        cond, text = l.split("|", 1)
        if "|" in re.sub(r"\{[^{}]*\}", "", text):
            out.append(f"a | outside {{a|b}} choices in {l!r}")
        if text.count("{") != text.count("}"):
            out.append(f"unbalanced braces in {l!r}")
        if len(text) > 100 or len(text.encode()) > 180:
            out.append(f"over 100 characters / 180 bytes: {l!r}")
        bad = set(BC_PH.findall(text)) - en_ph
        if bad:
            out.append(f"placeholders English's section doesn't use {sorted(bad)}: {l!r}")
        if ">" in text:
            tag = text.rsplit(">", 1)[1].strip()
            if tag not in en_tags or text.count(">") > 1:
                out.append(f"'>' must only end a line with one of English's reply tags {sorted(en_tags)}: {l!r}")
    return out


def view(path, upto="v2"):
    w = json.load(open(path, encoding="utf-8"))
    layer, ans = w["layer"], answer(path, upto)
    print(f"# {w['lang']} {layer}: key <TAB> English <TAB> translation")
    for it in w["items"]:
        if layer == "botchat":
            kind = "STALE: English lines added since; answer only the lines to add" if "add" in it else "MISSING: answer the whole section"
            print(f"## {it['k']}  [{kind}]" + (f"  ({it.get('note')})" if it.get("note") else ""))
            if "add" in it:
                print("   language's current lines: " + " / ".join(it["cur"]))
            for l in (it["add"] if "add" in it else it["en"]):
                print("EN " + l)
            for l in ans.get(it["k"], ["(missing)"]):
                print("XX " + l)
            continue
        stale = ""
        if "cur" in it:
            stale = f"\t[English changed; was: {json.dumps(it.get('was'), ensure_ascii=False)}; old translation: {json.dumps(it.get('cur'), ensure_ascii=False)}]"
        for key, src in expected(it, layer).items():
            src = json.dumps(src, ensure_ascii=False) if isinstance(src, list) else src
            got = ans.get(key, "(missing)")
            got = json.dumps(got, ensure_ascii=False) if isinstance(got, list) else got
            print(f"{key}\t{src}\t{got}{stale}")
            stale = ""


def final(path):
    probs = check(path, quiet=True)
    if probs:
        check(path)
        return 1
    json.dump(answer(path), open(stem(path) + ".final.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("final:", stem(path) + ".final.json")
    return 0


def main(argv):
    if len(argv) < 2 or argv[0] not in ("check", "view", "view-out", "final"):
        print(__doc__)
        return 2
    rc = 0
    for p in argv[1:]:
        if argv[0] == "check":
            rc |= 1 if check(p) else 0
        elif argv[0] == "view":
            view(p)
        elif argv[0] == "view-out":
            view(p, "out")
        else:
            rc |= final(p)
    return rc


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
