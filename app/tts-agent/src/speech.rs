//! What a chat line is said like in its own language: which language the model is told (the line's, as bot
//! chat wrote it, never guessed from its letters), and the spoken text. Chat text-speak is said the way
//! players say it on a mic ("vllt" -> "vielleicht", "спс" -> "спасибо", "ㄱㄱ" -> "고고"), English game words
//! inside another language are spelled the way that language's players say them, laughs are laughed. Slang,
//! phonetic spellings people really talk in ("nix", "щас", "pa", "chui") and swearing stay as they are: only what
//! can't be read aloud as written changes. The line shown in chat keeps everything; this is only what's said.

/// A language the voice model speaks
pub struct Lang {
    /// the model's name for it (qwentts' codec table)
    pub model: &'static str,
    /// the game's codes for it (gm_botchat's folders and AMX Mod X codes)
    codes: &'static [&'static str],
    /// whole words (Latin or Cyrillic letters, digits) -> how they're said
    words: &'static [(&'static str, &'static str)],
    /// runs in CJK, kana or Korean letters -> how they're said (anywhere in the run)
    runs: &'static [(&'static str, &'static str)],
    /// a laugh typed ("lol" aside: people say "lol") -> this
    laugh: &'static str,
    /// English place names and callout words (whole words, any case) -> how that language's players say them
    places: &'static [(&'static str, &'static str)],
}

/// The languages the model speaks, by the game's codes (the other bot chat languages can't be said)
pub static LANGS: &[Lang] = &[
    Lang { model: "english", codes: &["en"], words: EN, runs: &[], laugh: "haha", places: &[] },
    Lang { model: "german", codes: &["de"], words: DE, runs: &[], laugh: "haha", places: DE_PLACES },
    Lang { model: "spanish", codes: &["es"], words: ES, runs: &[], laugh: "jaja", places: ES_PLACES },
    Lang { model: "portuguese", codes: &["pt-br", "pt-pt", "pt", "bp"], words: PT, runs: &[], laugh: "rárárá", places: PT_PLACES },
    Lang { model: "french", codes: &["fr"], words: FR, runs: &[], laugh: "ha ha", places: FR_PLACES },
    Lang { model: "italian", codes: &["it"], words: IT, runs: &[], laugh: "ahah", places: IT_PLACES },
    Lang { model: "russian", codes: &["ru"], words: RU, runs: &[], laugh: "ха-ха", places: RU_PLACES },
    Lang { model: "chinese", codes: &["zh-cn", "zh-tw", "zh", "cn", "tw"], words: ZH, runs: ZH_RUNS, laugh: "哈哈", places: ZH_PLACES },
    Lang { model: "japanese", codes: &["ja", "jp"], words: JA, runs: JA_RUNS, laugh: "はは", places: JA_PLACES },
    Lang { model: "korean", codes: &["ko", "kr"], words: KO, runs: KO_RUNS, laugh: "하하", places: KO_PLACES },
];

/// The language for a game code ("de", "pt-BR", "zh-TW", ...); None: the model doesn't speak it
pub fn lang(code: &str) -> Option<&'static Lang> {
    let c = code.trim().to_ascii_lowercase();
    LANGS.iter().find(|l| l.codes.contains(&c.as_str()))
}

/// The game's names for a voice's language in voices.ini (the plugin before 2.0 sent these, not the line's)
pub fn legacy_name(field: &str) -> bool {
    ["English", "German", "Russian", "Portuguese", "French", "Spanish", "Italian", "Japanese", "Korean", "Chinese"].contains(&field)
}

// ---- the tables -------------------------------------------------------------------------------------
// From the bot chat's own style.ini (each [_short] the other way round: the word the bot meant) and what
// players type on pubs. Only what can't be said as written; keys are lowercase.

static EN: &[(&str, &str)] = &[
    ("thx", "thanks"), ("ty", "thank you"), ("tyty", "thank you"), ("tysm", "thank you so much"), ("pls", "please"), ("plz", "please"),
    ("ns", "nice shot"), ("nt", "nice try"), ("wp", "well played"), ("gj", "good job"), ("np", "no problem"), ("gl", "good luck"),
    ("hf", "have fun"), ("glhf", "good luck, have fun"), ("ggwp", "G G, well played"), ("idk", "I don't know"), ("omw", "on my way"),
    ("nvm", "never mind"), ("imo", "in my opinion"), ("tbh", "to be honest"), ("sry", "sorry"), ("srry", "sorry"), ("mb", "my bad"),
    ("myb", "my bad"), ("u", "you"), ("ur", "your"), ("r", "are"), ("k", "okay"), ("kk", "okay"), ("w8", "wait"), ("cya", "see ya"),
    ("hp", "H P"), ("1hp", "one H P"), ("afk", "A F K"), ("wtf", "what the fuck"), ("wtff", "what the fuck"), ("ffs", "for fuck's sake"),
    ("omg", "oh my god"), ("omfg", "oh my fucking god"), ("stfu", "shut the fuck up"), ("gtfo", "get the fuck out"), ("ct", "C T"),
    ("cts", "C Ts"), ("ts", "Ts"), ("tk", "team kill"), ("xd", "haha"), ("lmao", "haha"), ("lmfao", "haha"), ("rofl", "haha"),
];

static DE: &[(&str, &str)] = &[
    ("vllt", "vielleicht"), ("vlt", "vielleicht"), ("ka", "keine Ahnung"), ("kp", "kein Plan"), ("thx", "danke"), ("ty", "danke"),
    ("pls", "bitte"), ("plz", "bitte"), ("sry", "sorry"), ("mom", "Moment"), ("ns", "nice shot"), ("nt", "nice try"),
    ("wp", "well played"), ("gj", "good job"), ("gl", "good luck"), ("hf", "have fun"), ("glhf", "good luck, have fun"), ("np", "kein Problem"),
    ("afk", "A F K"), ("brb", "bin gleich wieder da"), ("wtf", "what the fuck"), ("omg", "oh mein Gott"), ("n8", "Nacht"), ("hp", "HP"),
    ("1hp", "ein HP"), ("mmn", "meiner Meinung nach"), ("evtl", "eventuell"), ("bzw", "beziehungsweise"), ("usw", "und so weiter"),
    ("ggf", "gegebenenfalls"), ("ct", "CT"), ("cts", "CTs"), ("tk", "Teamkill"), ("xd", "haha"), ("rofl", "haha"), ("k", "okay"), ("kk", "okay"),
];

static ES: &[(&str, &str)] = &[
    ("xfa", "por favor"), ("pf", "por favor"), ("q", "que"), ("xq", "porque"), ("pq", "porque"), ("tmb", "también"),
    ("tb", "también"), ("dsp", "después"), ("msj", "mensaje"), ("nd", "nada"), ("bno", "bueno"), ("hno", "hermano"), ("grax", "gracias"),
    ("thx", "gracias"), ("ty", "gracias"), ("pls", "por favor"), ("plz", "por favor"), ("ns", "nice shot"), ("nt", "nice try"),
    ("wp", "well played"), ("gl", "good luck"), ("hf", "have fun"), ("afk", "A F K"), ("wtf", "what the fuck"), ("sry", "sorry"),
    ("tqm", "te quiero mucho"), ("ctm", "concha tu madre"), ("hdp", "hijo de puta"), ("ptm", "puta madre"), ("x", "por"), ("k", "ok"), ("kk", "ok"), ("hp", "H P"), ("1hp", "un H P"), ("ct", "C T"), ("tk", "team kill"),
    ("xd", "jaja"), ("lol", "lol"), ("ntp", "no te preocupes"), ("nse", "no sé"), ("bn", "bien"),
];

static PT: &[(&str, &str)] = &[
    ("vc", "você"), ("vcs", "vocês"), ("tb", "também"), ("tbm", "também"), ("pq", "porque"), ("blz", "beleza"), ("vlw", "valeu"),
    ("flw", "falou"), ("obg", "obrigado"), ("q", "que"), ("n", "não"), ("td", "tudo"), ("mt", "muito"), ("mto", "muito"),
    ("hj", "hoje"), ("pfv", "por favor"), ("pf", "por favor"), ("sff", "se faz favor"), ("msm", "mesmo"), ("qq", "qualquer"), ("qd", "quando"),
    ("oq", "o que"), ("crl", "caralho"), ("crlh", "caralho"), ("vtnc", "vai tomar no cu"), ("tnc", "tomar no cu"), ("fdp", "filho da puta"), ("eae", "e aí"), ("ctz", "certeza"), ("tmj", "tamo junto"), ("vdd", "verdade"), ("cmg", "comigo"), ("ngm", "ninguém"),
    ("agr", "agora"), ("dps", "depois"), ("kd", "cadê"), ("fds", "foda-se"), ("pqp", "puta que pariu"), ("vsf", "vai se foder"),
    ("thx", "valeu"), ("ty", "valeu"), ("pls", "por favor"), ("plz", "por favor"), ("ns", "nice shot"), ("nt", "nice try"), ("wp", "well played"),
    ("gl", "good luck"), ("hf", "have fun"), ("afk", "A F K"), ("wtf", "what the fuck"), ("sry", "sorry"), ("k", "ok"), ("kk", "ok"),
    ("hp", "H P"), ("1hp", "um H P"), ("ct", "C T"), ("tk", "team kill"), ("xd", "rárárá"), ("rsrs", "rárárá"), ("rs", "rárárá"),
];

static FR: &[(&str, &str)] = &[
    ("stp", "s'il te plaît"), ("svp", "s'il vous plaît"), ("pk", "pourquoi"), ("pq", "pourquoi"), ("koi", "quoi"), ("bcp", "beaucoup"),
    ("qqn", "quelqu'un"), ("qqch", "quelque chose"), ("tjrs", "toujours"), ("tjs", "toujours"), ("tlm", "tout le monde"), ("jsp", "je sais pas"),
    ("dac", "d'accord"), ("slt", "salut"), ("dsl", "désolé"), ("c", "c'est"), ("ajd", "aujourd'hui"), ("cv", "ça va"), ("tkt", "t'inquiète"),
    ("osef", "on s'en fout"), ("pb", "problème"), ("vrmt", "vraiment"), ("mtn", "maintenant"), ("ds", "dans"), ("jpp", "j'en peux plus"),
    ("tg", "ta gueule"), ("ntm", "nique ta mère"), ("fdp", "fils de pute"), ("bg", "beau gosse"), ("wsh", "wesh"), ("pr", "pour"),
    ("thx", "merci"), ("ty", "merci"), ("mrc", "merci"), ("pls", "s'il te plaît"), ("plz", "s'il te plaît"), ("ns", "nice shot"),
    ("nt", "nice try"), ("wp", "well played"), ("gl", "good luck"), ("hf", "have fun"), ("afk", "A F K"), ("wtf", "what the fuck"),
    ("k", "ok"), ("kk", "ok"), ("hp", "H P"), ("1hp", "un H P"), ("ct", "C T"), ("tk", "team kill"), ("mdr", "ha ha"), ("mdrr", "ha ha"),
    ("mdrrr", "ha ha"), ("ptdr", "ha ha"), ("xd", "ha ha"),
];

static IT: &[(&str, &str)] = &[
    ("xké", "perché"), ("xke", "perché"), ("xk", "perché"), ("x", "per"), ("ke", "che"), ("cmq", "comunque"), ("grz", "grazie"),
    ("nn", "non"), ("nnt", "niente"), ("msg", "messaggio"), ("qlcs", "qualcosa"), ("tt", "tutto"), ("anke", "anche"), ("qsto", "questo"),
    ("tvb", "ti voglio bene"), ("cvd", "ci vediamo"), ("sn", "sono"), ("cm", "come"), ("dv", "dove"), ("qnd", "quando"),
    ("thx", "grazie"), ("ty", "grazie"), ("pls", "please"), ("plz", "please"), ("ns", "nice shot"), ("nt", "nice try"), ("wp", "well played"),
    ("gl", "good luck"), ("hf", "have fun"), ("afk", "A F K"), ("wtf", "what the fuck"), ("k", "ok"), ("kk", "ok"), ("hp", "H P"),
    ("1hp", "un H P"), ("ct", "C T"), ("tk", "team kill"), ("asd", "ahah"), ("asdasd", "ahah"), ("xd", "ahah"),
];

static RU: &[(&str, &str)] = &[
    ("спс", "спасибо"), ("пж", "пожалуйста"), ("пжл", "пожалуйста"), ("плз", "плиз"), ("хз", "хэ зэ"), ("кк", "окей"), ("ок", "окей"),
    ("нс", "найс шот"), ("нт", "найс трай"), ("вп", "вэ пэ"), ("гл", "гуд лак"), ("мб", "может быть"), ("бб", "бай бай"), ("хп", "хэ пэ"),
    ("1хп", "один хэ пэ"), ("кт", "кэ тэ"), ("тт", "тэ тэ"), ("тк", "тимкилл"), ("гг", "гэ гэ"), ("сорян", "сорян"), ("спок", "спокойной"),
    ("ппц", "пипец"),
    // English words typed in Russian lines: as Russian players say them
    ("thanks", "сэнкс"), ("thx", "сэнкс"), ("hack", "хак"), ("wtf", "вэ тэ эф"), ("ns", "найс шот"), ("nt", "найс трай"), ("tk", "тимкилл"),
    ("trash", "треш"), ("lucky", "лаки"), ("back", "бэк"), ("sorry", "сорри"), ("ok", "окей"), ("gg", "гэ гэ"), ("awp", "авп"), ("lol", "лол"),
    ("irl", "в реале"), ("hp", "хэ пэ"), ("ct", "кэ тэ"), ("noob", "нуб"), ("rush", "раш"), ("eco", "эко"), ("nice", "найс"), ("go", "го"),
    ("xd", "ха-ха"),
];

static ZH: &[(&str, &str)] = &[
    ("3q", "三Q"), ("88", "拜拜"), ("886", "拜拜了"), ("881", "掰掰"), ("sb", "傻逼"), ("nb", "牛逼"), ("kao", "靠"), ("tmd", "他妈的"),
    ("233", "哈哈哈"), ("2333", "哈哈哈"), ("23333", "哈哈哈"), ("xd", "哈哈"), ("xddd", "哈哈"), ("orz", ""), ("ns", "nice"), ("wb", "欢迎回来"),
    ("k", "OK"), ("kk", "OK"), ("ok", "OK"), ("gg", "GG"), ("ggwp", "GG"), ("hp", "HP"), ("ct", "CT"), ("tk", "TK"), ("sry", "sorry"),
    ("thx", "谢了"), ("wp", "打得好"), ("gj", "干得好"), ("gl", "good luck"), ("hf", "have fun"), ("nt", "nice try"),
];
static ZH_RUNS: &[(&str, &str)] = &[("ㄉ", "的"), ("ㄇ", "嗎"), ("ㄚ", "啊"), ("ㄛ", "喔"), ("ㄏㄏ", "呵呵"), ("ㄅ", "吧"), ("囧", "")];

static JA: &[(&str, &str)] = &[
    ("w", "はは"), ("ww", "はは"), ("www", "ははは"), ("wwww", "ははは"), ("39", "サンキュー"), ("k", "おけ"), ("ok", "オーケー"),
    ("gg", "ジージー"), ("ggwp", "ジージー"), ("ns", "ナイスショット"), ("nt", "ナイストライ"), ("gj", "グッジョブ"), ("wp", "ナイス"),
    ("hp", "エイチピー"), ("1hp", "エイチピーいち"), ("orz", ""), ("xd", "はは"), ("lol", "笑"), ("thx", "サンクス"), ("sry", "すまん"),
    ("ct", "シーティー"), ("tk", "チームキル"), ("bot", "ボット"), ("lag", "ラグ"),
];
static JA_RUNS: &[(&str, &str)] = &[("おk", "おけ"), ("ノシ", "バイバイ"), ("乙", "おつ"), ("ﾜﾛﾀ", "わろた"), ("ワロタ", "わろた")];

static KO: &[(&str, &str)] = &[
    ("gg", "지지"), ("ns", "나이스샷"), ("nt", "나이스 트라이"), ("ok", "오케이"), ("k", "오케이"), ("hp", "에이치피"), ("thx", "땡스"),
    ("sry", "쏘리"), ("ct", "씨티"), ("tk", "팀킬"), ("xd", "하하"), ("awp", "에땁"),
];
static KO_RUNS: &[(&str, &str)] = &[
    ("ㅇㅋㅇㅋ", "오케이 오케이"), ("ㄴㅇㅅ", "나이스"), ("ㄳ", "감사"), ("ㄱㅅ", "고마워"), ("ㅈㅅ", "죄송"), ("ㅇㅇ", "응응"), ("ㅇㅋ", "오케이"),
    ("ㄴㄴ", "노노"), ("ㅎㅇ", "하이"), ("ㅂㅂ", "바이바이"), ("ㅅㄱ", "수고"), ("ㅅㅂ", "시발"), ("ㅂㅅ", "병신"), ("ㄱㄱ", "고고"),
    ("ㅊㅋ", "축하해"), ("ㄱㅊ", "괜찮아"), ("ㅈㅈ", "지지"), ("ㅇ", "응"), ("ㄱ", "고"),
];

// English place names (the nav's, as gm_botchat fills {place}: "long a", "mid doors", "ct spawn") and "low" inside
// another language: the model reads them with that language's letters ("long a" came out "longa", "лонг", "浪诶";
// "re low" was heard "reloj"). Spelled here the way that language's players say them, picked by Whisper (told the
// language) hearing the place in the clip: experiments/bot-voice/langs/callx.py, both rounds. A lone "a" is a word
// in Spanish, Portuguese, Italian and French ("vamos a b"): only Russian, Chinese, Japanese and Korean, where a
// Latin "a" can only be the site, spell it alone.
// (Spanish "re low": "low" after "re" ran into "reloj" however it was spelled, "re, low" and "re LOW" too; "muy low"
// was heard right every time, so "re low" is said "muy low": the same slang, and "re" keeps its place elsewhere)
static DE_PLACES: &[(&str, &str)] = &[("long a", "Long A"), ("long b", "Long B"), ("low", "Low")];
static ES_PLACES: &[(&str, &str)] = &[("long a", "long A"), ("long b", "long B"), ("mid doors", "Mid Doors"), ("re low", "muy low")];
static PT_PLACES: &[(&str, &str)] = &[("long a", "long A"), ("long b", "long B"), ("mid doors", "Mid Doors"), ("ct spawn", "CT spawn"), ("t spawn", "T spawn")];
static FR_PLACES: &[(&str, &str)] = &[("long a", "Long A"), ("long b", "Long B"), ("low", "lo")];
static IT_PLACES: &[(&str, &str)] = &[("long a", "long A"), ("long b", "long B"), ("mid doors", "Mid Doors"), ("ct spawn", "ci ti spaun"), ("t spawn", "ti spaun"), ("b", "bi")];
static RU_PLACES: &[(&str, &str)] = &[
    ("long a", "лонг эй"), ("long b", "лонг би"), ("mid doors", "мид дорс"), ("ct spawn", "кэ тэ спавн"), ("t spawn", "тэ спавн"), ("top mid", "топ мид"),
    ("long", "лонг"), ("short", "шорт"), ("mid", "мид"), ("tunnels", "тоннели"), ("a", "А"), ("b", "Б"),
];
static ZH_PLACES: &[(&str, &str)] = &[("long a", "A大"), ("mid doors", "中门"), ("mid", "中路"), ("ct spawn", "警家"), ("t spawn", "匪家"), ("tunnels", "地道")];
static JA_PLACES: &[(&str, &str)] = &[
    ("long a", "ロングA"), ("long b", "ロングB"), ("mid doors", "ミッドドアーズ"), ("ct spawn", "CTスポーン"), ("t spawn", "Tスポーン"), ("long", "ロング"),
    ("short", "ショート"), ("mid", "ミッド"), ("tunnels", "トンネル"),
];
static KO_PLACES: &[(&str, &str)] = &[("long a", "롱 에이"), ("long b", "롱 비"), ("mid doors", "미드 도어"), ("ct spawn", "씨티 스폰"), ("t spawn", "티 스폰"), ("long", "롱"), ("mid", "미드"), ("tunnels", "터널")];

/// The place table's phrases replaced where they stand as whole words (any case)
fn respell_places(text: &str, places: &[(&str, &str)]) -> String {
    let mut t = text.to_string();
    let mut table: Vec<&(&str, &str)> = places.iter().collect();
    table.sort_by_key(|(from, _)| std::cmp::Reverse(from.len()));
    for (from, to) in table {
        let mut out = String::with_capacity(t.len());
        let low = t.to_ascii_lowercase();
        let tb = t.as_bytes();
        let mut i = 0;
        while i < tb.len() {
            let at = low[i..].find(from).map(|k| i + k);
            let Some(k) = at else { break };
            let end = k + from.len();
            // (a word's edge: not a letter, digit or apostrophe of a Latin/Cyrillic word; a Chinese or Japanese character
            // next to it is an edge, "小心long a")
            let word = |c: char| (c.is_alphanumeric() && kind(c) == Kind::Word) || c == '\'';
            let before = t[..k].chars().next_back();
            let after = t[end..].chars().next();
            if !before.is_some_and(word) && !after.is_some_and(word) {
                out.push_str(&t[i..k]);
                out.push_str(to);
            } else {
                out.push_str(&t[i..end]);
            }
            i = end;
        }
        out.push_str(&t[i..]);
        t = out;
    }
    t
}

// ---- the spoken text ----------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    /// Latin, Cyrillic or Greek letters, digits, apostrophes
    Word,
    /// Chinese characters, kana, Korean syllables and letters
    Han,
    Other,
}

fn kind(c: char) -> Kind {
    let u = c as u32;
    if (0x3040..=0x30FF).contains(&u) || (0x3400..=0x4DBF).contains(&u) || (0x4E00..=0x9FFF).contains(&u) || (0xF900..=0xFAFF).contains(&u)
        || (0xAC00..=0xD7A3).contains(&u) || (0x3131..=0x318E).contains(&u) || (0x3100..=0x312F).contains(&u) || (0xFF66..=0xFF9F).contains(&u)
        || u >= 0x20000 && u <= 0x2FFFF
    {
        Kind::Han
    } else if c.is_alphanumeric() || c == '\'' || c == '’' {
        Kind::Word
    } else {
        Kind::Other
    }
}

/// Full-width ASCII ("ｗｗｗ", "ＯＫ") as plain
fn narrow(c: char) -> char {
    let u = c as u32;
    if (0xFF01..=0xFF5E).contains(&u) {
        char::from_u32(u - 0xFEE0).unwrap_or(c)
    } else {
        c
    }
}

/// A typed laugh: haha, hehe, jaja, kkkk, rsrs, ahah, xd, lool... (letters repeated, nothing else)
fn is_laugh(w: &str) -> bool {
    let w = w.to_lowercase();
    let only = |set: &str| w.chars().all(|c| set.contains(c));
    // (two of the laugh's consonant at least: "aha", "jaa" and "аха" are words)
    let n = |c: char| w.chars().filter(|x| *x == c).count();
    (only("ha") && n('h') >= 2 && n('a') >= 1)
        || (only("he") && n('h') >= 2 && n('e') >= 1)
        || (only("hi") && n('h') >= 2 && n('i') >= 2)
        || (only("ja") && n('j') >= 2 && n('a') >= 1)
        || (only("je") && n('j') >= 2 && n('e') >= 1)
        || (only("k") && w.len() >= 3)
        || (only("rs") && n('r') >= 2 && n('s') >= 2)
        || (w.starts_with('x') && w.len() >= 2 && w[1..].chars().all(|c| c == 'd'))
        || (only("ахы") && n('х') >= 2)
        || (only("гы") && n('г') >= 2)
        || w.starts_with("huehue")
        || (only("w") && w.len() >= 2)
}

/// Runs of Korean letters typed as laughs (ㅋㅋㅋ, ㅎㅎ) and Japanese ｗ
fn han_laugh(run: &str) -> bool {
    run.chars().count() >= 2 && (run.chars().all(|c| c == 'ㅋ') || run.chars().all(|c| c == 'ㅎ'))
}

/// The text as said in that language (see the module's note)
pub fn spoken(text: &str, l: &Lang) -> String {
    let mut text: String = text.chars().map(narrow).collect();
    text = respell_places(&text, l.places);
    // (the runs' table first, longest first: some mix scripts, "おk")
    let mut runs_table: Vec<&(&str, &str)> = l.runs.iter().collect();
    runs_table.sort_by_key(|(from, _)| std::cmp::Reverse(from.chars().count()));
    for (from, to) in runs_table {
        if text.contains(from) {
            text = text.replace(from, to);
        }
    }
    // split into runs of one kind
    let mut runs: Vec<(Kind, String)> = Vec::new();
    for c in text.chars() {
        let k = kind(c);
        match runs.last_mut() {
            Some((lk, s)) if *lk == k && k != Kind::Other => s.push(c),
            _ => runs.push((k, c.to_string())),
        }
    }
    let mut out = String::new();
    for (k, run) in runs {
        match k {
            Kind::Word => {
                let low = run.to_lowercase();
                // (a number run into a word: "4hp" -> "4" "hp")
                let digits = low.chars().take_while(char::is_ascii_digit).count();
                if let Some((_, said)) = l.words.iter().find(|(w, _)| *w == low) {
                    out.push_str(said);
                } else if let Some((_, said)) = (digits > 0 && digits < low.len()).then(|| l.words.iter().find(|(w, _)| *w == &low[digits..])).flatten() {
                    out.push_str(&low[..digits]);
                    out.push(' ');
                    out.push_str(said);
                } else if is_laugh(&low) && low != "lol" {
                    // (a laugh in the language's own letters is said as typed, "jajaja", "хахах"; others,
                    // "kkkk", "xd", "rsrs", as the language laughs)
                    let own: Vec<char> = l.laugh.chars().filter(|c| c.is_alphabetic()).collect();
                    out.push_str(if low.chars().all(|c| own.contains(&c)) { &run } else { l.laugh });
                } else {
                    out.push_str(&run);
                }
            }
            Kind::Han => {
                if han_laugh(&run) {
                    out.push_str(if run.contains('ㅋ') { "크크크" } else { "흐흐" });
                    continue;
                }
                // (Korean letters left alone can't be said: dropped)
                let s: String = run.chars().filter(|c| !(0x3131..=0x318E).contains(&(*c as u32))).collect();
                out.push_str(&s);
            }
            Kind::Other => {
                // emoticons and repeated marks aren't said: ":)", "^^", ")))", "xD" handled above
                out.push_str(&run);
            }
        }
    }
    let out = drop_emoticons(&out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// ":)", ":D", "^^", "^_^", ")))", "<3", "o/" and the like out of the spoken text
fn drop_emoticons(s: &str) -> String {
    let mut t = s.to_string();
    for e in [":)", ":-)", ":(", ":-(", ":D", ":-D", ":P", ":p", ";)", ";-)", "^^", "^_^", "<3", ":/", ":o", ":O", "=)", "o/", "\\o", "(:", "):"] {
        t = t.replace(e, " ");
    }
    // ")))" and "(((" (Russian smileys), a lone ")"
    let mut out = String::with_capacity(t.len());
    let cs: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == ')' || cs[i] == '(' {
            let mut j = i;
            while j < cs.len() && cs[j] == cs[i] {
                j += 1;
            }
            let opened = cs[..i].iter().filter(|c| **c == '(').count() > cs[..i].iter().filter(|c| **c == ')').count();
            if j - i >= 2 || (cs[i] == ')' && !opened) {
                out.push(' ');
                i = j;
                continue;
            }
        }
        out.push(cs[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn say(code: &str, t: &str) -> String {
        spoken(t, lang(code).unwrap())
    }

    #[test]
    fn languages_by_the_games_codes() {
        assert_eq!(lang("de").unwrap().model, "german");
        assert_eq!(lang("pt-BR").unwrap().model, "portuguese");
        assert_eq!(lang("pt-PT").unwrap().model, "portuguese");
        assert_eq!(lang("zh-TW").unwrap().model, "chinese");
        assert_eq!(lang("zh-CN").unwrap().model, "chinese");
        assert_eq!(lang("en").unwrap().model, "english");
        assert_eq!(lang("ja").unwrap().model, "japanese");
        assert_eq!(lang("ko").unwrap().model, "korean");
        for none in ["pl", "tr", "uk", "lv", "cs", "nl", "sv", "vi", "", "English"] {
            assert!(lang(none).is_none(), "{none}");
        }
        assert!(legacy_name("English") && legacy_name("German") && !legacy_name("de"));
    }

    #[test]
    fn text_speak_is_said_in_full() {
        assert_eq!(say("de", "hehe thx"), "haha danke");
        assert_eq!(say("de", "vllt nächste runde, ka"), "vielleicht nächste runde, keine Ahnung");
        // (spoken colloquial forms stay: that's how it's said)
        assert_eq!(say("de", "nix los hier, is halt so"), "nix los hier, is halt so");
        assert_eq!(say("pt-BR", "vlw mano, hj tá mt fácil"), "valeu mano, hoje tá muito fácil");
        assert_eq!(say("pt-BR", "kkkkk"), "rárárá");
        assert_eq!(say("ru", "спс брат)))"), "спасибо брат");
        assert_eq!(say("ru", "хз щас"), "хэ зэ щас");
        assert_eq!(say("es", "jajaja q onda"), "jajaja que onda");
        assert_eq!(say("fr", "mdr jsp"), "ha ha je sais pas");
        assert_eq!(say("it", "asd nn lo so"), "ahah non lo so");
        assert_eq!(say("ko", "ㅋㅋㅋ ㅇㅋ ㄱㄱ"), "크크크 오케이 고고");
        assert_eq!(say("ja", "ｗｗｗ おk"), "ははは おけ");
        assert_eq!(say("zh-CN", "3q 兄弟"), "三Q 兄弟");
        assert_eq!(say("zh-TW", "好ㄉ"), "好的");
        // swearing stays, spelled out the way it's said
        assert_eq!(say("pt-BR", "pqp"), "puta que pariu");
        assert_eq!(say("pt-PT", "FODA-SE CRL"), "FODA-SE caralho");
        assert_eq!(say("fr", "tg fdp"), "ta gueule fils de pute");
        assert_eq!(say("ko", "ㅅㅂ"), "시발");
        assert_eq!(say("en", "wtf ffs"), "what the fuck for fuck's sake");
        // "lol" is said "lol"
        assert_eq!(say("de", "lol ok"), "lol ok");
        // emoticons aren't said
        assert_eq!(say("en", "gg :) ^^"), "gg");
        assert_eq!(say("en", "(i think) ok"), "(i think) ok");
    }

    #[test]
    fn places_are_spelled_as_players_say_them() {
        assert_eq!(say("ru", "аккуратно long a"), "аккуратно лонг эй");
        assert_eq!(say("ru", "на mid doors, видел как шли"), "на мид дорс, видел как шли");
        assert_eq!(say("ru", "все на b"), "все на Б");
        assert_eq!(say("de", "vorsicht long a"), "vorsicht Long A");
        assert_eq!(say("de", "ganz low"), "ganz Low");
        assert_eq!(say("es", "está re low"), "está muy low");
        assert_eq!(say("es", "re bien"), "re bien");
        assert_eq!(say("zh-CN", "小心 long a"), "小心 A大");
        assert_eq!(say("zh-TW", "mid doors 看到他們走過去"), "中门 看到他們走過去");
        // (glued to Chinese characters, as zh-TW's lines write it: "小心{place}")
        assert_eq!(say("zh-TW", "小心long a"), "小心A大");
        assert_eq!(say("ja", "long a 注意"), "ロングA 注意");
        assert_eq!(say("ko", "long a 조심"), "롱 에이 조심");
        assert_eq!(say("it", "tutti su b"), "tutti su bi");
        // a lone "a" is a Spanish word: only "long a" is the place
        assert_eq!(say("es", "vamos a b, ojo long a"), "vamos a b, ojo long A");
        // whole words only: "along", "middle", "blow" stay
        assert_eq!(say("de", "along the middle, blow"), "along the middle, blow");
        assert_eq!(say("ru", "lowkey"), "lowkey");
        // English lines are said as they are
        assert_eq!(say("en", "careful long a"), "careful long a");
    }

    #[test]
    fn hp_is_said_as_letters() {
        assert_eq!(say("de", "er hat 4 hp"), "er hat 4 HP");
        assert_eq!(say("en", "hes 4 hp"), "hes 4 H P");
        assert_eq!(say("ru", "у него 4 хп"), "у него 4 хэ пэ");
    }
}
