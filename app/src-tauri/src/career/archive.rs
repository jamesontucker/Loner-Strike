//! Past seasons beside the career (soak audit S-02/S-03): career.json kept to what the season
//! being played needs, everything before it in its own files in the career's folder, read when a
//! page asks for it.
//!
//! - `archive/<year>-<season>.json`: a season's Locker room as it ended, its messages and the
//!   questions answered in it (one still waiting stays in career.json until it's answered). The
//!   season turn moves them there (ladder.rs next_season → `move_season`); career.json keeps an
//!   index of them (`extra.archive`) and the next message number (`extra.msgNext`), so numbers
//!   never repeat across seasons.
//! - `stats.json`: each past season's matches for the stats export (statsexport.rs keep_season),
//!   once `extra.statsSeasons` in career.json, rewritten on every click.
//!
//! The files are written by save_to before career.json, each with its own checksum: a save that
//! fails leaves career.json as it was (still holding what was moving), and a season moved again
//! (a fall back to an older copy, then the turn again) writes the same file over. Only what
//! career.json's index names, and only the seasons in its history, are read back.
//!
//! A save from before keeps its messages until its next season turn, which moves all of them
//! (that season's and the ones before, marked `earlier`): their seasons can't be told apart.
//! `stats.json` takes its statsSeasons on its first save.
//!
//! A career file (save.rs export) carries the archive and the stats, and import writes them back.

use super::save::{Career, Event, Message};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The folder the past seasons' files are in, inside the career's
pub const DIR: &str = "archive";
/// Past seasons' matches, for the stats export
pub const STATS: &str = "stats.json";
/// career.extra: the past seasons moved out, newest last ({key, season, year, earlier, messages, events})
pub const INDEX: &str = "archive";
/// career.extra: the next message number (save.rs next_n), past the ones moved out
pub const NEXT_N: &str = "msgNext";
/// career.extra where an older save (and the season turn, in memory) keeps the stats seasons
pub const STATS_KEY: &str = "statsSeasons";
/// career.extra: #clan's last lines before this season, each with its season and year, so a new
/// season's small views (the clan site's shoutbox, the Week's chat, match night, co-op friends'
/// #clan) don't start empty (the view's `recent`)
pub const TAIL: &str = "recentClan";
/// As many as the most any of those views shows (co-op friends' 60)
pub const TAIL_MAX: usize = 60;

/// A season's Locker room as it ended
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Past {
    pub season: String,
    pub year: u32,
    /// a save from before archives: this file also holds every season before this one
    pub earlier: bool,
    pub messages: Vec<Message>,
    pub events: Vec<Event>,
}

/// What a save writes beside career.json (never in it): seasons moving out at the turn or coming
/// in with an imported file, and stats seasons to add to stats.json
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Moving {
    pub seasons: Vec<Past>,
    pub stats: Vec<Value>,
}

impl Moving {
    pub fn is_empty(&self) -> bool {
        self.seasons.is_empty() && self.stats.is_empty()
    }
}

/// A season's key and file name: "2004-spring"
pub fn key(season: &str, year: u32) -> String {
    format!("{year}-{season}")
}

/// A key the app makes (the history route's and an imported file's): a known season and a year
pub fn valid_key(k: &str) -> bool {
    match k.split_once('-') {
        Some((y, s)) => y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit()) && super::ladder::SEASONS.contains(&s),
        None => false,
    }
}

fn file(folder: &Path, k: &str) -> PathBuf {
    folder.join(DIR).join(format!("{k}.json"))
}

/// The checksum over a file's value without its own "sum" (as save.rs's)
fn sum_of(v: &Value) -> String {
    use sha2::{Digest, Sha256};
    let mut v = v.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("sum");
    }
    let mut h = Sha256::new();
    h.update(serde_json::to_vec(&v).unwrap_or_default());
    h.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect()
}

fn write_summed(path: &Path, mut v: Value) -> Result<(), String> {
    let sum = sum_of(&v);
    v.as_object_mut().ok_or("not an object")?.insert("sum".into(), json!(sum));
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    crate::sys::write_atomic(path, serde_json::to_string(&v).map_err(|e| e.to_string())?.as_bytes()).map_err(|e| e.to_string())
}

fn read_summed(path: &Path) -> Option<Value> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    (v.get("sum").and_then(Value::as_str) == Some(sum_of(&v).as_str())).then_some(v)
}

/// The season turn (ladder.rs next_season, the season's history line written): its messages and
/// its answered questions move out of the career, to be written beside it by save_to
pub fn move_season(c: &mut Career) {
    // (a save from before: its messages are every season's so far)
    let earlier = !c.extra.contains_key(NEXT_N) && super::ladder::history(c).len() > 1;
    let next = c.next_n();
    c.extra.insert(NEXT_N.into(), json!(next));
    // (#clan's last lines kept for the new season's small views: the tail before and this season's)
    let mut tail = recent(c);
    for m in c.messages.iter().filter(|m| m.chan == "#clan") {
        if let Value::Object(mut o) = serde_json::to_value(m).unwrap_or_default() {
            o.insert("season".into(), json!(c.season));
            o.insert("year".into(), json!(c.year));
            tail.push(Value::Object(o));
        }
    }
    let cut = tail.len().saturating_sub(TAIL_MAX);
    c.extra.insert(TAIL.into(), Value::Array(tail.split_off(cut)));
    let messages = std::mem::take(&mut c.messages);
    let (events, open): (Vec<Event>, Vec<Event>) = std::mem::take(&mut c.events).into_iter().partition(|e| e.answer.is_some());
    c.events = open;
    if messages.is_empty() && events.is_empty() {
        return;
    }
    let k = key(&c.season, c.year);
    let line = json!({"key": k, "season": c.season, "year": c.year, "earlier": earlier, "messages": messages.len(), "events": events.len()});
    let index = c.extra.entry(INDEX).or_insert_with(|| json!([]));
    if !index.is_array() {
        *index = json!([]);
    }
    if let Some(a) = index.as_array_mut() {
        a.retain(|x| x["key"].as_str() != Some(k.as_str()));
        a.push(line);
    }
    c.moved.seasons.retain(|p| key(&p.season, p.year) != k);
    c.moved.seasons.push(Past { season: c.season.clone(), year: c.year, earlier, messages, events });
}

/// #clan's last lines before this season (oldest first), each a message with its season and year
pub fn recent(c: &Career) -> Vec<Value> {
    c.extra.get(TAIL).and_then(Value::as_array).cloned().unwrap_or_default()
}

/// The past seasons moved out (career.json's index, newest last)
pub fn index(c: &Career) -> Vec<Value> {
    c.extra.get(INDEX).and_then(Value::as_array).cloned().unwrap_or_default()
}

/// A past season's Locker room, when career.json's index names it and its file is whole (or it's
/// moving out with this save)
pub fn read(folder: &Path, c: &Career, k: &str) -> Option<Past> {
    if !valid_key(k) || !index(c).iter().any(|x| x["key"].as_str() == Some(k)) {
        return None;
    }
    if let Some(p) = c.moved.seasons.iter().find(|p| key(&p.season, p.year) == k) {
        return Some(p.clone());
    }
    let mut v = read_summed(&file(folder, k))?;
    v.as_object_mut()?.remove("sum");
    serde_json::from_value(v).ok()
}

/// Every past season the index names (oldest first), for a career file
pub fn all(folder: &Path, c: &Career) -> Vec<Past> {
    index(c).iter().filter_map(|x| x["key"].as_str()).filter_map(|k| read(folder, c, k)).collect()
}

fn stats_key(v: &Value) -> String {
    key(v["season"].as_str().unwrap_or(""), v["year"].as_u64().unwrap_or(0) as u32)
}

/// stats.json's copies (stats.json.1-3, newest first), as career.json keeps its own (save.rs): the
/// file holds every past season's matches, and career.json no longer does (STAB-C3)
const STATS_COPIES: usize = 3;

fn stats_copy(folder: &Path, n: usize) -> std::path::PathBuf {
    folder.join(format!("{STATS}.{n}"))
}

/// stats.json's seasons, or the newest good copy's when it's damaged or gone
fn read_stats(folder: &Path) -> Vec<Value> {
    std::iter::once(folder.join(STATS))
        .chain((1..=STATS_COPIES).map(|n| stats_copy(folder, n)))
        .find_map(|p| read_summed(&p).and_then(|v| v["seasons"].as_array().cloned()))
        .unwrap_or_default()
}

/// stats.json written, then copied as its newest copy (the older ones move down); a stats.json that's
/// there but doesn't read is kept aside as stats.json.bad, never just written over
fn write_stats(folder: &Path, all: Vec<Value>) -> Result<(), String> {
    let file = folder.join(STATS);
    if file.is_file() && read_summed(&file).is_none() {
        let _ = std::fs::rename(&file, folder.join(format!("{STATS}.bad")));
    }
    write_summed(&file, json!({"seasons": all}))?;
    for n in (1..STATS_COPIES).rev() {
        let _ = std::fs::rename(stats_copy(folder, n), stats_copy(folder, n + 1));
    }
    let _ = std::fs::copy(&file, stats_copy(folder, 1));
    Ok(())
}

/// Adds stats seasons to a list, one per season (a season kept again replaces its line)
fn merge_stats(into: &mut Vec<Value>, more: &[Value]) {
    for s in more {
        let k = stats_key(s);
        match into.iter_mut().find(|x| stats_key(x) == k) {
            Some(x) => *x = s.clone(),
            None => into.push(s.clone()),
        }
    }
}

/// Each past season's matches kept for the stats export (oldest first): stats.json, an older
/// save's own list and the season just turned, only the seasons in the career's history (a fall
/// back to an older copy doesn't count one it hasn't played)
pub fn stats(folder: &Path, c: &Career) -> Vec<Value> {
    let mut all = read_stats(folder);
    merge_stats(&mut all, c.extra.get(STATS_KEY).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]));
    merge_stats(&mut all, &c.moved.stats);
    let played: Vec<String> = super::ladder::history(c).iter().map(|h| key(h["season"].as_str().unwrap_or(""), h["year"].as_u64().unwrap_or(0) as u32)).collect();
    all.retain(|s| played.contains(&stats_key(s)));
    all
}

/// The career as the stats export reads it: every past season's matches in `extra.statsSeasons`
/// (in memory only)
pub fn with_stats(folder: &Path, c: &mut Career) {
    let s = stats(folder, c);
    c.extra.insert(STATS_KEY.into(), Value::Array(s));
}

/// save_to, before career.json: the seasons moving out written to their files, and the stats
/// seasons (an older save's, the turn's, an imported file's) added to stats.json
pub fn write_out(folder: &Path, c: &Career) -> Result<(), String> {
    for p in &c.moved.seasons {
        let k = key(&p.season, p.year);
        if !valid_key(&k) {
            continue;
        }
        write_summed(&file(folder, &k), serde_json::to_value(p).map_err(|e| e.to_string())?)?;
    }
    let old = c.extra.get(STATS_KEY).and_then(Value::as_array);
    if old.is_some() || !c.moved.stats.is_empty() {
        let mut all = read_stats(folder);
        merge_stats(&mut all, old.map(Vec::as_slice).unwrap_or(&[]));
        merge_stats(&mut all, &c.moved.stats);
        write_stats(folder, all)?;
    }
    Ok(())
}

/// A career file's archive and stats (save.rs import): what the file carries, its seasons by the
/// app's own keys only, the index kept to the seasons that came with it
pub fn take_in(c: &mut Career, file: &Value) -> Result<(), ()> {
    let seasons: Vec<Past> = match file.get("archive") {
        None | Some(Value::Null) => vec![],
        Some(v) => serde_json::from_value(v.clone()).map_err(|_| ())?,
    };
    let seasons: Vec<Past> = seasons.into_iter().filter(|p| valid_key(&key(&p.season, p.year))).collect();
    let keys: Vec<String> = seasons.iter().map(|p| key(&p.season, p.year)).collect();
    if let Some(a) = c.extra.get_mut(INDEX).and_then(Value::as_array_mut) {
        a.retain(|x| x["key"].as_str().is_some_and(|k| keys.iter().any(|y| y == k)));
    }
    c.moved.seasons = seasons;
    c.moved.stats = match file.get("stats") {
        None | Some(Value::Null) => vec![],
        Some(Value::Array(a)) => a.clone(),
        Some(_) => return Err(()),
    };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::save;
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-archive-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// A career a few seasons in, as an older app saved it: every message and answered question
    /// still in career.json (pretty-printed), the stats seasons in it too
    fn old_save(id: &str) -> Career {
        let mut c = super::super::new_career(id, "cstrike", 1);
        c.messages.clear();
        c.events.clear();
        c.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}, {"season": "summer", "year": 2004}]));
        c.season = "fall".into();
        for n in 1..=40u32 {
            c.messages.push(Message { n: 100 + n, chan: if n % 3 == 0 { "leek".into() } else { "#clan".into() }, who: "leek".into(), key: format!("irc.k{n}"), night: "s1".into(), ..Default::default() });
        }
        c.events.push(Event { id: "afterWin".into(), who: "leek".into(), chan: "#clan".into(), night: "s1".into(), answer: Some(1), ..Default::default() });
        c.events.push(Event { id: "poach".into(), who: "nap".into(), chan: "nap".into(), night: "s2".into(), answer: None, ..Default::default() });
        c.extra.insert(STATS_KEY.into(), json!([{"season": "spring", "year": 2004, "matches": [{"night": "m1"}]}, {"season": "summer", "year": 2004, "matches": [{"night": "m2"}]}]));
        c
    }

    fn write_old(dir: &Path, c: &Career) {
        // (as an older app wrote it: pretty, the stats inside)
        let mut v = serde_json::to_value(c).unwrap();
        let sum = {
            let mut h = sha2::Sha256::new();
            use sha2::Digest;
            h.update(serde_json::to_vec(&v).unwrap());
            h.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect::<String>()
        };
        v["sum"] = json!(sum);
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("career.json"), serde_json::to_string_pretty(&v).unwrap()).unwrap();
    }

    /// An older save loads as it was, and its first save writes career.json compact with the stats
    /// moved to stats.json; its messages stay until its next season turn, which moves them all
    /// (marked earlier), and nothing is lost
    #[test]
    fn an_older_save_migrates_on_its_first_save() {
        let d = scratch("migrate");
        let c = old_save("c-old");
        write_old(&d, &c);
        let (loaded, copy) = save::load_from(&d).unwrap();
        assert_eq!(copy, None);
        assert_eq!(loaded.messages, c.messages, "loads unchanged");
        assert_eq!(loaded.extra[STATS_KEY], c.extra[STATS_KEY]);
        save::save_to(&d, &loaded).unwrap();
        let text = std::fs::read_to_string(d.join("career.json")).unwrap();
        assert!(!text.contains("\n  "), "compact");
        assert!(!text.contains(STATS_KEY), "the stats moved out");
        let back = save::load_from(&d).unwrap().0;
        assert_eq!(back.messages.len(), 40, "messages stay until the turn");
        assert_eq!(stats(&d, &back).len(), 2, "the stats read from stats.json");
        // the turn: all forty move out, marked as holding the seasons before too
        let mut t = back.clone();
        t.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}, {"season": "summer", "year": 2004}, {"season": "fall", "year": 2004}]));
        move_season(&mut t);
        assert!(t.messages.is_empty());
        assert_eq!(t.events.len(), 1, "the waiting question stays");
        assert_eq!(t.events[0].id, "poach");
        assert_eq!(t.next_n(), 141, "numbers go on past the moved ones");
        save::save_to(&d, &t).unwrap();
        let after = save::load_from(&d).unwrap().0;
        let p = read(&d, &after, "2004-fall").expect("the archive reads back");
        assert!(p.earlier);
        assert_eq!(p.messages, c.messages);
        assert_eq!(p.events.len(), 1);
        assert_eq!(index(&after)[0]["messages"], 40);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A season turned by this app moves its Locker room out unmarked; the next one too; a damaged
    /// or unlisted file is never read; numbers keep going
    #[test]
    fn seasons_move_out_and_read_back() {
        let d = scratch("roundtrip");
        let mut c = super::super::new_career("c-arch", "cstrike", 1);
        let first: Vec<Message> = c.messages.clone();
        assert!(!first.is_empty());
        c.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}]));
        move_season(&mut c);
        let n1 = c.next_n();
        assert!(n1 > first.iter().map(|m| m.n).max().unwrap());
        save::save_to(&d, &c).unwrap();
        let mut c = save::load_from(&d).unwrap().0;
        assert!(c.moved.is_empty(), "nothing moving once saved");
        let p = read(&d, &c, "2004-spring").unwrap();
        assert!(!p.earlier);
        assert_eq!(p.messages, first);
        // the next season's lines number on
        super::super::story::say(&mut c, "#clan", "*", "irc.start.0", json!({}), "");
        assert_eq!(c.messages[0].n, n1);
        c.season = "summer".into();
        c.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}, {"season": "summer", "year": 2004}]));
        move_season(&mut c);
        save::save_to(&d, &c).unwrap();
        let c = save::load_from(&d).unwrap().0;
        assert_eq!(index(&c).len(), 2);
        assert_eq!(all(&d, &c).len(), 2);
        // never a key outside the index, never a path
        assert!(read(&d, &c, "2005-spring").is_none());
        assert!(read(&d, &c, "../career").is_none());
        assert!(!valid_key("2004-spring/../x") && !valid_key("204-spring") && valid_key("2004-winter"));
        // a damaged file isn't read
        std::fs::write(file(&d, "2004-summer"), "{\"season\": \"summer\"").unwrap();
        assert!(read(&d, &c, "2004-summer").is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The season turn itself (ladder.rs next_season) moves the season's Locker room and stats out,
    /// and save_to writes them; career.json is smaller and the copies follow its layout
    #[test]
    fn the_season_turn_moves_the_season_out() {
        let d = scratch("turn");
        let mut c = super::super::new_career("c-turn", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        for _ in 0..12 {
            let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
            let o = save::Outcome { score: [16, 5], how: "play".into(), ..Default::default() };
            c.night_mut(&n.id).unwrap().state = "done".into();
            super::super::season::after_my_night(&mut c, &n, &o);
        }
        assert!(!c.league.as_ref().unwrap().ended.is_empty());
        for i in 0..30 {
            super::super::story::say(&mut c, "#clan", "leek", "irc.matchWon", json!({"us": 13, "them": i}), "s1");
        }
        c.events.push(Event { id: "afterWin".into(), who: "leek".into(), chan: "#clan".into(), answer: Some(0), ..Default::default() });
        save::save_to(&d, &c).unwrap();
        let said = c.messages.clone();
        super::super::ladder::next_season(&mut c, &|m| m.to_string()).unwrap();
        assert!(c.messages.iter().all(|m| m.n >= said.iter().map(|m| m.n).max().unwrap()), "only the new season's lines stay");
        assert!(!c.events.iter().any(|e| e.answer.is_some()));
        assert_eq!(c.moved.stats.len(), 1, "the season's matches kept for the stats");
        assert!(c.extra.get(STATS_KEY).is_none());
        save::save_to(&d, &c).unwrap();
        let back = save::load_from(&d).unwrap().0;
        let p = read(&d, &back, "2004-spring").unwrap();
        assert_eq!(&p.messages[..said.len()], &said[..], "the season's lines, in order");
        // the new season's small views keep #clan's last lines, with their season
        let tail = recent(&back);
        assert_eq!(tail.len(), p.messages.iter().filter(|m| m.chan == "#clan").count().min(TAIL_MAX));
        assert_eq!(tail.last().unwrap()["n"], json!(p.messages.iter().filter(|m| m.chan == "#clan").last().unwrap().n));
        assert_eq!((tail[0]["season"].as_str(), tail[0]["year"].as_u64()), (Some("spring"), Some(2004)));
        assert_eq!(p.events.len(), 1);
        assert_eq!(stats(&d, &back).len(), 1);
        assert!(!back.messages.iter().any(|m| m.key == "irc.matchWon"), "not among this season's lines any more (only #clan's tail keeps a few)");
        // the copy is the career.json before it: compact, no stats in it
        let copy = std::fs::read_to_string(d.join("career.json.1")).unwrap();
        assert!(!copy.contains("\n  ") && !copy.contains(STATS_KEY));
        // falling back to that copy (the season not turned there): the stats season it hasn't
        // played isn't counted, and the archive it doesn't list isn't read
        let older = save::from_text(&copy).unwrap();
        assert!(stats(&d, &older).is_empty());
        assert!(read(&d, &older, "2004-spring").is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A career file carries the archive and the stats; importing it writes them in the new folder
    /// and the history reads the same there
    #[test]
    fn export_and_import_carry_the_past() {
        let d = scratch("export-a");
        let e = scratch("export-b");
        let mut c = old_save("c-exp");
        c.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}, {"season": "summer", "year": 2004}, {"season": "fall", "year": 2004}]));
        move_season(&mut c);
        c.moved.stats = vec![json!({"season": "fall", "year": 2004, "matches": [{"night": "m3"}]})];
        save::save_to(&d, &c).unwrap();
        let c = save::load_from(&d).unwrap().0;
        let file = save::export(&d, &c);
        assert_eq!(file["archive"].as_array().unwrap().len(), 1);
        assert_eq!(file["stats"].as_array().unwrap().len(), 3);
        assert!(file["career"].get(STATS_KEY).is_none());
        let (got, _) = save::import(&file.to_string(), "c-exp2").unwrap();
        save::save_to(&e, &got).unwrap();
        let there = save::load_from(&e).unwrap().0;
        assert_eq!(read(&e, &there, "2004-fall"), read(&d, &c, "2004-fall"));
        assert_eq!(stats(&e, &there), stats(&d, &c));
        assert_eq!(there.next_n(), c.next_n());
        // an archive season the app wouldn't make, or one that's not a list, is refused or dropped
        let mut bad = file.clone();
        bad["archive"][0]["season"] = json!("../../x");
        let (got, _) = save::import(&bad.to_string(), "c-exp3").unwrap();
        assert!(got.moved.seasons.is_empty() && index(&got).is_empty());
        let mut bad = file.clone();
        bad["archive"] = json!("x");
        assert!(save::import(&bad.to_string(), "c-exp4").is_err());
        let mut bad = file.clone();
        bad["archive"][0]["messages"][0]["key"] = json!("a\u{1b}b");
        assert!(save::import(&bad.to_string(), "c-exp5").is_err());
        // a file from before (no archive, the stats in the career) still imports, and its first
        // save moves the stats out
        let mut old = file.clone();
        old.as_object_mut().unwrap().remove("archive");
        old.as_object_mut().unwrap().remove("stats");
        old["career"][STATS_KEY] = json!([{"season": "spring", "year": 2004}]);
        let (got, _) = save::import(&old.to_string(), "c-exp6").unwrap();
        let f = scratch("export-c");
        save::save_to(&f, &got).unwrap();
        assert_eq!(stats(&f, &save::load_from(&f).unwrap().0).len(), 1);
        for x in [d, e, f] {
            let _ = std::fs::remove_dir_all(&x);
        }
    }
}
