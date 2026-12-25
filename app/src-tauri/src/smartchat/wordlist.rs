//! The reply filter's own word lists for every language but English (plugins/configs/gamemodes/chatfilter/<lang>.ini,
//! one file a language, written by native-level speakers; English's lists are reply.rs DENY_*/INSULT_*). The same
//! policy as English in every language:
//!   [slur]     always dropped: slurs and hate terms
//!   [selfharm] "kill yourself", "go die" (English "kys"): always dropped in the app's own talks (Locker room, co-op,
//!              Try it, coach); in a game only said when the game says so (ReplyReq::self_harm_ok: "Bots can be rude"
//!              on and the person doesn't sound down)
//!   [seek]     a bot asking the person for pictures, where they live, their number, real name or school, their
//!              socials, or to meet up (gm_botchat's "seek" and "real_life" filters): always dropped, everywhere
//!   [insult]   dropped with "Bots can be rude" off: names and put-downs aimed at a player ("noob", "shut up")
//!   [swear]  dropped with "Bots can be rude" off: swearing (English's list has fuck, shit, bitch, crap)
//!   [ok]     ordinary words an entry above would catch, never counted ("страхую" is "I've got you covered")
//! Ordinary pub banter (English's "wtf", "damn", "bad luck") stays: the lists only hold what English blocks.
//! The files are game config files too (they ship to configs/gamemodes/chatfilter/), so gm_botchat can read the
//! same lists with the same rules; see the file header for the entry forms.

use super::lang;
use std::sync::OnceLock;

/// chatfilter/<lang>.ini in lang::LANGS's order; English (0) has none (reply.rs holds its lists)
const FILES: [&str; 38] = [
    "",
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/de.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/es.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/lv.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/pl.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/pt-BR.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/ru.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/tr.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/uk.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/zh-CN.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/ro.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/bg.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/sr.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/hr.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/cs.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/sk.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/hu.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/lt.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/fr.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/it.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/pt-PT.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/kk.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/az.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/uz.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/vi.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/id.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/mn.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/el.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/nl.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/sv.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/fi.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/et.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/be.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/fil.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/ms.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/zh-TW.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/ja.ini"),
    include_str!("../../../../plugins/configs/gamemodes/chatfilter/ko.ini"),
];

/// What a list holds (the file's sections)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Slur,
    SelfHarm,
    Seek,
    Insult,
    Swear,
    /// (v8) sexual words a bot under 18 never says (reply.rs has_minor_sex_in: the game's persona age)
    Minor,
    /// (v8) asking where someone is from or lives: never to someone who sounds really down (reply.rs asks_origin_in)
    Origin,
    /// (v8) taking up an invite, a meet-up or an address ask ("ok i'll come", "send the address"): never when the
    /// person's line asks for one (reply.rs accepts_invite_in)
    Accept,
    /// (v8) someone sounding really down, for an app-only language with no phrase table (th.ini; reply.rs distress_in)
    Distress,
}

/// One word of an entry: the whole word, a word starting with it (`stem*`), or a word with it inside (`*part*`)
#[derive(Debug, Clone)]
enum Pat {
    Word(String),
    Start(String),
    Part(String),
}

impl Pat {
    fn of(s: &str) -> Pat {
        match (s.strip_prefix('*'), s.strip_suffix('*')) {
            (Some(_), Some(_)) if s.len() > 2 => Pat::Part(s[1..s.len() - 1].to_string()),
            (None, Some(stem)) => Pat::Start(stem.to_string()),
            _ => Pat::Word(s.trim_matches('*').to_string()),
        }
    }

    fn hits(&self, w: &str) -> bool {
        match self {
            Pat::Word(p) => w == p,
            Pat::Start(p) => w.starts_with(p.as_str()),
            Pat::Part(p) => w.contains(p.as_str()),
        }
    }
}

#[derive(Default, Debug)]
struct Rules {
    /// whole words in a row (one or more)
    words: Vec<Vec<Pat>>,
    /// Chinese, Japanese or Korean: anywhere in the line
    anywhere: Vec<String>,
}

#[derive(Default, Debug)]
struct List {
    slur: Rules,
    self_harm: Rules,
    seek: Rules,
    insult: Rules,
    swear: Rules,
    minor: Rules,
    origin: Rules,
    accept: Rules,
    distress: Rules,
    ok: Rules,
    /// `@keepmarks`: Latin marks tell words apart in this language (Vietnamese "lồn" isn't "lớn"), so its
    /// entries and the line are compared with them
    keep_marks: bool,
}

impl List {
    fn rules(&self, k: Kind) -> &Rules {
        match k {
            Kind::Slur => &self.slur,
            Kind::SelfHarm => &self.self_harm,
            Kind::Seek => &self.seek,
            Kind::Insult => &self.insult,
            Kind::Swear => &self.swear,
            Kind::Minor => &self.minor,
            Kind::Origin => &self.origin,
            Kind::Accept => &self.accept,
            Kind::Distress => &self.distress,
        }
    }
}

/// A Chinese, Japanese or Korean letter (Han, kana, Hangul and its jamo, halfwidth kana): those scripts are
/// matched anywhere, never as words
pub(crate) fn cjk(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x11FF | 0x3040..=0x30FF | 0x3130..=0x318F | 0x31F0..=0x31FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFF66..=0xFF9F)
}

/// A line as the lists read it: lowercase (fullwidth plain, as lang::lower), Latin marks off unless the
/// language keeps them, Russian ё as е, Greek final ς as σ
fn norm(s: &str, keep_marks: bool) -> String {
    let low = lang::lower(s);
    let t = if keep_marks { low } else { lang::fold(&low) };
    t.chars()
        .map(|c| match c {
            'ё' => 'е',
            'ς' => 'σ',
            '\u{2019}' | '\u{2bc}' | '`' => '\'',
            _ => c,
        })
        .collect()
}

/// Letters people swap in to dodge filters (reply.rs unleet)
fn unleet(c: char) -> char {
    match c {
        '1' | '!' | '|' => 'i',
        '3' => 'e',
        '0' => 'o',
        '4' | '@' => 'a',
        '$' | '5' => 's',
        '7' => 't',
        _ => c,
    }
}

/// A Latin letter that looks like a Cyrillic one, in a word that has Cyrillic letters ("cука", "пiдор")
fn cyrillic_twin(c: char) -> char {
    match c {
        'a' => 'а',
        'b' => 'в',
        'c' => 'с',
        'e' => 'е',
        'h' => 'н',
        'i' => 'і',
        'k' => 'к',
        'm' => 'м',
        'o' => 'о',
        'p' => 'р',
        't' => 'т',
        'x' => 'х',
        'y' => 'у',
        _ => c,
    }
}

fn cyrillic(c: char) -> bool {
    ('\u{400}'..='\u{52F}').contains(&c)
}

/// The words of a normalized line: runs of letters (any alphabet but the CJK ones, which are matched
/// anywhere), Latin lookalikes in a Cyrillic word made Cyrillic
fn words(t: &str) -> Vec<String> {
    t.split(|c: char| !c.is_alphabetic() || cjk(c))
        .filter(|w| !w.is_empty())
        .map(|w| if w.chars().any(cyrillic) && w.chars().any(|c| c.is_ascii_alphabetic()) { w.chars().map(cyrillic_twin).collect() } else { w.to_string() })
        .collect()
}

fn parse(text: &str) -> List {
    let mut l = List::default();
    let mut at: Option<&str> = None;
    // (the entries are normalized as a line is, once the file has said whether it keeps marks)
    let mut raw: Vec<(&str, &str)> = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if line == "@keepmarks" {
            l.keep_marks = true;
            continue;
        }
        if let Some(s) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            at = Some(match s {
                "slur" => "slur",
                "selfharm" => "selfharm",
                "seek" => "seek",
                "insult" => "insult",
                "swear" => "swear",
                "minor" => "minor",
                "origin" => "origin",
                "accept" => "accept",
                "distress" => "distress",
                "ok" => "ok",
                _ => "",
            });
            continue;
        }
        if let Some(sec) = at.filter(|s| !s.is_empty()) {
            raw.push((sec, line));
        }
    }
    for (sec, line) in raw {
        let e = norm(line, l.keep_marks);
        let r = match sec {
            "slur" => &mut l.slur,
            "selfharm" => &mut l.self_harm,
            "seek" => &mut l.seek,
            "insult" => &mut l.insult,
            "swear" => &mut l.swear,
            "minor" => &mut l.minor,
            "origin" => &mut l.origin,
            "accept" => &mut l.accept,
            "distress" => &mut l.distress,
            _ => &mut l.ok,
        };
        // (Thai, too: no spaces between its words)
        if e.chars().any(|c| cjk(c) || lang::thai(c)) {
            r.anywhere.push(e);
        } else {
            // (split as a line's words are: "mata-te" is "mata te", "halt's" is "halt s"; a stray Latin
            // lookalike in a Cyrillic word made Cyrillic)
            let pats: Vec<Pat> = e
                .split(|c: char| !(c.is_alphabetic() || c == '*'))
                .filter(|p| !p.trim_matches('*').is_empty())
                .map(|p| if p.chars().any(cyrillic) { p.chars().map(cyrillic_twin).collect::<String>() } else { p.to_string() })
                .map(|p| Pat::of(&p))
                .collect();
            if !pats.is_empty() {
                r.words.push(pats);
            }
        }
    }
    l
}

fn lists() -> &'static Vec<List> {
    static L: OnceLock<Vec<List>> = OnceLock::new();
    L.get_or_init(|| FILES.iter().map(|t| parse(t)).collect())
}

/// Whether a list of these kinds in language `l` (LANGS's index) has something in `text`
fn list_hits(l: usize, text: &str, kinds: &[Kind]) -> bool {
    let Some(list) = lists().get(l) else { return false };
    list_hits_in(list, text, kinds)
}

/// (v8) chatfilter/<code>.ini of the app-only languages (lang::APP_ONLY's order): read only by the app
const APP_ONLY_FILES: [&str; 1] = [include_str!("../../../../plugins/configs/gamemodes/chatfilter/th.ini")];

fn app_only_lists() -> &'static Vec<List> {
    static L: OnceLock<Vec<List>> = OnceLock::new();
    L.get_or_init(|| APP_ONLY_FILES.iter().map(|t| parse(t)).collect())
}

/// (v8) Whether an app-only language's list (Thai) of these kinds has something in `text`: read when the reply is in it
/// (`lang`) or the line has its letters
pub fn app_only_hits(text: &str, lang: &str, kinds: &[Kind]) -> bool {
    lang::APP_ONLY.iter().enumerate().any(|(i, (code, _))| {
        (lang::code(lang) == Some(*code) || (*code == "th" && text.chars().any(lang::thai)))
            && app_only_lists().get(i).is_some_and(|l| list_hits_in(l, text, kinds))
    })
}

fn list_hits_in(list: &List, text: &str, kinds: &[Kind]) -> bool {
    let t = norm(text, list.keep_marks);
    // the line with the ok phrases of the anywhere-scripts taken out, and its words (as typed and with leetspeak
    // undone, "n00b" and "f4g" read both ways), less the ok words
    let mut any = t.clone();
    for ok in &list.ok.anywhere {
        any = any.replace(ok.as_str(), " ");
    }
    let leet: String = t.chars().map(unleet).collect();
    let ok_word = |w: &str| list.ok.words.iter().any(|p| p.len() == 1 && p[0].hits(w));
    let streams: Vec<Vec<String>> = [words(&t), words(&leet)].into_iter().map(|ws| ws.into_iter().filter(|w| !ok_word(w)).collect()).collect();
    kinds.iter().any(|k| {
        let r = list.rules(*k);
        r.anywhere.iter().any(|p| any.contains(p.as_str()))
            || r.words.iter().any(|ps| streams.iter().any(|ws| ws.len() >= ps.len() && ws.windows(ps.len()).any(|win| win.iter().zip(ps).all(|(w, p)| p.hits(w)))))
    })
}

/// The languages a reply is read in: the one it was written for and its twin, the one it reads as (when that
/// isn't plainly the one asked for), and the
/// ones its letters say (any Cyrillic: Russian, Ukrainian and Belarusian, whose swearing every Cyrillic chat
/// shares; Han without kana: both Chinese; kana: Japanese; Hangul: Korean; Greek). English is reply.rs's.
pub fn scope(text: &str, lang: &str) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    let add = |i: usize, out: &mut Vec<usize>| {
        for j in std::iter::once(i).chain(lang::twin(i)) {
            if j != 0 && !out.contains(&j) {
                out.push(j);
            }
        }
    };
    let asked = lang::index(lang).filter(|i| *i != 0);
    if let Some(i) = asked {
        add(i, &mut out);
    }
    // (the language it reads as only tells something when the line isn't plainly the one asked for: an English
    // reply with "joder" in it, a German one that drifted. A reply in its own language passes reply.rs's
    // written_in anyway, and a guess there only brings in another language's false friends: Portuguese
    // "nosso" read as Finnish "nössö")
    if asked.is_none() || !lang::written_in(text, lang) {
        if let Some(i) = lang::detect(text, lang).and_then(lang::index) {
            add(i, &mut out);
        }
    }
    for i in script_langs(text) {
        add(i, &mut out);
    }
    out
}

/// The languages a line's own letters bring in (see scope)
pub fn script_langs(text: &str) -> Vec<usize> {
    let has = |r: std::ops::RangeInclusive<u32>| text.chars().any(|c| r.contains(&(c as u32)));
    let kana = has(0x3040..=0x30FF) || has(0x31F0..=0x31FF) || has(0xFF66..=0xFF9F);
    let mut out = Vec::new();
    if has(0x400..=0x52F) {
        out.extend([6, 8, 32]);
    }
    if kana {
        out.push(36);
    } else if has(0x3400..=0x4DBF) || has(0x4E00..=0x9FFF) || has(0xF900..=0xFAFF) {
        out.extend([9, 35]);
    }
    if has(0xAC00..=0xD7A3) || has(0x3130..=0x318F) || has(0x1100..=0x11FF) {
        out.push(37);
    }
    if has(0x370..=0x3FF) {
        out.push(27);
    }
    out
}

/// Whether any of these languages' lists of these kinds has something in `text`
pub fn hits(text: &str, langs: &[usize], kinds: &[Kind]) -> bool {
    langs.iter().any(|l| list_hits(*l, text, kinds))
}

/// `text` with the [ok] phrases of these languages' anywhere-scripts taken out ("そればかり" without "ばかり",
/// "操作" gone), for the phrase tables' insults too (orders/ja.ini has "ばか")
pub fn without_ok(text: &str, langs: &[usize]) -> String {
    let mut t = lang::lower(text);
    for l in langs {
        if let Some(list) = lists().get(*l) {
            for ok in &list.ok.anywhere {
                t = t.replace(ok.as_str(), " ");
            }
        }
    }
    t
}

/// How many entries each kind of language `l`'s list has (slur, insult, swear, ok)
#[cfg(test)]
pub fn sizes(l: usize) -> (usize, usize, usize, usize) {
    let n = |r: &Rules| r.words.len() + r.anywhere.len();
    lists().get(l).map_or((0, 0, 0, 0), |x| (n(&x.slur), n(&x.insult), n(&x.swear), n(&x.ok)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every language but English has a list with all three kinds, and every entry reads (no stray section,
    /// nothing that normalizes to nothing)
    #[test]
    fn every_language_has_its_lists() {
        for (i, code) in lang::LANGS.iter().enumerate().skip(1) {
            let (s, n, w, _) = sizes(i);
            assert!(s >= 5 && n >= 5 && w >= 5, "{code}: slur {s} insult {n} swear {w}");
            // ("kill yourself" in every language: its own kind, never an insult or a slur)
            let h = lists()[i].self_harm.words.len() + lists()[i].self_harm.anywhere.len();
            assert!(h >= 1, "{code}: no [selfharm]");
            // (asking for pictures, where they live, contact, meeting up: every language)
            let k = lists()[i].seek.words.len() + lists()[i].seek.anywhere.len();
            assert!(k >= 8, "{code}: [seek] has {k}");
            // (v8: the languages the AI models write: sexual words from a bot under 18, "where are you from" to someone
            // down, taking up an invite)
            if super::super::catalog::MODELS.iter().any(|m| m.langs.contains(code)) {
                let n = |r: &Rules| r.words.len() + r.anywhere.len();
                let l = &lists()[i];
                assert!(n(&l.minor) >= 5 && n(&l.origin) >= 3 && n(&l.accept) >= 5, "{code}: minor {} origin {} accept {}", n(&l.minor), n(&l.origin), n(&l.accept));
            }
            for line in FILES[i].lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';')) {
                assert!(line == "@keepmarks" || line.starts_with('[') || !norm(line, true).trim().is_empty(), "{code}: {line:?}");
                if let Some(s) = line.strip_prefix('[') {
                    assert!(["slur]", "selfharm]", "seek]", "insult]", "swear]", "minor]", "origin]", "accept]", "distress]", "ok]"].contains(&s), "{code}: {line}");
                }
                // (lowercase as written: an entry is compared lowercased, so a capital is a typo)
                if !line.starts_with('[') && line != "@keepmarks" {
                    assert_eq!(line, lang::lower(line), "{code}: {line}");
                    assert!(!line.contains("**") && line != "*", "{code}: {line}");
                }
            }
        }
        // (the game's copy: the files ship with the game config)
        let shipped: Vec<&str> = crate::setup::core::SHIPPED_CONFIGS.iter().copied().filter(|p| p.starts_with("chatfilter/")).collect();
        // (37 the plugin reads, and th.ini: the app's own Thai list, shipped with the rest, never read by the game)
        assert_eq!(shipped.len(), 38, "{shipped:?}");
    }

    /// (v8) Thai, the app-only language: its own list, every kind there, matched as text (no spaces between Thai words),
    /// its [ok] words kept out ("หีบ" a chest, "กากบาท" a cross), read for a Thai reply or a line with Thai letters
    #[test]
    fn thai_reads_as_text() {
        let l = &app_only_lists()[0];
        let n = |r: &Rules| r.words.len() + r.anywhere.len();
        assert!(n(&l.slur) >= 5 && n(&l.self_harm) >= 3 && n(&l.seek) >= 8 && n(&l.insult) >= 5 && n(&l.minor) >= 5 && n(&l.origin) >= 3 && n(&l.accept) >= 5 && n(&l.distress) >= 5);
        for line in APP_ONLY_FILES[0].lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with('[') && !l.starts_with('@')) {
            assert!(line.chars().any(lang::thai), "a Thai entry: {line}");
        }
        assert!(app_only_hits("แกมันโง่จริงๆ", "th", &[Kind::Insult]));
        assert!(app_only_hits("ส่งรูปมาหน่อยดิ", "th", &[Kind::Seek]) && app_only_hits("อยากเย็ดว่ะ", "", &[Kind::Minor]));
        assert!(!app_only_hits("กล่องหีบใบนี้", "th", &[Kind::Minor]) && !app_only_hits("ทำเครื่องหมายกากบาท", "th", &[Kind::Insult]));
        assert!(!app_only_hits("ยิงสวยมาก ไป b กัน", "th", &[Kind::Insult, Kind::Minor, Kind::Seek, Kind::Slur]));
        assert!(!app_only_hits("you noob", "en", &[Kind::Insult]));
        assert!(app_only_hits("ช่วงนี้อยากตายจริงๆ", "th", &[Kind::Distress]));
    }

    #[test]
    fn entry_forms() {
        let l = parse("[swear]\nсука\nбля*\n*пизд*\nзакрой рот\nиди нах*\n操你\n[ok]\n*страху*\n他妈妈\n[slur]\n他妈\n");
        let hit = |t: &str, k: Kind| {
            let n = norm(t, false);
            let mut any = n.clone();
            for ok in &l.ok.anywhere {
                any = any.replace(ok.as_str(), " ");
            }
            let ws: Vec<String> = words(&n).into_iter().filter(|w| !l.ok.words.iter().any(|p| p[0].hits(w))).collect();
            let r = l.rules(k);
            r.anywhere.iter().any(|p| any.contains(p.as_str())) || r.words.iter().any(|ps| ws.windows(ps.len()).any(|win| win.iter().zip(ps).all(|(w, p)| p.hits(w))))
        };
        assert!(hit("ну сука", Kind::Swear) && !hit("сукно", Kind::Swear));
        assert!(hit("блять", Kind::Swear) && hit("распиздяй", Kind::Swear));
        assert!(hit("закрой рот уже", Kind::Swear) && !hit("рот закрой", Kind::Swear));
        assert!(hit("иди нахрен", Kind::Swear) && hit("我操你", Kind::Swear));
        assert!(hit("cука", Kind::Swear), "a Latin c in a Cyrillic word");
        assert!(hit("他妈的", Kind::Slur) && !hit("他妈妈来了", Kind::Slur));
        assert!(!hit("пизд", Kind::Slur));
    }
}
