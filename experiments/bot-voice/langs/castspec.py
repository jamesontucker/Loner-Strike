# castspec.py -> cast.json: the native casts for the bot chat languages Qwen3-TTS speaks (voicelangs-120).
# Every voice is invented: a plain physical description (sex, age, nationality, pitch, timbre, pace) in the
# language itself and in English with the nationality (the README's lesson: the native description often gave
# the wrong sex or pitch in German, Russian and Portuguese; English plus nationality fixed it). No real person.
# One cast per language the model has: Portuguese serves pt-BR and pt-PT, Chinese serves zh-CN and zh-TW (the
# fingerprint carries the timbre, not the accent; the model has one Portuguese and one Chinese), so each of
# those casts mixes both places' people.
import json, random, sys

MEN = [17, 19, 21, 23, 25, 27, 29, 32, 35, 38, 42, 46, 51, 56, 33]
WOMEN = [18, 21, 24, 27, 30, 34, 38, 43, 48, 54, 29]
MORE_MEN = [24, 31]     # the shared casts (two places each) get a few more
MORE_WOMEN = [26, 40]
# top-up after the first run: Portuguese (shared by pt-BR and pt-PT) and Japanese came out thin (young men's references
# ran high in pitch; several women's were near-duplicates): more voices, older and lower ones first
TOPUP = {"pt": {"m": [28, 34, 44, 48, 53, 26], "f": [22, 31, 36, 45, 50]}, "ja": {"m": [25, 31, 36, 45, 49], "f": [20, 33, 46]}}

# the 15 voices of the listening test (version B, the user's pick), kept as they are
KEPT = {"de": ["de_m24", "de_m41", "de_f29"], "es": ["es_m23", "es_m38", "es_f27"], "pt": ["pt_m22", "pt_m36", "pt_f26"],
        "ru": ["ru_m22", "ru_m40", "ru_f27"], "zh": ["zh_m22", "zh_m37", "zh_f25"]}

EN_PITCH = {"low": "Low pitch", "medlow": "Medium-low pitch", "med": "Medium pitch"}
EN_TIMBRE = {"hoarse": "slightly hoarse", "warm": "warm", "clear": "clear", "nasal": "slightly nasal", "soft": "soft",
             "raspy": "slightly raspy", "dry": "dry", "full": "full", "breathy": "a little breathy", "bright": "bright"}
EN_PACE = {"med": "Medium pace", "fast": "Slightly fast pace", "relaxed": "Relaxed pace"}

L = {
 "de": dict(model="German", whisper="de",
   nat=[("German", "Deutscher", "Deutsche")] * 6 + [("Austrian", "Österreicher", "Österreicherin")],
   sex=("Männlich", "Weiblich"), age=lambda a: f"etwa {a} Jahre alt",
   pitch={"low": "Tiefe Stimme", "medlow": "Mittlere bis tiefe Stimmlage", "med": "Mittlere Stimmlage"},
   timbre={"hoarse": "etwas rau", "warm": "warm", "clear": "klar", "nasal": "leicht nasal", "soft": "weich", "raspy": "leicht kratzig",
           "dry": "trocken", "full": "voll", "breathy": "etwas hauchig", "bright": "hell"},
   pace={"med": "Normales Tempo", "fast": "Etwas schnelles Tempo", "relaxed": "Gemütliches Tempo"}, tired=lambda s: "ein wenig müde",
   calm=" Ruhig, entspannt, normale Lautstärke, nah am Headset-Mikrofon, redet mit Freunden.",
   ref="ja, keine Ahnung. ich glaub, die gehen wieder lang, so wie letztes Mal. wir können ja kurz warten und schauen. wer hat eigentlich die Bombe?",
   bake="ja, also, ich glaub, wir spielen die Runde langsam. die haben kein Geld, also, äh, die rushen uns bestimmt einfach."),
 "es": dict(model="Spanish", whisper="es",
   nat=[("Spanish", "español", "española"), ("Mexican", "mexicano", "mexicana"), ("Argentine", "argentino", "argentina"),
        ("Spanish", "español", "española"), ("Colombian", "colombiano", "colombiana"), ("Mexican", "mexicano", "mexicana"),
        ("Chilean", "chileno", "chilena"), ("Spanish", "español", "española"), ("Argentine", "argentino", "argentina"), ("Peruvian", "peruano", "peruana")],
   sex=("Hombre", "Mujer"), age=lambda a: f"de unos {a} años",
   pitch={"low": "Voz grave", "medlow": "Voz medio-grave", "med": "Voz media"},
   timbre={"hoarse": "un poco ronca", "warm": "cálida", "clear": "clara", "nasal": "algo nasal", "soft": "suave", "raspy": "algo rasposa",
           "dry": "seca", "full": "llena", "breathy": "algo aireada", "bright": "brillante"},
   pace={"med": "Ritmo normal", "fast": "Ritmo algo rápido", "relaxed": "Ritmo tranquilo"}, tired=lambda s: "algo cansada" if s == "f" else "algo cansado",
   calm=" Tranquilo, relajado, volumen normal, cerca del micrófono del headset, hablando con amigos.",
   ref="sí, no sé. creo que van a ir por largo otra vez, como la última vez. podemos esperar un poco y ver. ¿quién tiene la bomba, por cierto?",
   bake="sí, bueno, creo que jugamos esta ronda con calma. no tienen dinero, así que, eh, van a hacer rush y ya."),
 "pt": dict(model="Portuguese", whisper="pt",
   nat=[("Brazilian", "brasileiro", "brasileira"), ("Portuguese", "português", "portuguesa"), ("Brazilian", "brasileiro", "brasileira"),
        ("Brazilian", "brasileiro", "brasileira"), ("Portuguese", "português", "portuguesa")],
   sex=("Homem", "Mulher"), age=lambda a: f"uns {a} anos",
   pitch={"low": "Voz grave", "medlow": "Voz médio-grave", "med": "Voz média"},
   timbre={"hoarse": "um pouco rouca", "warm": "quente", "clear": "clara", "nasal": "um pouco nasal", "soft": "suave", "raspy": "um pouco áspera",
           "dry": "seca", "full": "cheia", "breathy": "um pouco soprosa", "bright": "brilhante"},
   pace={"med": "Ritmo normal", "fast": "Ritmo um pouco rápido", "relaxed": "Ritmo tranquilo"}, tired=lambda s: "um pouco cansada" if s == "f" else "um pouco cansado",
   calm=" Calmo, relaxado, volume normal, perto do microfone do headset, conversando com amigos.",
   ref="ah, sei lá. acho que eles vão pro longo de novo, que nem da última vez. dá pra esperar um pouco e ver, né? quem tá com a bomba, aliás?",
   bake="é, então, acho que a gente joga devagar esse round. eles tão sem grana, então, é, eles vão vir correndo pra cima da gente."),
 "fr": dict(model="French", whisper="fr",
   nat=[("French", "français", "française"), ("French", "français", "française"), ("Belgian", "belge", "belge"), ("French", "français", "française"),
        ("French Canadian", "québécois", "québécoise"), ("French", "français", "française"), ("Swiss", "suisse", "suisse")],
   sex=("Homme", "Femme"), age=lambda a: f"environ {a} ans",
   pitch={"low": "Voix grave", "medlow": "Voix plutôt grave", "med": "Voix moyenne"},
   timbre={"hoarse": "un peu rauque", "warm": "chaude", "clear": "claire", "nasal": "un peu nasale", "soft": "douce", "raspy": "légèrement éraillée",
           "dry": "sèche", "full": "pleine", "breathy": "un peu soufflée", "bright": "lumineuse"},
   pace={"med": "Débit normal", "fast": "Débit un peu rapide", "relaxed": "Débit posé"}, tired=lambda s: "un peu fatiguée" if s == "f" else "un peu fatigué",
   calm=" Calme, détendu, volume normal, près du micro du casque, parle avec des amis.",
   ref="ouais, je sais pas trop. je pense qu'ils vont repartir en long, comme la dernière fois. on peut attendre un peu et voir. au fait, qui a la bombe ?",
   bake="ouais, bon, je pense qu'on joue ce round tranquille. ils ont plus d'argent, donc, euh, ils vont sûrement juste foncer sur nous."),
 "it": dict(model="Italian", whisper="it",
   nat=[("Italian", "italiano", "italiana")],
   sex=("Uomo", "Donna"), age=lambda a: f"circa {a} anni",
   pitch={"low": "Voce grave", "medlow": "Voce medio-grave", "med": "Voce media"},
   timbre={"hoarse": "un po' roca", "warm": "calda", "clear": "chiara", "nasal": "un po' nasale", "soft": "morbida", "raspy": "leggermente graffiante",
           "dry": "secca", "full": "piena", "breathy": "un po' soffiata", "bright": "luminosa"},
   pace={"med": "Ritmo normale", "fast": "Ritmo un po' veloce", "relaxed": "Ritmo tranquillo"}, tired=lambda s: "un po' stanca" if s == "f" else "un po' stanco",
   calm=" Calmo, rilassato, volume normale, vicino al microfono delle cuffie, parla con gli amici.",
   ref="sì, boh, non lo so. secondo me vanno di nuovo lunghi, come l'altra volta. possiamo aspettare un attimo e vedere. ma chi ha la bomba, comunque?",
   bake="sì, allora, secondo me questo round lo giochiamo con calma. non hanno soldi, quindi, ehm, ci corrono addosso e basta."),
 "ru": dict(model="Russian", whisper="ru",
   nat=[("Russian", "русский", "русская")],
   sex=("Мужчина", "Женщина"), age=lambda a: f"около {a} {'года' if a % 10 == 1 and a % 100 != 11 else 'лет'}",
   pitch={"low": "Низкий голос", "medlow": "Средне-низкий голос", "med": "Средний голос"},
   timbre={"hoarse": "немного хрипловатый", "warm": "тёплый", "clear": "чистый", "nasal": "немного гнусавый", "soft": "мягкий", "raspy": "слегка грубоватый",
           "dry": "сухой", "full": "глубокий", "breathy": "с лёгким придыханием", "bright": "звонкий"},
   pace={"med": "Обычный темп", "fast": "Немного быстрый темп", "relaxed": "Неторопливый темп"}, tired=lambda s: "немного усталая" if s == "f" else "немного усталый",
   calm=" Спокойно, расслабленно, обычная громкость, близко к микрофону гарнитуры, разговаривает с друзьями.",
   ref="да не знаю. по-моему, они опять на длину пойдут, как в прошлый раз. давай подождём немного, посмотрим. у кого бомба, кстати?",
   bake="да, короче, я думаю, этот раунд играем медленно. у них денег нет, так что, э-э, они просто побегут прямо на нас."),
 "zh": dict(model="Chinese", whisper="zh",
   nat=[("Chinese", "中国人", "中国人"), ("Taiwanese", "台湾人", "台湾人"), ("Chinese", "中国人", "中国人")],
   sex=("男性", "女性"), age=lambda a: f"大约{a}岁",
   pitch={"low": "低沉的声音", "medlow": "中低音", "med": "中音"},
   timbre={"hoarse": "声音有点沙哑", "warm": "声音温和", "clear": "声音清楚", "nasal": "有点鼻音", "soft": "声音柔和", "raspy": "声音略粗",
           "dry": "声音干脆", "full": "声音饱满", "breathy": "有点气声", "bright": "声音明亮"},
   pace={"med": "语速正常", "fast": "语速稍快", "relaxed": "语速从容"}, tired=lambda s: "有点疲惫",
   calm="平静，放松，正常音量，离耳机麦克风很近，在和朋友聊天。",
   ref="嗯，我也不知道。我觉得他们可能又要走长廊了，跟上次一样。我们先等一下，看看情况吧。对了，炸弹在谁身上？",
   bake="嗯，那个，我觉得这局我们慢慢打吧。他们没钱了，所以，呃，他们应该会直接冲过来。"),
 "ja": dict(model="Japanese", whisper="ja",
   nat=[("Japanese", "日本人", "日本人")],
   sex=("男性", "女性"), age=lambda a: f"{a}歳くらい",
   pitch={"low": "低い声", "medlow": "やや低めの声", "med": "普通の高さの声"},
   timbre={"hoarse": "少しかすれている", "warm": "温かみがある", "clear": "澄んでいる", "nasal": "少し鼻にかかっている", "soft": "柔らかい", "raspy": "少しざらついている",
           "dry": "乾いた感じ", "full": "厚みがある", "breathy": "少し息が混じる", "bright": "明るい"},
   pace={"med": "普通の速さで話す", "fast": "少し早口", "relaxed": "ゆったりした話し方"}, tired=lambda s: "少し疲れた感じ",
   calm="落ち着いていて、リラックスしている。普通の音量で、ヘッドセットのマイクの近くで友達と話している。",
   ref="うーん、わかんないな。たぶんまたロングから来ると思う、前と同じで。ちょっと待って様子を見ようか。ていうか、爆弾って誰が持ってる？",
   bake="うん、じゃあ、このラウンドはゆっくりやろう。相手はお金ないから、えっと、たぶんそのまま突っ込んでくるよ。"),
 "ko": dict(model="Korean", whisper="ko",
   nat=[("Korean", "한국인", "한국인")],
   sex=("남성", "여성"), age=lambda a: f"{a}세 정도",
   pitch={"low": "낮은 목소리", "medlow": "약간 낮은 목소리", "med": "보통 높이의 목소리"},
   timbre={"hoarse": "약간 허스키함", "warm": "따뜻함", "clear": "맑음", "nasal": "약간 콧소리", "soft": "부드러움", "raspy": "약간 거침",
           "dry": "건조함", "full": "풍성함", "breathy": "숨소리가 약간 섞임", "bright": "밝음"},
   pace={"med": "보통 속도", "fast": "약간 빠른 속도", "relaxed": "여유 있는 속도"}, tired=lambda s: "약간 피곤한 느낌",
   calm=" 차분하고 편안한 말투, 보통 음량, 헤드셋 마이크 가까이에서 친구들과 이야기하는 중.",
   ref="음, 잘 모르겠어. 아마 또 롱으로 올 것 같아, 지난번처럼. 잠깐 기다리면서 보자. 근데 폭탄은 누가 갖고 있어?",
   bake="응, 그러니까, 이번 라운드는 천천히 하자. 쟤네 돈 없으니까, 음, 아마 그냥 우리 쪽으로 달려올 거야."),
}
CALM_EN = " Calm, relaxed, normal volume, close to a headset microphone, talking to friends."

def traits(rng, sex, age):
    # older voices lean lower; women's "low" is an alto, never a deep voice; no high pitch (it went goofy)
    if sex == "m":
        pitch = rng.choice(["med", "medlow", "medlow"] if age < 22 else ["medlow", "medlow", "low"] if age < 40 else ["low", "low", "medlow"])
        timbre = rng.choice(["hoarse", "warm", "clear", "nasal", "soft", "raspy", "dry", "full"])
    else:
        pitch = rng.choice(["med", "med", "medlow"] if age < 30 else ["medlow", "medlow", "med", "low"])
        timbre = rng.choice(["warm", "clear", "nasal", "soft", "raspy", "dry", "full", "breathy", "bright", "hoarse"])
    pace = rng.choice(["med", "med", "fast", "relaxed"])
    tired = rng.random() < 0.25
    return pitch, timbre, pace, tired

def main(out):
    cast = {"calm_en": CALM_EN, "langs": {}}
    for code, c in L.items():
        men, women = MEN + (MORE_MEN if code in ("pt", "zh") else []), WOMEN + (MORE_WOMEN if code in ("pt", "zh") else [])
        kept = KEPT.get(code, [])
        # (a kept test voice takes the grid age nearest its own)
        def grid(ages, sex):
            ages = list(ages)
            for k in kept:
                if k.split("_")[1][0] == sex:
                    a = int(k.split("_")[1][1:])
                    ages.remove(min(ages, key=lambda x: abs(x - a)))
            return ages
        voices, names, j = [], set(kept), 0
        top = TOPUP.get(code, {})
        # (the top-up after the first cast, so the first cast's voices stay as they were)
        for sex, ages, topped in (("m", grid(men, "m"), False), ("f", grid(women, "f"), False), ("m", top.get("m", []), True), ("f", top.get("f", []), True)):
            for i, age in enumerate(ages):
                name = f"{code}_{sex}{age}"
                for suf in "bcdefg":
                    if name not in names:
                        break
                    name = f"{code}_{sex}{age}{suf}"
                names.add(name)
                rng = random.Random(name)
                pitch, timbre, pace, tired = traits(rng, sex, age)
                if topped:
                    pitch = "low" if sex == "m" or age >= 40 else "medlow"
                en_nat, nat_m, nat_f = c["nat"][j % len(c["nat"])]
                j += 1
                en = f"{'Male' if sex == 'm' else 'Female'}, about {age} years old, {en_nat}. {EN_PITCH[pitch]}, {EN_TIMBRE[timbre]}. {EN_PACE[pace]}{', a little tired' if tired else ''}."
                sx = c["sex"][sex == "f"]
                nat = nat_f if sex == "f" else nat_m
                if code in ("zh", "ja"):
                    native = f"{sx}，{c['age'](age)}，{nat}。{c['pitch'][pitch]}，{c['timbre'][timbre]}。{c['pace'][pace]}{'，' + c['tired'](sex) if tired else ''}。"
                    if code == "ja":
                        native = native.replace("，", "、")
                else:
                    native = f"{sx}, {c['age'](age)}, {nat}. {c['pitch'][pitch]}, {c['timbre'][timbre]}. {c['pace'][pace]}{', ' + c['tired'](sex) if tired else ''}."
                voices.append(dict(name=name, sex=sex, age=age, place=en_nat, native=native, en=en))
        cast["langs"][code] = dict(model=c["model"], whisper=c["whisper"], calm=c["calm"], ref=c["ref"], bake=c["bake"], kept=kept, voices=voices)
    json.dump(cast, open(out, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    n = sum(len(v["voices"]) for v in cast["langs"].values())
    print(n, "new voices,", sum(len(v["kept"]) for v in cast["langs"].values()), "kept")

if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "cast.json")
