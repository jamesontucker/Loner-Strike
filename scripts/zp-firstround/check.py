#!/usr/bin/env python3
r"""zp-firstround/check.py: the zombie modes' first round when people join after it began (regression for the
"no zombie the whole first round" bug, gm_zpbots' gm_zpstart).

  python -I check.py <srv dir> <port> <out dir> <name> <mode:map,...> [secs per mode] [bots] [nobody]
  (nobody: bots only, no stand-in person; the first zombie is then timed from the bots being added)
  e.g. python -I check.py S:\ls-agents\me\srv 27531 S:\ls-agents\me\run after ze:ze_dustwood_lb,zombie:zm_tehina,zp5:zm_ice_attack3 120 10

Windows test PC only: a copy of a Loner-Strike server (the app's Servers\<name>, robocopied), started hidden at
127.0.0.1 with -nomaster +sv_lan 1 and below normal priority; standin.py (scripts/career-night-tests) copied into
<out dir>. Per mode: gm_mode <mode> <map> as the app does, wait until the round is live, THEN the stand-in person
joins and bots are added (the app's real path). Writes one JSON line per mode to <out dir>/<name>: when the first
zombie showed after the person joined (first_zombie_after_join, s), the [zpstart] restart lines, attacks by side,
kills, new AMXX error logs. Pass: first_zombie_after_join within ~the mode's delay + 15 s (ZP 4.3: zp_delay 10 + 2;
ZE: zp_gamemode_delay 20; ZP 5.0: 10) and new_errors empty.
"""
# round ends, the next round's first zombie (the round-start case), attacks by side, AMXX error logs.
import json, os, socket, subprocess, sys, time, re, random, string, glob
SRV, PORT, RUN = sys.argv[1], int(sys.argv[2]), sys.argv[3]; os.makedirs(RUN, exist_ok=True)
sys.argv = [sys.argv[0]] + sys.argv[4:]
OUT = os.path.join(RUN, sys.argv[1]); MODES = [m.split(':') for m in sys.argv[2].split(',')]
SECS = int(sys.argv[3]) if len(sys.argv) > 3 else 150
C = os.path.join(SRV, 'cstrike'); LOGS = os.path.join(C, 'addons', 'amxmodx', 'logs'); DATA = os.path.join(C, 'addons', 'amxmodx', 'data', 'gamemodes')
STANDIN = os.path.join(RUN, 'standin.py'); CMDS = os.path.join(RUN, 'zpj_standin.cmds')
NOBODY = len(sys.argv) > 5 and sys.argv[5] == 'nobody'
PW = ''.join(random.choice(string.ascii_letters) for _ in range(20))
NOWIN = 0x08000000; BELOW = 0x00004000
def say(*a):
    line = time.strftime('%H:%M:%S ') + ' '.join(str(x) for x in a)
    print(line, flush=True)
    with open(OUT + '.log', 'a', encoding='utf-8') as f: f.write(line + '\n')
def rcon(cmd, wait=1.0):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(3)
    try:
        s.sendto(b'\xff\xff\xff\xffchallenge rcon\n', ('127.0.0.1', PORT))
        d, _ = s.recvfrom(4096); ch = d[4:].decode('latin-1').split()[2]
        s.sendto(b'\xff\xff\xff\xffrcon %s "%s" %s\n' % (ch.encode(), PW.encode(), cmd.encode('latin-1')), ('127.0.0.1', PORT))
        out = b''; s.settimeout(wait); t = time.time()
        while time.time() - t < wait + 2:
            try: d, _ = s.recvfrom(65536); out += d[5:] if d[:4] == b'\xff\xff\xff\xff' else d
            except socket.timeout: break
        return out.decode('latin-1', 'replace')
    except Exception as e:
        return '(no answer: %r)' % e
    finally: s.close()
def qlen():
    try: return os.path.getsize(os.path.join(SRV, 'qconsole.log'))
    except OSError: return 0
def qread(n):
    with open(os.path.join(SRV, 'qconsole.log'), 'rb') as f: f.seek(n); return f.read().decode('latin-1', 'replace')
def errlogs():
    return {os.path.basename(f): os.path.getsize(f) for f in glob.glob(os.path.join(LOGS, 'error_*.log'))}
srv = None
def start():
    global srv
    os.makedirs(DATA, exist_ok=True)
    open(os.path.join(DATA, 'panel_rcon.ini'), 'w').write(PW + '\n')
    for x in ('friends.cfg', 'friends.ini', 'owner_claim.ini', 'owner_claimed.ini', 'owner_passwords.ini'):
        try: os.remove(os.path.join(DATA, x))
        except OSError: pass
    try: os.remove(os.path.join(C, 'lsrcon.cfg'))
    except OSError: pass
    with open(os.path.join(C, 'zpj.cfg'), 'w') as f: f.write('rcon_password "%s"\nlog on\nmp_logecho 1\nmp_logdetail 3\n' % PW)
    args = [os.path.join(SRV, 'hlds.exe'), '-console', '-game', 'cstrike', '-port', str(PORT), '-condebug', '-nomaster', '+sv_lan', '1', '+maxplayers', '20', '+ip', '127.0.0.1',
            '+sys_ticrate', '300', '+map', 'de_dust2', '+exec', 'zpj.cfg']
    log = open(os.path.join(RUN, 'zpj-hlds.out'), 'ab')
    srv = subprocess.Popen(args, cwd=SRV, stdin=subprocess.DEVNULL, stdout=log, stderr=log, creationflags=NOWIN | BELOW)
    say('hlds pid', srv.pid)
    open(os.path.join(RUN, 'zpj-pids.txt'), 'a').write('hlds %d\n' % srv.pid)
    for _ in range(60):
        time.sleep(2)
        if 'map' in rcon('status'): return True
        if srv.poll() is not None: return False
    return False
sp = None
def standin():
    global sp
    open(CMDS, 'w').close()
    o = open(os.path.join(RUN, 'zpj-standin.out'), 'ab')
    sp = subprocess.Popen([sys.executable, '-I', STANDIN, str(PORT), 'ZpjTester', '--cmds', CMDS, '--secs', '3000', '--script', '1.5:jointeam 2;2:joinclass 5'], stdin=subprocess.DEVNULL, stdout=o, stderr=o, creationflags=NOWIN | BELOW)
    open(os.path.join(RUN, 'zpj-pids.txt'), 'a').write('standin %d\n' % sp.pid)
def curmap():
    m = re.search(r'map\s*:\s*(\S+)', rcon('status')); return m.group(1) if m else None
def ts(line):
    m = re.match(r'L \d+/\d+/\d+ - (\d+):(\d+):(\d+):', line)
    return int(m.group(1)) * 3600 + int(m.group(2)) * 60 + int(m.group(3)) if m else None
if not start(): say('SERVER DID NOT START'); sys.exit(2)
time.sleep(5)
def run_modes():
  global sp
  for mode, mp in MODES:
      e0 = errlogs()
      rcon('gm_mode %s %s' % (mode, mp), 2)
      ok = False
      for _ in range(40):
          time.sleep(3)
          if srv.poll() is not None: break
          if curmap() == mp: ok = True; break
      q0 = qlen()
      # the round is live (freeze time over) before anybody joins: the app's real path
      time.sleep(18)
      for c in ['log on', 'mp_logecho 1', 'mp_logdetail 3', 'gm_zpbots_debug 1', 'gm_ze_debug 1', 'gm_zpstart_debug 1']: rcon(c, 0.3)
      tj = time.time()
      if sp and sp.poll() is None: sp.kill(); time.sleep(1)
      if not NOBODY:
          standin()
      time.sleep(6)
      rcon('bot_join_after_player 0', 0.3); rcon('bot_quota %d' % (int(sys.argv[4]) if len(sys.argv) > 4 else 10), 0.3)
      say(mode, mp, 'map_ok', ok, 'joined at', time.strftime('%H:%M:%S', time.localtime(tj)))
      end = time.time() + SECS
      st = []
      while time.time() < end and srv.poll() is None:
          time.sleep(15)
          s = rcon('ls_mode status', 1.0)
          st.append(time.strftime('%H:%M:%S ') + ' | '.join(l.strip() for l in s.split('\n') if re.search(r"role '(zombie|nemesis)'|zp|ze ", l))[:600])
      q = qread(q0)
      lines = q.split('\n')
      t_join = None
      if NOBODY:
          t_join = next((ts(l) for l in lines if '<BOT>' in l and 'entered the game' in l), None)
      for l in lines:
          if 'ZpjTester' in l and 'entered the game' in l: t_join = ts(l); break
      rs = [ts(l) for l in lines if '"Round_Start"' in l]
      re_ = [ts(l) for l in lines if '"Round_End"' in l]
      zom = [(ts(l), l[25:].strip()[:120]) for l in lines if re.search(r'ls_mode role \d+ (zombie|nemesis)|ze: infection started|\[zpstart\]', l) and ts(l) is not None]
      att = {}
      for l in lines:
          m = re.search(r'<(TERRORIST|CT)>" attacked "[^"]*<(TERRORIST|CT)>" with "(\w+)"', l)
          if m: k = '%s->%s %s' % (m.group(1), m.group(2), m.group(3) if m.group(3) == 'knife' else 'gun'); att[k] = att.get(k, 0) + 1
      r = dict(mode=mode, map=mp, join=t_join, round_starts=rs, round_ends=re_, zombie_lines=zom[:12],
               first_zombie_after_join=next((z[0] - t_join for z in zom if 'zpstart' not in z[1]), None) if t_join else None, attacks=att,
               kills=len(re.findall(r'" killed "', q)), restarts=len(re.findall(r'Restart_Round|Game_Commencing', q)),
               new_errors={k: v - e0.get(k, 0) for k, v in errlogs().items() if v != e0.get(k, 0)}, status=st[-3:],
               alive=srv.poll() is None)
      if r['new_errors']:
          txt = ''
          for k in r['new_errors']:
              with open(os.path.join(LOGS, k), 'rb') as f: f.seek(e0.get(k, 0)); txt += f.read().decode('latin-1', 'replace')
          r['error_lines'] = [l for l in txt.split('\n') if l.strip()][:20]
      open(os.path.join(RUN, '%s-%s-%s.q.txt' % (sys.argv[1], mode, mp)), 'w', encoding='utf-8').write(q)
      with open(OUT, 'a', encoding='utf-8') as f: f.write(json.dumps(r) + '\n')
      say(json.dumps(r))
      rcon('bot_quota 0', 0.3); rcon('kick ZpjTester', 0.3)
      if sp and sp.poll() is None: sp.kill()
      if srv.poll() is not None: say('SERVER DIED'); break
try:
    run_modes()
finally:
    rcon('quit', 0.5); time.sleep(5)
    if srv.poll() is None: srv.kill()
    if sp and sp.poll() is None: sp.kill()
say('ZPJEND')
