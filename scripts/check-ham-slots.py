#!/usr/bin/env python3
"""Fails when two different Ham ids that name the same vtable slot are hooked on players (or two on other
entities) anywhere in the plugins we ship (plugins/scripting, mods/*, the DICE patches).

Hamsandwich keeps its hooks per Ham id. Two ids on one slot of one class's vtable make two hooks
stacked on that slot, and at a map change hamsandwich takes them out by id, lowest first. When the
hook on top has the higher id, it puts the freed trampoline of the one under it back into the
vtable, and the next map's first call through that slot jumps into freed memory. The 2.0 Zombie
Escape crash (2026-12-22) worked this way: ZP 5.0's cs_maxspeed_api hooks CBasePlayer::ResetMaxSpeed as
Ham_Item_PreFrame (slot 69, the same as Ham_CS_Player_ResetMaxSpeed). gm_ze, loaded after it, hooked
the slot as Ham_CS_Player_ResetMaxSpeed. After every ZE map change the host's spawn ran CKnife::Deploy,
CSmokeGrenade::Deploy or a garbage address with the player as `this`.

Rule: for every slot, all the plugins we ship use one Ham id. CBasePlayer::ResetMaxSpeed is
Ham_Item_PreFrame, as the third-party mods (ZP 4.3, ZP 5.0, Deathrace) have it. Ours follow, and the
bundled mods that had Ham_CS_Player_ResetMaxSpeed carry an [LS patch].
A slot is checked per kind of entity: players (RegisterHamPlayer, RegisterHamBots, RegisterHamFromEntity,
RegisterHam on "player") and everything else (weapons, items, map entities). Slot 78 is Ham_Player_PreThink
on a player and Ham_CS_Item_GetMaxSpeed on a weapon: different vtables, no stacking.
Only hook registrations count (RegisterHam, RegisterHamPlayer, RegisterHamBots, RegisterHamFromEntity,
including Ham ids put in a variable or a #define first). ExecuteHam/ExecuteHamB and the other calls
make no hook: they call the slot with either id.

The slots come from AMX Mod X 1.10's gamedata (data/gamedata/common.games/virtual.games/cstrike/
offsets-common.txt, windows; linux and mac are the same). SLOTS lists only the slots with two or
more names.

  python3 scripts/check-ham-slots.py      # exit 1 on a finding
"""
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# gamedata name -> slot, only the slots more than one Ham id names (cstrike)
SLOTS = {
    59: ['changeyaw', 'item_addtoplayer'],
    60: ['hashumangibs', 'item_addduplicate'],
    61: ['hasaliengibs', 'item_getiteminfo'],
    62: ['fademonster', 'item_candeploy'],
    63: ['gibmonster', 'cstrike_item_candrop'],
    64: ['getdeathactivity', 'item_deploy'],
    65: ['becomedead', 'cstrike_item_isweapon'],
    66: ['player_shouldfadeondeath', 'item_canholster'],
    67: ['irelationship', 'item_holster'],
    68: ['painsound', 'item_updateiteminfo'],
    69: ['item_preframe', 'cstrike_player_resetmaxspeed'],
    70: ['reportaistate', 'item_postframe'],
    71: ['monsterinitdead', 'item_drop'],
    72: ['look', 'item_kill'],
    73: ['bestvisibleenemy', 'item_attachtoplayer'],
    74: ['fvecinviewcone', 'item_primaryammoindex'],
    75: ['finviewcone', 'item_secondaryammoindex'],
    76: ['player_jump', 'item_updateclientdata'],
    77: ['player_duck', 'item_getweaponptr'],
    78: ['player_prethink', 'cstrike_item_getmaxspeed'],
    79: ['player_postthink', 'item_itemslot'],
    80: ['player_getgunposition', 'weapon_extractammo'],
    81: ['weapon_extractclipammo', 'cstrike_player_isbot'],
    82: ['player_updateclientdata', 'weapon_addweapon'],
    83: ['player_impulsecommands', 'weapon_playemptysound'],
    84: ['weapon_resetemptysound', 'cstrike_roundrespawn'],
    85: ['cstrike_weapon_sendweaponanim', 'cstrike_player_getautoaimvector'],
    86: ['weapon_isusable', 'cstrike_player_blind'],
    87: ['weapon_primaryattack', 'cstrike_player_ontouchingweapon'],
}
SLOT_OF = {name: slot for slot, names in SLOTS.items() for name in names}

REG = re.compile(r'\bRegisterHam(Player|Bots|FromEntity)?\s*\(\s*(?:Ham:)?\s*(\w+)\s*,\s*([^,)]*)')
ALIAS = re.compile(r'(?:\bnew\s+(?:const\s+)?Ham:|#define\s+)(\w+)\s*=?\s*(Ham_\w+)')


def gamedata_name(ham):
    n = ham[len('Ham_'):].lower()
    if n.startswith('cs_'):
        n = 'cstrike_' + n[3:]
    return n


def shipped_files():
    out = subprocess.run(['git', 'ls-files', 'plugins', 'mods'], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    return [f for f in out.split('\n') if f.endswith(('.sma', '.inc', '.sma.patch', '.inc.patch'))]


def code_lines(path, text):
    """(line number, text) of the code: a patch's context and added lines, not its removed ones"""
    for n, line in enumerate(text.split('\n'), 1):
        if path.endswith('.patch'):
            if line.startswith(('---', '+++', '-', '@@')):
                continue
            line = line[1:]
        s = line.strip()
        if s.startswith('//') or s.startswith('*') or s.startswith('/*'):
            continue
        yield n, line.split('//')[0]


def main():
    uses = {}  # slot -> {ham id -> [where]}
    for f in shipped_files():
        text = open(os.path.join(ROOT, f), encoding='utf-8', errors='replace').read()
        lines = list(code_lines(f, text))
        alias = {}
        for _, line in lines:
            for m in ALIAS.finditer(line):
                alias[m.group(1)] = m.group(2)
        for n, line in lines:
            for m in REG.finditer(line):
                ham = alias.get(m.group(2), m.group(2))
                kind = 'players' if m.group(1) or m.group(3).strip() == '"player"' else 'other entities'
                if not ham.startswith('Ham_'):
                    continue  # (a variable from an array: those name their ids where the array is)
                slot = SLOT_OF.get(gamedata_name(ham))
                if slot is not None:
                    uses.setdefault((kind, slot), {}).setdefault(ham, []).append('%s:%d' % (f, n))
    bad = 0
    for (kind, slot), ids in sorted(uses.items()):
        if len(ids) > 1:
            bad += 1
            print('vtable slot %d is hooked on %s under %d Ham ids (one id per slot: see this script\'s notes):' % (slot, kind, len(ids)))
            for ham, where in sorted(ids.items()):
                for w in where:
                    print('  %-32s %s' % (ham, w))
    if bad:
        return 1
    print('check-ham-slots: one Ham id per vtable slot (%d shared slots hooked)' % len(uses))
    return 0


if __name__ == '__main__':
    sys.exit(main())
