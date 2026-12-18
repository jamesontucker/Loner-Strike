# zr.py <queue.json>: Zombie Plague climb tests on the PC (zpclimb agent). One hidden native hlds at a time,
# 127.0.0.1 -nomaster +sv_lan 1, below normal priority; the stand-in person (standin.py) joins and zpc.amxx puts it at
# the job's climb spots. Jobs: {label,map,mode,quota,brain,cvars[],spots,secs,standin,trace,cmds[]}. Ends by itself.
import sys, os, subprocess, threading, time, shutil, glob, socket, json, secrets
R = r'S:\ls-agents\zpclimb'; D = R + '\\' + (sys.argv[2] if len(sys.argv) > 2 else 'srv'); C = D + r'\cstrike'; A = C + r'\addons\amxmodx'; G = A + r'\data\gamemodes'
PORT = int(sys.argv[3]) if len(sys.argv) > 3 else 27661; Q = sys.argv[1]; STOP = threading.Event(); T0 = time.time(); MAXT = float(os.environ.get('ZR_MAXT', 4 * 3600))
def say(*a):
    with open(Q + '.out', 'a') as f: f.write(time.strftime('%H:%M:%S ') + ' '.join(map(str, a)) + '\n')
def watch():
    while not STOP.is_set():
        o = subprocess.run(['powershell', '-NoProfile', '-Command', "@(Get-Process hl -EA 0 | ? { -not $_.Path -or $_.Path -notlike 'F:\\*' }).Count"], capture_output=True, text=True).stdout.strip()
        if o not in ('', '0'): say('HL OPEN: stopping'); STOP.set()
        if os.path.exists(R + r'\stop.flag') or os.path.exists(Q + '.stop'): say('stop.flag'); STOP.set()
        if time.time() - T0 > MAXT: say('too long: stopping'); STOP.set()
        STOP.wait(5)
def rcon(pw, cmd, wait=.8):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(.8); a = ('127.0.0.1', PORT)
    try:
        s.sendto(b'\xff\xff\xff\xffchallenge rcon\n', a); c = s.recv(1024).split()[2].strip(b'\x00\n').decode()
        s.sendto(b'\xff\xff\xff\xffrcon %s "%s" %s\n' % (c.encode(), pw.encode(), cmd.encode()), a); out = b''; s.settimeout(wait)
        try:
            while True: out += s.recv(8192)[5:]
        except socket.timeout: pass
        return out.decode('latin-1').replace('\x00', '')
    except Exception as e: return 'rcon: ' + type(e).__name__
    finally: s.close()
def run(q):
    res = R + r'\res\\' + q['label']; os.makedirs(res, exist_ok=True)
    mode = q.get('mode', 'zombie')
    for f in ('lastpreset.txt', 'premode.txt', 'crashmap.txt'):
        if os.path.exists(G + '\\' + f): os.remove(G + '\\' + f)
    shutil.copy(R + '\\' + q.get('brain', 'mp-r2b8b.dll'), C + r'\dlls\mp.dll')
    for nav in q.get('navs', []):   # [map file in R, name in maps]
        shutil.copy(R + '\\' + nav[0], C + r'\maps\\' + nav[1])
    w = lambda p, t: open(p, 'w', newline='\n').write(t)
    w(G + r'\current.txt', mode + '\n'); w(G + r'\modestart.txt', mode + ' x ok 0\n'); w(A + r'\configs\gamemodes\mappresets.ini', '')
    extra = '\nzpc.amxx\n'
    w(A + r'\configs\plugins-gamemode.ini', '; zpclimb\n' + open(A + r'\configs\gamemodes\\' + mode + '.plugins.ini', encoding='latin-1').read() + extra)
    shutil.copy(R + '\\' + q.get('helper', 'zpc.amxx'), A + r'\plugins\zpc.amxx')
    pw = secrets.token_hex(8)
    w(G + r'\friends.cfg', '\n'.join(['hostname "zpclimb"', 'sv_lan 1', 'log on', 'mp_logdetail 3', 'bot_join_after_player 0', 'bot_quota %d' % q['quota'], 'mp_timelimit 0', 'mp_maxrounds 0', 'mp_winlimit 0', 'gm_rtv 0', 'gm_modevote 0', 'gm_modevote_every 0', 'gm_empty 0', 'gm_churn 0', 'rcon_password ' + pw, 'zpc_spots "%s"' % q.get('spots', ''), 'bot_ls_trace %d' % (1 if q.get('trace') else 0)] + q.get('cvars', [])) + '\n')
    w(C + r'\lsrcon.cfg', 'rcon_password "%s"\n' % pw)
    w(G + r'\panel_rcon.ini', pw + '\n')
    w(G + r'\global.cfg', 'bot_quota "%d"\n' % q['quota'])
    for d in (A + r'\logs', C + r'\logs'):
        os.makedirs(d, exist_ok=True)
        for f in glob.glob(d + r'\*.log'): os.remove(f)
    for nav in q.get('delnav', []):   # (a nav learned afresh: the old one out first)
        if os.path.exists(C + r'\maps\\' + nav): os.remove(C + r'\maps\\' + nav)
    if os.path.exists(D + r'\lstrace.csv'): os.remove(D + r'\lstrace.csv')
    if os.path.exists(D + r'\qconsole.log'): os.remove(D + r'\qconsole.log')
    if STOP.is_set(): return
    si = subprocess.STARTUPINFO(); si.dwFlags = 1; si.wShowWindow = 0
    p = subprocess.Popen([D + r'\hlds.exe', '-console', '-condebug', '-game', 'cstrike', '-insecure', '-nomaster', '-noipx', '-ip', '127.0.0.1', '-port', str(PORT), '+ip', '127.0.0.1', '+sv_lan', '1', '+maxplayers', '20', '+sys_ticrate', '100', '+rcon_password', pw, '+map', q['map']], cwd=D, startupinfo=si, creationflags=0x4000 | 0x10)
    sp = None
    try:
        t0 = time.time()
        while time.time() - t0 < 60 and 'zpclimb' not in rcon(pw, 'hostname') and not STOP.is_set(): STOP.wait(2)
        STOP.wait(10)
        for c in q.get('cmds', []):
            o = rcon(pw, c, 30 if ('climbs' in c or 'floodlink' in c or 'navadd' in c) else .8)
            if 'climbs' in c or 'floodlink' in c:
                STOP.wait(3); o += rcon(pw, 'echo')
            open(res + r'\cmds.txt', 'a').write('> ' + c + '\n' + o + '\n'); say(q['label'], c, '->', o.strip()[-200:]); STOP.wait(1)
        if q.get('standin'):
            sp = subprocess.Popen([sys.executable, R + r'\standin.py', str(PORT), 'Person', '--script', '1:jointeam 2;1.5:joinclass 5', '--secs', str(q['secs'] + 60)], cwd=R, stdout=open(res + r'\standin.out', 'w'), stderr=subprocess.STDOUT, startupinfo=si, creationflags=0x4000 | 0x08000000)
        g0 = time.time()
        pollAt = time.time()
        while not STOP.is_set() and p.poll() is None and time.time() - g0 < q['secs']:
            STOP.wait(10)
            if q.get('until'):   # (done early once the console says so: a learned nav's map knowledge written)
                try:
                    if q['until'] in open(D + r'\qconsole.log', encoding='latin-1').read(): say(q['label'], 'until seen'); STOP.wait(15); break
                except OSError: pass
            if q.get('poll') and time.time() - pollAt > 60:
                pollAt = time.time(); o = rcon(pw, q['poll'])
                open(res + r'\poll.txt', 'a').write(time.strftime('%H:%M:%S ') + o.replace('\n', ' | ')[:900] + '\n')
            if sp is not None and sp.poll() is not None and time.time() - g0 < q['secs'] - 30:
                say(q['label'], 'stand-in gone: rejoin')
                sp = subprocess.Popen([sys.executable, R + r'\standin.py', str(PORT), 'Person', '--script', '1:jointeam 2;1.5:joinclass 5', '--secs', str(q['secs'] + 60)], cwd=R, stdout=open(res + r'\standin.out', 'a'), stderr=subprocess.STDOUT, startupinfo=si, creationflags=0x4000 | 0x08000000)
        for c in q.get('endcmds', []):
            o = rcon(pw, c); STOP.wait(2); o += rcon(pw, 'echo')
            open(res + r'\cmds.txt', 'a').write('> ' + c + '\n' + o + '\n'); say(q['label'], c, '->', o.strip()[-200:])
        say(q['label'], 'ran %.0f s' % (time.time() - g0))
    finally:
        if sp is not None and sp.poll() is None: sp.terminate()
        say(q['label'], 'ended' if p.poll() is None else 'DEAD rc %s' % p.poll())
        if p.poll() is None: p.terminate(); p.wait(15)
        for d in (A + r'\logs', C + r'\logs'):
            for f in glob.glob(d + r'\*.log'): shutil.copy(f, res)
        for f in (D + r'\lstrace.csv', D + r'\qconsole.log'):
            if os.path.exists(f): shutil.copy(f, res)
        for nav in q.get('keepnav', []):
            if os.path.exists(C + r'\maps\\' + nav): shutil.copy(C + r'\maps\\' + nav, res)
        for nav in q.get('navs_restore', []):
            shutil.copy(R + '\\' + nav[0], C + r'\maps\\' + nav[1])
if __name__ == '__main__':
    threading.Thread(target=watch, daemon=True).start()
    for q in json.load(open(Q)):
        if STOP.is_set(): break
        try: run(q)
        except Exception as e: say('ERR', q['label'], type(e).__name__, e)
    STOP.set(); say('QUEUE DONE')
