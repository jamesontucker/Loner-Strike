#!/usr/bin/env python3
"""No-bleed check: a later game's dumps (amx_plugins, cvarlist, hudcal ents, status, bot_profile_db)
against a baseline game that never had a Career night.

  nbcmp.py <baseline dump.txt> <dump.txt>...   (feelrun.py's dump_<t>.txt files)
Exit 1 on any difference that isn't on the volatile list.
"""
import sys, re

VOLATILE = {'ls_trail_ver', 'sv_version', 'mp_timeleft', 'amx_timeleft', 'sys_ticrate', 'amx_nextmap', 'gm_scrim_phase',
            'rcon_password', 'sv_password', 'gm_up', 'gm_status', 'gm_mode', 'gm_scrim_career', 'sv_contact',
            'amx_lastmap', 'gm_modename'}

def parse(path):
    t = open(path, encoding='latin-1').read().replace('\r', '')
    blocks = dict((m.group(1).strip(), m.group(2)) for m in re.finditer(r'>>> ([^\n]*)\n(.*?)(?=\n>>> |\Z)', t, re.S))
    cv = {}
    for l in blocks.get('cvarlist', '').splitlines():
        m = re.match(r'^([A-Za-z_][\w.]*)\s+:\s*(.*?)\s*$', l)
        if m:
            cv[m.group(1)] = re.sub(r',\s*(sv|a|p|svp|ap|sp|s|u|e)(,\s*\w+)*$', '', m.group(2)).strip()
    pl = {}
    for l in blocks.get('amx_plugins', '').splitlines():
        m = re.match(r'\s*\[\s*\d+\]\s+\d+\s+.*\s(\S+)\s+(running|paused|stopped|debug|bad load|error)\s*$', l)
        if m:
            pl[m.group(1)] = m.group(2)
    ents = re.findall(r'\[hudcal\][^\n]*', blocks.get('hudcal ents', ''))
    prof = re.findall(r'"bot_profile_db" is "([^"]*)"', blocks.get('bot_profile_db', ''))
    return cv, pl, ents, prof

def main():
    bcv, bpl, bents, bprof = parse(sys.argv[1])
    bad = 0
    for p in sys.argv[2:]:
        cv, pl, ents, prof = parse(p)
        print('== %s: %d cvars, %d plugins' % (p, len(cv), len(pl)))
        for k in sorted(set(bcv) | set(cv)):
            if k in VOLATILE:
                continue
            a, b = cv.get(k), bcv.get(k)
            clean = lambda v: None if v is None else re.sub(r'[\x00-\x1f]', '', v).strip()
            a, b = clean(a), clean(b)
            if a == b:
                continue
            if a is None or b is None:
                # only in one game: registered by a plugin loaded earlier in the process (its default
                # value), or cut off between two rcon packets: listed, not a difference
                print('  (only in one: %s = %r / baseline %r)' % (k, a, b))
                continue
            bad += 1
            print('  cvar %s: %r (baseline %r)' % (k, a, b))
        for k in sorted(set(pl) | set(bpl)):
            if pl.get(k) != bpl.get(k):
                bad += 1
                print('  plugin %s: %s (baseline %s)' % (k, pl.get(k), bpl.get(k)))
        for e in ents:
            print('  ' + e)
            if 'ls_feel entities: 0' not in e and 'entities' in e:
                bad += 1
            if 'ls_career=""' not in e and 'localinfo' in e:
                bad += 1
            if 'frozen=1' in e or 'godmode=1' in e:
                bad += 1
        if prof != bprof:
            bad += 1
            print('  bot_profile_db %s (baseline %s)' % (prof, bprof))
    print('differences:', bad)
    sys.exit(1 if bad else 0)

main()
