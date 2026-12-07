# Weapon Studio's "weapon" kind on the list service: what a weapon package may hold, and its entry.
#   cd services/serverlist && python3 -m unittest test_weapons
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import community as cm  # noqa: E402


class WeaponKind(unittest.TestCase):
    def test_paths(self):
        ok = ["weapons/weapons.ini", "models/lsw/gb42/v_plasma.mdl", "sound/lsw/gb42/fire.wav", "sprites/lsw/gb42/hud.spr", "sprites/weapon_lsw_gb42_plasma.txt", "weapons/preview.png", "readme.txt", "loner-strike.json"]
        for p in ok:
            self.assertTrue(cm.allowed_path("weapon", p), p)
        for p in ["addons/amxmodx/plugins/x.amxx", "sprites/hud.txt", "sprites/weapon_ak47.txt", "maps/de_x.bsp", "weapons/x.sma"]:
            self.assertFalse(cm.allowed_path("weapon", p), p)

    def test_entry(self):
        raw = {"kind": "weapon", "name": "Plasma", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "weapons": [{"name": "gb42_plasma", "model": True, "sounds": 1}]}
        it = cm.package_item(json.dumps({"schema": 1, "item": raw}).encode(), "weapon")
        self.assertEqual(it["weapons"], [{"name": "gb42_plasma", "model": True, "sounds": 1}])
        for bad in ["plasma", "gb0_x", "gb42_" + "x" * 30]:
            with self.assertRaises(Exception):
                cm.package_item(json.dumps({"schema": 1, "item": dict(raw, weapons=[{"name": bad}])}).encode(), "weapon")
        with self.assertRaises(Exception):
            cm.package_item(json.dumps({"schema": 1, "item": dict(raw, weapons=[])}).encode(), "weapon")
        self.assertIn("weapon", cm.KINDS)

    def test_a_weapon_brings_the_creatures_it_spawns(self):
        self.assertTrue(cm.allowed_path("weapon", "creatures/creatures.ini"))
        self.assertTrue(cm.allowed_path("weapon", "models/gb42/imp.mdl"))
        raw = {"kind": "weapon", "name": "Summoner", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "weapons": [{"name": "gb42_summoner", "model": False, "sounds": 0}], "creatures": [{"name": "gb42.imp", "model": False, "sounds": 0}]}
        it = cm.package_item(json.dumps({"schema": 1, "item": raw}).encode(), "weapon")
        self.assertEqual(it["creatures"][0]["name"], "gb42.imp")

    def test_logic_in_a_weapon_package(self):
        self.assertTrue(cm.allowed_path("weapon", "logic/lsw_gb42_disc.graph.json"))
        self.assertFalse(cm.allowed_path("weapon", "logic/other.graph.json"))

    def test_maps_modes_and_creatures_carry_weapons(self):
        for kind in ("map", "mode", "creature"):
            for p in ["weapons/weapons.ini", "models/lsw/gb42/v_plasma.mdl", "sound/lsw/gb42/fire.wav", "sprites/lsw/gb42/hud.spr", "sprites/weapon_lsw_gb42_plasma.txt"]:
                self.assertTrue(cm.allowed_path(kind, p), (kind, p))
            self.assertFalse(cm.allowed_path(kind, "weapons/x.amxx"), kind)
        # logic graphs travel with modes and creatures (the installing app builds them), not maps
        self.assertTrue(cm.allowed_path("mode", "weapons/logic/lsw_gb42_disc.graph.json"))
        self.assertTrue(cm.allowed_path("creature", "weapons/logic/lsw_gb42_disc.graph.json"))
        self.assertFalse(cm.allowed_path("map", "weapons/logic/lsw_gb42_disc.graph.json"))
        self.assertTrue(cm.allowed_path("class", "weapons/logic/lsw_gb42_disc.graph.json"))
        self.assertFalse(cm.allowed_path("class", "weapons/logic/other.graph.json"))
        # an NPC's or marker's sprite in a prefab, as in a map or mode
        for kind in ("map", "mode", "prefab"):
            self.assertTrue(cm.allowed_path(kind, "sprites/gb42/goal.spr"), kind)
        self.assertFalse(cm.allowed_path("prefab", "sprites/gb42/goal.txt"))
        # prefabs carry the weapons and items they place, with their logic
        self.assertTrue(cm.allowed_path("prefab", "weapons/weapons.ini"))
        self.assertTrue(cm.allowed_path("prefab", "weapons/logic/lsw_gb42_disc.graph.json"))
        self.assertFalse(cm.allowed_path("spray", "weapons/weapons.ini"))

    def test_entries_name_the_weapons_they_need(self):
        raw = {"kind": "mode", "name": "Disc wars", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "mode": {"id": "discwars", "plugins": [], "review": "none", "maps": []},
               "weapons": [{"name": "gb42_plasma", "model": True, "sounds": 0}], "needsWeapons": ["gb7_disc", "gb7_disc", "gb42_plasma"]}
        it = cm.package_item(json.dumps({"schema": 1, "item": raw}).encode(), "mode")
        self.assertEqual(it["weapons"][0]["name"], "gb42_plasma")
        self.assertEqual(it["needsWeapons"], ["gb7_disc"])
        for bad in [["disc"], ["gb0_x"], [5]]:
            with self.assertRaises(Exception):
                cm.package_item(json.dumps({"schema": 1, "item": dict(raw, needsWeapons=bad)}).encode(), "mode")
        with self.assertRaises(Exception):
            cm.package_item(json.dumps({"schema": 1, "item": dict(raw, kind="spray", needsWeapons=["gb7_disc"])}).encode(), "spray")

    def test_weapons_are_named_for_the_submitter(self):
        raw = {"kind": "weapon", "name": "Plasma", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "weapons": [{"name": "gb42_plasma", "model": True, "sounds": 1}]}
        man = json.dumps({"schema": 1, "item": raw}).encode()
        facts = {"kind": "weapon", "file": {"id": 9, "md5": "0" * 32}, "title": "Plasma", "author": "jam", "screenshots": [], "submitterId": 42}
        it = cm.build_item("Mod", 5, facts, {"weapons/weapons.ini": 10}, man)
        self.assertEqual(it["weapons"][0]["name"], "gb42_plasma")
        for sid in (7, 0, None):
            with self.assertRaises(cm.Reject):
                cm.build_item("Mod", 5, dict(facts, submitterId=sid), {"weapons/weapons.ini": 10}, man)

    def test_logic_capabilities_are_listed_for_the_trust_question(self):
        raw = {"kind": "creature", "name": "Tank", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "creatures": [{"name": "gb42.tank", "model": False, "sounds": 0}],
               "logicCapabilities": ["server_commands", "nonsense", "server_commands"]}
        it = cm.package_item(json.dumps({"schema": 1, "item": raw}).encode(), "creature")
        self.assertEqual(it["logicCapabilities"], ["server_commands"])
        with self.assertRaises(Exception):
            cm.package_item(json.dumps({"schema": 1, "item": dict(raw, kind="map", logicCapabilities=["server_commands"])}).encode(), "map")


if __name__ == "__main__":
    unittest.main()
