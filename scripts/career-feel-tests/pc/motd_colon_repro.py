"""The 2.0 Career match end crash, on a server (PC, over ssh: session 0, no window; never the
person's game): a hidden -nomaster +sv_lan 1 127.0.0.1 server copy whose FileSystem_Stdio.dll is
the game's own (Steam's Half-Life folder: the client's, with its asserts, as a listen server has
it), lsrepro.amxx (lsrepro.sma, beside this) loaded, the stand-in person connected and sending
lsrepro_old (show_motd(id, report link), as gm_careerfeel did) or lsrepro_new (ls_motd_send).

  python -I motd_colon_repro.py old   # the server stops in show_motd (exit 0xC0000409)
  python -I motd_colon_repro.py new   # ls_motd_send returns; the server goes on

2026-12-18: old stopped (3221226505, no "show_motd returned"); new returned; old on HLDS's own
FileSystem_Stdio.dll (no asserts) returned. Paths (G, the stand-in) are the matchend copy's."""
import os, socket, subprocess, sys, time

G = r'S:\ls-agents\matchend\game'
PORT, PW = 27491, 'mxrepro'
mode = sys.argv[1]
log = os.path.join(G, 'qconsole.log')
if os.path.exists(log):
    os.remove(log)
flags = 0x00004000 | 0x08000000  # BELOW_NORMAL_PRIORITY_CLASS | CREATE_NO_WINDOW
hl = subprocess.Popen([os.path.join(G, 'hlds.exe'), '-console', '-game', 'cstrike', '-port', str(PORT), '+ip', '127.0.0.1', '-nomaster', '-insecure', '-condebug',
                       '+sv_lan', '1', '+maxplayers', '4', '+bot_quota', '0', '+rcon_password', PW, '+map', 'de_dust2', '+exec', 'lsrcon.cfg'], cwd=G, creationflags=flags,
                      stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)


def text():
    try:
        return open(log, encoding='latin-1').read()
    except OSError:
        return ''


def rcon(cmd):  # (unused: the copy's rcon password is the app's; the stand-in sends the command)
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.settimeout(3)
    a = ('127.0.0.1', PORT)
    s.sendto(b'\xff\xff\xff\xffchallenge rcon\n', a)
    c = s.recv(2048)[4:].split()[2]
    s.sendto(b'\xff\xff\xff\xffrcon %s "%s" %s\n' % (c, PW.encode(), cmd.encode()), a)
    try:
        return s.recv(4096)[4:].decode('latin-1')
    except socket.timeout:
        return '(no answer)'


st = None
try:
    t0 = time.time()
    while 'Total spawns points' not in text() and time.time() - t0 < 90 and hl.poll() is None:
        time.sleep(1)
    print('server up:', 'Total spawns points' in text(), 'alive:', hl.poll() is None, 'after %.0fs' % (time.time() - t0))
    time.sleep(3)
    st = subprocess.Popen([sys.executable, '-u', r'S:\ls-agents\matchend\src\scripts\career-night-tests\standin.py', str(PORT), 'nanoshrine', '--secs', '60', '--script', '8:lsrepro_' + mode],
                          creationflags=0x08000000, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    t1 = time.time()
    t2 = time.time()
    while '[lsrepro]' not in text() and time.time() - t2 < 40 and hl.poll() is None:
        time.sleep(1)
    time.sleep(6)
    print('server alive after:', hl.poll() is None, 'exit code:', hl.returncode)
    t = text()
    i = t.find('[lsrepro]')
    print('--- qconsole from [lsrepro]:')
    print(t[i:i + 1500] if i >= 0 else '(no [lsrepro] line)')
finally:
    for p in (st, hl):
        if p and p.poll() is None:
            p.kill()
    out = hl.stdout.read().decode('latin-1', 'replace') if hl.stdout else ''
    k = out.find('Assertion')
    print('--- hlds stdout/stderr around "Assertion":', out[max(0, k - 200):k + 600] if k >= 0 else '(none)')
    if st:
        so = st.stdout.read()
        print('--- stand-in (last lines):', '\n'.join(so.splitlines()[-6:]))
    time.sleep(1)
    print('cleanup: server', 'gone' if hl.poll() is not None else 'STILL RUNNING', '/ stand-in', 'gone' if not st or st.poll() is not None else 'STILL RUNNING')
