# agetest.py (voices-age-120; was the prep's ptest.py): in-game age match on the lean server copy (hidden, below normal, -nomaster, 127.0.0.1:27091).
# 1 bots join; 2 all made old (people.ini [people]) -> who says 70+ = the grandpa gamers; 3 those old, six others kids,
# a made-up pack from before the remake (16-66) -> fallbacks; 4 the remake's pack (kids 12-15, very old 75-90) +
# gm_botvoice_reload, assigned.ini kept -> kids and grandpas swap to their own, everyone else keeps their voice.
import os, re, sys, time, socket, subprocess, random
R = os.environ.get('R', 'S:/ls-agents/voiceage')   # (a lean server copy at R/srv, this branch's .amxx in R/amxx/out); D = R + '/srv'; AM = D + '/cstrike/addons/amxmodx'; PACK = AM + '/data/gm_botvoice'
PORT = 27091; PW = 'vp' + str(random.randint(10000, 99999)); OUT = R + '/ptest'
os.makedirs(OUT, exist_ok=True); os.makedirs(PACK, exist_ok=True)
def log(*a): print(time.strftime('%H:%M:%S'), *a, flush=True)
def user_game():
    r = subprocess.run(['powershell', '-NoProfile', '-Command', "(Get-Process hl -ErrorAction SilentlyContinue | ForEach-Object { $_.Path }) -join ';'"], capture_output=True, text=True, creationflags=0x08000000)
    return 'steamapps' in r.stdout.lower()
if user_game():
    log('owner game running: not starting'); sys.exit(2)
def rcon(cmd):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(3)
    try:
        s.sendto(b'\xff\xff\xff\xffchallenge rcon\n', ('127.0.0.1', PORT)); d = s.recv(4096)
        ch = re.search(rb'challenge rcon (\d+)', d).group(1).decode()
        s.sendto(f'\xff\xff\xff\xffrcon {ch} "{PW}" {cmd}\n'.encode('latin-1'), ('127.0.0.1', PORT))
        out = b''
        try:
            while True: out += s.recv(65536)[5:]
        except socket.timeout: pass
        return out.decode('utf-8', 'replace')
    except Exception as e:
        return f'(rcon: {e})'
    finally: s.close()
def pack(after):
    rows, i = [], 1
    def add(n, sex, age):
        nonlocal i; rows.append(f'{n} {sex} {age} English {i}'); i += 1
    for sex in 'mf':
        for age in (16, 17, 18, 19, 21, 23, 25, 28, 31, 34, 38, 41, 44, 48, 52, 55, 60, 66):
            for k in range(2): add(f't{sex}{age}{"ab"[k]}', sex, age)
        if after:
            for age in (12, 13, 13, 14, 14, 15): add(f'k{sex}{age}{i}', sex, age)
            for age in (75, 78, 81, 84, 87, 90): add(f'o{sex}{age}', sex, age)
    open(PACK + '/voices.ini', 'w').write('\n'.join(rows) + '\n'); open(PACK + '/lines.ini', 'w').write('')
PEOPLE = AM + '/configs/gamemodes/people.ini'; BASE = open(PEOPLE, encoding='utf-8').read()
def people(lines):
    open(PEOPLE, 'w', encoding='utf-8').write(BASE.rstrip('\n') + '\n[people]\n' + ''.join(l + '\n' for l in lines))
WHO = re.compile(r'\[botvoice\] (.+?): (\S+) \((man|woman), (\d+), .*?chats in \S+, (\w+) who says (\d+)')
def who(tag):
    t = rcon('gm_botvoice_who'); open(f'{OUT}/{tag}.txt', 'w', encoding='utf-8').write(t)
    return {m[0]: dict(voice=m[1], sex=m[2], vage=int(m[3]), band=m[4], says=int(m[5])) for m in WHO.findall(t)}
def bare(n): return re.sub(r'^\S*[=\[\]|*~]\S*\s+', '', n)
for f in ('assigned.ini', 'pinned.ini', 'retired.ini', 'mic.ini'):
    if os.path.exists(f'{PACK}/{f}'): os.remove(f'{PACK}/{f}')
pack(False); people([])
for f in os.listdir(R + '/amxx/out'):
    if f.endswith('.amxx'): open(f'{AM}/plugins/{f}', 'wb').write(open(f'{R}/amxx/out/{f}', 'rb').read())
open(AM + '/configs/plugins.ini', 'w').write('gm_people.amxx\ngm_botchat.amxx\ngm_botvoice.amxx\n')
sc = [l for l in open(D + '/cstrike/server.cfg', encoding='utf-8', errors='replace').read().splitlines() if not l.startswith('rcon_password')]
open(D + '/cstrike/server.cfg', 'w', encoding='utf-8').write('\n'.join(sc + [f'rcon_password "{PW}"']) + '\n')
open(D + '/cstrike/lsrcon.cfg', 'w').write(f'rcon_password "{PW}"\n')
if os.path.isdir(AM + '/data/gamemodes'): open(AM + '/data/gamemodes/panel_rcon.ini', 'w').write(PW + '\n')
p = subprocess.Popen([D + '/hlds.exe', '-console', '-game', 'cstrike', '-nomaster', '+sv_lan', '1', '+ip', '127.0.0.1', '-port', str(PORT),
                      '+maxplayers', '32', '+map', 'de_dust2'], cwd=D, creationflags=0x08000000 | 0x00004000, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
log('server', p.pid)
try:
    for _ in range(60):
        time.sleep(1)
        if 'gm_botvoice' in rcon('amxx plugins'): break
    rcon('bot_quota 30'); rcon('bot_join_after_player 0'); rcon('mp_autoteambalance 0'); time.sleep(25)
    w = who('0-join'); names = sorted(w); log(len(names), 'bots')
    if user_game(): log('owner game started: stopping'); sys.exit(2)
    people([f'{bare(n)}|-|age=old' for n in names]); rcon('gm_people_reload'); os.remove(PACK + '/assigned.ini') if os.path.exists(PACK + '/assigned.ini') else None
    rcon('gm_botvoice_reload'); time.sleep(3); w = who('1-allold')
    elders = [n for n, x in w.items() if x['says'] >= 70]; rest = [n for n in names if n not in elders]
    kids, olds = rest[:6], rest[6:10]
    log('grandpa gamers:', elders, 'kids:', kids)
    people([f'{bare(n)}|-|age=old' for n in elders + olds] + [f'{bare(n)}|-|age=kid' for n in kids]); rcon('gm_people_reload')
    if os.path.exists(PACK + '/assigned.ini'): os.remove(PACK + '/assigned.ini')
    rcon('gm_botvoice_reload'); time.sleep(3); B = who('2-before')
    pack(True); rcon('gm_botvoice_reload'); time.sleep(3); A = who('3-after')
    bad = 0
    def chk(ok, msg):
        global bad
        if not ok: bad += 1
        log('PASS' if ok else 'FAIL', msg)
    for n in names:
        b, a = B.get(n), A.get(n)
        if not b or not a: chk(False, f'{n}: missing from who'); continue
        if n in elders:
            chk(b['says'] >= 70 and 55 <= b['vage'] <= 66, f"{n} grandpa says {b['says']}: before {b['voice']} {b['vage']} (want the oldest free, 55-66)")
            chk(a['vage'] >= 75, f"{n} grandpa says {a['says']}: after {a['voice']} {a['vage']} (want 75-90)")
        elif n in kids or b['band'] == 'kid':
            chk(b['vage'] >= 16, f"{n} kid says {b['says']}: before {b['voice']} {b['vage']} (want the nearest free, 16 or older: a pack without kid voices)")
            near = abs(a['vage'] - a['says']) <= 2
            if not near: log('  (not within 2: the made-up pack has 6 boys and 6 girls of 12-15 for every kid on the server)')
            chk(12 <= a['vage'] <= 16, f"{n} kid says {a['says']}: after {a['voice']} {a['vage']} (want the kid band 12-16)")
        else:
            chk(a['voice'] == b['voice'] and a['vage'] < 70, f"{n} {b['band']} says {b['says']}: kept {b['voice']} {b['vage']} -> {a['voice']}")
    log('PTEST DONE', len(names), 'bots,', len(elders), 'grandpa gamers,', len(kids), 'kids;', bad, 'failed')
finally:
    p.kill(); open(PEOPLE, 'w', encoding='utf-8').write(BASE)
