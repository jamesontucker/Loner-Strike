#!/usr/bin/env python3
"""voiceclient.py: the stand-in person (scripts/career-night-tests/standin.py) with a voice. Test only.

It joins a LAN test server as a real player and, on request, talks: a clip's Steam voice packets
(the .pkt files aibench.py makes from recordings) go out as clc_voicedata at the pace they were
spoken, the way the game sends a held voice key. It also listens: every bot voice packet that reaches
it (svc_voicedata with a voice pack SteamID, account 0xF000xxxx) and every chat line it's shown.

  voiceclient.py <port> <name> --cmds FILE --log FILE [--script "..."]

FILE lines: "play <file.pkt> <tag>" talks; anything else is a client command; "quit" ends it.
Log lines (tab separated, wall clock in ms):
  <ms> talk_start <tag>     <ms> talk_end <tag> <packets>      (the last packet sent: the key let go)
  <ms> botvoice <slot> <voice id> <len>    a bot voice packet arrived (the first of a talk: gap > 0.4 s)
  <ms> chat <name> <text>
"""
import argparse
import os
import re
import struct
import sys
import time

# (the one stand-in person, scripts/career-night-tests/standin.py: imported from there, never copied beside this file)
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "career-night-tests"))
from standin import Client, cmd_lines, say, shown  # noqa: E402

VOICE = re.compile(rb'\x35(.)(..)(.)(.)\x00\xf0\x01\x00\x10\x01', re.S)
# (SayText: the format, then the name - empty in ReGameDLL's say, which puts the sender's slot in front - then the text)
CHAT = re.compile(rb'#Cstrike_Chat_[A-Za-z]*\x00([^\x00]{0,40})\x00([^\x00]{1,200})\x00', re.S)


# (AIBENCH_DUMP=<file>: every packet's body as it came, for looking into what the client got)
DUMP = open(os.environ['AIBENCH_DUMP'], 'ab') if os.environ.get('AIBENCH_DUMP') else None


def ms():
    return int(time.time() * 1000)


def load_pkt(path):
    """A .pkt: u16 packet count, u16 ms per packet, then u16 length + bytes each (aibench.py's)"""
    b = open(path, 'rb').read()
    n, step = struct.unpack_from('<HH', b, 0)
    i, out = 4, []
    for _ in range(n):
        (ln,) = struct.unpack_from('<H', b, i)
        out.append(b[i + 2:i + 2 + ln])
        i += 2 + ln
    return out, step / 1000.0


class VoiceClient(Client):
    def __init__(self, *a, log=None, **k):
        super().__init__(*a, **k)
        self.logf = log
        self.last_voice = {}
        self.talking = None

    def log(self, *f):
        self.logf.write('\t'.join(str(x) for x in (ms(),) + f) + '\n')
        self.logf.flush()

    def poll(self):
        # (the same as standin's, then the body looked through for bot voice and chat)
        r = super().poll()
        body = getattr(self, '_last_body', None)
        if body is not None:
            self._last_body = None
            if DUMP:
                DUMP.write(struct.pack('<dI', time.time(), len(body)) + body)
            now = time.time()
            for m in VOICE.finditer(body):
                slot = m.group(1)[0]
                ln = struct.unpack('<H', m.group(2))[0]
                vid = m.group(3)[0] | (m.group(4)[0] << 8)
                last = self.last_voice.get(slot, 0)
                if now - last > 0.4:
                    self.log('botvoice', slot, vid, ln)
                self.last_voice[slot] = now
            for m in CHAT.finditer(body):
                self.log('chat', m.group(1).decode('utf-8', 'replace'), m.group(2).decode('utf-8', 'replace').strip())
        return r


def patch_unmunge():
    """standin.unmunge, keeping each body so poll() can look through it"""
    import standin
    orig = standin.unmunge

    def keep(data, seq, table=standin.T2):
        out = orig(data, seq, table)
        if table is standin.T2 and VoiceClient.current is not None:
            VoiceClient.current._last_body = out
        return out
    standin.unmunge = keep


VoiceClient.current = None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('port', type=int)
    ap.add_argument('name')
    ap.add_argument('--host', default='127.0.0.1')
    ap.add_argument('--cmds', required=True)
    ap.add_argument('--log', required=True)
    ap.add_argument('--script', default='')
    ap.add_argument('--secs', type=float, default=36000)
    a = ap.parse_args()
    patch_unmunge()
    logf = open(a.log, 'a', encoding='utf-8')
    c = VoiceClient(a.host, a.port, a.name, log=logf)
    VoiceClient.current = c
    c.s.settimeout(0.002)
    c.connect()
    c.cmd('new')
    c.new_at = time.time()
    t0 = time.time()
    script = []
    for part in [p for p in a.script.split(';') if p.strip()]:
        at, text = part.split(':', 1)
        script.append((float(at), text.strip()))
    spawned_at = None
    pos = os.path.getsize(a.cmds) if os.path.exists(a.cmds) else 0
    rest = b''
    last_send = 0.0
    talk = None  # [packets, step, start, next index, tag]
    last_cmds = 0.0
    while time.time() - t0 < a.secs:
        while c.poll():
            pass
        now = time.time()
        if now - c.last_in > 15:
            say('gone: nothing from the server for 15 s')
            c.log('gone')
            return 2
        if not c.spawned and c.spawncount is not None:
            c.cmd('spawn %d %d' % (c.spawncount, c.crc))
            c.spawned = True
            if spawned_at is None:
                spawned_at = now
                script = sorted(script + [(3.0, 'vmodenable 1'), (3.1, 'vban 0 0 0 0')], key=lambda x: x[0])
            say('spawned')
            c.log('spawned')
        if not c.spawned and c.spawncount is None and now - c.new_at > 8:
            c.cmd('new')
            c.new_at = now
        if spawned_at is not None and c.spawned:
            while script and now - spawned_at >= script[0][0]:
                text = script.pop(0)[1]
                c.cmd(text)
        # talking: each packet once the sound in it has been said
        if talk:
            pk, step, start, i, tag = talk
            while i < len(pk) and now >= start + (i + 1) * step:
                c.send(b'\x08' + struct.pack('<h', len(pk[i])) + pk[i])
                last_send = now
                i += 1
            talk[3] = i
            if i >= len(pk):
                c.log('talk_end', tag, len(pk))
                talk = None
        if now - last_cmds > 0.02:
            last_cmds = now
            if os.path.exists(a.cmds) and os.path.getsize(a.cmds) > pos:
                with open(a.cmds, 'rb') as f:
                    f.seek(pos)
                    new = f.read()
                pos += len(new)
                # (whole lines as their bytes: a UTF-8 line reaches the game as typed, never cut at a byte str.splitlines()
                # takes for a line end, standin.cmd_lines)
                lines, rest = cmd_lines(rest + new)
                for line in lines:
                    if line == 'quit':
                        c.cmd('disconnect')
                        c.log('quit')
                        return 0
                    if line.startswith('play '):
                        _, path, tag = line.split(' ', 2)
                        pk, step = load_pkt(path)
                        talk = [pk, step, time.time(), 0, tag]
                        c.log('talk_start', tag)
                    else:
                        c.cmd(line)
                        c.log('cmd', shown(line))
        if now - last_send >= 0.03:
            c.send()
            last_send = now
    c.cmd('disconnect')
    return 0


if __name__ == '__main__':
    sys.exit(main())
