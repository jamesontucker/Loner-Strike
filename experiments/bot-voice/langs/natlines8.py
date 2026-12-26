# natlines8.py: natlines4.py's choice of made-ahead lines for the eight casts pack 2g adds (ro bg cs sr hr lt kk uz: the
# speech-to-text languages added in 2.0.1, which the voice model doesn't speak), from the shipped bot chat. Out (in V8_W):
# natreg8.json, natlines8.ini (lines.ini's part for them), said8.json ({code: {line id: typed words}}: what each voice says).
# What differs from natlines4.py: the pack it builds on is 2f (its lines.ini: V8_PACK), and a phrase already taken by one
# of these languages doesn't keep it from another (Serbian and Croatian share most of their chat: "hvala", "ajmo"):
# gm_botvoice plays the line of a phrase the voice has a clip of, so each cast gets its own.
# (natlines4.py's notes)
# natlines4.py: natlines2.py's choice of made-ahead lines for the four casts pack 2f adds (lv pl tr uk: the
# speech-to-text languages the voice model doesn't speak), from the shipped bot chat. Out (in V4_W): natreg4.json,
# natlines4.ini (lines.ini's part for them), said4.json ({code: {line id: typed words}}: what each voice says).
# natlines2.py's own notes, for the choice itself:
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
W = os.environ.get('V8_W', 'F:/ls-dev/voices8')
BC = os.environ.get('V8_BC', W + '/src/plugins/configs/gamemodes')   # the tree being shipped (its bot chat)
PACK_LINES = os.environ.get('V8_PACK', W + '/pack2f/lines.ini')   # pack 2f's lines.ini
VARIANTS = {c: [c] for c in ('ro', 'bg', 'cs', 'sr', 'hr', 'lt', 'kk', 'uz', 'hu')}   # (hu: added 2026-12-25)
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

def pnorm(s):
    """gm_botvoice.sma's own norm() byte for byte: every byte above 127 kept (so CJK and other punctuation, "、" "！" "¿",
    stays), ASCII letters lowercased, the rest one space"""
    b = s.encode('utf-8'); out = bytearray(); sp = True
    for c in b:
        if 65 <= c <= 90:
            c += 32
        if 97 <= c <= 122 or 48 <= c <= 57 or c == 39 or c > 127:
            out.append(c); sp = False
        elif not sp:
            out.append(32); sp = True
    return out.decode('utf-8', 'replace').strip()

# (ls-tts has no spoken forms for these four: the typed words, as is; spoken4.json, written by hand, has each
# line's words as a player says them: the letters players leave out put back, "gg" and the like as said)
def spoken(code, text):
    return text

def h8(*a):
    return hashlib.sha1('\t'.join(a).encode('utf-8')).hexdigest()[:8]

# the English pack's lines (2c's part of lines.ini: no "<lang>_<nn>" native ids) and every phrase the plugin matches
isnat = lambda i: '_' in i and i.split('_')[-1].isdigit() and not i.startswith('n_')
phr = {}; taken = set()
for l in open(PACK_LINES, encoding='utf-8', errors='replace'):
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

# CORE (pack 2e, owner 2026-12-21): the core lines and the callers' calls in every native voice, in that language's own
# words: the English bot chat lines that are one of these lines (the pack's phrases, callset.json's), and the
# translation on the same place of the same section (the translations keep the English file's order; a section
# whose length differs in a language is left out there). A translation that's one of the pack's English phrases
# ("gg", "eco") is that pack line said in the language; the rest become the language's core lines "<v>_51".. (sticky
# in natreg.json "core"), the most typed translation as its words, every translation as its phrases.
CORE_IDS = ['twoa', 'oneb', 'oneleft', 'hesone', 'heslow', 'imlow', 'bombdown', 'planting', 'defusing', 'coverme', 'watchout',
            'lit', 'planted', 'rushb', 'rusha', 'fallback', 'flash', 'smoke', 'dropme', 'gg', 'wp', 'there', 'behind', 'followme',
            'push', 'rotate', 'holda', 'holdb', 'goa', 'gob', 'backup', 'eco', 'fullbuy',
            'glhf', 'dropgive', 'c_hunt', 'c_huntdown', 'c_killthem', 'c_plantit']
CS = json.load(open(W + '/callset.json', encoding='utf-8')) if os.path.exists(W + '/callset.json') else {}
core_phr = {}
for l in open(PACK_LINES, encoding='utf-8', errors='replace'):
    if '=' in l and not l.startswith(';'):
        i, r = (x.strip() for x in l.split('=', 1))
        if i in CORE_IDS:
            for p in r.split('|'):
                core_phr.setdefault(norm(p), i)
for i, c in CS.items():
    if i in CORE_IDS:
        for p in c['phrases']:
            core_phr.setdefault(p, i)

def sections_of(path):
    out = {}; sec = None
    for l in open(path, encoding='utf-8'):
        l = l.rstrip('\n')
        if l.startswith('[') and ']' in l:
            sec = l[1:l.index(']')]; out.setdefault(sec, []); continue
        if '|' in l and not l.startswith(';') and sec is not None:
            out[sec].append(l.split('|', 1)[1].strip().lstrip('@').strip())
    return out
EN = {os.path.basename(f): sections_of(f) for f in glob.glob(BC + '/botchat*.ini')}
CORE_POS = [(fn, sec, k, core_phr[norm(t)]) for fn, S in EN.items() for sec, L in S.items() for k, t in enumerate(L)
            if '{' not in t and norm(t) in core_phr]

# the bomb sites as these languages write them: Latin, Cyrillic ("заложена на б"), Kazakh's case endings ("бде тұр")
SITE = {'a', 'b', 'а', 'б', 'бе', 'бде', 'бке', 'ада', 'аға'}
# (a core line's phrases mean what its clip says: a typed "over there" doesn't play "I'm here", "nice spray" doesn't play
# "good round". Reviewed by hand per language)
OFF_PHRASE = {'gata', 'fain spray', 'хубав спрей', 'pekny spray', 'lep spray', 'tamo', 'tamo tamo', 'dobar sprej', 'geras spray',
              'ten', 'ten ten', 'tessek', 'jo spray', 'жақсы спрей', 'ана жақта', 'АНА ЖАҚТА', 'ана ана', "zo'r sprey", 'anavi', 'u yerda', 'ana ana', 'ana'}

def aligned(en, tr):
    """a translated section that lines up with the English one line for line (the files are translated whole, not line
    for line: the same count can still be in another order, as ro and sr [smalltalk] are). Its anchors, the lines kept
    in English ("gl hf", "1 shot", "lol"), sit where the English has them. A section without any is taken as it is:
    spoken8's review (OFF_PLACE) takes out what doesn't belong"""
    en_n = [norm(t) for t in en]; tr_n = [norm(t) for t in tr]
    anchors = [i for i, t in enumerate(tr_n) if t and t in en_n]
    if any(tr_n[i] != en_n[i] and en_n.count(tr_n[i]) == 1 for i in anchors):
        return False
    return True

# (a translation that sits at a core line's place but isn't that line: botchat-context.ini's sections line up with the
# English one by count, not line for line, in ro and sr: "glhf" there is a hobby line)
OFF_PLACE = {'parcarea laterala e imposibila', 'paralelno parkiranje je nemoguce'}

def core_lines(v):
    """{core id: Counter(translated raw text)} for a language variant"""
    got = collections.defaultdict(collections.Counter); cache = {}
    for fn, sec, k, cid in CORE_POS:
        p = f'{BC}/botchat/{v}/{fn}'
        if not os.path.exists(p):
            continue
        S = cache.setdefault(fn, sections_of(p))
        if len(S.get(sec, [])) != len(EN[fn][sec]) or not aligned(EN[fn][sec], S[sec]):
            continue
        t = S[sec][k]
        if t and '{' not in t and any(ch.isalnum() for ch in t) and norm(t) not in OFF_PLACE:
            got[cid][t] += 1
    return got

# the registry: seeded from pack 2d's choice (its natlines.json: own lines, and each clip's words per variant)
REG = W + '/natreg8.json'
if os.path.exists(REG):
    reg = json.load(open(REG, encoding='utf-8'))
    reg.setdefault('core', {})
else:
    reg = {'own': {}, 'pack': {}, 'core': {}}
    for lid, ph in []:
        v = {'ptbr': 'pt-BR', 'ptpt': 'pt-PT', 'zhcn': 'zh-CN', 'zhtw': 'zh-TW'}.get(lid.split('_')[0], lid.split('_')[0])
        reg['own'].setdefault(v, {})[lid] = ph[0]
changes = []
lines = []; said_by_code = {}; seen = set(); CORE_LIDS = set()
for code, variants in VARIANTS.items():
    seen = set()   # (per language: see the top)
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
        # the core lines in this language
        creg = reg['core'].setdefault(v, {}); used_c = {int(l.split('_')[1]) for l in creg.values()}
        own_norms = set(keep.values())
        for cid, cnt in sorted(core_lines(v).items()):
            phrases = []
            for t, c in cnt.most_common():
                n = norm(t)
                if n in phr:
                    # (the English pack's own phrase: that line, said this language's way)
                    if phr[n] not in said:
                        said[phr[n]] = (v, spoken(v, t))
                    continue
                if n in own_norms or n in taken or n in seen or len(n.encode('utf-8')) > 39 or n in OFF_PHRASE:
                    continue
                phrases.append(n); seen.add(n)
                # (and as the plugin's norm() has it, when that differs: "爆弾、設置！" keeps its punctuation there)
                pn = pnorm(t)
                if pn != n and pn not in seen and len(pn.encode('utf-8')) <= 39:
                    phrases.append(pn); seen.add(pn)
            if not phrases:
                continue
            lid = creg.get(cid)
            if not lid:
                k = 51
                while k in used_c:
                    k += 1
                used_c.add(k); lid = creg[cid] = f"{v.replace('-', '').lower()}_{k}"
                changes.append(f'{v} core line {lid} ({cid}): new {phrases[:3]}')
            # (its words: the most typed translation; one naming no site when the line has some that don't, so a
            # typed "plantada b" never plays "plantada a")
            site = lambda t: any(w in SITE for w in norm(t).split())
            cands = [t for t, c in cnt.most_common() if norm(t) in phrases]
            best = next((t for t in cands if not site(t)), cands[0]) if any(not site(t) for t in cands) else cands[0]
            if site(best) and len({w for t in cands for w in norm(t).split() if w in SITE}) > 1:
                # (every translation names a site and they differ: one line a site)
                phrases = [p for p in phrases if set(p.split()) & SITE == set(norm(best).split()) & SITE]
            # (a lines.ini row fits gm_botvoice's 255-byte line: the most typed phrases first, the rest left out)
            while len(f"{lid} = {'|'.join(phrases)}".encode('utf-8')) > 250 and len(phrases) > 1:
                phrases = phrases[:-1]
            if norm(best) not in phrases and pnorm(best) not in phrases:
                phrases = [norm(best)] + phrases[:-1] if phrases else [norm(best)]
            lines.append([lid, phrases]); said[lid] = (v, spoken(v, best)); CORE_LIDS.add(lid)
    said_by_code[code] = said


json.dump(reg, open(REG, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
open(W + '/natlines8.ini', 'w', encoding='utf-8').write('; pack 2g: the ro bg cs sr hr lt kk uz casts\' own lines, what bot chat types most in each language\n' +
    ''.join(f"{i} = {'|'.join(p)}\n" for i, p in lines))
json.dump({code: {lid: t for lid, (v, t) in sorted(said.items())} for code, said in said_by_code.items()}, open(W + '/said8.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print(len(lines), 'own and core lines;', {c: len(s) for c, s in said_by_code.items()}, 'lines a voice')
for c in changes:
    print('  change:', c)
