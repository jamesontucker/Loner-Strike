#!/usr/bin/env python3
"""alone.py: each AI helper by itself (test only, scripts/ai-latency): started alone, its card memory
before and after it loads, then the requests a whole-chain run sent it (replay.py) or, for speech, the
recordings (ls-voice --files). Nothing else of the bench runs meanwhile.

  alone.py <config.json> <run folder to replay> <out.txt>

config: {"helpers": [{"name": "...", "cmd": [...], "port": n, "who": "pchat"|"pintent"|"ptts"} |
                     {"name": "...", "files": [ls-voice, --files, --model, ..., wavs...]}]}
"""
import json
import os
import socket
import subprocess
import sys
import time

NOWIN = 0x08000000
HERE = os.path.dirname(os.path.abspath(__file__))


def vram():
    r = subprocess.run(['nvidia-smi', '--query-gpu=memory.used', '--format=csv,noheader,nounits'], capture_output=True, text=True, creationflags=NOWIN)
    try:
        return int(r.stdout.strip().splitlines()[0])
    except (ValueError, IndexError):
        return -1


def main():
    cfg = json.load(open(sys.argv[1]))
    run, out = sys.argv[2], open(sys.argv[3], 'a', encoding='utf-8')

    def say(*a):
        line = ' '.join(str(x) for x in a)
        print(line, flush=True)
        out.write(line + '\n')
        out.flush()
    for h in cfg['helpers']:
        if subprocess.run(['tasklist', '/fi', 'imagename eq hl.exe', '/nh'], capture_output=True, text=True, creationflags=NOWIN).stdout.lower().count('hl.exe'):
            say('INGAME: stopped')
            return
        before = vram()
        if 'files' in h:
            t0 = time.time()
            r = subprocess.run(h['files'], capture_output=True, text=True, creationflags=NOWIN)
            ms = [int(l.split('\t')[1]) for l in r.stdout.splitlines() if l.count('\t') >= 3]
            # (the first one sets up the model's buffers: left out, as the warm-up does in the game)
            ms = sorted(ms[1:])
            if ms:
                say('%s: n=%d median %d ms p95 %d ms (card memory %d MB before)' % (h['name'], len(ms), ms[len(ms) // 2], ms[min(len(ms) - 1, int(len(ms) * 0.95))], before))
            continue
        p = subprocess.Popen(h['cmd'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, stdin=subprocess.PIPE, creationflags=NOWIN)
        up = False
        for _ in range(240):
            try:
                socket.create_connection(('127.0.0.1', h['port']), timeout=1).close()
                up = True
                break
            except OSError:
                time.sleep(0.5)
        time.sleep(h.get('settle', 8))
        loaded = vram()
        say('%s: %s, card memory %d -> %d MB (+%d)' % (h['name'], 'up' if up else 'DIDNT START', before, loaded, loaded - before))
        if up:
            r = subprocess.run([sys.executable, os.path.join(HERE, 'replay.py'), run, h['who'], str(h['port']), '--n', str(h.get('n', 30))] + h.get('args', []),
                               capture_output=True, text=True, creationflags=NOWIN)
            say('  ' + (r.stdout.strip().splitlines() or ['(no output)'])[-1])
        try:
            p.stdin.close()
        except OSError:
            pass
        time.sleep(1)
        if p.poll() is None:
            subprocess.run(['taskkill', '/F', '/T', '/PID', str(p.pid)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=NOWIN)
        time.sleep(3)


if __name__ == '__main__':
    main()
