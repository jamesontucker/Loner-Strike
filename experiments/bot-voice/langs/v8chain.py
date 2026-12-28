# v8chain.py <deadline YYYY-MM-DD HH:MM> <step> [<step>...]: v4chain.py for pack 2g: runs the steps one after another at
# the lowest priority, each again while it stops for the card (exit 75: someone else wanted it), until the deadline.
# The card's queue: this job's line in F:/gpu-want while it waits for a free card (never while someone holds it); a step starts only when the line is the queue's first
# (or the only one), nobody holds F:/gpu-lock, the owner's game and anyone's training are off the card. The step takes
# the lock (v4lib.wait_clear: "<name> pid <pid> since <time>") and drops it when it ends; the chain's line leaves the
# queue while a step runs and comes back when the step yields. A step: "vx|nv|uzv|cpu|cputts script args..." (cpu: the nv venv, cputts: F:/ls-tts's, steps that need no card: run at once) (the venv, the script
# in V8_W, its arguments). Log: chain8.log (stdout).
import os, sys, time, subprocess, datetime
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v8lib import *
low()
dl = datetime.datetime.strptime(sys.argv[1], '%Y-%m-%d %H:%M')
PY = {'vx': 'S:/ls-agents/voices4/vx/Scripts/python.exe', 'nv': W + '/nv/Scripts/python.exe', 'uzv': W + '/uzv/Scripts/python.exe'}

def step_log(args):
    os.makedirs(W + '/logs', exist_ok=True)
    return W + '/logs/' + args[0].replace('.py', '') + '.log'

def run_step(py, args):
    """a step's own output (its progress, a traceback) to logs/<script>.log: a Windows child started with close_fds
    doesn't write to the chain's log"""
    with open(step_log(args), 'a', encoding='utf-8', errors='replace') as f:
        f.write(f"\n==== {time.strftime('%Y-%m-%d %H:%M:%S')} {' '.join(args)}\n"); f.flush()
        return subprocess.run([py, '-u', W + '/' + args[0]] + args[1:], stdout=f, stderr=subprocess.STDOUT, creationflags=0x40 | 0x08000000)

def my_turn():
    try:
        rows = [l for l in open(WANT, encoding='utf-8', errors='replace').read().splitlines() if l.strip()] if os.path.exists(WANT) else []
    except OSError:
        return False
    return not rows or ME in rows[0]

try:
    for step in sys.argv[2:]:
        venv, *args = step.split()
        if venv in ('cpu', 'cputts'):
            log('step', step)
            py = PY['nv'] if venv == 'cpu' else 'F:/ls-tts/venv/Scripts/python.exe'
            r = run_step(py, args)
            log('step', step, 'exit', r.returncode)
            if r.returncode:
                log('FAILED step', step, 'exit', r.returncode, '(its output:', step_log(args) + ')')
            continue
        while True:
            if datetime.datetime.now() > dl or stop_asked():
                log('FAILED: the deadline passed (or STOP) before', step); sys.exit(0)
            # (in the queue only while nobody holds the card: a line in F:/gpu-want makes the holder's own guard yield,
            # and this job is the lowest priority)
            held = foreign_lock()
            if held:
                unwant_card()
            else:
                want_card()
            why = (game() and 'the game is running') or held or integration_gpu() or others_busy() \
                or (not my_turn() and 'not our turn in gpu-want') \
                or (card_free_mb()[1] > int(os.environ.get('V4_BASE_MB', '3200')) and 'card in use') \
                or (commit_gb() > float(os.environ.get('V4_COMMIT_GB', '55')) and 'memory: %.0f GB committed' % commit_gb())
            if why:
                log('waiting for the card:', str(why)[:120]); time.sleep(60); continue
            unwant_card()
            log('step', step)
            r = run_step(PY[venv], args)
            log('step', step, 'exit', r.returncode)
            if r.returncode == 75:
                time.sleep(90); continue
            if r.returncode:
                log('FAILED step', step, 'exit', r.returncode, '(its output:', step_log(args) + ')')
            break
    zips = [a for st_ in sys.argv[2:] for a in st_.split() if a.endswith('.zip')]
    if zips and not all(os.path.exists(z) for z in zips):
        log('FAILED: the chain ended without', ', '.join(z for z in zips if not os.path.exists(z)))
    log('CHAIN DONE')
finally:
    unwant_card(); drop_lock()
