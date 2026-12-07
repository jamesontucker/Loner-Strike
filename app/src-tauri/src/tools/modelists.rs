//! The modes' lists on a server (`<mode>.weapons.ini`, `<mode>.classes.ini`), for "Send my weapons
//! to…" and "Send my classes to…": a weapon or class is off in a mode until its list names it, and a
//! server on another computer has no Studio of its own. What's sent can be turned on there in the
//! modes it's on in here (the server's own lines all stay), and what's taken off comes out of them.

use super::{classes, classkind, weapons, weaponsend};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Weapons,
    Classes,
}

impl Kind {
    fn suffix(self) -> &'static str {
        match self {
            Kind::Weapons => ".weapons.ini",
            Kind::Classes => ".classes.ini",
        }
    }
    /// Every name a list has (a weapon it says is off too).
    fn listed(self, text: &str) -> Vec<String> {
        match self {
            Kind::Weapons => weapons::parse_offers(text).into_iter().map(|o| o.weapon).collect(),
            Kind::Classes => classes::parse_mode(text).classes.into_iter().map(|o| o.class).collect(),
        }
    }
    /// The names that are on in a list.
    fn on(self, text: &str) -> Vec<String> {
        match self {
            Kind::Weapons => weapons::parse_offers(text).into_iter().filter(|o| o.give != "off").map(|o| o.weapon).collect(),
            Kind::Classes => self.listed(text),
        }
    }
    /// A list with only `names` of the one here, as the Studio writes it.
    fn write(self, mode: &str, text: &str, names: &[String]) -> String {
        match self {
            Kind::Weapons => {
                let offers: Vec<weapons::Offer> = weapons::parse_offers(text).into_iter().filter(|o| names.contains(&o.weapon)).collect();
                weapons::write_offers(mode, &offers)
            }
            Kind::Classes => {
                let mut mc = classes::parse_mode(text);
                mc.classes.retain(|o| names.contains(&o.class));
                classes::write_mode(mode, &mc)
            }
        }
    }
    fn save(self, p: &Path, text: &str, why: &str) -> Result<(), String> {
        match self {
            Kind::Weapons => weaponsend::write_ini(p, text, why),
            Kind::Classes => classkind::write_ini(p, text, why),
        }
    }
}

/// The lists in a game's folder: mode id, file.
fn lists(game: &Path, kind: Kind) -> BTreeMap<String, PathBuf> {
    let Ok(dir) = std::fs::read_dir(game.join(weapons::MODES_DIR)) else { return BTreeMap::new() };
    dir.flatten()
        .filter_map(|e| {
            let file = e.file_name().to_string_lossy().to_string();
            let mode = file.strip_suffix(kind.suffix()).filter(|m| weapons::mode_ok(m))?.to_string();
            Some((mode, e.path()))
        })
        .collect()
}

/// The modes a game has, id and shown name (empty: no modes.ini).
fn modes_of(game: &Path) -> BTreeMap<String, String> {
    let text = weapons::read_text(&game.join(weapons::MODES_DIR).join("modes.ini")).ok().flatten().unwrap_or_default();
    crate::extras::parse_modes(&text).into_iter().collect()
}

fn shown(modes: &BTreeMap<String, String>, id: &str) -> String {
    modes.get(id).cloned().unwrap_or_else(|| id.to_string())
}

/// What turning `names` on would add to each of the server's lists: mode id, the server's text, the
/// names. (Only modes the server has; a list that can't be read is an error, never written over.)
fn plan(local_game: &Path, server_game: &Path, kind: Kind, names: &[String]) -> Result<Vec<(String, String, Vec<String>)>, String> {
    let have = modes_of(server_game);
    let mut out = Vec::new();
    for (mode, file) in lists(local_game, kind) {
        if !have.is_empty() && !have.contains_key(&mode) {
            continue;
        }
        let here = weapons::read_text(&file)?.unwrap_or_default();
        let mut new: Vec<String> = kind.on(&here).into_iter().filter(|n| names.iter().any(|x| x.eq_ignore_ascii_case(n))).collect();
        if new.is_empty() {
            continue;
        }
        let there = weapons::read_text(&server_game.join(weapons::MODES_DIR).join(format!("{mode}{}", kind.suffix())))?.unwrap_or_default();
        let listed = kind.listed(&there);
        new.retain(|n| !listed.contains(n));
        if kind == Kind::Classes {
            new.truncate(classes::MAX_CLASSES.saturating_sub(listed.len()));
        }
        if !new.is_empty() {
            out.push((mode, there, new));
        }
    }
    Ok(out)
}

/// For the question, before anything is sent: each mode of the server's with what would be turned on
/// in it (`on`, of `names`) and what's in its list now (`has`, of `sent`).
pub fn preview(local_game: &Path, server_game: &Path, kind: Kind, names: &[String], sent: &[String]) -> Vec<Value> {
    let modes = modes_of(server_game);
    let mut all: BTreeMap<String, (Vec<String>, Vec<String>)> = BTreeMap::new();
    for (mode, _, new) in plan(local_game, server_game, kind, names).unwrap_or_default() {
        all.entry(mode).or_default().0 = new;
    }
    for (mode, file) in lists(server_game, kind) {
        let text = weapons::read_text(&file).ok().flatten().unwrap_or_default();
        let has: Vec<String> = kind.listed(&text).into_iter().filter(|n| sent.contains(n)).collect();
        if !has.is_empty() {
            all.entry(mode).or_default().1 = has;
        }
    }
    all.into_iter().map(|(id, (on, has))| json!({"id": id, "name": shown(&modes, &id), "on": on, "has": has})).collect()
}

/// Turns `names` on on a server in the modes they're on in here: their lines go under the server's
/// own, where it has none for them. Returns the shown names of the modes changed.
pub fn turn_on(local_game: &Path, server_game: &Path, kind: Kind, names: &[String]) -> Result<Vec<String>, String> {
    let modes = modes_of(server_game);
    let mut out = Vec::new();
    for (mode, there, new) in plan(local_game, server_game, kind, names)? {
        let file = format!("{mode}{}", kind.suffix());
        let here = weapons::read_text(&local_game.join(weapons::MODES_DIR).join(&file))?.unwrap_or_default();
        let lines = kind.write(&mode, &here, &new);
        let text = if there.trim().is_empty() {
            lines
        } else {
            // (without the heading and how it's picked: those are the server's)
            let more: String = lines.lines().filter(|l| !l.starts_with(';') && !l.contains('=')).map(|l| format!("{l}\n")).collect();
            format!("{}\n{more}", there.trim_end())
        };
        kind.save(&server_game.join(weapons::MODES_DIR).join(&file), &text, "Added to a mode's list")?;
        out.push(shown(&modes, &mode));
    }
    Ok(out)
}

/// Takes `names` out of every list on a server; all its other lines stay as they are. Returns the
/// shown names of the modes changed.
pub fn take_out(server_game: &Path, kind: Kind, names: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    if names.is_empty() {
        return Ok(out);
    }
    let modes = modes_of(server_game);
    for (mode, file) in lists(server_game, kind) {
        let text = weapons::read_text(&file)?.unwrap_or_default();
        // (a line is the name it lists, read as the whole list is)
        let left: String = text.split_inclusive('\n').filter(|l| !kind.listed(l).iter().any(|n| names.contains(n))).collect();
        if left == text {
            continue;
        }
        kind.save(&file, &left, "Taken out of a mode's list")?;
        out.push(shown(&modes, &mode));
    }
    Ok(out)
}

/// The lists' part of a send, into its result `v`: `modes` and `modesOff` (the modes changed), or
/// `listError`. `gone`: what isn't on the server any more.
pub fn after_send(v: &mut Value, local_game: &Path, server_game: &Path, kind: Kind, on: bool, gone: &[String]) {
    let strings = |x: &Value| -> Vec<String> { x.as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect() };
    // (what's really there as ours: not one the server has its own of)
    let there = strings(&v["types"]);
    let names: Vec<String> = strings(&v["sent"]).into_iter().filter(|n| there.contains(n)).collect();
    let done = take_out(server_game, kind, gone).and_then(|off| Ok((if on { turn_on(local_game, server_game, kind, &names)? } else { vec![] }, off)));
    if let Value::Object(o) = v {
        match done {
            Ok((on, off)) => {
                o.insert("modes".into(), json!(on));
                o.insert("modesOff".into(), json!(off));
            }
            Err(e) => {
                o.insert("listError".into(), json!(e));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-mlist-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join(weapons::MODES_DIR)).unwrap();
        d
    }
    fn at(d: &Path, file: &str) -> PathBuf {
        d.join(weapons::MODES_DIR).join(file)
    }

    #[test]
    fn a_servers_own_class_list_keeps_its_entries() {
        let (local, server) = (tmp("c-local"), tmp("c-server"));
        std::fs::write(at(&local, "classic.classes.ini"), "pick = random\nwhen = round\nscout any\ntank ct\nother any\n").unwrap();
        std::fs::write(at(&local, "zp.classes.ini"), "pick = team\nscout t\n").unwrap();
        std::fs::write(at(&local, "nothere.classes.ini"), "scout any\n").unwrap();
        std::fs::write(at(&server, "modes.ini"), "classic \"Classic\"\nzp \"Zombie Plague\"\n").unwrap();
        let theirs = "; ours\npick = menu\nmedic any ; the healer\ntank t\n";
        std::fs::write(at(&server, "classic.classes.ini"), theirs).unwrap();
        let names = ["scout".to_string(), "tank".to_string()];
        let on = |m: &Value| m["on"].clone();
        let p = preview(&local, &server, Kind::Classes, &names, &names);
        assert_eq!(p.iter().map(|m| m["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Classic", "Zombie Plague"]);
        assert_eq!((on(&p[0]), p[0]["has"].clone(), on(&p[1])), (json!(["scout"]), json!(["tank"]), json!(["scout"])));
        assert_eq!(turn_on(&local, &server, Kind::Classes, &names).unwrap(), ["Classic", "Zombie Plague"]);
        // theirs whole, ours under it; how players pick stays theirs
        let text = std::fs::read_to_string(at(&server, "classic.classes.ini")).unwrap();
        assert_eq!(text, format!("{theirs}scout any\n"));
        // a new list has the pick it has here
        let mc = classes::parse_mode(&std::fs::read_to_string(at(&server, "zp.classes.ini")).unwrap());
        assert_eq!((mc.pick.as_str(), mc.classes.len()), ("team", 1));
        assert!(!at(&server, "nothere.classes.ini").exists(), "a mode the server doesn't have");
        assert!(turn_on(&local, &server, Kind::Classes, &names).unwrap().is_empty());
        // and out again: only its line
        assert_eq!(take_out(&server, Kind::Classes, &["scout".to_string()]).unwrap(), ["Classic", "Zombie Plague"]);
        assert_eq!(std::fs::read_to_string(at(&server, "classic.classes.ini")).unwrap(), theirs);
        for d in [local, server] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_weapon_taken_off_comes_out_of_the_lists() {
        let server = tmp("w-server");
        std::fs::write(at(&server, "classic.weapons.ini"), "; mine\nlsw:plasma 900 ct buy\nplasma2 - - buy\n; plasma is strong\nPLASMA - - off").unwrap();
        assert_eq!(take_out(&server, Kind::Weapons, &["plasma".to_string()]).unwrap(), ["classic"]);
        assert_eq!(std::fs::read_to_string(at(&server, "classic.weapons.ini")).unwrap(), "; mine\nplasma2 - - buy\n; plasma is strong\n");
        let _ = std::fs::remove_dir_all(server);
    }
}
