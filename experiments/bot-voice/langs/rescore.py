# rescore.py <res.json>...: the checks again on the stored takes (what Whisper heard, the clip's stats) with the
# accent-folding comparison (vlc2.norm: "ahi" = "ahí", "la bas" = "là-bas"). A clip is clean when a take passes; the
# one shown is the first that passes (evalsay stopped at the first passing take, so later ones were never made).
# Same rule for every set (before and after alike). Writes each file back with ok/final/first_ok updated.
import sys, json, os, shutil
sys.path.insert(0, 'S:/ls-agents/voicelangs2')
from vlc2 import cer, end_ok, norm
import subprocess
W = 'S:/ls-agents/voicelangs2'
SPOKEN = {'en', 'de', 'es', 'fr', 'it', 'ru', 'ja', 'ko', 'pt-BR', 'pt-PT', 'zh-CN', 'zh-TW'}
_sp = {}
def spoken(code, text):
    """the line as this branch's ls-tts says it (no model)"""
    k = (code, text)
    if k not in _sp:
        r = subprocess.run([W + '/ls-tts-vk-new.exe', '--spoken', code, text], capture_output=True, text=True, encoding='utf-8', creationflags=0x08000000)
        _sp[k] = r.stdout.strip() if r.returncode == 0 else text
    return _sp[k]

def check(t, j):
    if not t.get('file'):
        return False
    wc = j['whisper']; why = []
    if t['dur'] < 0.3 or t['rms_db'] < -45: why.append('silent/too short')
    if t['clipped_samples'] > 24: why.append('clipping')
    # (heard right as the line is typed or as it's said: "4 hp" / "4 H P" both come back "4 HP", "лоу" as "low";
    # the same for every set)
    refs = {j['text'], j['expect']} | ({spoken(j['lang'], j['text'])} if j['lang'] in SPOKEN else set())
    c = min(cer(x, t['heard'], wc) for x in refs); e = any(end_ok(x, t['heard'], wc) for x in refs)
    if c > 0.5: why.append('words off (cer %.2f)' % c)
    if not e: why.append('end missing')
    short = len(norm(j['expect'], wc)) <= 6
    if t['lang_heard'] != wc and t['p_target'] < 0.2 and not short and not (j.get('english_ok') and t['lang_heard'] == 'en'): why.append(f"heard as {t['lang_heard']}")
    t['cer'] = round(c, 2); t['end_ok'] = e; t['ok'] = not why; t['why'] = '; '.join(why)
    return not why

for p in sys.argv[1:]:
    R = json.load(open(p, encoding='utf-8')); out = W + '/out/' + os.path.splitext(os.path.basename(p))[0]
    changed = 0
    for j in R.values():
        oks = [check(t, j) for t in j['tries']]
        was = j.get('ok')
        j['first_ok'] = bool(oks and oks[0])
        if any(oks):
            t = j['tries'][oks.index(True)]
            j['ok'] = True; j['final'] = t['file']
            src = f"{out}/{t['file']}"
            if os.path.exists(src):
                shutil.copy(src, f"{out}/{j['id']}.ogg")
        else:
            j['ok'] = False
        changed += was != j['ok']
    json.dump(R, open(p, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print(os.path.basename(p), sum(1 for j in R.values() if j['ok']), 'of', len(R), 'clean;', changed, 'changed')
