# agelines.py: the made-ahead lines of the 2.0 age groups' English voices (castspec_ages.py: en_k*, en_o*), as
# evalsay.py jobs. The nine native casts' kid and very old voices need nothing of their own: once their rows are in
# voices-after/voices.ini with "native", natlines.py gives them their language's lines like every native voice.
# English has no native cast, so its age voices get every English line of the pack (lines.ini ids without the native
# casts' "<lang>_<nn>" / "n_" ones), each said as its first phrase in its spoken form (ls-tts --spoken en), checked by
# Whisper like the natives' lines.
# Out: jobs_pack_ages_en.json (evalsay.py jobs_pack_ages_en.json res_pack_ages_en.json).
import os, sys, json, subprocess
W = os.environ.get('VR_W', os.environ.get('W', 'S:/ls-agents/voiceremake'))
PACK = os.environ.get('PACK', W + '/pack2d/gm_botvoice')   # (pack 2d's lines.ini, unpacked from its zip)
EXE = 'S:/ls-agents/voicelangs2/ls-tts-vk-final.exe'   # (pack 2d's ls-tts: speech.rs unchanged since)
C = json.load(open(W + '/cast_ages.json', encoding='utf-8'))

def spoken(text):
    r = subprocess.run([EXE, '--spoken', 'en', text], capture_output=True, text=True, encoding='utf-8', creationflags=0x08000000)
    return r.stdout.strip() if r.returncode == 0 else text

lines = []
for l in open(PACK + '/lines.ini', encoding='utf-8', errors='replace'):
    if '=' not in l or l.startswith(';'):
        continue
    i, r = (x.strip() for x in l.split('=', 1))
    if i.startswith('n_') or '_' in i:
        continue
    first = r.split('|')[0].strip()
    if first:
        lines.append((i, spoken(first)))
voices = [v['name'] for v in C['langs']['en']['voices'] if os.path.exists(f"{W}/voices-after/{v['name']}/voice.spk")]
ACCEPT = {'gg': ['gg', 'g g', 'gee gee', 'GG'], 'ok': ['ok', 'okay', 'OK'], 'okay': ['ok', 'okay', 'OK'], 'lol': ['lol', 'lul', 'LOL'], 'nt': ['nt', 'n t', 'NT']}
jobs = [dict(id=f'{v}__{i}', set='pack', lang='en', code='en', whisper='en', voice=v, line=i, text=t, expect=t,
             accept=ACCEPT.get(i, []), english_ok=True) for v in voices for i, t in lines]
json.dump(dict(exe=EXE, voices=W + '/voices-after', port=51997, lsv_dir=W + '/packlines', jobs=jobs),
          open(W + '/jobs_pack_ages_en.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print(len(lines), 'English lines x', len(voices), 'voices =', len(jobs), 'jobs')
