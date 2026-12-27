# jall.py <outdir> <procs> <parallel> [--oldsolid] [--zombie] [maps...]: jumpfind for every pack map (bsp\, nav\) not done yet; log <outdir>\jall.log
import subprocess, sys, os, time, json, threading
R = r'F:\ls-dev\jumps201'
out, procs, par = sys.argv[1], sys.argv[2], int(sys.argv[3])
extra = [a for a in ('--oldsolid', '--zombie', '--scoutz') if a in sys.argv]
maps = [a for a in sys.argv[4:] if not a.startswith('--')]
if not maps:
    maps = [x['map'] for x in json.load(open(R + r'\list.json'))['maps']]
os.makedirs(out, exist_ok=True)
lock = threading.Lock(); log = open(os.path.join(out, 'jall.log'), 'a')
def say(s):
    with lock:
        log.write(time.strftime('%H:%M:%S ') + s + '\n'); log.flush()
todo = [m for m in maps if not os.path.exists(os.path.join(out, m + '.jmp'))]
def worker():
    while True:
        with lock:
            if not todo: return
            m = todo.pop(0)
        bsp = os.path.join(R, 'bsp', m + '.bsp')
        if not os.path.exists(bsp):
            say('%s: no bsp' % m); continue
        t = time.time()
        try:
            r = subprocess.run([sys.executable, os.path.join(R, 'jf', 'jumpfind.py'), bsp, os.path.join(R, 'nav', m + '.nav'),
                                os.path.join(out, m + '.jmp.part'), '--procs', procs] + extra, capture_output=True, text=True, timeout=3 * 3600)
            if r.returncode == 0:
                os.replace(os.path.join(out, m + '.jmp.part'), os.path.join(out, m + '.jmp'))
            say('%s rc %d %.0f s: %s %s' % (m, r.returncode, time.time() - t, r.stdout.strip().replace('\n', ' | '), r.stderr[-800:].strip()))
        except subprocess.TimeoutExpired:
            say('%s timed out' % m)
ths = [threading.Thread(target=worker) for _ in range(par)]
[t.start() for t in ths]; [t.join() for t in ths]
say('ALL DONE')
