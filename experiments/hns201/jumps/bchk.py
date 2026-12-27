#!/usr/bin/env python3
"""bchk.py <slot 1|2> <label> <jmpdir|-> <map>...: the brain's own check of each map's jump links (cs-j15.so, Classic,
bot_ls_jumps 1, log 1): one test server (own slot ~/jumps201/s<slot>, 127.0.0.1:2797<slot>, -nomaster +sv_lan 1), map after
map by changelevel; the pack's nav beside each; '[jumps] <map>: N jump links fly here ..., M don't' -> res/<label>.tsv.
Hard deadline: 150 s a map. Stops only its own server (its process group)."""
import os, sys, time, shutil, subprocess, signal, secrets, glob, re, socket
R = os.path.expanduser('~/jumps201'); TPL = os.path.expanduser('~/host201/game'); SHARED = os.path.expanduser('~/linuxai/game/cstrike/maps')
slot = int(sys.argv[1]); label = sys.argv[2]; jdir = sys.argv[3]; maps = sys.argv[4:]
D = '%s/s%d' % (R, slot); C = D + '/cstrike'; A = C + '/addons/amxmodx'; G = A + '/data/gamemodes'; M = C + '/maps'; port = 27970 + slot
os.makedirs(R + '/res', exist_ok=True)
log = open('%s/res/%s.log' % (R, label), 'a')
def say(*a):
    log.write(time.strftime('%H:%M:%S ') + ' '.join(str(x) for x in a) + '\n'); log.flush()
def w(p, t):
    if os.path.lexists(p): os.remove(p)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, 'w', newline='\n').write(t)
if not os.path.exists(D + '/.complete'):
    subprocess.run(['cp', '-a', TPL, D], check=True)
    if os.path.islink(M):
        os.remove(M); os.makedirs(M)
        for f in os.listdir(SHARED):
            if not f.endswith('.jmp'):
                os.symlink(os.path.join(SHARED, f), os.path.join(M, f))
    open(D + '/.complete', 'w').write('1')
if not os.path.lexists(D + '/cstrike_downloads'):
    os.symlink(R + '/dl', D + '/cstrike_downloads')
assert not os.path.islink(M)
for m in maps:
    for ext in ('.nav', '.jmp'):
        p = '%s/%s%s' % (M, m, ext)
        if os.path.lexists(p): os.remove(p)
    shutil.copy('%s/nav/%s.nav' % (R, m), '%s/%s.nav' % (M, m))
    if jdir != '-' and os.path.exists('%s/%s.jmp' % (jdir, m)):
        shutil.copy('%s/%s.jmp' % (jdir, m), '%s/%s.jmp' % (M, m))
shutil.copy(R + '/cs-j15.so', C + '/dlls/cs.so')
for f in ('lastpreset.txt', 'premode.txt', 'crashmap.txt'):
    if os.path.exists(G + '/' + f): os.remove(G + '/' + f)
w(G + '/current.txt', 'classic\n'); w(G + '/modestart.txt', 'classic x ok 0\n'); w(A + '/configs/gamemodes/mappresets.ini', '')
pw = secrets.token_hex(8)
w(G + '/friends.cfg', '\n'.join(['hostname "jumps201"', 'sv_lan 1', 'log on', 'bot_join_after_player 0', 'bot_quota 1', 'mp_timelimit 0',
    'mp_maxrounds 0', 'mp_winlimit 0', 'gm_rtv 0', 'gm_modevote 0', 'gm_modevote_every 0', 'gm_empty 0', 'gm_churn 0', 'rcon_password ' + pw,
    'bot_ls_jumps 1', 'bot_ls_jumps_log 1', 'sv_gravity 800']) + '\n')
w(G + '/global.cfg', 'bot_quota "1"\n')
for d in (A + '/logs', C + '/logs'):
    os.makedirs(d, exist_ok=True)
    for f in glob.glob(d + '/*.log'): os.remove(f)
def rcon(cmd):
    pw2 = pw
    for f in ('panel_rcon.ini', 'panel_rcon.txt'):
        if os.path.exists(G + '/' + f): pw2 = open(G + '/' + f).read().strip(); break
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(3); a = ('127.0.0.1', port)
    try:
        s.sendto(b'\xff\xff\xff\xffchallenge rcon\n', a); ch = s.recv(2048)[4:].decode('latin1').split()[2]
        s.sendto(b'\xff\xff\xff\xff' + ('rcon %s "%s" %s\n' % (ch, pw2, cmd)).encode('latin1'), a)
        s.settimeout(1.0); out = b''
        try:
            while True: out += s.recv(65535)[5:]
        except socket.timeout: pass
        return out.decode('latin1')
    except Exception as e:
        return 'ERR %s' % e
env = dict(os.environ, LD_LIBRARY_PATH='.')
con = open('%s/res/%s.console.txt' % (R, label), 'w')
deadline = len(maps) * 150 + 120
p = subprocess.Popen(['timeout', '-k', '10', str(deadline), './hlds_linux', '-game', 'cstrike', '-nomaster', '-insecure', '+ip', '127.0.0.1',
                      '-port', str(port), '+sv_lan', '1', '+maxplayers', '8', '+sys_ticrate', '100', '+rcon_password', pw, '+map', maps[0]],
                     cwd=D, env=env, stdin=subprocess.DEVNULL, stdout=con, stderr=subprocess.STDOUT, start_new_session=True)
say(label, 'pid', p.pid, 'port', port, len(maps), 'maps')
tsv = open('%s/res/%s.tsv' % (R, label), 'a')
def logtext():
    # (the console: the log file is written in blocks)
    con.flush()
    return open('%s/res/%s.console.txt' % (R, label), errors='replace').read()
try:
    for i, m in enumerate(maps):
        if p.poll() is not None:
            say('server DEAD rc', p.poll()); break
        if i:
            rcon('changelevel ' + m)
        t0 = time.time(); res = None
        while time.time() - t0 < 150 and p.poll() is None:
            time.sleep(2)
            t = logtext()
            mm = re.search(r'\[jumps\] %s: (\d+) jump links fly here \((?:(\d+) save \d+\+ of walk, )?(\d+) forgiving, (\d+) over a deadly fall\), (\d+) don.t' % re.escape(m), t)
            if mm:
                ld = re.search(r'\[jumps\] %s: (\d+) jump links from maps/\S+ \((\d+) lines, (\d+) not for this nav' % re.escape(m), t)
                res = (m, 'ok', ld.group(2) if ld else '', ld.group(3) if ld else '', mm.group(1), mm.group(5), mm.group(3), mm.group(4), mm.group(2) or '')
                break
            if re.search(r'\[jumps\] %s: no jump links' % re.escape(m), t) or re.search(r'\[jumps\] %s: 0 jump links from' % re.escape(m), t):
                res = (m, 'none', '0', '', '0', '0', '', '', ''); break
        if res is None:
            res = (m, 'timeout' if p.poll() is None else 'dead', '', '', '', '', '', '', '')
        tsv.write('\t'.join(res) + '\n'); tsv.flush(); say(*res)
finally:
    if p.poll() is None:
        os.killpg(p.pid, signal.SIGTERM)
        try: p.wait(15)
        except subprocess.TimeoutExpired: os.killpg(p.pid, signal.SIGKILL); p.wait(5)
    for f in glob.glob(C + '/logs/*.log'): shutil.copy(f, '%s/res/%s_%s' % (R, label, os.path.basename(f)))
    say('done')
