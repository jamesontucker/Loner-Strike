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
        for p in ["addons/amxmodx/plugins/x.amxx", "sprites/hud.txt", "sprites/weapon_ak47.txt", "maps/de_x.bsp", "weapons/x.sma", "creatures/creatures.ini"]:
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


if __name__ == "__main__":
    unittest.main()
