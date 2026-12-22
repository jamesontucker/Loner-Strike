# evalsay.py <jobs.json> <results.json>: every line through ls-tts itself (the live path: the exe, the GGUFs,
# --takes 2 --wait 4000, one SAY over TCP per line), the .lsv the game would play -> Ogg Opus (no re-encode)
# -> Whisper (multilingual small, told the language): language heard, text heard vs what the line should say,
# last word heard, duration, loudness, clipping. A broken clip is asked for again, up to 4 tries; the first
# try's time is the line's time. jobs.json: {exe, voices, port, jobs: [{id, set, code, voice, text, expect}]}
#   code: what the request's language field carries ("de", "pt-BR"; the plugin before 2.0: "German")
#   whisper: Whisper's code to tell; expect: the text the clip should say (the line, or its spoken form)
#   accept (optional): other ways Whisper may write a short line said right ("gg": "gege", "ジージー")
#   tries (optional): at most this many (1: the experiment's first takes only)
# With "lsv_dir" in jobs.json the best passing take's .lsv (the game's packets, as ls-tts made them) is kept as
# <lsv_dir>/<voice>/<line>.lsv (the pack's made-ahead lines); a line no take of passes gets none.
import os, sys, json, time, socket, subprocess, base64, shutil, io
sys.path.insert(0, 'S:/ls-agents/voicelangs2'); sys.path.insert(0, 'S:/ls-agents/voicelangs')
if os.environ.get('VR_W'):   # (the 2.0 remake's folder: its vlc2 first)
    sys.path.insert(0, os.environ['VR_W'])
from vlc2 import *
import lsvogg
low()
import soundfile as sf
J = json.load(open(sys.argv[1], encoding='utf-8')); RES = sys.argv[2]
OUT = W + '/out/' + os.path.splitext(os.path.basename(RES))[0]; os.makedirs(OUT, exist_ok=True)
FF = 'C:/ffmpeg/bin/ffmpeg.exe'; PORT = J.get('port', 51992)
MODEL = 'C:/Users/Jameson/AppData/Local/gg.lonerstrike.app/data/bot-voices/model'
res = json.load(open(RES, encoding='utf-8')) if os.path.exists(RES) else {}
jobs = [j for j in J['jobs'] if not (res.get(j['id']) or {}).get('done')]
log(len(jobs), 'jobs to do of', len(J['jobs']))
if not jobs:
    sys.exit(0)
# (a second worker of the same run shares the card: the lock is the run's, but it waits like the first for the
# user's game, the integration agent's runs and anyone else's lock)
if J.get('worker') and os.environ.get('YIELD_EXIT'):
    # (the remake's second worker: it starts only on a clear card, holding no lock of its own; it leaves it like the first)
    if game() or integration_gpu() or foreign_lock() or gpu_wanted():
        log('yielding: the card is wanted'); sys.exit(2)
elif J.get('worker'):
    t0 = time.time()
    while (game() or integration_gpu() or (foreign_lock() and 'voicelangs2' not in (foreign_lock() or ''))) and time.time() - t0 < 300 * 60:
        time.sleep(30)
elif not wait_clear(300):
    sys.exit(2)
errf = open(RES + '.ls-tts.log', 'a', encoding='utf-8')
def start_tts():
  global p
  p = subprocess.Popen([J['exe'], '--talker', MODEL + '/qwen-talker-1.7b-customvoice-Q8_0.gguf', '--codec', MODEL + '/qwen-tokenizer-12hz-Q8_0.gguf',
                      '--voices', J['voices'], '--port', str(PORT), '--device', 'auto', '--takes', str(J.get('takes', 2)), '--wait', '4000'],
                     stdout=subprocess.PIPE, stderr=errf, creationflags=0x4000 | 0x08000000, text=True, encoding='utf-8')
  t0 = time.time(); ready = None
  while time.time() - t0 < 300:
    l = p.stdout.readline()
    if not l and p.poll() is not None:
        break
    if 'ready' in l:
        ready = l.strip(); break
  if not ready:
    log('ls-tts never got ready'); p.kill(); drop_lock(); sys.exit(3)
  log(ready, 'in %.1f s' % (time.time() - t0))
start_tts()

def say(voice, code, text):
    t = time.time(); s = socket.create_connection(('127.0.0.1', PORT), timeout=30)
    s.sendall(f"SAY\t{voice}\t{code}\t{text}\n".encode('utf-8')); buf = b''
    while not buf.endswith(b'\n'):
        c = s.recv(65536)
        if not c:
            break
        buf += c
    s.close(); ms = (time.time() - t) * 1000; a = buf.decode('utf-8').rstrip('\n').split('\t', 1)
    return a[0], (a[1] if len(a) > 1 else ''), ms

def decode(ogg):
    r = subprocess.run([FF, '-v', 'error', '-i', 'pipe:0', '-f', 'wav', '-ar', '24000', '-ac', '1', 'pipe:1'], input=ogg, capture_output=True, creationflags=0x08000000)
    return sf.read(io.BytesIO(r.stdout), dtype='float32')

def save():
    tmp = RES + '.tmp'; json.dump(res, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, RES)

n = 0
try:
    for j in jobs:
        if stop_asked():
            log('STOP'); break
        n += 1
        # (every 8 lines, ~10-30 s: someone asking for the card (F:/gpu-want) gets it within a minute)
        if n % 8 == 0 and (game() or foreign_lock() or integration_gpu() or gpu_wanted()):
            if J.get('worker') and os.environ.get('YIELD_EXIT'):
                log('yielding: the card is wanted'); break
            elif J.get('worker'):
                while game() or integration_gpu() or foreign_lock():
                    time.sleep(30)
            elif not wait_clear(300):
                break
        tries = []; best = None; wc = j['whisper']; variant = 'zh-tw' if j['code'].lower() == 'zh-tw' else None
        for k in range(j.get('tries', 4)):
            try:
                st, payload, ms = say(j['voice'], j['code'], j['text']); info = dict(try_=k, ms=round(ms))
            except OSError as e:
                # (ls-tts went away, e.g. the card's driver lost the device: started again, the line asked again)
                log('ls-tts went away:', e, '- starting it again'); p.kill(); p.wait(); time.sleep(5); start_tts()
                st, payload, ms = say(j['voice'], j['code'], j['text']); info = dict(try_=k, ms=round(ms))
            if st != 'OK':
                info.update(ok=False, why='ERR ' + payload); tries.append(info); log(j['id'], info)
                # (a language bots don't speak: refused for good, no retry)
                if "don't speak" in payload:
                    break
                continue
            lsvb = base64.b64decode(payload); ogg = lsvogg.to_ogg(lsvb); a, sr = decode(ogg); s = audio_stats(a, sr)
            det, pd, pt, h = hear(a, sr, wc, variant); c = cer(j['expect'], h, wc); e = end_ok(j['expect'], h, wc)
            # (an English game phrase in another language's voice: Whisper told that language writes it its way,
            # "full buy" as "Voll by"; a second opinion told English)
            if j.get('english_ok') and (c > 0.5 or not e) and wc != 'en':
                d2, _, _, h2 = hear(a, sr, 'en'); c2 = cer(j['expect'], h2, 'en'); e2 = end_ok(j['expect'], h2, 'en')
                if c2 <= 0.5 and e2:
                    h, c, e = h2 + ' (told English)', c2, e2
            # (a word of one or two letters, "jo", "ok": close enough is right)
            if len(norm(j['expect'], wc)) <= 3 and c <= 0.5 and h.strip():
                e = True
            if j.get('accept') and norm(h, wc) in [norm(x, wc) for x in j['accept'] + [j['expect']]]:
                c, e = 0.0, True
            why = []
            if s['dur'] < 0.3 or s['rms_db'] < -45: why.append('silent/too short')
            if s['clipped_samples'] > 24: why.append('clipping')
            if c > 0.5: why.append('words off (cer %.2f)' % c)
            if not e: why.append('end missing')
            # (an English game phrase in another language's voice, "nice try", "gg": heard as English is right)
            # (a word or two, "jo", "ok": half a second is too little for Whisper's language guess)
            short = len(norm(j['expect'], wc)) <= 6
            if det != wc and pt < 0.2 and not short and not (j.get('english_ok') and det == 'en'): why.append(f'heard as {det}')
            info.update(s, lang_heard=det, p_lang=round(pd, 2), p_target=round(pt, 2), heard=h, cer=round(c, 2), end_ok=e, ok=not why, why='; '.join(why))
            f = f"{OUT}/{j['id']}_t{k}.ogg"; open(f, 'wb').write(ogg); info['file'] = os.path.basename(f); tries.append(info); log(j['id'], info)
            sc = len(why) * 10 + c
            if best is None or sc < best[0]:
                best = (sc, info)
                if J.get('lsv_dir') and not why:
                    d = f"{J['lsv_dir']}/{j['voice']}"; os.makedirs(d, exist_ok=True); open(f"{d}/{j['line']}.lsv", 'wb').write(lsvb)
            if not why:
                break
        r = dict(j, tries=tries, final=best[1]['file'] if best else None, ok=bool(best and best[1]['ok']), first_ms=tries[0]['ms'] if tries else None,
                 refused=sum(1 for t in tries if 'no usable take' in (t.get('why') or '')), done=True)
        if best:
            shutil.copy(f"{OUT}/{best[1]['file']}", f"{OUT}/{j['id']}.ogg")
        res[j['id']] = r
        if n % 10 == 0:
            save()
finally:
    save(); p.kill(); p.wait()
    # (VR_KEEPLOCK: par.py's other worker may still be on the card; the chain drops the lock when both are gone)
    if not J.get('worker') and not os.environ.get('VR_KEEPLOCK'):
        drop_lock()
log('SAY DONE', sum(1 for r in res.values() if r.get('final')), 'clips,', sum(1 for r in res.values() if r.get('ok')), 'pass')
