#!/usr/bin/env python3
"""The Game Mode Studio's node text, as a catalog translators can work on (docs/TRANSLATING.md).

The nodes themselves (app/ui/src/views/tools/studio/nodes.json and nodehelp.json, also read by
the app's compiler) stay in English and keyed by node id. This writes their shown text, by
id, to app/ui/src/locales/en/studio/nodes.json: the English source a language's
locales/<lang>/studio/nodes.json translates. The app never loads the English one (English
comes from the node files); the others load when the Studio opens (studio/nodeLang.ts).

  python3 scripts/i18n-studio-nodes.py           # rewrite the English template
  python3 scripts/i18n-studio-nodes.py --check   # exit 1 when it's out of date

Keys: a node id, pin id, setting id or choice value with a "." in it has it as "~" (the
translation tools split keys at dots): event.round_started -> event~round_started.
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
STUDIO = os.path.join(ROOT, "app", "ui", "src", "views", "tools", "studio")
OUT = os.path.join(ROOT, "app", "ui", "src", "locales", "en", "studio", "nodes.json")


def safe(k):
    return str(k).replace(".", "~")


def put(d, k, v):
    if isinstance(v, str) and v.strip():
        d[k] = v


def build():
    nodes = json.load(open(os.path.join(STUDIO, "nodes.json"), encoding="utf-8"))
    help_ = json.load(open(os.path.join(STUDIO, "nodehelp.json"), encoding="utf-8"))["help"]
    # (categories' names are in the studio catalog: studio:palette.category.*)
    out = {"pinTypes": {}, "nodes": {}}
    for t, meta in nodes["pinTypes"].items():
        put(out["pinTypes"], safe(t), meta.get("label", ""))
    for n in nodes["nodes"]:
        h = help_.get(n["type"], {})
        e = {}
        put(e, "title", n["title"])
        put(e, "help", n["help"])
        for f in ("more", "risk", "cost"):
            put(e, f, h.get(f, ""))
        if h.get("example"):
            put(e, "example", h["example"].get("caption", ""))
        pin_help = {(p["dir"], p["id"]): p.get("help", "") for p in h.get("pins", [])}
        for side, pins in (("in", n["inputs"]), ("out", n["outputs"])):
            got = {}
            for p in pins:
                one = {}
                put(one, "label", p.get("label", ""))
                put(one, "help", pin_help.get((side, p["id"]), ""))
                if one:
                    got[safe(p["id"])] = one
            if got:
                e[side] = got
        set_help = {s["id"]: s.get("help", "") for s in h.get("settings", [])}
        params = {}
        for p in n["params"]:
            one = {}
            put(one, "label", p.get("label", ""))
            put(one, "help", set_help.get(p["id"], ""))
            choices = {}
            for c in p.get("choices", []) or []:
                # a choice shown as its own value (a sound's path) has nothing to translate
                if len(c) > 1 and str(c[1]) != str(c[0]):
                    put(choices, safe(c[0]), str(c[1]))
            if choices:
                one["choices"] = choices
            if one:
                params[safe(p["id"])] = one
        if params:
            e["params"] = params
        presets = {}
        for i, pr in enumerate(n.get("presets", []) or []):
            put(presets, str(i), pr.get("title", ""))
        if presets:
            e["presets"] = presets
        out["nodes"][safe(n["type"])] = e
    return out


def main():
    text = json.dumps(build(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv:
        current = open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        if current != text:
            print(f"{os.path.relpath(OUT, ROOT)} is out of date: run python3 scripts/i18n-studio-nodes.py", file=sys.stderr)
            return 1
        return 0
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(text)
    print(f"wrote {os.path.relpath(OUT, ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
