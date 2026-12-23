#!/usr/bin/env python3
"""No bot line with a {slot} its filler doesn't know: every shipped chat source against the fillers.

    python3 scripts/placeholder-check.py            (everything Loner-Strike ships)
    python3 scripts/placeholder-check.py FILE ...   (also these: a host's botchat-user.ini, an
                                                     installed career_feel.ini, a language's files)

The slots each filler fills in are read from the code, not listed here:
  - gm_botchat: what pick_line (fill_state, fill_named_hobby) and task_say (fill, fill_persona,
    fill_memory) put in. The Locker room's own slots (gm_botchat_locker.inc lk_fill) only count in
    [locker_*] sections, the only lines lk_fill sees; the slot a line said again gets
    (gm_botchat_convo.inc cv_fill, "{said}") only in [r_repeat].
  - gm_careerfeel: the slots it puts in (dead_chat's "{n}", the clutcher).
Sources checked:
  - plugins/configs/gamemodes/botchat*.ini and every language's botchat/<lang>/*.ini (inline choices
    {a|b} are gm_botchat's choose(), not slots);
  - the Career night's written lines (app/src-tauri/src/career/feel/lines.rs banks, which go to
    career_feel.ini): "{n}" only in the dead-chat banks, the only ones gm_careerfeel fills;
  - each plugin's own string banks (plugins/scripting/*.sma and include/*.inc): a "{x}" in a string
    needs a replace_string of it in that plugin (or its includes);
  - botvoice*.ini: no slots at all (said as written).
A slot is "{" + letters, digits or _ + "}" (any script), or anything with "{{". Exit 1 on any error.
"""

import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCRIPTING = os.path.join(ROOT, "plugins", "scripting")
INC = os.path.join(SCRIPTING, "include")
GM = os.path.join(ROOT, "plugins", "configs", "gamemodes")
LINES_RS = os.path.join(ROOT, "app", "src-tauri", "src", "career", "feel", "lines.rs")

SLOT = re.compile(r"\{([^{}|\s]{1,32})\}")
FILLS = re.compile(r'(?:replace_string|replace_all|replace_stringex|containi?|equali?)\s*\([^;\n]*?"(\{[A-Za-z_][A-Za-z0-9_]*\})"')


def read(path):
    return open(path, encoding="utf-8", errors="replace").read()


def includes_of(src, seen=None):
    """The text of a plugin and every local include it pulls in (recursively)"""
    seen = seen if seen is not None else set()
    out = src
    for name in re.findall(r"#include\s*<([A-Za-z0-9_]+)>", src):
        p = os.path.join(INC, name + ".inc")
        if p in seen or not os.path.exists(p):
            continue
        seen.add(p)
        out += "\n" + includes_of(read(p), seen)
    return out


def filled_in(src):
    return {m.group(1)[1:-1] for m in FILLS.finditer(src)}


def function_body(src, name):
    m = re.search(r"^(?:bool:)?" + re.escape(name) + r"\(.*?^\}", src, re.S | re.M)
    if not m:
        sys.exit(f"placeholder-check: no {name}() in the plugin any more: update this script")
    return m.group(0)


# The functions that put a chat line's slots in (gm_botchat), and the Locker room's
LINE_FILLERS = ["fill", "fill_state", "fill_named_hobby", "fill_persona", "fill_memory"]


def fillers():
    botchat = read(os.path.join(SCRIPTING, "gm_botchat.sma"))
    every = set()
    for f in LINE_FILLERS:
        every |= filled_in(function_body(botchat, f))
    locker = filled_in(function_body(read(os.path.join(INC, "gm_botchat_locker.inc")), "lk_fill"))
    feel = filled_in(function_body(read(os.path.join(SCRIPTING, "gm_careerfeel.sma")), "dead_chat"))
    global REPEAT
    REPEAT = filled_in(function_body(read(os.path.join(INC, "gm_botchat_convo.inc")), "cv_fill"))
    return every, locker, feel


def slots(text):
    """The slots in a chat line's text (its {a|b} choices aren't), and "{{" as one"""
    out = [m.group(1) for m in SLOT.finditer(text)]
    if "{{" in text:
        out.append("{")
    return out


class Report:
    def __init__(self):
        self.errors = 0
        self.lines = 0

    def err(self, where, msg):
        print(f"{where}: error: {msg}")
        self.errors += 1


# The slots gm_botchat_convo.inc cv_fill puts in, only in [r_repeat] (set by fillers())
REPEAT = set()


def check_botchat_file(path, every, locker, r, where_name=None):
    section = None
    name = where_name or os.path.relpath(path, ROOT)
    for n, raw in enumerate(open(path, encoding="utf-8", errors="replace"), 1):
        s = raw.strip()
        if not s or s.startswith(";"):
            continue
        if s.startswith("["):
            section = s[1:s.index("]")].lower() if "]" in s else s
            continue
        if "|" not in s:
            continue
        text = s.split("|", 1)[1]
        # (a reply tag after ">" isn't said)
        text = text.split(">")[0]
        r.lines += 1
        known = every | (locker if section and section.startswith("locker") else set()) | (REPEAT if section == "r_repeat" else set())
        for slot in slots(text):
            if slot == "{":
                r.err(f"{name}:{n}", f"[{section}] '{{{{' is no slot anyone fills: {s}")
            elif slot not in known:
                why = " (a Locker room slot: only [locker_*] lines get it)" if slot in locker else ""
                r.err(f"{name}:{n}", f"[{section}] {{{slot}}} isn't filled by gm_botchat{why}: {s}")


def check_career_feel_ini(path, feel, r):
    """An installed career_feel.ini: "{n}" only on dead= lines (gm_careerfeel dead_chat)"""
    for n, raw in enumerate(open(path, encoding="utf-8", errors="replace"), 1):
        s = raw.strip()
        if not s or s.startswith(";") or "=" not in s:
            continue
        key, val = s.split("=", 1)
        r.lines += 1
        for slot in slots(val):
            if not (key == "dead" and slot in feel):
                r.err(f"{os.path.basename(path)}:{n}", f"{{{slot}}} on a {key}= line isn't filled by gm_careerfeel: {s}")


def check_career_banks(feel, r):
    src = read(LINES_RS)
    for m in re.finditer(r"const ([A-Z_]+): &\[&str\] = &\[(.*?)\];", src, re.S):
        bank, body = m.group(1), m.group(2)
        for t in re.findall(r'"((?:[^"\\]|\\.)*)"', body):
            r.lines += 1
            for slot in slots(t):
                if not (bank.startswith("DEAD_") and slot in feel):
                    where = "only dead chat's {n} is filled (gm_careerfeel dead_chat)" if bank.startswith("DEAD_") else "these lines go out as written"
                    r.err(f"{os.path.relpath(LINES_RS, ROOT)} {bank}", f"{{{slot}}}: {where}: \"{t}\"")
    # (the app leaves "{n}" in for the plugin: feel.rs passes it to lines::dead)
    if "n" not in feel:
        r.err("plugins/scripting/gm_careerfeel.sma", "never puts the clutcher's name in for {n} (career_feel.ini dead= lines have it)")


# Strings in code that aren't chat: log/format text, a name's clan tag, JSON, the guard's own examples
CODE_SKIP = re.compile(r"^\s*//|log_amx|log_to_file|server_print|console_print|\[selftest\]|formatex?\(.*\\\"|json")


CODE_SLOT = re.compile(r"\{([a-z_][a-z0-9_]{0,31})\}")


def selftest_lines(src):
    """Line numbers inside selftest functions (their examples are meant to have slots)"""
    out = set()
    for m in re.finditer(r"^(?:public )?\w*selftest\w*\(.*?^\}", src, re.S | re.M):
        a = src.count("\n", 0, m.start()) + 1
        out |= set(range(a, a + m.group(0).count("\n") + 1))
    return out


def check_code_banks(r):
    for path in sorted(glob.glob(os.path.join(SCRIPTING, "*.sma"))):
        src = read(path)
        unit = includes_of(src)
        known = filled_in(unit)
        if os.path.basename(path) == "gm_botchat.sma":
            for p in glob.glob(os.path.join(INC, "gm_botchat_*.inc")):
                known |= filled_in(read(p))
        skip = selftest_lines(src)
        for n, line in enumerate(src.splitlines(), 1):
            if "{" not in line or n in skip or CODE_SKIP.search(line):
                continue
            for lit in re.findall(r'"((?:[^"^\\]|\^.|\\.)*)"', line):
                r.lines += 1
                for slot in (m.group(1) for m in CODE_SLOT.finditer(lit)):
                    if slot in known:
                        continue
                    r.err(f"{os.path.relpath(path, ROOT)}:{n}", f"\"{{{slot}}}\" in a string, and nothing in this plugin fills it in: {line.strip()[:140]}")


def main(args):
    every, locker, feel = fillers()
    r = Report()
    files = sorted(glob.glob(os.path.join(GM, "botchat*.ini")) + glob.glob(os.path.join(GM, "botchat", "*", "*.ini")))
    for p in files:
        check_botchat_file(p, every, locker, r)
    for p in sorted(glob.glob(os.path.join(GM, "botvoice*.ini"))):
        for n, raw in enumerate(open(p, encoding="utf-8", errors="replace"), 1):
            s = raw.strip()
            if s and not s.startswith(";") and slots(s):
                r.err(f"{os.path.relpath(p, ROOT)}:{n}", f"a slot in a voice line, said as written: {s}")
    check_career_banks(feel, r)
    check_code_banks(r)
    for p in args:
        if os.path.basename(p).lower() == "career_feel.ini":
            check_career_feel_ini(p, feel, r)
        else:
            check_botchat_file(p, every, locker, r, where_name=p)
    print(f"slots filled by gm_botchat: {' '.join(sorted(every))}")
    print(f"  Locker room only: {' '.join(sorted(locker))}; gm_careerfeel: {' '.join(sorted(feel)) or '(none)'}")
    print(f"{r.lines} lines in {len(files) + len(args)} chat file(s), the Career banks and the plugins: {r.errors} errors")
    return 1 if r.errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
