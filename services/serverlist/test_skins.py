# Skin Studio's "skin" kind on the list service: what a skin package may hold, its entry, the skin
# file check (formats.check_skin) and how a weapon-skins page becomes a skin.
#   cd services/serverlist && python3 -m unittest test_skins
import base64
import io
import json
import os
import struct
import sys
import unittest
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import community as cm  # noqa: E402
import formats  # noqa: E402


def png(w, h):
    raw = b"".join(b"\x00" + b"\xff\x5f\xb8\xff" * w for _ in range(h))
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")


def skin(**over):
    d = {"format": "loner-strike-skin", "version": 1, "name": "Pink AK", "weapon": "ak47", "models": [
        {"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"index": 0, "name": "wood.bmp", "width": 8, "height": 4, "png": "data:image/png;base64," + base64.b64encode(png(8, 4)).decode()}]}]}
    d.update(over)
    return json.dumps(d).encode()


def check(data):
    return formats.check("skins/skin.lsskin", io.BytesIO(data), len(data))


class SkinKind(unittest.TestCase):
    def test_paths(self):
        for p in ["skins/skin.lsskin", "skins/preview.png", "skins/preview.jpg", "readme.txt", "loner-strike.json"]:
            self.assertTrue(cm.allowed_path("skin", p), p)
        for p in ["models/v_ak47.mdl", "skins/other.lsskin", "skins/x.amxx", "weapons/weapons.ini", "sound/x.wav", "skins/a/skin.lsskin"]:
            self.assertFalse(cm.allowed_path("skin", p), p)
        self.assertIn("skin", cm.KINDS)

    def test_entry(self):
        raw = {"kind": "skin", "name": "Pink AK", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "skin": {"weapon": "ak47", "textures": 3, "models": 2}}
        it = cm.package_item(json.dumps({"schema": 1, "item": raw}).encode(), "skin")
        self.assertEqual(it["skin"], {"weapon": "ak47", "textures": 3, "models": 2})
        # a shared custom weapon's skin needs that weapon
        ok = dict(raw, skin={"weapon": "custom:gb7_disc", "textures": 1, "models": 1}, needsWeapons=["gb7_disc"])
        self.assertEqual(cm.package_item(json.dumps({"schema": 1, "item": ok}).encode(), "skin")["needsWeapons"], ["gb7_disc"])
        for bad in [dict(raw, skin=None), dict(raw, skin={"weapon": "bfg", "textures": 1, "models": 1}), dict(raw, skin={"weapon": "custom:disc", "textures": 1, "models": 1}),
                    dict(ok, needsWeapons=[]), dict(raw, skin={"weapon": "ak47", "textures": 0, "models": 1})]:
            with self.assertRaises(Exception):
                cm.package_item(json.dumps({"schema": 1, "item": bad}).encode(), "skin")
        # only skins carry a skin
        with self.assertRaises(Exception):
            cm.package_item(json.dumps({"schema": 1, "item": dict(raw, kind="weapon", weapons=[{"name": "gb42_x"}])}).encode(), "weapon")

    def test_a_weapon_skins_page_with_a_skin_package_is_a_skin(self):
        man = json.dumps({"schema": 1, "item": {"kind": "skin"}}).encode()
        self.assertEqual(cm.refine_kind({"kind": "weapon"}, man)["kind"], "skin")
        self.assertEqual(cm.refine_kind({"kind": "creature"}, man)["kind"], "skin")
        self.assertEqual(cm.refine_kind({"kind": "map"}, man)["kind"], "map")
        self.assertEqual(cm.refine_kind({"kind": "weapon"}, b"{}")["kind"], "weapon")
        self.assertEqual(cm.refine_kind({"kind": "weapon"}, None)["kind"], "weapon")

    def test_build_item_needs_the_skin_file(self):
        raw = {"kind": "skin", "name": "Pink AK", "author": "jam", "summary": "", "games": ["cstrike"], "tags": [], "skin": {"weapon": "ak47", "textures": 1, "models": 1}}
        man = json.dumps({"schema": 1, "item": raw}).encode()
        facts = {"kind": "skin", "file": {"id": 9, "md5": "0" * 32}, "title": "Pink AK", "author": "jam", "screenshots": [], "submitterId": 42}
        self.assertEqual(cm.build_item("Mod", 5, facts, {"skins/skin.lsskin": 10}, man)["skin"]["weapon"], "ak47")
        with self.assertRaises(cm.Reject):
            cm.build_item("Mod", 5, facts, {"skins/preview.png": 10}, man)

    def test_the_listed_weapon_is_the_skin_files(self):
        # the checker reports the weapon of the package's skin file
        import tempfile
        import zipfile
        import formats_runner
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "pack.zip")
            with zipfile.ZipFile(path, "w") as z:
                z.writestr("skins/skin.lsskin", skin(weapon="awp"))
            out = formats_runner.run(path, "pack.zip", 30)
        self.assertEqual(out["skinWeapons"], ["awp"])
        it = {"kind": "skin", "skin": {"weapon": "awp", "textures": 1, "models": 1}, "checks": {"skinWeapons": ["awp"]}}
        cm.skin_weapon_matches(it)
        # a listing that says another weapon (it would show under the wrong one) is refused
        for got in (["ak47"], [], ["awp", "awp"]):
            with self.assertRaises(cm.Reject):
                cm.skin_weapon_matches(dict(it, checks={"skinWeapons": got}))
        cm.skin_weapon_matches({"kind": "map", "checks": {}})

    def test_skin_file_check(self):
        self.assertEqual(check(skin()), "skin")
        self.assertEqual(check(skin(weapon="custom:gb7_disc")), "skin")
        bad = [
            b"not json", skin(format="x"), skin(version=3), skin(name=""), skin(weapon="bfg"), skin(models=[]),
            skin(models=[{"slot": "v", "path": "../../hl.exe", "textures": [{"width": 8, "height": 4, "png": base64.b64encode(png(8, 4)).decode()}]}]),
            skin(models=[{"slot": "x", "path": "models/v_ak47.mdl", "textures": [{"width": 8, "height": 4, "png": base64.b64encode(png(8, 4)).decode()}]}]),
            skin(models=[{"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"width": 16, "height": 4, "png": base64.b64encode(png(8, 4)).decode()}]}]),
            skin(models=[{"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"width": 8, "height": 4, "png": "!!!"}]}]),
            skin(models=[{"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"width": 8, "height": 4, "png": base64.b64encode(b"GIF89a" + b"0" * 30).decode()}]}]),
        ]
        for b in bad:
            with self.assertRaises(formats.FormatError, msg=b[:80]):
                check(b)

    def test_version_2_stickers_and_player_models(self):
        pic = "data:image/png;base64," + base64.b64encode(png(16, 8)).decode()
        layer = {"kind": "image", "png": pic, "point": [1, 2, 30], "normal": [1, 0, 0], "width": 6, "height": 3, "angle": 0}
        self.assertEqual(check(skin(version=2, models=[{"slot": "v", "path": "models/v_ak47.mdl", "textures": [], "layers": [layer]}])), "skin")
        self.assertEqual(check(skin(version=2, weapon="player:gign", models=[{"slot": "m", "path": "models/player/gign/gign.mdl", "layers": [layer]}])), "skin")
        self.assertEqual(check(skin(version=2, weapon="hands")), "skin")
        bad = [
            skin(version=2, weapon="player:zombie"),
            skin(version=2, models=[{"slot": "v", "path": "models/v_ak47.mdl", "textures": [], "layers": []}]),
            skin(version=2, models=[{"slot": "v", "path": "models/v_ak47.mdl", "layers": [dict(layer, point=[1, 2])]}]),
            skin(version=2, models=[{"slot": "v", "path": "models/v_ak47.mdl", "layers": [dict(layer, width=0)]}]),
            skin(version=2, models=[{"slot": "v", "path": "models/v_ak47.mdl", "layers": [dict(layer, kind="script")]}]),
            skin(version=2, models=[{"slot": "v", "path": "models/v_ak47.mdl", "layers": [dict(layer, png="data:image/png;base64," + base64.b64encode(png(2048, 1)).decode())]}]),
            skin(version=2, models=[{"slot": "v", "path": "models/v_ak47.mdl", "layers": [layer] * 17}]),
        ]
        for b in bad:
            with self.assertRaises(formats.FormatError, msg=b[:120]):
                check(b)


if __name__ == "__main__":
    unittest.main()
