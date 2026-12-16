# natlines.py: the made-ahead lines of the native casts (pack 2d), from what each language's bot chat types most.
# Without live lines (a computer without a quick enough graphics card) a bot only says lines the pack has: a German
# bot with pack 2c's German voice said "gg", "ok", "lol", "nice shot" from the pack; with its native voice it says
# them too, and its language's own most typed lines ("jo", "keine ahnung", "норм", "ㅇㅋ"...).
#   - the pack's own lines (lines.ini ids) that the language's chat types at least 3 times: said the way that
#     language's player means them (its most typed phrase for the line, in its spoken form: "thx" -> "danke")
#   - the language's most typed whole lines (at least 4 times, no {placeholders}): new lines "<lang>_<nn>"
# Portuguese and Chinese voices get both variants' lines (the casts are shared).
# Out: natlines.json {lines: [[id, [phrases]]], clips: [{id, voice, line, code, text}]}, lines.ini's new section.
import os, sys, json, glob, re, subprocess, collections
W = 'S:/ls-agents/voicelangs2'; BC = W + '/src/plugins/configs/gamemodes'
PACK = 'C:/Users/Jameson/AppData/Local/gg.lonerstrike.app/data/bot-voices/pack-2c/gm_botvoice'
EXE = W + '/ls-tts-vk-new.exe'
VARIANTS = {'de': ['de'], 'es': ['es'], 'pt': ['pt-BR', 'pt-PT'], 'fr': ['fr'], 'it': ['it'], 'ru': ['ru'], 'zh': ['zh-CN', 'zh-TW'], 'ja': ['ja'], 'ko': ['ko']}
PER_LANG = 16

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

def spoken(code, text):
    r = subprocess.run([EXE, '--spoken', code, text], capture_output=True, text=True, encoding='utf-8', creationflags=0x08000000)
    return r.stdout.strip() if r.returncode == 0 else text

# the pack's phrases (a clip says its line's words: the representative phrase is one of these), and every phrase
# the plugin matches (botvoice-near.ini's close ones too: a native line never takes one of those)
phr = {}; taken = set()
for l in open(PACK + '/lines.ini', encoding='utf-8', errors='replace'):
    if '=' in l and not l.startswith(';'):
        i, r = l.split('=', 1)
        for p in r.split('|'):
            phr.setdefault(norm(p), i.strip()); taken.add(norm(p))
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

lines = []; clips = []; seen = set()
cast = [l.split() for l in open(W + '/voices-after/voices.ini', encoding='utf-8') if l.strip() and not l.startswith(';') and l.split()[-1] == 'native']
by_code = collections.defaultdict(list)
for f in cast:
    by_code[f[0].split('_')[0]].append(f[0])
for code, variants in VARIANTS.items():
    said = {}   # line id -> (code, text)
    for v in variants:
        full, raw = typed(v)
        # the pack's lines this chat types: its most typed phrase for each
        hits = collections.Counter(); best = {}
        for n, c in full.items():
            if n in phr:
                hits[phr[n]] += c
                if c > best.get(phr[n], (0, ''))[0]:
                    best[phr[n]] = (c, raw[n])
        for lid, c in hits.items():
            if c >= 3 and lid not in said:
                said[lid] = (v, spoken(v, best[lid][1]))
        # its own most typed lines
        k = 0
        for n, c in full.most_common():
            if k >= PER_LANG or c < 4:
                break
            if n in taken or n in seen or len(n.encode('utf-8')) > 39 or not any(ch.isalnum() for ch in n):
                continue
            text = spoken(v, raw[n])
            if not any(ch.isalnum() for ch in text):
                continue
            lid = f"{v.replace('-', '').lower()}_{k + 1:02d}"
            lines.append([lid, [n]]); said[lid] = (v, text); seen.add(n); k += 1
    for voice in sorted(by_code[code]):
        for lid, (v, text) in said.items():
            clips.append(dict(id=f'{voice}__{lid}', voice=voice, line=lid, code=v, text=text))
json.dump(dict(lines=lines, clips=clips), open(W + '/natlines.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
open(W + '/natlines.ini', 'w', encoding='utf-8').write('; pack 2d: the native casts\' own lines, what bot chat types most in each language\n' +
    ''.join(f"{i} = {'|'.join(p)}\n" for i, p in lines))
print(len(lines), 'new lines,', len(clips), 'clips for', sum(len(v) for v in by_code.values()), 'voices')
for i, p in lines[:200]:
    print(' ', i, p)

# the jobs for evalsay.py: every clip through ls-tts, checked, the passing take kept as the pack's .lsv
WCODE = {'de': 'de', 'es': 'es', 'pt-BR': 'pt', 'pt-PT': 'pt', 'fr': 'fr', 'it': 'it', 'ru': 'ru', 'zh-CN': 'zh', 'zh-TW': 'zh', 'ja': 'ja', 'ko': 'ko'}
# (short lines Whisper may write another way when said right)
ACCEPT = {'gg': ['gg', 'g g', 'gege', 'ge ge', 'gg.', 'jiji', 'gee gee', 'ジージー', '지지', 'гг', 'гэ гэ', 'GG'],
          'ok': ['ok', 'okay', 'okey', 'oké', 'okej', 'oquei', '오케이', 'オーケー', 'オッケー', 'окей', 'ок', 'OK'],
          'lol': ['lol', 'lul', 'lool', 'лол', 'LOL'], 'okay': ['ok', 'okay', 'okey', 'OK'], 'nice': ['nice', 'nais', 'najs', 'найс', 'ナイス', '나이스']}
jobs = [dict(id=c['id'], set='pack', lang=c['code'], code=c['code'], whisper=WCODE[c['code']], voice=c['voice'], line=c['line'], text=c['text'], expect=c['text'],
             accept=ACCEPT.get(norm(c['text']), []), english_ok='_' not in c['line']) for c in clips]
json.dump(dict(exe=EXE, voices=W + '/voices-after', port=51995, lsv_dir=W + '/packlines', jobs=jobs), open(W + '/jobs_pack.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print(len(jobs), 'pack jobs')
