# natlines2.py: the native casts' made-ahead lines for the 2.0 remake (natlines.py's choice, made to be run again).
# Same lines as natlines.py (pack 2d): the pack's own lines that a language's bot chat types at least 3 times, said
# the way that language's players type them, and its own most typed whole lines ("jo", "keine ahnung", "норм").
# What's new:
#   - sticky: a line picked before (natreg.json, seeded from pack 2d's natlines.json) keeps its id and its words as
#     long as that language's chat still types them; new lines only fill free places (PER_LANG own lines). So the
#     run after the final translations adds the few new lines and changes nothing that's still right.
#   - a clip is (voice, line, language, words): one already made with the same words and passing (pack 2d's
#     packlines, or an earlier run of this) is kept as it is; only new or changed ones become evalsay.py jobs,
#     with ids that carry a hash of the words (a changed line is a new job, never an old result).
#   - every voice of voices-after/voices.ini marked "native" gets its language's lines (the 2.0 kid and very old
#     voices too).
# Out: natreg.json (the picks), natlines2.ini (lines.ini's native section), natclips.json (every clip of the pack's
# native voices: voice, line, code, text, h, job id or "kept"), jobs_nat.json (evalsay.py jobs). Prints what changed.
# --dry: prints the changes, writes nothing.
import os, sys, json, glob, subprocess, collections, hashlib, shutil
W = os.environ.get('VR_W', 'S:/ls-agents/voiceremake')
BC = W + '/src/plugins/configs/gamemodes'          # the tree being shipped (its bot chat, every language)
PACK = W + '/pack2d/gm_botvoice'                    # pack 2d's voices.ini / lines.ini
OLD = 'S:/ls-agents/voicelangs2'                    # pack 2d's run: natlines.json, res_pack.json, packlines\
EXE = OLD + '/ls-tts-vk-final.exe'                  # (speech.rs unchanged since: the same spoken forms)
VARIANTS = {'de': ['de'], 'es': ['es'], 'pt': ['pt-BR', 'pt-PT'], 'fr': ['fr'], 'it': ['it'], 'ru': ['ru'], 'zh': ['zh-CN', 'zh-TW'], 'ja': ['ja'], 'ko': ['ko']}
PER_LANG = 16
DRY = '--dry' in sys.argv

def norm(s):
    """gm_botvoice's norm(): lowercase ASCII, letters/digits/apostrophes and single spaces; other bytes kept"""
    out = []; sp = True
    for c in s:
        if c.isascii():
            c = c.lower()
            if c.isalnum() or c == "'":
                out.append(c); sp = False
            elif not sp:
                out.append(' '); sp = True
        elif c.isalnum():
            out.append(c); sp = False
        elif not sp:
            out.append(' '); sp = True
    return ''.join(out).strip()

_sp = {}
def spoken(code, text):
    if (code, text) not in _sp:
        r = subprocess.run([EXE, '--spoken', code, text], capture_output=True, text=True, encoding='utf-8', creationflags=0x08000000)
        _sp[(code, text)] = r.stdout.strip() if r.returncode == 0 else text
    return _sp[(code, text)]

def h8(*a):
    return hashlib.sha1('\t'.join(a).encode('utf-8')).hexdigest()[:8]

# the English pack's lines (2c's part of lines.ini: no "<lang>_<nn>" native ids) and every phrase the plugin matches
isnat = lambda i: '_' in i and i.split('_')[-1].isdigit() and not i.startswith('n_')
phr = {}; taken = set()
for l in open(PACK + '/lines.ini', encoding='utf-8', errors='replace'):
    if '=' in l and not l.startswith(';'):
        i, r = (x.strip() for x in l.split('=', 1))
        if isnat(i):
            continue
        for p in r.split('|'):
            phr.setdefault(norm(p), i); taken.add(norm(p))
for l in open(BC + '/botvoice-near.ini', encoding='utf-8', errors='replace'):
    if '=' in l and not l.startswith(';'):
        for p in l.split('=', 1)[1].split('|'):
            taken.add(norm(p))

def typed(lang):
    full = collections.Counter(); raw = {}
    for f in glob.glob(f'{BC}/botchat/{lang}/*.ini'):
        if f.endswith('style.ini'):
            continue
        for l in open(f, encoding='utf-8'):
            if l.startswith(';') or l.startswith('[') or '|' not in l:
                continue
            t = l.split('|', 1)[1].strip().lstrip('@').strip()
            if '{' in t or not t:
                continue
            n = norm(t)
            if n:
                full[n] += 1; raw.setdefault(n, t)
    return full, raw

# the registry: seeded from pack 2d's choice (its natlines.json: own lines, and each clip's words per variant)
REG = W + '/natreg.json'
if os.path.exists(REG):
    reg = json.load(open(REG, encoding='utf-8'))
else:
    N = json.load(open(OLD + '/natlines.json', encoding='utf-8'))
    reg = {'own': {}, 'pack': {}}
    for lid, ph in N['lines']:
        v = {'ptbr': 'pt-BR', 'ptpt': 'pt-PT', 'zhcn': 'zh-CN', 'zhtw': 'zh-TW'}.get(lid.split('_')[0], lid.split('_')[0])
        reg['own'].setdefault(v, {})[lid] = ph[0]
    for c in N['clips']:
        if not isnat(c['line']):
            reg['pack'].setdefault(c['code'], {}).setdefault(c['line'], c['text'])
changes = []
lines = []; said_by_code = {}; seen = set()
for code, variants in VARIANTS.items():
    said = {}   # line id -> (variant, spoken text)
    for v in variants:
        full, raw = typed(v)
        # the pack's lines this chat types (sticky: a line said before keeps its words while they're still typed)
        hits = collections.Counter(); best = {}; spoken_of = {}
        for n, c in full.items():
            if n in phr:
                hits[phr[n]] += c
                if c > best.get(phr[n], (0, ''))[0]:
                    best[phr[n]] = (c, raw[n])
                spoken_of.setdefault(phr[n], set()).add(spoken(v, raw[n]))
        old = reg['pack'].get(v, {})
        for lid in sorted(set(old) | {l for l, c in hits.items() if c >= 3}):
            if lid in said:
                continue
            if lid in old and old[lid] in spoken_of.get(lid, ()):
                said[lid] = (v, old[lid])
            elif hits.get(lid, 0) >= 3:
                t = spoken(v, best[lid][1]); said[lid] = (v, t)
                changes.append(f'{v} pack line {lid}: ' + (f'"{old[lid]}" -> "{t}"' if lid in old else f'new "{t}"'))
            else:
                changes.append(f'{v} pack line {lid}: "{old[lid]}" dropped (no longer typed)')
        reg['pack'][v] = {lid: t for lid, (vv, t) in said.items() if vv == v and not isnat(lid)}
        # its own most typed lines: the ones picked before while still typed, then new ones into free places
        own = reg['own'].get(v, {}); keep = {}
        for lid, n in own.items():
            if full.get(n, 0) >= 1:
                keep[lid] = n
            else:
                changes.append(f'{v} own line {lid} "{n}" dropped (no longer typed)')
        used = {int(l.split('_')[1]) for l in own}
        seen |= set(keep.values())
        for n, c in full.most_common():
            if len(keep) >= PER_LANG or c < 4:
                break
            if n in taken or n in seen or len(n.encode('utf-8')) > 39 or not any(ch.isalnum() for ch in n):
                continue
            if not any(ch.isalnum() for ch in spoken(v, raw[n])):
                continue
            k = 1
            while k in used:
                k += 1
            used.add(k); lid = f"{v.replace('-', '').lower()}_{k:02d}"; keep[lid] = n; seen.add(n)
            changes.append(f'{v} own line {lid}: new "{n}" (typed {c}x)')
        reg['own'][v] = keep
        for lid, n in sorted(keep.items()):
            lines.append([lid, [n]]); raw_t = raw.get(n, n)
            said[lid] = (v, spoken(v, raw_t))
    said_by_code[code] = said

# the voices: every native row of voices-after/voices.ini (pack 2d's casts and the 2.0 age groups)
rows = [l.split() for l in open(W + '/voices-after/voices.ini', encoding='utf-8') if l.strip() and not l.startswith(';')]
by_code = collections.defaultdict(list)
for f in rows:
    if f[-1] == 'native':
        by_code[f[0].split('_')[0]].append(f[0])
# pack 2d's clips: kept when the voice, line and words are the same and it passed
R2 = json.load(open(OLD + '/res_pack.json', encoding='utf-8'))
old_ok = {(r['voice'], r['line']): r['text'] for r in R2.values() if r.get('ok')}
prev = json.load(open(W + '/natclips.json', encoding='utf-8')) if os.path.exists(W + '/natclips.json') else {}
res = {}
for rf in ('res_nat.json',):
    if os.path.exists(W + '/' + rf):
        res.update(json.load(open(W + '/' + rf, encoding='utf-8')))
clips = {}; jobs = []; kept2d = 0; keptrun = 0
for code, said in said_by_code.items():
    for voice in sorted(by_code[code]):
        for lid, (v, text) in sorted(said.items()):
            h = h8(voice, lid, v, text); key = f'{voice}__{lid}'
            c = dict(voice=voice, line=lid, code=v, text=text, h=h)
            p = prev.get(key)
            if p and p['h'] == h and (p.get('from') == '2d' or (res.get(p.get('job')) or {}).get('done')):
                c['from'] = p['from']; c['job'] = p.get('job'); keptrun += 1
            elif old_ok.get((voice, lid)) == text and os.path.exists(f'{OLD}/packlines/{voice}/{lid}.lsv'):
                c['from'] = '2d'; kept2d += 1
                if not DRY:
                    os.makedirs(f'{W}/packlines/{voice}', exist_ok=True); shutil.copy(f'{OLD}/packlines/{voice}/{lid}.lsv', f'{W}/packlines/{voice}/{lid}.lsv')
            else:
                c['from'] = 'job'; c['job'] = f'{key}__{h}'
                if p and p['h'] != h and not DRY:
                    # (its words changed: the old take must never ship under the new words)
                    try:
                        os.remove(f'{W}/packlines/{voice}/{lid}.lsv')
                    except FileNotFoundError:
                        pass
                jobs.append(c)
            clips[key] = c
gone = [k for k in prev if k not in clips]
WCODE = {'de': 'de', 'es': 'es', 'pt-BR': 'pt', 'pt-PT': 'pt', 'fr': 'fr', 'it': 'it', 'ru': 'ru', 'zh-CN': 'zh', 'zh-TW': 'zh', 'ja': 'ja', 'ko': 'ko'}
ACCEPT = {'gg': ['gg', 'g g', 'gege', 'ge ge', 'gg.', 'jiji', 'gee gee', 'ジージー', '지지', 'гг', 'гэ гэ', 'GG'],
          'ok': ['ok', 'okay', 'okey', 'oké', 'okej', 'oquei', '오케이', 'オーケー', 'オッケー', 'окей', 'ок', 'OK'],
          'lol': ['lol', 'lul', 'lool', 'лол', 'LOL'], 'okay': ['ok', 'okay', 'okey', 'OK'], 'nice': ['nice', 'nais', 'najs', 'найс', 'ナイス', '나이스']}
J = [dict(id=c['job'], set='pack', lang=c['code'], code=c['code'], whisper=WCODE[c['code']], voice=c['voice'], line=c['line'], text=c['text'], expect=c['text'],
          accept=ACCEPT.get(norm(c['text']), []), english_ok=not isnat(c['line'])) for c in jobs]
todo = [j for j in J if not (res.get(j['id']) or {}).get('done')]
print(len(lines), 'own lines;', sum(len(s) for s in said_by_code.values()), 'lines over', len(said_by_code), 'casts;', len(clips), 'clips for',
      sum(len(v) for v in by_code.values()), 'native voices:', kept2d, 'kept from 2d,', keptrun, 'kept from an earlier run,', len(J), 'jobs (', len(todo), 'not done yet),', len(gone), 'clips gone')
for c in changes:
    print('  change:', c)
if DRY:
    sys.exit(0)
json.dump(reg, open(REG, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
json.dump(clips, open(W + '/natclips.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
open(W + '/natlines2.ini', 'w', encoding='utf-8').write('; pack 2e: the native casts\' own lines, what bot chat types most in each language\n' +
    ''.join(f"{i} = {'|'.join(p)}\n" for i, p in lines))
json.dump(dict(exe=EXE, voices=W + '/voices-after', port=51996, lsv_dir=W + '/packlines', jobs=J), open(W + '/jobs_nat.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('wrote natreg.json natclips.json natlines2.ini jobs_nat.json')
