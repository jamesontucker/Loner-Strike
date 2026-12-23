# ingame4.py <name> <botlang> <pack zip> [secs]: ingame.py for pack 2f: the hidden test server (-nomaster +sv_lan 1 on
# 127.0.0.1, port 27963, below normal) with this branch's plugins (amxx\out) and bot chat, the pack 2f zip unpacked as
# the game's gm_botvoice folder, no live lines (Latvian, Polish, Turkish and Ukrainian are pack lines only), bots
# chatting in <botlang>. Over rcon: which voice each bot got (gm_botvoice_who: its native cast), what was said from the
# pack or typed and why (gm_botvoice_log, gm_botvoice_stats).
import os, sys, time, socket, subprocess, shutil, json, re
import zipfile
W = 'S:/ls-agents/voices4'; SRV = 'S:/ls-agents/voicelangs2/srv'; CS = SRV + '/cstrike'; AMXX = CS + '/addons/amxmodx'
PACK = AMXX + '/data/gm_botvoice'; PORT = 27963; PW = 'v4' + str(os.getpid())
name, botlang, zf = sys.argv[1], sys.argv[2], sys.argv[3]; secs = int(sys.argv[4]) if len(sys.argv) > 4 else 240; pin = ''
OUT = f'{W}/ingame-{name}'; os.makedirs(OUT, exist_ok=True)
def log(*a): print(time.strftime('%H:%M:%S'), *a, flush=True)
def user_game():
    r = subprocess.run(['powershell', '-NoProfile', '-Command', "(Get-Process hl -ErrorAction SilentlyContinue | ForEach-Object { $_.Path }) -join ';'"], capture_output=True, text=True, creationflags=0x08000000)
    return 'steamapps' in r.stdout.lower()
if user_game():
    log('the game is running: not starting'); sys.exit(2)

def rcon(cmd):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(3)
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

# this branch's plugins and bot chat files, the test pack
for f in os.listdir(W + '/amxx/out'):
    shutil.copy(f'{W}/amxx/out/{f}', f'{AMXX}/plugins/{f}')
# (no other hlds on this copy: another agent's test there would be in the way)
if 'voicelangs2\\srv' in subprocess.run(['powershell', '-NoProfile', '-Command', "(Get-Process hlds -ErrorAction SilentlyContinue | ForEach-Object { $_.Path }) -join ';'"], capture_output=True, text=True).stdout:
    log('this server copy is running already: not starting'); sys.exit(2)
shutil.copytree(W + '/src/plugins/configs/gamemodes', AMXX + '/configs/gamemodes', dirs_exist_ok=True)
pi = [l for l in open(AMXX + '/configs/plugins.ini', encoding='utf-8').read().splitlines() if not l.startswith('t_')]
open(AMXX + '/configs/plugins.ini', 'w', encoding='utf-8').write('\n'.join(pi) + '\n')
shutil.rmtree(PACK, ignore_errors=True); os.makedirs(PACK)
with zipfile.ZipFile(zf) as z:
    z.extractall(AMXX + '/data')
for f in ('assigned.ini', 'pinned.ini'):
    if os.path.exists(f'{PACK}/{f}') and name.startswith('fresh'): os.remove(f'{PACK}/{f}')
if pin.startswith('@'):
    shutil.copy(pin[1:], PACK + '/pinned.ini')   # (a pinned.ini as the app writes it)
elif pin:
    who, voice = pin.split('=', 1); open(PACK + '/pinned.ini', 'w', encoding='utf-8').write(f'{voice}\t{who}\n')
elif os.path.exists(PACK + '/pinned.ini'):
    os.remove(PACK + '/pinned.ini')
shutil.rmtree(AMXX + '/logs', ignore_errors=True)
if os.path.exists(SRV + '/qconsole.log'): os.remove(SRV + '/qconsole.log')
# (rcon's password where the server reads it on every map start: its own server.cfg in this copy)
sc = [l for l in open(CS + '/server.cfg', encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('rcon_password')]
open(CS + '/server.cfg', 'w', encoding='utf-8').write('\n'.join(sc + [f'rcon_password "{PW}"']) + '\n')
# (and this copy's lsrcon.cfg and the friends' cfg, which the copied server runs after it)
open(CS + '/lsrcon.cfg', 'w', encoding='utf-8').write(f'rcon_password "{PW}"\n')
open(AMXX + '/data/gamemodes/panel_rcon.ini', 'w', encoding='utf-8').write(PW + '\n')   # (gamemodes.sma's apply_panel_rcon)
fc = AMXX + '/data/gamemodes/friends.cfg'
if os.path.exists(fc):
    keep = [l for l in open(fc, encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('rcon_password')]
    open(fc, 'w', encoding='utf-8').write('\n'.join(keep + [f'rcon_password "{PW}"']) + '\n')
open(CS + '/vltest.cfg', 'w').write(f'rcon_password "{PW}"\nbot_quota 0\ngm_botlang "{botlang}"\ngm_botlang_mix 0\ngm_botvoice 1\ngm_botvoice_talk 100\n'
    f'gm_botvoice_live ""\ngm_botvoice_log 1\ngm_botvoice_debug 1\ngm_botchat 1\nsv_alltalk 1\nmp_freezetime 1\n')

hl = subprocess.Popen([SRV + '/hlds.exe', '-console', '-game', 'cstrike', '-port', str(PORT), '-condebug', '-nomaster', '+sv_lan', '1', '+ip', '127.0.0.1',
                       '+maxplayers', '12', '+exec', 'vltest.cfg', '+map', 'de_dust2'], cwd=SRV, creationflags=0x4000 | 0x08000000)
try:
    time.sleep(25)
    # (one command a request: the server runs only the first of a ";" list sent over rcon)
    for c in (f'gm_botlang "{botlang}"', 'gm_botvoice_live ""', 'gm_botvoice_debug 1', 'gm_botvoice_log 1'):
        rcon(c)
    # (the bots again, so they join with the language set now: voices are given at connect)
    log(rcon('bot_kick').strip()[:200]); time.sleep(3)
    log(rcon('bot_quota 9').strip()[:200])
    # (Talk vs type is a game setting: gm_set saves it, as the app's slider does; the rest are said again now and
    # then, in case the game's settings put them back at a round start)
    log(rcon('gm_set gm_botvoice_talk 100').strip()[:200])
    keep = ('gm_botvoice_debug 1', 'gm_botvoice_log 1')
    # (bot chat on demand, so every run has lines: one bot "says" something, the others answer in their language)
    rcon('gm_botchat_test 1')
    asks = ['hi all', 'nice shot', 'where is the bomb?', 'gg', 'wtf was that', 'anyone low?', 'rush b', 'follow me', 'cover me', 'drop me awp']
    k = 0
    end = time.time() + secs
    while time.time() < end:
        if k % 2 == 0:
            ids = re.findall(r'#\s*\d+\s+"[^"]*"\s+(\d+)\s+BOT', rcon('status'))
            if ids:
                rcon(f'gm_botchat_ask {ids[k % len(ids)]} "{asks[(k // 2) % len(asks)]}"')
        k += 1
        if hl.poll() is not None: log('server exited'); break
        if user_game(): log('the game started: stopping'); break
        for c in keep:
            rcon(c)
        time.sleep(10)
    state = ' '.join(rcon(c).strip().replace('\n', ' ') for c in ('gm_botvoice_talk', 'gm_botvoice_live', 'gm_botvoice_live_state', 'gm_botvoice_debug'))
    log('cvars:', state[:400])
    open(OUT + '/who.txt', 'w', encoding='utf-8').write(rcon('gm_botvoice_who') + '\n' + rcon('gm_botvoice_stats') + '\n' + rcon('gm_botchat_langs'))
finally:
    hl.kill(); hl.wait()
    time.sleep(2)
    for f in ('qconsole.log',):
        if os.path.exists(f'{SRV}/{f}'): shutil.copy(f'{SRV}/{f}', OUT)
    if os.path.isdir(AMXX + '/logs'): shutil.copytree(AMXX + '/logs', OUT + '/logs', dirs_exist_ok=True)
    for f in ('assigned.ini', 'pinned.ini'):
        if os.path.exists(f'{PACK}/{f}'): shutil.copy(f'{PACK}/{f}', OUT)
log('done', OUT)
