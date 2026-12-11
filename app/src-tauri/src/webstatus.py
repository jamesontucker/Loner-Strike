#!/usr/bin/env python3
# Loner-Strike website status: tells a website this game server's name, map and players,
# and can count visits. Written by the Loner-Strike app (changes here are replaced).
#
# Listens on 127.0.0.1 only; Caddy or a Cloudflare Tunnel in front gives it HTTPS.
#   GET /status  {"name", "map", "players", "bots", "max_players", "online": true}
#                or {"online": false} when the game doesn't answer
#                ("details": false, with empty ones, when it answers only the engine's ping:
#                a server engine older than Loner-Strike's ReHLDS ls11 doesn't answer the
#                server-info query while it's off Steam's list, unlisted and LAN servers)
#   GET /visit   adds one and answers {"count": n} (only with --counter)
#   GET /fastdl/<path>  a map, sound, model or sprite players download instead of getting
#                it from the game (sv_downloadurl), from the game folder (only with --fastdl)
# Nothing else is served. No IP addresses are kept or logged, no cookies are set.
#
# With Discord webhooks (systemd credentials "discord-live" and "discord-busy"): keeps one
# message up to date with the server's status, says when people come on to play, and says when
# the server stops answering while it's meant to be running (and when it's back).
import argparse
import json
import os
import socket
import subprocess
import threading
import re
import time
import urllib.error
import urllib.parse
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HEADER = b"\xff\xff\xff\xff"
QUERY = HEADER + b"TSource Engine Query\x00"
# the engine's own ping (A2A_PING), answered "j" (A2A_ACK)
PING = HEADER + b"i"
# how long an answer from the game is reused
CACHE_SECS = 10
# visits counted per second at most (all visitors together); more are answered, not counted
MAX_VISITS_PER_SEC = 20
# what players may download (the app's own list in extras.rs): these kinds of file, in these
# folders of the game folder, or a .wad at its top
DL_EXT = {"bsp", "res", "wad", "wav", "mp3", "mdl", "spr", "tga", "bmp", "txt"}
DL_DIRS = ("maps/", "sound/", "models/", "sprites/", "gfx/", "overviews/")
DL_NAME = re.compile(r"^[A-Za-z0-9_\-./ ()!+,'&]+$")
DL_CHUNK = 64 * 1024
# how often the Discord status message is brought up to date
DISCORD_SECS = 60
# "people are on" at most this often
BUSY_GAP_SECS = 3600


def _text(raw):
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        return raw.decode("latin-1")


def _cstr(data, i):
    end = data.index(b"\x00", i)
    return _text(data[i:end]), end + 1


def parse_info(data):
    """An A2S_INFO reply (after the 4-byte FF FF FF FF header) as a dict, or None.

    'I' (0x49) is the reply HLDS gives today; 'm' (0x6D) is GoldSrc's old one."""
    if not data:
        return None
    kind = data[0]
    try:
        if kind == 0x49:
            # protocol, name, map, folder, game, app id (short), players, max, bots
            i = 2
            name, i = _cstr(data, i)
            map_, i = _cstr(data, i)
            _, i = _cstr(data, i)
            _, i = _cstr(data, i)
            i += 2
            players, max_players = data[i], data[i + 1]
            bots = data[i + 2] if len(data) > i + 2 else 0
        elif kind == 0x6D:
            # address, name, map, folder, game, players, max, protocol, type, os,
            # password, mod (and its details when 1), secure, bots
            i = 1
            _, i = _cstr(data, i)
            name, i = _cstr(data, i)
            map_, i = _cstr(data, i)
            _, i = _cstr(data, i)
            _, i = _cstr(data, i)
            players, max_players = data[i], data[i + 1]
            bots = 0
            try:
                j = i + 6
                if data[i + 6] == 1:
                    _, j = _cstr(data, j + 1)
                    _, j = _cstr(data, j)
                    j += 1 + 4 + 4 + 1 + 1
                else:
                    j += 1
                bots = data[j + 1]
            except (IndexError, ValueError):
                bots = 0
        else:
            return None
    except (IndexError, ValueError):
        return None
    bots = min(bots, players)
    return {"name": name, "map": map_, "players": players, "bots": bots, "max_players": max_players, "online": True}


def query(port, timeout=1.5):
    """Asks the game on this machine; None if it doesn't answer."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.settimeout(timeout)
    try:
        s.connect(("127.0.0.1", port))
        req = QUERY
        for _ in range(3):
            s.send(req)
            data = s.recv(4096)
            if data[:4] != HEADER:
                return None
            body = data[4:]
            # a challenge (S2C_CHALLENGE): ask again with it
            if body[:1] == b"A" and len(body) >= 5:
                req = QUERY + body[1:5]
                continue
            return parse_info(body)
    except OSError:
        return None
    finally:
        s.close()
    return None


def ping(port, timeout=1.5):
    """Whether the game on this machine answers the engine's own ping. Every server engine does,
    on or off Steam's list; before Loner-Strike's ReHLDS ls11, a server started with -nomaster
    (unlisted and LAN servers) answered only that, and never the server-info query."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.settimeout(timeout)
    try:
        s.connect(("127.0.0.1", port))
        s.send(PING)
        return s.recv(64)[:5] == HEADER + b"j"
    except OSError:
        return False
    finally:
        s.close()


# what /status says for a server that answers only the engine's ping (see ping)
UP_NO_DETAILS = {"name": "", "map": "", "players": 0, "bots": 0, "max_players": 0, "online": True, "details": False}


class Status:
    def __init__(self, port):
        self.port = port
        self.lock = threading.Lock()
        self.at = None
        self.value = {"online": False}

    def get(self):
        with self.lock:
            now = time.monotonic()
            if self.at is None or now - self.at >= CACHE_SECS:
                self.value = query(self.port) or (dict(UP_NO_DETAILS) if ping(self.port) else {"online": False})
                self.at = time.monotonic()
            return self.value


class Counter:
    def __init__(self, path):
        self.path = path
        self.lock = threading.Lock()
        self.second = None
        self.in_second = 0
        try:
            with open(path) as f:
                self.count = max(0, int(f.read().strip() or 0))
        except (OSError, ValueError):
            self.count = 0

    def hit(self):
        with self.lock:
            sec = int(time.monotonic())
            if sec != self.second:
                self.second, self.in_second = sec, 0
            if self.in_second < MAX_VISITS_PER_SEC:
                self.in_second += 1
                self.count += 1
                self._save()
            return self.count

    def _save(self):
        tmp = self.path + ".tmp"
        try:
            with open(tmp, "w") as f:
                f.write(str(self.count))
                f.flush()
                os.fsync(f.fileno())
            os.replace(tmp, self.path)
        except OSError:
            pass


def downloadable(rel):
    """Whether a path (relative to the game folder) is something players may download."""
    r = rel.lower()
    ext = r.rsplit(".", 1)[-1] if "." in r else ""
    if ext not in DL_EXT or not DL_NAME.match(rel):
        return False
    parts = rel.split("/")
    if any(p in ("", ".", "..") or p.startswith(".") for p in parts):
        return False
    return r.startswith(DL_DIRS) or (ext == "wad" and len(parts) == 1)


def find_file(root, rel):
    """The file for `rel` under `root`, matching each part's case loosely (players ask for
    the case the map uses, the disk may differ); None if it isn't there or leads out."""
    path = root
    for part in rel.split("/"):
        exact = os.path.join(path, part)
        if not os.path.lexists(exact):
            try:
                low = part.lower()
                exact = next((os.path.join(path, n) for n in os.listdir(path) if n.lower() == low), None)
            except OSError:
                return None
            if exact is None:
                return None
        path = exact
    real, top = os.path.realpath(path), os.path.realpath(root)
    if not real.startswith(top + os.sep) or not os.path.isfile(real):
        return None
    return real


def _credential(name):
    """A systemd credential's text (LoadCredential=), or "" without it."""
    folder = os.environ.get("CREDENTIALS_DIRECTORY")
    if not folder:
        return ""
    try:
        with open(os.path.join(folder, name)) as f:
            return f.read().strip()
    except OSError:
        return ""


def _discord(method, url, body=None):
    """A call to a Discord webhook: (status, answer as a dict)."""
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, method=method)
    req.add_header("Content-Type", "application/json")
    # Discord turns away requests without a User-Agent of this shape
    req.add_header("User-Agent", "DiscordBot (https://lonerstrike.com, 1)")
    try:
        with urllib.request.urlopen(req, timeout=10) as r:
            return r.status, json.loads(r.read() or b"{}")
    except urllib.error.HTTPError as e:
        return e.code, {}
    except (OSError, ValueError):
        return 0, {}


def _people(n):
    return "1 person" if n == 1 else f"{n} people"


def status_message(info, address):
    """The live status message's embed for an A2S answer (or {"online": False})."""
    join = f"`connect {address}`" if address else ""
    if not info.get("online"):
        embed = {"title": "Server offline", "description": "The server isn't answering right now.", "color": 0x6B6B6B}
    elif info.get("details") is False:
        # up, but its engine doesn't say who's on (see ping)
        embed = {"title": "Server online", "description": "The server is up.", "color": 0x4F6B3A}
        if join:
            embed["fields"] = [{"name": "Join", "value": join, "inline": True}]
    else:
        people, bots = info["players"] - info["bots"], info["bots"]
        if people:
            text = f"**{_people(people)}** and {bots} bots playing **{info['map']}**."
        elif bots:
            text = f"Only bots right now, {bots} of them on **{info['map']}**. Join and take one's place."
        else:
            text = f"Empty right now, on **{info['map']}**."
        embed = {"title": info["name"][:256], "description": text, "color": 0x8FA24A if people else 0x4F6B3A}
        embed["fields"] = [{"name": "Players", "value": f"{info['players']}/{info['max_players']}", "inline": True}]
        if join:
            embed["fields"].append({"name": "Join", "value": join, "inline": True})
    embed["footer"] = {"text": "Updated every minute"}
    embed["timestamp"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    return {"embeds": [embed], "allowed_mentions": {"parse": []}}


def busy_message(info, address):
    """What's said when people come on to play: which server (its name as the title, so a
    channel shared by several servers stays clear), who's on, the map and how to join."""
    people, bots = info["players"] - info["bots"], info["bots"]
    verb = "is" if people == 1 else "are"
    text = f"**{_people(people)}** {verb} playing **{info['map']}** right now"
    text += f", with {bots} bot{'' if bots == 1 else 's'}." if bots else "."
    embed = {"title": (info.get("name") or "Server")[:256], "description": text, "color": 0x8FA24A}
    embed["fields"] = [{"name": "Players", "value": f"{info['players']}/{info['max_players']}", "inline": True}]
    if address:
        embed["fields"].append({"name": "Join", "value": f"`connect {address}`", "inline": True})
    embed["timestamp"] = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    return {"embeds": [embed], "allowed_mentions": {"parse": []}}


# how long the game doesn't answer, while its service is meant to be running, before Discord is told
DOWN_SECS = 180


def unit_state(unit):
    """The game service's state ("active", "activating", "inactive", "failed"...), or "" if
    systemd can't be asked."""
    if not unit:
        return ""
    try:
        return subprocess.run(["systemctl", "is-active", unit], capture_output=True, text=True, timeout=5).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return ""


def down_message(name, state):
    why = "It keeps restarting." if state in ("activating", "deactivating") else "It stopped unexpectedly." if state == "failed" else "It's running but not answering."
    return {"content": f"**{name}** isn't answering. {why}", "allowed_mentions": {"parse": []}}


def up_message(name):
    return {"content": f"**{name}** is back up.", "allowed_mentions": {"parse": []}}


class DiscordStatus:
    """Keeps the live message up to date, says when people come on, and when the server goes
    down while it's meant to be running (stopped on purpose: nothing). Its message id and when
    it last said so are kept in `state` (JSON), so a restart edits the same message."""

    def __init__(self, status, live, busy, address, state, busy_at, unit=""):
        self.status, self.live, self.busy, self.address = status, live, busy, address
        self.state, self.busy_at, self.unit = state, busy_at, unit
        self.down_since, self.said_down = None, False
        self.saved = {}
        try:
            with open(state) as f:
                self.saved = json.load(f)
        except (OSError, ValueError):
            pass
        self.was_busy = True  # nothing is said for people already on when it starts

    def _save(self):
        tmp = self.state + ".tmp"
        try:
            with open(tmp, "w") as f:
                json.dump(self.saved, f)
            os.replace(tmp, self.state)
        except OSError:
            pass

    def tick(self, now):
        info = self.status.get()
        if self.live:
            body = status_message(info, self.address)
            mid = self.saved.get("message")
            code = _discord("PATCH", f"{self.live}/messages/{mid}", body)[0] if mid else 404
            # never posted, or deleted since: a new one
            if code == 404:
                code, answer = _discord("POST", self.live + "?wait=true", body)
                if code == 200 and answer.get("id"):
                    self.saved["message"] = answer["id"]
                    self._save()
        if self.busy:
            busy = info.get("online") and info["players"] - info["bots"] >= self.busy_at
            if busy and not self.was_busy and ("busy_said" not in self.saved or now - self.saved["busy_said"] >= BUSY_GAP_SECS):
                if _discord("POST", self.busy, busy_message(info, self.address))[0] in (200, 204):
                    self.saved["busy_said"] = now
                    self._save()
            self.was_busy = bool(busy)
        self.watch_down(info, now)

    def watch_down(self, info, now):
        """Down for DOWN_SECS while its service is meant to run: said once; back up: said once."""
        hook = self.busy or self.live
        if not hook or not self.unit:
            return
        if info.get("online"):
            self.saved["name"] = info.get("name") or self.saved.get("name")
            if self.said_down and _discord("POST", hook, up_message(self.saved.get("name") or "The server"))[0] in (200, 204):
                self.said_down = False
            self.down_since = None
            return
        state = unit_state(self.unit)
        # stopped on purpose (the app, a helper, lsctl), or systemd not answering: not news
        if state in ("inactive", ""):
            self.down_since = None
            return
        if self.down_since is None:
            self.down_since = now
        if not self.said_down and now - self.down_since >= DOWN_SECS:
            if _discord("POST", hook, down_message(self.saved.get("name") or "The server", state))[0] in (200, 204):
                self.said_down = True
                self._save()

    def run(self):
        while True:
            try:
                self.tick(time.time())
            except Exception:
                pass  # Discord or the network having a moment: next minute
            time.sleep(DISCORD_SECS)


def origin_allowed(origin, allowed):
    """Whether a site may read the answers: an exact entry, or an https://*.suffix entry
    matching any subdomain (one or more labels) of that suffix over https."""
    if not origin or origin in allowed:
        return bool(origin)
    if not origin.startswith("https://"):
        return False
    rest = origin[len("https://"):]
    host, _, port = rest.partition(":")
    for a in allowed:
        if not a.startswith("https://*."):
            continue
        suffix, _, aport = a[len("https://*."):].partition(":")
        if port == aport and host.endswith("." + suffix) and len(host) > len(suffix) + 1 and "/" not in rest:
            return True
    return False


def make_handler(status, counter, origins, fastdl=None):
    class Handler(BaseHTTPRequestHandler):
        server_version = "status"
        sys_version = ""
        timeout = 10

        def log_message(self, *args):
            # nothing logged: no visitor addresses kept, not even in the journal
            pass

        def _cors(self):
            origin = (self.headers.get("Origin") or "").rstrip("/").lower()
            if origin_allowed(origin, origins):
                self.send_header("Access-Control-Allow-Origin", origin)
            self.send_header("Vary", "Origin")

        def _send(self, code, body, cache):
            data = json.dumps(body).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", cache)
            self.send_header("X-Content-Type-Options", "nosniff")
            self._cors()
            self.end_headers()
            if self.command != "HEAD":
                self.wfile.write(data)

        def _file(self):
            """/fastdl/<path>: the file, or a 404 for anything else."""
            rel = urllib.parse.unquote(self.path.split("?", 1)[0][len("/fastdl/"):])
            rel = re.sub(r"/+", "/", rel.replace("\\", "/")).lstrip("/")
            found = find_file(fastdl, rel) if fastdl and downloadable(rel) else None
            if not found:
                return self._send(404, {"error": "not found"}, "no-store")
            try:
                f = open(found, "rb")
            except OSError:
                return self._send(404, {"error": "not found"}, "no-store")
            with f:
                size = os.fstat(f.fileno()).st_size
                self.send_response(200)
                self.send_header("Content-Type", "application/octet-stream")
                self.send_header("Content-Length", str(size))
                # the same file for everyone: Cloudflare may keep a copy near the player
                self.send_header("Cache-Control", "public, max-age=3600")
                self.send_header("X-Content-Type-Options", "nosniff")
                self.end_headers()
                if self.command == "HEAD":
                    return
                while True:
                    chunk = f.read(DL_CHUNK)
                    if not chunk:
                        break
                    self.wfile.write(chunk)

        def do_GET(self):
            path = self.path.split("?", 1)[0]
            if path.startswith("/fastdl/"):
                self._file()
            elif path == "/status":
                body = dict(status.get())
                if fastdl:
                    body["fastdl"] = os.path.isdir(os.path.join(fastdl, "maps")) and os.access(fastdl, os.R_OK | os.X_OK)
                self._send(200, body, "max-age=10")
            elif path == "/visit" and counter is not None:
                self._send(200, {"count": counter.hit()}, "no-store")
            else:
                self._send(404, {"error": "not found"}, "no-store")

        def do_HEAD(self):
            path = self.path.split("?", 1)[0]
            if path.startswith("/fastdl/"):
                self._file()
            elif path == "/status":
                self._send(200, status.get(), "max-age=10")
            else:
                self._send(404, {"error": "not found"}, "no-store")

        def do_OPTIONS(self):
            self.send_response(204)
            self._cors()
            self.send_header("Access-Control-Allow-Methods", "GET")
            self.send_header("Access-Control-Max-Age", "86400")
            self.send_header("Content-Length", "0")
            self.end_headers()

    return Handler


def main():
    p = argparse.ArgumentParser(description="Loner-Strike website status")
    p.add_argument("--listen", type=int, required=True, help="port on 127.0.0.1")
    p.add_argument("--game", type=int, required=True, help="the game server's port on this machine")
    p.add_argument("--origins", default="", help="sites allowed to read the answers, comma separated")
    p.add_argument("--counter", default="", help="file that keeps the visit count (no counter without it)")
    p.add_argument("--address", default="", help="the server's public address, for joining from Discord")
    p.add_argument("--discord-state", default="", help="file that keeps the Discord message id")
    p.add_argument("--busy-at", type=int, default=1, help="people (not bots) on before Discord is told")
    p.add_argument("--fastdl", default="", help="the game folder, to serve players' downloads from")
    p.add_argument("--unit", default="", help="the game's systemd service, to tell a crash from a stop")
    a = p.parse_args()
    origins = {o.strip().rstrip("/").lower() for o in a.origins.split(",") if o.strip()}
    counter = Counter(a.counter) if a.counter else None
    status = Status(a.game)
    live, busy = _credential("discord-live"), _credential("discord-busy")
    if (live or busy) and a.discord_state:
        discord = DiscordStatus(status, live, busy, a.address, a.discord_state, max(1, a.busy_at), a.unit)
        threading.Thread(target=discord.run, daemon=True).start()
    server = ThreadingHTTPServer(("127.0.0.1", a.listen), make_handler(status, counter, origins, a.fastdl or None))
    server.daemon_threads = True
    server.serve_forever()


if __name__ == "__main__":
    main()
