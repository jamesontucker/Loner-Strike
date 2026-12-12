#!/usr/bin/env python3
# Loner-Strike server list: the game servers Loner-Strike hosts chose to share, for the
# app's server browser (and the website).
#
# A server is on the list while it answers and its public ls_list setting is 1. The app
# sets that when the host turns on "Show on the Loner-Strike server list", so only someone
# who runs a server can list it, and turning it off takes it off the list. This service
# checks every server itself every couple of minutes; it never takes a host's word for
# the name, map or players.
#
# Listens on 127.0.0.1 only; a Cloudflare Tunnel (or Caddy) in front gives it HTTPS.
#   GET  /servers    {"servers": [...], "updated": <unix time>}, anyone may read it
#   POST /register   {"address": "host[:port]"}: checks the server now and lists it
#   /community/...   community creations (community.py), only with --community-db
# Nothing else is served. No visitor addresses are kept or logged beyond a short
# in-memory count for the rate limit.
import argparse
import ipaddress
import json
import os
import socket
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HEADER = b"\xff\xff\xff\xff"
SPLIT = b"\xfe\xff\xff\xff"
INFO = HEADER + b"TSource Engine Query\x00"
RULES = HEADER + b"V"
PLAYERS = HEADER + b"U"
# the engine's own ping (A2A_PING), answered "j"
PING = HEADER + b"i"
# how often every listed server is asked again
POLL_SECS = 120
# shown while it answered this recently
FRESH_SECS = 600
# entries that may reach one ip:port (update())
MAX_PER_SERVER = 2
# taken off the list after not answering this long (a week: a server down for a day or two,
# or a machine restarted, comes back on its own; it's only shown while it answers, FRESH_SECS)
GONE_SECS = 7 * 24 * 3600
# polls in a row that see the server's ls_list off before it leaves the list (a server just
# started says 0 until its friends.cfg has run, a few seconds into the first map)
OFF_POLLS = 2
MAX_SERVERS = 500
# sign-ups per visitor per hour
MAX_REGISTER = 20
DEFAULT_PORT = 27015
# the most packets one split reply may come in
MAX_PARTS = 16


# ---- asking a game server (A2S, over UDP) ------------------------------------------------

def _text(raw):
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        return raw.decode("latin-1")


def _cstr(data, i):
    end = data.index(b"\x00", i)
    return _text(data[i:end]), end + 1


def parse_info(data):
    """An A2S_INFO reply (after the FF FF FF FF header) as a dict, or None. 'I' is the
    reply HLDS gives today; 'm' is GoldSrc's old one."""
    if not data:
        return None
    try:
        if data[0] == 0x49:
            i = 2
            name, i = _cstr(data, i)
            map_, i = _cstr(data, i)
            folder, i = _cstr(data, i)
            _, i = _cstr(data, i)
            i += 2
            players, max_players, bots = data[i], data[i + 1], data[i + 2]
            password, secure = data[i + 5], data[i + 6]
        elif data[0] == 0x6D:
            i = 1
            _, i = _cstr(data, i)
            name, i = _cstr(data, i)
            map_, i = _cstr(data, i)
            folder, i = _cstr(data, i)
            _, i = _cstr(data, i)
            players, max_players = data[i], data[i + 1]
            password = data[i + 5]
            j = i + 6
            if data[j] == 1:
                _, j = _cstr(data, j + 1)
                _, j = _cstr(data, j)
                j += 1 + 4 + 4 + 1 + 1
            else:
                j += 1
            secure, bots = data[j], data[j + 1]
        else:
            return None
    except (IndexError, ValueError):
        return None
    return {"name": name, "map": map_, "game": folder, "players": players, "bots": min(bots, players),
            "max_players": max_players, "password": bool(password), "secure": bool(secure)}


def plain_list(servers, folder):
    """The listed servers of one game folder (cstrike, czero) as text: "gs <address>" a line
    (GoldSrc protocol 48). Any other folder: an empty list."""
    folder = folder.strip("/").lower()
    lines = ["// Loner-Strike servers"]
    for s in servers:
        addr = str(s.get("address") or "")
        if folder and str(s.get("game") or "").lower() == folder and addr and all(c.isalnum() or c in ".-:[]" for c in addr):
            lines.append("gs " + addr)
    return "\n".join(lines) + "\n"


def parse_rules(data):
    """An A2S_RULES reply ('E', after the header) as a dict of setting: value, or None."""
    if not data or data[0] != 0x45:
        return None
    try:
        count = int.from_bytes(data[1:3], "little")
        out, i = {}, 3
        for _ in range(count):
            k, i = _cstr(data, i)
            v, i = _cstr(data, i)
            out[k] = v
        return out
    except (IndexError, ValueError):
        return None


def parse_players(data):
    """An A2S_PLAYER reply ('D', after the header) as a list of player names, or None. (A2S says
    names, scores and times only: never SteamIDs.)"""
    if not data or data[0] != 0x44:
        return None
    try:
        count, i, out = data[1], 2, []
        for _ in range(count):
            i += 1  # index
            name, i = _cstr(data, i)
            i += 8  # score, duration
            out.append(name)
        return out
    except (IndexError, ValueError):
        return None


def players(listed):
    """The names of the players on a server now, or None when it didn't say."""
    found = clean_address(listed)
    if not found:
        return None
    return ask(found[1], PLAYERS, parse_players)


def _receive(s, deadline):
    """One reply, put back together when GoldSrc split it over several packets. The whole
    reply has to arrive by `deadline` (time.monotonic()), in MAX_PARTS packets at most."""
    def recv():
        left = deadline - time.monotonic()
        if left <= 0:
            raise socket.timeout()
        s.settimeout(left)
        return s.recv(4096)
    data = recv()
    if data[:4] != SPLIT:
        return data
    parts, rid = {}, data[4:8]
    for _ in range(MAX_PARTS):
        if data[:4] != SPLIT or data[4:8] != rid or len(data) < 9:
            return None
        # GoldSrc: the high four bits are this packet's number, the low four how many
        number, total = data[8] >> 4, data[8] & 0x0F
        if total == 0 or number >= total:
            return None
        parts[number] = data[9:]
        if all(n in parts for n in range(total)):
            return b"".join(parts[n] for n in range(total))
        data = recv()
    return None


def ask(address, request, parse, timeout=2.0):
    """Sends an A2S request (answering a challenge if asked for one); the parsed reply, or None."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.settimeout(timeout)
    try:
        s.connect(address)
        challenge = HEADER if request in (RULES, PLAYERS) else b""
        for _ in range(3):
            s.send(request + challenge)
            data = _receive(s, time.monotonic() + timeout)
            if not data or data[:4] != HEADER:
                return None
            body = data[4:]
            if body[:1] == b"A" and len(body) >= 5:
                challenge = body[1:5]
                continue
            return parse(body)
    except OSError:
        return None
    finally:
        s.close()
    return None


def ping(address, timeout=2.0):
    """Whether a server answers the engine's own ping. Before Loner-Strike's ReHLDS ls11, a server
    off Steam's list (started with -nomaster: the app's unlisted servers) answered that and no
    A2S query, so it can't be listed until its server files are updated."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.settimeout(timeout)
    try:
        s.connect(address)
        s.send(PING)
        return s.recv(64)[:5] == HEADER + b"j"
    except OSError:
        return False
    finally:
        s.close()


# ---- addresses ----------------------------------------------------------------------------

def clean_address(text):
    """("host:port" as listed, (ip, port) to ask) for an address on the internet, or None.
    Private, local and other non-public addresses are refused."""
    text = (text or "").strip().lower()
    if not text or len(text) > 100:
        return None
    host, _, port = text.rpartition(":") if ":" in text else (text, "", str(DEFAULT_PORT))
    try:
        port = int(port)
    except ValueError:
        return None
    if not 1 <= port <= 65535 or not host or not all(c.isalnum() or c in ".-" for c in host):
        return None
    try:
        ip = socket.getaddrinfo(host, port, socket.AF_INET, socket.SOCK_DGRAM)[0][4][0]
    except (OSError, IndexError):
        return None
    if not ipaddress.ip_address(ip).is_global:
        return None
    return f"{host}:{port}", (ip, port)


def _is_ip(listed):
    try:
        ipaddress.ip_address(listed.rpartition(":")[0])
        return True
    except ValueError:
        return False


def check(listed):
    """Asks a server for its details and its ls_list setting: (info or None, rules or None).
    (roles.py's claims use this one.)"""
    return check_at(listed)[:2]


def check_at(listed):
    """check(), with the "ip:port" it asked (or None): a host name is looked up once, and that
    one address is both the one asked and the one kept, so the answer and the address always
    belong together. For the list's own polls and sign-ups."""
    found = clean_address(listed)
    if not found:
        return None, None, None
    _, addr = found
    info = ask(addr, INFO, parse_info)
    rules = ask(addr, RULES, parse_rules) if info else None
    return info, rules, f"{addr[0]}:{addr[1]}"


# ---- the list -----------------------------------------------------------------------------

class Registry:
    def __init__(self, path):
        self.path = path
        self.lock = threading.Lock()
        self.servers = {}
        try:
            with open(path) as f:
                self.servers = json.load(f).get("servers", {})
        except (OSError, ValueError):
            pass

    def _save(self):
        tmp = self.path + ".tmp"
        try:
            with open(tmp, "w") as f:
                json.dump({"servers": self.servers}, f)
            os.replace(tmp, self.path)
        except OSError:
            pass

    def update(self, listed, info, rules, now, ip=None):
        """Takes in what a server said (ip: the "ip:port" that answered, kept with the answer
        for public()'s one row per server). Entries are never merged or removed because of
        where a name points: each stays as it was registered. True while it's on the list."""
        with self.lock:
            entry = self.servers.get(listed)
            if info and rules is not None and rules.get("ls_list") != "1":
                # the host turned the list off (or never turned it on); a listed server only
                # leaves after OFF_POLLS polls in a row say so (not the moment after a start)
                if entry:
                    entry["off"] = entry.get("off", 0) + 1
                    if entry["off"] >= OFF_POLLS:
                        del self.servers[listed]
                    self._save()
                return False
            if info and rules is not None:
                if not entry:
                    if len(self.servers) >= MAX_SERVERS:
                        return False
                    # names only: at most MAX_PER_SERVER - 1 host names per ip:port, so many names
                    # pointed at one server (wildcard DNS) can't fill the list. The server's own IP
                    # entry is never refused or counted, so names registered first can't squat it.
                    if ip and listed != ip and sum(1 for a, e in self.servers.items() if a != ip and e.get("ip") == ip) >= MAX_PER_SERVER - 1:
                        return False
                    entry = {"since": now}
                    self.servers[listed] = entry
                entry.update(info=info, seen=now, off=0)
                if ip:
                    entry["ip"] = ip
                else:
                    entry.pop("ip", None)
                self._save()
                return True
            if entry and now - entry.get("seen", 0) > GONE_SECS:
                del self.servers[listed]
                self._save()
            return False

    def public(self, now):
        with self.lock:
            fresh = {a: e for a, e in self.servers.items() if now - e.get("seen", 0) <= FRESH_SECS}
            # One row per server, decided here only (nothing stored changes). The rule: a host
            # name's row is left out when its last answer came from an IP that is itself
            # listed, and that IP answered in the same poll (seen within one poll of each
            # other). The IP's own row stays as it is, with its own details, address and age,
            # so a name someone points at another person's server can only hide itself, never
            # change or remove that server's row. Names are never folded into each other.
            def same_server(a, e):
                ip_entry = fresh.get(e.get("ip") or "")
                return not _is_ip(a) and ip_entry is not None and e["ip"] != a and abs(e.get("seen", 0) - ip_entry.get("seen", 0)) <= POLL_SECS
            out = [dict(e["info"], address=a, since=e["since"]) for a, e in fresh.items() if not same_server(a, e)]
        out.sort(key=lambda s: (-(s["players"] - s["bots"]), -s["players"], s["name"].lower()))
        return out

    def addresses(self):
        with self.lock:
            return list(self.servers)

    def poll(self):
        while True:
            started = time.time()
            with ThreadPoolExecutor(max_workers=16) as pool:
                listed_now = self.addresses()
                for listed, (info, rules, ip) in zip(listed_now, pool.map(check_at, listed_now)):
                    self.update(listed, info, rules, time.time(), ip)
            time.sleep(max(5, POLL_SECS - (time.time() - started)))


class RateLimit:
    def __init__(self, per_hour):
        self.per_hour = per_hour
        self.lock = threading.Lock()
        self.hits = {}

    def allow(self, who, now):
        with self.lock:
            recent = [t for t in self.hits.get(who, []) if now - t < 3600]
            if len(recent) >= self.per_hour:
                self.hits[who] = recent
                return False
            recent.append(now)
            self.hits[who] = recent
            # forget visitors from more than an hour ago
            if len(self.hits) > 10000:
                self.hits = {k: v for k, v in self.hits.items() if v and now - v[-1] < 3600}
            return True


def make_handler(registry, limit, asker=check_at, community=None, pinger=ping):
    class Handler(BaseHTTPRequestHandler):
        server_version = "list"
        sys_version = ""
        timeout = 10

        def log_message(self, *args):
            pass

        def _send(self, code, body, cache="no-store"):
            data = json.dumps(body).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", cache)
            self.send_header("Access-Control-Allow-Origin", "*")
            self.send_header("X-Content-Type-Options", "nosniff")
            self.end_headers()
            if self.command != "HEAD":
                self.wfile.write(data)

        def _send_text(self, code, text, cache="no-store"):
            data = text.encode()
            self.send_response(code)
            self.send_header("Content-Type", "text/plain; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", cache)
            self.send_header("Access-Control-Allow-Origin", "*")
            self.send_header("X-Content-Type-Options", "nosniff")
            self.end_headers()
            if self.command != "HEAD":
                self.wfile.write(data)

        def _visitor(self):
            # behind a Cloudflare Tunnel on this machine: Cloudflare sets CF-Connecting-IP
            # itself (a visitor can't), and nothing else is trusted
            peer = self.client_address[0]
            if peer == "127.0.0.1":
                return (self.headers.get("CF-Connecting-IP") or peer).strip()
            return peer

        def _community(self, method):
            if community and self.path.startswith("/community/"):
                community.handle(self, method, self._visitor())
                return True
            if community and getattr(community, "rolesvc", None) and self.path.startswith("/roles/"):
                import community as cm
                community.rolesvc.handle(self, method, self._visitor(), cm.read_body, cm.reply)
                return True
            if community and self.path.split("?", 1)[0] == "/discord/interactions" and method == "POST":
                community.interactions(self)
                return True
            return False

        def do_GET(self):
            if self._community("GET"):
                return
            path = self.path.split("?", 1)[0]
            if path == "/servers":
                now = time.time()
                self._send(200, {"servers": registry.public(now), "updated": int(now)}, "public, max-age=30")
            elif path.startswith("/v1/servers/"):
                # the same list as a static text list (one "gs <address>" line per server in that
                # game folder), the format some other clients read from a base URL
                self._send_text(200, plain_list(registry.public(time.time()), path[len("/v1/servers/"):]), "public, max-age=30")
            else:
                self._send(404, {"error": "not found"})

        do_HEAD = do_GET

        def do_POST(self):
            if self._community("POST"):
                return
            if self.path.split("?", 1)[0] != "/register":
                return self._send(404, {"error": "not found"})
            if not limit.allow(self._visitor(), time.time()):
                return self._send(429, {"error": "Too many sign-ups from here. Try again in an hour."})
            try:
                size = int(self.headers.get("Content-Length") or 0)
                body = json.loads(self.rfile.read(min(size, 1024)) or b"{}") if 0 < size <= 1024 else {}
            except ValueError:
                body = {}
            found = clean_address(body.get("address") if isinstance(body, dict) else None)
            if not found:
                return self._send(400, {"error": "That isn't an address on the internet, like play.example.com:27015."})
            listed = found[0]
            # (the address that answered comes back with the answer: one lookup)
            info, rules, ip = (tuple(asker(listed)) + (None,))[:3]
            if not info:
                if pinger(found[1]):
                    return self._send(200, {"ok": False, "error": "The server is up but doesn't answer server queries. Update its server files in Loner-Strike (the server's Maintenance), then try again."})
                return self._send(200, {"ok": False, "error": "The server didn't answer from the internet. Check it's running and its port is open."})
            if rules is None:
                return self._send(200, {"ok": False, "error": "The server answered but wouldn't say its settings. Try again in a minute."})
            if rules.get("ls_list") != "1":
                return self._send(200, {"ok": False, "error": "The server isn't set to be listed yet. Its change takes effect from the next map."})
            if not registry.update(listed, info, rules, time.time(), ip):
                return self._send(200, {"ok": False, "error": "The list is full right now."})
            self._send(200, {"ok": True, "address": listed})

        def do_DELETE(self):
            if self._community("DELETE"):
                return
            self._send(404, {"error": "not found"})

        def do_OPTIONS(self):
            self.send_response(204)
            self.send_header("Access-Control-Allow-Origin", "*")
            self.send_header("Access-Control-Allow-Methods", "GET")
            self.send_header("Access-Control-Max-Age", "86400")
            self.send_header("Content-Length", "0")
            self.end_headers()

    return Handler


def main():
    p = argparse.ArgumentParser(description="Loner-Strike server list")
    p.add_argument("--listen", type=int, default=8100, help="port on 127.0.0.1")
    p.add_argument("--state", required=True, help="file that keeps the list between restarts")
    p.add_argument("--community-db", default="", help="turns on community creations: their SQLite database")
    p.add_argument("--roles-db", default="", help="turns on community roles (links, supporters, server moderators): their SQLite database")
    p.add_argument("--recheck-hours", type=float, default=24, help="how often every community page is checked again")
    p.add_argument("--admin-remote", action="store_true",
                   help="also answer moderation through the tunnel (default: only on this machine, via ssh -L)")
    a = p.parse_args()
    registry = Registry(a.state)
    threading.Thread(target=registry.poll, daemon=True).start()
    community = None
    if a.community_db:
        import community as cm
        # secrets come from the service's env file (EnvironmentFile=, root-only, 0600), never on
        # the command line; taken out of the environment once read
        token = os.environ.pop("COMMUNITY_ADMIN_TOKEN", "").strip()
        publish_token = os.environ.pop("COMMUNITY_PUBLISH_TOKEN", "").strip()
        webhook = os.environ.pop("COMMUNITY_MOD_WEBHOOK", "").strip()
        community = cm.Community(cm.Store(a.community_db), token=token, notifier=cm.Notifier(webhook),
                                 admin_local=not a.admin_remote, publish_token=publish_token)
        # the private mod channel's cards and buttons, through the bot application
        bot_token = os.environ.pop("DISCORD_BOT_TOKEN", "").strip()
        channel = os.environ.get("DISCORD_CHANNEL_ID", "").strip()
        # the public feed #new-on-community: a card when a creation is first listed or gets a new file
        public = os.environ.get("DISCORD_PUBLIC_CHANNEL_ID", "").strip()
        if bot_token and public:
            import modbot
            community.announcer = cm.Announcer(modbot.Bot(bot_token, public).post)
        if bot_token and channel:
            import modbot
            modbot.Mod(community, modbot.Bot(bot_token, channel), os.environ.get("DISCORD_PUBLIC_KEY", "").strip(),
                       os.environ.get("DISCORD_GUILD_ID", "").strip(), os.environ.get("DISCORD_MOD_ROLES", "").split(","),
                       os.environ.get("DISCORD_OWNER_ID", "").strip(), webhook=webhook,
                       apply_channel=os.environ.get("DISCORD_APPLY_CHANNEL_ID", "").strip(),
                       apply_roles=os.environ.get("DISCORD_APPLY_ROLES", "").split(","),
                       apply_privileged=os.environ.get("DISCORD_APPLY_PRIVILEGED", "moderator").split(","))
            everyone_role = os.environ.get("DISCORD_EVERYONE_ROLE", "Spectators").strip()
            guild = os.environ.get("DISCORD_GUILD_ID", "").strip()
            if everyone_role and guild:
                # the role every member has, given to newcomers every couple of minutes (everyone.py)
                import everyone
                threading.Thread(target=everyone.Everyone(modbot.Bot(bot_token, channel), guild, everyone_role).run,
                                 daemon=True).start()
        if a.roles_db:
            import roles
            # POLAR_WEBHOOK_SECRET from the env file; taken out of the environment once read
            community.rolesvc = roles.Roles(roles.Store(a.roles_db), clean=clean_address, asker=check, players=players,
                                            polar_secret=os.environ.pop("POLAR_WEBHOOK_SECRET", "").strip(),
                                            mod=community.notifier if hasattr(community.notifier, "interaction") else None,
                                            deciders=os.environ.get("DISCORD_SERVERMOD_DECIDERS", "").split(","),
                                            # days per one-time donation, stacking (0: for good), and what it has to be
                                            days=int(os.environ.get("POLAR_SUPPORTER_DAYS", os.environ.get("SUPPORTER_DAYS", "30")) or 0),
                                            min_cents=int(os.environ.get("POLAR_SUPPORTER_MIN_CENTS", "300") or 0),
                                            # the support products' ids (one-time and monthly); none: nothing counts
                                            products=os.environ.get("POLAR_SUPPORTER_PRODUCTS", "").split(","))
        if getattr(community, "rolesvc", None) and community.rolesvc.mod:
            # the Supporter role in Discord, kept as the roles' rules say (hourly)
            threading.Thread(target=community.rolesvc.sync_loop, daemon=True).start()
        if a.recheck_hours > 0:
            threading.Thread(target=community.recheck_loop, args=(a.recheck_hours,), daemon=True).start()
    radio_hook = os.environ.pop("DISCORD_RADIO_WEBHOOK", "").strip()
    if radio_hook:
        # the radio board in Discord: what every station is playing, once a minute (radio.py)
        import radio
        board = radio.Board(radio_hook, os.path.join(os.path.dirname(os.path.abspath(a.state)), "radio.json"))
        threading.Thread(target=board.run, daemon=True).start()
    server =ThreadingHTTPServer(("127.0.0.1", a.listen), make_handler(registry, RateLimit(MAX_REGISTER), community=community))
    server.daemon_threads = True
    server.serve_forever()


if __name__ == "__main__":
    main()
