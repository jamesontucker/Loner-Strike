#!/usr/bin/env python3
"""A server's public settings (A2S_RULES) stay small enough to be answered.

Every cvar marked FCVAR_SERVER (the engine's, the bot brain's, the plugins') is a public setting.
On a server on Steam's list, Steam's library answers A2S_RULES with all of them in one answer, and
ReHLDS takes Steam's answers through a 4096-byte buffer (sv_steam3.cpp, GetNextOutgoingPacket): a
longer answer never goes out. The server still answers A2S_INFO and A2S_PLAYER, so it looks fine,
but the Loner-Strike server list reads ls_list from the rules and can't list it ("The server
answered but wouldn't say its settings"). That was 2.0.0: the brain (ReGameDLL ls32) made 151 of
its own cvars public, 5.6 KB of rules (fixed in the brain: its own tests/rules_size.py).

Two checks:

  check-rules-size.py
      The plugins' own share, from their sources (register_cvar / create_cvar with FCVAR_SERVER):
      under PLUGIN_BUDGET bytes. (Release CI.)

  check-rules-size.py --server 127.0.0.1:27015 [--max 3600]
      A running server's real answer (any server: a bench, a sim, a live one, read-only): the
      rules payload under --max bytes, leaving room below the 4096 for a host's own plugins.
      A server off Steam's list (-nomaster) answers through the engine (ReHLDS ls11+), with the
      same settings, so a test server measures what a listed one would send.

Exit 0: fine; 1: over, or no answer (each problem said).
"""
import os
import re
import socket
import struct
import subprocess
import sys
import time

STEAM_BUFFER = 4096   # ReHLDS: CSteam3Server::RunFrame's szOutBuf
SERVER_MAX = 3600     # a whole server's rules, with room for a host's own plugins
PLUGIN_BUDGET = 800   # the plugins Loner-Strike ships, together (every mode's)
VALUE_GUESS = 16      # a value that isn't a literal ("VERSION"): its length guessed

HEADER = b"\xff\xff\xff\xff"
SPLIT = b"\xfe\xff\xff\xff"

REG = re.compile(r'(?:register_cvar|create_cvar)\s*\(\s*("([^"]+)"|\w+)\s*,\s*("([^"]*)"|[\w.]+)\s*,\s*([^,)]*)')


def plugin_cvars(repo):
    """(name, value, file) of each public cvar the shipped plugins register (one per name)."""
    files = subprocess.run(["git", "-C", repo, "ls-files", "*.sma"], capture_output=True, text=True, check=True).stdout.split()
    out = {}
    for f in files:
        if f.startswith(("experiments/", "maps-src/")):
            continue
        with open(os.path.join(repo, f), encoding="utf-8", errors="replace") as fh:
            text = fh.read()
        for m in REG.finditer(text):
            if "FCVAR_SERVER" not in m.group(5):
                continue
            name = m.group(2) or m.group(1)
            value = m.group(4) if m.group(4) is not None else "x" * VALUE_GUESS
            out.setdefault(name, (value, f))
    return [(n, v, f) for n, (v, f) in sorted(out.items())]


def check_plugins(repo):
    cvars = plugin_cvars(repo)
    size = sum(len(n) + 1 + len(v) + 1 for n, v, _ in cvars)
    print(f"plugins' public settings (FCVAR_SERVER): {len(cvars)} cvars, about {size} of {PLUGIN_BUDGET} bytes")
    if size > PLUGIN_BUDGET:
        print(f"FAIL: over the budget: a server's rules over {STEAM_BUFFER} bytes go unanswered on Steam's list. "
              "Register a new cvar public only when something reads it from the rules (the server list reads ls_list, the roles ls_claim)")
        for n, v, f in cvars:
            print(f"  {len(n) + len(v) + 2:4}  {n}  ({f})")
        return 1
    return 0


def _receive(s, until):
    """One answer: a single packet, or a split one put back together (GoldSrc's split format:
    FE FF FF FF, a 4-byte id, a byte with the part's number in its high half and the count in
    its low half). None when nothing (whole) came."""
    parts, count = {}, None
    while time.monotonic() < until:
        s.settimeout(max(0.05, until - time.monotonic()))
        try:
            data = s.recv(65535)
        except socket.timeout:
            break
        if data[:4] == HEADER:
            return data
        if data[:4] == SPLIT and len(data) > 9:
            count = data[8] & 0x0F
            parts[data[8] >> 4] = data[9:]
            if count and len(parts) == count:
                return b"".join(parts[i] for i in range(count))
    return None


def ask_rules(host, port, timeout=3.0):
    """The rules answer's whole payload (header included), or None."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        s.connect((host, port))
        challenge = HEADER
        for _ in range(3):
            s.send(HEADER + b"V" + challenge)
            data = _receive(s, time.monotonic() + timeout)
            if not data or data[:4] != HEADER:
                return None
            if data[4:5] == b"A" and len(data) >= 9:
                challenge = data[5:9]
                continue
            return data if data[4:5] == b"E" else None
    except OSError:
        return None
    finally:
        s.close()
    return None


def rules_of(data):
    """The rules answer as a dict of setting: value."""
    count = struct.unpack("<H", data[5:7])[0]
    items = data[7:].split(b"\x00")
    return {k.decode("latin-1"): v.decode("latin-1") for k, v in list(zip(items[0::2], items[1::2]))[:count]}


def check_server(address, limit, need=()):
    host, _, port = address.rpartition(":")
    data = ask_rules(host or "127.0.0.1", int(port))
    if data is None:
        print(f"FAIL: {address} didn't answer A2S_RULES (a listed server whose rules are over {STEAM_BUFFER} bytes answers none)")
        return 1
    rules = rules_of(data)
    print(f"{address}: {len(rules)} rules, {len(data)} bytes (at most {limit}; Steam's answers stop at {STEAM_BUFFER})")
    bad = 0
    if len(data) > limit:
        print(f"FAIL: {len(data)} bytes is over {limit}")
        bad = 1
    for n in need:
        if n not in rules:
            print(f"FAIL: {n} isn't in the rules")
            bad = 1
    return bad


def main(argv):
    if "--server" in argv:
        address = argv[argv.index("--server") + 1]
        limit = int(argv[argv.index("--max") + 1]) if "--max" in argv else SERVER_MAX
        # (settings something reads from the rules: the server list's ls_list, the roles' ls_claim)
        need = argv[argv.index("--need") + 1].split(",") if "--need" in argv else []
        return check_server(address, limit, need)
    repo = argv[1] if len(argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    return check_plugins(repo)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
