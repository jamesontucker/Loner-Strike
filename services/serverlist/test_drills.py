# Practice's "drill" kind on the list service: what a drill package may hold, its entry, the drill
# file check (formats.check_drill, the app's tools/drillkind.rs check_shared) and how a Resources >
# Other/Misc page becomes a drill.
#   cd services/serverlist && python3 -m unittest test_drills
import io
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import community as cm  # noqa: E402
import formats  # noqa: E402


def drill(**over):
    """A drill as the app writes it (practice/drill.rs serialized after check())."""
    d = {"schema": "loner-strike/drill", "version": 1, "id": "my_b_hold", "name": "B hold, my way", "description": "", "kind": "prefire", "map": "de_dust2",
         "author": "jam", "builtin": False, "source": "", "tools": [], "loadout": {"primary": "ak47", "secondary": "", "flash": 0, "he": 0, "smoke": 0, "armor": 100,
         "helmet": True, "money": 0, "infammo": True, "infnades": False, "knife": False},
         "rules": {"timer": 0, "score": "kills", "goal": 0, "reset": "key", "order": "all", "pick": 0, "respawn": 0.0, "rounds": 0, "hs_only": False, "bot_armor": 0,
                   "bot_helmet": False, "bot_weapon": "", "bot_skill": 0.5, "react_ms": 0, "swap": 0, "pistol_every": 0, "bots": -1, "humans": "", "phase_aim": 0,
                   "phase_dm": 0, "skip_after": 0, "ct": 0, "t": 0, "dmg_bots": 0, "dmg_you": 0, "refill": False, "challenge": 0, "move": "", "speed": 0, "fight": 0,
                   "noreload": False, "row": "", "dryrun": False},
         "bots": [{"x": 1.0, "y": 2.0, "z": 3.0, "yaw": 90.0, "pitch": 0.0, "stance": "duck", "move": "hold", "fight": False, "react_ms": 0, "team": "ct", "weapon": "",
                   "order": 1, "name": "pit", "site": "", "width": 0, "armor": -1, "helmet": -1}],
         "spawns": [{"x": 5.0, "y": 6.0, "z": 7.0, "yaw": 0.0, "team": "t", "site": "", "level": 0}],
         "plants": [], "site": "", "plan": {"name": "", "side": ""}, "lineups": [], "uid": "0b4f8a52-7c1e-4b3a-9f0e-2d6c8a1b3e5f"}
    d.update(over)
    return json.dumps(d).encode()


def check(data):
    return formats.check("drills/drill.lsdrill", io.BytesIO(data), len(data))


class DrillKind(unittest.TestCase):
    def test_paths(self):
        for p in ["drills/drill.lsdrill", "readme.txt", "loner-strike.json"]:
            self.assertTrue(cm.allowed_path("drill", p), p)
        for p in ["drills/other.lsdrill", "drills/x.amxx", "maps/de_x.bsp", "drills/preview.png", "addons/amxmodx/configs/gamemodes/x.ini", "drills/a/drill.lsdrill"]:
            self.assertFalse(cm.allowed_path("drill", p), p)
        self.assertIn("drill", cm.KINDS)

    def test_page_kind(self):
        page = {"_aCategory": {"_idRow": 3518, "_sName": "Other/Misc"}, "_aSuperCategory": {"_idRow": 3517, "_sName": "Resources"}}
        self.assertEqual(cm.page_kind(page, "Mod"), "drill")
        scraps = {"_aCategory": {"_idRow": 254, "_sName": "Other/Misc"}, "_aSuperCategory": {"_idRow": 229, "_sName": "Scraps"}}
        self.assertIsNone(cm.page_kind(scraps, "Mod"))
        amxx = {"_aCategory": {"_idRow": 3521, "_sName": "AMXX Plugins & Mods"}, "_aSuperCategory": {"_idRow": 3517, "_sName": "Resources"}}
        self.assertEqual(cm.page_kind(amxx, "Mod"), "mode")

    def test_entry(self):
        raw = {"kind": "drill", "name": "B hold", "author": "jam", "summary": "", "games": [], "tags": [], "uid": "0b4f8a52-7c1e-4b3a-9f0e-2d6c8a1b3e5f",
               "drill": {"kind": "prefire", "map": "De_Dust2", "spots": 2}}
        it = cm.package_item(json.dumps({"schema": 1, "item": raw}).encode(), "drill")
        self.assertEqual(it["drill"], {"kind": "prefire", "map": "de_dust2", "spots": 2})
        self.assertEqual(cm.package_item(json.dumps({"schema": 1, "item": dict(raw, drill={"kind": "aim", "map": "*", "spots": 0})}).encode(), "drill")["drill"]["map"], "*")
        for bad in [dict(raw, drill=None), dict(raw, drill={"kind": "wallhack", "map": "de_dust2", "spots": 1}), dict(raw, drill={"kind": "aim", "map": "../x", "spots": 1}),
                    dict(raw, drill={"kind": "aim", "map": "de_dust2", "spots": 257})]:
            with self.assertRaises(Exception):
                cm.package_item(json.dumps({"schema": 1, "item": bad}).encode(), "drill")
        # only drills carry drill facts
        with self.assertRaises(Exception):
            cm.package_item(json.dumps({"schema": 1, "item": dict(raw, kind="prefab", drill={"kind": "aim", "map": "*", "spots": 0})}).encode(), "prefab")

    def test_build_item_needs_the_drill_file(self):
        raw = {"kind": "drill", "name": "B hold", "author": "jam", "summary": "", "games": [], "tags": [], "drill": {"kind": "prefire", "map": "de_dust2", "spots": 2}}
        man = json.dumps({"schema": 1, "item": raw}).encode()
        facts = {"kind": "drill", "file": {"id": 9, "md5": "0" * 32}, "title": "B hold", "author": "jam", "screenshots": [], "submitterId": 42}
        self.assertEqual(cm.build_item("Mod", 5, facts, {"drills/drill.lsdrill": 10}, man)["drill"]["map"], "de_dust2")
        with self.assertRaises(cm.Reject):
            cm.build_item("Mod", 5, facts, {"readme.txt": 10}, man)
        with self.assertRaises(cm.Reject):
            cm.build_item("Mod", 5, facts, {"drills/drill.lsdrill": 10}, None)

    def test_drill_file_check(self):
        self.assertEqual(check(drill()), "drill")
        self.assertEqual(check(drill(map="*", bots=[], spawns=[])), "drill")
        base = json.loads(drill())
        bad = [
            b"not json", b"[1]", drill(schema="x"), drill(kind="wallhack"), drill(map="../../x"), drill(name=""),
            drill(exec="rcon_password x"),
            drill(rules=dict(base["rules"], plugin=1)),
            drill(bots=[dict(base["bots"][0], cmd="quit")]),
            drill(bots=[base["bots"][0]] * 200, spawns=[base["spawns"][0]] * 57),
            drill(bots=[dict(base["bots"][0], x=99999)]),
            drill(map="*"),
            drill(lineups=[1, -2]),
            b" " * ((256 << 10) + 1),
        ]
        for b in bad:
            with self.assertRaises(formats.FormatError, msg=b[:80]):
                check(b)


if __name__ == "__main__":
    unittest.main()
