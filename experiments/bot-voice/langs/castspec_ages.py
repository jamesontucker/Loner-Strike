# castspec_ages.py -> cast_ages.json: the 2.0 age groups for the voice-clip remake (after the final translations):
# kids of about 12-15 (boys and girls) and very old people of about 75-90 (men and women), in every language the voice
# model speaks (en de es fr it ja ko pt ru zh). Same shape as castspec.py's cast.json (design.py reads it with
# CAST=cast_ages.json), plus per-voice check limits, since design.py's own (men 75-165 Hz, "no high pitch") would throw
# every kid out and most of the very old.
#
# Every voice is invented: a plain description of a voice (sex, an age, where the accent is from, pitch, timbre,
# delivery, pace), in the language itself and in English with the nationality, as castspec.py writes them. No real
# person, no names, no cloning. The kids' descriptions are voice qualities only: nothing about who they are.
#
# Per language and sex (justified in HANDOVER-voices.md, "2.0 age groups"):
#   boys 5:   12 not broken yet, 13 not broken yet, 13 breaking, 14 breaking, and a fifth that is breaking at 14 in
#             half the languages and nearly broken at 15 in the other half (the cracks spread over 13 and 14);
#   girls 4:  12, 13, 14, 15; in four languages the 13- or 14-year-old is a little unsteady (boys mainly crack);
#   very old men 4 (about 76-89), very old women 3 (about 77-88).
# 16 a language, 160 in all. Voice names: <code>_k<m|f><age>[b..] for kids, <code>_o<m|f><age> for the very old
# (English: en_...); voices.ini ids 4001 and up (pack 2d's run to 3201); English rows aren't "native" (English has no
# native cast: they join the English voices every bot without a cast picks from), the other nine are.
import json, sys

KID_M = [(12, "pre"), (13, "pre"), (13, "crack"), (14, "crack"), None]      # None: the fifth, by language
KID_F = [12, 13, 14, 15]
OLD_M = [76, 80, 84, 88]
OLD_F = [77, 82, 87]
FIFTH = {"en": (14, "crack"), "de": (15, "settling"), "es": (14, "crack"), "fr": (15, "settling"), "it": (14, "crack"),
         "ja": (15, "settling"), "ko": (14, "crack"), "pt": (15, "settling"), "ru": (14, "crack"), "zh": (15, "settling")}
# the girls who are a little unsteady (13 or 14), boys mainly crack
GIRL_UNSTEADY = {"en": 13, "es": 14, "ja": 13, "ru": 14}
ID0 = 4001

# check limits for design.py (ref_check / bakes), per kind: pitch window (Hz), pitch sd (semitones) and slew; the
# breaking voices may jump (that's the point), the very old may waver
LIMITS = {
    "pre":      dict(hz=(185, 320), bake_hz=(180, 330), sd=4.2, slew=64, even=True),
    "crack":    dict(hz=(115, 290), bake_hz=(110, 300), sd=5.4, slew=84, even=False),
    "settling": dict(hz=(105, 215), bake_hz=(100, 225), sd=4.2, slew=64, even=True),
    "girl":     dict(hz=(195, 320), bake_hz=(190, 330), sd=4.4, slew=64, even=True),
    "gunsteady": dict(hz=(185, 320), bake_hz=(180, 330), sd=5.0, slew=76, even=False),
    "oldm":     dict(hz=(85, 175), bake_hz=(80, 185), sd=4.4, slew=68, even=True),
    "oldf":     dict(hz=(140, 250), bake_hz=(135, 260), sd=4.6, slew=68, even=True),
}

# the voices' qualities in English (the descriptions' English rounds). Kids: "young teen" and "medium-high pitch", not
# "fairly high": VoiceDesign made 12-15-year-olds at 330-430 Hz from "light and fairly high" (a small child's
# pitch; the remake's first run, 2026-12-20), where a real 12-15-year-old talks at about 200-300 Hz
EN = {
    "sboy": "Boy", "sgirl": "Girl", "oldm": "Very old man", "oldf": "Very old woman",
    "pre": "A young teen's voice that hasn't broken yet: light, medium-high pitch, clear",
    "crack": "His voice is breaking: mostly light, at a medium pitch, now and then it drops lower or cracks upward in the middle of a word",
    "settling": "His voice has nearly broken: lower than a child's but still a little light and thin",
    "girl": "A young teen girl's voice: light and clear, medium-high pitch",
    "gunsteady": "A young teen girl's voice: light, medium-high pitch, a little unsteady, now and then it wavers on a word",
    # kids' delivery
    "eager": "Eager, keen", "shy": "Quiet, a little shy", "steady": "Steady and sure of itself", "bright": "Bright and chatty",
    "flat": "Flat, a little bored-sounding",
    # the very old
    "thin": "thin and slightly shaky", "gravel": "rough and gravelly", "creaky": "creaky and dry", "breathy": "breathy, a little wheezy",
    "firm": "still clear and firm for his age", "firmf": "still clear and firm for her age", "warm": "warm and soft", "hoarse": "hoarse",
    "cheerful": "Cheerful", "gruff": "Gruff, dry", "measured": "Calm and measured", "slowd": "Slow and deliberate",
    "low": "Low pitch", "medlow": "Medium-low pitch", "med": "Medium pitch",
    "pmed": "Medium pace", "pslow": "Slow pace", "prelaxed": "Relaxed pace", "pfast": "Slightly fast pace",
}

# each language: the model's name, Whisper's code, the words in that language, where the accents are from
# (English, his, hers), the calm line and the reference/bake sentences (castspec.py's own)
sys.path.insert(0, ".")
from castspec import L as BASE, CALM_EN

W = {
 "en": dict(sboy="Boy", sgirl="Girl", oldm="Very old man", oldf="Very old woman", age=lambda a: f"about {a} years old",
    nat=[("American", "American", "American"), ("British", "British", "British"), ("Australian", "Australian", "Australian"),
         ("American from the South", "American from the South", "American from the South"), ("Canadian", "Canadian", "Canadian"),
         ("Scottish", "Scottish", "Scottish")]),
 "de": dict(sboy="Junge", sgirl="Mädchen", oldm="Sehr alter Mann", oldf="Sehr alte Frau", age=lambda a: f"etwa {a} Jahre alt",
    nat=[("German", "Deutscher", "Deutsche"), ("Austrian", "Österreicher", "Österreicherin"), ("German from Bavaria", "aus Bayern", "aus Bayern"),
         ("German", "Deutscher", "Deutsche"), ("Swiss", "Schweizer", "Schweizerin"), ("German from Hamburg", "aus Hamburg", "aus Hamburg")],
    pre="Stimme eines jungen Teenagers, noch nicht im Stimmbruch: hell, mittelhoch, klar",
    crack="Er ist mitten im Stimmbruch: meist hell, mittlere Tonlage, ab und zu rutscht die Stimme tiefer oder kippt mitten im Wort nach oben",
    settling="Stimmbruch fast vorbei: tiefer als bei einem Kind, aber noch etwas hell und dünn",
    girl="Stimme eines jungen Teenager-Mädchens: hell und klar, mittelhoch", gunsteady="Stimme eines jungen Teenager-Mädchens: hell, mittelhoch, etwas unsicher, wackelt ab und zu bei einem Wort",
    eager="Eifrig, voller Elan", shy="Leise, ein bisschen schüchtern", steady="Ruhig und selbstsicher", bright="Fröhlich und gesprächig",
    flat="Monoton, klingt etwas gelangweilt",
    thin="dünn und leicht zittrig", gravel="rau und kratzig", creaky="knarzig und trocken", breathy="hauchig, etwas keuchend",
    firm="für sein Alter noch klar und fest", firmf="für ihr Alter noch klar und fest", warm="warm und weich", hoarse="heiser",
    cheerful="Gut gelaunt", gruff="Brummig, trocken", measured="Ruhig und bedächtig", slowd="Langsam und überlegt"),
 "es": dict(sboy="Niño", sgirl="Niña", oldm="Hombre muy mayor", oldf="Mujer muy mayor", age=lambda a: f"de unos {a} años",
    nat=[("Spanish", "español", "española"), ("Mexican", "mexicano", "mexicana"), ("Argentine", "argentino", "argentina"),
         ("Colombian", "colombiano", "colombiana"), ("Chilean", "chileno", "chilena"), ("Spanish from Andalusia", "andaluz", "andaluza"),
         ("Peruvian", "peruano", "peruana")],
    pre="Voz de un adolescente joven que aún no ha cambiado: ligera, de tono medio-agudo, clara",
    crack="Le está cambiando la voz: casi siempre ligera, de tono medio, de vez en cuando baja o se le quiebra hacia arriba en medio de una palabra",
    settling="La voz ya casi le ha cambiado: más grave que la de un niño, pero todavía algo ligera y fina",
    girl="Voz de una adolescente joven: ligera y clara, de tono medio-agudo", gunsteady="Voz de una adolescente joven: ligera, de tono medio-agudo, algo insegura, de vez en cuando le tiembla en una palabra",
    eager="Entusiasta, con ganas", shy="Callado, un poco tímido", steady="Tranquilo y seguro", bright="Alegre y conversador",
    flat="Monótono, suena algo aburrido",
    thin="fina y algo temblorosa", gravel="áspera y rasposa", creaky="cascada y seca", breathy="aireada, un poco jadeante",
    firm="todavía clara y firme para su edad", firmf="todavía clara y firme para su edad", warm="cálida y suave", hoarse="ronca",
    cheerful="Alegre", gruff="Gruñón, seco", measured="Tranquilo y pausado", slowd="Lento y pensativo"),
 "fr": dict(sboy="Garçon", sgirl="Fille", oldm="Homme très âgé", oldf="Femme très âgée", age=lambda a: f"environ {a} ans",
    nat=[("French", "français", "française"), ("Belgian", "belge", "belge"), ("French Canadian", "québécois", "québécoise"),
         ("French from the south of France", "du sud de la France", "du sud de la France"), ("Swiss", "suisse", "suisse"), ("French", "français", "française")],
    pre="Voix de jeune ado qui n'a pas encore mué : légère, médium-aiguë, claire",
    crack="Il est en pleine mue : voix surtout légère, dans le médium, de temps en temps elle descend ou part dans les aigus au milieu d'un mot",
    settling="La mue est presque finie : plus grave qu'un enfant, mais encore un peu légère et fine",
    girl="Voix de jeune ado fille : légère et claire, médium-aiguë", gunsteady="Voix de jeune ado fille : légère, médium-aiguë, un peu hésitante, elle tremble parfois sur un mot",
    eager="Enthousiaste, plein d'entrain", shy="Discret, un peu timide", steady="Posé et sûr de lui", bright="Vif et bavard",
    flat="Monotone, a l'air un peu blasé",
    thin="fine et un peu tremblante", gravel="rauque et rocailleuse", creaky="éraillée et sèche", breathy="soufflée, un peu essoufflée",
    firm="encore claire et ferme pour son âge", firmf="encore claire et ferme pour son âge", warm="chaude et douce", hoarse="enrouée",
    cheerful="Jovial", gruff="Bourru, sec", measured="Calme et posé", slowd="Lent et réfléchi"),
 "it": dict(sboy="Ragazzino", sgirl="Ragazzina", oldm="Uomo molto anziano", oldf="Donna molto anziana", age=lambda a: f"circa {a} anni",
    nat=[("Italian", "italiano", "italiana"), ("Italian from Rome", "romano", "romana"), ("Italian from Naples", "napoletano", "napoletana"),
         ("Italian from Milan", "milanese", "milanese"), ("Sicilian", "siciliano", "siciliana"), ("Italian from Venice", "veneziano", "veneziana")],
    pre="Voce di un ragazzino adolescente che non ha ancora cambiato: leggera, medio-acuta, chiara",
    crack="Sta cambiando voce: quasi sempre leggera, su un tono medio, ogni tanto scende o gli si rompe verso l'alto a metà parola",
    settling="La voce è quasi cambiata: più grave di un bambino, ma ancora un po' leggera e sottile",
    girl="Voce di una ragazzina adolescente: leggera e chiara, medio-acuta", gunsteady="Voce di una ragazzina adolescente: leggera, medio-acuta, un po' incerta, ogni tanto le trema su una parola",
    eager="Entusiasta, pieno di voglia", shy="Tranquillo, un po' timido", steady="Calmo e sicuro di sé", bright="Vivace e chiacchierone",
    flat="Piatto, sembra un po' annoiato",
    thin="sottile e un po' tremante", gravel="roca e graffiante", creaky="gracchiante e secca", breathy="soffiata, un po' affannata",
    firm="ancora chiara e decisa per la sua età", firmf="ancora chiara e decisa per la sua età", warm="calda e morbida", hoarse="rauca",
    cheerful="Allegro", gruff="Burbero, secco", measured="Calmo e misurato", slowd="Lento e riflessivo"),
 "pt": dict(sboy="Menino", sgirl="Menina", oldm="Homem muito idoso", oldf="Mulher muito idosa", age=lambda a: f"uns {a} anos",
    nat=[("Brazilian", "brasileiro", "brasileira"), ("Portuguese", "português", "portuguesa"), ("Brazilian from São Paulo", "paulista", "paulista"),
         ("Brazilian from Rio", "carioca", "carioca"), ("Portuguese from Porto", "do Porto", "do Porto"), ("Brazilian from the Northeast", "nordestino", "nordestina")],
    pre="Voz de um adolescente novinho que ainda não mudou: leve, médio-aguda, clara",
    crack="A voz está mudando: quase sempre leve, num tom médio, de vez em quando desce ou falha para cima no meio de uma palavra",
    settling="A voz quase já mudou: mais grave que a de uma criança, mas ainda um pouco leve e fina",
    girl="Voz de uma adolescente novinha: leve e clara, médio-aguda", gunsteady="Voz de uma adolescente novinha: leve, médio-aguda, um pouco insegura, às vezes treme numa palavra",
    eager="Animado, empolgado", shy="Quieto, meio tímido", steady="Tranquilo e seguro", bright="Alegre e falante",
    flat="Monótono, parece meio entediado",
    thin="fina e um pouco trêmula", gravel="áspera e arranhada", creaky="rouca e seca", breathy="soprosa, um pouco ofegante",
    firm="ainda clara e firme para a idade", firmf="ainda clara e firme para a idade", warm="quente e suave", hoarse="rouca",
    cheerful="Bem-humorado", gruff="Ranzinza, seco", measured="Calmo e pausado", slowd="Lento e pensativo"),
 "ru": dict(sboy="Мальчик", sgirl="Девочка", oldm="Очень пожилой мужчина", oldf="Очень пожилая женщина",
    age=lambda a: f"около {a} {'года' if a % 10 == 1 and a % 100 != 11 else 'лет'}",
    nat=[("Russian", "русский", "русская"), ("Russian from Moscow", "москвич", "москвичка"), ("Russian from St. Petersburg", "из Петербурга", "из Петербурга"),
         ("Russian from Siberia", "из Сибири", "из Сибири"), ("Russian from the south of Russia", "с юга России", "с юга России")],
    pre="Голос младшего подростка, ещё не ломался: лёгкий, средне-высокий, чистый",
    crack="У него ломается голос: в основном лёгкий, средней высоты, иногда срывается вниз или даёт петуха посреди слова",
    settling="Голос почти сломался: ниже детского, но ещё немного лёгкий и тонкий",
    girl="Голос девочки-подростка: лёгкий и чистый, средне-высокий", gunsteady="Голос девочки-подростка: лёгкий, средне-высокий, немного неуверенный, иногда дрожит на слове",
    eager="Увлечённо, с азартом", shy="Тихо, немного застенчиво", steady="Спокойно и уверенно", bright="Бойко и разговорчиво",
    flat="Монотонно, немного скучающе",
    thin="тонкий и чуть дрожащий", gravel="хрипловатый и грубоватый", creaky="скрипучий и сухой", breathy="с придыханием, немного одышливый",
    firm="для своих лет ещё ясный и твёрдый", firmf="для своих лет ещё ясный и твёрдый", warm="тёплый и мягкий", hoarse="сиплый",
    cheerful="Бодро", gruff="Ворчливо, сухо", measured="Спокойно и размеренно", slowd="Медленно и обстоятельно"),
 "zh": dict(sboy="男孩", sgirl="女孩", oldm="高龄老爷爷", oldf="高龄老奶奶", age=lambda a: f"大约{a}岁",
    nat=[("Chinese", "中国人", "中国人"), ("Taiwanese", "台湾人", "台湾人"), ("Chinese from Beijing", "北京人", "北京人"),
         ("Chinese from Sichuan", "四川人", "四川人"), ("Chinese from Guangdong", "广东人", "广东人"), ("Chinese from Shanghai", "上海人", "上海人")],
    pre="刚上初中、还没变声的少年声音，轻快、中等偏高、清亮",
    crack="正在变声期：声音大多偏轻、音调中等，偶尔会突然变低，或者说到一半破音往上跳",
    settling="变声快结束了：比小孩低，但还有点轻、有点细",
    girl="初中女生的声音，轻快清亮，音调中等偏高", gunsteady="初中女生的声音，轻快，音调中等偏高，有点不稳，偶尔某个字会发颤",
    eager="很积极，很有劲头", shy="安静，有点害羞", steady="沉稳自信", bright="活泼爱说话", flat="平淡，听起来有点无聊",
    thin="细而微微发抖", gravel="沙哑粗糙", creaky="干涩发哑", breathy="气声重，有点喘", firm="以这个年纪来说还很清楚有力",
    firmf="以这个年纪来说还很清楚有力", warm="温和柔软", hoarse="嘶哑",
    cheerful="乐呵呵的", gruff="有点倔，说话干脆", measured="平静稳重", slowd="慢条斯理"),
 "ja": dict(sboy="男の子", sgirl="女の子", oldm="かなり高齢の男性", oldf="かなり高齢の女性", age=lambda a: f"{a}歳くらい",
    nat=[("Japanese", "日本人", "日本人"), ("Japanese from Osaka", "大阪出身", "大阪出身"), ("Japanese from Tokyo", "東京出身", "東京出身"),
         ("Japanese from Kyushu", "九州出身", "九州出身"), ("Japanese from Tohoku", "東北出身", "東北出身")],
    pre="まだ声変わりしていない中学生くらいの男の子の声。軽くて中くらいからやや高め、澄んでいる",
    crack="声変わりの途中。だいたい軽い声で高さは中くらいだが、時々急に低くなったり、言葉の途中で裏返ったりする",
    settling="声変わりはほぼ終わり。子どもより低いが、まだ少し軽くて細い",
    girl="中学生くらいの女の子の声。軽くて澄んでいて、中くらいからやや高め", gunsteady="中学生くらいの女の子の声。軽くて、中くらいからやや高め、少し不安定で、時々言葉の途中で声が揺れる",
    eager="張り切っていて元気", shy="静かで少し人見知り", steady="落ち着いていて自信がある", bright="明るくておしゃべり",
    flat="平坦で少し退屈そう",
    thin="細くて少し震えている", gravel="しわがれていてざらついている", creaky="かすれて乾いている", breathy="息が多く、少し息切れしている",
    firm="年の割にまだはっきりしていて力強い", firmf="年の割にまだはっきりしていて力強い", warm="温かくて柔らかい", hoarse="しゃがれている",
    cheerful="陽気", gruff="ぶっきらぼうで素っ気ない", measured="穏やかで落ち着いている", slowd="ゆっくりと考えながら話す"),
 "ko": dict(sboy="남자아이", sgirl="여자아이", oldm="아주 연로한 할아버지", oldf="아주 연로한 할머니", age=lambda a: f"{a}세 정도",
    nat=[("Korean", "한국인", "한국인"), ("Korean from Seoul", "서울 출신", "서울 출신"), ("Korean from Busan", "부산 출신", "부산 출신"),
         ("Korean from Daegu", "대구 출신", "대구 출신"), ("Korean from Jeolla", "전라도 출신", "전라도 출신")],
    pre="아직 변성기가 오지 않은 중학생 남자아이 목소리. 가볍고 중간보다 약간 높으며 맑음",
    crack="변성기 중. 대체로 가볍고 중간 높이의 목소리인데, 가끔 갑자기 낮아지거나 말하다가 중간에 삑사리가 남",
    settling="변성기가 거의 끝남. 아이보다 낮지만 아직 조금 가볍고 가늘다",
    girl="중학생 여자아이 목소리. 가볍고 맑으며 중간보다 약간 높음", gunsteady="중학생 여자아이 목소리. 가볍고 중간보다 약간 높으며, 조금 불안정해서 가끔 말끝이 떨림",
    eager="의욕적이고 열정적임", shy="조용하고 조금 수줍음", steady="차분하고 자신감 있음", bright="밝고 수다스러움",
    flat="밋밋하고 조금 지루한 느낌",
    thin="가늘고 약간 떨림", gravel="걸걸하고 거침", creaky="갈라지고 건조함", breathy="숨소리가 많고 약간 숨참",
    firm="나이에 비해 아직 또렷하고 힘 있음", firmf="나이에 비해 아직 또렷하고 힘 있음", warm="따뜻하고 부드러움", hoarse="쉰 목소리",
    cheerful="유쾌함", gruff="무뚝뚝하고 건조함", measured="차분하고 신중함", slowd="느리고 곰곰이 생각하며 말함"),
}

# pitch, pace in each language (castspec.py's), plus slow pace
for code, w in W.items():
    if code == "en":
        w.update({k: v for k, v in EN.items() if k not in w})
        w["pitch"] = {"low": "Low pitch", "medlow": "Medium-low pitch", "med": "Medium pitch"}
        w["pace"] = {"pmed": "Medium pace", "pslow": "Slow pace", "prelaxed": "Relaxed pace", "pfast": "Slightly fast pace"}
        continue
    b = BASE[code]
    w["pitch"] = b["pitch"]
    w["pace"] = {"pmed": b["pace"]["med"], "prelaxed": b["pace"]["relaxed"], "pfast": b["pace"]["fast"],
                 "pslow": {"de": "Langsames Tempo", "es": "Ritmo lento", "fr": "Débit lent", "it": "Ritmo lento", "pt": "Ritmo lento",
                           "ru": "Медленный темп", "zh": "语速慢", "ja": "ゆっくり話す", "ko": "느린 속도"}[code]}

# who each voice is, by its slot (varied: delivery, timbre, pace; the same plan in every language, rotated)
KID_DELIVERY = ["eager", "shy", "steady", "bright", "flat"]
KID_PACE = ["pfast", "pmed", "pmed", "pfast", "prelaxed"]
OLD_M_Q = [("thin", "cheerful", "pslow", "medlow"), ("gravel", "gruff", "prelaxed", "low"), ("firm", "measured", "pmed", "medlow"),
           ("breathy", "slowd", "pslow", "low"), ("creaky", "gruff", "pslow", "medlow"), ("hoarse", "cheerful", "prelaxed", "low")]
OLD_F_Q = [("thin", "cheerful", "pslow", "med"), ("firmf", "measured", "pmed", "medlow"), ("creaky", "gruff", "prelaxed", "medlow"),
           ("warm", "slowd", "pslow", "med"), ("breathy", "cheerful", "pslow", "medlow")]


def sentence(code, parts):
    """the description's sentences joined the way castspec.py writes each language"""
    if code in ("zh", "ja"):
        sep = "，" if code == "zh" else "、"
        return "".join(p.rstrip("。.") + "。" for p in parts).replace(", ", sep)
    return " ".join(p.rstrip(".") + "." for p in parts)


def voice(code, sex, age, kind, slot, j, li):
    w = W[code]
    en_nat, nat_m, nat_f = w["nat"][j % len(w["nat"])]
    nat = nat_f if sex == "f" else nat_m
    kid = kind in ("pre", "crack", "settling", "girl", "gunsteady")
    if kid:
        who = w["sgirl" if sex == "f" else "sboy"]
        en_who = EN["sgirl" if sex == "f" else "sboy"]
        d, p = KID_DELIVERY[(slot + li) % len(KID_DELIVERY)], KID_PACE[(slot + 2 * li) % len(KID_PACE)]
        if kind == "crack":   # (a voice that's breaking: never "quiet", the cracks need some voice behind them)
            d = "bright" if d == "shy" else d
        native = [f"{who}, {w['age'](age)}, {nat}", w[kind], w[d], w['pace'][p]]
        en = [f"{en_who}, about {age} years old, {en_nat}", EN[kind], EN[d], EN[p]]
    else:
        Q = OLD_F_Q if sex == "f" else OLD_M_Q
        q = Q[(slot + li) % len(Q)]
        timbre, d, p, pitch = q
        who = w["oldf" if sex == "f" else "oldm"]
        en_who = EN["oldf" if sex == "f" else "oldm"]
        native = [f"{who}, {w['age'](age)}, {nat}", f"{w['pitch'][pitch]}, {w[timbre]}", w[d], w['pace'][p]]
        en = [f"{en_who}, about {age} years old, {en_nat}", f"{EN[pitch]}, {EN[timbre]}", EN[d], EN[p]]
    return dict(place=en_nat, native=sentence(code, native), en=sentence("en", en), kind=kind, delivery=d, pace=p)


def main(out):
    cast = {"calm_en": CALM_EN, "batch": "2.0 age groups", "langs": {}}
    vid = ID0
    for li, code in enumerate(("en", "de", "es", "fr", "it", "ja", "ko", "pt", "ru", "zh")):
        voices, names, j = [], set(), 0

        def add(sex, age, kind, slot, group):
            nonlocal vid, j
            base = f"{code}_{'k' if group == 'kid' else 'o'}{sex}{age}"
            name = base
            for suf in "bcdefg":
                if name not in names:
                    break
                name = base + suf
            names.add(name)
            v = voice(code, sex, age, kind, slot, j, li)
            j += 1
            v.update(name=name, sex=sex, age=age, group=group, id=vid, limits=LIMITS[kind])
            vid += 1
            voices.append(v)

        for slot, k in enumerate(KID_M):
            age, kind = k if k else FIFTH[code]
            add("m", age, kind, slot, "kid")
        for slot, age in enumerate(KID_F):
            add("f", age, "gunsteady" if GIRL_UNSTEADY.get(code) == age else "girl", slot, "kid")
        for slot, age in enumerate(OLD_M):
            add("m", age, "oldm", slot, "old")
        for slot, age in enumerate(OLD_F):
            add("f", age, "oldf", slot, "old")
        if code == "en":
            # (English has no castspec.py entry: the English voices' own lines, as castspec.py writes the others')
            lang = dict(model="English", whisper="en", calm=CALM_EN,
                        ref="yeah, I don't know. I think they're going long again, like last time. we can wait a bit and see. who has the bomb, by the way?",
                        bake="yeah, so, I think we play this round slow. they've got no money, so, uh, they're probably just gonna rush us.")
        else:
            b = BASE[code]
            lang = dict(model=b["model"], whisper=b["whisper"], calm=b["calm"], ref=b["ref"], bake=b["bake"])
        lang.update(native_cast=code != "en", voices=voices)
        cast["langs"][code] = lang
    json.dump(cast, open(out, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    n = sum(len(v["voices"]) for v in cast["langs"].values())
    print(n, "voices,", vid - ID0, "ids from", ID0)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "cast_ages.json")
