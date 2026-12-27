#!/usr/bin/env python3
"""jcheck2.py <slot 1|2> <label> <jmpdir> <outdir> <map>...: every jump link of <jmpdir>/<map>.jmp jumped in the engine by a
bot, twice (gm_botnav's botnav_jumptest, best skill), up to 8 bots at once on links 500+ apart. Hide and Seek with the
map's doors and breakables kept (hns_removedoors 0, hns_removebreakables 0) - as every other mode has them. Links made
both times and never missed -> <outdir>/<map>.jmp (header lines kept, one '# checked in game' line added) and
<outdir>/<map>.json (per link ok/missed). One test server: ~/jumps201/s<slot>, 127.0.0.1:2797<slot>, -nomaster +sv_lan 1.
Deadlines: 40 s a map load, 3 s a try; the whole server under (links*1.2 + 120*maps) s. Stops only its own server."""
import os, sys, time, shutil, subprocess, signal, secrets, glob, re, socket, json, math
R = os.path.expanduser('~/jumps201'); TPL = os.path.expanduser('~/host201/game'); SHARED = os.path.expanduser('~/linuxai/game/cstrike/maps')
slot = int(sys.argv[1]); label = sys.argv[2]; jdir = sys.argv[3]; odir = sys.argv[4]; maps = sys.argv[5:]
D = '%s/s%d' % (R, slot); C = D + '/cstrike'; A = C + '/addons/amxmodx'; G = A + '/data/gamemodes'; M = C + '/maps'; port = 27970 + slot
TRY = 2.6; BOTS = 16; APART = 350.0
os.makedirs(R + '/res', exist_ok=True); os.makedirs(odir, exist_ok=True)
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
links = {}
for m in maps:
    for ext in ('.nav', '.jmp'):
        p = '%s/%s%s' % (M, m, ext)
        if os.path.lexists(p): os.remove(p)
    # (the map's download list isn't needed here, and a bad one stops the server: kz_airmountain's has a BOM)
    if os.path.islink('%s/%s.res' % (M, m)): os.remove('%s/%s.res' % (M, m))
    shutil.copy('%s/nav/%s.nav' % (R, m), '%s/%s.nav' % (M, m))
    shutil.copy('%s/%s.jmp' % (jdir, m), '%s/%s.jmp' % (M, m))
    links[m] = [l.rstrip('\n') for l in open('%s/%s.jmp' % (jdir, m)) if l.strip() and not l.startswith('#')]
shutil.copy(R + '/cs-j15.so', C + '/dlls/cs.so')
for k in ('gm_botnav.amxx', 'hidenseek.amxx'):
    shutil.copy('%s/v88/%s' % (R, k), A + '/plugins/' + k)
for f in ('lastpreset.txt', 'premode.txt', 'crashmap.txt'):
    if os.path.exists(G + '/' + f): os.remove(G + '/' + f)
w(G + '/current.txt', 'hns\n'); w(G + '/modestart.txt', 'hns x ok 0\n'); w(A + '/configs/gamemodes/mappresets.ini', '')
pw = secrets.token_hex(8)
w(G + '/friends.cfg', '\n'.join(['hostname "jumps201"', 'sv_lan 1', 'log on', 'bot_join_after_player 0', 'bot_quota %d' % BOTS, 'mp_timelimit 0',
    'mp_maxrounds 0', 'mp_winlimit 0', 'gm_rtv 0', 'gm_modevote 0', 'gm_modevote_every 0', 'gm_empty 0', 'gm_churn 0', 'rcon_password ' + pw,
    'hns_bot_hide 0', 'hns_bot_seek 0', 'hns_bot_jumps 0', 'botnav_debug 1', 'botnav_jump_find 0', 'mp_roundtime 9', 'hns_hidetime 0',
    'hns_removedoors 0', 'hns_removebreakables 0', 'bot_ls_jumps 0', 'mp_freezetime 0', 'bot_join_team T', 'mp_autoteambalance 0', 'mp_limitteams 0'] + (['bot_zombie 1'] if os.environ.get('JC_ZOMBIE') == '1' else [])) + '\n')
w(G + '/global.cfg', 'bot_quota "%d"\n' % BOTS)
# (gamemodes.amxx sets the rcon password from its panel file at map start: the same one, so no rcon is refused -
# refused ones get 127.0.0.1 banned from rcon for a while)
for f in ('panel_rcon.ini', 'panel_rcon.txt'):
    if os.path.exists(G + '/' + f): w(G + '/' + f, pw + '\n')
for d in (A + '/logs', C + '/logs'):
    os.makedirs(d, exist_ok=True)
    for f in glob.glob(d + '/*.log'): os.remove(f)
def rcon(cmd):
    """one command, or a list sent one packet each (the engine runs an rcon line whole: no ';' splitting)"""
    pw2 = pw
    for f in ('panel_rcon.ini', 'panel_rcon.txt'):
        if os.path.exists(G + '/' + f): pw2 = open(G + '/' + f).read().strip(); break
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(3); a = ('127.0.0.1', port)
    try:
        s.sendto(b'\xff\xff\xff\xffchallenge rcon\n', a); ch = s.recv(2048)[4:].decode('latin1').split()[2]
        for c in (cmd if isinstance(cmd, list) else [cmd]):
            s.sendto(b'\xff\xff\xff\xff' + ('rcon %s "%s" %s\n' % (ch, pw2, c)).encode('latin1'), a)
            time.sleep(0.01)
        s.settimeout(0.3); out = b''
        try:
            while True: out += s.recv(65535)[5:]
        except socket.timeout: pass
        return out.decode('latin1')
    except Exception as e:
        return 'ERR %s' % e
    finally:
        s.close()
env = dict(os.environ, LD_LIBRARY_PATH='.')
cpath = '%s/res/%s.console.txt' % (R, label)
con = open(cpath, 'w')
deadline = int(sum(len(v) for v in links.values()) * TRY + 150 * len(maps) + 120)
p = subprocess.Popen(['timeout', '-k', '10', str(deadline), './hlds_linux', '-game', 'cstrike', '-nomaster', '-insecure', '+ip', '127.0.0.1',
                      '-port', str(port), '+sv_lan', '1', '+maxplayers', '18', '+sys_ticrate', '100', '+rcon_password', pw, '+map', maps[0]],
                     cwd=D, env=env, stdin=subprocess.DEVNULL, stdout=con, stderr=subprocess.STDOUT, start_new_session=True)
say(label, 'pid', p.pid, 'port', port, len(maps), 'maps, deadline', deadline)
def text(since):
    con.flush()
    with open(cpath, errors='replace') as f:
        f.seek(since); return f.read()
def batches(ls, idx):
    left = list(idx); out = []
    while left:
        b = []; rest = []
        for j in left:
            x = ls[j].split(); o = (float(x[3]), float(x[4])); l = (float(x[12]), float(x[13]))
            if len(b) < BOTS and all(min(math.dist(o, q) for q in (oo, ll)) >= APART and min(math.dist(l, q) for q in (oo, ll)) >= APART for oo, ll in (y[1:] for y in b)):
                b.append((j, o, l))
            else:
                rest.append(j)
        out.append([y[0] for y in b]); left = rest
    return out
try:
    for i, m in enumerate(maps):
        if p.poll() is not None:
            say('server DEAD rc', p.poll()); break
        mark = os.path.getsize(cpath)
        if i:
            rcon('changelevel ' + m)
        t0 = time.time(); n = None
        while time.time() - t0 < 40 and p.poll() is None:
            time.sleep(1)
            mm = re.search(r'Bot navigation: (\d+) jump links from', text(mark))
            if mm: n = int(mm.group(1)); break
        if n is None:
            say(m, 'no links loaded (timeout or dead)'); continue
        time.sleep(6)   # (bots in)
        rcon('sv_restart 1'); time.sleep(3)
        ls = links[m]
        if n != len(ls):
            say(m, 'plugin read %d of %d lines - skipped' % (n, len(ls))); continue
        ok = [0] * n; bad = [0] * n; tries = [0] * n
        mark2 = os.path.getsize(cpath)
        for rnd in range(4):
            need = [j for j in range(n) if ok[j] + bad[j] < 2 and bad[j] == 0 and tries[j] < 4]
            if not need: break
            for b in batches(ls, need):
                for rep in range(2 if rnd == 0 else 1):
                    seen = os.path.getsize(cpath)
                    rcon(['botnav_jumptest %d %d' % (k + 1, j) for k, j in enumerate(b)])
                    for j in b: tries[j] += 1
                    # (until every bot of the batch has landed or missed, at most TRY)
                    t0b = time.time()
                    while time.time() - t0b < TRY:
                        time.sleep(0.2)
                        t = text(seen)
                        done = {int(x) for x in re.findall(r'Bot navigation: \d+ JUMP (?:ok|missed) (\d+) ', t)}
                        if all(j in done for j in b):
                            time.sleep(0.3); break
                    t = text(seen)
                    for mm in re.finditer(r'Bot navigation: (\d+) JUMP (ok|missed) (\d+) ', t):
                        j = int(mm.group(3))
                        if 0 <= j < n:
                            (ok if mm.group(2) == 'ok' else bad)[j] += 1
                    # (a bot that died - a missed jump over a drop - stays dead till the round ends: start the round
                    # again so every bot is up for the next batch)
                    if re.search(r'committed suicide|killed|botnav_jumptest: no bot', t):
                        rcon('sv_restart 1'); time.sleep(3.5)
        if p.poll() is not None:
            say(m, 'server died during the check - nothing written'); break
        if n and not any(ok) and not any(bad):
            say(m, 'no jump was made at all (rcon refused?) - nothing written'); continue
        keep = [j for j in range(n) if ok[j] >= 2 and bad[j] == 0]
        head = [l for l in open('%s/%s.jmp' % (jdir, m)) if l.startswith('#')]
        with open('%s/%s.jmp' % (odir, m), 'w', newline='\n') as f:
            f.writelines(head)
            f.write('# checked in game: %d of %d jumped twice by a bot (gm_botnav botnav_jumptest, doors and breakables in)\n' % (len(keep), n))
            for j in keep: f.write(ls[j] + '\n')
        json.dump({'map': m, 'links': n, 'kept': len(keep), 'ok': ok, 'missed': bad, 'tries': tries}, open('%s/%s.json' % (odir, m), 'w'))
        say(m, 'links', n, 'kept', len(keep), 'missed', sum(1 for j in range(n) if bad[j]), 'untried', sum(1 for j in range(n) if ok[j] + bad[j] == 0), '%.0f s' % (time.time() - t0))
finally:
    if p.poll() is None:
        os.killpg(p.pid, signal.SIGTERM)
        try: p.wait(15)
        except subprocess.TimeoutExpired: os.killpg(p.pid, signal.SIGKILL); p.wait(5)
    say('done')
