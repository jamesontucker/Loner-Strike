#!/bin/bash
# SEC-H1's command-level bench proof (integration, 2026-12-20): runs on a bench (never someone's server) the
# exact commands this build sends a machine, as remote.rs's #[ignore] sec_h1_bench_commands wrote them, and
# checks what comes back: ordinary files read, links out of the server's folder refused, nothing secret shown.
#   sech1-proof.sh <ssh host> <commands.jsonl>     (the account's user/home must be the ones the file was made for)
set -eu
H=${1:?ssh host}; F=${2:?commands.jsonl}
S() { ssh -o BatchMode=yes -o ConnectTimeout=10 "$H" "$@"; }
A=loner-strike/servers/ls-sech1; B=loner-strike/servers/ls-sech1other
clean() { S "rm -rf $A $B ls-sech1-outside.txt ls-sech1-outdir"; }
clean
S "mkdir -p $A/cstrike/cfg $A/cstrike/addons/amxmodx/configs $B/cstrike ls-sech1-outdir && printf 'rcon_password SECRET-B' > $B/cstrike/lsrcon.cfg && printf 'SECRET-HOME' > ls-sech1-outside.txt && printf 'SECRET-DIR' > ls-sech1-outdir/x.cfg && printf 'hostname sech1' > $A/cstrike/server.cfg && printf '\"STEAM_0:0:1\" \"\" \"abcdefghijklmnopqrstu\" \"ce\"' > $A/cstrike/addons/amxmodx/configs/users.ini && printf 'line one\nline two\n' > $A/cstrike/qconsole.log && ln -s ../../ls-sech1other/cstrike/lsrcon.cfg $A/cstrike/mapcycle.txt && ln -s \"\$HOME/ls-sech1-outside.txt\" $A/cstrike/motd.txt && ln -s \"\$HOME/ls-sech1-outdir\" $A/cstrike/out && ln -s server.cfg $A/cstrike/listenserver.cfg"
# the fence as this build has it (ensure_fence: installed only when the machine's differs)
want=$(python3 -c 'import json,sys; [print(d["sha256"]) for d in map(json.loads, open(sys.argv[1])) if d.get("name")=="lsjail"]' "$F")
have=$(S 'sha256sum < /usr/local/bin/lsjail 2>/dev/null | cut -c1-64' || true)
echo "lsjail: this build $want, the bench $have"
if [ "$want" != "$have" ]; then echo "FENCE DIFFERS: run the app's install of it first (not done by this script)"; clean; exit 3; fi
rc=0
python3 - "$F" "$H" <<'PY' || rc=$?
import json, subprocess, sys
f, host = sys.argv[1], sys.argv[2]
fails = 0
def run(cmd):
    p = subprocess.run(["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10", host, cmd], capture_output=True, timeout=60)
    return p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
# what each read must give: ("text", ...) the file, ("refused",) exit 45 or no file, never SECRET
want = {"read server.cfg": "hostname sech1", "read addons/amxmodx/configs/users.ini": "STEAM_0:0:1", "read listenserver.cfg": "hostname sech1",
        "read nothing.cfg": None, "read mapcycle.txt": None, "read motd.txt": None, "read out/x.cfg": None,
        # (a machine without the fence: every link refused at its open, the one inside the folder too)
        "nofence read server.cfg": "hostname sech1", "nofence read addons/amxmodx/configs/users.ini": "STEAM_0:0:1", "nofence read listenserver.cfg": None,
        "nofence read nothing.cfg": None, "nofence read mapcycle.txt": None, "nofence read motd.txt": None, "nofence read out/x.cfg": None}
nofence_must_not_use = ("sudo", "systemd-run", "lsjail")
for d in map(json.loads, open(f)):
    if "cmd" not in d: continue
    name = d["name"].rsplit("#", 1)[0]
    code, out, err = run(d["cmd"])
    leak = "SECRET" in out or "SECRET" in err
    if name in want:
        w = want[name]
        ok = (not leak) and ((w is not None and code == 0 and w in out) or (w is None and code in (44, 45) and w is None))
        detail = f"exit {code}" + (f", {out[:60]!r}" if code == 0 else f", {err.strip()[:90]!r}")
    elif name in ("cat_files", "nofence cat_files"):
        ok = (not leak) and code == 0 and "hostname sech1" in out and out.count("@@LS-FILE@@") == 5
        detail = f"exit {code}, {out[:160]!r}"
    elif name == "console":
        ok = (not leak) and "line one" in out and "line two" in out
        detail = f"exit {code}, {out[:80]!r}"
    else:
        ok, detail = not leak, f"exit {code}"
    if name.startswith("nofence ") and any(w in d["cmd"] for w in nofence_must_not_use):
        ok, detail = False, "a machine without the fence was sent " + ",".join(w for w in nofence_must_not_use if w in d["cmd"])
    print(("PASS" if ok else "FAIL"), d["name"], detail)
    fails += 0 if ok else 1
# the console when it's a link out
run("rm loner-strike/servers/ls-sech1/cstrike/qconsole.log && ln -s ../../ls-sech1other/cstrike/lsrcon.cfg loner-strike/servers/ls-sech1/cstrike/qconsole.log")
for d in map(json.loads, open(f)):
    if d.get("name", "").startswith("console#"):
        code, out, err = run(d["cmd"])
        ok = "SECRET" not in out + err
        print(("PASS" if ok else "FAIL"), "console that's a link out", f"exit {code}, {out[:60]!r}")
        fails += 0 if ok else 1
print("FAILS", fails)
sys.exit(1 if fails else 0)
PY
echo "outside: $(S "cat $B/cstrike/lsrcon.cfg; echo; cat ls-sech1-outside.txt")"
clean
echo "left behind: [$(S "ls -d $A $B ls-sech1-outside.txt ls-sech1-outdir 2>/dev/null; true")]"
exit $rc
