# pclanes.py <done.txt> [workers]: jcheck2_win over every map in new\ not in done.txt (and not HnS), up to `workers` hidden
# servers (slots w1..wN), a map a server; a new one starts only while the PC's CPU load is under 75% and the owner's game
# (hl.exe) isn't running (once it is, none start again). Results in chk-pc\ (the bench's format). Log: pclanes.log
import subprocess, sys, os, time, threading, glob, json
F = r'F:\ls-dev\jumps201'
done = {l.strip() for l in open(sys.argv[1]) if l.strip()}
workers = int(sys.argv[2]) if len(sys.argv) > 2 else 10
out = F + r'\chk-pc'; os.makedirs(out, exist_ok=True)
maps = []
for f in glob.glob(F + r'\new\*.jmp'):
    m = os.path.basename(f)[:-4]
    if m in done or m.lower().startswith(('hns_', 'hnsbr_', 'hnscn_')) or os.path.exists(os.path.join(out, m + '.json')): continue
    n = sum(1 for l in open(f) if l.strip() and not l.startswith('#'))
    if n: maps.append((n, m))
maps.sort(reverse=True)
lock = threading.Lock(); log = open(F + r'\pclanes.log', 'a'); game_seen = threading.Event()
def say(s):
    with lock: log.write(time.strftime('%H:%M:%S ') + s + '\n'); log.flush()
def load():
    try:
        r = subprocess.run(['powershell', '-NoProfile', '-Command', '(Get-CimInstance Win32_Processor | Measure-Object LoadPercentage -Average).Average'], capture_output=True, text=True, timeout=30)
        return float(r.stdout.strip() or 100)
    except Exception: return 100.0
def game():
    r = subprocess.run(['tasklist', '/FI', 'IMAGENAME eq hl.exe', '/NH'], capture_output=True, text=True, timeout=30)
    return 'hl.exe' in r.stdout.lower()
say('start: %d maps, %d links, %d workers' % (len(maps), sum(n for n, _ in maps), workers))
def worker(k):
    time.sleep(k * 20)   # (servers come up one by one: the load reading sees each)
    while True:
        with lock:
            if not maps: return
        if game_seen.is_set(): return
        waited = 0
        while (load() > 75 or game()) and waited < 1800:
            if game(): game_seen.set(); say('w%d: the owner\'s game is running: no new servers' % k); return
            time.sleep(30); waited += 30
        with lock:
            if not maps: return
            n, m = maps.pop(0)
        t = time.time()
        try:
            subprocess.run([sys.executable, F + r'\jcheck2_win.py', str(k), 'P_' + m, F + r'\new', out, m], timeout=n * 4 + 900, capture_output=True)
            rc = 'ok'
        except subprocess.TimeoutExpired:
            rc = 'TIMEOUT'
        res = json.load(open(os.path.join(out, m + '.json'))) if os.path.exists(os.path.join(out, m + '.json')) else None
        say('w%d %s %d links: %s %s %.0f s' % (k, m, n, rc, ('kept %d' % res['kept']) if res else 'no result', time.time() - t))
th = [threading.Thread(target=worker, args=(k,)) for k in range(1, workers + 1)]
[x.start() for x in th]; [x.join() for x in th]
say('ALL DONE')
