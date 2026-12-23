#!/usr/bin/env python3
"""standin.py: a stand-in person for Career night tests. A minimal GoldSrc (protocol 48) client
that joins a LAN server (sv_lan 1, from 127.0.0.1) as a real player, not a bot: the server, the
game DLL and AMX Mod X see a person (STEAM_ID_LAN), the same as the person at a listen server or a
friend joining. No game, no window, no Steam: it never draws or moves, it only stays connected and
sends client commands.

  standin.py <port> <name> [--cmds FILE] [--script "0.5:jointeam 1;0.6:joinclass 5;40:say /ready"]
             [--secs N] [--host 127.0.0.1] [--bind 127.0.0.2] [--password PW] [--hear "Running |No plan like"]

--bind: send from that address (a co-op friend on the same computer: gm_scrim takes only 127.0.0.1
for the host). --password: the server's join password (a co-op night has one).

--hear: words to watch for in what the server sends this person (a plugin's chat print, others' chat):
each text with one of them ('|' between them) is logged once as "heard: <text>", as the person's screen
would show it. A test reads them: gm_tactics' "Running <plan>." for a plan call, a bot caller's answer.

--script: "<seconds after spawn>:<client command>;..." sent in order. --cmds FILE: every new line
written to FILE later is sent as a client command too (a test runner drives it). Prints one line
per event (connected, spawned, sent, gone) and exits when the server drops it, after --secs, or
when FILE gets a line "quit".

Only for test servers: LAN mode accepts the empty Steam ticket (ReHLDS SV_ConnectClient_internal:
a failed Steam validation is let in when sv_lan is on). Never point it at a public server.
"""
import argparse
import bz2
import os
import re
import socket
import struct
import sys
import time

T2 = bytes([0x05, 0x61, 0x7A, 0xED, 0x1B, 0xCA, 0x0D, 0x9B, 0x4A, 0xF1, 0x64, 0xC7, 0xB5, 0x8E, 0xDF, 0xA0])
T3 = bytes([0x20, 0x07, 0x13, 0x61, 0x03, 0x45, 0x17, 0x72, 0x0A, 0x2D, 0x48, 0x0C, 0x4A, 0x12, 0xA9, 0xB5])
M32 = 0xFFFFFFFF


def _swap(c):
    return struct.unpack('<I', struct.pack('>I', c))[0]


def _xor_bytes(c, i, table):
    b = bytearray(struct.pack('<I', c))
    for j in range(4):
        b[j] ^= (0xA5 | (j << j) | j | table[(i + j) & 15]) & 0xFF
    return struct.unpack('<I', bytes(b))[0]


def munge(data, seq, table=T2):
    """COM_Munge2 / COM_Munge3 (common.cpp, the generic version)"""
    out = bytearray(data)
    for i in range(len(data) // 4):
        c = struct.unpack_from('<I', out, i * 4)[0]
        c ^= (~seq) & M32
        c = _swap(c)
        c = _xor_bytes(c, i, table)
        c ^= seq & M32
        struct.pack_into('<I', out, i * 4, c)
    return bytes(out)


def unmunge(data, seq, table=T2):
    """COM_UnMunge2 / COM_UnMunge3"""
    out = bytearray(data)
    for i in range(len(data) // 4):
        c = struct.unpack_from('<I', out, i * 4)[0]
        c ^= seq & M32
        c = _xor_bytes(c, i, table)
        c = _swap(c)
        c ^= (~seq) & M32
        struct.pack_into('<I', out, i * 4, c)
    return bytes(out)


def cmd_lines(buf):
    """The whole lines in what was read from a --cmds file, and the unfinished rest (kept for the next read).
    Split at b"\n" only and trimmed of ASCII spaces only, never decoded first: a line is typed as its UTF-8 bytes, and
    str.splitlines() / str.strip() on those bytes read as latin-1 take 0x85 (NEL: the second byte of Russian "х") and
    0xA0 (NBSP: "Р") for a line end and a space, which cut a Russian line in two mid-letter. Lines come back as latin-1
    str, so cmd() sends the very bytes."""
    *whole, rest = buf.split(b'\n')
    out = []
    for raw in whole:
        line = raw.rstrip(b'\r').strip(b' \t')
        if line:
            out.append(line.decode('latin-1'))
    return out, rest


def shown(line):
    """A command line as the log shows it (its UTF-8 read back)"""
    return line.encode('latin-1').decode('utf-8', 'replace')


def say(*a):
    print(time.strftime('%H:%M:%S'), *a, flush=True)


# (a console that can't show a letter - Windows' cp1252 and a Russian line - shows "?" for it, never stops the stand-in)
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(errors='replace')
    except (AttributeError, ValueError):
        pass


class Client:
    def __init__(self, host, port, name, bind='', password=''):
        self.addr = (host, port)
        self.name = name
        self.password = password
        self.s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        # (--bind 127.0.0.2: a co-op friend's stand-in on the same computer; the server takes only
        # 127.0.0.1 for the host's own game)
        if bind:
            self.s.bind((bind, 0))
        self.s.settimeout(0.05)
        self.out_seq = 1
        self.in_seq = 0
        self.in_rel = 0
        self.frags = {}
        self.spawncount = None
        self.crc = None
        self.playernum = None
        self.spawned = False
        self.reconnects = 0
        self.new_at = 0.0
        self.last_in = time.time()

    def oob(self, text, extra=b''):
        self.s.sendto(b'\xff\xff\xff\xff' + text.encode('latin-1') + extra, self.addr)

    def oob_reply(self, wait=5.0):
        end = time.time() + wait
        while time.time() < end:
            try:
                d, a = self.s.recvfrom(65536)
            except socket.timeout:
                continue
            if a[1] == self.addr[1] and d[:4] == b'\xff\xff\xff\xff':
                return d[4:]
        return None

    def connect(self):
        # (the server may still be starting: asked again for up to a minute)
        r = None
        for _ in range(30):
            self.oob('getchallenge steam\n')
            r = self.oob_reply(2.0)
            if r:
                break
        if not r or not r.startswith(b'A00000000'):
            raise SystemExit('no challenge: %r' % (r,))
        chal = r.split()[1].decode()
        prot = '\\prot\\3\\unique\\-1\\raw\\steam\\cdkey\\' + 'f' * 32
        info = '\\name\\%s\\model\\gordon\\topcolor\\0\\bottomcolor\\0\\rate\\25000\\cl_updaterate\\60\\cl_lw\\1\\cl_lc\\1\\_vgui_menus\\0\\_ah\\0\\lang\\en' % self.name
        if self.password:
            info += '\\password\\%s' % self.password
        self.oob('connect 48 %s "%s" "%s"\n' % (chal, prot, info), b'\x00' * 32)
        # (late answers to the earlier challenge requests are passed over)
        end = time.time() + 10
        r = None
        while time.time() < end:
            r = self.oob_reply(1.0)
            if r and not r.startswith(b'A'):
                break
        if not r or not r.startswith(b'B'):
            raise SystemExit('refused: %r' % (r,))
        say('connected', r.decode('latin-1', 'replace').strip())
        self.last_in = time.time()

    def send(self, payload=b''):
        if len(payload) < 8:
            payload += b'\x01' * (8 - len(payload))  # clc_nop
        w1 = self.out_seq & 0x3FFFFFFF
        w2 = (self.in_seq & 0x3FFFFFFF) | (self.in_rel << 31)
        seq = self.out_seq & 0xFF
        self.out_seq += 1
        self.s.sendto(struct.pack('<II', w1, w2) + munge(payload, seq), self.addr)

    def cmd(self, text):
        # clc_stringcmd (unreliable: a loopback LAN doesn't lose packets)
        self.send(b'\x03' + text.encode('latin-1') + b'\x00')

    def poll(self):
        try:
            d, a = self.s.recvfrom(65536)
        except socket.timeout:
            return None
        if a[1] != self.addr[1]:
            return None
        self.last_in = time.time()
        if not hasattr(self, "split"):
            self.split = {}
        if d[:4] == b'\xfe\xff\xff\xff':
            # a split packet (a server packet over the MTU, as ReHLDS sends at a busy round start): int -2,
            # int sequence, a byte (index << 4 | count), then the piece; whole, it is an ordinary packet
            sq = struct.unpack_from("<i", d, 4)[0]; b = d[8]; idx, cnt = b >> 4, b & 15
            parts = self.split.setdefault(sq, {})
            parts[idx] = d[9:]
            self.splits = getattr(self, "splits", 0) + 1
            if len(parts) < cnt:
                return None
            d = b"".join(parts[i] for i in range(cnt)); del self.split[sq]
            if d[:4] == b'\xff\xff\xff\xff':
                return None
        if d[:4] == b'\xff\xff\xff\xff':
            say('server says', d[4:].decode('latin-1', 'replace').strip())
            return 'oob'
        w1, w2 = struct.unpack_from('<II', d)
        seq = w1 & 0x3FFFFFFF
        if seq <= self.in_seq:
            return None
        body = unmunge(d[8:], w1 & 0xFF)
        if seq != self.in_seq + 1:
            self.lost = getattr(self, "lost", 0) + seq - self.in_seq - 1
        self.in_seq = seq
        if w1 >> 31:
            self.in_rel ^= 1
            h = hash(body[:64])
            self.rel_n = getattr(self, "rel_n", 0) + 1
            if h == getattr(self, "last_h", None):
                self.resent = getattr(self, "resent", 0) + 1
            self.last_h = h
            self.rel_bytes = getattr(self, "rel_bytes", 0) + len(body)
            now = time.time()
            if now - getattr(self, "rel_t", 0) > 5:
                say("rel stats: reliable packets %d, same body as last %d, bytes %d, lost packets %d, frag %d, split pieces %d" % (self.rel_n, getattr(self, "resent", 0), self.rel_bytes, getattr(self, "lost", 0), getattr(self, "fragn", 0), getattr(self, "splits", 0)))
                self.rel_t = now
        # a map change (gamemodes reloads the map for the night's bot profile, a changelevel): the server's
        # svc_stufftext "reconnect", obeyed as the game does, "new" again over this connection. (Found in the raw
        # reliable bytes: this client parses no other messages.) In any packet: in the signon it comes in a
        # fragmented one, but once in the game in a plain reliable one - a person who had just spawned as the
        # night's map reload began missed it and stayed on the old map, every command lost (r65 bench night)
        if b'\x09reconnect\n\x00' in body:
            self.reconnects += 1
            self.spawncount = None
            self.frags = {}
            self.spawned = False
            say('server asks to reconnect (map change)')
            self.cmd('new')
            self.new_at = time.time()
        if w1 & (1 << 30):
            self.fragn = getattr(self, "fragn", 0) + 1
        if getattr(self, "voice_dir", None):
            self.voice(body)
        if getattr(self, "hear_words", None):
            self.hear(body)
        pos = 0
        if w1 & (1 << 30):
            hdr = []
            for stream in range(2):
                if body[pos]:
                    fid, off, ln = struct.unpack_from('<Ihh', body, pos + 1)
                    hdr.append((stream, fid, off, ln))
                    pos += 9
                else:
                    pos += 1
            rest = body[pos:]
            for stream, fid, off, ln in hdr:
                if stream == 0:
                    self.frag(fid, rest[off:off + ln])
        return 'packet'

    def hear(self, body):
        # a text message in what came (TextMsg / SayText carry their text as plain bytes, ended by a 0): each
        # printable run with one of the words, once (a reliable message sent again isn't heard twice)
        now = time.time()
        # (who's in which slot: svc_updateuserinfo 13, byte slot, long userid, the userinfo string with \\name\\)
        names = self.__dict__.setdefault('names', {})
        for slot, info in re.findall(rb'\x0d([\x00-\x1f])[\s\S]{4}(\\[^\x00]*?\\name\\[^\x00]*)\x00', body):
            kv = info.split(b'\\')[1:]
            name = dict(zip(kv[0::2], kv[1::2])).get(b'name')
            if name:
                names[slot[0] + 1] = name
        # (a player's chat line, SayText: the sender's entity index, "#Cstrike_Chat_CT", the name (empty: the game
        # puts in the sender's) and the words as their own strings, is shown as the game shows it: "(name) words";
        # a bot caller's team chat answers come this way)
        chats = []
        for idx, n, w in re.findall(rb'([\x01-\x20])#Cstrike_Chat_\w*\x00([^\x00]*)\x00([^\x00]*)\x00', body):
            n = n or names.get(idx[0], b'')
            if not n and w and not getattr(self, 'unnamed', False):
                # (said once: a chat line from a slot no userinfo named, and the names known)
                self.unnamed = True
                say('chat from an unnamed slot', idx[0], {k: v.decode('latin-1') for k, v in names.items()})
            if w:
                chats.append(b'(' + (n or b'#%d' % idx[0]) + b') ' + w.strip(b'\r\n'))
        # (a chat line's color codes, 1-4, are taken out first: "^4Heard:^1 ..." is one text)
        for run in chats + re.findall(rb'[\x20-\x7e]{4,}', re.sub(rb'[\x01-\x04]', b'', body)):
            t = re.sub(rb'[\x01-\x04]', b'', run).decode('latin-1').strip()
            if any(w in t for w in self.hear_words) and now - self.heard.get(t, 0.0) > 3.0:
                self.heard[t] = now
                say('heard:', t)

    def voice(self, body):
        # bot voices the server sends this client (svc_voicedata 53: byte sender slot, short length, the packet;
        # gm_botvoice's packets start with the voice's SteamID 0xF000xxxx 0x01100001): logged, and each run of
        # one sender's packets (a clip) kept as an .lsv (LSV1, count, 60 ms, packets) for checking how it sounds
        i = body.find(b'\x01\x00\x10\x01')
        while i != -1:
            k = i - 4
            if k >= 4 and body[k + 3] == 0xF0 and body[k - 4] == 53:
                slot, ln = body[k - 3], struct.unpack_from('<H', body, k - 2)[0]
                pkt = bytes(body[k:k + ln])
                if 12 <= ln <= 400 and len(pkt) == ln:
                    vid = struct.unpack_from('<I', pkt, 0)[0] - 0xF0000000
                    now = time.time()
                    run = self.vrun
                    if run is None or run[0] != slot or run[1] != vid or now - run[3] > 1.0:
                        self.voice_end()
                        run = self.vrun = [slot, vid, [], now, now]
                        say('voice from slot %d (voice %d) starts' % (slot + 1, vid))
                    run[2].append(pkt)
                    run[3] = now
            i = body.find(b'\x01\x00\x10\x01', i + 1)

    def voice_end(self):
        run = getattr(self, "vrun", None)
        self.vrun = None
        if not run or not run[2]:
            return
        self.vclips = getattr(self, "vclips", 0) + 1
        path = os.path.join(self.voice_dir, 'clip%02d_slot%d_voice%d.lsv' % (self.vclips, run[0] + 1, run[1]))
        with open(path, 'wb') as f:
            f.write(b'LSV1' + struct.pack('<HH', min(len(run[2]), 65535), 60))
            for p in run[2]:
                f.write(struct.pack('<H', len(p)) + p)
        say('voice from slot %d (voice %d): %d packets over %.1f s -> %s' % (run[0] + 1, run[1], len(run[2]), run[3] - run[4], os.path.basename(path)))

    def frag(self, fid, chunk):
        bid, total = (fid >> 16) & 0xFFFF, fid & 0xFFFF
        if bid == 1:
            # (a new fragmented message: its pieces are numbered 1..total again)
            self.frags = {}
        self.frags[bid] = chunk
        if len(self.frags) < total:
            return
        data = b''.join(self.frags[i] for i in sorted(self.frags))
        self.frags = {}
        if data[:4] == b'BZ2\x00':
            try:
                data = bz2.decompress(data[4:])
            except (OSError, ValueError):
                return
        if self.spawncount is None:
            self.serverinfo(data)
        if getattr(self, "hear_words", None):
            # (a busy round start's reliable messages come in pieces: a chat print in them is read whole; the
            # sign-on's pieces carry every player's userinfo, the names chat lines are shown with)
            self.hear(data)

    def serverinfo(self, data):
        i = data.find(b'\x0b\x30\x00\x00\x00')  # svc_serverinfo, protocol 48
        if i < 0:
            return
        spawncount, crc_m = struct.unpack_from('<ii', data, i + 5)
        maxclients, playernum = data[i + 13 + 16], data[i + 14 + 16]
        crc = unmunge(struct.pack('<i', crc_m), (-1 - playernum) & 0xFF, T3)
        self.spawncount, self.playernum = spawncount, playernum
        # the map's CRC back, as the client's own map check (SV_Spawn_f unmunges it; a wrong one
        # is dropped 5 s later)
        sent = struct.unpack('<i', munge(crc, (-1 - spawncount) & 0xFF))[0]
        self.crc = sent
        say('serverinfo spawncount', spawncount, 'slot', playernum + 1, 'of', maxclients)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('port', type=int)
    ap.add_argument('name')
    ap.add_argument('--host', default='127.0.0.1')
    ap.add_argument('--cmds')
    ap.add_argument('--script', default='')
    ap.add_argument('--secs', type=float, default=3600)
    ap.add_argument('--bind', default='', help='the address to send from (127.0.0.2: a co-op friend)')
    ap.add_argument('--password', default='', help="the server's join password (a co-op night's)")
    ap.add_argument('--hear', default='', help="words ('|' between) to log when the server shows them to this person: heard: <text>")
    ap.add_argument('--voice-dir', default='', help='keep the bot voice the server sends this client: a log line per clip and the clip as .lsv here')
    a = ap.parse_args()
    c = Client(a.host, a.port, a.name, a.bind, a.password)
    c.vrun = None
    c.hear_words = [w for w in a.hear.split('|') if w]
    c.heard = {}
    if a.voice_dir:
        os.makedirs(a.voice_dir, exist_ok=True)
        c.voice_dir = a.voice_dir
    c.connect()
    c.cmd('new')
    c.new_at = time.time()
    t0 = time.time()
    script = []
    for part in [p for p in a.script.split(';') if p.strip()]:
        at, text = part.split(':', 1)
        script.append((float(at), text.strip()))
    spawned_at = None
    # (what the script sent since the last spawn: sent again after a map change, as a person picks their team and
    # the game turns voice on again on the new map; the night's own reload included)
    sent_list, seen_reconnects, extras = [], 0, False
    cmds_pos, cmds_rest = 0, b""
    if a.cmds and os.path.exists(a.cmds):
        cmds_pos = os.path.getsize(a.cmds)
    last_send = 0.0
    while time.time() - t0 < a.secs:
        c.poll()
        now = time.time()
        if now - c.last_in > 15:
            say('gone: nothing from the server for 15 s')
            return 2
        if c.reconnects != seen_reconnects:
            seen_reconnects = c.reconnects
            script = sorted(sent_list + script, key=lambda x: x[0])
            sent_list = []
            spawned_at = None
        if not c.spawned and c.spawncount is not None:
            c.cmd('spawn %d %d' % (c.spawncount, c.crc))
            c.spawned = True
            if spawned_at is None:
                spawned_at = now
            if not extras:
                extras = True
                # (as the game does once it's in: voice on, nobody muted; the server sends a bot's voice
                # only to players listening, gm_botvoice's heard-by. A few seconds in: a command sent with
                # spawn comes before the client is active and doesn't reach the game)
                # ("sendents", as the game sends once it's in: until then the server holds back its unreliable
                # messages, the bots' voice among them)
                script = sorted(script + [(2.5, 'sendents'), (3.0, 'vmodenable 1'), (3.1, 'vban 0 0 0 0')], key=lambda x: x[0])
            say('spawned')
        if not c.spawned and c.spawncount is None and now - c.new_at > 8:
            # (no answer to "new": the server was between maps; ask again)
            c.cmd('new')
            c.new_at = now
        if spawned_at is not None and c.spawned:
            while script and now - spawned_at >= script[0][0]:
                item = script.pop(0)
                sent_list.append(item)
                text = item[1]
                c.cmd(text)
                say('sent', text)
        if a.cmds and os.path.exists(a.cmds) and os.path.getsize(a.cmds) > cmds_pos:
            with open(a.cmds, 'rb') as f:
                f.seek(cmds_pos)
                new = f.read()
            cmds_pos += len(new)
            lines, cmds_rest = cmd_lines(cmds_rest + new)
            for line in lines:
                if line == 'quit':
                    c.voice_end()
                    c.cmd('disconnect')
                    say('quit')
                    return 0
                c.cmd(line)
                say('sent', shown(line))
        if now - last_send >= 0.05:
            c.send()
            last_send = now
        if spawned_at is None and now - t0 > 60:
            say('gone: no serverinfo in 60 s')
            return 3
    c.voice_end()
    c.cmd('disconnect')
    return 0


if __name__ == '__main__':
    sys.exit(main())
