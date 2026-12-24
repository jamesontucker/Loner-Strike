# orders8.py <out dir>: short spoken orders for the voice-to-text check in the eight 2.0.1 languages (docs/notes/
# VOICE-LANGUAGES.md's 12 lines, as players say them in each language), said by the free voices pack 2g's words come
# from (no voice conversion: the source voices as they are), two voices or two paces a language, on the processor (the nv
# venv). Uzbek has no processor voice: its pack clips are its short-line check. Out: <out>/<code>/<n>.wav, refs.json.
import os, sys, io, wave, json
import numpy as np, soundfile as sf
W = os.environ.get('V8_W', 'F:/ls-dev/voices8'); OUT = sys.argv[1]
ORDERS = {
 'ro': ['Vino aici.', 'Toată lumea după mine.', 'Dă-mi aup-ul tău.', 'Spune-mi o poveste.', 'Ce faceți, băieți?', 'Așteaptă aici.',
        'Raș be.', 'Retrageți-vă.', 'Derek, vino după mine.', 'Câți bani ai?', 'Mergi pe A.', 'Frumos, mersi.'],
 'bg': ['Ела тук.', 'Всички след мен.', 'Дай ми твоя ауп.', 'Разкажи ми история.', 'Какво става, момчета?', 'Чакай тук.',
        'Ръш бе.', 'Отстъпвайте.', 'Дерек, ела след мен.', 'Колко пари имаш?', 'Иди на А.', 'Хубав изстрел, мерси.'],
 'cs': ['Pojď sem.', 'Všichni za mnou.', 'Hoď mi tu aupku.', 'Řekni mi příběh.', 'Čau kluci, jak to jde?', 'Počkej tady.',
        'Raš bé.', 'Ustupte.', 'Dereku, pojď za mnou.', 'Kolik máš peněz?', 'Jdi na A.', 'Pěkná rána, díky.'],
 'sr': ['Dođi ovamo.', 'Svi za mnom.', 'Daj mi svoj aup.', 'Ispričaj mi priču.', 'Šta ima, ljudi?', 'Čekaj ovde.',
        'Raš be.', 'Povucite se.', 'Derek, prati me.', 'Koliko para imaš?', 'Idi na A.', 'Lep pogodak, hvala.'],
 'hr': ['Dođi ovamo.', 'Svi za mnom.', 'Daj mi svoj aup.', 'Ispričaj mi priču.', 'Što ima, dečki?', 'Čekaj ovdje.',
        'Raš be.', 'Povucite se.', 'Derek, prati me.', 'Koliko novca imaš?', 'Idi na A.', 'Dobar pogodak, hvala.'],
 'lt': ['Ateik čia.', 'Visi paskui mane.', 'Numesk man savo aupą.', 'Papasakok man istoriją.', 'Kas gero, vyrai?', 'Lauk čia.',
        'Rašinam bė.', 'Atsitraukit.', 'Derekai, sek paskui mane.', 'Kiek turi pinigų?', 'Eik į A.', 'Geras šūvis, ačiū.'],
 'kk': ['Мұнда кел.', 'Бәрің менің артымнан.', 'Маған аупыңды таста.', 'Маған әңгіме айтып бер.', 'Қалайсыңдар, балалар?', 'Осында күт.',
        'Раш бэ.', 'Шегініңдер.', 'Дерек, менің артымнан жүр.', 'Қанша ақшаң бар?', 'А-ға бар.', 'Жақсы атыс, рахмет.'],
}
# (two voices, or one at two paces)
SRC = {'ro': [('piper', 'ro_RO-mihai-medium', None, 1.0), ('piper', 'ro_RO-mihai-medium', None, 1.15)],
       'bg': [('piper', 'bg_BG-dimitar-medium', None, 1.0), ('piper', 'bg_BG-dimitar-medium', None, 1.15)],
       'cs': [('piper', 'cs_CZ-jirka-medium', None, 1.0), ('piper', 'cs_CZ-kasandra-medium', None, 1.0)],
       'kk': [('piper', 'kk_KZ-issai-high', 0, 1.0), ('piper', 'kk_KZ-issai-high', 3, 1.0)],
       'hr': [('neon', 'hr', None, 1.0), ('neon', 'hr', None, 1.15)], 'sr': [('neon', 'hr', None, 1.0), ('neon', 'hr', None, 1.15)],
       'lt': [('neon', 'lt', None, 1.0), ('neon', 'lt', None, 1.15)]}
_m = {}
def say(kind, name, spk, pace, text):
    if kind == 'piper':
        from piper import PiperVoice, SynthesisConfig
        if name not in _m:
            _m[name] = PiperVoice.load(f'{W}/models/piper/{name}.onnx')
        b = io.BytesIO()
        with wave.open(b, 'wb') as w:
            _m[name].synthesize_wav(text, w, syn_config=SynthesisConfig(speaker_id=spk, length_scale=pace))
        b.seek(0); return sf.read(b, dtype='float32')
    from TTS.utils.synthesizer import Synthesizer
    d = f'{W}/models/neon/{name}'
    if name not in _m:
        _m[name] = Synthesizer(tts_checkpoint=f'{d}/model_file.pth.tar', tts_config_path=f'{d}/config8.json', use_cuda=False)
    s = _m[name]; s.tts_model.length_scale = pace
    return np.asarray(s.tts(text, speaker_name=name), dtype=np.float32), s.output_sample_rate
refs = {}
for code, lines in ORDERS.items():
    os.makedirs(f'{OUT}/{code}', exist_ok=True)
    for vi, src in enumerate(SRC[code]):
        for i, t in enumerate(lines):
            a, sr = say(*src, t); n = f'{vi}_{i:02d}'
            sf.write(f'{OUT}/{code}/{n}.wav', a, sr, subtype='PCM_16'); refs.setdefault(code, {})[n] = t
    print(code, len(refs[code]), 'clips', flush=True)
json.dump(refs, open(OUT + '/refs.json', 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('ORDERS DONE')
