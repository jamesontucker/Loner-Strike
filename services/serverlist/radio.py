#!/usr/bin/env python3
# The radio board: one Discord message, kept up to date, with what every station in the
# Loner-Strike radio is playing now. No audio goes through us; each line links to the station.
#
# The stations are radio_stations.json, the same list as the app's and the website's radio
# (app/ui/src/views/Radio.tsx and site/index.html; test_radio.py checks they agree). What's on
# comes from the same places the radio reads it: SomaFM's and Rainwave's JSON, AzuraCast and
# Airtime APIs, laut.fm's current_song, Icecast's status-json.xsl and Nightride FM's event stream. Stations with none
# show their genre.
#
# Turned on by DISCORD_RADIO_WEBHOOK (a webhook in the radio channel). The message id is kept
# in a small state file so a restart edits the same message.
import json
import os
import re
import threading
import time
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
# how often the board is brought up to date
EVERY_SECS = 60
# one station's answer, at most
FETCH_SECS = 6
MAX_BYTES = 256 * 1024
# a track line on the board, at most
TRACK_CHARS = 52
UA = "Loner-Strike radio board (https://lonerstrike.com)"
DISCORD_UA = "DiscordBot (https://lonerstrike.com, 1)"
SITE = "https://lonerstrike.com/"


def load_stations(path=None):
    with open(path or os.path.join(HERE, "radio_stations.json"), encoding="utf-8") as f:
        return json.load(f)


def _get(url, timeout=FETCH_SECS):
    req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "application/json, text/event-stream, */*"})
    return urllib.request.urlopen(req, timeout=timeout)


def _join(*parts):
    return " - ".join(str(p).strip() for p in parts if p and str(p).strip())


def parse_now(st, j):
    """What's on, from a station's JSON answer ("" when it doesn't say)."""
    kind = st.get("kind")
    if not isinstance(j, dict):
        return ""
    if kind == "soma":
        songs = j.get("songs") or []
        return _join(songs[0].get("artist"), songs[0].get("title")) if songs and isinstance(songs[0], dict) else ""
    if kind == "rainwave":
        songs = (j.get("sched_current") or {}).get("songs") or []
        if not songs or not isinstance(songs[0], dict):
            return ""
        song = songs[0]
        albums = song.get("albums") or []
        game = albums[0].get("name") if albums and isinstance(albums[0], dict) else ""
        title = str(song.get("title") or "").strip()
        return f"{title} ({game})" if title and game else title
    if kind == "airtime":
        return str((j.get("current") or {}).get("name") or "").strip()
    if kind == "azuracast":
        song = (j.get("now_playing") or {}).get("song") or {}
        return _join(song.get("artist"), song.get("title"))
    if kind == "lautfm":
        # laut.fm's current_song: a song, or an ad or jingle (not named)
        artist = j.get("artist")
        return _join(artist.get("name") if isinstance(artist, dict) else "", j.get("title")) if j.get("type") == "song" else ""
    if kind == "icecast":
        src = (j.get("icestats") or {}).get("source")
        sources = [s for s in (src if isinstance(src, list) else [src]) if isinstance(s, dict)]
        if not sources:
            return ""
        mount = st.get("mount") or "/stream"
        main = next((s for s in sources if str(s.get("listenurl", "")).endswith(mount)), sources[0])
        return str(main.get("title") or "").strip()
    return ""


def parse_nightride(text, key):
    """Nightride FM's /meta event stream: the line naming our station."""
    for line in text.splitlines():
        if not line.startswith("data:"):
            continue
        try:
            data = json.loads(line[5:])
        except ValueError:
            continue
        for x in data if isinstance(data, list) else [data]:
            if isinstance(x, dict) and x.get("station") == key:
                return _join(x.get("artist"), x.get("title"))
    return ""


def now_playing(st):
    """What a station is playing now, or "" (it doesn't say, or didn't answer)."""
    if not st.get("now"):
        return ""
    try:
        with _get(st["now"]) as r:
            if st.get("kind") == "nightride":
                # a live stream: read until our station shows up, then hang up
                buf, start = "", time.monotonic()
                while len(buf) < MAX_BYTES and time.monotonic() - start < FETCH_SECS:
                    chunk = r.read1(4096) if hasattr(r, "read1") else r.read(4096)
                    if not chunk:
                        break
                    buf += chunk.decode("utf-8", "replace")
                    hit = parse_nightride(buf, st.get("key", ""))
                    if hit:
                        return hit
                return ""
            return parse_now(st, json.loads(r.read(MAX_BYTES).decode("utf-8", "replace")))
    except (OSError, ValueError, urllib.error.URLError):
        return ""


_MD = re.compile(r"([\\*_~`|>\[\]])")
# the site's colors: signal yellow for the upbeat card, its panel green for chill
UPBEAT, CHILL = 0xC4B550, 0x4C5844


# a link a DJ put in the title ("[www.instagram.com/someone]")
_BRACKETS = re.compile(r"[\[(]([^\[\]()]*)[\])]")
_LINK = re.compile(r"www\.|https?://|\.com", re.I)
# a title is a line or two: more isn't read at all
RAW_CHARS = 2000


def clean(text, limit=TRACK_CHARS):
    """A track name made safe for Discord: one line, no links, no markdown, no pings, not too long."""
    # (each bracket is looked at once, so no title can make this slow)
    text = _BRACKETS.sub(lambda m: "" if _LINK.search(m[1]) else m[0], str(text)[:RAW_CHARS])
    text = " ".join(text.split())
    text = text.replace("@", "@\u200b")
    if len(text) > limit:
        text = text[: limit - 1].rstrip() + "…"
    return _MD.sub(r"\\\1", text)


def slug(name):
    """A station's ?radio= name on the website (the same rule as site/index.html's slug())."""
    s = re.sub(r"^somafm ", "", name.lower())
    return re.sub(r"[^a-z0-9]+", "-", s).strip("-")


def field(st, track):
    """One station: its name, what's on (or its genre), and where to listen."""
    what = clean(track) if track else f"*{clean(st.get('tag') or st['desc'])}*"
    links = f"[▶ Listen](<{SITE}?radio={slug(st['name'])}>) · [Station](<{st['site']}>)"
    return {"name": (st.get("short") or st["name"])[:256], "value": f"{what}\n{links}"[:1024], "inline": True}


def board(stations, tracks, now=None):
    """The message body: two cards, upbeat and chill, a field a station."""
    stamp = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(now if now is not None else time.time()))

    def card(title, chill, color, **extra):
        fields = [field(st, tracks.get(st["name"], "")) for st in stations if bool(st.get("chill")) == chill]
        # fill the last row of three, so the last stations line up with the columns above
        while len(fields) % 3:
            fields.append({"name": "\u200b", "value": "\u200b", "inline": True})
        return dict({"title": title, "color": color, "fields": fields[:25]}, **extra)
    return {
        "content": "",
        "embeds": [
            card("📻 On the radio now", False, UPBEAT,
                 description="▶ Listen plays a station in the radio on lonerstrike.com. It's in the app's radio too."),
            card("🌙 Chill", True, CHILL,
                 footer={"text": "Updated every minute"}, timestamp=stamp),
        ],
        "allowed_mentions": {"parse": []},
    }


def _discord(method, url, body):
    req = urllib.request.Request(url, data=json.dumps(body).encode(), method=method,
                                 headers={"Content-Type": "application/json", "User-Agent": DISCORD_UA})
    try:
        with urllib.request.urlopen(req, timeout=15) as r:
            raw = r.read()
            return r.status, (json.loads(raw) if raw else {})
    except urllib.error.HTTPError as e:
        return e.code, {}
    except (OSError, ValueError):
        return 0, {}


class Board:
    def __init__(self, webhook, state_path, stations=None, log=print):
        self.webhook = webhook.split("?")[0].rstrip("/")
        self.state_path = state_path
        self.stations = stations or load_stations()
        self.log = log
        self.last = None
        try:
            with open(state_path, encoding="utf-8") as f:
                self.mid = str(json.load(f).get("message") or "")
        except (OSError, ValueError):
            self.mid = ""

    def _save(self):
        tmp = self.state_path + ".new"
        with open(tmp, "w", encoding="utf-8") as f:
            json.dump({"message": self.mid}, f)
        os.replace(tmp, self.state_path)

    def tracks(self):
        out, lock = {}, threading.Lock()

        def one(st):
            t = now_playing(st)
            with lock:
                out[st["name"]] = t
        threads = [threading.Thread(target=one, args=(st,), daemon=True) for st in self.stations]
        for t in threads:
            t.start()
        for t in threads:
            t.join(FETCH_SECS + 2)
        return out

    def update(self):
        tracks = self.tracks()
        if tracks == self.last:
            return
        body = board(self.stations, tracks)
        code = _discord("PATCH", f"{self.webhook}/messages/{self.mid}", body)[0] if self.mid else 404
        if code == 404:
            code, answer = _discord("POST", self.webhook + "?wait=true", body)
            if code == 200 and answer.get("id"):
                self.mid = str(answer["id"])
                self._save()
        if code in (200, 204):
            self.last = tracks
        else:
            self.log(f"radio board: Discord answered {code}")

    def run(self):
        while True:
            try:
                self.update()
            except Exception as e:  # one bad minute never stops the board
                self.log(f"radio board: {e}")
            time.sleep(EVERY_SECS)


if __name__ == "__main__":
    # a dry run: print what the board would say now
    sts = load_stations()
    b = Board.__new__(Board)
    b.stations = sts
    print(json.dumps(board(sts, b.tracks()), indent=1, ensure_ascii=False))
