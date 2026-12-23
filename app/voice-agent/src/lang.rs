//! The language people talk in: what Whisper is told (its language code and a short prompt in
//! that language, so it writes the words, script and gamer terms people use), the lines Whisper
//! makes up on silence in each language, and the fillers the cleanup takes out.
//!
//! English goes through the full cleanup, every other language a light one; the bot chat
//! (gm_botchat) understands it in that language.

/// The languages the app ships, by the app's code ("pt-BR", "zh-CN") or Whisper's ("pt", "zh").
pub const ALL: &[&str] = &["en", "de", "es", "fr", "it", "ja", "ko", "lv", "pl", "pt", "ru", "tr", "uk", "zh"];

/// Whisper's code for a language the app names ("pt-BR" -> "pt", "zh-CN" -> "zh"); English
/// for anything it doesn't know (and for "auto": Whisper guessing on short lines misfires).
pub fn whisper(code: &str) -> &'static str {
    let c = code.trim().to_ascii_lowercase();
    let base = c.split(['-', '_']).next().unwrap_or("");
    // ("ua" is AMX Mod X's code for Ukrainian)
    let base = if base == "ua" { "uk" } else { base };
    ALL.iter().find(|l| **l == base).copied().unwrap_or("en")
}

/// What Whisper is told before each line: that it's Counter-Strike team voice, who's playing,
/// and the words players use (place names and guns stay as players say them, in English).
pub fn hint(lang: &str, names: &[String]) -> String {
    hint_as(lang, names, "full")
}

/// The prompt in one of the forms the tests compare (ls-voice --files --hint): "full" (with a
/// few example orders in the language), "terms" (without them), "none".
pub fn hint_as(lang: &str, names: &[String], how: &str) -> String {
    if how == "none" {
        return String::new();
    }
    let n = names.join(", ");
    let places = "A, B, long, short, mid, catwalk, tunnels, CT spawn, T spawn, ramp, banana, apartments, heaven, vents";
    let guns = "AWP, AK, M4, deagle, eco, force, rush, flash, smoke";
    // (what it is, "players", "places", a few orders said the way players say them)
    let (what, players, at, orders) = match lang {
        "de" => ("Counter-Strike Team-Voice.", "Spieler", "Orte", "Kommt her, folgt mir, rush B, wartet hier."),
        "es" => ("Voz de equipo de Counter-Strike.", "Jugadores", "Lugares", "Ven aquí, seguidme, rush B, esperad aquí."),
        "fr" => ("Voix d'équipe de Counter-Strike.", "Joueurs", "Lieux", "Viens là, suivez-moi, rush B, attendez ici."),
        "it" => ("Voce di squadra di Counter-Strike.", "Giocatori", "Posti", "Vieni qui, seguitemi, rush B, aspettate qui."),
        "ko" => ("카운터 스트라이크 팀 보이스.", "플레이어", "장소", "이리 와, 다들 따라와, B 러쉬, 여기서 기다려."),
        "lv" => ("Counter-Strike komandas balss.", "Spēlētāji", "Vietas", "Nāc šurp, sekojiet man, rush B, gaidiet šeit."),
        "pl" => ("Głos drużyny w Counter-Strike.", "Gracze", "Miejsca", "Chodź tu, chodźcie za mną, rush B, czekajcie tu."),
        "pt" => ("Voz do time no Counter-Strike.", "Jogadores", "Lugares", "Vem aqui, me sigam, rush B, esperem aqui."),
        "ru" => ("Голосовой чат команды в Counter-Strike.", "Игроки", "Места", "Иди сюда, все за мной, раш Б, ждите здесь."),
        "tr" => ("Counter-Strike takım sesi.", "Oyuncular", "Yerler", "Buraya gel, herkes beni takip etsin, rush B, burada bekleyin."),
        "uk" => ("Голосовий чат команди в Counter-Strike.", "Гравці", "Місця", "Іди сюди, всі за мною, раш Б, чекайте тут."),
        // (in Simplified Chinese, so Whisper writes that and not Traditional)
        "zh" => {
            let o = if how == "full" { "过来，大家跟我走，冲B，在这里等。" } else { "" };
            return format!("反恐精英团队语音。玩家：{n}。地点：A点、B点、中路、长廊、短廊、CT出生点、T出生点。{guns}。{o}");
        }
        // (Japanese has no spaces either: its own punctuation, the places as players say them)
        "ja" => {
            let o = if how == "full" { "こっち来て、みんなついてきて、Bにラッシュ、ここで待って。" } else { "" };
            return format!("カウンターストライクのチームボイス。プレイヤー：{n}。場所：Aサイト、Bサイト、ミッド、ロング、ショート、CTスポーン、Tスポーン。{guns}。{o}");
        }
        _ => {
            // (the names last: Whisper keeps the end of a long prompt, and leans on what's nearest. No orders
            // to one by name in it: on noise Whisper can write its prompt back)
            return format!(
                "Counter-Strike team voice. Places: A site, B site, bomb site, long, short, mid, catwalk, tunnels, ct spawn, t spawn, \
                 ramp, banana, apartments, pit, heaven, vents. AWP, AK, M4, deagle, C4, rotate, plant, defuse, rush, eco, force, save, \
                 flash, smoke, nade. Conga line, single file. Players: {n}."
            )
        }
    };
    let orders = if how == "full" { format!(" {orders}") } else { String::new() };
    format!("{what} {players}: {n}. {at}: {places}. {guns}.{orders}")
}

/// Lines Whisper writes on silence and noise in each language (from the subtitles it learned
/// on), lowercased, without the end's punctuation. A line that is one of these, or starts with
/// one of the `credits`, is dropped.
pub fn made_up(lang: &str) -> &'static [&'static str] {
    match lang {
        "de" => &["danke", "danke schön", "danke fürs zuschauen", "vielen dank", "tschüss", "untertitel", "musik"],
        "es" => &["gracias", "muchas gracias", "gracias por ver", "gracias por ver el video", "adiós", "música", "subtítulos"],
        "fr" => &["merci", "merci beaucoup", "merci d'avoir regardé", "merci de votre attention", "au revoir", "musique", "sous-titres"],
        "it" => &["grazie", "grazie mille", "grazie per la visione", "grazie per l'attenzione", "ciao", "musica", "sottotitoli"],
        "ja" => &["ありがとうございました", "ご視聴ありがとうございました", "おやすみなさい", "音楽", "字幕"],
        "ko" => &["감사합니다", "시청해주셔서 감사합니다", "시청해 주셔서 감사합니다", "음악", "자막"],
        "lv" => &["paldies", "paldies par uzmanību", "mūzika"],
        "pl" => &["dziękuję", "dzięki", "dziękuję za uwagę", "do widzenia", "muzyka", "napisy"],
        "pt" => &["obrigado", "obrigada", "obrigado por assistir", "tchau", "música", "legendas"],
        "ru" => &["спасибо", "спасибо за просмотр", "продолжение следует", "пока", "музыка", "субтитры"],
        "tr" => &["teşekkürler", "teşekkür ederim", "izlediğiniz için teşekkürler", "altyazı", "müzik"],
        "uk" => &["дякую", "дякую за перегляд", "дякую за увагу", "музика", "субтитри"],
        "zh" => &["谢谢", "谢谢观看", "谢谢大家", "音乐", "字幕"],
        _ => &[],
    }
}

/// The starts of subtitle credits Whisper makes up (any language: they turn up in all of them).
pub const CREDITS: &[&str] = &[
    "subtitles by", "amara.org", "untertitel im auftrag", "untertitel von", "untertitelung", "subtítulos por", "subtítulos realizados",
    "napisy stworzone", "napisy wykonane", "legendas pela", "legendado por", "субтитры сделал", "субтитры создавал", "редактор субтитров",
    "altyazı", "субтитрував", "字幕由", "字幕提供", "字幕志愿者", "请不吝点赞", "明镜与点点", "sous-titres réalisés", "sous-titrage",
    "sous-titres par", "sottotitoli a cura", "sottotitoli creati", "sottotitoli e revisione", "ご視聴ありがとう", "チャンネル登録", "字幕作成",
    "시청해주셔서", "시청해 주셔서", "구독과 좋아요", "mbc 뉴스", "자막 제공",
];

/// Sounds people make between words in each language ("äh", "ну"), as a regex alternative.
pub fn fillers(lang: &str) -> &'static str {
    match lang {
        "de" => "äh+|ähm+|öh+|hm+|mhm",
        "es" => "eh+|em+|ehm+|mm+|este",
        "fr" => "euh+|heu+|hum+|mm+|bah",
        "it" => "ehm+|eh+|uhm+|mm+",
        "ja" => "えーと|えっと|えー+|あのー+|うーん|んー+",
        "ko" => "어+|음+|으음+|엄+",
        "lv" => "ē+|ēm+|hm+|mm+",
        "pl" => "y+|yy+|ee+|eee+|hm+|mm+",
        "pt" => "é+h|hã+|ãh+|hum+|mm+",
        "ru" => "э+|эм+|ээ+|хм+|мм+",
        "tr" => "ı+|ıı+|ee+|hım+|mm+",
        "uk" => "е+|ем+|ее+|хм+|мм+",
        "zh" => "嗯+|呃+",
        _ => "uh+|um+|erm+|uhm+|hmm+",
    }
}

/// Words a line often starts or ends with that aren't for the bots ("bro", "ну", "cara").
pub fn lead_words(lang: &str) -> &'static str {
    match lang {
        "de" => "yo|bro|digga|alter|ey|also|hey",
        "es" => "yo|bro|tío|tio|oye|bueno|hey",
        "fr" => "yo|bro|mec|wesh|bon|alors|hé|eh",
        "it" => "yo|bro|raga|zio|allora|ehi",
        // (Japanese: only before a comma or a space, so "おい" doesn't cut "おいで")
        "ja" => "ねえ|おい|ほら|あの",
        "ko" => "야|저기|자|형|헤이",
        "lv" => "yo|bro|nu|klau|hei",
        "pl" => "yo|bro|ziom|no|dobra|hej|ej",
        "pt" => "yo|bro|mano|cara|tipo|então|ei",
        "ru" => "йо|бро|ну|короче|слушай|эй|так",
        "tr" => "yo|bro|kanka|abi|lan|hey|şey",
        "uk" => "йо|бро|ну|коротше|слухай|гей|так",
        "zh" => "那个|就是|哎|喂|兄弟",
        _ => "yo|bro|dude|ok so|okay so|so|hey|man",
    }
}

pub fn tail_words(lang: &str) -> &'static str {
    match lang {
        "de" => "bro|digga|alter|ey",
        "es" => "bro|tío|tio",
        "fr" => "bro|mec|frère|wesh",
        "it" => "bro|raga|zio|fra",
        "ja" => "ねえ|ね|兄弟",
        "ko" => "형|bro",
        "lv" => "bro",
        "pl" => "bro|ziom",
        "pt" => "bro|mano|cara|né",
        "ru" => "бро|ну",
        "tr" => "bro|kanka|abi|lan",
        "uk" => "бро|ну",
        "zh" => "兄弟|啊|呀",
        _ => "bro|dude|man|yo",
    }
}

/// A word in Cyrillic as Latin letters, for matching bot names Whisper writes in Russian or
/// Ukrainian ("Дерек" -> "derek"). Other words come back as they are.
pub fn latin(word: &str) -> String {
    let mut out = String::new();
    for c in word.chars() {
        let lc: String = c.to_lowercase().collect();
        let t = match lc.as_str() {
            "а" => "a", "б" => "b", "в" => "v", "г" => "g", "ґ" => "g", "д" => "d", "е" => "e", "ё" => "e", "є" => "ye",
            "ж" => "zh", "з" => "z", "и" => "i", "і" => "i", "ї" => "yi", "й" => "y", "к" => "k", "л" => "l", "м" => "m",
            "н" => "n", "о" => "o", "п" => "p", "р" => "r", "с" => "s", "т" => "t", "у" => "u", "ф" => "f", "х" => "h",
            "ц" => "ts", "ч" => "ch", "ш" => "sh", "щ" => "sch", "ъ" => "", "ы" => "y", "ь" => "", "э" => "e", "ю" => "yu",
            "я" => "ya", "'" | "’" => "",
            _ => {
                out.push_str(&lc);
                continue;
            }
        };
        out.push_str(t);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_codes_to_whisper() {
        assert_eq!(whisper("pt-BR"), "pt");
        assert_eq!(whisper("zh-CN"), "zh");
        assert_eq!(whisper("ua"), "uk");
        assert_eq!(whisper("de"), "de");
        assert_eq!(whisper("auto"), "en");
        assert_eq!(whisper("fr"), "fr");
        assert_eq!(whisper("ja"), "ja");
        assert_eq!(whisper("ko-KR"), "ko");
        assert_eq!(whisper("kk"), "en");
        assert_eq!(whisper(""), "en");
    }

    #[test]
    fn every_language_has_its_own_prompt_with_the_names() {
        let names = vec!["Derek".to_string(), "Gill".to_string()];
        let mut seen = std::collections::HashSet::new();
        for l in ALL {
            let h = hint(l, &names);
            assert!(h.contains("Derek, Gill"), "{l}: {h}");
            assert!(seen.insert(h), "{l} has another language's prompt");
        }
    }

    #[test]
    fn cyrillic_names_as_latin() {
        assert_eq!(latin("Дерек"), "derek");
        assert_eq!(latin("Гілл"), "gill");
        assert_eq!(latin("Kale"), "kale");
    }
}
