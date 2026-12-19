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
    use super::*;

    #[test]
    fn mic_habits_follow_who_they_are() {
        // the plugin's own hash (gm_botvoice hash("ryan", "mic"))
        assert_eq!(hash("", ""), 0x811C9DC5 & 0x7FFF_FFFF);
        assert_eq!(mic_habit("anyone", "talk=silent", None), "never");
        // a chatty teen showoff loves it, a quiet cold old-timer rarely talks, whatever his name
        for n in ["a", "b", "c", "Leek", "kiuas", "Ethan007"] {
            assert_eq!(mic_habit(n, "talk=chatty age=teen ego=showoff", None), "loves", "{n}");
            assert_eq!(mic_habit(n, "talk=quiet warmth=cold age=old", None), "rarely", "{n}");
        }
        // stable for a name
        assert_eq!(mic_habit("Leek", "talk=normal", Some(19)), mic_habit("Leek", "talk=normal", Some(19)));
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
        mic_all(&d, &[("[bH]Leek".into(), "loves"), ("Nap".into(), "rarely")]);
        mic_all(&d, &[("Nap".into(), "sometimes"), ("a\tb".into(), "loves"), ("Zed".into(), "never")]);
        let m = mic_habits(&d);
        assert_eq!(m.len(), 2);
        assert_eq!(m["[bH]Leek"], "loves");
        assert_eq!(m["Nap"], "sometimes");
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
