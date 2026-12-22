# pack2e.py <out zip>: bot voice pack 2e (the 2.0 remake) = pack 2d, with
#   - the native casts' made-ahead lines made again from the shipped tree's bot chat (natlines2.py: a clip whose
#     words didn't change is pack 2d's take, a new or changed one ls-tts's take heard right by Whisper, evalsay.py)
#   - the 2.0 age groups: kids 12-15 and very old 75-90 in every voice language (castspec_ages.py, design.py,
#     ages_voices.py): voice.spk / voice.txt, preview/<voice>.ogg (its calm bake line), their made-ahead lines
#     (natives: their language's lines, natlines2.py; English: the pack's English lines, agelines.py)
#   voices.ini: 2d's rows, then the age rows "name sex age Language id [native]"
#   lines.ini:  2d's English part (2c's lines), then natlines2.ini
# Writes <zip>.sha256 and <zip>.json (bytes, sha256, voices, clips by language and group) for pack.rs and the mirror.
import os, sys, json, zipfile, hashlib, collections
import soundfile as sf
W = os.environ.get('VR_W', 'S:/ls-agents/voiceremake'); OLD = 'S:/ls-agents/voicelangs2'
SRC = OLD + '/gm_botvoice-2d.zip'; ZIP = sys.argv[1]; os.makedirs(os.path.dirname(ZIP) or '.', exist_ok=True)
VA = W + '/voices-after'; PL = W + '/packlines'
load = lambda f: json.load(open(f'{W}/{f}', encoding='utf-8')) if os.path.exists(f'{W}/{f}') else {}
NC = load('natclips.json'); RN = {**load('res_nat.json'), **load('res_natcore.json')}; DA = load('design_ages.json')
# (the English voices' new clips: the English age voices' pack lines and every non-native voice's calls)
RE = {**load('res_ages_en.json'), **load('res_calls_en.json')}
# (agecheck.py, the strict gate: its bad clips and dropped age voices stay out)
AC = load('agecheck.json'); assert AC, 'run agecheck.py first'
BADC = set(AC['bad_clips']); OKV = {n for n, v in AC['voices'].items() if v['ok']}
C = json.load(open(W + '/cast_ages.json', encoding='utf-8'))
AGE = {v['name']: dict(v, code=code) for code, L in C['langs'].items() for v in L['voices']}
rows = [l.split() for l in open(VA + '/voices.ini', encoding='utf-8') if l.strip() and not l.startswith(';')]
agerows = [r for r in rows if r[0] in AGE and r[0] in OKV]
stat = collections.defaultdict(collections.Counter)
with zipfile.ZipFile(SRC) as src, zipfile.ZipFile(ZIP, 'w', zipfile.ZIP_DEFLATED) as z:
    vini = src.read('gm_botvoice/voices.ini').decode('utf-8')
    natives = {l.split()[0] for l in vini.splitlines() if l.strip() and not l.startswith(';') and l.split()[-1] == 'native'}
    for n in src.namelist():
        if n in ('gm_botvoice/voices.ini', 'gm_botvoice/lines.ini'):
            continue
        p = n.split('/')
        # (the native casts' line clips come from natclips.json below)
        if len(p) == 3 and p[1] in natives and p[2].endswith('.lsv'):
            continue
        z.writestr(src.getinfo(n), src.read(n))
    vini = vini.rstrip('\n') + '\n; pack 2e (2.0): kids about 12-15 (boys\' voices breaking at 13-14) and very old people about 75-90, invented\n'
    vini += '; voices in every voice language (castspec_ages.py); "native" outside English, as the casts above\n'
    vini += ''.join(' '.join(r) + '\n' for r in agerows)
    z.writestr('gm_botvoice/voices.ini', vini)
    lini = src.read('gm_botvoice/lines.ini').decode('utf-8')
    cut = lini.find("; pack 2d: the native casts")
    lini = (lini[:cut] if cut >= 0 else lini).rstrip('\n') + '\n' + open(W + '/calls.ini', encoding='utf-8').read() + open(W + '/natlines2.ini', encoding='utf-8').read()
    z.writestr('gm_botvoice/lines.ini', lini)
    grp = lambda v: AGE[v]['group'] if v in AGE else 'cast'
    # the native clips (2d's casts and the age natives)
    for key, c in sorted(NC.items()):
        v, line = c['voice'], c['line']; f = f'{PL}/{v}/{line}.lsv'; code = v.split('_')[0]
        if v in AGE and v not in OKV:
            continue
        ok = c['from'] == '2d' or ((RN.get(c.get('job')) or {}).get('ok') and c.get('job') not in BADC)
        if ok and os.path.exists(f):
            z.write(f, f'gm_botvoice/{v}/{line}.lsv'); stat[code][grp(v) + ' clips'] += 1
        else:
            stat[code][grp(v) + ' missing'] += 1
    # the English voices' new clips (the English age voices' pack lines, every non-native voice's calls)
    for jid, r in RE.items():
        if r['voice'] in AGE and r['voice'] not in OKV:
            continue
        f = f"{PL}/{r['voice']}/{r['line']}.lsv"
        if r.get('ok') and jid not in BADC and os.path.exists(f):
            z.write(f, f"gm_botvoice/{r['voice']}/{r['line']}.lsv"); stat['en'][grp(r['voice']) + ' clips'] += 1
        else:
            stat['en'][grp(r['voice']) + ' missing'] += 1
    # the age voices themselves
    for r in agerows:
        v = r[0]
        for fn in ('voice.spk', 'voice.txt'):
            z.write(f'{VA}/{v}/{fn}', f'gm_botvoice/{v}/{fn}')
        a, s = sf.read(DA[v]['bake'])
        tmp = f'{W}/tmp_preview.ogg'; sf.write(tmp, a[:int(s * 6)], s, format='OGG', subtype='VORBIS'); z.write(tmp, f'gm_botvoice/preview/{v}.ogg')
        stat[AGE[v]['code']][AGE[v]['group'] + ' voices'] += 1
    nvoices = sum(1 for l in vini.splitlines() if l.strip() and not l.startswith(';'))
    nfiles = len(z.namelist()); nclips = sum(1 for n in z.namelist() if n.endswith('.lsv'))
h = hashlib.sha256(open(ZIP, 'rb').read()).hexdigest(); size = os.path.getsize(ZIP)
open(ZIP + '.sha256', 'w').write(f'{h}  {os.path.basename(ZIP)}\n')
json.dump(dict(version='2e', file=os.path.basename(ZIP), bytes=size, sha256=h, voices=nvoices, files=nfiles, clips=nclips,
               by_lang={k: dict(v) for k, v in sorted(stat.items())}), open(ZIP + '.json', 'w', encoding='utf-8'), indent=1)
print('PACK DONE', os.path.basename(ZIP), 'voices', nvoices, 'files', nfiles, 'clips', nclips, 'bytes', size, 'sha256', h)
for k, v in sorted(stat.items()):
    print(' ', k, dict(v))
