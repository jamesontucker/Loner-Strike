# castspec8.py -> cast8.json: the native casts pack 2g adds, for the eight speech-to-text languages added in 2.0.1 that the
# voice model (Qwen3-TTS) doesn't speak: Romanian, Bulgarian, Czech, Serbian, Croatian, Lithuanian, Kazakh, Uzbek. The same
# voices as castspec4.py's (its notes follow), in these languages; ids from 5401 (2f's end at 5341).
# How they're made (v8vc.py): the voice is VoxCPM2's design from the description (saying Russian: only its timbre is used),
# the words a free voice's in the language (Piper, NeonGecko's Common Voice VITS; Uzbek: a Chatterbox LoRA cloning the
# designed voice), turned into the designed voice by Chatterbox's voice conversion. voices8/README.md has the sources.
# (castspec4.py's notes)
# castspec4.py -> cast4.json: the native casts pack 2f adds, for the four speech-to-text languages the voice model
# (Qwen3-TTS) doesn't speak: Latvian, Polish, Turkish, Ukrainian. Sized like castspec.py's one-place casts (15 men,
# 11 women) plus castspec_ages.py's 2.0 age groups (boys 12-15 with voices breaking at 13-14, girls 12-15, very old
# men and women): 42 a language. Every voice is invented: a plain description of a voice (sex, an age, where the
# accent is from, pitch, timbre, delivery, pace), no real person, no names, no cloning of anyone.
# How they're made (voices4.py): Polish and Turkish with VoxCPM2's voice design in the language itself, then each
# line cloned from that voice's own designed reference; Latvian and Ukrainian (no open model with a free license
# speaks them with a designed voice) by Piper's CC0 Latvian and Ukrainian voices, turned into the designed voice by
# Chatterbox's voice conversion, so the words and accent are native and the voice is the invented one.
import json, random, sys
sys.path.insert(0, '.')
from castspec import MEN, WOMEN, EN_PITCH, EN_TIMBRE, EN_PACE, traits

KID_M = [(12, 'pre'), (13, 'pre'), (13, 'crack'), (14, 'crack'), (15, 'settling')]
KID_F = [(12, 'girl'), (13, 'girl'), (14, 'gunsteady'), (15, 'girl')]
OLD_M = [76, 80, 84, 88]
OLD_F = [77, 82, 87]
ID0 = {'ro': 5401, 'bg': 5501, 'cs': 5601, 'sr': 5701, 'hr': 5801, 'lt': 5901, 'kk': 6001, 'uz': 6101, 'hu': 6201}
L = {
 'ro': dict(name='Romanian', whisper='ro', places=['Romanian from Bucharest', 'Romanian', 'Romanian from Cluj', 'Romanian from Iași', 'Romanian from Timișoara'], how='piper-vc'),
 'bg': dict(name='Bulgarian', whisper='bg', places=['Bulgarian from Sofia', 'Bulgarian', 'Bulgarian from Plovdiv', 'Bulgarian from Varna'], how='piper-vc'),
 'cs': dict(name='Czech', whisper='cs', places=['Czech from Prague', 'Czech', 'Czech from Brno', 'Czech from Ostrava'], how='piper-vc'),
 'sr': dict(name='Serbian', whisper='sr', places=['Serbian from Belgrade', 'Serbian', 'Serbian from Novi Sad', 'Serbian from Niš'], how='vits-vc'),
 'hr': dict(name='Croatian', whisper='hr', places=['Croatian from Zagreb', 'Croatian', 'Croatian from Split', 'Croatian from Rijeka'], how='vits-vc'),
 'lt': dict(name='Lithuanian', whisper='lt', places=['Lithuanian from Vilnius', 'Lithuanian', 'Lithuanian from Kaunas', 'Lithuanian from Klaipėda'], how='vits-vc'),
 'kk': dict(name='Kazakh', whisper='kk', places=['Kazakh from Almaty', 'Kazakh', 'Kazakh from Astana', 'Kazakh from Shymkent'], how='piper-vc'),
 'uz': dict(name='Uzbek', whisper='uz', places=['Uzbek from Tashkent', 'Uzbek', 'Uzbek from Samarkand', 'Uzbek from Fergana'], how='uzcb'),
 # (Hungarian: added 2026-12-25, the owner's 2.0.1 AI languages)
 'hu': dict(name='Hungarian', whisper='hu', places=['Hungarian from Budapest', 'Hungarian', 'Hungarian from Debrecen', 'Hungarian from Szeged', 'Hungarian from Pécs'], how='piper-vc'),
}
KIDQ = {'pre': "a young teen's voice that hasn't broken yet: light, medium-high pitch, clear",
        'crack': 'his voice is breaking: mostly light, at a medium pitch, now and then it drops lower or cracks upward in the middle of a word',
        'settling': "his voice has nearly broken: lower than a child's but still a little light and thin",
        'girl': "a young teen girl's voice: light and clear, medium-high pitch",
        'gunsteady': "a young teen girl's voice: light, medium-high pitch, a little unsteady"}
KID_DELIVERY = ['eager, keen', 'quiet, a little shy', 'steady and sure of itself', 'bright and chatty', 'flat, a little bored-sounding']
OLD_Q = {'m': [('thin and slightly shaky', 'cheerful', 'slow', 'medium-low'), ('rough and gravelly', 'gruff, dry', 'relaxed', 'low'),
               ('still clear and firm for his age', 'calm and measured', 'medium', 'medium-low'), ('creaky and dry', 'slow and deliberate', 'slow', 'low')],
         'f': [('thin and slightly shaky', 'cheerful', 'slow', 'medium'), ('still clear and firm for her age', 'calm and measured', 'medium', 'medium-low'),
               ('creaky and dry', 'gruff, dry', 'relaxed', 'medium-low')]}
HEADSET = 'Casual, talking to friends on a cheap headset microphone in an online game.'

def main(out):
    cast = {'langs': {}}
    for code, c in L.items():
        voices = []; vid = ID0[code]; j = 0
        def add(name, sex, age, group, kind, en):
            nonlocal vid, j
            voices.append(dict(name=name, sex=sex, age=age, group=group, kind=kind, place=c['places'][j % len(c['places'])], en=en, id=vid))
            vid += 1; j += 1
        names = set()
        def uniq(n):
            for suf in ['', 'b', 'c', 'd']:
                if n + suf not in names:
                    names.add(n + suf); return n + suf
        for sex, ages in (('m', MEN), ('f', WOMEN)):
            for age in ages:
                name = uniq(f'{code}_{sex}{age}'); rng = random.Random(name)
                pitch, timbre, pace, tired = traits(rng, sex, age)
                place = c['places'][j % len(c['places'])]
                en = (f"A {'man' if sex == 'm' else 'woman'}, about {age} years old, {place}, speaking {c['name']} natively. "
                      f"{EN_PITCH[pitch]}, {EN_TIMBRE[timbre]} voice. {EN_PACE[pace]}{', a little tired' if tired else ''}. {HEADSET}")
                add(name, sex, age, 'cast', 'adult', en)
        for k, (age, kind) in enumerate(KID_M):
            name = uniq(f'{code}_km{age}'); place = c['places'][j % len(c['places'])]
            en = f"A boy, about {age} years old, {place}, speaking {c['name']} natively. {KIDQ[kind][0].upper() + KIDQ[kind][1:]}. {KID_DELIVERY[k].capitalize()}. {HEADSET}"
            add(name, 'm', age, 'kid', kind, en)
        for k, (age, kind) in enumerate(KID_F):
            name = uniq(f'{code}_kf{age}'); place = c['places'][j % len(c['places'])]
            en = f"A girl, about {age} years old, {place}, speaking {c['name']} natively. {KIDQ[kind][0].upper() + KIDQ[kind][1:]}. {KID_DELIVERY[(k + 2) % 5].capitalize()}. {HEADSET}"
            add(name, 'f', age, 'kid', kind, en)
        for sex, ages in (('m', OLD_M), ('f', OLD_F)):
            for k, age in enumerate(ages):
                q, d, pace, pitch = OLD_Q[sex][k]; name = uniq(f'{code}_o{sex}{age}'); place = c['places'][j % len(c['places'])]
                en = (f"A very old {'man' if sex == 'm' else 'woman'}, about {age} years old, {place}, speaking {c['name']} natively. "
                      f"{pitch.capitalize()} pitch, {q} voice. {d.capitalize()}, {pace} pace. Playing an online game with his grandchildren's friends on a headset microphone."
                      .replace("his grandchildren", "his grandchildren" if sex == 'm' else "her grandchildren"))
                add(name, sex, age, 'old', 'old' + sex, en)
        # the order they're made in (the deadline may cut a cast short: whoever is done ships): the sexes and age groups
        # mixed from the start
        P = ['m27', 'f24', 'km14', 'om80', 'm21', 'f30', 'm35', 'kf13', 'm19', 'f43', 'of82', 'm46', 'km12', 'f18', 'm25', 'kf15',
             'm56', 'om88', 'f34', 'm42', 'km13b', 'f21', 'm17', 'of77', 'm29', 'kf12', 'f27', 'm51', 'om76', 'm23', 'f38', 'km13',
             'kf14', 'm32', 'f48', 'om84', 'm38', 'f54', 'km15', 'of87', 'm33', 'f29']
        rank = {f'{code}_{k}': i for i, k in enumerate(P)}
        for v in voices:
            v['prio'] = rank.get(v['name'], 99)
        assert len({v['prio'] for v in voices}) == len(voices), [v['name'] for v in voices if v['prio'] == 99]
        cast['langs'][code] = dict(name=c['name'], whisper=c['whisper'], how=c['how'], voices=voices)
    json.dump(cast, open(out, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print({k: len(v['voices']) for k, v in cast['langs'].items()})

if __name__ == '__main__':
    main(sys.argv[1] if len(sys.argv) > 1 else 'cast8.json')
