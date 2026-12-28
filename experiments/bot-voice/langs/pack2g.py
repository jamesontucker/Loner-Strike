# pack2g.py <out zip> [codes]: bot voice pack 2g = pack 2f plus native casts for Romanian, Bulgarian, Czech, Serbian,
# Croatian, Lithuanian, Kazakh and Uzbek (castspec8.py; v8vox.py, v8vc.py, v8uz.py), the speech-to-text languages added in
# 2.0.1 that the voice model doesn't speak. codes: the languages to add (default all eight; leave "uz" out to build
# it without the Uzbek cast). pack2f.py's notes, the same here:
# pack2f.py <out zip> [codes]: bot voice pack 2f = pack 2e plus native casts for Latvian, Polish, Turkish and Ukrainian
# (castspec4.py; v4vox.py, v4vc.py), the languages speech-to-text hears that the voice model doesn't speak:
#   - a clip ships only when Whisper heard it right (res_*.json "ok"); it's encoded by lsv-encode (the game's Opus
#     packets, the voice's own id, as ls-tts makes them)
#   - a voice ships with its fingerprint (v4spk.py), its preview (preview/<voice>.ogg, 6 s) and at least MIN_CLIPS
#     clips and 45% of its lines heard right; a language (codes, default all four) ships when at least MIN_VOICES do
#   voices.ini: 2e's rows, then "name sex age Language id native"; lines.ini: 2e's, then natlines4.ini's rows of the
#   languages that ship.
# Writes <zip>.sha256 and <zip>.json (bytes, sha256, voices, clips by language) for pack.rs and the mirror.
import os, sys, json, zipfile, hashlib, collections, subprocess, glob
import soundfile as sf
W = os.environ.get('V8_W', 'F:/ls-dev/voices8'); SRC = os.environ.get('V8_SRC', 'S:/ls-agents/voices4/pack/gm_botvoice-2f.zip')
ENC = 'F:/ls-tts/lsv-encode.exe'; ZIP = sys.argv[1]; os.makedirs(os.path.dirname(ZIP) or '.', exist_ok=True)
CODES = sys.argv[2].split(',') if len(sys.argv) > 2 else ['ro', 'bg', 'cs', 'sr', 'hr', 'lt', 'kk', 'uz', 'hu']
MIN_CLIPS, MIN_VOICES = 12, 8
C = json.load(open(W + '/cast8.json', encoding='utf-8'))
res = {}
for f in sorted(glob.glob(W + '/res_*.json')):
    if '_s_' not in os.path.basename(f) or os.environ.get('V4_SAMPLES'):
        for k, r in json.load(open(f, encoding='utf-8')).items():
            if r.get('ok') or k not in res:
                res[k] = r
by_voice = collections.defaultdict(list)
for k, r in res.items():
    by_voice[r['voice']].append(r)
said = json.load(open(W + '/said8.json', encoding='utf-8'))
ship = {}; stat = {}
for code in CODES:
    L = C['langs'][code]; keep = []
    for v in sorted(L['voices'], key=lambda v: v['prio']):
        n = v['name']; rs = by_voice.get(n, []); ok = [r for r in rs if r['ok'] and os.path.exists(f"{W}/wav/{n}/{r['line']}.wav")]
        good = (os.path.exists(f'{W}/voices8/{n}/voice.spk') and os.path.exists(f'{W}/preview/{n}.wav') and len(ok) >= MIN_CLIPS
                and len(ok) >= 0.45 * len(said[code]))
        if good:
            keep.append((v, ok))
    stat[code] = dict(voices=len(keep), clips=sum(len(o) for _, o in keep), lines=len(said[code]), tried=sum(1 for v in L['voices'] if by_voice.get(v['name'])))
    if len(keep) >= MIN_VOICES:
        ship[code] = keep
print({c: dict(s, ships=c in ship) for c, s in stat.items()})
assert ship, 'no language has enough voices'
# the clips: lsv-encode --batch ("in.wav out.lsv id" lines)
LSV = W + '/lsv'; batch = []
for code, keep in ship.items():
    for v, ok in keep:
        os.makedirs(f"{LSV}/{v['name']}", exist_ok=True)
        for r in ok:
            out = f"{LSV}/{v['name']}/{r['line']}.lsv"
            if not os.path.exists(out) or os.path.getmtime(out) < os.path.getmtime(f"{W}/wav/{v['name']}/{r['line']}.wav"):
                batch.append(f"{W}/wav/{v['name']}/{r['line']}.wav {out} {v['id']}")
if batch:
    open(W + '/lsvbatch.txt', 'w', encoding='utf-8').write('\n'.join(batch) + '\n')
    p = subprocess.run([ENC, '--batch', W + '/lsvbatch.txt'], capture_output=True, text=True)
    assert p.returncode == 0, p.stdout[-2000:] + p.stderr[-2000:]
# (2g: lsv-encode skips a clip that fails its read-back check (it decodes what it made the way ls-voice reads players'
# voice; a breathy or noisy take can read back too unlike itself, under 0.5) and says FAILED on stderr: such a clip isn't
# in the pack, its line is typed for that voice, and it's listed in <zip>.dropped.txt. A voice that falls under the
# thresholds after that is left out like any other)
dropped = []
for code in list(ship):
    keep = []
    for v, ok in ship[code]:
        have = [r for r in ok if os.path.exists(f"{LSV}/{v['name']}/{r['line']}.lsv")]
        dropped += [f"{v['name']}/{r['line']}" for r in ok if r not in have]
        if len(have) >= MIN_CLIPS and len(have) >= 0.45 * len(said[code]):
            keep.append((v, have))
    stat[code].update(voices=len(keep), clips=sum(len(o) for _, o in keep))
    if len(keep) >= MIN_VOICES:
        ship[code] = keep
    else:
        del ship[code]
open(ZIP + '.dropped.txt', 'w', encoding='utf-8').write(''.join(d + '\n' for d in dropped))
print(len(dropped), 'clips failed lsv-encode\'s read-back check and stay out (', ZIP + '.dropped.txt', ')')
LANG = {c: C['langs'][c]['name'] for c in ship}
with zipfile.ZipFile(SRC) as src, zipfile.ZipFile(ZIP, 'w', zipfile.ZIP_DEFLATED) as z:
    for n in src.namelist():
        if n in ('gm_botvoice/voices.ini', 'gm_botvoice/lines.ini'):
            continue
        z.writestr(src.getinfo(n), src.read(n))
    vini = src.read('gm_botvoice/voices.ini').decode('utf-8').rstrip('\n') + '\n'
    vini += '; pack 2g: native casts for ' + ', '.join(LANG[c] for c in ship) + ' (speech-to-text hears them, the voice\n'
    vini += "; model can't say them: pack lines only), invented voices (castspec8.py)\n"
    for code, keep in ship.items():
        for v, ok in keep:
            vini += f"{v['name']} {v['sex']} {v['age']} {LANG[code]} {v['id']} native\n"
            for fn in ('voice.spk', 'voice.txt'):
                z.write(f"{W}/voices8/{v['name']}/{fn}", f"gm_botvoice/{v['name']}/{fn}")
            for r in ok:
                z.write(f"{LSV}/{v['name']}/{r['line']}.lsv", f"gm_botvoice/{v['name']}/{r['line']}.lsv")
            a, s = sf.read(f"{W}/preview/{v['name']}.wav"); tmp = f'{W}/tmp_preview.ogg'
            sf.write(tmp, a[:int(s * 6)], s, format='OGG', subtype='VORBIS'); z.write(tmp, f"gm_botvoice/preview/{v['name']}.ogg")
    z.writestr('gm_botvoice/voices.ini', vini)
    lini = src.read('gm_botvoice/lines.ini').decode('utf-8').rstrip('\n') + '\n'
    rows = [l for l in open(W + '/natlines8.ini', encoding='utf-8') if l.strip() and not l.startswith(';')]
    lini += "; pack 2g: the " + ' '.join(ship) + " casts' own lines, what bot chat types most in each language\n"
    lini += ''.join(l if l.endswith('\n') else l + '\n' for l in rows if l.split('_')[0] in ship)
    z.writestr('gm_botvoice/lines.ini', lini)
    nvoices = sum(1 for l in vini.splitlines() if l.strip() and not l.startswith(';'))
    nfiles = len(z.namelist()); nclips = sum(1 for n in z.namelist() if n.endswith('.lsv'))
h = hashlib.sha256(open(ZIP, 'rb').read()).hexdigest(); size = os.path.getsize(ZIP)
open(ZIP + '.sha256', 'w').write(f'{h}  {os.path.basename(ZIP)}\n')
json.dump(dict(version='2g', file=os.path.basename(ZIP), bytes=size, sha256=h, voices=nvoices, files=nfiles, clips=nclips, languages=sorted(ship),
               by_lang=stat, encode_dropped=len(dropped)), open(ZIP + '.json', 'w', encoding='utf-8'), indent=1)
print('PACK DONE', os.path.basename(ZIP), 'voices', nvoices, 'files', nfiles, 'clips', nclips, 'bytes', size, 'sha256', h)
