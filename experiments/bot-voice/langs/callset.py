# callset.py: pack 2e's caller calls and core lines (owner, 2026-12-21), the English part. Only lines something types:
#   - gm_scrim's buy calls (ECO / FORCE / FULL) and a Career caller's "rotate <place>" (brain ls_call_*: the nav's
#     BombsiteA/B -> "bombsite a/b"), its gg lines at the end (the pack's "gg" covers them);
#   - gm_tactics: a bot says the plan's name as its team starts it (the era books' common plans, with the books'
#     "era-style:" / "css" / "demo:" in front as typed: gm_botvoice's norm() makes "era style fake b take a");
#   - gm_botchat: [callout_spot] / [callout_spot_one] counts on a site, mid or long ("1 {place}", "2 {place}": {place}
#     is the nav place, or "a"/"b" where the nav names none), [t_gl] / [r_gl] "gl hf", [drop_give], [call_hunt],
#     [call_plant] (the rest of the core lines are in the pack already: two a, one b, one left, hes low, lit, planting,
#     defusing, planted a/b, flash/smoke out, drop me, gg wp, nice round, rush a/b, fall back, eco, full buy, rotate).
# Out (VR_W): calls.ini (lines.ini's section: "<id> = <phrase>|..."), callset.json (id, phrases, spoken), and
# jobs_calls_en.json: every line in every voice that isn't a native cast's (pack 2c's 245 and the English kid / very
# old ones), through ls-tts as evalsay.py jobs. The native casts' forms: natlines2.py (CORE).
import os, sys, json, subprocess
W = os.environ.get('VR_W', 'S:/ls-agents/voiceremake'); OLD = 'S:/ls-agents/voicelangs2'
EXE = OLD + '/ls-tts-vk-final.exe'
# id: (spoken words, typed forms as gm_botvoice's norm() has them)
CALLS = {
    # gm_scrim buys (the pack's "eco" / "fullbuy" have eco, save, force, force buy, full buy, buy, buy up)
    'ecothis': ("eco this one", ["eco this one", "eco pls", "eco plz"]),
    'letssave': ("let's save", ["lets save", "let's save"]),
    'letsforce': ("let's force", ["lets force", "let's force", "full force"]),
    'nadestoo': ("nades too", ["nades too", "buy nades too"]),
    # a Career caller's rotate
    'rotatea': ("rotate A site", ["rotate bombsite a", "rotate a", "rotate a site", "rotate to a"]),
    'rotateb': ("rotate B site", ["rotate bombsite b", "rotate b", "rotate b site", "rotate to b"]),
    # gm_tactics: the plan's name as the team starts it
    'p_fakebtakea': ("fake B, take A", ["fake b take a", "era style fake b take a", "css fake b take a"]),
    'p_fakeatakeb': ("fake A, take B", ["fake a take b", "era style fake a take b", "css fake a take b"]),
    'p_ecostacka': ("eco, stack A", ["eco stack a", "era style eco stack a"]),
    'p_ecostackb': ("eco, stack B", ["eco stack b", "era style eco stack b"]),
    'p_spread': ("spread", ["spread", "era style spread", "css spread"]),
    'p_default': ("default", ["default", "css default", "era style default"]),
    'p_aespread': ("anti-eco, spread", ["anti eco spread", "era style anti eco spread"]),
    'p_startdeep': ("anti-eco, start deep", ["anti eco start deep", "era style anti eco start deep", "start deep"]),
    'p_nadestack': ("anti-eco, nade stack", ["anti eco nade stack", "era style anti eco nade stack"]),
    'p_flashrushb': ("eco, flash rush B", ["eco flash rush b", "era style eco flash rush b"]),
    'p_collapsea': ("default, collapse A", ["default collapse a", "demo default collapse a"]),
    'p_collapseb': ("default, collapse B", ["default collapse b", "demo default collapse b"]),
    'p_pistol212': ("pistol, two one two", ["pistol 2 1 2", "era style pistol 2 1 2"]),
    # counts on a site, mid, long ([callout_spot_one] "1 {place}" / "one {place}", [callout_spot] "2 {place}")
    'onea': ("one A", ["1 a", "one a", "1 at a", "one at a", "1 bombsite a", "one bombsite a", "1 a site", "got 1 a", "i see 1 a", "careful 1 a"]),
    'twob': ("two B", ["2 b", "two b", "2 at b", "2 bombsite b", "two bombsite b", "2 b site"]),
    'threea': ("three A", ["3 a", "three a", "3 at a", "3 bombsite a", "three bombsite a"]),
    'threeb': ("three B", ["3 b", "three b", "3 at b", "3 bombsite b", "three bombsite b"]),
    'onemid': ("one mid", ["1 mid", "one mid", "1 middle", "one middle", "1 at middle", "1 at mid", "got 1 middle", "i see 1 middle"]),
    'onelong': ("one long", ["1 long", "one long", "1 long a", "one long a", "1 at long", "1 at long a"]),
    # etiquette, drops, the brain's hunt / plant calls
    'glhf': ("gl hf", ["gl hf", "glhf", "gl hf all", "glhf all", "gl gl", "gl", "hf hf", "gl hf!!"]),
    'dropgive': ("take it", ["take it", "there u go", "there you go", "catch", "take it its good", "np take it"]),
    'c_hunt': ("forget the bomb, hunt", ["forget the bomb hunt", "screw the bomb hunt", "forget the c4 go kill", "forget the plant everyone hunt"]),
    'c_huntdown': ("hunt them down", ["hunt them down", "hunt find them", "ok hunt"]),
    'c_killthem': ("just kill them", ["just kill them", "no bomb kill them all", "lol forget it just kill em"]),
    'c_plantit': ("come plant it", ["come plant it", "cmon plant", "come plant"]),
}

def norm(s):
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

def spoken(text):
    r = subprocess.run([EXE, '--spoken', 'en', text], capture_output=True, text=True, encoding='utf-8', creationflags=0x08000000)
    return r.stdout.strip() if r.returncode == 0 else text

if __name__ == '__main__':
    # (no phrase another line already has: the pack's lines.ini and botvoice-near.ini)
    taken = {}
    for l in open(W + '/pack2d/gm_botvoice/lines.ini', encoding='utf-8', errors='replace'):
        if '=' in l and not l.startswith(';'):
            i, r = (x.strip() for x in l.split('=', 1))
            for p in r.split('|'):
                taken.setdefault(norm(p), i)
    out = {}; seen = set()
    for i, (say, phr) in CALLS.items():
        ps = []
        for p in phr:
            n = norm(p)
            if n in taken:
                print('  (already the pack\'s', taken[n] + '):', n)
            elif n not in seen:
                ps.append(n); seen.add(n)
        assert ps, i
        out[i] = dict(say=say, spoken=spoken(say), phrases=ps)
    json.dump(out, open(W + '/callset.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    open(W + '/calls.ini', 'w', encoding='utf-8').write('; pack 2e: caller calls and core lines (callset.py)\n' + ''.join(f"{i} = {'|'.join(v['phrases'])}\n" for i, v in out.items()))
    # every voice that isn't a native cast's: pack 2d's non-native rows, the English age voices kept so far
    voices = [l.split()[0] for l in open(W + '/voices-all/voices.ini', encoding='utf-8') if l.strip() and not l.startswith(';') and l.split()[-1] != 'native']
    ACCEPT = {'glhf': ['gl hf', 'glhf', 'good luck have fun', 'gl', 'GL HF'], 'p_default': ['default', 'defaults']}
    jobs = [dict(id=f'{v}__{i}', set='calls', lang='en', code='en', whisper='en', voice=v, line=i, text=c['spoken'], expect=c['spoken'],
                 accept=ACCEPT.get(i, []), english_ok=True) for i, c in out.items() for v in voices]
    json.dump(dict(exe=EXE, voices=W + '/voices-all', port=51998, lsv_dir=W + '/packlines', jobs=jobs), open(W + '/jobs_calls_en.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print(len(out), 'lines x', len(voices), 'voices =', len(jobs), 'CALLSET DONE')
