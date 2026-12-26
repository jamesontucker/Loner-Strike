# selftest8.py: gm_botvoice_selftest (the 2.0.1 languages, countries -> voices, ages) on this job's own hidden test server:
# a copy of S:/ls-agents/voicelangs2/srv in S:/ls-agents/voices8/srv, -nomaster +sv_lan 1 on 127.0.0.1, a free port, below
# normal, no bots, this branch's gm_botvoice.amxx (amxc8.ps1). Prints what the selftest printed; the server is stopped after.
import os, sys, time, socket, subprocess, shutil, re
SRC = 'S:/ls-agents/voicelangs2/srv'; SRV = 'S:/ls-agents/voices8/srv'; AMXX = SRV + '/cstrike/addons/amxmodx'
PW = 'v8' + str(os.getpid())
def log(*a): print(time.strftime('%H:%M:%S'), *a, flush=True)
def ps(cmd):
    return subprocess.run(['powershell', '-NoProfile', '-Command', cmd], capture_output=True, text=True, creationflags=0x08000000).stdout
if 'steamapps' in ps("(Get-Process hl -ErrorAction SilentlyContinue | ForEach-Object { $_.Path }) -join ';'").lower():
    log('the game is running: not starting'); sys.exit(2)
used = set(int(p) for p in re.findall(r'UDP\s+\S+:(\d+)\s', subprocess.run(['netstat', '-an', '-p', 'UDP'], capture_output=True, text=True).stdout))
PORT = next(p for p in range(27990, 28100) if p not in used and p + 1 not in used)
if not os.path.exists(SRV + '/hlds.exe'):
    log('copying the server'); subprocess.run(['robocopy', SRC, SRV, '/E', '/NFL', '/NDL', '/NJH', '/NJS', '/NP', '/XF', '*.pid', 'qconsole.log', '/XD', 'logs'], capture_output=True)
shutil.copy('S:/ls-agents/voices8/amxx/gm_botvoice.amxx', AMXX + '/plugins/gm_botvoice.amxx')
CS = SRV + '/cstrike'
sc = [l for l in open(CS + '/server.cfg', encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('rcon_password')]
open(CS + '/server.cfg', 'w', encoding='utf-8').write('\n'.join(sc + [f'rcon_password "{PW}"']) + '\n')
open(CS + '/lsrcon.cfg', 'w', encoding='utf-8').write(f'rcon_password "{PW}"\n')
os.makedirs(AMXX + '/data/gamemodes', exist_ok=True)
open(AMXX + '/data/gamemodes/panel_rcon.ini', 'w', encoding='utf-8').write(PW + '\n')
fc = AMXX + '/data/gamemodes/friends.cfg'
if os.path.exists(fc):
    keep = [l for l in open(fc, encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('rcon_password')]
    open(fc, 'w', encoding='utf-8').write('\n'.join(keep + [f'rcon_password "{PW}"']) + '\n')
open(CS + '/v8test.cfg', 'w').write(f'rcon_password "{PW}"\nbot_quota 0\n')

def rcon(cmd):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(4)
    try:
        s.sendto(b'\xff\xff\xff\xffchallenge rcon\n', ('127.0.0.1', PORT)); d = s.recv(4096)
        ch = re.search(rb'challenge rcon (\d+)', d).group(1).decode()
        s.sendto(f'\xff\xff\xff\xffrcon {ch} "{PW}" {cmd}\n'.encode('latin-1'), ('127.0.0.1', PORT))
        out = b''
        try:
            while True:
                out += s.recv(65536)[5:]
        except socket.timeout:
            pass
        return out.decode('utf-8', 'replace')
    except Exception as e:
        return f'(rcon: {e})'
    finally:
        s.close()

log('port', PORT)
hl = subprocess.Popen([SRV + '/hlds.exe', '-console', '-game', 'cstrike', '-port', str(PORT), '-condebug', '-nomaster', '+sv_lan', '1', '+ip', '127.0.0.1',
                       '+maxplayers', '12', '+exec', 'v8test.cfg', '+map', 'de_dust2'], cwd=SRV, creationflags=0x4000 | 0x08000000)
try:
    end = time.time() + 120
    while time.time() < end and 'map' not in rcon('status'):
        time.sleep(3)
    time.sleep(5)
    out = rcon('gm_botvoice_selftest')
    if '[selftest]' not in out:
        time.sleep(5); out = open(SRV + '/qconsole.log', encoding='utf-8', errors='replace').read()
    lines = [l for l in out.splitlines() if '[selftest]' in l]
    print('\n'.join(lines))
    print('SELFTEST', sum('FAIL' in l and 'failed' not in l for l in lines), 'FAIL lines,', len(lines), 'lines')
finally:
    hl.kill(); hl.wait(); log('server stopped')
