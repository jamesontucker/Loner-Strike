# pack2d.py <out zip>: bot voice pack 2d = pack 2c as it is (every file of gm_botvoice-2c.zip) plus the native casts:
#   <voice>/voice.spk, voice.txt   the baked fingerprint (live lines) and its pitch
#   preview/<voice>.ogg            the voice's calm bake line (pickers), as pack.py made 2c's
#   <voice>/<line>.lsv             its made-ahead lines (natlines.py + evalsay.py: each heard right by Whisper)
#   voices.ini                     2c's rows, then the casts' rows "name sex age Language id native"
#   lines.ini                      2c's lines, then the casts' own lines (natlines.ini)
# Prints bytes and sha256 for pack.rs.
import os, sys, json, zipfile, hashlib, re
import soundfile as sf
W = 'S:/ls-agents/voicelangs2'; SRC = W + '/gm_botvoice-2c.zip'; ZIP = sys.argv[1]
VA = W + '/voices-after'; PL = W + '/packlines'
rows = [l.split() for l in open(VA + '/voices.ini', encoding='utf-8') if l.strip() and not l.startswith(';')]
native = [r for r in rows if r[-1] == 'native']
D = json.load(open(W + '/design.json', encoding='utf-8'))
OLD = json.load(open('S:/ls-agents/voicelangs/design.json', encoding='utf-8'))
with zipfile.ZipFile(SRC) as src, zipfile.ZipFile(ZIP, 'w', zipfile.ZIP_DEFLATED) as z:
    names = set(src.namelist())
    for n in src.namelist():
        if n in ('gm_botvoice/voices.ini', 'gm_botvoice/lines.ini'):
            continue
        z.writestr(src.getinfo(n), src.read(n))
    vini = src.read('gm_botvoice/voices.ini').decode('utf-8').rstrip('\n')
    vini += '\n; pack 2d: native casts, invented voices of people who speak each language the voice model speaks (VoiceDesign\n'
    vini += '; references in that language, baked like the rest); given to the bots that chat in that language\n'
    vini += ''.join(' '.join(r) + '\n' for r in native)
    z.writestr('gm_botvoice/voices.ini', vini)
    lini = src.read('gm_botvoice/lines.ini').decode('utf-8').rstrip('\n') + '\n' + open(W + '/natlines.ini', encoding='utf-8').read()
    z.writestr('gm_botvoice/lines.ini', lini)
    clips = 0
    for r in native:
        v = r[0]
        for fn in ('voice.spk', 'voice.txt'):
            z.write(f'{VA}/{v}/{fn}', f'gm_botvoice/{v}/{fn}')
        bake = (D.get(v) or {}).get('bake') or (OLD.get(v) or {}).get('bake')
        if not bake:
            bake = f'{W}/refs/{v}_bake.wav'
        a, s = sf.read(bake)
        tmp = f'{W}/tmp_preview.ogg'; sf.write(tmp, a[:int(s * 6)], s, format='OGG', subtype='VORBIS'); z.write(tmp, f'gm_botvoice/preview/{v}.ogg')
        if os.path.isdir(f'{PL}/{v}'):
            for f in sorted(os.listdir(f'{PL}/{v}')):
                if f.endswith('.lsv'):
                    z.write(f'{PL}/{v}/{f}', f'gm_botvoice/{v}/{f}'); clips += 1
h = hashlib.sha256(open(ZIP, 'rb').read()).hexdigest()
print('native voices', len(native), 'clips', clips, 'bytes', os.path.getsize(ZIP), 'sha256', h)
open(ZIP + '.sha256', 'w').write(f'{h}  {os.path.basename(ZIP)}\n')
