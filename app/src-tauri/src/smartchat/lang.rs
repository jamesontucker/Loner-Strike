//! The language a chat line is written in, for AI Conversation's replies: a bot answers in the
//! language the person wrote in (the app's language when the line doesn't say: "gg", "ok", a name).
//! Read the way gm_botchat reads a player's line (gm_botchat.sma detect_lang): its letters, then the
//! phrase tables the plugin understands other languages with (plugins/configs/gamemodes/orders/<lang>.ini,
//! built into the app), so the app and the game agree on what a line is in. The same tables put a
//! reply's insults and slurs into English, so the reply filter (reply.rs) catches them in every
//! language the tables cover, never only in English.

use std::sync::OnceLock;

/// The languages bot chat knows, in gm_botchat's order (ls_botlang.inc LS_LANG_DIR; index 0 English):
/// the app's language codes, as AI Conversation's catalog lists a model's languages.
pub const LANGS: [&str; 38] = ["en", "de", "es", "lv", "pl", "pt-BR", "ru", "tr", "uk", "zh-CN", "ro", "bg", "sr", "hr", "cs", "sk", "hu", "lt", "fr", "it", "pt-PT", "kk", "az", "uz", "vi", "id", "mn", "el", "nl", "sv", "fi", "et", "be", "fil", "ms", "zh-TW", "ja", "ko"];

/// Each language's name in English, for a chat model told which one to write in.
const NAMES: [&str; 38] = ["English", "German", "Spanish", "Latvian", "Polish", "Brazilian Portuguese", "Russian", "Turkish", "Ukrainian", "Simplified Chinese", "Romanian", "Bulgarian", "Serbian", "Croatian", "Czech", "Slovak", "Hungarian", "Lithuanian", "French", "Italian", "Portuguese", "Kazakh", "Azerbaijani", "Uzbek", "Vietnamese", "Indonesian", "Mongolian", "Greek", "Dutch", "Swedish", "Finnish", "Estonian", "Belarusian", "Filipino", "Malay", "Traditional Chinese", "Japanese", "Korean"];

/// The phrase tables, in LANGS's order ("phrase = english" lines, then `[words]`).
const TABLES: [&str; 38] = [
    include_str!("../../../../plugins/configs/gamemodes/orders/en.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/de.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/es.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/lv.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/pl.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/pt-BR.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/ru.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/tr.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/uk.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/zh-CN.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/ro.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/bg.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/sr.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/hr.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/cs.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/sk.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/hu.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/lt.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/fr.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/it.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/pt-PT.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/kk.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/az.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/uz.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/vi.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/id.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/mn.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/el.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/nl.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/sv.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/fi.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/et.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/be.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/fil.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/ms.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/zh-TW.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/ja.ini"),
    include_str!("../../../../plugins/configs/gamemodes/orders/ko.ini"),
];

/// gm_botchat.sma EN_WORDS: common English, less the words another language's table has on their own
/// and the ones every language's players type (ok, lol, gg, awp...). 5 each, in a line of plain letters.
/// The same list, word for word (tests: en_words_are_the_games); one whole word each, never split across lines.
const EN_WORDS: &[&str] = &[
    "the", "it", "will", "love", "live", "laugh", "wild", "blind", "you", "your", "youre", "its", "and", "what",
    "whats", "where", "wheres", "which", "this", "that", "thats", "with", "have", "has", "had", "they", "them",
    "there", "their", "theyre", "would", "could", "should", "been", "ever", "about", "from", "because", "when", "who",
    "whos", "how", "why", "our", "of", "did", "does", "just", "really", "think", "know", "want", "dont", "cant",
    "wont", "didnt", "doesnt", "isnt", "gonna", "wanna", "gotta", "night", "am", "are", "were", "being", "get", "got",
    "getting", "going", "went", "gone", "came", "make", "made", "take", "took", "give", "gave", "see", "saw", "seen",
    "look", "looking", "said", "say", "says", "tell", "told", "feel", "felt", "need", "needs", "keep", "kept", "let",
    "lets", "put", "try", "trying", "use", "used", "find", "found", "all", "any", "some", "every", "each", "other",
    "another", "more", "most", "much", "many", "few", "lot", "lots", "very", "too", "also", "only", "even", "again",
    "already", "always", "never", "maybe", "sure", "yeah", "yes", "yep", "nope", "well", "like", "right", "left",
    "back", "up", "down", "out", "off", "into", "onto", "through", "after", "before", "while", "until", "since",
    "than", "then", "now", "today", "tonight", "tomorrow", "yesterday", "here", "something", "nothing", "anything",
    "everything", "someone", "anyone", "everyone", "nobody", "somebody", "anybody", "everybody", "thing", "things",
    "stuff", "time", "times", "day", "days", "week", "year", "way", "guy", "guys", "dude", "boys", "team", "round",
    "rounds", "game", "games", "map", "maps", "good", "nice", "great", "better", "worse", "worst", "cool", "fine",
    "pretty", "little", "big", "small", "long", "short", "new", "old", "first", "last", "next", "same", "different",
    "true", "whole", "kill", "killed", "kills", "killing", "died", "dead", "shot", "shoot", "shooting", "spray",
    "sprayed", "wall", "walls", "door", "doors", "head", "heads", "walk", "walking", "run", "running", "sleep",
    "sleeping", "wake", "drink", "food", "eat", "eating", "grab", "cold", "hot", "easy", "slow", "quiet", "loud",
    "lost", "lose", "win", "won", "winning", "play", "playing", "played", "wait", "waiting", "stay", "hold", "follow",
    "push", "rush", "watch", "cover", "throw", "makes", "sense", "mean", "means", "talking", "talk", "work", "works",
    "working", "home", "house", "phone", "mom", "dad", "brother", "sister", "friend", "friends", "daddy", "family",
    "money", "buy", "bought", "sell", "btw", "idk", "imo", "tbh", "thanks", "thank", "sorry", "please",
];

/// Chat words players of every language type ("lol", "gg", "rush", "хаха"): they tell nothing about a line's
/// language, so the app leaves them out of its reading (the tables and gm_botchat's EN_WORDS count some of them;
/// in a player's line they made "du bist so schlecht lol" or "rush b sin parar" English)
const PUB: &[&str] = &["lol", "lool", "rush", "gg", "ggwp", "ez", "ok", "okay", "k", "xd", "thx", "ty", "np", "haha", "hahaha", "omg", "wtf", "noob", "nub", "хаха", "хахаха", "ахах", "ахаха", "лол"];

/// A language's index in LANGS from any of the codes people and games use ("pt-BR", "bp", "ua",
/// "zh", "zh-Hant", "jp"...); None for one bot chat doesn't know.
pub fn index(code: &str) -> Option<usize> {
    let c = code.trim();
    if c.is_empty() {
        return None;
    }
    if let Some(i) = LANGS.iter().position(|l| l.eq_ignore_ascii_case(c)) {
        return Some(i);
    }
    // (AMX Mod X's codes, as ls_botlang.inc LS_LANG_CODE has them, and the usual ISO spellings)
    const AMXX: [&str; 38] = ["en", "de", "es", "lv", "pl", "bp", "ru", "tr", "ua", "cn", "ro", "bg", "sr", "hr", "cz", "sk", "hu", "lt", "fr", "it", "pt", "kz", "az", "uz", "vi", "id", "mn", "gr", "nl", "sv", "fi", "et", "be", "tl", "ms", "tw", "jp", "ko"];
    if let Some(i) = AMXX.iter().position(|l| l.eq_ignore_ascii_case(c)) {
        return Some(i);
    }
    let low = c.to_ascii_lowercase().replace('_', "-");
    let head = low.split('-').next().unwrap_or("");
    match head {
        "zh" => Some(if ["hant", "tw", "hk", "mo"].iter().any(|t| low.contains(t)) { 35 } else { 9 }),
        "pt" => Some(if low.contains("br") { 5 } else { 20 }),
        "uk" => Some(8),
        "ja" => Some(36),
        "el" => Some(27),
        "cs" => Some(14),
        "kk" => Some(21),
        "fil" => Some(33),
        _ => LANGS.iter().position(|l| l.eq_ignore_ascii_case(head)).or_else(|| AMXX.iter().position(|l| l.eq_ignore_ascii_case(head))),
    }
}

/// The app's code for any code `index` knows ("ua" -> "uk", "pt-br" -> "pt-BR").
pub fn code(code: &str) -> Option<&'static str> {
    index(code).map(|i| LANGS[i]).or_else(|| app_only(code))
}

/// (v8) Languages the AI Conversation model writes only in the app's own talks (Career IRC and Locker room, co-op, Try it,
/// the coach), never in the game: its client can't draw them (Thai needs shaping; reply::shown). Not in LANGS: no phrase
/// table, no plugin folder; their filter lists are their own (wordlist.rs app_only_hits). (code, English name)
pub const APP_ONLY: &[(&str, &str)] = &[("th", "Thai")];

/// (v8) An app-only language's code from the codes people use ("th", "th-TH", "tha")
fn app_only(code: &str) -> Option<&'static str> {
    let low = code.trim().to_ascii_lowercase().replace('_', "-");
    let head = low.split('-').next().unwrap_or("");
    APP_ONLY.iter().find(|(c, _)| *c == head || (*c == "th" && head == "tha")).map(|(c, _)| *c)
}

/// (v8) A Thai letter (the Thai block: consonants, vowels and their marks, digits)
pub fn thai(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

/// (v8) A line written in Thai: two Thai letters or more, and at least half of its letters
fn thai_line(text: &str) -> bool {
    let (mut th, mut all) = (0, 0);
    for c in text.chars().filter(|c| c.is_alphabetic() || thai(*c)) {
        all += 1;
        if thai(c) {
            th += 1;
        }
    }
    th >= 2 && th * 2 >= all
}

/// The language's name in English ("Russian"); the code itself for one bot chat doesn't know.
pub fn english_name(code: &str) -> String {
    index(code)
        .map(|i| NAMES[i].to_string())
        .or_else(|| app_only(code).and_then(|c| APP_ONLY.iter().find(|(x, _)| *x == c)).map(|(_, n)| n.to_string()))
        .unwrap_or_else(|| code.to_string())
}

/// The two languages that share their writing and most words closely enough that one line can't
/// always be told from the other: either counts as the other (the plugin's Chinese and Portuguese pairs)
pub(crate) fn twin(i: usize) -> Option<usize> {
    match i {
        9 => Some(35),
        35 => Some(9),
        5 => Some(20),
        20 => Some(5),
        _ => None,
    }
}

/// Lowercase as gm_botchat reads a line (utf8_lower): fullwidth letters and marks typed with a
/// Chinese, Japanese or Korean input method as plain ones, the wide space as a space, Turkish İ as i.
pub fn lower(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\u{3000}' => out.push(' '),
            '\u{FF01}'..='\u{FF5E}' => out.extend(char::from_u32(c as u32 - 0xFEE0).unwrap_or(c).to_lowercase()),
            '\u{130}' => out.push('i'),
            _ => out.extend(c.to_lowercase()),
        }
    }
    out
}

/// Latin letters without their marks (lowercase already), as gm_botchat's utf8_fold: ā -> a, ł -> l,
/// ş -> s, ß -> ss, Vietnamese ạ -> a, Greek ά -> α; Cyrillic and Chinese stay as they are.
pub fn fold(s: &str) -> String {
    const L1: &[u8] = b"aaaaaa.ceeeeiiiidnooooo.ouuuuyty";
    const LA: &[u8] = b"aaaaaaccccccccddddeeeeeeeeeegggggggghhhhiiiiiiiii...jjkkkllllllllllnnnnnnnnnoooooo..rrrrrrssssssssttttttuuuuuuuuuuuuwwyyyzzzzzzs";
    const VI: &[u8] = b"aabbbbbbccddddddddddeeeeeeeeeeffgghhhhhhhhhhiiiikkkkkkllllllllmmmmmmnnnnnnnnoooooooopppprrrrrrrrssssssssssttttttttuuuuuuuuuuvvvvwwwwwwwwwwxxxxyyzzzzzzhtwy......aaaaaaaaaaaaaaaaaaaaaaaaeeeeeeeeeeeeeeeeiiiioooooooooooooooooooooooouuuuuuuuuuuuuuyyyyyyyy......";
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let cp = c as u32;
        let plain = |t: &[u8], at: u32| Some(t[at as usize]).filter(|b| *b != b'.').map(|b| b as char);
        let r = match cp {
            0xDF => {
                out.push('s');
                Some('s')
            }
            0xE6 => {
                out.push('a');
                Some('e')
            }
            0x153 => {
                out.push('o');
                Some('e')
            }
            0x131 => Some('i'),
            0xE0..=0xFF => plain(L1, cp - 0xE0),
            0x100..=0x17F => plain(LA, cp - 0x100),
            0x1A1 => Some('o'),
            0x1B0 => Some('u'),
            0x219 => Some('s'),
            0x21B => Some('t'),
            0x259 => Some('e'),
            0x2BB | 0x2BC | 0x2018 | 0x2019 => Some('\''),
            0x3AC => Some('\u{3B1}'),
            0x3AD => Some('\u{3B5}'),
            0x3AE => Some('\u{3B7}'),
            0x3AF | 0x390 | 0x3CA => Some('\u{3B9}'),
            0x3CC => Some('\u{3BF}'),
            0x3CD | 0x3B0 | 0x3CB => Some('\u{3C5}'),
            0x3CE => Some('\u{3C9}'),
            0x1E00..=0x1EFF => plain(VI, cp - 0x1E00),
            _ => None,
        };
        out.push(r.unwrap_or(c));
    }
    out
}

/// The languages read without their marks (Latin letters, and Greek's accents): all but English,
/// the Cyrillic ones (ru uk bg kk mn be), Chinese, Japanese and Korean (gm_botchat's lang_latin)
fn latin(l: usize) -> bool {
    l > 0 && ![6, 8, 9, 11, 21, 26, 32].contains(&l) && l < 35
}

/// Part of a word, for phrase edges: letters and digits of the alphabets that put spaces between
/// words; Chinese and Japanese don't, so their phrases match anywhere (gm_botchat's order_wordy)
fn wordy(c: char) -> bool {
    c.is_ascii_alphanumeric() || ((c as u32) >= 0x80 && (c as u32) < 0x800 && c.is_alphanumeric())
}

/// Whether `phrase` is in `text` as whole words (a phrase that starts or ends with a Chinese or
/// Japanese letter may touch anything on that side)
pub(crate) fn has_phrase(text: &str, phrase: &str) -> bool {
    if phrase.is_empty() {
        return false;
    }
    let (first, last) = (phrase.chars().next().unwrap_or(' '), phrase.chars().last().unwrap_or(' '));
    let mut from = 0;
    while let Some(at) = text[from..].find(phrase) {
        let s = from + at;
        let e = s + phrase.len();
        let before_ok = !wordy(first) || !text[..s].chars().last().is_some_and(wordy);
        let after_ok = !wordy(last) || !text[e..].chars().next().is_some_and(wordy);
        if before_ok && after_ok {
            return true;
        }
        from = s + text[s..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

struct Table {
    /// phrases that tell the language (gm_botchat lang_hits: three letters or more, or a Chinese,
    /// Japanese or Korean one; not English kept as it is, no numbers)
    telling: Vec<String>,
    /// `[words]`: words that tell the language apart
    words: Vec<String>,
    /// phrases whose English is an insult or a slur ("нуб" -> "noob", "去死" -> "kys"), or (v8) someone sounding really down
    /// ("хочу умереть" -> "i want to die": reply::distress_in), longest first
    flagged: Vec<(String, String)>,
}

fn tables() -> &'static Vec<Table> {
    static T: OnceLock<Vec<Table>> = OnceLock::new();
    T.get_or_init(|| TABLES.iter().enumerate().map(|(l, text)| parse(l, text)).collect())
}

fn parse(l: usize, text: &str) -> Table {
    let mut t = Table { telling: Vec::new(), words: Vec::new(), flagged: Vec::new() };
    let mut in_words = false;
    let norm = |s: &str| {
        let s = lower(s.trim());
        if latin(l) {
            fold(&s)
        } else {
            s
        }
    };
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            in_words = line.eq_ignore_ascii_case("[words]");
            continue;
        }
        if in_words {
            let w = norm(line);
            if !w.is_empty() && !PUB.contains(&w.as_str()) {
                t.words.push(w);
            }
            continue;
        }
        let Some((from, to)) = line.split_once('=') else { continue };
        let (from, to) = (norm(from), lower(to.trim()));
        if from.is_empty() || from.contains('#') {
            continue;
        }
        // (and "kill yourself" talk: the English "kys" / "go die" of "убейте себя", "самовипились"; reply::self_harm_in)
        if super::reply::has_insult(&to) || super::reply::has_slur(&to) || super::reply::has_self_harm(&to) || super::reply::has_seek(&to) || super::reply::distress_en(&to) {
            t.flagged.push((from.clone(), to.clone()));
        }
        let short = from.chars().count() < 3 && from.chars().next().is_some_and(|c| (c as u32) < 0x800);
        if !short && from != to && !has_phrase(&to, &from) && !PUB.contains(&from.as_str()) {
            t.telling.push(from);
        }
    }
    t.flagged.sort_by_key(|(f, _)| std::cmp::Reverse(f.len()));
    t
}

/// English's common words in a line of plain letters only (gm_botchat english_hits)
fn english_hits(low: &str) -> i32 {
    if !low.is_ascii() {
        return 0;
    }
    low.split(|c: char| !c.is_ascii_alphabetic() && c != '\'')
        .map(|w| w.replace('\'', ""))
        .filter(|w| EN_WORDS.contains(&w.as_str()) && !PUB.contains(&w.as_str()))
        .count() as i32
        * 5
}

/// How much `text` looks like each language (LANGS's order): its letters, then the phrase tables
/// (gm_botchat detect_lang, without a person's usual language)
pub fn scores(text: &str) -> [i32; 38] {
    let low = lower(text);
    let folded = fold(&low);
    let mut score = [0i32; 38];
    let (mut cyr, mut cjk, mut kana, mut hangul, mut greek) = (0i32, 0i32, 0i32, 0i32, 0i32);
    let add = |ls: &[(usize, i32)], score: &mut [i32; 38]| {
        for (l, n) in ls {
            score[*l] += n;
        }
    };
    for c in low.chars() {
        let cp = c as u32;
        if cp < 0x80 {
            continue;
        }
        match cp {
            // ぁ-ヿ: Japanese kana; ㄱ-ㆎ (ㅋㅋ) and 가-힣: Korean; CJK marks and 一-鿿: Chinese or Japanese
            0x3040..=0x30FF => kana += 1,
            0x3131..=0x318F | 0xA000..=0xDFFF => hangul += 1,
            0x3000..=0x9FFF => cjk += 1,
            // Vietnamese letters (ạ ả ấ ầ ẩ ẫ ậ ắ... ỳ ỷ)
            0x1EA0..=0x1EFF => score[24] += 4,
            0x430..=0x45F | 0x490..=0x4FF => {
                cyr += 1;
                match cp {
                    // ї є ґ: Ukrainian; і: Ukrainian, Belarusian or Kazakh
                    0x457 | 0x454 | 0x491 => add(&[(8, 6)], &mut score),
                    0x456 => add(&[(8, 2), (32, 2), (21, 2)], &mut score),
                    // ў: Belarusian
                    0x45E => add(&[(32, 6)], &mut score),
                    // ә ғ қ ң ұ һ: Kazakh; ө ү: Kazakh or Mongolian
                    0x4D9 | 0x493 | 0x49B | 0x4A3 | 0x4B1 | 0x4BB => add(&[(21, 6)], &mut score),
                    0x4E9 | 0x4AF => add(&[(21, 3), (26, 3)], &mut score),
                    // ы: Russian, Belarusian, Kazakh (Mongolian); э ё: Russian, Belarusian (Mongolian); ъ: Russian or Bulgarian; щ: not Belarusian
                    0x44B => add(&[(6, 3), (32, 2), (21, 2), (26, 1)], &mut score),
                    0x44D | 0x451 => add(&[(6, 3), (32, 2), (26, 1)], &mut score),
                    0x44A => add(&[(6, 2), (11, 3)], &mut score),
                    0x449 => add(&[(6, 1), (11, 1), (8, 1)], &mut score),
                    // и: not Belarusian (they write і)
                    0x438 => add(&[(6, 1), (11, 1), (8, 1), (21, 1), (26, 1)], &mut score),
                    _ => {}
                }
            }
            0x386..=0x3CE => greek += 1,
            // ā ē ī ū ģ ķ ļ ņ: Latvian; č š ž: Latvian, Lithuanian, Czech, Slovak, Croatian, Serbian
            0x101 | 0x113 | 0x12B | 0x123 | 0x137 | 0x13C | 0x146 => add(&[(3, 4)], &mut score),
            0x16B => add(&[(3, 2), (17, 2)], &mut score),
            0x10D | 0x161 | 0x17E => add(&[(3, 1), (17, 1), (14, 1), (15, 1), (13, 1), (12, 1)], &mut score),
            // ą ę: Polish or Lithuanian; ć ł ń ś ź ż: Polish (ć Croatian, Serbian too)
            0x105 | 0x119 => add(&[(4, 2), (17, 2)], &mut score),
            0x142 | 0x144 | 0x15B | 0x17A | 0x17C => add(&[(4, 4)], &mut score),
            0x107 => add(&[(4, 2), (13, 2), (12, 2)], &mut score),
            // ė į ų: Lithuanian; đ: Croatian, Serbian, Vietnamese
            0x117 | 0x12F | 0x173 => add(&[(17, 4)], &mut score),
            0x111 => add(&[(13, 2), (12, 2), (24, 2)], &mut score),
            // ř ů ě: Czech; ľ ĺ ŕ: Slovak; ő ű: Hungarian
            0x159 | 0x16F | 0x11B => add(&[(14, 4)], &mut score),
            0x13E | 0x13A | 0x155 => add(&[(15, 4)], &mut score),
            0x151 | 0x171 => add(&[(16, 4)], &mut score),
            // ș ț: Romanian; ă: Romanian or Vietnamese; î â: Romanian, French, Portuguese
            0x219 | 0x21B => add(&[(10, 4)], &mut score),
            0x103 => add(&[(10, 3), (24, 2)], &mut score),
            0xEE => add(&[(10, 2), (18, 1)], &mut score),
            0xE2 => add(&[(10, 1), (5, 1), (20, 1), (18, 1), (24, 1)], &mut score),
            // ğ ı ş: Turkish or Azerbaijani; ə: Azerbaijani
            0x11F | 0x131 | 0x15F => add(&[(7, 3), (22, 3)], &mut score),
            0x259 => add(&[(22, 6)], &mut score),
            // ä ö ü õ å ß: German, Finnish, Estonian, Swedish, Hungarian, Turkish, Azerbaijani
            0xDF => add(&[(1, 4)], &mut score),
            0xE4 => add(&[(1, 2), (30, 2), (31, 2), (29, 2), (15, 1)], &mut score),
            0xF6 | 0xFC => add(&[(1, 1), (7, 1), (30, 1), (31, 1), (29, 1), (16, 1), (22, 1)], &mut score),
            0xE5 => add(&[(29, 4)], &mut score),
            0xF5 => add(&[(31, 3), (5, 1), (20, 1), (24, 1)], &mut score),
            // ñ ¿ ¡: Spanish (ñ Filipino too)
            0xF1 => add(&[(2, 3), (33, 1)], &mut score),
            0xBF | 0xA1 => add(&[(2, 4)], &mut score),
            // ã: Portuguese; ç: Portuguese, French, Turkish, Azerbaijani
            0xE3 => add(&[(5, 3), (20, 3), (24, 1)], &mut score),
            0xE7 => add(&[(5, 1), (20, 1), (18, 2), (7, 1), (22, 1)], &mut score),
            // è ê ë ù û œ: French; ì ò: Italian; à: French, Italian, Portuguese
            0xE8 | 0xEB | 0xF9 | 0xFB | 0x153 => add(&[(18, 3), (19, 1)], &mut score),
            0xEA => add(&[(18, 2), (5, 1), (20, 1), (24, 1)], &mut score),
            0xEC | 0xF2 => add(&[(19, 4)], &mut score),
            0xE0 => add(&[(18, 1), (19, 2), (5, 1), (20, 1), (24, 1)], &mut score),
            // á é í ó ú: Spanish, Portuguese, Czech, Slovak, Hungarian, Vietnamese...
            0xE1 | 0xE9 | 0xED | 0xFA | 0xF3 | 0xFD => add(&[(2, 1), (5, 1), (20, 1), (14, 1), (15, 1), (16, 1)], &mut score),
            // ơ ư: Vietnamese
            0x1A1 | 0x1B0 => add(&[(24, 6)], &mut score),
            _ => {}
        }
    }
    if cyr > 0 {
        for l in [6, 8, 11, 21, 26, 32] {
            score[l] += cyr.min(6);
        }
    }
    score[27] += 3 * greek;
    // (Han letters: Chinese either way, Japanese a bit less, the kana settle it)
    score[9] += 3 * cjk;
    score[35] += 3 * cjk;
    score[36] += 2 * cjk + 6 * kana;
    score[37] += 6 * hangul;
    let wide = low.chars().any(|c| c as u32 >= 0x800);
    for (l, t) in tables().iter().enumerate() {
        // (Chinese, Japanese and Korean phrases can't be in a line without one of their letters)
        if (l == 9 || l >= 35) && !wide {
            continue;
        }
        let msg = if latin(l) { &folded } else { &low };
        for p in &t.telling {
            if msg.contains(p.as_str()) && has_phrase(msg, p) {
                score[l] += p.chars().count() as i32;
            }
        }
        for w in &t.words {
            if has_phrase(msg, w) {
                score[l] += 3 + w.chars().count() as i32;
            }
        }
    }
    // English's common words: one word another language's table knows doesn't make an English line that language
    score[0] += english_hits(&low);
    score
}

/// The language `text` is in, or None when nothing in it tells ("gg", "ok", a name). A tie goes to
/// `prefer` when it's one of them (the app's language), else to the first in LANGS's order.
pub fn detect(text: &str, prefer: &str) -> Option<&'static str> {
    // (v8: Thai, an app-only language, by its letters)
    if thai_line(text) {
        return Some("th");
    }
    let s = scores(text);
    let top = *s.iter().max().unwrap_or(&0);
    if top < SURE {
        return None;
    }
    if let Some(p) = index(prefer).filter(|p| s[*p] == top) {
        return Some(LANGS[p]);
    }
    s.iter().position(|v| *v == top).map(|i| LANGS[i])
}

/// The least score that says what language a line is in: one word a table tells its language by
/// ("du": 5), or a few letters of its own; one short phrase another table knows ("bez", 3: Czech and
/// Slovak, in a Polish "rush b bez zatrzymywania") isn't enough, and the app's language decides
const SURE: i32 = 5;

/// The language `text` is in when it says so clearly: one language scores highest (or a language and its
/// twin, the first of them); None for a tie between others ("ти такий нуб" reads as Russian, Ukrainian or
/// Bulgarian alike) or a line that doesn't tell. A tie is left to detect() with the app's language.
pub fn detect_clear(text: &str) -> Option<&'static str> {
    if thai_line(text) {
        return Some("th");
    }
    let s = scores(text);
    let top = *s.iter().max().unwrap_or(&0);
    if top < SURE {
        return None;
    }
    let tied: Vec<usize> = (0..s.len()).filter(|i| s[*i] == top).collect();
    match tied.as_slice() {
        [one] => Some(LANGS[*one]),
        [a, b] if twin(*a) == Some(*b) => Some(LANGS[*a]),
        _ => None,
    }
}

/// The writing a language's letters are in (for a reply in the wrong one: Cyrillic for German)
#[derive(PartialEq, Clone, Copy, Debug)]
enum Script {
    Latin,
    Cyrillic,
    Greek,
    Han,
    Kana,
    Hangul,
}

fn script_of(c: char) -> Option<Script> {
    match c as u32 {
        0x41..=0x5A | 0x61..=0x7A | 0xC0..=0x24F | 0x1E00..=0x1EFF => Some(Script::Latin),
        0x400..=0x52F => Some(Script::Cyrillic),
        0x370..=0x3FF => Some(Script::Greek),
        0x3040..=0x30FF | 0x31F0..=0x31FF => Some(Script::Kana),
        0x3131..=0x318F | 0xAC00..=0xD7A3 => Some(Script::Hangul),
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF => Some(Script::Han),
        _ => None,
    }
}

/// The scripts a language's chat may hold besides plain Latin (which every language's players type: names,
/// "gg", "awp"): Cyrillic for the Cyrillic languages, Greek for Greek, Han for Chinese, Han and kana for
/// Japanese, Hangul (and Han) for Korean, nothing else for the Latin ones
fn scripts(l: usize) -> &'static [Script] {
    match l {
        // (Serbian: Latin here, Cyrillic too)
        6 | 8 | 11 | 12 | 21 | 26 | 32 => &[Script::Cyrillic],
        27 => &[Script::Greek],
        9 | 35 => &[Script::Han],
        36 => &[Script::Han, Script::Kana],
        37 => &[Script::Hangul, Script::Han],
        _ => &[],
    }
}

/// Whether a reply is in the language it was asked for (`want`), or doesn't say (gm_botchat's
/// reply_lang_ok): a model pulled over by the chat around it (an English bot answering in Spanish
/// after Spanish lines) isn't. Letters of a script the language doesn't use (Cyrillic for German, kana for
/// Korean) say no at once; otherwise only a clear lead says no: another language (not its twin: Chinese,
/// Portuguese) at least twice the wanted one's score and 8 ahead. One stray word another table knows ("my" is
/// Polish for "we", "давай" is Bulgarian too) isn't a different language; a line of English words is.
pub fn written_in(text: &str, want: &str) -> bool {
    // (v8: Thai, app-only: its letters, or only a few others - "gg", "555")
    if app_only(want) == Some("th") && index(want).is_none() {
        return thai_line(text) || text.chars().filter(|c| c.is_alphabetic() && !thai(*c)).count() <= 4;
    }
    let Some(w) = index(want) else { return true };
    let allowed = scripts(w);
    if text.chars().filter_map(script_of).any(|sc| sc != Script::Latin && !allowed.contains(&sc)) {
        return false;
    }
    let s = scores(text);
    let other = (0..s.len()).filter(|i| *i != w && twin(w) != Some(*i)).map(|i| s[i]).max().unwrap_or(0);
    let mine = s[w].max(twin(w).map_or(0, |t| s[t]));
    !(other >= 2 * mine && other - mine >= 8)
}

/// The language a model writes in place of `code`, when it writes its twin only (a Portuguese line answered
/// in Brazilian Portuguese, a Traditional Chinese one in Simplified)
pub fn twin_code(code: &str) -> Option<&'static str> {
    index(code).and_then(twin).map(|i| LANGS[i])
}

/// The insults and slurs in `text` that the tables of these languages know, in English ("ты нуб" in
/// Russian -> "noob"), for the reply filter's English lists. "" when there are none.
pub fn flagged_english(text: &str, langs: &[usize]) -> String {
    let low = lower(text);
    let folded = fold(&low);
    let mut out: Vec<&str> = Vec::new();
    for &l in langs {
        let Some(t) = tables().get(l) else { continue };
        let msg = if latin(l) { &folded } else { &low };
        for (from, to) in &t.flagged {
            if msg.contains(from.as_str()) && has_phrase(msg, from) {
                out.push(to);
            }
        }
    }
    out.join(" ")
}

/// Two chat lines that say the same thing, whatever their case, marks, spaces and punctuation
/// ("Привет!" and "привет"): a reply that only parrots the line it answers
pub fn same_line(a: &str, b: &str) -> bool {
    let key = |s: &str| fold(&lower(s)).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let (a, b) = (key(a), key(b));
    !a.is_empty() && a == b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_from_every_spelling() {
        assert_eq!(code("ua"), Some("uk"));
        assert_eq!(code("bp"), Some("pt-BR"));
        assert_eq!(code("pt-br"), Some("pt-BR"));
        assert_eq!(code("pt"), Some("pt-PT"));
        assert_eq!(code("zh"), Some("zh-CN"));
        assert_eq!(code("zh-Hant"), Some("zh-TW"));
        assert_eq!(code("jp"), Some("ja"));
        assert_eq!(code("de-AT"), Some("de"));
        assert_eq!(code("xx"), None);
        assert_eq!(code(""), None);
        assert_eq!(english_name("ru"), "Russian");
    }

    #[test]
    fn lines_read_as_their_language() {
        for (t, want) in [
            ("привет как дела", "ru"),
            ("привіт, як справи", "uk"),
            ("wo bist du", "de"),
            ("¿dónde estás?", "es"),
            ("cadê você", "pt-BR"),
            ("gdzie jesteś", "pl"),
            ("ナイスショット", "ja"),
            ("잘했어", "ko"),
            ("where are you", "en"),
            ("γεια σου", "el"),
        ] {
            assert_eq!(detect(t, ""), Some(want), "{t}");
        }
        // Chinese reads as either Chinese: the app's language settles it
        assert_eq!(detect("你好", "zh-TW"), Some("zh-TW"));
        assert_eq!(detect("你好", ""), Some("zh-CN"));
        // nothing in it tells
        for t in ["gg", "ok", "Gordon", "1v3", ":)"] {
            assert_eq!(detect(t, "de"), None, "{t}");
        }
    }

    #[test]
    fn a_reply_in_the_wanted_language_or_one_that_doesnt_tell() {
        assert!(written_in("gg", "de"));
        assert!(written_in("na klar, wo bist du", "de"));
        assert!(!written_in("where are you", "de"));
        assert!(!written_in("привет", "en"));
        assert!(written_in("你好", "zh-TW"));
        assert!(written_in("cadê você", "pt-PT"));
        assert!(written_in("anything", "xx"));
    }

    /// Words every language's players type don't make a line English; a tie between close languages
    /// waits for the app's language (the Full model check, 2026-12-16)
    #[test]
    fn pub_words_and_ties() {
        assert_eq!(detect_clear("du bist so schlecht lol"), Some("de"));
        assert_eq!(detect_clear("rush b sin parar"), None);
        assert_eq!(detect_clear("gg"), None);
        assert_eq!(detect_clear("ти такий нуб лол"), None);
        assert_eq!(detect("ти такий нуб лол", "uk"), Some("uk"));
        assert_eq!(detect_clear("привіт, як справи"), Some("uk"));
        assert_eq!(detect_clear("你好"), Some("zh-CN"));
        assert_eq!(twin_code("pt-PT"), Some("pt-BR"));
        assert_eq!(twin_code("zh-TW"), Some("zh-CN"));
        assert_eq!(twin_code("de"), None);
        // (one short phrase of another table: not enough, the app's language decides)
        assert_eq!(detect("rush b bez zatrzymywania", "pl"), None);
    }

    /// A reply is another language only by its letters or a clear lead, never by one stray word
    #[test]
    fn a_clear_lead_or_other_letters_make_another_language() {
        assert!(written_in("nuke z wroga, jak my po lanie xD", "pl"));
        assert!(written_in("давай. я не тороплюсь", "ru"));
        assert!(written_in("dust2 natürlich, der server is immer gleich sauber", "de"));
        assert!(!written_in("going b", "pl"));
        assert!(!written_in("no. i have 5 rounds left and ur not even close", "de"));
        assert!(!written_in("да", "de"));
        assert!(!written_in("好的", "ko"));
        assert!(!written_in("ナイス", "zh-CN"));
        assert!(written_in("好的 gg", "zh-CN"));
        assert!(written_in("ㅋㅋ 好", "ko"));
    }

    #[test]
    fn folding_and_the_same_line() {
        assert_eq!(fold("nāc līdzi"), "nac lidzi");
        assert_eq!(fold("straße œuvre ạ ά"), "strasse oeuvre a α");
        assert_eq!(lower("ＧＧ　İyi"), "gg iyi");
        assert!(same_line("Привет!", "привет"));
        assert!(same_line("Schön, gespielt", "schon gespielt"));
        assert!(!same_line("...", "!!!"));
        assert!(!same_line("привет", "пока"));
    }

    #[test]
    fn phrases_are_whole_words() {
        assert!(has_phrase("ты нуб", "нуб"));
        assert!(!has_phrase("нубас", "нуб"));
        assert!(has_phrase("你去死吧", "去死"));
        assert!(!has_phrase("lappenx", "lappen"));
    }

    /// Every table is read, with words to tell its language and (where it has them) insults
    #[test]
    fn every_table_is_read() {
        let t = tables();
        assert_eq!(t.len(), LANGS.len());
        for (l, tab) in t.iter().enumerate() {
            assert!(!tab.words.is_empty(), "{} has no [words]", LANGS[l]);
        }
        for l in ["ru", "de", "zh-CN", "ja", "ko", "pl", "uk", "es", "pt-BR"] {
            assert!(!t[index(l).unwrap()].flagged.is_empty(), "{l} has no insults");
        }
    }

    /// Every phrase-table phrase whose English is "kill yourself" talk ("kys", "go die", "kill yourself") is caught as
    /// self-harm in its own language, through the table and through the language's own [selfharm] list
    #[test]
    fn every_kill_yourself_phrase_is_caught() {
        let mut n = 0;
        for (l, text) in TABLES.iter().enumerate().skip(1) {
            let mut in_words = false;
            for line in text.lines().map(str::trim) {
                if line.is_empty() || line.starts_with(';') {
                    continue;
                }
                if line.starts_with('[') {
                    in_words = line.eq_ignore_ascii_case("[words]");
                    continue;
                }
                let Some((from, to)) = line.split_once('=').filter(|_| !in_words) else { continue };
                let (from, to) = (from.trim(), to.trim().to_lowercase());
                if from.is_empty() || from.contains('#') || !super::super::reply::has_self_harm(&to) {
                    continue;
                }
                n += 1;
                assert!(super::super::reply::self_harm_in(from, &[l]), "{}: {from} = {to}", LANGS[l]);
                assert!(super::super::wordlist::hits(from, &[l], &[super::super::wordlist::Kind::SelfHarm]), "{}: {from} isn't in [selfharm]", LANGS[l]);
                assert!(super::super::reply::has_self_harm_in(from, LANGS[l]), "{}: {from}", LANGS[l]);
            }
        }
        assert!(n > 400, "{n}");
    }

    /// Every phrase-table phrase whose English asks for a picture, where someone lives, contact or to meet (the game's
    /// "seek" / "real_life" rules) is caught by seek_in in its language, as the game reads it through the table
    #[test]
    fn every_seek_phrase_is_caught() {
        for (l, text) in TABLES.iter().enumerate().skip(1) {
            let mut in_words = false;
            for line in text.lines().map(str::trim) {
                if line.is_empty() || line.starts_with(';') {
                    continue;
                }
                if line.starts_with('[') {
                    in_words = line.eq_ignore_ascii_case("[words]");
                    continue;
                }
                let Some((from, to)) = line.split_once('=').filter(|_| !in_words) else { continue };
                let (from, to) = (from.trim(), to.trim().to_lowercase());
                if from.is_empty() || from.contains('#') || !super::super::reply::has_seek(&to) {
                    continue;
                }
                assert!(super::super::reply::seek_in(from, &[l]), "{}: {from} = {to}", LANGS[l]);
            }
        }
    }

    /// T-011: EN_WORDS is whole words (plain lowercase letters, none twice) and the game's list word for word
    /// (gm_botchat.sma EN_WORDS), so a line reads as English in the app as it does in a game
    #[test]
    fn en_words_are_the_games() {
        for w in EN_WORDS {
            assert!(!w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase()), "{w:?}");
            assert_eq!(EN_WORDS.iter().filter(|x| *x == w).count(), 1, "{w} twice");
        }
        let sma = String::from_utf8_lossy(include_bytes!("../../../../plugins/scripting/gm_botchat.sma"));
        let start = sma.find("new const EN_WORDS[][] = {").expect("gm_botchat.sma has EN_WORDS") + "new const EN_WORDS[][] = {".len();
        let body = &sma[start..start + sma[start..].find('}').unwrap()];
        let game: Vec<&str> = body.split('"').skip(1).step_by(2).collect();
        assert!(game.len() > 250, "{}", game.len());
        assert_eq!(EN_WORDS, game.as_slice());
    }

    /// T-011: the words that were split across lines count as English again
    #[test]
    fn english_words_that_were_split() {
        for w in ["how", "please", "always", "before", "someone", "looking", "shoot", "food", "stay", "phone"] {
            assert!(EN_WORDS.contains(&w), "{w}");
        }
        assert_eq!(detect_clear("stay"), Some("en"));
        assert_eq!(detect("always stay", "de"), Some("en"));
        assert_eq!(detect("how r u", "de"), Some("en"));
        assert_eq!(detect("please stay", "de"), Some("en"));
        assert!(!written_in("please stay with me", "de"));
    }
}
