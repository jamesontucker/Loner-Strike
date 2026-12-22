#!/usr/bin/env python3
"""Every model, sprite and sound a bundled mode or add-on precaches or names must reach a clean
game: from the component's own files (its vendor folder, its catalog fetch list), from Loner-Strike's
core files (plugins/game), or from the stock files of a clean Steam CS 1.6 install (Valve's depot
lists for Half-Life and CS 1.6 in app/src-tauri/src/tools/stock_valve.txt and stock_cstrike.txt;
Condition Zero plays on CS 1.6's files too, so those are what both games have). GitHub issue #8: both Zombie Plague modes precache sprites/flame.spr, the
pinned archive has it, the catalog didn't map it, so a clean install stopped with
"Mod_NumForName: sprites/flame.spr not found".

What it reads, per mode (core or a catalog part) and per add-on:
  * the plugins that load: the always-on ones (core.rs ALWAYS_ON), the mode's
    plugins/configs/gamemodes/<mode>.plugins.ini, an add-on's compile list
  * each plugin's .sma and the .inc/.inl files it includes (comments left out), string literals
    with .mdl, .spr, .wav or .mp3 in them
  * the configs the mode ships (.ini/.cfg under its vendor configs/, its gamemodes/<mode>.cfg,
    an add-on's gamemodes/addons/<id>.*): the same file names, plus Zombie Plague's player model
    names ([Player Models], MODELS =: models/player/<n>/<n>.mdl) and custom skies (gfx/env/<sky>*.tga)
A sound path without "sound/" is under sound/ (precache_sound, emit_sound, spk); a bare file name
(CLAWMODEL = v_knife_zombie.mdl) passes when a file of that name is in a folder the component lays.

Sources the repo doesn't hold (add-ons built from the upstream archive: Roll the Dice, Parachute)
are read from scripts/mode-resources-fetched.json: the names those files use once our patches are
on, keyed by the file's sha256 in the catalog and its patch file's sha256. `--archives DIR --download` downloads every pinned archive (Loner-Strike's
mirror first, as setup does) and unpacks it into DIR/<first 16 hex of sha256(url)>/x (a .rar needs
a tar that reads it: bsdtar, as on macOS and Windows), reads those files again, rewrites that
file, and checks that every file the catalog maps is in its archive with that sha256. Run it after
changing a fetch list, on a machine with room (not in a gate: it downloads ~100 MB).

    python3 scripts/mode-resources-check.py              # exit 1 on any problem
    python3 scripts/mode-resources-check.py --list       # also print every name and where it comes from
"""
import argparse
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import tarfile
import urllib.request
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOOLS = ROOT / "app/src-tauri/src/tools"
FETCHED = ROOT / "scripts/mode-resources-fetched.json"
EXTS = ("mdl", "spr", "wav", "mp3")
SKY_SIDES = ("bk", "dn", "ft", "lf", "rt", "up")
TOKEN = re.compile(r"[A-Za-z0-9_\-./!~+()\[\]{}$#@&']+\.(?:mdl|spr|wav|mp3)\b", re.I)

# Names a plugin has in its text but never loads in CS 1.6 or Condition Zero, each with the reason.
# Keep this short: a name here is one the check no longer guards.
NOT_LOADED = {
    "models/hostagea.mdl": "gamemodes.sma only asks file_exists() (Condition Zero's hostage AI), never precaches it",
    # War3FT precaches Day of Defeat's player models only when it runs in Day of Defeat
    "models/player/axis-inf/axis-inf.mdl": "Day of Defeat only (war3ft.inl, g_MOD == GAME_DOD)",
    "models/player/axis-para/axis-para.mdl": "Day of Defeat only (war3ft.inl, g_MOD == GAME_DOD)",
    "models/player/brit-inf/brit-inf.mdl": "Day of Defeat only (war3ft.inl, g_MOD == GAME_DOD)",
    "models/player/us-inf/us-inf.mdl": "Day of Defeat only (war3ft.inl, g_MOD == GAME_DOD)",
    "models/player/us-para/us-para.mdl": "Day of Defeat only (war3ft.inl, g_MOD == GAME_DOD)",
}
# Names loaded only on Condition Zero, where they must be stock (stock_czero.txt): checked so.
CZERO_ONLY = {
    "models/player/spetsnaz/spetsnaz.mdl": "war3ft.inl precaches it when g_MOD == GAME_CZERO",
    "models/player/militia/militia.mdl": "war3ft.inl precaches it when g_MOD == GAME_CZERO",
}


def low(p):
    return p.replace("\\", "/").lstrip("/").lower()


def read(p):
    return p.read_text(encoding="latin-1")


def stock():
    """Files a clean Steam CS 1.6 has (Half-Life's and CS 1.6's lists)."""
    names = set()
    for n in ("stock_valve.txt", "stock_cstrike.txt"):
        names |= stock_list(n)
    return names


def stock_list(n):
    return {low(l.strip()) for l in read(TOOLS / n).splitlines() if l.strip()}


def rust_list(src, name):
    m = re.search(r"pub const %s: &\[&str\] = &\[(.*?)\];" % name, src, re.S)
    return re.findall(r'"([^"]+)"', m.group(1))


def strip_pawn(text):
    """The text without // and /* */ comments; strings kept (^ is Pawn's escape)."""
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if c == '"' or c == "'":
            j = i + 1
            while j < n and text[j] != c and text[j] != "\n":
                j += 2 if text[j] == "^" else 1
            out.append(text[i:j + 1])
            i = j + 1
        elif text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            i = n if j < 0 else j + 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


def pawn_names(text):
    """Resource names in the string literals of Pawn source."""
    names = []
    for m in re.finditer(r'"((?:[^"^\n]|\^.)*)"', strip_pawn(text)):
        s = m.group(1)
        if "%" in s:
            continue  # a format: its parts come from a config (read there) or from code
        names += TOKEN.findall(s)
    return names


def includes(text):
    return re.findall(r'^\s*#\s*include\s*[<"]([^>"]+)[>"]', strip_pawn(text), re.M)


def source_closure(sma, dirs, texts=None):
    """{path: text} for a .sma and the local files it includes (looked up in `dirs`)."""
    seen, todo, out = set(), [sma], {}
    while todo:
        p = todo.pop()
        if p in seen:
            continue
        seen.add(p)
        t = texts.get(p) if texts is not None and p in texts else (read(p) if isinstance(p, pathlib.Path) and p.is_file() else None)
        if t is None:
            continue
        out[p] = t
        here = [p.parent] if isinstance(p, pathlib.Path) else []
        for inc in includes(t):
            inc = inc if inc.endswith((".inc", ".inl", ".sma")) else inc + ".inc"
            for d in here + dirs:
                q = d / inc
                if q.is_file():
                    todo.append(q)
                    break
    return out


def config_names(text):
    """Resource names in a .ini/.cfg: file names, ZP player model names, custom skies."""
    names, section = [], ""
    for line in text.splitlines():
        s = line.strip()
        if not s or s.startswith((";", "//", "#")):
            continue
        if s.startswith("["):
            section = s.lower()
            continue
        names += TOKEN.findall(s)
        key, eq, val = s.partition("=")
        if not eq:
            continue
        key, vals = key.strip().upper(), [v.strip() for v in val.split(",") if v.strip()]
        if ("player models" in section and key not in ("FORCE CONSISTENCY", "SAME MODELS FOR ALL")) or key == "MODELS":
            names += [f"models/player/{v}/{v}.mdl" for v in vals if re.fullmatch(r"[\w\-]+", v)]
        if key == "SKY NAMES":
            names += [f"gfx/env/{v}{side}.tga" for v in vals if re.fullmatch(r"[\w\-]+", v) for side in SKY_SIDES]
    return names


def normal(name):
    """(path in the game folder, or None for a bare file name, the bare name)"""
    p = low(name.strip().strip("'"))
    ext = p.rsplit(".", 1)[-1]
    if ext in ("wav", "mp3") and not p.startswith(("sound/", "media/")):
        return "sound/" + p, p.rsplit("/", 1)[-1]
    if "/" not in p:
        return None, p
    return p, p.rsplit("/", 1)[-1]


class Component:
    def __init__(self, cid, name):
        self.id, self.name = cid, name
        self.files = set()       # game paths it lays
        self.plugins = {}        # "x.amxx" -> {source path or key: text}
        self.configs = {}        # path -> text
        self.fetched_sources = []  # (catalog rel path, sha256) of sources only in the upstream archive


def load():
    core_rs = read(ROOT / "app/src-tauri/src/setup/core.rs")
    always_on = rust_list(core_rs, "ALWAYS_ON")
    core_modes = rust_list(core_rs, "CORE_MODES")
    our = rust_list(core_rs, "OUR_PLUGINS")
    gm = ROOT / "plugins/configs/gamemodes"
    core = Component("core", "Loner-Strike core")
    core.files = {low(str(p.relative_to(ROOT / "plugins/game"))) for p in (ROOT / "plugins/game").rglob("*") if p.is_file()}
    inc_dirs = [ROOT / "plugins/scripting/include", ROOT / "plugins/scripting"]
    for n in our:
        core.plugins[n + ".amxx"] = source_closure(ROOT / f"plugins/scripting/{n}.sma", inc_dirs)
    parts = []
    for f in sorted((ROOT / "catalog/parts").glob("*.json")):
        c = json.loads(read(f))
        comp = Component(c["id"], c.get("name", c["id"]))
        comp.kind, comp.modes, comp.addons = c.get("kind"), c.get("modes", []), c.get("addons", [])
        vendor = ROOT / c["vendor"] if c.get("vendor") else None
        # (the vendor's own files by their lower-case paths: a case-sensitive disk (Linux) finds
        # configs/war3ft/war3FT.cfg only by its own spelling)
        in_vendor = set()
        if vendor:
            for p in vendor.rglob("*"):
                if p.is_file():
                    rel = low(str(p.relative_to(vendor)))
                    comp.files.add(rel)
                    in_vendor.add(rel)
                    if rel.startswith("addons/amxmodx/configs/") and p.suffix.lower() in (".ini", ".cfg"):
                        comp.configs[p] = read(p)
        shas = {}
        for item in c.get("fetch", []):
            if "files" in item:
                for rel, spec in item["files"].items():
                    comp.files.add(low(rel))
                    shas[low(rel)] = spec["sha256"] if isinstance(spec, dict) else spec
            elif "to" in item:
                comp.files.add(low(item["to"]))
                shas[low(item["to"])] = item.get("sha256")
        for d in comp.files:
            if d.startswith("addons/amxmodx/configs/") and d.endswith((".ini", ".cfg")) and d not in in_vendor:
                comp.fetched_sources.append((d, shas.get(d)))
        scripting = vendor / "addons/amxmodx/scripting" if vendor else None
        for cp in c.get("compile", []):
            out = cp["out"] + ".amxx"
            rel = "addons/amxmodx/scripting/" + cp["src"]
            src = scripting / cp["src"] if scripting else None
            if src and src.is_file():
                dirs = [src.parent, scripting, scripting / "include"] + ([scripting / cp["include"]] if cp.get("include") else []) + inc_dirs
                comp.plugins[out] = source_closure(src, dirs)
            else:
                comp.plugins[out] = {}
                comp.fetched_sources.append((low(rel), shas.get(low(rel))))
                for d in comp.files:
                    if d.startswith("addons/amxmodx/scripting/") and d.endswith((".inc", ".inl")):
                        comp.fetched_sources.append((d, shas.get(d)))
        comp.fetched_sources = sorted(set(comp.fetched_sources))
        # Loner-Strike's own configs for the mode or add-on
        for m in comp.modes:
            for p in [gm / f"{m}.cfg"]:
                if p.is_file():
                    comp.configs[p] = read(p)
        for a in comp.addons:
            for p in gm.glob(f"addons/{a}.*"):
                comp.configs[p] = read(p)
        comp.patch_shas = {rel: sha for rel, (sha, _) in patches_of(c).items()}
        parts.append(comp)
    return core, parts, always_on, core_modes, gm


def patches_of(c):
    """{lower-case rel path: (sha256 of its patch file, hunks)} for a catalog part's patches."""
    out = {}
    for p in c.get("patches", []):
        text = read(ROOT / p)
        # (line endings left out: a Windows checkout has CRLF)
        sha = hashlib.sha256((ROOT / p).read_bytes().replace(b"\r\n", b"\n")).hexdigest()
        rel, hunks = None, []
        for line in text.splitlines():
            if line.startswith("+++ "):
                if rel:
                    out[rel] = (sha, hunks)
                rel, hunks = low(line[4:].strip().removeprefix("b/")), []
            elif line.startswith("--- "):
                continue
            elif line.startswith("@@"):
                hunks.append((int(re.match(r"@@ -(\d+)", line).group(1)), []))
            elif hunks and line[:1] in (" ", "-", "+"):
                hunks[-1][1].append((line[0], line[1:]))
        if rel:
            out[rel] = (sha, hunks)
    return out


def apply_patch(text, hunks):
    """Text with a unified diff's hunks applied (each hunk where its old lines match exactly)."""
    src = text.splitlines()
    out, pos = [], 0
    for start, body in hunks:
        old = [l for op, l in body if op != "+"]
        new = [l for op, l in body if op != "-"]
        fits = lambda i: src[i:i + len(old)] == old
        at = start - 1 if fits(max(start - 1, pos)) and start - 1 >= pos else next((i for i in range(pos, len(src) - len(old) + 1) if fits(i)), None)
        if at is None:
            raise SystemExit(f"a patch hunk at line {start} doesn't fit its file")
        out += src[pos:at] + new
        pos = at + len(old)
    return "\n".join(out + src[pos:]) + "\n"


def mode_plugins(gm, mode):
    p = gm / f"{mode}.plugins.ini"
    if not p.is_file():
        return None
    return [l.split(";")[0].split()[0] for l in read(p).splitlines() if l.split(";")[0].strip()]


def names_of(sources):
    out = []
    for path, text in sources.items():
        for n in pawn_names(text):
            out.append((n, path))
    return out


def rel_of(p):
    try:
        return str(p.relative_to(ROOT))
    except (ValueError, AttributeError):
        return str(p)


def check(fetched, listing=False):
    stock_files = stock()
    czero_stock = stock_files | stock_list("stock_czero.txt")
    core, parts, always_on, core_modes, gm = load()
    problems, report = [], []
    by_plugin = {}
    for comp in [core] + parts:
        for pl, src in comp.plugins.items():
            by_plugin.setdefault(pl.lower(), (comp, src))

    def fetched_names(comp):
        out = []
        for rel, sha in comp.fetched_sources:
            rec = fetched.get(comp.id, {}).get(rel)
            if rec is None or (sha and rec.get("sha256") != sha) or rec.get("patch_sha256") != comp.patch_shas.get(rel):
                problems.append(f"{comp.id}: {rel} comes from the upstream archive and {FETCHED.name} hasn't read this version "
                                f"(sha256 {sha}, its patch {comp.patch_shas.get(rel)}): run the check with --archives DIR --download")
                continue
            out += [(n, f"{rel} (upstream, patched, {comp.id})" if rec.get("patch_sha256") else f"{rel} (upstream, {comp.id})") for n in rec["names"]]
        return out

    def verify(what, refs, comps):
        have = set(stock_files)
        for c in comps:
            have |= c.files
        bare = {}
        for h in have:
            bare.setdefault(h.rsplit("/", 1)[-1], h)
        seen = set()
        for name, where in refs:
            path, base = normal(name)
            key = path or base
            if key in seen:
                continue
            seen.add(key)
            if key in NOT_LOADED:
                continue
            if key in CZERO_ONLY:
                if key not in czero_stock:
                    problems.append(f"{what}: {key} is loaded only on Condition Zero but isn't one of its stock files")
                continue
            if not path and len(base.rsplit(".", 1)[0]) < 3:
                continue  # a suffix put on another name ("T.mdl": a player model's textures, file_exists first)
            ok = (path in have) if path else (base in bare)
            src = "stock" if path in stock_files else next((c.id for c in comps if (path in c.files if path else any(f.endswith("/" + base) for f in c.files))), None)
            if listing:
                report.append(f"{what}\t{key}\t{src or 'MISSING'}\t{rel_of(where)}")
            if not ok:
                problems.append(f"{what}: {key} isn't in a clean game or in what the {what.split(' (')[0]} lays (named in {rel_of(where)})")

    # always-on core plugins: core files and stock only
    core_refs = []
    for pl in always_on:
        comp, src = by_plugin.get(pl.lower() + ".amxx", (None, None))
        if comp is core:
            core_refs += names_of(src)
    verify("always-on plugins (core)", core_refs, [core])
    for p in sorted((ROOT / "plugins/configs").rglob("*")):
        if p.is_file() and p.suffix.lower() in (".ini", ".cfg") and "/gamemodes/addons/" not in p.as_posix():
            mode = p.name.split(".")[0]
            if p.parent == gm and (mode in {m for c in parts for m in c.modes}):
                continue  # a part's mode config: read with that part
            core_refs_cfg = [(n, p) for n in config_names(read(p))]
            verify("core configs", core_refs_cfg, [core])

    # every mode: its plugins and configs, from core, its part and stock
    modes = {m: None for m in core_modes}
    for c in parts:
        for m in c.modes:
            modes[m] = c
    for m, comp in modes.items():
        pls = mode_plugins(gm, m)
        if pls is None:
            problems.append(f"mode {m}: plugins/configs/gamemodes/{m}.plugins.ini is missing")
            continue
        refs = []
        for pl in pls:
            owner, src = by_plugin.get(pl.lower(), (None, None))
            if owner is None:
                continue  # AMX Mod X's own plugin
            if owner is not core and owner is not comp:
                problems.append(f"mode {m}: lists {pl}, which {owner.id} builds, not this mode")
                continue
            refs += names_of(src)
        comps = [core] + ([comp] if comp else [])
        if comp:
            refs += [(n, p) for p, t in comp.configs.items() for n in config_names(t)]
            refs += fetched_names(comp)
        verify(f"mode {m} ({comp.id if comp else 'core'})", refs, comps)

    # add-ons: their plugins and configs
    for comp in parts:
        if comp.kind != "addon":
            continue
        refs = [r for src in comp.plugins.values() for r in names_of(src)]
        refs += [(n, p) for p, t in comp.configs.items() for n in config_names(t)]
        refs += fetched_names(comp)
        verify(f"add-on {comp.id} ({comp.id})", refs, [core, comp])
    return problems, report


def archive_dir(url):
    return hashlib.sha256(url.encode()).hexdigest()[:16]


MIRROR = "https://dl.lonerstrike.com"  # setup/fetch.rs MIRROR


def file_sha(p):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def download(url, want, to, backup=None):
    """The pinned archive into `to`, as setup gets it: with a backup copy (the catalog item's
    "mirror", dl.lonerstrike.com/mods/...) the original first and the copy after it, checked by
    the copy's sha256; without one, the mirror's same-named file first when the sha256 is pinned."""
    if to.is_file() and (not want or file_sha(to) == want):
        return None
    base = url.split("?")[0].rsplit("/", 1)[-1]
    why = "no source answered"
    if backup:
        tries = [(url, want), (backup["url"], backup["sha256"])]
    else:
        tries = ([(f"{MIRROR}/{base}", want)] if want else []) + [(url, want)]
    for u, sha in tries:
        try:
            req = urllib.request.Request(u, headers={"User-Agent": "loner-strike-check"})
            with urllib.request.urlopen(req, timeout=120) as r, open(to, "wb") as f:
                for b in iter(lambda: r.read(1 << 20), b""):
                    f.write(b)
            if not sha or file_sha(to) == sha:
                return None
            why = f"{u} isn't the pinned file (sha256 differs)"
        except OSError as e:
            why = f"{u}: {e}"
    to.unlink(missing_ok=True)
    return why


def unpack(archive, dest):
    """Unpacks (files only, nothing outside dest)."""
    dest.mkdir(parents=True, exist_ok=True)
    top = dest.resolve()
    inside = lambda n: str((dest / n).resolve()).startswith(str(top))
    head = archive.read_bytes()[:6]
    if head.startswith(b"PK"):
        with zipfile.ZipFile(archive) as z:
            for m in z.infolist():
                if not m.is_dir() and inside(m.filename):
                    z.extract(m, dest)
    elif head.startswith(b"\x1f\x8b"):
        with tarfile.open(archive, "r:gz") as t:
            for m in t.getmembers():
                if m.isfile() and inside(m.name):
                    t.extract(m, dest)
    else:  # .rar (GameBanana): bsdtar reads it
        subprocess.run(["tar", "-xf", str(archive), "-C", str(dest)], check=True)
        for p in dest.rglob("*"):
            if p.is_symlink() or not inside(p):
                raise SystemExit(f"{archive}: unsafe entry {p}")


def rescan(archives, fetch):
    """Reads the fetched sources again from unpacked archives; checks every mapped file's sha256."""
    problems, out = [], {}
    if fetch:
        for f in sorted((ROOT / "catalog/parts").glob("*.json")):
            for item in json.loads(read(f)).get("fetch", []):
                if "archive" not in item:
                    continue
                w = archives / archive_dir(item["archive"])
                w.mkdir(parents=True, exist_ok=True)
                why = download(item["archive"], item.get("sha256"), w / "download", item.get("mirror"))
                if why:
                    problems.append(f"{f.stem}: couldn't download {item['archive']} ({why})")
                elif not (w / "x").is_dir():
                    unpack(w / "download", w / "x")
    for f in sorted((ROOT / "catalog/parts").glob("*.json")):
        c = json.loads(read(f))
        patches = patches_of(c)
        for item in c.get("fetch", []):
            if "files" not in item:
                continue
            base = archives / archive_dir(item["archive"]) / "x" / item.get("strip", "")
            if not base.is_dir():
                problems.append(f"{c['id']}: {item['archive']} isn't unpacked at {base}")
                continue
            for rel, spec in item["files"].items():
                sha = spec["sha256"] if isinstance(spec, dict) else spec
                src = base / (spec.get("from", rel) if isinstance(spec, dict) else rel)
                if not src.is_file():
                    problems.append(f"{c['id']}: {rel} isn't in {item['archive']}")
                    continue
                got = file_sha(src)
                if got != sha:
                    problems.append(f"{c['id']}: {rel} has sha256 {got} in the archive, the catalog says {sha}")
                r = low(rel)
                if r.startswith("addons/amxmodx/") and r.endswith((".sma", ".inc", ".inl", ".ini", ".cfg")):
                    t = read(src)
                    psha, hunks = patches.get(r, (None, None))
                    if hunks:
                        t = apply_patch(t, hunks)  # what setup installs (our bot and English fixes)
                    names = pawn_names(t) if r.endswith((".sma", ".inc", ".inl")) else config_names(t)
                    out.setdefault(c["id"], {})[r] = {"sha256": sha, "patch_sha256": psha, "names": sorted(set(names))}
    return problems, out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="print every name: where it's needed, where it comes from")
    ap.add_argument("--archives", type=pathlib.Path, help="folder of unpacked pinned archives: re-read the fetched sources")
    ap.add_argument("--download", action="store_true", help="with --archives: download and unpack the ones missing there")
    ap.add_argument("--rescan-only", action="store_true", help="with --archives: only re-read them (and write the file)")
    ap.add_argument("--print-archive-dirs", action="store_true", help="print each pinned archive's folder name under --archives")
    a = ap.parse_args()
    if a.print_archive_dirs:
        for f in sorted((ROOT / "catalog/parts").glob("*.json")):
            for item in json.loads(read(f)).get("fetch", []):
                if "archive" in item:
                    print(archive_dir(item["archive"]), item["archive"])
        return 0
    problems = []
    if a.archives:
        problems, out = rescan(a.archives, a.download)
        with open(FETCHED, "w", newline="\n") as f:
            f.write(json.dumps(out, indent=1, sort_keys=True) + "\n")
        print(f"{FETCHED.relative_to(ROOT)} written")
        if a.rescan_only:
            for p in problems:
                print(p)
            print(f"{len(problems)} problem(s)" if problems else "Archives OK")
            return 1 if problems else 0
    fetched = json.loads(read(FETCHED)) if FETCHED.is_file() else {}
    more, report = check(fetched, a.list)
    problems += more
    for r in report:
        print(r)
    for p in problems:
        print(p)
    print(f"{len(problems)} problem(s)" if problems else "Mode resources OK")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
