#!/usr/bin/env python3
"""What each language is missing, and what's stale, against the US English source.

Missing: a key (or bot chat section) English has and the language doesn't.
Stale: the language has it, but English's text changed since the language's text was
written. "Since" comes from git: for each translated key, the oldest commit of the unbroken
run in which the language's file has today's text is when it was written, and English in
that same commit's tree is what it was written from. When scripts/i18n-sync.json names a
later commit for that layer and language ("checked against English as of this commit"),
English there counts instead. So a stale key whose translation was checked and kept
doesn't come back after a --mark-synced.

Layers:
  app     app/ui/src/locales/<lang>/<ns>.json (not server.json; not modeSettings.json or
          gameText.json, which scripts/i18n-game-to-app.py writes)
  rust    locales/<lang>/server.json (the backend's Msg::new texts, scripts/i18n-rust.py)
  nodes   locales/<lang>/studio/nodes.json (the Game Mode Studio's node catalog)
  game    plugins/game/addons/amxmodx/data/lang/loner_<amxx>.txt (for a language whose
          _meta.json says "gameText": "none", only the keys the app reads: GMS_*, GM_MODE_*,
          GM_ADDON_*, GM_PRESET_*)
  botchat plugins/configs/gamemodes/botchat/<lang>/<file> per English botchat*.ini section
          (missing: whole sections; stale: English lines added to a section since)

  python3 scripts/i18n-delta.py [langs]                    # counts per layer and language
  python3 scripts/i18n-delta.py --export DIR [--size N] [--layers app,rust] [langs]
      # work files DIR/<lang>/<layer>-NN.json (about N characters of English each, 50000)
  python3 scripts/i18n-delta.py --apply DIR [langs]        # merge DIR/<lang>/*.final.json
      # (scripts/i18n-work.py: check an answer, show it to a validator, write the .final.json)
  python3 scripts/i18n-delta.py --mark-synced [--layers ...] [langs]
      # record HEAD as "checked against English" (refused while anything's missing or stale)

A work file: {"lang", "layer", "forms": [cardinal plural forms], "ordinal": [...],
"items": [{"k": key, "en": text or {form: text} for a plural, "was": English it was
translated from, "cur": the current translation (stale items only)}]}. Its answer,
<name>.out.json, is {final key: text}: a plural's base key with each form ("x_one",
"x_few"...; game: "X_ONE"). For botchat items k is "<file>#<section>", "en" is the English
lines ("cond|text"), "cur" the language's lines (stale) and "add" the English lines added
since; the answer is {k: ["cond|text", ...]}: the whole section (missing) or the lines to
add (stale).
"""
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APP_REL = "app/ui/src/locales"
GAME_REL = "plugins/game/addons/amxmodx/data/lang"
BC_REL = "plugins/configs/gamemodes"
SYNC = os.path.join(ROOT, "scripts", "i18n-sync.json")
GENERATED = {"_meta.json", "modeSettings.json", "gameText.json"}
APP_READ = re.compile(r"^(GMS_|GM_MODE_|GM_ADDON_|GM_PRESET_)")
FORMS = ["zero", "one", "two", "few", "many", "other"]
SUFFIX = re.compile(r"^(.*?)(_ordinal)?_(zero|one|two|few|many|other)$", re.I)
LAYERS = ["app", "rust", "nodes", "game", "botchat"]


def git(*args, ok_fail=False):
    r = subprocess.run(["git", "-C", ROOT, *args], capture_output=True)
    if r.returncode and not ok_fail:
        raise RuntimeError(f"git {' '.join(args)}: {r.stderr.decode(errors='replace')}")
    return r.stdout.decode("utf-8", errors="replace") if not r.returncode else None


# ---- reading the formats ---------------------------------------------------------------

def flat(d, pre=""):
    out = {}
    for k, v in d.items():
        if isinstance(v, dict):
            out.update(flat(v, f"{pre}{k}."))
        else:
            out[f"{pre}{k}"] = v
    return out


def parse_json(text):
    return flat(json.loads(text)) if text else {}


def parse_game(text):
    out = {}
    for line in (text or "").lstrip("﻿").splitlines():
        line = line.strip()
        if not line or line[0] in ";[" or line.startswith("//"):
            continue
        if "=" in line:
            k, v = line.split("=", 1)
            out[k.strip()] = v.strip()
    return out


def parse_botchat(text):
    """{section: [lines]} (a section appearing twice is merged), lines as "cond|text"."""
    out, sec = {}, None
    for raw in (text or "").splitlines():
        t = raw.strip()
        if not t or t.startswith(";") or t.startswith("//"):
            continue
        if t.startswith("[") and "]" in t:
            sec = t[1:t.index("]")].strip()
            out.setdefault(sec, [])
        elif sec is not None:
            out[sec].append(t)
    return out


def read(path):
    try:
        return open(os.path.join(ROOT, path), encoding="utf-8").read()
    except OSError:
        return None


_show = {}


def show(commit, path):
    if (commit, path) not in _show:
        _show[(commit, path)] = git("show", f"{commit}:{path}", ok_fail=True)
    return _show[(commit, path)]


# ---- languages ---------------------------------------------------------------------------

def languages():
    out = {}
    d = os.path.join(ROOT, APP_REL)
    for lang in sorted(os.listdir(d)):
        meta = os.path.join(d, lang, "_meta.json")
        if lang != "en" and os.path.exists(meta):
            out[lang] = json.load(open(meta, encoding="utf-8"))
    return out


def plural_forms(lang):
    """The cardinal and ordinal forms a language's files use (its convention), from its
    existing app catalogs; the CLDR set when it has none yet."""
    cldr = {  # Intl.PluralRules(lang).resolvedOptions().pluralCategories, cardinal / ordinal
        "de": "one other/other", "es": "one many other/other", "lv": "zero one other/other",
        "pl": "one few many other/other", "pt-BR": "one many other/other", "ru": "one few many other/other",
        "tr": "one other/other", "uk": "one few many other/few other", "zh-CN": "other/other",
        "ro": "one few other/one other", "bg": "one other/other", "sr": "one few other/other",
        "hr": "one few other/other", "cs": "one few many other/other", "sk": "one few many other/other",
        "hu": "one other/one other", "lt": "one few many other/other", "fr": "one many other/one other",
        "it": "one many other/many other", "pt-PT": "one many other/other", "kk": "one other/many other",
        "az": "one other/one few many other", "uz": "one other/other", "vi": "other/one other",
        "id": "other/other", "mn": "one other/other", "el": "one other/other", "nl": "one other/other",
        "sv": "one other/one other", "fi": "one other/other", "et": "one other/other",
        "be": "one few many other/few other", "fil": "one other/one other", "ms": "other/one other",
        "ka": "one other/one many other", "hy": "one other/one other", "zh-TW": "other/other",
        "ja": "other/other", "ko": "other/other", "th": "other/other", "hi": "one other/one two few many other",
        "fa": "one other/other", "ar": "zero one two few many other/other", "he": "one two other/other"}
    c, o = (s.split() for s in cldr.get(lang, "one other/other").split("/"))
    used = {}
    d = os.path.join(ROOT, APP_REL, lang)
    for f in os.listdir(d) if os.path.isdir(d) else []:
        if f.endswith(".json") and f not in GENERATED:
            for k in flat(json.load(open(os.path.join(d, f), encoding="utf-8"))):
                m = SUFFIX.match(k)
                if m and not m.group(2):
                    used[m.group(3)] = used.get(m.group(3), 0) + 1
    seen = [f for f in FORMS if used.get(f, 0) >= 50]
    card = seen if "other" in seen else c
    return [f for f in FORMS if f in card], [f for f in FORMS if f in o]


# ---- catalogs per layer --------------------------------------------------------------------

def plural_groups(en):
    """{base: (kind, {form: key})} for English's plural keys (a base with a _one / _ONE or
    _ordinal_ form and no plain key of its own: GMS_GM_BOTLANG_OTHER alone isn't one)."""
    groups = {}
    for k in en:
        m = SUFFIX.match(k)
        if m:
            groups.setdefault((m.group(1), bool(m.group(2))), {})[m.group(3).lower()] = k
    out = {}
    for (b, ordinal), forms in groups.items():
        if b in en:
            continue
        if ordinal or "one" in forms or len(forms) > 1:
            out[(b, ordinal)] = forms
    return out


class Layer:
    """One catalog file pair (English and a language) with git history."""

    def __init__(self, layer, en_path, lang_path, parse, lang, keyfilter=None):
        self.layer, self.en_path, self.lang_path, self.parse = layer, en_path, lang_path, parse
        self.lang = lang
        self.en = parse(read(en_path))
        if keyfilter:
            self.en = {k: v for k, v in self.en.items() if keyfilter(k)}
        self.cur = parse(read(lang_path))
        self.groups = plural_groups(self.en) if layer != "botchat" else {}
        self.in_group = {}
        for (b, o), forms in self.groups.items():
            for f, k in forms.items():
                self.in_group[k] = (b, o)

    def group_of_lang_key(self, k):
        m = SUFFIX.match(k)
        if m and (m.group(1), bool(m.group(2))) in self.groups:
            return (m.group(1), bool(m.group(2)))
        return None

    def en_for(self, k, en):
        """English text for a language key (a plural form -> English's _other)."""
        if k in en:
            return en[k]
        g = self.group_of_lang_key(k)
        if g:
            forms = self.groups[g]
            return en.get(forms.get("other") or next(iter(forms.values())))
        return None

    def units(self):
        """English's translation units: plain keys and plural groups, in English's order."""
        seen, out = set(), []
        for k in self.en:
            g = self.in_group.get(k)
            if g:
                if g not in seen:
                    seen.add(g)
                    out.append(("group", g))
            else:
                out.append(("key", k))
        return out


def written_commit(layer, keys):
    """{key: commit} where the language's text for each key was written (see the top)."""
    out = {}
    log = git("log", "--format=%H", "--topo-order", "--", layer.lang_path, ok_fail=True) or ""
    commits = log.split()
    if not commits:
        return {k: None for k in keys}
    head_text = show(commits[0], layer.lang_path)
    head = layer.parse(head_text) if head_text else {}
    open_ = set()
    for k in keys:
        if head.get(k) == layer.cur.get(k):
            open_.add(k)
            out[k] = commits[0]
        else:
            out[k] = "WORKTREE"
    for c in commits[1:]:
        if not open_:
            break
        text = show(c, layer.lang_path)
        old = layer.parse(text) if text else {}
        for k in list(open_):
            if old.get(k) == layer.cur.get(k):
                out[k] = c
            else:
                open_.discard(k)
    return out


_anc = {}


def is_ancestor(a, b):
    if (a, b) not in _anc:
        _anc[(a, b)] = subprocess.run(["git", "-C", ROOT, "merge-base", "--is-ancestor", a, b]).returncode == 0
    return _anc[(a, b)]


def sync_commit(layer, lang):
    try:
        s = json.load(open(SYNC, encoding="utf-8")).get(layer, {}).get(lang)
    except OSError:
        return None
    if s and git("cat-file", "-e", f"{s}^{{commit}}", ok_fail=True) is not None and is_ancestor(s, "HEAD"):
        return s
    return None


def delta_kv(layer, sync):
    """(missing units, stale units) for a key/value layer."""
    missing, stale = [], []
    units = layer.units()
    have = set(layer.cur)
    lang_keys = [k for k in layer.cur if k in layer.en or layer.group_of_lang_key(k)]
    when = written_commit(layer, lang_keys)
    en_at = {}

    def english_at(c):
        if c not in en_at:
            en_at[c] = layer.parse(show(c, layer.en_path)) if c not in (None, "WORKTREE") else layer.en
        return en_at[c]

    def seen(k):
        c = when.get(k)
        if c in (None, "WORKTREE"):
            return layer.en  # (uncommitted: written against today's English)
        if sync and is_ancestor(c, sync):
            c = sync
        return english_at(c)

    for kind, u in units:
        if kind == "key":
            if u not in have:
                missing.append(("key", u))
                continue
            was = seen(u).get(u)
            if was != layer.en[u]:
                stale.append(("key", u, was))
        else:
            b, o = u
            pre = f"{b}_ordinal_" if o else f"{b}_"
            mine = [k for k in layer.cur if k.startswith(pre) and k[len(pre):].lower() in FORMS]
            if not mine:
                missing.append(("group", u))
                continue
            forms = layer.groups[u]
            changed = None
            for k in mine:
                old_e = seen(k)
                for f, ek in forms.items():
                    if old_e.get(ek) != layer.en[ek]:
                        changed = {f: old_e.get(ek) for f, ek in forms.items()}
                        break
                if changed:
                    break
            if changed:
                stale.append(("group", u, changed))
    return missing, stale


def layers_of(lang, meta, want):
    out = []
    if "app" in want or "rust" in want:
        d = os.path.join(ROOT, APP_REL, "en")
        for f in sorted(os.listdir(d)):
            if not f.endswith(".json") or f in GENERATED:
                continue
            name = "rust" if f == "server.json" else "app"
            if name in want:
                out.append(Layer(name, f"{APP_REL}/en/{f}", f"{APP_REL}/{lang}/{f}", parse_json, lang))
    if "nodes" in want:
        out.append(Layer("nodes", f"{APP_REL}/en/studio/nodes.json", f"{APP_REL}/{lang}/studio/nodes.json", parse_json, lang))
    if "game" in want:
        code = meta.get("amxx", lang)
        filt = (lambda k: bool(APP_READ.match(k))) if meta.get("gameText") == "none" else None
        out.append(Layer("game", f"{GAME_REL}/loner_en.txt", f"{GAME_REL}/loner_{code}.txt", parse_game, lang, filt))
    return out


def botchat_files():
    d = os.path.join(ROOT, BC_REL)
    return sorted(f for f in os.listdir(d) if re.fullmatch(r"botchat(-[a-z]+)?\.ini", f))


def botchat_langs():
    d = os.path.join(ROOT, BC_REL, "botchat")
    return sorted(x for x in os.listdir(d) if os.path.isdir(os.path.join(d, x)))


def elder_jobs():
    """gm_botchat's English jobs for a 72-88 year old bot (style.ini's [_job_elder] replaces them)."""
    src = read("plugins/scripting/gm_botchat.sma") or ""
    m = re.search(r"static const ELDER\[\]\[\] = \{(.*?)\}", src, re.S)
    return ["*|" + x for x in re.findall(r'"([^"]*)"', m.group(1))] if m else []


def delta_botchat(lang, sync):
    """[(kind, file, section, extra)] kind "missing" or "stale" (extra: English lines added)."""
    out = []
    style = parse_botchat(read(f"{BC_REL}/botchat/{lang}/style.ini"))
    if "_job_elder" not in style and elder_jobs():
        out.append(("missing", "style.ini", "_job_elder", elder_jobs()))
    for f in botchat_files():
        en_path, lang_path = f"{BC_REL}/{f}", f"{BC_REL}/botchat/{lang}/{f}"
        en = parse_botchat(read(en_path))
        cur = parse_botchat(read(lang_path))
        log = (git("log", "--format=%H", "--topo-order", "--", lang_path, ok_fail=True) or "").split()
        snaps = [(c, parse_botchat(show(c, lang_path))) for c in log]
        for sec, lines in en.items():
            if not lines:
                continue
            if sec not in cur or not cur[sec]:
                out.append(("missing", f, sec, lines))
                continue
            when = None
            for c, s in snaps:
                if s.get(sec) == cur[sec]:
                    when = c
                else:
                    break
            if when is None:
                continue
            if sync and is_ancestor(when, sync):
                when = sync
            old = parse_botchat(show(when, en_path)).get(sec, [])
            added = [l for l in lines if l not in old]
            if added:
                out.append(("stale", f, sec, added))
    return out


# ---- commands --------------------------------------------------------------------------------

def report(langs, want):
    rows = {}
    for lang, meta in langs.items():
        for layer in layers_of(lang, meta, want):
            m, s = delta_kv(layer, sync_commit(layer.layer, lang))
            r = rows.setdefault((layer.layer, lang), [0, 0, 0])
            r[0] += len(m)
            r[1] += len(s)
            r[2] += sum(len(layer.en[u]) if k == "key" else len(layer.en[layer.groups[u].get("other", next(iter(layer.groups[u].values())))]) for k, u in m)
        if "botchat" in want and lang in botchat_langs():
            d = delta_botchat(lang, sync_commit("botchat", lang))
            r = rows.setdefault(("botchat", lang), [0, 0, 0])
            r[0] = sum(1 for x in d if x[0] == "missing")
            r[1] = sum(1 for x in d if x[0] == "stale")
            r[2] = sum(sum(len(l) for l in x[3]) for x in d)
    print(f"{'layer':<8} {'lang':<6} {'missing':>8} {'stale':>6} {'chars':>8}   (botchat: sections; stale = English lines added)")
    tot = {}
    for (layer, lang), (m, s, ch) in sorted(rows.items(), key=lambda x: (LAYERS.index(x[0][0]), x[0][1])):
        print(f"{layer:<8} {lang:<6} {m:>8} {s:>6} {ch:>8}")
        t = tot.setdefault(layer, [0, 0, 0])
        t[0] += m
        t[1] += s
        t[2] += ch
    for layer, (m, s, ch) in tot.items():
        print(f"TOTAL {layer:<8} missing {m}  stale {s}  English chars {ch}")
    return rows


def export(langs, want, out_dir, size):
    for lang, meta in langs.items():
        forms, ordinal = plural_forms(lang)
        d = os.path.join(out_dir, lang)
        os.makedirs(d, exist_ok=True)
        per_layer = {}
        for layer in layers_of(lang, meta, want):
            m, s = delta_kv(layer, sync_commit(layer.layer, lang))
            ns = os.path.basename(layer.en_path)[:-5] if layer.layer in ("app", "rust") else None
            items = []
            stale = {x[1]: x[2] for x in s}
            for kind, u in layer.units():
                if not (any(x == (kind, u) for x in m) or u in stale):
                    continue
                pre = f"{ns}:" if ns else ""
                if kind == "key":
                    it = {"k": pre + u, "en": layer.en[u]}
                    if u in stale:
                        it["was"], it["cur"] = stale[u], layer.cur.get(u)
                else:
                    b, o = u
                    fl = {f: layer.en[k] for f, k in layer.groups[u].items()}
                    it = {"k": pre + b, "plural": "ordinal" if o else "cardinal", "en": fl,
                          "forms": [f.upper() for f in (ordinal if o else forms)] if layer.layer == "game" else (ordinal if o else forms)}
                    if "zero" in fl and "zero" not in it["forms"] and "ZERO" not in it["forms"]:
                        it["forms"] = (["ZERO"] if layer.layer == "game" else ["zero"]) + it["forms"]
                    if u in stale:
                        p = f"{b}_ordinal_" if o else f"{b}_"
                        it["was"] = stale[u]
                        it["cur"] = {k[len(p):]: v for k, v in layer.cur.items() if k.startswith(p) and k[len(p):].lower() in FORMS}
                items.append(it)
            per_layer.setdefault(layer.layer, []).extend(items)
        if "botchat" in want and lang in botchat_langs():
            items = []
            cur_cache = {}
            for kind, f, sec, lines in delta_botchat(lang, sync_commit("botchat", lang)):
                if f == "style.ini":
                    items.append({"k": f"{f}#{sec}", "en": lines, "note": "style.ini: the made-up job a 72-88 year old "
                                  "bot answers 'what do u do' with; m| a man's, f| a woman's, *| either (see [_job_old])"})
                    continue
                en = parse_botchat(read(f"{BC_REL}/{f}"))
                it = {"k": f"{f}#{sec}", "en": en[sec]}
                if kind == "stale":
                    cur = cur_cache.setdefault(f, parse_botchat(read(f"{BC_REL}/botchat/{lang}/{f}")))
                    it["cur"], it["add"] = cur.get(sec, []), lines
                items.append(it)
            per_layer["botchat"] = items
        for name, items in per_layer.items():
            chunk, n, size_now = [], 0, 0
            def flush():
                nonlocal chunk, n, size_now
                if chunk:
                    n += 1
                    json.dump({"lang": lang, "layer": name, "forms": forms, "ordinal": ordinal, "items": chunk},
                              open(os.path.join(d, f"{name}-{n:02d}.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)
                chunk, size_now = [], 0
            for it in items:
                chunk.append(it)
                size_now += len(json.dumps(it.get("add") or it["en"], ensure_ascii=False))
                if size_now >= size:
                    flush()
            flush()
        counts = {k: {"missing": sum(1 for x in v if "cur" not in x), "stale": sum(1 for x in v if "cur" in x)} for k, v in per_layer.items()}
        json.dump(counts, open(os.path.join(d, "counts.json"), "w"), indent=1)
        print(lang, " ".join(f"{k} {c['missing']}+{c['stale']}" for k, c in counts.items()))


def nest(flat_items):
    out = {}
    for k, v in flat_items:
        parts = k.split(".")
        at = out
        for p in parts[:-1]:
            nxt = at.get(p)
            if not isinstance(nxt, dict):
                nxt = at[p] = {}
            at = nxt
        at[parts[-1]] = v
    return out


def ordered(layer, cur):
    """The language's keys in English's order (a plural's forms where English has them),
    leaving out keys English doesn't have."""
    out, done = [], set()
    for k in layer.en:
        g = layer.in_group.get(k)
        if g:
            if g in done:
                continue
            done.add(g)
            b, o = g
            pre = f"{b}_ordinal_" if o else f"{b}_"
            for f in FORMS:
                for kk in (pre + f, pre + f.upper()):
                    if kk in cur:
                        out.append((kk, cur[kk]))
        elif k in cur:
            out.append((k, cur[k]))
    return out


def apply(langs, out_dir):
    for lang, meta in langs.items():
        d = os.path.join(out_dir, lang)
        if not os.path.isdir(d):
            continue
        answers = {}
        for f in sorted(os.listdir(d)):
            if f.endswith(".final.json"):
                layer = re.match(r"([a-z]+)-", f).group(1)
                answers.setdefault(layer, {}).update(json.load(open(os.path.join(d, f), encoding="utf-8")))
        dropped = 0
        for layer in layers_of(lang, meta, [x for x in answers if x != "botchat"]):
            ns = os.path.basename(layer.en_path)[:-5]
            pre = f"{ns}:" if layer.layer in ("app", "rust") else ""
            mine = {k[len(pre):]: v for k, v in answers.get(layer.layer, {}).items() if k.startswith(pre)}
            if not mine:
                continue
            cur = dict(layer.cur)
            for k, v in mine.items():
                g = layer.group_of_lang_key(k)
                if g:  # a plural answered: its old forms go
                    b, o = g
                    p = f"{b}_ordinal_" if o else f"{b}_"
                    for old in [x for x in cur if x.startswith(p) and x[len(p):].lower() in FORMS]:
                        if old not in mine:
                            del cur[old]
            cur.update(mine)
            items = ordered(layer, cur)
            dropped += len(layer.cur) - len([1 for k, _ in items if k in layer.cur])
            path = os.path.join(ROOT, layer.lang_path)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            if layer.layer == "game":
                vals = dict(items)
                lines, code = [], meta.get("amxx", lang)
                for raw in read(layer.en_path).splitlines():
                    t = raw.strip()
                    if not t:
                        lines.append("")
                    elif t.startswith("["):
                        lines.append(f"[{code}]")
                    elif "=" in t:
                        k = t.split("=", 1)[0].strip()
                        g = layer.in_group.get(k)
                        if g:
                            if layer.groups[g].get("other", k) != k and min(layer.groups[g].values(), key=list(layer.en).index) != k:
                                continue
                            b, o = g
                            p = f"{b}_ordinal_" if o else f"{b}_"
                            for f in FORMS:
                                for kk in (p + f.upper(), p + f):
                                    if kk in vals:
                                        lines.append(f"{kk} = {vals[kk]}")
                        elif k in vals:
                            lines.append(f"{k} = {vals[k]}")
                text = "\n".join(lines).strip("\n") + "\n"
                text = re.sub(r"\n{3,}", "\n\n", text)
                open(path, "w", encoding="utf-8", newline="\n").write(text)
            else:
                json.dump(nest(items), open(path, "w", encoding="utf-8", newline="\n"), ensure_ascii=False, indent=2)
                open(path, "a", encoding="utf-8").write("\n")
        if "botchat" in answers:
            apply_botchat(lang, answers["botchat"])
        print(f"{lang}: applied {sum(len(v) for v in answers.values())} answers"
              + (f", dropped {dropped} keys English doesn't have" if dropped else ""))


def apply_botchat(lang, answers):
    by_file = {}
    for k, lines in answers.items():
        f, sec = k.split("#", 1)
        by_file.setdefault(f, []).append((sec, [l.strip() for l in lines if l.strip()]))
    for f, secs in by_file.items():
        path = os.path.join(ROOT, BC_REL, "botchat", lang, f)
        text = read(f"{BC_REL}/botchat/{lang}/{f}")
        if text is None:
            text = f"; {f} for {lang}: same sections and conditions as the English {f}, written natively.\n"
        lines = text.rstrip("\n").split("\n")
        for sec, new in secs:
            # the last line of the section's last appearance
            last, inside = None, False
            for i, raw in enumerate(lines):
                t = raw.strip()
                if t.startswith("[") and "]" in t:
                    inside = t[1:t.index("]")].strip() == sec
                    if inside:
                        last = i
                elif inside and t and not t.startswith(";"):
                    last = i
            if last is None:
                lines += ["", f"[{sec}]"] + new
            else:
                lines[last + 1:last + 1] = new
        open(path, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")


def mark_synced(langs, want, force):
    head = git("rev-parse", "HEAD").strip()
    try:
        data = json.load(open(SYNC, encoding="utf-8"))
    except OSError:
        data = {}
    rows = report(langs, want)
    for (layer, lang), (m, s, _) in rows.items():
        if (m or s) and not force:
            print(f"not marking {layer} {lang}: {m} missing, {s} stale")
            continue
        data.setdefault(layer, {})[lang] = head
    json.dump(data, open(SYNC, "w", encoding="utf-8"), indent=1, sort_keys=True)
    open(SYNC, "a").write("\n")


def main(argv):
    if "-h" in argv or "--help" in argv:
        print(__doc__)
        return 0
    opts, langs_wanted, i = {}, [], 0
    while i < len(argv):
        a = argv[i]
        if a in ("--export", "--apply", "--size", "--layers"):
            opts[a] = argv[i + 1]
            i += 2
            continue
        if a.startswith("--"):
            opts[a] = True
        else:
            langs_wanted.append(a)
        i += 1
    langs = languages()
    if langs_wanted:
        langs = {k: v for k, v in langs.items() if k in langs_wanted}
    want = opts.get("--layers", ",".join(LAYERS)).split(",")
    if "--export" in opts:
        export(langs, want, opts["--export"], int(opts.get("--size", 50000)))
    elif "--apply" in opts:
        apply(langs, opts["--apply"])
    elif "--mark-synced" in opts:
        mark_synced(langs, want, "--force" in opts)
    else:
        report(langs, want)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
