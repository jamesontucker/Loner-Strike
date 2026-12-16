# mkjobs.py: the check sets for evalsay.py, from the bot chat's own lines (the listening test's 12 sections, same
# line in every language: the translations keep the English file's order) and the voices:
#   before: today's live path (the cut12 ls-tts, the plugin's old request: the voice's language name) with the
#           voices a bot of that language got (the test's A sets; ja, ko, zh-TW, fr, it, pt-PT likewise)
#   after:  this branch's ls-tts, the line's language code, three native voices per language (English: the
#           pack's English voices, to see nothing regressed)
#   cast:   every native voice, four lines of its language
#   unsup:  languages the model doesn't speak: today's voices (before) and this branch (refused, typed)
import os, sys, json, glob, re, subprocess, random, shutil
W = 'S:/ls-agents/voicelangs2'; OLD = 'S:/ls-agents/voicelangs'
BC = W + '/src/plugins/configs/gamemodes'
PACK = 'C:/Users/Jameson/AppData/Local/gg.lonerstrike.app/data/bot-voices/pack-2c/gm_botvoice'
NEW_EXE = W + '/ls-tts-vk-new.exe'; OLD_EXE = OLD + '/ls-tts-vk.exe'
SECS = [('callout', 5), ('callout_low', 2), ('bomb_planted', 3), ('r_where', 3), ('r_plan', 8), ('kill_headshot', 8), ('death_headshot', 8),
        ('nice_shot', 8), ('low_hp', 4), ('rage', 8), ('idle', 77), ('r_nice_from_human', 3)]
WCODE = {'en': 'en', 'de': 'de', 'es': 'es', 'pt-BR': 'pt', 'pt-PT': 'pt', 'fr': 'fr', 'it': 'it', 'ru': 'ru', 'zh-CN': 'zh', 'zh-TW': 'zh', 'ja': 'ja', 'ko': 'ko'}
CAST = {'de': 'de', 'es': 'es', 'pt-BR': 'pt', 'pt-PT': 'pt', 'fr': 'fr', 'it': 'it', 'ru': 'ru', 'zh-CN': 'zh', 'zh-TW': 'zh', 'ja': 'ja', 'ko': 'ko'}
UNSUP = ['pl', 'tr', 'uk', 'lv', 'cs', 'nl', 'sv', 'hu']

def sections(files):
    out = {}
    for f in files:
        sec = None
        for l in open(f, encoding='utf-8'):
            l = l.rstrip('\n'); m = re.match(r'\[(.+)\]', l)
            if m:
                sec = m.group(1); continue
            if '|' in l and not l.startswith(';'):
                out.setdefault(sec, []).append(l.split('|', 1)[1])
    return out

def fill(t, sec):
    t = t.lstrip('@').strip()
    t = t.replace('{place}', 'long a' if sec != 'r_where' else 'mid doors')
    # {a|b}: the first choice; a number choice takes 4 (as the test did)
    def ch(m):
        opts = m.group(1).split('|')
        nums = [o for o in opts if o.strip().isdigit()]
        return '4' if nums and '4' in nums else (nums[-1] if nums else opts[0])
    t = re.sub(r'\{([^{}]*\|[^{}]*)\}', ch, t)
    t = re.sub(r'\{[a-z_]+\}', '', t)
    return ' '.join(t.split())

def lines(lang):
    files = sorted(glob.glob(f'{BC}/botchat*.ini')) if lang == 'en' else sorted(glob.glob(f'{BC}/botchat/{lang}/*.ini'))
    S = sections([f for f in files if not f.endswith('style.ini')])
    return [(sec, fill(S[sec][i], sec)) for sec, i in SECS if sec in S and i < len(S[sec])]

def spoken(code, text):
    r = subprocess.run([NEW_EXE, '--spoken', code, text], capture_output=True, text=True, encoding='utf-8', creationflags=0x08000000)
    return r.stdout.strip() if r.returncode == 0 else text

# voices: a folder each for before (the test's, plus regional French/Italian voices from the pack) and after
ini = {l.split()[0]: l.split() for l in open(PACK + '/voices.ini', encoding='utf-8') if l.strip() and not l.startswith(';')}
def regional(lang, sex=None):
    return [n for n, f in ini.items() if f[3] == lang and (sex is None or f[1] == sex)]
fr_reg = sorted(regional('French', 'm'))[0]; it_reg = sorted(regional('Italian'))[0]
BEFORE = {'de': ['kai', 'mel', 'dad'], 'es': ['w8081', 'm0621', 'dad'], 'pt-BR': ['m3961', 'mel', 'dad'], 'pt-PT': ['m3961', 'mel', 'dad'],
          'ru': ['m3760', 'mel', 'm0621'], 'zh-CN': ['dad', 'mel', 'm0621'], 'zh-TW': ['dad', 'mel', 'm0621'], 'ja': ['dad', 'mel', 'm0621'],
          'ko': ['dad', 'mel', 'm0621'], 'fr': [fr_reg, 'mel', 'dad'], 'it': [it_reg, 'm0621', 'dad'], 'en': ['dad', 'mel', 'm0621']}
UNSUP_BEFORE = {l: (['m3760', 'mel'] if l == 'uk' else ['dad', 'mel']) for l in UNSUP}

def voice_dir(path, names, extra_rows=()):
    os.makedirs(path, exist_ok=True); rows = []
    for n in names:
        os.makedirs(f'{path}/{n}', exist_ok=True)
        for fn in ('voice.spk', 'voice.txt'):
            if os.path.exists(f'{PACK}/{n}/{fn}'):
                shutil.copy(f'{PACK}/{n}/{fn}', f'{path}/{n}/{fn}')
        rows.append(' '.join(ini[n][:5]))
    rows += list(extra_rows)
    open(f'{path}/voices.ini', 'w', encoding='utf-8').write('; voicelangs2 check voices\n' + '\n'.join(rows) + '\n')

before_names = sorted({v for vs in list(BEFORE.values()) + list(UNSUP_BEFORE.values()) for v in vs})
voice_dir(W + '/voices-before', before_names)

# the native cast: design.json (baked voices only) and the test's 15
D = json.load(open(W + '/design.json', encoding='utf-8')); C = json.load(open(W + '/cast.json', encoding='utf-8'))
native = {}
for code, L in C['langs'].items():
    for n in L['kept']:
        if (D.get(n) or {}).get('dropped'):
            continue
        native[n] = dict(code=code, sex=n.split('_')[1][0], age=int(re.sub(r'\D', '', n.split('_')[1])), place={'pt': 'Brazilian', 'zh': 'Chinese'}.get(code, ''), model=L['model'])
    for v in L['voices']:
        if os.path.exists(f"{W}/voices/{v['name']}/voice.spk") and not (D.get(v['name']) or {}).get('dropped'):
            native[v['name']] = dict(code=code, sex=v['sex'], age=v['age'], place=v['place'], model=L['model'])
rows = []; vid = 3001
for n in sorted(native):
    rows.append(f"{n} {native[n]['sex']} {native[n]['age']} {native[n]['model']} {vid} native"); vid += 1
after_dir = W + '/voices-after'
voice_dir(after_dir, ['dad', 'mel', 'm0621', 'm3760'], rows)
for n in native:
    os.makedirs(f'{after_dir}/{n}', exist_ok=True)
    for fn in ('voice.spk', 'voice.txt'):
        shutil.copy(f'{W}/voices/{n}/{fn}', f'{after_dir}/{n}/{fn}')

def three(lang):
    """three native voices for the comparison: the test's B voices where there are, else 2 men and a woman
    (pt-PT and zh-TW: people from Portugal and Taiwan of the shared cast first)"""
    c = CAST[lang]; kept = C['langs'][c]['kept']
    if lang in ('de', 'es', 'pt-BR', 'ru', 'zh-CN') and all(k in native for k in kept):
        return kept
    want = {'pt-PT': 'Portuguese', 'zh-TW': 'Taiwanese'}.get(lang)
    pool = [n for n, v in native.items() if v['code'] == c]
    pool.sort(key=lambda n: (want is not None and native[n]['place'] != want, n))
    men = [n for n in pool if native[n]['sex'] == 'm']; women = [n for n in pool if native[n]['sex'] == 'f']
    rnd = random.Random(lang)
    if not want:
        rnd.shuffle(men); rnd.shuffle(women)
    return men[:2] + women[:1]

sets = {'before': [], 'after': [], 'cast': [], 'unsup_before': [], 'unsup_after': []}
for lang in ['en'] + list(CAST):
    L = lines(lang)
    for li, (sec, text) in enumerate(L):
        for v in BEFORE[lang]:
            sets['before'].append(dict(id=f'{lang}_{li:02d}_A_{v}', set='before', lang=lang, sec=sec, code=ini[v][3], whisper=WCODE[lang], voice=v, text=text, expect=text))
        for v in (['dad', 'mel', 'm0621'] if lang == 'en' else three(lang)):
            sets['after'].append(dict(id=f'{lang}_{li:02d}_B_{v}', set='after', lang=lang, sec=sec, code=lang, whisper=WCODE[lang], voice=v, text=text, expect=spoken(lang, text)))
# every native voice: four lines of its language (pt and zh: the variant of where the voice's person is from)
for n, v in sorted(native.items()):
    lang = {'pt': 'pt-PT' if v['place'] == 'Portuguese' else 'pt-BR', 'zh': 'zh-TW' if v['place'] == 'Taiwanese' else 'zh-CN'}.get(v['code'], v['code'])
    L = lines(lang)
    for li in (4, 5, 7, 10):
        sec, text = L[li]
        sets['cast'].append(dict(id=f'{lang}_{li:02d}_N_{n}', set='cast', lang=lang, sec=sec, code=lang, whisper=WCODE[lang], voice=n, text=text, expect=spoken(lang, text)))
for lang in UNSUP:
    L = lines(lang)
    for li in (0, 2, 4, 5, 8, 10):
        sec, text = L[li]
        for v in UNSUP_BEFORE[lang]:
            sets['unsup_before'].append(dict(id=f'{lang}_{li:02d}_A_{v}', set='unsup_before', lang=lang, sec=sec, code=ini[v][3], whisper=lang, voice=v, text=text, expect=text))
            sets['unsup_after'].append(dict(id=f'{lang}_{li:02d}_B_{v}', set='unsup_after', lang=lang, sec=sec, code=lang, whisper=lang, voice=v, text=text, expect=text))
for k, jobs in sets.items():
    before = k in ('before', 'unsup_before')
    json.dump(dict(exe=OLD_EXE if before else NEW_EXE, voices=W + ('/voices-before' if before else '/voices-after'), port=51992 if before else 51993, jobs=jobs),
              open(f'{W}/jobs_{k}.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print(k, len(jobs), 'jobs')
print(len(native), 'native voices')
