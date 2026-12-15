#!/usr/bin/env python3
"""runall.py: aibench.py runs one after another (test only). Before each: the player's game not running,
and the card's and processor's load noted (other work on the computer makes a run noisy).

  runall.py <log> <config.json> [<config.json> ...]
"""
import os
import subprocess
import sys
import time

NOWIN = 0x08000000
HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    log = open(sys.argv[1], 'a', encoding='utf-8')

    def say(*a):
        log.write(time.strftime('%H:%M:%S ') + ' '.join(str(x) for x in a) + '\n')
        log.flush()
    for cfg in sys.argv[2:]:
        if 'hl.exe' in subprocess.run(['tasklist', '/fi', 'imagename eq hl.exe', '/nh'], capture_output=True, text=True, creationflags=NOWIN).stdout.lower():
            say('INGAME: stopped before', cfg)
            return
        smi = subprocess.run(['nvidia-smi', '--query-gpu=utilization.gpu,memory.used', '--format=csv,noheader'], capture_output=True, text=True, creationflags=NOWIN).stdout.strip()
        say('start', cfg, 'card', smi)
        t0 = time.time()
        r = subprocess.run([sys.executable, os.path.join(HERE, 'aibench.py'), os.path.join(HERE, cfg)], creationflags=NOWIN)
        say('end', cfg, 'rc', r.returncode, '%.0f s' % (time.time() - t0))
        time.sleep(10)
    say('ALLDONE')


if __name__ == '__main__':
    main()
