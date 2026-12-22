#!/usr/bin/env python3
"""Checks Loner-Strike's copy of Tauri's NSIS template (app/src-tauri/nsis/installer.nsi).

The copy is Tauri's own template for one tauri-bundler version (the one release.yml's
@tauri-apps/cli builds with) with Loner-Strike's changes, each marked "Loner-Strike:". It fails when:
  - tauri.conf.json doesn't point at the copy, or release.yml's CLI isn't the version the copy is
    from (a newer CLI's template can differ: take its installer.nsi and make the changes again);
  - one of the changes is missing: an upgrade installs in place (no "Already Installed" page, no
    folder page), and the uninstaller's "Put my game back the way Steam had it" (ticked unless
    /KEEPGAME), which hooks.nsh's LS_UNINSTALL_CLEANUP reads, and the note at its end of the game's own
    files only Steam's Verify can put back (LS_VERIFY_NOTE, uninstall.rs VERIFY_FILE);
  - with --tauri <tauri-bundler's installer.nsi>: anything else differs from Tauri's.

  python3 scripts/check-nsis-template.py [--tauri path/to/installer.nsi]
"""
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NSI = os.path.join(ROOT, "app", "src-tauri", "nsis", "installer.nsi")
HOOKS = os.path.join(ROOT, "app", "src-tauri", "nsis", "hooks.nsh")
CONF = os.path.join(ROOT, "app", "src-tauri", "tauri.conf.json")
WF = os.path.join(ROOT, ".github", "workflows", "release.yml")
# the CLI the copy's template came from, and that template's bundler
CLI = "2.12.4"
BUNDLER = "2.10.4"

problems = []
nsi = open(NSI, encoding="utf-8").read()
hooks = open(HOOKS, encoding="utf-8").read()
conf = json.load(open(CONF, encoding="utf-8"))
wf = open(WF, encoding="utf-8").read()

if conf.get("bundle", {}).get("windows", {}).get("nsis", {}).get("template") != "./nsis/installer.nsi":
    problems.append("tauri.conf.json bundle > windows > nsis > template isn't ./nsis/installer.nsi")
clis = set(re.findall(r"@tauri-apps/cli@([0-9.]+)", wf))
if clis != {CLI}:
    problems.append(f"release.yml builds with @tauri-apps/cli {sorted(clis)}, the template is from {CLI} (tauri-bundler {BUNDLER}): take the new one's installer.nsi and make the Loner-Strike: changes again")
if f"tauri-bundler {BUNDLER}" not in nsi:
    problems.append(f"installer.nsi doesn't say it's from tauri-bundler {BUNDLER}")

def need(what, ok):
    if not ok:
        problems.append(what)

up = re.search(r"; Upgrading\n  \$\{ElseIf\} \$R0 = 1\n(.*?)\n  ; Downgrading", nsi, re.S)
need("an upgrade (PageReinstall's $R0 = 1) has to skip the page: StrCpy $LSUpgrade 1, then Abort, first", up and re.match(r"\s*;[^\n]*\n\s*StrCpy \$LSUpgrade 1\n\s*Abort\n", up.group(1)))
need("the folder page has to be skipped on an upgrade (SkipIfPassiveOrUpgrade)", "!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassiveOrUpgrade\n!insertmacro MUI_PAGE_DIRECTORY" in nsi and "${IfThen} $LSUpgrade = 1  ${|} Abort ${|}" in nsi)
need("the uninstaller's Put my game back box", "Put my game back the way Steam had it" in nsi and "Pop $RestoreGameCheckbox" in nsi)
# (its parent is the inner dialog, found again: $1 holds the font by then, and a box made with the font as
# its parent is never created; r63 Windows bench)
box = re.search(r'Put my game back the way Steam had it[^"]*", i \$\{__NSD_CheckBox_STYLE\}, i r4, i r5, i r6, i r7, p (r\d)', nsi)
need("the box's parent is the inner dialog found again (FindWindow into that register), not $1", box and box.group(1) != "r1" and f'FindWindow ${box.group(1)[1]} "#32770" "" $HWNDPARENT' in nsi)
need("the box is read on leaving the page, only when it was made", re.search(r"\$\{If\} \$RestoreGameCheckbox <> 0\n\s*SendMessage \$RestoreGameCheckbox \$\{BM_GETCHECK\} 0 0 \$RestoreGameCheckboxState", nsi))
need("ticked by default and unticked by /KEEPGAME (un.onInit)", re.search(r'StrCpy \$RestoreGameCheckboxState 1\n\s*\$\{GetOptions\} \$CMDLINE "/KEEPGAME"', nsi))
need("hooks.nsh runs the cleanup before the files go (PREUNINSTALL, LS_UNINSTALL_CLEANUP)", re.search(r"!macro NSIS_HOOK_PREUNINSTALL\n(?:.*\n)*?\s*!insertmacro LS_UNINSTALL_CLEANUP", hooks))
need("the cleanup never runs on an update and reads the box", "${If} $UpdateMode <> 1" in hooks and "$RestoreGameCheckboxState = 1" in hooks and "--uninstall-cleanup" in hooks)
# (r63d: what only Steam's Verify can put back, said at the end; the file is uninstall.rs VERIFY_FILE)
UNINSTALL_RS = open(os.path.join(ROOT, "app", "src-tauri", "src", "uninstall.rs"), encoding="utf-8").read()
verify_file = re.search(r'pub const VERIFY_FILE: &str = "([^"]+)";', UNINSTALL_RS)
need("uninstall.rs names the file it leaves for the uninstaller (VERIFY_FILE)", verify_file)
need("hooks.nsh shows that file at the uninstall's end (POSTUNINSTALL, LS_VERIFY_NOTE), never on an update, and deletes it",
     verify_file
     and re.search(r"!macro NSIS_HOOK_POSTUNINSTALL\n\s*!insertmacro LS_VERIFY_NOTE", hooks)
     and re.search(r"!macro LS_VERIFY_NOTE\n\s*\$\{If\} \$UpdateMode <> 1", hooks)
     and hooks.count("$TEMP\\" + verify_file.group(1)) >= 3
     and "/SD IDOK" in hooks)
# (r65 Windows bench: the firewall rules are their own step, ticked box or not, said before Windows'
# prompt comes, and still there: named, Retry or Cancel; the file and codes are uninstall.rs's)
fw_file = re.search(r'pub const FIREWALL_FILE: &str = "([^"]+)";', UNINSTALL_RS)
fw_codes = [re.search(rf"pub const {c}: i32 = (\d+);", UNINSTALL_RS) for c in ("FIREWALL_DECLINED", "FIREWALL_FAILED")]
cleanup = re.search(r"!macro LS_UNINSTALL_CLEANUP\n(.*?)!macroend", hooks, re.S)
cleanup = cleanup.group(1) if cleanup else ""
box_block = re.search(r"\$\{If\} \$RestoreGameCheckboxState = 1\n(.*?)\n    \$\{EndIf\}\n", cleanup, re.S)
need("hooks.nsh removes the firewall rules in their own step (--uninstall-cleanup --firewall), outside the Put my game back box's block",
     '--uninstall-cleanup --firewall\' $R8' in cleanup and box_block and "--firewall" not in box_block.group(1))
need("...says what Windows' prompt is for before it comes", re.search(r'DetailPrint "[^"]*Windows PowerShell[^"]*"\n\s*ls_firewall_again:', cleanup))
need("...and when they're still there names them (the file uninstall.rs writes) with Retry/Cancel, silent: Cancel",
     fw_file and all(fw_codes)
     and cleanup.count("$TEMP\\" + fw_file.group(1)) >= 2
     and f"$R8 >= {fw_codes[0].group(1)}" in cleanup and f"$R8 = {fw_codes[0].group(1)}" in cleanup
     and int(fw_codes[1].group(1)) > int(fw_codes[0].group(1))
     and re.search(r'MessageBox MB_RETRYCANCEL\|MB_ICONEXCLAMATION "Loner-Strike\'s firewall rules are still[^"]*Inbound Rules[^"]*\$R6" /SD IDCANCEL IDRETRY ls_firewall_again', cleanup))

if "--tauri" in sys.argv:
    theirs = open(sys.argv[sys.argv.index("--tauri") + 1], encoding="utf-8").read().splitlines()
    import difflib
    mine = nsi.splitlines()
    # (the header and every line in a Loner-Strike: block are ours)
    extra = [l for l in difflib.unified_diff(theirs, mine, lineterm="", n=0) if l.startswith(("+", "-")) and not l.startswith(("+++", "---"))]
    allowed = re.compile(r"^\+(;.*|\s*;.*|\s*StrCpy \$LSUpgrade 1|\s*Abort|Var (LSUpgrade|RestoreGameCheckbox|RestoreGameCheckboxState)|\s*IntOp \$[567] .*|\s*FindWindow \$8 \"#32770\" \"\" \$HWNDPARENT|\s*\$\{If\} \$RestoreGameCheckbox <> 0|\s*System::Call 'user32::CreateWindowEx.*Put my game back.*|\s*Pop \$RestoreGameCheckbox|\s*SendMessage \$RestoreGameCheckbox .*|\s*\$\{If\} \$RestoreGameCheckboxState = 1|\s*\$\{EndIf\}|\s*StrCpy \$RestoreGameCheckboxState [01]|\s*\$\{GetOptions\} \$CMDLINE \"/KEEPGAME\" \$R0|\s*\$\{IfNot\} \$\{Errors\}|Function SkipIfPassiveOrUpgrade|\s*\$\{IfThen\} \$(PassiveMode|LSUpgrade) = 1  \$\{\|\} Abort \$\{\|\}|FunctionEnd|!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassiveOrUpgrade|\s*)$")
    for l in extra:
        if l.startswith("-") and l != "-!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive":
            problems.append(f"a line of Tauri's is gone: {l[1:]}")
        elif l.startswith("+") and not allowed.match(l):
            problems.append(f"a change that isn't one of Loner-Strike's: {l[1:]}")

for p in problems:
    print(f"::error::{p}")
if problems:
    sys.exit(1)
print("installer.nsi: Tauri's template with Loner-Strike's changes (in-place upgrade, Put my game back)")
