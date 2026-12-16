# mkpage.py <out folder>: the listening page for the native casts (like the listening test's): per language the
# final cast (each voice's reference description and a line it said live) and the 12 test lines before (today's
# path) and after (this branch), the numbers, and what the languages the model doesn't speak sounded like.
import os, sys, json, html, subprocess, re, collections, statistics
sys.path.insert(0, 'S:/ls-agents/voicelangs2')
W = 'S:/ls-agents/voicelangs2'; OUT = sys.argv[1]; AUD = OUT + '/audio'
os.makedirs(AUD, exist_ok=True)
FF = 'C:/ffmpeg/bin/ffmpeg.exe'
def load(n):
    p = f'{W}/{n}'
    return json.load(open(p, encoding='utf-8')) if os.path.exists(p) else {}
B, A, CST, UB = load('res_before.json'), load('res_after.json'), load('res_cast.json'), load('res_unsup_before.json')
C = load('cast.json'); D = load('design.json'); OLD = json.load(open('S:/ls-agents/voicelangs/design.json', encoding='utf-8'))
NAMES = {'de': 'German', 'es': 'Spanish', 'fr': 'French', 'it': 'Italian', 'ja': 'Japanese', 'ko': 'Korean', 'pt-BR': 'Portuguese (Brazil)', 'pt-PT': 'Portuguese (Portugal)',
         'ru': 'Russian', 'zh-CN': 'Chinese (simplified)', 'zh-TW': 'Chinese (traditional)', 'en': 'English (check that nothing regressed)',
         'pl': 'Polish', 'tr': 'Turkish', 'uk': 'Ukrainian', 'lv': 'Latvian', 'cs': 'Czech', 'nl': 'Dutch', 'sv': 'Swedish', 'hu': 'Hungarian'}
CASTOF = {'de': 'de', 'es': 'es', 'fr': 'fr', 'it': 'it', 'ja': 'ja', 'ko': 'ko', 'pt-BR': 'pt', 'pt-PT': 'pt', 'ru': 'ru', 'zh-CN': 'zh', 'zh-TW': 'zh'}
ORDER = ['de', 'es', 'fr', 'it', 'ja', 'ko', 'pt-BR', 'pt-PT', 'ru', 'zh-CN', 'zh-TW', 'en']
GLOSS = {'callout': 'careful, long A', 'callout_low': "(he's) really low", 'bomb_planted': 'sit on it, guys', 'r_where': 'mid doors, saw them go (reply to "where?")',
         'r_plan': 'we always die there (reply to a plan)', 'kill_headshot': 'the old aim is still there', 'death_headshot': "didn't need that head anyway",
         'nice_shot': 'good shot, keep your crosshair up', 'low_hp': 'come on, 4 hp', 'rage': 'an outburst (swearing kept)', 'idle': 'server is dead tonight',
         'r_nice_from_human': 'thanks (reply to the player\'s "nice")'}
def mp3(src, name):
    dst = f'{AUD}/{name}.mp3'
    if not os.path.exists(dst) and os.path.exists(src):
        subprocess.run([FF, '-v', 'error', '-y', '-i', src, '-ar', '24000', '-ac', '1', '-b:a', '64k', dst], creationflags=0x08000000)
    return f'audio/{name}.mp3' if os.path.exists(dst) else None
def clip(r, setname):
    if not r or not r.get('final'):
        why = (r['tries'][0].get('why') if r and r.get('tries') else 'not made')
        return f"<div class='clip bad'><b>{html.escape(r['voice'] if r else '')}</b><div class=flag>{html.escape(why or '')}</div></div>"
    src = f"{W}/out/res_{setname}/{r['id']}.ogg"; a = mp3(src, r['id'])
    t = [x for x in r['tries'] if x.get('file') == r['final']][0]
    flag = '' if r['ok'] else f"<div class=flag>flag: {html.escape(t.get('why', ''))}</div>"
    return (f"<div class='clip{'' if r['ok'] else ' bad'}'><b>{html.escape(r['voice'])}</b> <span class=m>{r['first_ms']} ms, {len(r['tries'])} tr{'y' if len(r['tries']) == 1 else 'ies'}</span>"
            f"<audio controls preload=none src='{a}'></audio><div class=m>heard ({t.get('lang_heard')}): {html.escape(t.get('heard', ''))}</div>{flag}</div>")
def p90(xs):
    xs = sorted(xs); return xs[min(len(xs) - 1, int(round(0.9 * (len(xs) - 1))))] if xs else 0
def row(R, lang):
    rs = [r for r in R.values() if r['lang'] == lang]
    ms = [r['first_ms'] for r in rs if r.get('first_ms') and r['tries'][0].get('file')]
    return f"{sum(1 for r in rs if r.get('ok'))}/{len(rs)}", sum(r.get('refused', 0) for r in rs), (round(statistics.median(ms)) if ms else 0), p90(ms)
h = []
h.append("""<!doctype html><html lang=en><head><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1"><title>Bot voices: native casts</title><style>
:root{--bg:#fafaf8;--fg:#1d1d1b;--mut:#6b6b66;--card:#fff;--line:#e2e1dc;--bad:#b3261e;--badbg:#fdeceb;--acc:#2f5d8a}
@media (prefers-color-scheme:dark){:root{--bg:#161615;--fg:#e9e8e3;--mut:#9a9993;--card:#20201e;--line:#34332f;--bad:#ff8a80;--badbg:#3a1f1d;--acc:#8ab4e0}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:15px/1.45 -apple-system,system-ui,sans-serif}
main{max-width:1180px;margin:0 auto;padding:20px 16px 60px}h1{margin:0 0 6px;font-size:24px}h2{margin:36px 0 10px;padding-top:10px;border-top:2px solid var(--line)}
h3{margin:22px 0 8px}a{color:var(--acc)}.intro{color:var(--mut);max-width:860px}.line{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:12px;margin:10px 0}
.txt{font-size:17px;font-weight:600}.sec{font-size:12px;color:var(--mut);margin-left:6px;font-family:ui-monospace,monospace}.g{color:var(--mut);font-style:italic}
.ab{display:grid;grid-template-columns:1fr 1fr;gap:14px}.cast{display:grid;grid-template-columns:repeat(auto-fill,minmax(260px,1fr));gap:10px}
.clip{padding:6px 0;border-top:1px dashed var(--line)}.clip audio{width:100%;height:34px;margin:3px 0}.m{color:var(--mut);font-size:12.5px}
.bad{background:var(--badbg);border-radius:6px;padding:6px}.flag{color:var(--bad);font-size:12.5px;font-weight:600}table{border-collapse:collapse;margin:8px 0}
td,th{border:1px solid var(--line);padding:4px 8px;text-align:right}td:first-child,th:first-child{text-align:left}nav{position:sticky;top:0;background:var(--bg);padding:8px 0;border-bottom:1px solid var(--line);z-index:1}
details{margin:6px 0 12px}@media (max-width:760px){.ab{grid-template-columns:1fr}}
</style></head><body><main><h1>Bot voices: native casts (pack 2d)</h1>""")
h.append("<p class=intro>Every clip here was made by ls-tts itself, the way a live line is made in a game: one SAY request per line, 2 takes, 4 s wait, on the RTX 2080 Ti, "
         "and what you hear is the game's own voice packets. <b>Before</b> is today's path (the cut12 ls-tts, the voices a bot of that language gets today, the plugin's old request). "
         "<b>After</b> is this branch: the bot's native voice, the line's language as bot chat wrote it, text-speak said in full and English place names spelled the way that language's players say them. "
         "Each clip was checked by Whisper (multilingual small, told the language); a failed clip was asked for again, up to 4 tries, and the best take is shown. Red: still flagged. "
         "All voices are invented (no real person).</p>")
h.append('<nav>' + ' · '.join(f"<a href='#{k}'>{NAMES[k].split(' (')[0] if k != 'en' else 'English'}{' (' + k[-2:] + ')' if k[:2] in ('pt', 'zh') else ''}</a>" for k in ORDER) + " · <a href='#unspoken'>Other languages</a></nav>")
h.append("<h2 id=numbers>Numbers</h2><table><tr><th>Language</th><th>Before clean</th><th>refused takes</th><th>median ms</th><th>p90 ms</th><th>After clean</th><th>refused takes</th><th>median ms</th><th>p90 ms</th></tr>")
for k in ORDER:
    b, a = row(B, k), row(A, k)
    h.append(f"<tr><td>{NAMES[k]}</td><td>{b[0]}</td><td>{b[1]}</td><td>{b[2]}</td><td>{b[3]}</td><td>{a[0]}</td><td>{a[1]}</td><td>{a[2]}</td><td>{a[3]}</td></tr>")
h.append("</table>")
for k in ORDER:
    h.append(f"<h2 id='{k}'>{NAMES[k]}</h2>")
    if k in CASTOF:
        code = CASTOF[k]
        if k not in ('pt-PT', 'zh-TW'):
            vs = sorted({r['voice'] for r in CST.values() if r['voice'].startswith(code + '_')}, key=lambda n: (n.split('_')[1][0], int(re.sub(r'\D', '', n.split('_')[1]) or 0)))
            if vs:
                h.append(f"<h3>The cast: {len(vs)} voices</h3><details><summary>each voice saying one line live (and how it was described)</summary><div class=cast>")
                for v in vs:
                    rs = [r for r in CST.values() if r['voice'] == v]
                    r = next((x for x in rs if x.get('ok')), rs[0])
                    d = D.get(v) or OLD.get(v) or {}
                    desc = d.get('desc', '')
                    h.append(f"<div>{clip(r, 'cast')}<div class=m>{html.escape(desc[:200])}</div></div>")
                h.append("</div></details>")
    lines = collections.OrderedDict()
    for r in list(B.values()) + list(A.values()):
        if r['lang'] == k:
            li = int(r['id'].split('_')[1]); lines.setdefault(li, (r['sec'], r['text'], r.get('expect')))
    for li, (sec, text, _) in sorted(lines.items()):
        after = [r for r in A.values() if r['lang'] == k and int(r['id'].split('_')[1]) == li]
        before = [r for r in B.values() if r['lang'] == k and int(r['id'].split('_')[1]) == li]
        said = after[0]['expect'] if after and after[0]['expect'] != text else ''
        h.append(f"<div class=line><div><span class=txt>{html.escape(text)}</span><span class=sec>{sec}</span></div><div class=g>{html.escape(GLOSS.get(sec, ''))}"
                 f"{(' · said as: ' + html.escape(said)) if said else ''}</div><div class=ab><div><b>Before</b>{''.join(clip(r, 'before') for r in before)}</div>"
                 f"<div><b>After</b>{''.join(clip(r, 'after') for r in after)}</div></div></div>")
h.append("<h2 id=unspoken>Languages the voice model doesn't speak</h2><p class=intro>Today a bot that chats in one of these may say a live line in an English voice (Ukrainian: a Russian one), "
         "and the model reads it as best it can. Below is what that sounds like. With this branch those lines are typed: ls-tts answers \"bots don't speak … aloud\" and gm_botvoice never asks it.</p>")
for k in sorted({r['lang'] for r in UB.values()}):
    rs = sorted([r for r in UB.values() if r['lang'] == k], key=lambda r: r['id'])
    h.append(f"<h3>{NAMES.get(k, k)}</h3>")
    for r in rs[:4]:
        h.append(f"<div class=line><span class=txt>{html.escape(r['text'])}</span>{clip(r, 'unsup_before')}</div>")
h.append("</main></body></html>")
open(OUT + '/index.html', 'w', encoding='utf-8').write('\n'.join(h))
print('page written', OUT, len(os.listdir(AUD)), 'clips')
