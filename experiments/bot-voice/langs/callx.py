# callx.py: which spelling makes an English callout understandable inside another language (README bug 3:
# "long a" heard as "longa", "лонг", "浪诶"; "re low" as "reloj"). Each candidate is said by this branch's
# ls-tts told the line's language, by several voices, and Whisper (told that language) says what it heard;
# a candidate wins by how often the place is heard as the place. Writes jobs_callx.json for evalsay.py;
# `callx.py score <results>` prints the table.
import sys, json, re, os
W = 'S:/ls-agents/voicelangs2'
# the line each language says the place in (its bot chat's own callout and "where?" answer), and its "low" line
FRAME = {
 'de': ('vorsicht {p}', '{p}, hab sie laufen sehen', 'ganz {low}'),
 'es': ('ojo {p}', '{p}, los vi pasar', 'está re {low}'),
 'pt-BR': ('cuidado {p}', '{p}, vi passando', 'tá muito {low}'),
 'fr': ('attention {p}', '{p}, je les ai vus passer', 'il est {low}'),
 'it': ('occhio {p}', '{p}, li ho visti passare', 'è {low}'),
 'ru': ('аккуратно {p}', '{p}, видел как шли', 'совсем {low}'),
 'zh-CN': ('小心 {p}', '{p} 看见他们走过去', '他{low}了'),
 'ja': ('{p} 注意', '{p} 歩いてるの見た', 'もう{low}'),
 'ko': ('{p} 조심', '{p} 지나가는거 봄', '완전 {low}'),
}
# candidates: the place as written, and as each language's players would spell it
PLACES = ['long a', 'mid doors', 'b', 'ct spawn', 'short', 'tunnels']
CAND = {
 'de': {'long a': ['long a', 'Long A', 'Long-A', 'Lonk A'], 'mid doors': ['mid doors', 'Mid Doors', 'Mitt Dohrs'], 'b': ['b', 'B', 'Be'],
        'ct spawn': ['ct spawn', 'CT Spawn', 'CT-Spawn', 'Ce Te Spawn'], 'short': ['short', 'Schort'], 'tunnels': ['tunnels', 'Tunnels', 'Tannels'], 'low': ['low', 'Low', 'lou']},
 'es': {'long a': ['long a', 'long A', 'Long A', 'lon A'], 'mid doors': ['mid doors', 'Mid Doors', 'mid dors'], 'b': ['b', 'B', 'be'],
        'ct spawn': ['ct spawn', 'CT spawn', 'ce te espaun'], 'short': ['short', 'chort'], 'tunnels': ['tunnels', 'tanels'], 'low': ['low', 'lou', 'lóu']},
 'pt-BR': {'long a': ['long a', 'long A', 'lóngui A', 'longue A'], 'mid doors': ['mid doors', 'Mid Doors', 'mid dórs'], 'b': ['b', 'B', 'bê'],
        'ct spawn': ['ct spawn', 'CT spawn', 'cê tê spáun'], 'short': ['short', 'xórt'], 'tunnels': ['tunnels', 'tânels'], 'low': ['low', 'lôu', 'lou']},
 'fr': {'long a': ['long a', 'long A', 'longue A', 'Long A'], 'mid doors': ['mid doors', 'Mid Doors', 'mide dors'], 'b': ['b', 'B', 'bé'],
        'ct spawn': ['ct spawn', 'CT spawn', 'cé té spawn'], 'short': ['short', 'chorte'], 'tunnels': ['tunnels', 'teunnels'], 'low': ['low', 'lo', 'lau']},
 'it': {'long a': ['long a', 'long A', 'Long A', 'longh A'], 'mid doors': ['mid doors', 'Mid Doors', 'mid dors'], 'b': ['b', 'B', 'bi'],
        'ct spawn': ['ct spawn', 'CT spawn', 'ci ti spaun'], 'short': ['short', 'sciort'], 'tunnels': ['tunnels', 'tannels'], 'low': ['low', 'lou', 'lo']},
 'ru': {'long a': ['long a', 'лонг А', 'лонг эй', 'лонг а'], 'mid doors': ['mid doors', 'мид дорс', 'мид доорс'], 'b': ['b', 'Б', 'бэ'],
        'ct spawn': ['ct spawn', 'кт спавн', 'кэ тэ спавн'], 'short': ['short', 'шорт'], 'tunnels': ['tunnels', 'тоннели', 'таннелс'], 'low': ['лоу', 'low', 'лоу хп']},
 'zh-CN': {'long a': ['long a', 'long A', 'A大', 'A长'], 'mid doors': ['mid doors', '中门', '中路门'], 'b': ['b', 'B', 'B点'],
        'ct spawn': ['ct spawn', 'CT spawn', '警家'], 'short': ['short', 'A小'], 'tunnels': ['tunnels', 'B洞', '地道'], 'low': ['残血', 'low', '残']},
 'ja': {'long a': ['long a', 'long A', 'ロングA', 'ロング エー'], 'mid doors': ['mid doors', 'ミッドドア', 'ミッド ドアーズ'], 'b': ['b', 'B', 'ビー'],
        'ct spawn': ['ct spawn', 'CTスポーン', 'シーティー スポーン'], 'short': ['short', 'ショート'], 'tunnels': ['tunnels', 'トンネル'], 'low': ['瀕死', 'low', 'ロー']},
 'ko': {'long a': ['long a', 'long A', '롱A', '롱 에이'], 'mid doors': ['mid doors', '미드 도어', '미드 문'], 'b': ['b', 'B', '비'],
        'ct spawn': ['ct spawn', 'CT 스폰', '씨티 스폰'], 'short': ['short', '숏'], 'tunnels': ['tunnels', '터널'], 'low': ['피 없음', 'low', '로우']},
}
# what Whisper writes when it heard the place (any script)
HEARD = {
 'long a': r'(long|lonk|lon|лонг|ロング|롱)\W*(a|а|эй|ей|エー|에이|ア)\b|a\s*大|a\s*长|a\s*長|長\s*a|长\s*a',
 'mid doors': r'(mid|mit|мид|ミッド|ミット|미드)\W*(door|dor|doh|дор|орс|ドア|도어|도워|문)|中\s*门|中\s*門|中路门',
 'b': r'(^|\W)(b|б|бэ|be|bé|bê|bi|ビー|비)(\W|$|点|點)',
 'ct spawn': r'(ct|c\W*t|кт|кэ\W*тэ|кэтэ|ce\W*te|cé\W*té|cê\W*tê|ci\W*ti|citti|シーティー|シティ|씨티|시티)\W*(spawn|spaun|спавн|スポーン|スポン|스폰|espaun|spáun)|spawn\W*(de\W*)?ct|警家',
 'short': r'short|schort|chort|xórt|chorte|sciort|шорт|ショート|숏|a\s*小',
 'tunnels': r'tunel|tunnel|tannel|tanel|tânel|teunnel|тоннел|таннел|танел|トンネル|とんねる|터널|b\s*洞|地道',
 'low': r'\blow|\blou|\blóu|\blôu|\blau\b|лоу|ロー|로우|残血|瀕死|피\s*없',
}
WCODE = {'de': 'de', 'es': 'es', 'pt-BR': 'pt', 'fr': 'fr', 'it': 'it', 'ru': 'ru', 'zh-CN': 'zh', 'ja': 'ja', 'ko': 'ko'}
VOICES = ['dad', 'mel']
NATIVE = {'de': ['de_m24'], 'es': ['es_m23'], 'pt-BR': ['pt_m22'], 'ru': ['ru_m22'], 'zh-CN': ['zh_m22']}

def jobs():
    out = []
    for lang, fr in FRAME.items():
        for place, cands in CAND[lang].items():
            frames = [fr[2]] if place == 'low' else [fr[0], fr[1]] if place in ('long a', 'mid doors') else [fr[0]]
            for ci, c in enumerate(cands):
                for fi, f in enumerate(frames):
                    text = f.replace('{low}', c) if place == 'low' else f.replace('{p}', c)
                    for v in VOICES + NATIVE.get(lang, []):
                        out.append(dict(id=f'x_{lang}_{place.replace(" ", "")}_{ci}_{fi}_{v}', set='callx', lang=lang, place=place, cand=c, code=lang,
                                        whisper=WCODE[lang], voice=v, text=text, expect=text, tries=1))
    return out

if __name__ == '__main__' and not (len(sys.argv) > 1 and sys.argv[1] == 'round2'):
    if len(sys.argv) > 2 and sys.argv[1] == 'score':
        R = json.load(open(sys.argv[2], encoding='utf-8'))
        tab = {}
        for r in R.values():
            if r.get('set') != 'callx':
                continue
            heard = ' '.join(t.get('heard', '') for t in r['tries'][:1]).lower()
            ok = bool(re.search(HEARD[r['place']], heard, re.I))
            k = (r['lang'], r['place'], r['cand']); a = tab.setdefault(k, [0, 0, []]); a[0] += ok; a[1] += 1
            if not ok:
                a[2].append(heard[:40])
        for (lang, place, cand), (ok, n, bad) in sorted(tab.items()):
            print(f'{lang:6} {place:10} {cand:16} {ok}/{n}  ' + ' | '.join(bad[:3]))
    else:
        J = jobs()
        json.dump(dict(exe=W + '/ls-tts-vk-new.exe', voices=W + '/voices-after', port=51994, jobs=J), open(W + '/jobs_callx.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
        print(len(J), 'jobs')

# round 2: the ones round 1 left open (Spanish "re low" still "reloj"; Italian low; ct spawn in fr/it/es/ru/de)
CAND2 = {
 'es': {'low': ['low', 're, low', 're-low', 're LOW', 'muy low'], 'ct spawn': ['CT spawn', 'C T spawn', 'spawn de CT', 'ce-te spawn']},
 'it': {'low': ['low', 'LOW', 'lowissimo', 'lou'], 'ct spawn': ['CT spawn', 'C T spawn', 'ci-ti spawn']},
 'fr': {'ct spawn': ['CT spawn', 'C T spawn', 'spawn CT', 'cé-té spawn'], 'b': ['B', 'bé', 'le B']},
 'ru': {'ct spawn': ['кэтэ спавн', 'КТ спавн', 'кт-спавн', 'кэ-тэ спавн']},
 'de': {'ct spawn': ['CT-Spawn', 'C T Spawn', 'Ze-Te-Spawn'], 'mid doors': ['mid doors', 'Mid-Doors', 'Mid Doors']},
}
FRAME2 = dict(FRAME, it=('occhio {p}', '{p}, li ho visti passare', 'è {low} ormai'), es=('ojo {p}', '{p}, los vi pasar', 'está re {low}'))
FRAME2['es'] = ('ojo {p}', '{p}, los vi pasar', 'está {low}')
def jobs2():
    out = []
    for lang, places in CAND2.items():
        fr = FRAME2[lang]
        for place, cands in places.items():
            for ci, c in enumerate(cands):
                text = fr[2].replace('{low}', c) if place == 'low' else fr[0].replace('{p}', c)
                for v in VOICES + NATIVE.get(lang, []) + (['mel'] if lang not in NATIVE else []):
                    out.append(dict(id=f'y_{lang}_{place.replace(" ", "")}_{ci}_{v}', set='callx', lang=lang, place=place, cand=c, code=lang, whisper=WCODE[lang], voice=v, text=text, expect=text, tries=1))
    return out
if __name__ == '__main__' and len(sys.argv) > 1 and sys.argv[1] == 'round2':
    J = jobs2()
    json.dump(dict(exe=W + '/ls-tts-vk-new.exe', voices=W + '/voices-after', port=51994, jobs=J), open(W + '/jobs_callx2.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print(len(J), 'jobs')
