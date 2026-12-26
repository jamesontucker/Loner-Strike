//! The bot voice pack (gm_botvoice): which voices are installed, and each bot's voice for good.
//!
//! Files in the game's `addons/amxmodx/data/gm_botvoice/`:
//! - `voices.ini`: `name sex age language id`, one voice a line. `name` is the voice id everywhere (cards,
//!   career.json, friends): `[a-z0-9_]`, never renamed; a voice a newer pack drops is listed in `retired.ini`.
//! - `assigned.ini`: `voice<TAB>bot name`, the last line for a name wins. The plugin appends the first voice a
//!   bot gets; the app appends pins (friends, Career players: their card's `voice`) before a game starts.
//! - `pinned.ini`: `voice<TAB>bot name`: the card voices of the game about to start, written whole by the app
//!   (Career players, invited friends). The plugin never changes a pinned bot's voice; a bot's own voice that
//!   isn't of its chat language's native cast is picked again from that cast.
//! - `retired.ini`: `old new` (the closest voice by fingerprint, from the pack builder).
//! - `preview/<name>.ogg`: a short calm line in that voice, for pickers.
//!
//! A bot's voice never changes when the pack grows: only bots without a line get a new voice, and a bot that
//! chats in a language with a native cast (voices.ini's 6th field "native") gets one of those voices.

/// The languages bots speak aloud (the voice model's: ls-tts, app/tts-agent/src/speech.rs LANGS; gm_botvoice's
/// model_lang): ISO codes. Bot chat in any other language is typed: the model can't say it.
pub const SPOKEN: [&str; 10] = ["en", "zh", "fr", "de", "it", "ja", "ko", "pt", "ru", "es"];

/// The languages only the pack speaks (pack 2f, then 2g: native casts for speech-to-text languages the model can't say): a
/// bot that chats in one gets a voice of its cast and says the pack's lines in it, and types the rest (gm_botvoice
/// voice_lang). The codes are the bot chat's (LS_LANG_DIR: "cs", "kk"); gm_botvoice takes AMX Mod X's "cz" and "kz" too.
pub const PACK_SPOKEN: [(&str, &str); 13] = [
    ("lv", "Latvian"),
    ("pl", "Polish"),
    ("tr", "Turkish"),
    ("uk", "Ukrainian"),
    ("ro", "Romanian"),
    ("bg", "Bulgarian"),
    ("cs", "Czech"),
    ("sr", "Serbian"),
    ("hr", "Croatian"),
    ("lt", "Lithuanian"),
    ("kk", "Kazakh"),
    ("uz", "Uzbek"),
    ("hu", "Hungarian"),
];

/// The languages bots speak aloud on this computer: the model's, and the ones the installed pack has a native cast of
pub fn spoken_here(natives: &std::collections::HashSet<String>, cast: &[Voice]) -> Vec<&'static str> {
    let mut out = SPOKEN.to_vec();
    out.extend(PACK_SPOKEN.iter().filter(|(_, name)| cast.iter().any(|v| v.language == *name && natives.contains(&v.id))).map(|(c, _)| *c));
    out
}

pub mod linux;
pub mod live;
pub mod micspam;
pub mod pack;

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    pub id: String,
    /// "m" or "f"
    pub sex: String,
    pub age: u8,
    pub language: String,
    pub preview: Option<PathBuf>,
}

pub fn dir(cstrike: &Path) -> PathBuf {
    cstrike.join("addons/amxmodx/data/gm_botvoice")
}

/// A voice id as cards may carry it
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 23 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// The installed cast (empty: no pack)
pub fn cast(dir: &Path) -> Vec<Voice> {
    let Ok(t) = fs::read_to_string(dir.join("voices.ini")) else { return vec![] };
    t.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with(';') && !l.starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() < 4 || !valid_id(f[0]) {
                return None;
            }
            let p = dir.join("preview").join(format!("{}.ogg", f[0]));
            Some(Voice { id: f[0].into(), sex: f[1].into(), age: f[2].parse().ok()?, language: f[3].into(), preview: p.exists().then_some(p) })
        })
        .collect()
}

/// The native-cast voices of a cast's folder (voices.ini's 6th field "native")
pub fn native_ids(dir: &Path) -> std::collections::HashSet<String> {
    fs::read_to_string(dir.join("voices.ini"))
        .unwrap_or_default()
        .lines()
        .filter(|l| l.split_whitespace().nth(5) == Some("native"))
        .filter_map(|l| l.split_whitespace().next().filter(|v| valid_id(v)).map(String::from))
        .collect()
}

/// The voice model's language (voices.ini's 4th field) for a bot chat language (gm_botvoice model_lang); None
/// when the model doesn't speak it, so the bot types its lines
pub fn spoken_name(code: &str) -> Option<&'static str> {
    let c = code.to_ascii_lowercase();
    Some(match c.as_str() {
        "" | "en" => "English",
        "de" => "German",
        "es" => "Spanish",
        "fr" => "French",
        "it" => "Italian",
        "ru" => "Russian",
        "ja" => "Japanese",
        "ko" => "Korean",
        _ if c.starts_with("pt") => "Portuguese",
        _ if c.starts_with("zh") => "Chinese",
        _ => return None,
    })
}

/// The language a bot with this name chats in, as gm_botchat works it out (ls_botlang.inc ls_bot_lang: the
/// name's FNV-1a, the server's gm_botlang, gm_botlang_mix and gm_botlang_other, and the host's language for
/// "auto"): a code of smartchat::lang::LANGS
pub fn chat_lang(name: &str, botlang: &str, mix: i32, other: &str, host: &str) -> &'static str {
    use crate::smartchat::lang::{index, LANGS};
    let n = LANGS.len();
    let main = index(botlang).or_else(|| index(host)).unwrap_or(0);
    let mut h: u32 = 2166136261;
    for b in name.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    let h = h & 0x7FFF_FFFF;
    let roll = ((h / 5003) ^ h.wrapping_mul(31)) & 0x7FFF_FFFF;
    if mix <= 0 || (roll % 100) as i32 >= mix {
        return LANGS[main];
    }
    let other = index(other);
    match other {
        Some(o) if o != main => return LANGS[o],
        Some(_) if main != 0 => return LANGS[0],
        _ => {}
    }
    if (roll / 100) % 2 == 0 && main != 0 {
        return LANGS[0];
    }
    let mut pick = (roll as usize / 200) % (n - 1) + 1;
    if pick == main {
        pick = pick % (n - 1) + 1;
    }
    LANGS[pick]
}

/// gm_botvoice's own source: its age table is read from it (age_bands), so the picker and the game never differ
const PLUGIN: &str = include_str!("../../../../plugins/scripting/gm_botvoice.sma");

/// gm_botvoice's age table (AGE_LO, AGE_HI): the voices' ages (lowest, highest) for each of gm_people's ages,
/// kid, teen, adult, old, read from the plugin's own source (a change there, new kid or old voices' ages, is
/// picked up here with it)
pub fn age_bands() -> &'static [(u8, u8)] {
    static B: std::sync::OnceLock<Vec<(u8, u8)>> = std::sync::OnceLock::new();
    B.get_or_init(|| {
        let arr = |name: &str| -> Vec<u8> {
            PLUGIN.lines().find(|l| l.trim_start().starts_with(&format!("new const {name}[]"))).and_then(|l| l.split_once('{')).and_then(|(_, r)| r.split_once('}')).map(|(n, _)| n.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default()
        };
        let (lo, hi) = (arr("AGE_LO"), arr("AGE_HI"));
        lo.into_iter().zip(hi).collect()
    })
}

/// gm_botvoice's VERY_OLD (its #define): a voice this old only for someone who's that old, and someone that old
/// gets one of those first (the 2.0 very old voices, 75-90; read from the plugin's source like the age table)
pub fn very_old() -> u8 {
    static V: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *V.get_or_init(|| {
        PLUGIN.lines().find_map(|l| l.trim_start().strip_prefix("#define VERY_OLD")).and_then(|r| r.split_whitespace().next()).and_then(|n| n.parse().ok()).unwrap_or(u8::MAX)
    })
}

/// gm_people's ages, as age_bands has them
pub const AGES: [&str; 4] = ["kid", "teen", "adult", "old"];

/// Someone's age (an index of AGES): their traits' "age=" (gm_people's word), else from their age in years
/// (mic_habit's rule), else None (rolled from the name in the game: any age fits)
pub fn age_band(traits: &str, years: Option<u8>) -> Option<usize> {
    let word = traits.split_whitespace().find_map(|t| t.strip_prefix("age="));
    if let Some(i) = word.and_then(|w| AGES.iter().position(|a| a.eq_ignore_ascii_case(w))) {
        return Some(i);
    }
    years.map(|a| match a {
        0..=16 => 0,
        17..=19 => 1,
        40.. => 3,
        _ => 2,
    })
}

/// voices.ini's language for a bot chat language: the model's (spoken_name) or a pack-only cast's (PACK_SPOKEN)
pub fn cast_name(code: &str) -> Option<&'static str> {
    // (AMX Mod X's own codes for the pack-only ones: "ua", "cz", "kz")
    let pack = match code.to_ascii_lowercase().as_str() {
        "ua" => "uk",
        "cz" => "cs",
        "kz" => "kk",
        _ => code,
    };
    spoken_name(code).or_else(|| PACK_SPOKEN.iter().find(|(c, _)| pack.eq_ignore_ascii_case(c)).map(|(_, n)| *n))
}

/// The voices that fit someone (gm_botvoice pick's rule): of their sex ("m" or "f"), of the native cast of the
/// language they chat in when the pack has one, else of the main cast (which speaks English), and of their
/// age (age_bands; none in it: the plugin's next reach, 8 years either side). With an age, a very old voice
/// (very_old()) fits only someone `years` that old, and someone that old gets one of those when the pack has any
/// (gm_botvoice age_fits: a 45-year-old isn't offered an 84-year-old's voice)
pub fn fitting<'a>(cast: &'a [Voice], natives: &std::collections::HashSet<String>, sex: &str, lang: &str, age: Option<usize>, years: Option<u8>) -> Vec<&'a Voice> {
    let spoken = cast_name(lang).filter(|l| *l != "English");
    let native_of = |v: &Voice| natives.contains(&v.id) && Some(v.language.as_str()) == spoken;
    let has_native = cast.iter().any(|v| native_of(v));
    let mut all: Vec<&Voice> = cast.iter().filter(|v| v.sex == sex).filter(|v| if has_native { native_of(v) } else { !natives.contains(&v.id) }).collect();
    let Some(&(lo, hi)) = age.and_then(|a| age_bands().get(a)) else { return all };
    let vo = very_old(); let old_one = years.is_some_and(|y| y >= vo);
    let same: Vec<&Voice> = all.iter().copied().filter(|v| (v.age >= vo) == old_one).collect();
    if !same.is_empty() {
        all = same;
    }
    for slack in [0u8, 8] {
        let near: Vec<&Voice> = all.iter().copied().filter(|v| v.age >= lo.saturating_sub(slack) && v.age <= hi.saturating_add(slack)).collect();
        if !near.is_empty() {
            return near;
        }
    }
    all
}

pub fn installed(dir: &Path) -> bool {
    !cast(dir).is_empty()
}

fn retired(dir: &Path) -> HashMap<String, String> {
    fs::read_to_string(dir.join("retired.ini"))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            (f.len() == 2 && !l.starts_with(';')).then(|| (f[0].to_string(), f[1].to_string()))
        })
        .collect()
}

/// Every bot's stored voice (name -> voice id), as the plugin reads it
pub fn assigned(dir: &Path) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for l in fs::read_to_string(dir.join("assigned.ini")).unwrap_or_default().lines() {
        let l = l.trim_end_matches('\r');
        if let Some((v, name)) = l.split_once('\t') {
            if !v.is_empty() && !name.is_empty() && !v.starts_with(';') {
                m.insert(name.to_string(), v.to_string());
            }
        }
    }
    m
}

/// A bot's voice now: its stored one, or what replaced it (a card exports this)
pub fn voice_of(dir: &Path, name: &str) -> Option<String> {
    let mut v = assigned(dir).remove(name)?;
    let have: Vec<String> = cast(dir).into_iter().map(|c| c.id).collect();
    let r = retired(dir);
    for _ in 0..8 {
        if have.is_empty() || have.contains(&v) {
            return Some(v);
        }
        v = r.get(&v)?.clone();
    }
    None
}

/// Pins for several bots at once ((name as the game shows it, voice id)), the card voices of the game about to
/// start: each into assigned.ini (ones that aren't valid or are pinned already are skipped), and pinned.ini
/// rewritten with exactly these (a card set back to Automatic is no longer pinned). A failure is only logged
/// (the bot then gets a voice by its name).
pub fn pin_all(dir: &Path, pins: &[(String, String)]) {
    let mut kept = String::new();
    for (name, voice) in pins {
        match pin(dir, name, voice) {
            Ok(()) => kept.push_str(&format!("{voice}\t{name}\n")),
            Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => {}
            Err(e) => eprintln!("bot voices: couldn't pin {voice} for {name}: {e}"),
        }
    }
    let file = dir.join("pinned.ini");
    if kept.is_empty() && !file.exists() {
        return;
    }
    if let Err(e) = fs::create_dir_all(dir).and_then(|_| crate::sys::write_atomic(&file, kept.as_bytes())) {
        eprintln!("bot voices: couldn't write pinned.ini: {e}");
    }
}

/// The pinned card voices (name -> voice id), as the plugin reads pinned.ini
pub fn pinned(dir: &Path) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for l in fs::read_to_string(dir.join("pinned.ini")).unwrap_or_default().lines() {
        if let Some((v, name)) = l.trim_end_matches('\r').split_once('\t') {
            if valid_id(v) && !name.is_empty() {
                m.insert(name.to_string(), v.to_string());
            }
        }
    }
    m
}

/// Pin a bot's voice (a friend's or Career player's card): written before the game starts; the plugin reads it
/// at map start. Nothing is written when it's already that voice.
pub fn pin(dir: &Path, name: &str, voice: &str) -> std::io::Result<()> {
    if !valid_id(voice) || name.is_empty() || name.contains(['\t', '\n', '\r']) {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "voice id or name"));
    }
    if assigned(dir).get(name).map(String::as_str) == Some(voice) {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    let mut f = fs::OpenOptions::new().create(true).append(true).open(dir.join("assigned.ini"))?;
    writeln!(f, "{voice}\t{name}")
}

// ---- each bot's mic habit ------------------------------------------------------------------------
// How much a bot talks on the mic around the Talk vs type level (gm_botvoice_talk): "loves" talking,
// "sometimes", "rarely", or "never" ("silent" bots). gm_botvoice works it out from who the bot is
// (gm_people's traits and its name); a card's habit (a Career player's, a bot friend's) is written into
// the game's mic.ini before the night, worked out here the same way unless the player set it.

/// The habits a card may have ("" or "auto": worked out from the card)
pub const HABITS: [&str; 3] = ["loves", "sometimes", "rarely"];

/// gm_botvoice's name hash (FNV-1a over both strings, 31 bits)
fn hash(a: &str, b: &str) -> u32 {
    let mut h: u32 = 0x811C9DC5;
    for c in a.bytes().chain(b.bytes()) {
        h = (h ^ c as u32).wrapping_mul(16777619);
    }
    h & 0x7FFF_FFFF
}

/// A card's mic habit from its traits ("talk=chatty age=teen ...", gm_people's words; missing ones
/// count as the middle) and its name: the same rule as gm_botvoice's habit_from. `age_years`: the card's
/// age, used when its traits don't say one.
pub fn mic_habit(name: &str, traits: &str, age_years: Option<u8>) -> &'static str {
    let get = |k: &str| traits.split_whitespace().find_map(|t| t.strip_prefix(k).and_then(|r| r.strip_prefix('=')));
    let idx = |k: &str, values: &[&str], def: usize| get(k).and_then(|v| values.iter().position(|x| x.eq_ignore_ascii_case(v))).unwrap_or(def);
    let talk = idx("talk", &["silent", "quiet", "normal", "chatty", "spammer"], 2);
    if talk == 0 {
        return "never";
    }
    let age_def = match age_years {
        Some(a) if a <= 16 => 0,
        Some(a) if a <= 19 => 1,
        Some(a) if a >= 40 => 3,
        _ => 2,
    };
    let age = idx("age", &["kid", "teen", "adult", "old"], age_def);
    let ego = idx("ego", &["humble", "normal", "showoff"], 1);
    let warmth = idx("warmth", &["cold", "neutral", "warm"], 1);
    let role = idx("role", &["regular", "drifter", "admin", "clan", "afk"], 0);
    let humor = idx("humor", &["none", "dry", "goofy", "troll"], 0);
    const TALK: [i32; 5] = [0, -4, 0, 4, 6];
    const AGE: [i32; 4] = [2, 2, 0, -2];
    const EGO: [i32; 3] = [-1, 0, 2];
    const WARMTH: [i32; 3] = [-2, 0, 1];
    const ROLE: [i32; 5] = [0, 0, 1, 2, -2];
    const HUMOR: [i32; 4] = [0, 0, 1, 1];
    let score = TALK[talk] + AGE[age] + EGO[ego] + WARMTH[warmth] + ROLE[role] + HUMOR[humor] + (hash(name, "mic") % 7) as i32 - 3;
    if score >= 3 {
        "loves"
    } else if score <= -3 {
        "rarely"
    } else {
        "sometimes"
    }
}

/// A card's habit: the one set on it (`set`, one of HABITS), else worked out
pub fn habit_or(set: &str, name: &str, traits: &str, age_years: Option<u8>) -> &'static str {
    HABITS.iter().find(|h| **h == set).copied().unwrap_or_else(|| mic_habit(name, traits, age_years))
}

/// mic.ini's habits by name, as the plugin reads it
pub fn mic_habits(dir: &Path) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for l in fs::read_to_string(dir.join("mic.ini")).unwrap_or_default().lines() {
        if let Some((h, name)) = l.trim_end_matches('\r').split_once('\t') {
            if HABITS.contains(&h) && !name.is_empty() {
                m.insert(name.to_string(), h.to_string());
            }
        }
    }
    m
}

/// Habits for several bots at once ((name as the game shows it, habit)), into mic.ini: the others kept,
/// written only when something changed. "never" isn't written (the plugin knows a silent bot itself).
pub fn mic_all(dir: &Path, habits: &[(String, &str)]) {
    let mut m = mic_habits(dir);
    let before = m.clone();
    for (name, h) in habits {
        if HABITS.contains(h) && !name.is_empty() && !name.contains(['\t', '\n', '\r']) {
            m.insert(name.clone(), h.to_string());
        }
    }
    if m == before {
        return;
    }
    let mut names: Vec<&String> = m.keys().collect();
    names.sort();
    let text: String = std::iter::once("; Each card's mic habit (loves, sometimes, rarely), written by Loner-Strike: habit<TAB>name\n".to_string())
        .chain(names.into_iter().map(|n| format!("{}\t{n}\n", m[n])))
        .collect();
    if let Err(e) = fs::create_dir_all(dir).and_then(|_| crate::sys::write_atomic(&dir.join("mic.ini"), text.as_bytes())) {
        eprintln!("bot voices: couldn't write mic habits: {e}");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_age_table_is_the_plugins() {
        let b = super::age_bands();
        assert_eq!(b.len(), 4, "{b:?}");
        assert!(b.iter().all(|(lo, hi)| lo <= hi));
        assert_eq!(super::age_band("talk=chatty age=teen", Some(30)), Some(1));
        assert_eq!(super::age_band("", Some(45)), Some(3));
        assert_eq!(super::age_band("", None), None);
    }

    #[test]
    fn voices_fit_by_sex_language_and_age() {
        let v = |id: &str, sex: &str, age: u8, lang: &str| super::Voice { id: id.into(), sex: sex.into(), age, language: lang.into(), preview: None };
        let cast = vec![v("a", "m", 19, "English"), v("b", "m", 30, "English"), v("c", "f", 30, "English"), v("d", "m", 30, "German")];
        let natives: std::collections::HashSet<String> = ["d".to_string()].into();
        let ids = |l: Vec<&super::Voice>| l.iter().map(|v| v.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(super::fitting(&cast, &natives, "m", "en", None, None)), ["a", "b"]);
        assert_eq!(ids(super::fitting(&cast, &natives, "m", "de", None, None)), ["d"], "a German chatter gets the German cast");
        assert_eq!(ids(super::fitting(&cast, &natives, "m", "pl", None, None)), ["a", "b"], "no Polish cast: the main one");
        // (pack 2f: a Polish cast, for Polish chatters only)
        let mut cast_pl = cast.clone();
        cast_pl.push(v("p", "m", 27, "Polish"));
        let natives_pl: std::collections::HashSet<String> = ["d".to_string(), "p".to_string()].into();
        assert_eq!(ids(super::fitting(&cast_pl, &natives_pl, "m", "pl", None, None)), ["p"], "a Polish chatter gets the Polish cast");
        assert_eq!(ids(super::fitting(&cast_pl, &natives_pl, "m", "en", None, None)), ["a", "b"], "an English chatter never gets it");
        assert_eq!(ids(super::fitting(&cast_pl, &natives_pl, "m", "tr", None, None)), ["a", "b"], "no Turkish cast: the main one");
        assert_eq!(super::spoken_here(&natives_pl, &cast_pl).len(), 11, "the model's ten and Polish");
        assert_eq!(super::spoken_here(&natives, &cast), super::SPOKEN.to_vec());
        assert_eq!(ids(super::fitting(&cast, &natives, "f", "en", None, None)), ["c"]);
        assert_eq!(ids(super::fitting(&cast, &natives, "m", "en", Some(2), Some(30))), ["b"], "an adult: not the teen's voice");
        // (the 2.0 age groups: a kid voice for a kid, a very old voice only for someone very old)
        let mut cast2 = cast.clone();
        cast2.push(v("k", "m", 13, "English"));
        cast2.push(v("o", "m", 84, "English"));
        cast2.push(v("e", "m", 55, "English"));
        assert_eq!(ids(super::fitting(&cast2, &natives, "m", "en", Some(0), Some(13))), ["k"], "a kid: the kid band (12-16)");
        assert_eq!(ids(super::fitting(&cast2, &natives, "m", "en", Some(3), Some(45))), ["e"], "45: old band, but not the 84-year-old's voice");
        assert_eq!(ids(super::fitting(&cast2, &natives, "m", "en", Some(3), Some(84))), ["o"], "a grandpa gamer: the very old voice");
        assert_eq!(ids(super::fitting(&cast, &natives, "m", "en", Some(3), Some(84))), ["a", "b"], "a pack without very old voices: none in the band, every voice of the cast (as before)");
        assert_eq!(super::chat_lang("Vex", "auto", 0, "en", "de"), "de", "auto: the host's language");
        assert_eq!(super::chat_lang("Vex", "en", 0, "en", "de"), "en");
    }

    use super::*;

    #[test]
    fn mic_habits_follow_who_they_are() {
        // the plugin's own hash (gm_botvoice hash("ryan", "mic"))
        assert_eq!(hash("", ""), 0x811C9DC5 & 0x7FFF_FFFF);
        assert_eq!(mic_habit("anyone", "talk=silent", None), "never");
        // a chatty teen showoff loves it, a quiet cold old-timer rarely talks, whatever his name
        for n in ["a", "b", "c", "Vex", "kiuas", "Ethan007"] {
            assert_eq!(mic_habit(n, "talk=chatty age=teen ego=showoff", None), "loves", "{n}");
            assert_eq!(mic_habit(n, "talk=quiet warmth=cold age=old", None), "rarely", "{n}");
        }
        // stable for a name
        assert_eq!(mic_habit("Vex", "talk=normal", Some(19)), mic_habit("Vex", "talk=normal", Some(19)));
        // the card's age counts when its traits don't say: young players talk more
        let young = (0..200).filter(|i| mic_habit(&format!("p{i}"), "talk=normal", Some(16)) == "loves").count();
        let old = (0..200).filter(|i| mic_habit(&format!("p{i}"), "talk=normal", Some(45)) == "loves").count();
        assert!(young > old, "{young} {old}");
        // one set on the card wins
        assert_eq!(habit_or("rarely", "x", "talk=spammer", None), "rarely");
        assert_eq!(habit_or("", "x", "talk=spammer age=teen", None), "loves");
    }

    #[test]
    fn mic_ini_keeps_others_and_skips_bad_names() {
        let d = tmp("mic");
        mic_all(&d, &[("[bH]Vex".into(), "loves"), ("Sable".into(), "rarely")]);
        mic_all(&d, &[("Sable".into(), "sometimes"), ("a\tb".into(), "loves"), ("Zed".into(), "never")]);
        let m = mic_habits(&d);
        assert_eq!(m.len(), 2);
        assert_eq!(m["[bH]Vex"], "loves");
        assert_eq!(m["Sable"], "sometimes");
    }

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("botvoice-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn pinned_ini_is_the_card_voices_of_the_game_now() {
        let d = tmp("pinned");
        fs::write(d.join("voices.ini"), "dad m 46 English 1\nde_m24 m 24 German 301 native\n").unwrap();
        pin_all(&d, &[("Brownie".into(), "dad".into()), ("Kurt".into(), "de_m24".into()), ("bad\tname".into(), "dad".into()), ("X".into(), "Not Valid".into())]);
        let p = pinned(&d);
        assert_eq!(p.len(), 2);
        assert_eq!(p["Brownie"], "dad");
        assert_eq!(p["Kurt"], "de_m24");
        // (assigned.ini has them too: the bot keeps that voice in games without the app's pins)
        assert_eq!(assigned(&d)["Kurt"], "de_m24");
        // the next game's cards: Kurt set back to Automatic is no longer pinned (his voice stays his own)
        pin_all(&d, &[("Brownie".into(), "dad".into())]);
        let p = pinned(&d);
        assert_eq!(p.len(), 1);
        assert!(!p.contains_key("Kurt"));
        assert_eq!(voice_of(&d, "Kurt").as_deref(), Some("de_m24"));
        // a game with no cards clears the pins
        pin_all(&d, &[]);
        assert!(pinned(&d).is_empty());
        // and nothing is written where there never were pins
        let e = tmp("pinned-none");
        pin_all(&e, &[]);
        assert!(!e.join("pinned.ini").exists());
    }

    /// The languages the app says bots speak aloud are ls-tts's and gm_botvoice's
    #[test]
    fn spoken_languages_match_ls_tts_and_the_plugin() {
        let root = crate::setup::repo_root();
        let speech = fs::read_to_string(root.join("app/tts-agent/src/speech.rs")).unwrap();
        let plugin = fs::read_to_string(root.join("plugins/scripting/gm_botvoice.sma")).unwrap();
        // every Lang's first code, in order of LANGS
        let firsts: Vec<String> = speech
            .lines()
            .filter(|l| l.trim_start().starts_with("Lang { model:"))
            .map(|l| l.split("codes: &[\"").nth(1).unwrap().split('"').next().unwrap().split('-').next().unwrap().to_string())
            .collect();
        let mut a: Vec<&str> = firsts.iter().map(String::as_str).collect();
        let mut b: Vec<&str> = SPOKEN.to_vec();
        a.sort();
        b.sort();
        assert_eq!(a, b);
        for code in SPOKEN.iter().filter(|c| **c != "en") {
            assert!(plugin.contains(&format!("equali(code, \"{code}\"")), "gm_botvoice's model_lang has no {code}");
        }
        // (the pack-only casts: gm_botvoice's voice_lang and LANG_NAME have them, ls-tts doesn't)
        for (code, name) in PACK_SPOKEN {
            assert!(plugin.contains(&format!("equali(code, \"{code}\"")) && plugin.contains(&format!("\"{name}\"")), "gm_botvoice has no {code}");
            assert!(!a.contains(&code), "ls-tts speaks {code}: not a pack-only language");
        }
    }

    #[test]
    fn pack_only_casts_by_either_code() {
        assert_eq!(cast_name("cs"), Some("Czech"));
        assert_eq!(cast_name("cz"), Some("Czech"));
        assert_eq!(cast_name("kz"), Some("Kazakh"));
        assert_eq!(cast_name("sr"), Some("Serbian"));
        assert_eq!(cast_name("uz"), Some("Uzbek"));
        assert_eq!(cast_name("hu"), Some("Hungarian"));
        assert_eq!(cast_name("ua"), Some("Ukrainian"));
        assert_eq!(cast_name("de"), Some("German"));
        assert_eq!(cast_name("sk"), None);
    }

    #[test]
    fn pins_stay_when_the_pack_grows() {
        let d = tmp("grow");
        fs::write(d.join("voices.ini"), "dad m 46 English 1\nmel f 29 English 2\n").unwrap();
        pin(&d, "Brownie", "dad").unwrap();
        pin(&d, "<GoD> Yeti", "mel").unwrap();
        let before = assigned(&d);
        fs::write(d.join("voices.ini"), "dad m 46 English 1\nmel f 29 English 2\nkai m 29 German 3\nozzy m 25 English 4\n").unwrap();
        assert_eq!(assigned(&d), before);
        assert_eq!(voice_of(&d, "Brownie").as_deref(), Some("dad"));
        assert_eq!(voice_of(&d, "<GoD> Yeti").as_deref(), Some("mel"));
        assert_eq!(cast(&d).len(), 4);
    }

    #[test]
    fn last_line_wins_and_repins_are_not_rewritten() {
        let d = tmp("last");
        pin(&d, "ryan", "dad").unwrap();
        pin(&d, "ryan", "dad").unwrap();
        assert_eq!(fs::read_to_string(d.join("assigned.ini")).unwrap().lines().count(), 1);
        pin(&d, "ryan", "kai").unwrap();
        assert_eq!(voice_of(&d, "ryan").as_deref(), Some("kai"));
    }

    #[test]
    fn a_dropped_voice_follows_retired() {
        let d = tmp("retired");
        fs::write(d.join("voices.ini"), "w6364 f 22 German 1\n").unwrap();
        fs::write(d.join("retired.ini"), "m0208 m0208_old\nm0208_old w6364\n").unwrap();
        pin(&d, "liam69", "m0208").unwrap();
        assert_eq!(voice_of(&d, "liam69").as_deref(), Some("w6364"));
        assert_eq!(voice_of(&d, "nobody"), None);
    }

    #[test]
    fn ids_and_names_are_checked() {
        let d = tmp("bad");
        assert!(pin(&d, "x", "Cast/Dad").is_err());
        assert!(pin(&d, "a\tb", "dad").is_err());
        assert!(valid_id("w6364_oldd") && !valid_id("") && !valid_id("a-b"));
        assert!(!installed(&d));
    }
}
