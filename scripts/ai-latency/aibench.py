#!/usr/bin/env python3
"""aibench.py: the whole AI chain at once, timed hop by hop (test only, scripts/ai-latency).

A hidden LAN test server (a copy of the installed app's server: its plugins, brain and engine), the
helpers started with the arguments the app gives them (ls-voice on the server's voice feed, ls-intent,
llama-server, ls-tts), and a stand-in player (voiceclient.py) who talks to the bots with recorded
lines through the game's own voice path. Everything is timed with this computer's clock:

  talk_end        the stand-in's last voice packet (voiceclient log)
  heard           ls-voice printed the line (its output, stamped as it comes)
  ask             the bots got it (aitime.amxx on the console, qconsole.log read every 5 ms)
  intent req/resp the order model's request and answer (a pass-through proxy in front of it)
  bc lines        gm_botchat's own trace (gm_botchat_test 2): order model, orders took
  act             a bot's first move after it (aitime.amxx)
  chat req/resp   AI Conversation's request and answer (proxy in front of llama-server)
  tts req/resp    the live voice line's request and answer (proxy in front of ls-tts)
  botvoice        the bot's voice reaching the stand-in

  aibench.py <config.json>      (analyze.py reads the run folder)

Never point it at a real server or the player's own game: the server is a copy, -nomaster, sv_lan 1,
127.0.0.1 only.
"""
import ctypes
import json
import os
import random
import socket
import subprocess
import sys
import threading
import time

NOWIN = 0x08000000  # CREATE_NO_WINDOW
HERE = os.path.dirname(os.path.abspath(__file__))


def ms():
    return int(time.time() * 1000)


class Log:
    def __init__(self, path):
        self.f = open(path, 'a', encoding='utf-8')
        self.lock = threading.Lock()

    def w(self, *fields):
        with self.lock:
            self.f.write('\t'.join(str(x) for x in (ms(),) + fields) + '\n')
            self.f.flush()


def stamp_pipe(pipe, log, who):
    for raw in iter(pipe.readline, b''):
        log.w(who, raw.decode('utf-8', 'replace').rstrip())


def start(cmd, log, who, cwd=None, stdin=False):
    p = subprocess.Popen(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         stdin=subprocess.PIPE if stdin else subprocess.DEVNULL, creationflags=NOWIN)
    threading.Thread(target=stamp_pipe, args=(p.stdout, log, who), daemon=True).start()
    log.w(who, '@started pid %d' % p.pid)
    return p


# ---- a pass-through proxy that times each connection ----------------------------------------------

def tts_voices(t, srv):
    """The TTS helper's voices folder. A config's "voices" may name the pack as pack-{pack}: the bot-voice pack the game
    has (its gm_botvoice\\pack.txt, what the app installed), so a gate keeps working when an install moves the pack on
    (r68: the configs named pack-2d, the r67 install had put pack-2e in its place and no live line could come). If that
    folder isn't there, the newest whole pack-* beside it."""
    v = t['voices']
    if '{pack}' not in v:
        return v
    ver = ''
    try:
        with open(os.path.join(srv, 'cstrike', 'addons', 'amxmodx', 'data', 'gm_botvoice', 'pack.txt'), encoding='utf-8') as f:
            ver = f.read().strip()
    except OSError:
        pass
    got = v.replace('{pack}', ver) if ver else ''
    if got and os.path.isdir(got):
        return got
    head, _, tail = v.partition('pack-{pack}')
    root = head.rstrip('\\/')
    packs = sorted((d for d in os.listdir(root) if d.startswith('pack-') and '.' not in d and os.path.isdir(os.path.join(root, d + tail))),
                   key=lambda d: os.path.getmtime(os.path.join(root, d))) if os.path.isdir(root) else []
    if not packs:
        raise SystemExit('tts voices: no pack for %s (the game says %r)' % (v, ver))
    return os.path.join(root, packs[-1]) + tail


def proxy(listen_port, target_port, log, who):
    srv = socket.socket()
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(('127.0.0.1', listen_port))
    srv.listen(32)
    n = [0]

    def pump(a, b, conn, way, store):
        first = True
        try:
            while True:
                d = a.recv(65536)
                if not d:
                    break
                if first:
                    log.w(who, conn, way + '_first', len(d))
                    first = False
                if sum(len(x) for x in store) < 20000:
                    store.append(d)
                b.sendall(d)
        except OSError:
            pass
        log.w(who, conn, way + '_end', sum(len(x) for x in store))
        try:
            b.shutdown(socket.SHUT_WR)
        except OSError:
            pass

    def one(c):
        n[0] += 1
        conn = n[0]
        log.w(who, conn, 'open')
        try:
            t = socket.create_connection(('127.0.0.1', target_port), timeout=5)
            t.settimeout(None)
        except OSError as e:
            log.w(who, conn, 'fail', e)
            c.close()
            return
        req, resp = [], []
        th = threading.Thread(target=pump, args=(c, t, conn, 'req', req), daemon=True)
        th.start()
        pump(t, c, conn, 'resp', resp)
        th.join(2)
        body = lambda x: b''.join(x)[:16000].decode('utf-8', 'replace').replace('\\', '\\\\').replace('\t', '\\t').replace('\r', '').replace('\n', '\\n')
        log.w(who, conn, 'close', body(req), body(resp))
        c.close()
        t.close()

    def loop():
        while True:
            c, _ = srv.accept()
            threading.Thread(target=one, args=(c,), daemon=True).start()
    threading.Thread(target=loop, daemon=True).start()


def running_port(image):
    """The --port of a helper the installed app is running (its own ls-tts-vk, ls-intent-vk), or None"""
    ps = "Get-CimInstance Win32_Process -Filter \"Name='%s'\" | ForEach-Object { $_.CommandLine }" % image
    r = subprocess.run(['powershell', '-NoProfile', '-Command', ps], capture_output=True, text=True, creationflags=NOWIN)
    for line in r.stdout.splitlines():
        if 'aispeed' in line:
            continue
        f = line.split()
        if '--port' in f:
            return int(f[f.index('--port') + 1])
    return None


# ---- rcon ------------------------------------------------------------------------------------------

class Rcon:
    def __init__(self, port, pw):
        self.addr, self.pw = ('127.0.0.1', port), pw

    def __call__(self, cmd, wait=2.0):
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        s.settimeout(wait)
        try:
            s.sendto(b'\xff\xff\xff\xffchallenge rcon\n', self.addr)
            r = s.recv(4096)
            ch = r[4:].split()[2].decode()
            s.sendto(b'\xff\xff\xff\xffrcon %s "%s" %s\n' % (ch.encode(), self.pw.encode(), cmd.encode()), self.addr)
            out = b''
            end = time.time() + wait
            while time.time() < end:
                try:
                    d = s.recv(8192)
                except socket.timeout:
                    break
                out += d[5:] if d.startswith(b'\xff\xff\xff\xff') else d
                s.settimeout(0.2)
            return out.decode('latin-1', 'replace')
        except (OSError, IndexError):
            return None
        finally:
            s.close()


# ---- watching the console and the machine -----------------------------------------------------------

def tail(path, log, who, stop):
    while not os.path.exists(path) and not stop.is_set():
        time.sleep(0.05)
    with open(path, 'rb') as f:
        f.seek(0, 2)
        buf = b''
        while not stop.is_set():
            d = f.read()
            if not d:
                time.sleep(0.005)
                continue
            buf += d
            while b'\n' in buf:
                line, buf = buf.split(b'\n', 1)
                line = line.decode('utf-8', 'replace').rstrip('\r')
                if line.startswith(('[at]', '[bc]', '[botvoice]', 'L ')) or 'gm_ai' in line or 'botvoice' in line:
                    log.w(who, line)


def tail_dir(d, log, who, stop):
    """Every .log in a folder as it grows (AMX Mod X's logs: log_amx and log_to_file open, write and
    close each line, so a line is there when it's said), from where each file was when this started"""
    pos = {}
    for f in os.listdir(d) if os.path.isdir(d) else []:
        if f.endswith('.log'):
            pos[f] = os.path.getsize(os.path.join(d, f))
    bufs = {}
    while not stop.is_set():
        got = False
        try:
            names = [f for f in os.listdir(d) if f.endswith('.log')]
        except OSError:
            names = []
        for f in names:
            p = os.path.join(d, f)
            try:
                size = os.path.getsize(p)
            except OSError:
                continue
            if size <= pos.get(f, 0):
                continue
            with open(p, 'rb') as h:
                h.seek(pos.get(f, 0))
                data = h.read(size - pos.get(f, 0))
            pos[f] = size
            got = True
            buf = bufs.get(f, b'') + data
            while b'\n' in buf:
                line, buf = buf.split(b'\n', 1)
                line = line.decode('utf-8', 'replace').rstrip('\r')
                if '[botvoice]' in line or ': CHAT ' in line or ' ASK ' in line:
                    log.w(who, line)
            bufs[f] = buf
        if not got:
            time.sleep(0.005)


class FT(ctypes.Structure):
    _fields_ = [('lo', ctypes.c_uint32), ('hi', ctypes.c_uint32)]


def ft(x):
    return ((x.hi << 32) | x.lo) / 1e7


def system_times():
    i, k, u = FT(), FT(), FT()
    ctypes.windll.kernel32.GetSystemTimes(ctypes.byref(i), ctypes.byref(k), ctypes.byref(u))
    return ft(i), ft(k), ft(u)


def proc_cpu(p):
    c, e, k, u = FT(), FT(), FT(), FT()
    h = int(p._handle)
    if ctypes.windll.kernel32.GetProcessTimes(h, ctypes.byref(c), ctypes.byref(e), ctypes.byref(k), ctypes.byref(u)):
        return ft(k) + ft(u)
    return 0.0


def cpu_watch(log, stop):
    a = system_times()
    while not stop.wait(0.5):
        b = system_times()
        idle, kern, user = (b[0] - a[0], b[1] - a[1], b[2] - a[2])
        busy = kern + user - idle
        log.w('cpu', '%.1f' % (100.0 * busy / max(kern + user, 1e-9)))
        a = b


# ---- the run ---------------------------------------------------------------------------------------

def main():
    cfg = json.load(open(sys.argv[1]))
    out = cfg['out']
    os.makedirs(out, exist_ok=True)
    log = Log(os.path.join(out, 'events.tsv'))
    stop = threading.Event()
    procs = {}
    srv = cfg['srv']
    pw = '%016x' % random.getrandbits(64)
    os.makedirs(out, exist_ok=True)
    port, feed = cfg['port'], cfg['feed']
    cstrike = os.path.join(srv, 'cstrike')
    data = os.path.join(cstrike, 'addons', 'amxmodx', 'data', 'gamemodes')
    # (the server's rcon password, which the plugins set from this file at each map; ls-voice only looks at
    # where it is: the copy's own, never the installed server's)
    with open(os.path.join(data, 'panel_rcon.ini'), 'w') as f:
        f.write(pw + '\n')
    # the plugin builds this run uses (copied over the server copy's own)
    if cfg.get('plugins'):
        import shutil
        for f in os.listdir(cfg['plugins']):
            if f.endswith('.amxx'):
                shutil.copy2(os.path.join(cfg['plugins'], f), os.path.join(cstrike, 'addons', 'amxmodx', 'plugins', f))
                log.w('plugin', f)
    qcon = os.path.join(srv, 'qconsole.log')
    if os.path.exists(qcon):
        os.remove(qcon)
    log.w('cfg', json.dumps({k: v for k, v in cfg.items() if k not in ('plan',)}))
    threading.Thread(target=cpu_watch, args=(log, stop), daemon=True).start()
    abort = threading.Event()
    threading.Thread(target=game_watch, args=(log, stop, abort), daemon=True).start()
    smi = subprocess.Popen(['nvidia-smi', '--query-gpu=timestamp,utilization.gpu,memory.used', '--format=csv,noheader,nounits', '-lms', '250'],
                           stdout=open(os.path.join(out, 'gpu.csv'), 'w'), creationflags=NOWIN)
    try:
        hl = [os.path.join(srv, 'hlds.exe'), '-console', '-game', 'cstrike', '-port', str(port), '-condebug', '-nomaster',
              '+sv_lan', '1', '+maxplayers', '20', '+map', cfg.get('map', 'de_dust2'), '+ip', '127.0.0.1', '+sys_ticrate', '300',
              '+sv_maxupdaterate', '101', '+sv_minupdaterate', '30', '+sv_maxrate', '100000', '+sv_minrate', '25000', '+rcon_password', pw]
        procs['hlds'] = subprocess.Popen(hl, cwd=srv, creationflags=NOWIN, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        log.w('hlds', '@started pid %d' % procs['hlds'].pid)
        threading.Thread(target=tail, args=(qcon, log, 'con', stop), daemon=True).start()
        threading.Thread(target=tail_dir, args=(os.path.join(cstrike, 'addons', 'amxmodx', 'logs'), log, 'amx', stop), daemon=True).start()
        rcon = Rcon(port, pw)
        for _ in range(120):
            if rcon('version'):
                break
            time.sleep(1)
        else:
            raise SystemExit('the server never answered')
        log.w('hlds', '@answering')
        # the helpers, as the app starts them, each behind its timing proxy
        cv = []
        # (a helper with no "exe" is one already running: the installed app's own, used as it is; "running"
        # names its program, whose port is read from its command line)
        for key in ('intent', 'tts'):
            if cfg.get(key) and cfg[key].get('running'):
                cfg[key]['port'] = running_port(cfg[key]['running'])
                log.w(key, '@running %s port %s' % (cfg[key]['running'], cfg[key]['port']))
                if not cfg[key]['port']:
                    raise SystemExit('%s is not running' % cfg[key]['running'])
        if cfg.get('intent'):
            i = cfg['intent']
            if i.get('exe'):
                procs['intent'] = start([i['exe'], '--model', i['model'], '--port', str(i['port']), '--threads', str(i.get('threads', 2)),
                                         '--gate', str(i['gate']), '--gpu', str(i.get('gpu', 99)), '--parent-stdin'], log, 'intent', stdin=True)
            proxy(27790, i['port'], log, 'pintent')
            cv += ['gm_orders_veto %s' % i.get('veto', '0.95'), 'gm_orders_wait %s' % i.get('wait', '1.5'), 'gm_orders_model "127.0.0.1:27790"']
        if cfg.get('chat'):
            c = cfg['chat']
            cmd = [c['exe'], '-m', c['model'], '--host', '127.0.0.1', '--port', str(c['port']), '-c', str(c['slots'] * 512), '-np', str(c['slots']),
                   '--cache-ram', '0', '-ctxcp', '2', '-t', str(c['t']), '-tb', str(c['tb']), '--no-webui', '--reasoning', 'off', '--offline', '--no-slots']
            if c.get('ngl') is not None:
                cmd += ['-ngl', str(c['ngl'])]
            cmd += c.get('extra', [])
            procs['chat'] = start(cmd, log, 'chat', cwd=os.path.dirname(c['exe']))
            proxy(27791, c['port'], log, 'pchat')
            cv += ['gm_ai_model_fmt %d' % c['fmt'], 'gm_ai_model_order_p %s' % c.get('order_p', '0.8'), 'gm_ai_model_langs "%s"' % c['langs'],
                   'gm_ai_model_slots %d' % c['slots'], 'gm_ai_model_warm_gap 0.25', 'gm_ai_model "127.0.0.1:27791"', 'gm_ai_model_log 1']
        if cfg.get('tts'):
            t = cfg['tts']
            if t.get('exe'):
                procs['tts'] = start([t['exe'], '--talker', t['talker'], '--codec', t['codec'], '--voices', tts_voices(t, cfg['srv']), '--port', str(t['port']),
                                      '--device', t.get('device', 'auto'), '--takes', str(t.get('takes', 2)), '--wait', str(t.get('wait_ms', 4000)), '--parent-stdin'],
                                     log, 'tts', stdin=True)
            proxy(27792, t['port'], log, 'ptts')
            cv += ['gm_botvoice 1', 'gm_botvoice_live_wait %s' % t.get('game_wait', '2.5'), 'gm_botvoice_live "127.0.0.1:27792"']
        # wait for them to listen (models loaded)
        for name, key in (('intent', 'intent'), ('chat', 'chat'), ('tts', 'tts')):
            if cfg.get(key):
                pt = cfg[key]['port']
                for _ in range(240):
                    try:
                        socket.create_connection(('127.0.0.1', pt), timeout=1).close()
                        break
                    except OSError:
                        time.sleep(0.5)
                log.w(name, '@listening')
        if cfg.get('chat'):
            # (the app's own warm-up: one tiny completion)
            try:
                s = socket.create_connection(('127.0.0.1', cfg['chat']['port']), timeout=30)
                body = json.dumps({"prompt": "<|im_start|>user\nhi<|im_end|>\n", "n_predict": 1, "cache_prompt": False})
                s.sendall(('POST /completion HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: %d\r\nConnection: close\r\n\r\n%s' % (len(body), body)).encode())
                while s.recv(65536):
                    pass
                s.close()
            except OSError:
                pass
        for c in cfg.get('cvars_before', []) + cv + cfg.get('cvars', []):
            rcon(c)
            log.w('rcon', c)
        if cfg.get('voice'):
            v = cfg['voice']
            procs['voice'] = start([v['exe'], '--feed', str(feed), '--rcon-port', str(port), '--rcon-password-file', os.path.join(data, 'panel_rcon.ini'),
                                    '--model', v['model'], '--threads', str(v.get('threads', 8)), '--language', v.get('lang', 'en')], log, 'voice', cwd=srv)
        # the stand-in
        cmds = os.path.join(out, 'client.cmds')
        open(cmds, 'w').close()
        procs['client'] = subprocess.Popen([sys.executable, os.path.join(HERE, 'voiceclient.py'), str(port), cfg.get('name', 'Jamie'), '--cmds', cmds,
                                            '--log', os.path.join(out, 'client.tsv'), '--script', '5.0:jointeam 2;6.0:joinclass 2;12.0:jointeam 2;13.0:joinclass 2'],
                                           creationflags=NOWIN, stdout=open(os.path.join(out, 'client.out'), 'w'), stderr=subprocess.STDOUT,
                                           env=dict(os.environ, AIBENCH_DUMP=os.path.join(out, 'client.bin')) if cfg.get('dump') else None)

        def say(line):
            with open(cmds, 'a', encoding='utf-8') as f:    # (typed lines in any language: voiceclient reads UTF-8)
                f.write(line + '\n')
        # ready: the voice model loaded, the stand-in in, the bots in
        time.sleep(cfg.get('settle', 45))
        for c in cfg.get('cvars_after', []):
            rcon(c)
            log.w('rcon', c)
        # (the bots join and the round starts again)
        time.sleep(cfg.get('after_wait', 25))
        stats = threading.Thread(target=stats_watch, args=(rcon, log, stop), daemon=True)
        stats.start()
        cpu0 = {k: proc_cpu(p) for k, p in procs.items()}
        t0 = time.time()
        log.w('run', '@start')
        for step in cfg['plan']:
            if abort.is_set():
                break
            kind, clip, gap = step[0], step[1], step[2]
            if kind == 'cmd':
                say(clip)
                log.w('run', 'cmd', clip)
            elif kind == 'rcon':
                log.w('run', 'rcon', clip, (rcon(clip) or '').strip()[:200])
            else:
                say('play %s %s' % (os.path.join(cfg['clips'], clip + '.pkt'), kind + ':' + clip))
                log.w('run', 'play', kind, clip)
            abort.wait(gap)
        dt = time.time() - t0
        cpu1 = {k: proc_cpu(p) for k, p in procs.items()}
        log.w('run', '@end', '%.1f' % dt, json.dumps({k: round((cpu1[k] - cpu0[k]) / dt * 100, 1) for k in procs}))
        say('quit')
        time.sleep(2)
    finally:
        stop.set()
        for k, p in procs.items():
            try:
                if p.stdin:
                    p.stdin.close()
            except OSError:
                pass
        time.sleep(1)
        for k, p in procs.items():
            if p.poll() is None:
                subprocess.run(['taskkill', '/F', '/T', '/PID', str(p.pid)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, creationflags=NOWIN)
        smi.terminate()
        log.w('run', '@stopped')


def game_watch(log, stop, abort):
    # the player's game starting: everything here stops at once (the PC is theirs)
    while not stop.wait(3):
        r = subprocess.run(['tasklist', '/fi', 'imagename eq hl.exe', '/fo', 'csv', '/nh'], capture_output=True, text=True, creationflags=NOWIN)
        if 'hl.exe' in r.stdout.lower():
            log.w('run', '@INGAME')
            abort.set()
            return


def stats_watch(rcon, log, stop):
    while not stop.wait(5):
        r = rcon('stats', 1.0)
        if r:
            lines = [l for l in r.replace('\x00', '').splitlines() if l.strip()]
            if len(lines) >= 2:
                log.w('stats', lines[-1].strip())


if __name__ == '__main__':
    main()
