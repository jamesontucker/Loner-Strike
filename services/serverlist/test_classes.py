# Class Studio's "class" kind on the list service: what a class package may hold, its entry, the
# owner-namespace refusal, and the classes a mode carries or needs.
#   cd services/serverlist && python3 -m unittest test_classes
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import community as cm  # noqa: E402

RAW = {"kind": "class", "name": "Medic", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "classes": [{"name": "gb42_medic", "model": True, "abilities": 2, "weapons": 1}]}


def man(raw):
    return json.dumps({"schema": 1, "item": raw}).encode()


class ClassKind(unittest.TestCase):
    def test_kind_and_page(self):
        self.assertIn("class", cm.KINDS)
        page = {"_aCategory": {"_sName": "Players", "_idRow": 1}, "_aSuperCategory": {"_sName": "Skins", "_idRow": 2}}
        self.assertEqual(cm.page_kind(page, "Mod"), "class")
        page = {"_aCategory": {"_sName": "Monsters", "_idRow": 1}, "_aSuperCategory": {"_sName": "Skins", "_idRow": 2}}
        self.assertEqual(cm.page_kind(page, "Mod"), "creature")

    def test_paths(self):
        ok = ["classes/classes.ini", "models/player/gb42_medic/gb42_medic.mdl", "models/player/gb42_medic/gb42_medict.mdl", "sound/lsc/gb42/heal.wav", "sprites/lsc/gb42/ring.spr",
              "classes/preview.png", "readme.txt", "loner-strike.json", "weapons/weapons.ini", "sprites/weapon_lsw_gb42_syringe.txt", "creatures/creatures.ini"]
        for p in ok:
            self.assertTrue(cm.allowed_path("class", p), p)
        for p in ["addons/amxmodx/plugins/x.amxx", "models/player/gign/gign.mdl", "models/player/medic/medic.mdl", "sound/lsc/heal.wav", "maps/de_x.bsp", "classes/x.sma", "classes/other.ini"]:
            self.assertFalse(cm.allowed_path("class", p), p)

    def test_entry(self):
        it = cm.package_item(man(RAW), "class")
        self.assertEqual(it["classes"], [{"name": "gb42_medic", "model": True, "abilities": 2, "weapons": 1}])
        for bad in ["medic", "gb0_x", "gb42_" + "x" * 30, "../x"]:
            with self.assertRaises(Exception):
                cm.package_item(man(dict(RAW, classes=[{"name": bad}])), "class")
        with self.assertRaises(Exception):
            cm.package_item(man(dict(RAW, classes=[])), "class")
        # (only classes and modes carry classes)
        with self.assertRaises(Exception):
            cm.package_item(man(dict(RAW, kind="map", classes=[{"name": "gb42_medic"}])), "map")

    def test_classes_are_named_for_the_submitter(self):
        facts = {"kind": "class", "file": {"id": 9, "md5": "0" * 32}, "title": "Medic", "author": "jam", "screenshots": [], "submitterId": 42}
        it = cm.build_item("Mod", 5, facts, {"classes/classes.ini": 10}, man(RAW))
        self.assertEqual(it["classes"][0]["name"], "gb42_medic")
        for sid in (7, 0, None):
            with self.assertRaises(cm.Reject):
                cm.build_item("Mod", 5, dict(facts, submitterId=sid), {"classes/classes.ini": 10}, man(RAW))
        # a class entry must really carry its classes.ini
        with self.assertRaises(cm.Reject):
            cm.build_item("Mod", 5, facts, {"readme.txt": 10}, man(RAW))
        with self.assertRaises(cm.Reject):
            cm.build_item("Mod", 5, facts, {"classes/classes.ini": 10}, None)

    def test_modes_carry_and_name_classes(self):
        for p in ["classes/classes.ini", "models/player/gb42_medic/gb42_medic.mdl", "sound/lsc/gb42/heal.wav"]:
            self.assertTrue(cm.allowed_path("mode", p), p)
        self.assertFalse(cm.allowed_path("map", "classes/classes.ini"))
        raw = {"kind": "mode", "name": "Medics", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "mode": {"id": "medics", "plugins": [], "review": "none", "maps": []},
               "classes": [{"name": "gb42_medic", "model": False, "abilities": 1, "weapons": 0}], "needsClasses": ["gb7_tank", "gb7_tank", "gb42_medic"]}
        it = cm.package_item(man(raw), "mode")
        self.assertEqual(it["classes"][0]["name"], "gb42_medic")
        self.assertEqual(it["needsClasses"], ["gb7_tank"])
        for bad in [["tank"], ["gb7_tank; rm"], [5]]:
            with self.assertRaises(Exception):
                cm.package_item(man(dict(raw, needsClasses=bad)), "mode")
        # a mode's packed classes are named for its uploader too
        facts = {"kind": "mode", "file": {"id": 9, "md5": "0" * 32}, "title": "Medics", "author": "jam", "screenshots": [], "submitterId": 7}
        with self.assertRaises(cm.Reject):
            cm.build_item("Mod", 5, facts, {"modes/medics/medics.graph.json": 10, "classes/classes.ini": 10}, man(raw))


if __name__ == "__main__":
    unittest.main()
