//! The bot voice pack (gm_botvoice): which voices are installed, and each bot's voice for good.
//!
//! Files in the game's `addons/amxmodx/data/gm_botvoice/`:
//! - `voices.ini`: `name sex age language id`, one voice a line. `name` is the voice id everywhere (cards,
//!   career.json, friends): `[a-z0-9_]`, never renamed; a voice a newer pack drops is listed in `retired.ini`.
//! - `assigned.ini`: `voice<TAB>bot name`, the last line for a name wins. The plugin appends the first voice a
//!   bot gets; the app appends pins (friends, Career players: their card's `voice`) before a game starts.
//! - `retired.ini`: `old new` (the closest voice by fingerprint, from the pack builder).
//! - `preview/<name>.ogg`: a short calm line in that voice, for pickers.
//!
//! A bot's voice never changes when the pack grows: only bots without a line get a new voice.

pub mod linux;
pub mod live;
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

/// Pins for several bots at once ((name as the game shows it, voice id)): ones that aren't valid or
/// are pinned already are skipped; a failure is only logged (the bot then gets a voice by its name)
pub fn pin_all(dir: &Path, pins: &[(String, String)]) {
    for (name, voice) in pins {
        if let Err(e) = pin(dir, name, voice) {
            if e.kind() != std::io::ErrorKind::InvalidInput {
                eprintln!("bot voices: couldn't pin {voice} for {name}: {e}");
            }
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("botvoice-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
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
