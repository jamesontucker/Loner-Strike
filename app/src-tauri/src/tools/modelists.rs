//! The modes' lists on a server (`<mode>.weapons.ini`, `<mode>.classes.ini`), for "Send my weapons
//! to…" and "Send my classes to…": a weapon or class is off in a mode until its list names it, and a
//! server on another computer has no Studio of its own. What's sent can be turned on there in the
//! modes it's on in here (the server's own lines all stay), and what's taken off comes out of them.
//!
//! One function, `changes`, says what happens: the question shown first (`look`) and the send both go
//! by it, and a send told what the question said (`plan`) does nothing when that isn't so any more.
//!
//! - `GET /api/tools/<weapons|classes>/send-preview?q={servers, add, remove, modes}` → {servers: [{id,
//!   name, plan, modes: [{id, name, on, off, noFit, unread}], error?}]}

use super::{classes, classkind, weapons, weaponsend};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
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
    /// The name a list's line has (a weapon it says is off too).
    fn line(self, l: &str) -> Option<String> {
        match self {
            Kind::Weapons => weapons::parse_offers(l).into_iter().map(|o| o.weapon).next(),
            Kind::Classes => classes::parse_mode(l).classes.into_iter().map(|o| o.class).next(),
        }
    }
    /// How many names a list takes.
    fn room(self) -> usize {
        match self {
            Kind::Weapons => usize::MAX,
            Kind::Classes => classes::MAX_CLASSES,
        }
    }
    /// The names that are on in a list.
    fn on(self, text: &str) -> Vec<String> {
        match self {
            Kind::Weapons => weapons::parse_offers(text).into_iter().filter(|o| o.give != "off").map(|o| o.weapon).collect(),
            Kind::Classes => classes::parse_mode(text).classes.into_iter().map(|o| o.class).collect(),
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

/// A list's text, none when there's no such file. (Anything else that keeps it from being read is an
/// error: a list that can't be read is never written over.)
fn read(p: &Path) -> Result<Option<String>, String> {
    match std::fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(crate::i18n::Msg::new("tools.creatures.couldntRead", "Couldn't read {{path}}: {{reason}}").arg("path", p.display()).arg("reason", &e).en()),
        Ok(_) => weapons::read_text(p)?.map(Some).ok_or_else(|| crate::i18n::Msg::new("tools.modelists.couldntRead", "Couldn't read {{path}}.").arg("path", p.display()).en()),
    }
}

fn file(game: &Path, kind: Kind, mode: &str) -> PathBuf {
    game.join(weapons::MODES_DIR).join(format!("{mode}{}", kind.suffix()))
}

/// The modes with a list in a game's folder.
fn lists(game: &Path, kind: Kind) -> Result<BTreeSet<String>, String> {
    let d = game.join(weapons::MODES_DIR);
    let bad = |e: std::io::Error| format!("Couldn't read {}: {e}", d.display());
    let dir = match std::fs::read_dir(&d) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        r => r.map_err(bad)?,
    };
    let mut out = BTreeSet::new();
    for e in dir {
        let name = e.map_err(bad)?.file_name().to_string_lossy().to_string();
        if let Some(m) = name.strip_suffix(kind.suffix()).filter(|m| weapons::mode_ok(m)) {
            out.insert(m.to_string());
        }
    }
    Ok(out)
}

/// What a send does to one of the server's modes' lists.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub id: String,
    pub name: String,
    /// turned on in it
    pub on: Vec<String>,
    /// taken out of it
    pub off: Vec<String>,
    /// not turned on: the list is full
    pub no_fit: Vec<String>,
    /// the list can't be read: it's left alone
    pub unread: bool,
}

/// What turning `on` on and taking `off` out does to the server's lists, mode by mode (only modes the
/// server has are turned on in).
pub fn changes(local_game: &Path, server_game: &Path, kind: Kind, on: &[String], off: &[String]) -> Result<Vec<Change>, String> {
    let mut out = Vec::new();
    if on.is_empty() && off.is_empty() {
        return Ok(out);
    }
    let modes: BTreeMap<String, String> = crate::extras::parse_modes(&read(&server_game.join(weapons::MODES_DIR).join("modes.ini"))?.unwrap_or_default()).into_iter().collect();
    let here = if on.is_empty() { BTreeSet::new() } else { lists(local_game, kind)? };
    let there = lists(server_game, kind)?;
    for id in here.union(&there) {
        let mut c = Change { id: id.clone(), name: modes.get(id).cloned().unwrap_or_else(|| id.clone()), ..Change::default() };
        let mut want: Vec<String> = vec![];
        if here.contains(id) && (modes.is_empty() || modes.contains_key(id)) {
            match read(&file(local_game, kind, id)) {
                Ok(t) => want = kind.on(&t.unwrap_or_default()).into_iter().filter(|n| on.contains(n)).collect(),
                Err(_) => c.unread = true,
            }
        }
        if !c.unread && (!want.is_empty() || (!off.is_empty() && there.contains(id))) {
            match read(&file(server_game, kind, id)) {
                Err(_) => c.unread = true,
                Ok(t) => {
                    let listed: BTreeSet<String> = t.unwrap_or_default().lines().filter_map(|l| kind.line(l)).collect();
                    c.off = listed.iter().filter(|n| off.contains(n)).cloned().collect();
                    let room = kind.room().saturating_sub(listed.len() - c.off.len());
                    c.on = want.into_iter().filter(|n| !listed.contains(n)).collect();
                    if c.on.len() > room {
                        c.no_fit = c.on.split_off(room);
                    }
                }
            }
        }
        if c.unread || !(c.on.is_empty() && c.off.is_empty() && c.no_fit.is_empty()) {
            out.push(c);
        }
    }
    Ok(out)
}

/// `changes`, and it all as one word: the same when nothing about it has changed.
pub fn plan(local_game: &Path, server_game: &Path, kind: Kind, on: &[String], off: &[String]) -> (String, Result<Vec<Change>, String>) {
    let r = changes(local_game, server_game, kind, on, off);
    let word = r.as_ref().ok().and_then(|c| serde_json::to_string(c).ok()).unwrap_or_else(|| UNREAD.into());
    (word, r)
}
/// The plan when the lists can't be read.
pub const UNREAD: &str = "unread";

fn apply(local_game: &Path, server_game: &Path, kind: Kind, c: &Change) -> Result<(), String> {
    let p = file(server_game, kind, &c.id);
    let was = read(&p)?.unwrap_or_default();
    let mut text: String = was.split_inclusive('\n').filter(|l| !kind.line(l).is_some_and(|n| c.off.contains(&n))).collect();
    if !c.on.is_empty() {
        let lines = kind.write(&c.id, &read(&file(local_game, kind, &c.id))?.unwrap_or_default(), &c.on);
        text = if text.trim().is_empty() {
            lines
        } else {
            // (without the heading and how it's picked: those are the server's)
            let more: String = lines.lines().filter(|l| !l.starts_with(';') && !l.contains('=')).map(|l| format!("{l}\n")).collect();
            format!("{}\n{more}", text.trim_end())
        };
    }
    if text == was {
        return Ok(());
    }
    kind.save(&p, &text, &crate::i18n::Msg::new("tools.modelists.history.changedList", "Changed a mode's list with a send").en())
}

/// The lists' part of a send, into its result `v`: `modes` and `modesOff` (the modes changed), `noFit`
/// and `unread` (what wasn't), `listError`. `planned`: what `plan` said before the send.
pub fn finish(v: &mut Value, local_game: &Path, server_game: &Path, kind: Kind, on: &[String], off: &[String], planned: &str) {
    let (word, list) = plan(local_game, server_game, kind, on, off);
    let mut errors: Vec<String> = vec![];
    let mut done: Vec<Change> = vec![];
    match list {
        Err(e) => errors.push(e),
        Ok(_) if word != planned => errors.push(crate::i18n::Msg::new("tools.modelists.listsChanged", "The modes' lists changed while it was being sent, so they were left as they are.").en()),
        Ok(list) => {
            for c in list {
                // (one that can't be read is left alone)
                if c.unread {
                    done.push(c);
                    continue;
                }
                match apply(local_game, server_game, kind, &c) {
                    Ok(()) => done.push(c),
                    Err(e) => errors.push(e),
                }
            }
        }
    }
    let of = |f: &dyn Fn(&Change) -> bool| -> Vec<&str> { done.iter().filter(|c| f(*c)).map(|c| c.name.as_str()).collect() };
    let lists = json!({
        "modes": of(&|c| !c.on.is_empty()),
        "modesOff": of(&|c| !c.off.is_empty()),
        "unread": of(&|c| c.unread),
        "noFit": done.iter().filter(|c| !c.no_fit.is_empty()).map(|c| json!({"mode": c.name, "names": c.no_fit})).collect::<Vec<_>>(),
    });
    if let (Value::Object(o), Value::Object(l)) = (v, lists) {
        o.extend(l);
        if !errors.is_empty() {
            o.insert("listError".into(), json!(errors.join(" ")));
        }
    }
}

/// What a send refused because of `plan` says.
pub const MOVED_ON: &str = "That server's modes changed since you were asked, so nothing was sent to it. Look again.";
/// MOVED_ON as the panel gets it (the same English, with its key)
pub fn moved_on() -> String {
    crate::i18n::Msg::new("tools.modelists.movedOn", "That server's modes changed since you were asked, so nothing was sent to it. Look again.").en()
}

// ---- the question, before a send ---------------------------------------------------------------

#[derive(Deserialize)]
pub struct Ask {
    /// LookReq as JSON
    pub q: String,
}

#[derive(Deserialize)]
pub struct LookReq {
    pub servers: Vec<String>,
    #[serde(default)]
    pub add: Vec<String>,
    #[serde(default)]
    pub remove: Vec<String>,
    #[serde(default)]
    pub modes: bool,
}

/// One server's part of the answer.
pub fn look(id: &str, name: &str, local_game: &Path, server_game: &Path, kind: Kind, on: &[String], off: &[String]) -> Value {
    match plan(local_game, server_game, kind, on, off) {
        (word, Ok(list)) => json!({"id": id, "name": name, "plan": word, "modes": list}),
        (word, Err(e)) => json!({"id": id, "name": name, "plan": word, "modes": [], "error": e}),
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
    fn put(d: &Path, file: &str, text: &str) {
        std::fs::write(d.join(weapons::MODES_DIR).join(file), text).unwrap();
    }
    fn get(d: &Path, file: &str) -> String {
        std::fs::read_to_string(d.join(weapons::MODES_DIR).join(file)).unwrap()
    }
    fn names(l: &[&str]) -> Vec<String> {
        l.iter().map(|n| n.to_string()).collect()
    }
    /// What a send does: looked at first, then done.
    fn run(local: &Path, server: &Path, kind: Kind, on: &[String], off: &[String]) -> Value {
        let (word, _) = plan(local, server, kind, on, off);
        let mut v = json!({});
        finish(&mut v, local, server, kind, on, off, &word);
        v
    }

    #[test]
    fn a_servers_own_class_list_keeps_its_entries() {
        let (local, server) = (tmp("c-local"), tmp("c-server"));
        put(&local, "classic.classes.ini", "pick = random\nwhen = round\nscout any\ntank ct\nother any\n");
        put(&local, "zp.classes.ini", "pick = team\nscout t\n");
        put(&local, "nothere.classes.ini", "scout any\n");
        put(&server, "modes.ini", "classic \"Classic\"\nzp \"Zombie Plague\"\n");
        let theirs = "; ours\npick = menu\nmedic any ; the healer\ntank t\n";
        put(&server, "classic.classes.ini", theirs);
        let on = names(&["scout", "tank"]);
        let c = changes(&local, &server, Kind::Classes, &on, &[]).unwrap();
        assert_eq!(c.iter().map(|c| (c.name.as_str(), c.on.clone())).collect::<Vec<_>>(), [("Classic", names(&["scout"])), ("Zombie Plague", names(&["scout"]))]);
        assert_eq!(run(&local, &server, Kind::Classes, &on, &[])["modes"], json!(["Classic", "Zombie Plague"]));
        // theirs whole, ours under it; how players pick stays theirs
        assert_eq!(get(&server, "classic.classes.ini"), format!("{theirs}scout any\n"));
        // a new list has the pick it has here
        let mc = classes::parse_mode(&get(&server, "zp.classes.ini"));
        assert_eq!((mc.pick.as_str(), mc.classes.len()), ("team", 1));
        assert!(!file(&server, Kind::Classes, "nothere").exists(), "a mode the server doesn't have");
        assert!(changes(&local, &server, Kind::Classes, &on, &[]).unwrap().is_empty());
        // and out again: only its line
        assert_eq!(run(&local, &server, Kind::Classes, &[], &names(&["scout"]))["modesOff"], json!(["Classic", "Zombie Plague"]));
        assert_eq!(get(&server, "classic.classes.ini"), theirs);
        for d in [local, server] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_weapon_taken_off_comes_out_of_the_lists() {
        let server = tmp("w-server");
        put(&server, "classic.weapons.ini", "; mine\nlsw:plasma 900 ct buy\nplasma2 - - buy\n; plasma is strong\nPLASMA - - off");
        assert_eq!(run(&server, &server, Kind::Weapons, &[], &names(&["plasma"]))["modesOff"], json!(["classic"]));
        assert_eq!(get(&server, "classic.weapons.ini"), "; mine\nplasma2 - - buy\n; plasma is strong\n");
        let _ = std::fs::remove_dir_all(server);
    }

    #[test]
    fn a_list_that_cant_be_read_is_said_and_left_alone() {
        let (local, server) = (tmp("u-local"), tmp("u-server"));
        put(&local, "classic.weapons.ini", "plasma - - buy\n");
        put(&local, "gg.weapons.ini", "plasma - - buy\n");
        // (a folder where the list would be: it's there and can't be read)
        std::fs::create_dir(file(&server, Kind::Weapons, "classic")).unwrap();
        let on = names(&["plasma"]);
        let c = changes(&local, &server, Kind::Weapons, &on, &[]).unwrap();
        assert_eq!(c.iter().map(|c| (c.id.as_str(), c.unread, c.on.len())).collect::<Vec<_>>(), [("classic", true, 0), ("gg", false, 1)]);
        let v = run(&local, &server, Kind::Weapons, &on, &[]);
        assert_eq!((v["unread"].clone(), v["modes"].clone(), v.get("listError")), (json!(["classic"]), json!(["gg"]), None));
        assert!(file(&server, Kind::Weapons, "classic").is_dir());
        // none of them can: an error, not an empty list, and the send leaves them
        let m = server.join(weapons::MODES_DIR).join("modes.ini");
        std::fs::create_dir(&m).unwrap();
        let (word, r) = plan(&local, &server, Kind::Weapons, &on, &[]);
        assert!(r.is_err() && word == UNREAD);
        let l = look("a", "A", &local, &server, Kind::Weapons, &on, &[]);
        assert!(l["error"].is_string() && l["plan"] == UNREAD, "{l}");
        assert!(run(&local, &server, Kind::Weapons, &on, &[])["listError"].is_string());
        for d in [local, server] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_full_list_says_what_doesnt_fit() {
        let (local, server) = (tmp("f-local"), tmp("f-server"));
        put(&local, "classic.classes.ini", "scout any\ntank any\n");
        let full: String = (0..classes::MAX_CLASSES - 1).map(|i| format!("c{i} any\n")).collect();
        put(&server, "classic.classes.ini", &full);
        let on = names(&["scout", "tank"]);
        let c = changes(&local, &server, Kind::Classes, &on, &[]).unwrap();
        assert_eq!((c[0].on.clone(), c[0].no_fit.clone()), (names(&["scout"]), names(&["tank"])));
        // one out makes room
        let c = changes(&local, &server, Kind::Classes, &on, &names(&["c0"])).unwrap();
        assert_eq!((c[0].on.len(), c[0].no_fit.len()), (2, 0));
        let v = run(&local, &server, Kind::Classes, &on, &[]);
        assert_eq!(v["noFit"], json!([{"mode": "classic", "names": ["tank"]}]));
        // now nothing fits: still said
        let v = run(&local, &server, Kind::Classes, &on, &[]);
        assert_eq!((v["modes"].clone(), v["noFit"][0]["names"].clone()), (json!([]), json!(["tank"])));
        assert_eq!(classes::parse_mode(&get(&server, "classic.classes.ini")).classes.len(), classes::MAX_CLASSES);
        for d in [local, server] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_list_that_changed_since_the_question_is_left_alone() {
        let (local, server) = (tmp("m-local"), tmp("m-server"));
        put(&local, "classic.weapons.ini", "plasma - - buy\n");
        put(&local, "gg.weapons.ini", "plasma - - buy\n");
        let on = names(&["plasma"]);
        let (word, _) = plan(&local, &server, Kind::Weapons, &on, &[]);
        // the server's own line for it, since
        put(&server, "classic.weapons.ini", "plasma 1 t off\n");
        let mut v = json!({});
        finish(&mut v, &local, &server, Kind::Weapons, &on, &[], &word);
        assert!(v["listError"].is_string() && v["modes"] == json!([]), "{v}");
        assert_eq!(get(&server, "classic.weapons.ini"), "plasma 1 t off\n");
        assert!(!file(&server, Kind::Weapons, "gg").exists());
        // another line, that has nothing to do with it: kept, and it goes ahead
        let (word, _) = plan(&local, &server, Kind::Weapons, &on, &[]);
        put(&server, "gg.weapons.ini", "other - - buy\n");
        let mut v = json!({});
        finish(&mut v, &local, &server, Kind::Weapons, &on, &[], &word);
        assert_eq!(v["modes"], json!(["gg"]));
        assert_eq!(get(&server, "gg.weapons.ini"), "other - - buy\nplasma - - buy\n");
        for d in [local, server] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
