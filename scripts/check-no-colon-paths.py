#!/usr/bin/env python3
"""Fails when a plugin or the app could hand the game a file name with ':' in it, or one from the
root of the disk.

A game that is its own server (a listen server: Career and every local night played on this
computer) has one filesystem for the server and the client, and Valve's filesystem_stdio.dll stops
the game on such a name: "Assertion failed! ... BaseFileSystem.cpp Line: 471 Expression:
!strchr(pFileName, ':')". The 2.0 Career match end crash (2026-12-18) was gm_careerfeel's match
report: show_motd(id, "http://127.0.0.1:8027/career-report/...", title). AMXX's show_motd opens a
body shorter than 128 characters as a file first (LOAD_FILE_FOR_ME), so the link was a file name.

Checks:
  1. No show_motd() in our plugins: plugins/scripting/include/ls_motd_send.inc's ls_motd_send sends
     the window as it is (ls_show_motd in ls_motd.inc goes through it too).
  2. Every console command our plugins send (client_cmd, engclient_cmd, server_cmd, console_cmd,
     amxclient_cmd) and every one the app writes (a string starting a command, in Rust): a command
     that opens a file (exec, record, playdemo, spk, play, mp3, writecfg, ...) never names one with
     ':' or from the root, and one whose name is filled in at run time (%s, {name}) is in ALLOW
     below with where the name comes from (game-relative: the demo's name relative to the mod
     folder, a sound relative to sound/).
The app also refuses such a command at run time (rcon.rs game_paths_only).

  python3 scripts/check-no-colon-paths.py      # exit 1 on a finding
"""
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# the console commands that open the file they name (the engine's and the game's); `mp3` names it
# after its first word (mp3 play <file>)
FILE_VERBS = {
    "exec", "record", "playdemo", "viewdemo", "timedemo", "startmovie", "spk", "play", "playvol",
    "speak", "mp3", "writecfg", "motdfile", "mapcyclefile", "servercfgfile", "lservercfgfile",
    "logsdir", "map", "changelevel", "changelevel2", "snapshot", "screenshot",
}

# (file, verb): where its run-time name comes from - every one game-relative
ALLOW = {
    ("plugins/scripting/gamemodes.sma", "changelevel"): "the map that's loaded (get_mapname)",
    ("plugins/scripting/gamemodes.sma", "record"): "g_DemoName: <map>_<date>, in the mod folder",
    ("plugins/scripting/gm_botchat.sma", "exec"): "amxx_datadir (addons/amxmodx/data)/gamemodes/chatty.cfg, orders-model.cfg",
    ("plugins/scripting/gm_botvoice.sma", "exec"): "amxx_datadir/gamemodes/botvoice.cfg",
    ("plugins/scripting/gm_community.sma", "exec"): "amxx_datadir/gamemodes/community.cfg",
    ("plugins/scripting/gm_extras.sma", "exec"): "amxx_datadir/gamemodes/extras.cfg",
    ("plugins/scripting/gm_scrim.sma", "exec"): "amxx_datadir/gamemodes/global.cfg",
    ("plugins/scripting/gm_vip.sma", "exec"): "amxx_datadir/gamemodes/vip.cfg",
    ("plugins/scripting/include/ls_cmd.inc", "exec"): "ls_apply_cfg's .cfg: the amxx data/configs folders",
    ("plugins/scripting/gm_classes.sma", "spk"): "a class's snd_pick: sound_ok() (safe_path: no ':', '\\', '..' or leading '/'), under sound/",
    ("plugins/scripting/gm_laststand.sma", "spk"): "ROUND_SOUND, a constant under sound/",
    ("plugins/scripting/gm_ze.sma", "spk"): "fvox/one .. fvox/five",
    ("app/src-tauri/src/hltv.rs", "record"): "DEMO_NAME, a constant (hltv)",
    ("app/src-tauri/src/tools/clip.rs", "exec"): "STEM (lsclip) _ff/_rec/_end.cfg in the mod folder",
    ("app/src-tauri/src/tools/clip.rs", "startmovie"): "FRAMES, a constant frame name",
    ("app/src-tauri/src/tools/clip.rs", "playdemo"): "STEM's demo (lsclip), copied into the mod folder",
    ("app/src-tauri/src/navs.rs", "map"): "the map to learn (a map name, quoted whole)",
    ("app/src-tauri/src/mcp/catalog.rs", "map"): "not a command: the words a person reads (\"mode x, map y\")",
    ("app/src-tauri/src/tools/demos.rs", "playdemo"): "demo_stem(name): the demo's name without .dem, in the mod folder",
    ("app/src-tauri/src/tools/studio/mod.rs", "exec"): "addons/amxmodx/configs/gamemodes/<mode>.cfg",
    ("app/src-tauri/src/tools/studio/testrun.rs", "changelevel"): "a map name",
    ("app/src-tauri/src/app_api.rs", "map"): "a map name",
    ("app/src-tauri/src/practice/drill.rs", "map"): "a map name (word())",
}

ABSOLUTE = re.compile(r"""^["'^]*(?:[A-Za-z]:|[/\\]|[a-z]+://)|:""")


def tracked(*patterns):
    out = subprocess.run(["git", "ls-files", *patterns], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    return [p for p in out.splitlines() if "/testdata/" not in p]


def strip_pawn_comment(line, in_block):
    """The line's code, and whether a /* */ comment goes on after it"""
    out, i = "", 0
    while i < len(line):
        if in_block:
            j = line.find("*/", i)
            if j < 0:
                return out, True
            i, in_block = j + 2, False
            continue
        if line.startswith("//", i):
            break
        if line.startswith("/*", i):
            in_block = True
            i += 2
            continue
        if line[i] == '"':
            j = i + 1
            while j < len(line) and line[j] != '"':
                j += 2 if line[j] == "^" else 1
            out += line[i:j + 1]
            i = j + 1
            continue
        out += line[i]
        i += 1
    return out, in_block


def commands_in(text, esc_newline):
    """The commands in a command string (split at ';' and line breaks), each as its words"""
    for part in re.split(r";|" + esc_newline, text):
        words = [w.strip('"') for w in re.findall(r'"[^"]*"|\S+', part.replace('^"', '"').replace('\\"', '"'))]
        if words:
            yield words


def check_command(path, n, text, esc_newline, placeholder, problems, prose_too=False, consts=None):
    for words in commands_in(text, esc_newline):
        verb = words[0].lstrip("+").lower()
        if verb not in FILE_VERBS:
            continue
        # (the file it names: its first word, mp3's second)
        args = words[2:3] if verb == "mp3" else words[1:2]
        for a in args:
            # (in the app's Rust a string starting "map " or "play " is often text for a person:
            # only a word that looks like a file name or is filled in is taken as one)
            if prose_too and not (placeholder.search(a) or re.search(r"[./\\]|^[A-Za-z]:", a)):
                continue
            # (a name filled in from the file's own constant string, `const NAME: &str = "..."`, is
            # checked as the name it is: the constant, put in)
            known = consts or {}
            if placeholder.search(a) and all(m.group(0)[1:-1] in known for m in placeholder.finditer(a)):
                a = placeholder.sub(lambda m: known[m.group(0)[1:-1]], a)
                if ABSOLUTE.search(a) or ".." in a:
                    problems.append(f"{path}:{n}: `{verb} {a}`: a file name with ':', '..' or from the root stops a listen server (filesystem_stdio !strchr(pFileName, ':')); use a game-relative name")
            elif placeholder.search(a):
                if (path, verb) not in ALLOW:
                    problems.append(f"{path}:{n}: `{verb}` names a file filled in at run time ({a}): add it to ALLOW with where the name comes from (game-relative), or use a game-relative name")
            elif ABSOLUTE.search(a):
                problems.append(f"{path}:{n}: `{verb} {a}`: a file name with ':' or from the root stops a listen server (filesystem_stdio !strchr(pFileName, ':')); use a game-relative name")


PAWN_CALL = re.compile(r"\b(client_cmd|engclient_cmd|server_cmd|console_cmd|amxclient_cmd)\s*\(")
PAWN_STR = re.compile(r'"((?:[^"^]|\^.)*)"')


def pawn_lines(path, lines, problems):
    in_block = False
    for n, raw in enumerate(lines, 1):
        code, in_block = strip_pawn_comment(raw.rstrip("\n"), in_block)
        if re.search(r"\bshow_motd\s*\(", code) and not path.endswith("include/ls_motd_send.inc"):
            problems.append(f"{path}:{n}: show_motd() opens a short body as a file (a link is a name with ':' and stops a listen server): use ls_motd_send (include/ls_motd_send.inc) or ls_show_motd")
        for m in PAWN_CALL.finditer(code):
            s = PAWN_STR.search(code, m.end())
            if s:
                check_command(path, n, s.group(1), r"\^n", re.compile(r"%[-0-9.]*[sdiLaf]"), problems)


def pawn(problems):
    for path in tracked("plugins/scripting/*.sma", "plugins/scripting/include/*.inc"):
        with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as f:
            pawn_lines(path, f.readlines(), problems)


RUST_STR = re.compile(r'"((?:[^"\\]|\\.)*)"')


RUST_CONST = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?const\s+([A-Z][A-Z0-9_]*)\s*:\s*&(?:\'static\s+)?str\s*=\s*"([^"\\]*)"\s*;')


def rust_lines(path, lines, problems):
    # (the file's own constant strings, for a name filled in from one: {NO_MOTD})
    consts = {m.group(1): m.group(2) for m in (RUST_CONST.match(l) for l in lines) if m}
    for n, raw in enumerate(lines, 1):
        if raw.strip() == "#[cfg(test)]":
            break
        if raw.lstrip().startswith("//"):
            continue
        for s in RUST_STR.finditer(raw):
            # (a console command: the string starts with one, or one follows a line break)
            for line in re.split(r"\\r\\n|\\n", s.group(1)):
                words = line.split()
                if not words or words[0].lstrip("+").lower() not in FILE_VERBS or len(words) < 2:
                    continue
                check_command(path, n, line, r"\\n", re.compile(r"\{[^}]*\}"), problems, prose_too=True, consts=consts)


def rust(problems):
    for path in tracked("app/src-tauri/src/*.rs", "app/src-tauri/src/**/*.rs"):
        base = os.path.basename(path)
        if base == "tests.rs" or base.endswith("_tests.rs") or "/tests/" in path:
            continue
        with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as f:
            rust_lines(path, f.readlines(), problems)


def selftest():
    """The check finds what it's for: the 2.0 match end crash's line, and paths in commands"""
    bad_pawn = [
        "\t\tshow_motd(id, g_ReportUrl, title)",
        '\tclient_cmd(id, "record ^"C:\\\\Users\\\\x\\\\demo^"")',
        '\tclient_cmd(id, "stop; record /home/x/demo")',
        '\tclient_cmd(0, "spk ^"%s^"", snd)',
        '\tserver_cmd("exec ^"http://x/y.cfg^"")',
        '\tclient_cmd(id, "mp3 play C:/music/x.mp3")',
    ]
    for line in bad_pawn:
        found = []
        pawn_lines("plugins/scripting/selftest.sma", [line], found)
        assert found, f"selftest: not found in {line!r}"
    good_pawn = [
        "\t// show_motd(id, url, title) in a comment",
        "\tls_motd_send(id, g_ReportUrl, title)",
        '\tclient_cmd(id, "spk buttons/bell1")',
        '\tclient_cmd(id, "record ^"de_dust2_1207^"")',
        '\tserver_cmd("gm_ai_model ^"127.0.0.1:56886^"")',
        '\tclient_cmd(p, "+showscores")',
    ]
    for line in good_pawn:
        found = []
        pawn_lines("plugins/scripting/selftest.sma", [line], found)
        assert not found, f"selftest: wrongly found in {line!r}: {found}"
    bad_rust = [
        '        rcon.send(&format!("exec {}", path.display()));',
        '        lines.push("exec \\"C:\\\\x\\\\y.cfg\\"".into());',
        '        let c = "volume 1\\nrecord /tmp/x\\n";',
    ]
    for line in bad_rust:
        found = []
        rust_lines("app/src-tauri/src/selftest.rs", [line], found)
        assert found, f"selftest: not found in {line!r}"
    # (a name from the file's own constant: checked as the constant's text)
    found = []
    rust_lines("app/src-tauri/src/selftest.rs", ['const NO_MOTD: &str = "addons/amxmodx/data/gamemodes/no_motd.txt";', '    format!("motdfile \\"{NO_MOTD}\\"")'], found)
    assert not found, f"selftest: a game-relative constant wrongly found: {found}"
    for bad in ["C:/x/motd.txt", "/tmp/motd.txt", "../motd.txt"]:
        found = []
        rust_lines("app/src-tauri/src/selftest.rs", [f'const NO_MOTD: &str = "{bad}";', '    format!("motdfile \\"{NO_MOTD}\\"")'], found)
        assert found, f"selftest: a constant {bad!r} not found"
    for line in ['        let s = "map editor: {}";', '        let t = "play voice: {e}";', '        rcon.send("gm_ai_model \\"127.0.0.1:1\\"");']:
        found = []
        rust_lines("app/src-tauri/src/selftest.rs", [line], found)
        assert not found, f"selftest: wrongly found in {line!r}: {found}"


def main():
    selftest()
    problems = []
    pawn(problems)
    rust(problems)
    for p in problems:
        print(p)
    if problems:
        print("::error::A command could name a file with ':' or from the root, or show_motd could open its body as a file: on a listen server the game stops (filesystem_stdio asserts !strchr(pFileName, ':')). See scripts/check-no-colon-paths.py.")
        return 1
    print("No file name with ':' or from the root in the commands plugins and the app send; no show_motd.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
