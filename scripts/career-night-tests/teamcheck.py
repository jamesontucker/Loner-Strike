#!/usr/bin/env python3
"""teamcheck.py: did a Career night start with the right teams? Run on a night's logs and files after
it (the bench night runner and the PC local-game test call it).

  teamcheck.py <career_match.ini> <person name(s), comma-separated, or -> <dir with the night's logs and json>
  (a co-op night: the host and the friends; humans= in the night's file names the friends too)

Checks, each from its own source:
  1. gm_scrim's line in the AMX log (amx_*.log), "lineup at the start (ok)", from the server's player list
     as the first live round began: each clan on one side, the two on different sides.
  2. The game's own log (hl_*.log, the game DLL's lines, not gm_scrim's): every kill in the first
     half names both players' teams; each clan's players are on one team all half and the
     clans on different teams; the person is on their clan's.
  3. career_result.json (else career_live.json): lineup.ok 1, and its CT/T lists each one clan.
Prints what it found and exits 1 on any failure.
"""
import glob
import json
import os
import re
import sys


def ini(path):
    kv = {}
    for line in open(path, encoding='latin-1'):
        line = line.strip()
        if '=' in line and not line.startswith(';'):
            k, v = line.split('=', 1)
            kv[k.strip()] = v.strip()
    return kv


def main():
    ini_path, person, d = sys.argv[1:4]
    m = ini(ini_path)
    clans = [set(x for x in m.get('bots%d' % c, '').split(',') if x) for c in (0, 1)]
    human = int(m.get('human', '-1'))
    people = [p for p in person.split(',') if p and p != '-']
    if human in (0, 1):
        clans[human].update(people)
        # (a co-op night: humans=<SteamID>|<game name>|<pos>;... play for the person's clan)
        for h in m.get('humans', '').split(';'):
            f = h.split('|')
            if len(f) >= 2 and f[1]:
                clans[human].add(f[1])
    names = [m.get('team0', 'Team 1'), m.get('team1', 'Team 2')]
    fails = []

    def clan_of(n):
        for c in (0, 1):
            if n in clans[c]:
                return c
        return -1

    # 1. the AMX log's lineup line (amx_*.log; the game's own log is hl_*.log)
    def read(pat):
        return ''.join(open(f, encoding='latin-1', errors='replace').read() for f in sorted(glob.glob(os.path.join(d, pat))))
    amx = read('amx_*.log')
    hl = read('hl_*.log')
    ln = re.findall(r'L (\S+ - \S+): .*lineup at the start \((ok|WRONG)\): CT ([^:]*): (.*?) \| T ([^:]*): (.*)', amx)
    start = None
    if not ln:
        fails.append('no "lineup at the start" line in the AMX log')
    else:
        start, ok, ct_clan, ct, t_clan, t = ln[0]
        print('lineup line:', ok, '| CT', ct_clan, ':', ct, '| T', t_clan, ':', t.strip())
        if ok != 'ok':
            fails.append('gm_scrim says the lineup was WRONG')
        sizes = [len([x for x in lst.split(', ') if x.strip()]) for lst in (ct, t)]
        if sizes[0] != sizes[1]:
            fails.append('the sides are not the same size at the start: CT %d, T %d' % tuple(sizes))
        for side, lst in (('CT', ct), ('T', t)):
            cs = {clan_of(x.strip()) for x in lst.split(', ') if x.strip()}
            if len(cs) != 1 or -1 in cs:
                fails.append('%s at the start is not one clan of tonight: %s' % (side, lst.strip()))
    for mv in re.findall(r'Career night [^:]*: (.*) \((.*)\) was on (CT|T), moved to (CT|T)', amx):
        print('moved (warmup or going live):', ' '.join(mv))

    # 2. the game's own log: teams in the first half's kills, from the first live round (the lineup
    # line's time; without it, from the warmup's end: mp_round_infinite back to 0)
    half = int(m.get('maxrounds', '30')) // 2
    teams = {}
    rounds = 0
    live = False
    stamp = re.compile(r'^L (\S+ - \S+):')
    for line in hl.splitlines():
        st = stamp.match(line)
        if not live:
            if start and st and st.group(1) >= start:
                live = True
            elif not start and 'Server cvar "mp_round_infinite" = "0"' in line:
                live = True
            if not live:
                continue
        if 'World triggered "Round_Start"' in line:
            rounds += 1
            if rounds > half:
                break
        k = re.search(r'"(.+?)<\d+><[^>]*><(CT|TERRORIST)>" killed "(.+?)<\d+><[^>]*><(CT|TERRORIST)>"', line)
        if k:
            for n, tm in ((k.group(1), k.group(2)), (k.group(3), k.group(4))):
                teams.setdefault(n, set()).add(tm)
    if not teams:
        fails.append('no kills with teams in the first half of the game log')
    side_of = {0: set(), 1: set()}
    for n, ts in sorted(teams.items()):
        c = clan_of(n)
        if len(ts) > 1:
            fails.append('%s on both teams in the first half' % n)
        if c < 0:
            fails.append('%s played but is not one of tonight\'s players' % n)
            continue
        side_of[c] |= ts
    print('first half from kills: %s %s, %s %s (%d players seen, %d rounds)' % (names[0], sorted(side_of[0]), names[1], sorted(side_of[1]), len(teams), rounds))
    if len(side_of[0]) != 1 or len(side_of[1]) != 1 or side_of[0] == side_of[1]:
        fails.append('the clans did not play the first half on two different teams')
    for who in people:
        if human in (0, 1) and who in teams and teams[who] != side_of[human]:
            fails.append('%s played on %s, their clan on %s' % (who, teams[who], side_of[human]))

    # 3. the result's lineup
    js = None
    for f in ('career_result.json', 'career_live.json'):
        p = os.path.join(d, f)
        if os.path.exists(p):
            js = json.load(open(p, encoding='latin-1'))
            print(f, 'complete', js.get('complete'), 'score', js.get('score'), 'lineup', js.get('lineup'))
            break
    if not js:
        fails.append('no career_result.json / career_live.json')
    else:
        lu = js.get('lineup') or {}
        if lu.get('ok') != 1:
            fails.append('result lineup.ok is %r' % lu.get('ok'))
        for side in ('ct', 't'):
            cs = {clan_of(x) for x in lu.get(side, [])}
            if len(cs) != 1 or -1 in cs:
                fails.append('result lineup %s is not one clan: %s' % (side, lu.get(side)))
    for f in fails:
        print('FAIL', f)
    print('TEAMCHECK', 'PASS' if not fails else 'FAIL')
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main())
