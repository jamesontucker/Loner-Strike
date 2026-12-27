# bchk_win.py <label> <jmpdir> <map>...: the brain's own load-time check (ls34-jumps e587641f, Classic, bot_ls_jumps 1)
# of each map's .jmp on a hidden test server (S:\ls-agents\jumps201\b1, 127.0.0.1:27985, -nomaster, sv_lan 1): map after map by
# changelevel, 30 s each; '[jumps] <map>: N jump links fly here ... M don't' from the server logs -> F:\ls-dev\jumps201\bchk\<label>.tsv
import sys, os, subprocess, time, json, secrets, glob, shutil, re
sys.path.insert(0, r'S:\ls-agents\hns201')
from hrun import rcon
label, jdir, maps = sys.argv[1], sys.argv[2], sys.argv[3:]
D = r'S:\ls-agents\jumps201\b1'; C = D + r'\cstrike'; A = C + r'\addons\amxmodx'; G = A + r'\data\gamemodes'; port = 27985
OUT = r'F:\ls-dev\jumps201\bchk'; os.makedirs(OUT, exist_ok=True)
if not os.path.exists(D + r'\.complete'):
    subprocess.run(['robocopy', r'S:\ls-agents\hns201\tpl', D, '/E', '/MT:8', '/NFL', '/NDL', '/NP'], capture_output=True)
    open(D + r'\.complete', 'w').write('1')
shutil.copy(r'S:\ls-agents\ls34jumps\mp-ls34-jumps-e587641f.dll', C + r'\dlls\mp.dll')
w = lambda p, t: open(p, 'w', newline='\n').write(t)
ms = [m for m in maps if os.path.exists(C + r'\maps\%s.bsp' % m)]
for m in ms:
    shutil.copy(r'F:\ls-dev\jumps201\nav\%s.nav' % m, C + r'\maps\%s.nav' % m)
    j = os.path.join(jdir, m + '.jmp')
    if os.path.exists(j): shutil.copy(j, C + r'\maps\%s.jmp' % m)
    elif os.path.exists(C + r'\maps\%s.jmp' % m): os.remove(C + r'\maps\%s.jmp' % m)
pw = secrets.token_hex(8)
for f in ('lastpreset.txt', 'premode.txt', 'crashmap.txt'):
    if os.path.exists(G + '\\' + f): os.remove(G + '\\' + f)
w(G + r'\current.txt', 'classic\n'); w(G + r'\modestart.txt', 'classic x ok 0\n')
w(G + r'\friends.cfg', '\n'.join(['hostname "jumps201b"', 'sv_lan 1', 'log on', 'bot_join_after_player 0', 'bot_quota 1', 'mp_timelimit 0', 'gm_rtv 0',
  'gm_modevote 0', 'gm_empty 0', 'gm_churn 0', 'rcon_password ' + pw, 'bot_ls_jumps 1', 'bot_ls_jumps_log 1', 'sv_gravity 800']) + '\n')
w(G + r'\global.cfg', 'bot_quota "1"\n')
for f in ('panel_rcon.ini', 'panel_rcon.txt'):
    w(G + '\\' + f, pw + '\n')
for f in glob.glob(C + r'\logs\*.log'): os.remove(f)
si = subprocess.STARTUPINFO(); si.dwFlags = 1; si.wShowWindow = 0
p = subprocess.Popen([D + r'\hlds.exe', '-console', '-game', 'cstrike', '-insecure', '-nomaster', '-noipx', '-ip', '127.0.0.1', '-port', str(port), '+ip', '127.0.0.1',
                      '+sv_lan', '1', '+maxplayers', '8', '+sys_ticrate', '100', '+rcon_password', pw, '+map', ms[0]], cwd=D, startupinfo=si, creationflags=0x4000 | 0x10)
deadline = time.time() + 60 + 40 * len(ms)
try:
    time.sleep(35)
    for m in ms[1:]:
        if p.poll() is not None or time.time() > deadline: break
        rcon(port, pw, 'changelevel ' + m); time.sleep(35)
    rcon(port, pw, 'changelevel ' + ms[0]); time.sleep(8)
finally:
    try: rcon(port, pw, 'quit')
    except Exception: pass
    try: p.wait(15)
    except subprocess.TimeoutExpired: p.kill()
text = ''
for f in sorted(glob.glob(C + r'\logs\*.log')): text += open(f, errors='replace').read()
with open(os.path.join(OUT, label + '.tsv'), 'w') as o:
    for m in ms:
        a = re.findall(r'\[jumps\] %s: (\d+) jump links from maps/\S+ \((\d+) lines, (\d+) not for this nav' % re.escape(m), text)
        b = re.findall(r'\[jumps\] %s: (\d+) jump links fly here \((?:(\d+) save \d+\+ of walk, )?(\d+) forgiving, (\d+) over a deadly fall\), (\d+) don' % re.escape(m), text)
        nl = re.search(r'\[jumps\] %s: no jump links' % re.escape(m), text)
        o.write('%s\t%s\t%s\n' % (m, json.dumps(a[-1] if a else None), json.dumps(b[-1] if b else ('none' if nl else None))))
print(open(os.path.join(OUT, label + '.tsv')).read())
