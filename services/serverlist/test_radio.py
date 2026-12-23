import json
import os
import re
import unittest

import radio

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


class Parse(unittest.TestCase):
    def test_kinds(self):
        self.assertEqual(radio.parse_now({"kind": "soma"}, {"songs": [{"artist": "A", "title": "T"}]}), "A - T")
        self.assertEqual(radio.parse_now({"kind": "rainwave"}, {"sched_current": {"songs": [{"title": "T", "albums": [{"name": "G"}]}]}}), "T (G)")
        self.assertEqual(radio.parse_now({"kind": "airtime"}, {"current": {"name": " Show "}}), "Show")
        self.assertEqual(radio.parse_now({"kind": "azuracast"}, {"now_playing": {"song": {"artist": "A", "title": "T"}}}), "A - T")
        ice = {"icestats": {"source": [{"listenurl": "x/low.mp3", "title": "no"}, {"listenurl": "x/hq.mp3", "title": "yes"}]}}
        self.assertEqual(radio.parse_now({"kind": "icecast", "mount": "/hq.mp3"}, ice), "yes")
        self.assertEqual(radio.parse_now({"kind": "icecast"}, {"icestats": {"source": {"title": "one"}}}), "one")
        self.assertEqual(radio.parse_now({"kind": "lautfm"}, {"type": "song", "title": "T", "artist": {"name": "A"}}), "A - T")
        self.assertEqual(radio.parse_now({"kind": "lautfm"}, {"type": "ad", "title": "Werbung", "artist": {"name": ""}}), "")

    def test_odd_answers(self):
        for kind in ("soma", "rainwave", "airtime", "azuracast", "lautfm", "icecast"):
            for j in ({}, [], None, {"songs": None}, {"icestats": {"source": None}}, {"type": "song", "artist": "x"}):
                self.assertEqual(radio.parse_now({"kind": kind}, j), "")

    def test_nightride(self):
        text = 'data: [{"station":"other","artist":"x","title":"y"}]\ndata: [{"station":"chillsynth","artist":"A","title":"T"}]\n'
        self.assertEqual(radio.parse_nightride(text, "chillsynth"), "A - T")
        self.assertEqual(radio.parse_nightride('data: {"station":"chills', "chillsynth"), "")

    def test_clean(self):
        self.assertEqual(radio.clean("@everyone *hi*"), "@​everyone \\*hi\\*")
        self.assertTrue(len(radio.clean("x" * 500)) <= radio.TRACK_CHARS)
        self.assertNotIn("\n", radio.clean("a\nb"))
        for junk in ("[www.instagram.com/someone]", "(https://x.y/z)", "[Site.COM]", " ( see www.a.b )"):
            self.assertEqual(radio.clean("Artist - Song" + junk), "Artist - Song")
        self.assertEqual(radio.clean("Song (live)"), "Song (live)")
        self.assertEqual(radio.clean("a [b (www.x.y) c"), "a \\[b c")

    def test_clean_is_quick(self):
        import time
        for bad in ("[" * 200000, "[www." * 40000, " " * 200000 + "x", "(" + "www." * 50000, "[" + "a.com" * 40000 + "(" * 1000):
            t = time.monotonic()
            radio.clean(bad)
            self.assertLess(time.monotonic() - t, 0.5)


class Board(unittest.TestCase):
    def test_board_fits(self):
        sts = radio.load_stations()
        body = radio.board(sts, {s["name"]: "x" * 200 for s in sts})
        self.assertEqual(body["allowed_mentions"], {"parse": []})
        names = []
        for e in body["embeds"]:
            self.assertLessEqual(len(e["fields"]), 25)
            self.assertLessEqual(len(json.dumps(e)), 6000)
            for f in e["fields"]:
                self.assertLessEqual(len(f["value"]), 1024)
                if f["name"] != "\u200b":
                    names.append(f["name"])
        self.assertEqual(sorted(names), sorted(s.get("short") or s["name"] for s in sts))
        # Discord's limit for a message: 6000 characters across every embed's title, description,
        # field names and values and footer (the JSON around them doesn't count)
        def chars(e):
            return len(e.get("title", "")) + len(e.get("description", "")) + len((e.get("footer") or {}).get("text", "")) + sum(len(f["name"]) + len(f["value"]) for f in e["fields"])
        self.assertLessEqual(sum(chars(e) for e in body["embeds"]), 6000)


class Slugs(unittest.TestCase):
    def test_slugs(self):
        sts = radio.load_stations()
        slugs = [radio.slug(s["name"]) for s in sts]
        self.assertEqual(len(set(slugs)), len(slugs))
        self.assertEqual(radio.slug("SomaFM Groove Salad"), "groove-salad")
        self.assertEqual(radio.slug("TechnoBase.FM"), "technobase-fm")
        with open(os.path.join(ROOT, "site", "index.html"), encoding="utf-8") as f:
            site = f.read()
        # the website turns names into the same slugs
        self.assertIn('replace(/^somafm /, "").replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "")', site)


class SameAsTheApp(unittest.TestCase):
    def test_matches_radio_tsx(self):
        path = os.path.join(ROOT, "app", "ui", "src", "views", "Radio.tsx")
        if not os.path.exists(path):
            self.skipTest("not in the repo")
        with open(path, encoding="utf-8") as f:
            src = f.read()
        names = re.findall(r'\{ name: "([^"]+)"', src[src.index("const STATIONS"):])
        self.assertEqual([s["name"] for s in radio.load_stations()], names)
        with open(os.path.join(ROOT, "site", "index.html"), encoding="utf-8") as f:
            site = f.read()
        for s in radio.load_stations():
            self.assertIn(f'name: "{s["name"]}"', site)
            if s.get("now"):
                self.assertIn(s["now"], src)


if __name__ == "__main__":
    unittest.main()
