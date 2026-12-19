//! The career's calendars: every season (and a takeover's or a custom league's fresh start) clears
//! the nights and makes new ones with the same ids ("scrim1", "w3", "final", "cup_1"...). A night
//! id names a night within one calendar only. What outlives a calendar is keyed by the night's
//! `uid` instead: the id with the calendar's number ("w3" in the first, "w3_c2" in the second),
//! unique in the whole career. That's the scrapbook's file names, the co-op friend's cached cards,
//! the reminders' notification ids and the scrapbook kept from past seasons
//! (`extra["scrapbookPast"]`).
//!
//! `extra["calendar"]` is the current calendar's number. A save from before it is migrated when
//! loaded (save::load_from): the number from the seasons played, and the scrapbook pictures an
//! earlier season left on disk put back into the scrapbook from the stats it kept.

use super::save::{Career, Night};
use serde_json::{json, Value};
use std::path::Path;

const KEY: &str = "calendar";
/// The scrapbook nights of past calendars, newest last
pub const PAST: &str = "scrapbookPast";

/// The current calendar's number (1 for a career's first)
pub fn calendar(c: &Career) -> u32 {
    c.extra.get(KEY).and_then(Value::as_u64).map(|n| n as u32).unwrap_or_else(|| super::ladder::history(c).len() as u32 + 1).max(1)
}

/// Whether the career's first week is behind it: a match night played in this calendar, or any
/// season or calendar before this one. The first-week guide runs once a career, not once a
/// season (a new season's fresh calendar has nothing played yet); older saves count from their
/// history and calendar number, so a career that already finished a season never sees it again.
pub fn first_week_done(c: &Career) -> bool {
    calendar(c) > 1 || !super::ladder::history(c).is_empty() || c.nights.iter().any(|n| n.kind == "match" && n.state == "done")
}

/// The calendar's number written down (before anything changes what an older save's is counted from)
pub fn pin(c: &mut Career) {
    if c.extra.get(KEY).is_none() {
        let n = calendar(c);
        c.extra.insert(KEY.into(), json!(n));
    }
}

fn key_in(cal: u32, id: &str) -> String {
    if cal <= 1 {
        id.to_string()
    } else {
        format!("{id}_c{cal}")
    }
}

/// A night's id unique in the whole career (the night is one of the current calendar's)
pub fn uid(c: &Career, n: &Night) -> String {
    key_in(calendar(c), &n.id)
}

/// The current calendar's night with that uid
pub fn by_uid<'a>(c: &'a Career, key: &str) -> Option<&'a Night> {
    let cal = calendar(c);
    c.nights.iter().find(|n| key_in(cal, &n.id) == key)
}

pub fn by_uid_mut<'a>(c: &'a mut Career, key: &str) -> Option<&'a mut Night> {
    let cal = calendar(c);
    c.nights.iter_mut().find(|n| key_in(cal, &n.id) == key)
}

/// The scrapbook nights kept from past calendars (newest last)
pub fn past(c: &Career) -> Vec<Value> {
    c.extra.get(PAST).and_then(Value::as_array).cloned().unwrap_or_default()
}

/// A night's scrapbook as kept past its calendar: the pictures, what the night was, the
/// contracts' lines, the co-op card and each co-op friend's own line
fn entry(c: &Career, n: &Night) -> Option<Value> {
    let pics = n.extra.get("scrapbook")?.as_array()?.clone();
    let o = n.result.as_ref()?;
    let mut e = json!({
        "night": uid(c, n), "id": n.id, "kind": n.kind, "vs": n.vs, "vsName": c.clan_name(&n.vs),
        "score": o.score, "map": o.map, "pictures": pics, "lines": n.extra.get("feelRewards").cloned().unwrap_or(json!([])),
        "season": c.season, "year": c.year,
    });
    if let Some(card) = n.extra.get("coopCard") {
        e["coopCard"] = card.clone();
        e["mine"] = super::coop::lines_of_people(c, o);
    }
    Some(e)
}

/// The calendar's scrapbook nights into the past ones (once each: a night kept already isn't
/// kept again). Before the season or year moves on, so each is kept under its own.
pub fn archive(c: &mut Career) {
    let mut kept = past(c);
    let mut added = false;
    for n in &c.nights {
        let Some(e) = entry(c, n) else { continue };
        if kept.iter().any(|k| k["night"] == e["night"]) {
            continue;
        }
        kept.push(e);
        added = true;
    }
    if added {
        c.extra.insert(PAST.into(), Value::Array(kept));
    }
}

/// A fresh calendar: the scrapbook kept, the calendar counted on (when anything of the old one
/// was played), the nights cleared for the new ones
pub fn fresh(c: &mut Career) {
    pin(c);
    archive(c);
    archive_memories(c);
    // (your nights' recordings stay the career's: K-16)
    super::recordings::keep_past(c);
    if c.nights.iter().any(|n| n.result.is_some() || n.starts > 0 || n.state == "done") {
        let n = calendar(c) + 1;
        c.extra.insert(KEY.into(), json!(n));
    }
    c.nights.clear();
}

/// People's memories of this calendar's nights keep the night as "<id>_c<n>", so the new
/// calendar's night with the same id ("scrim1") isn't taken for theirs (the result page's "What it
/// changed" lists the memories of its night, C-028)
fn archive_memories(c: &mut Career) {
    let cal = calendar(c);
    let ids: Vec<String> = c.nights.iter().map(|n| n.id.clone()).collect();
    for p in c.players.iter_mut() {
        for m in p.memories.iter_mut().filter(|m| ids.contains(&m.night)) {
            m.night = format!("{}_c{cal}", m.night);
        }
    }
}

/// A past scrapbook night's pictures removed (the files go with the list); whether it was one
pub fn delete_past(c: &mut Career, key: &str, dir: &Path) -> bool {
    let mut kept = past(c);
    let Some(i) = kept.iter().position(|e| e["night"].as_str() == Some(key)) else { return false };
    let e = kept.remove(i);
    for p in e["pictures"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|p| super::feel::art::scrap_name_ok(p)) {
        let _ = std::fs::remove_file(dir.join(p));
    }
    c.extra.insert(PAST.into(), Value::Array(kept));
    true
}

// ---- an older save ---------------------------------------------------------------------------

/// A save from before calendars: the number counted from its seasons, and the scrapbook pictures
/// an earlier season left in the folder (each season wrote `<night id>.png` and
/// `<night id>_shot<k>.png`, and the list went at "Next season") put back as past nights, from
/// the stats that season kept. A picture the stats can't place stays on disk unlisted.
pub fn migrate(c: &mut Career, folder: &Path) {
    if c.extra.get(KEY).is_some() {
        return;
    }
    pin(c);
    let dir = super::feel::art::scrapbook_dir(folder);
    let Ok(rd) = std::fs::read_dir(&dir) else { return };
    let mut listed: Vec<String> = c.nights.iter().filter_map(|n| n.extra.get("scrapbook")?.as_array().cloned()).flatten().filter_map(|v| v.as_str().map(String::from)).collect();
    listed.extend(past(c).iter().filter_map(|e| e["pictures"].as_array().cloned()).flatten().filter_map(|v| v.as_str().map(String::from)));
    let mut left: Vec<String> = rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| super::feel::art::scrap_name_ok(n) && !listed.contains(n)).collect();
    if left.is_empty() {
        return;
    }
    left.sort();
    // (the night each picture is of: the card is <id>.png, a shot <id>_shot<k>.png)
    let night_of = |name: &str| -> String {
        let stem = &name[..name.len() - 4];
        match stem.rsplit_once("_shot") {
            Some((id, k)) if !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) => id.to_string(),
            _ => stem.to_string(),
        }
    };
    let seasons: Vec<Value> = c.extra.get("statsSeasons").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut ids: Vec<String> = left.iter().map(|n| night_of(n)).collect();
    ids.dedup();
    let mut kept = past(c);
    for id in ids {
        // (the newest past season that played a night with that id: an older one's picture was
        // written over by it)
        let Some((i, m)) = seasons.iter().enumerate().rev().find_map(|(i, s)| s["matches"].as_array()?.iter().find(|m| m["night"].as_str() == Some(id.as_str())).map(|m| (i, m.clone()))) else { continue };
        let s = &seasons[i];
        // (the card first, then the shots)
        let mut pics: Vec<String> = left.iter().filter(|n| night_of(n) == id).cloned().collect();
        pics.sort_by_key(|n| (n != &format!("{id}.png"), n.clone()));
        let key = key_in(i as u32 + 1, &id);
        if kept.iter().any(|e| e["night"].as_str() == Some(key.as_str())) {
            continue;
        }
        kept.push(json!({
            "night": key, "id": id, "kind": m["kind"], "vs": "", "vsName": m["vs"], "score": m["score"], "map": m["map"],
            "pictures": pics, "lines": [], "season": s["season"], "year": s["year"],
        }));
    }
    c.extra.insert(PAST.into(), Value::Array(kept));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::save::Outcome;

    fn played(c: &mut Career, id: &str, pics: &[&str]) {
        let n = c.night_mut(id).unwrap();
        n.state = "done".into();
        n.result = Some(Outcome { score: [16, 9], map: "de_dust2".into(), ..Default::default() });
        n.extra.insert("scrapbook".into(), json!(pics));
    }

    #[test]
    fn a_nights_uid_is_unique_across_seasons() {
        let mut c = crate::career::new_career("cal-1", "cstrike", 1);
        let w1 = c.night("w1").unwrap().clone();
        assert_eq!(uid(&c, &w1), "w1", "the first calendar keeps the plain ids");
        played(&mut c, "w1", &["w1.png", "w1_shot1.png"]);
        let (season, year) = (c.season.clone(), c.year);
        fresh(&mut c);
        assert_eq!(calendar(&c), 2);
        assert!(c.nights.is_empty());
        let p = past(&c);
        assert_eq!(p.len(), 1);
        assert_eq!((p[0]["night"].as_str(), p[0]["id"].as_str()), (Some("w1"), Some("w1")));
        assert_eq!((p[0]["season"].as_str(), p[0]["year"].as_u64()), (Some(season.as_str()), Some(year as u64)));
        // the next season's w1 is another night
        c.nights.push(Night { id: "w1".into(), ..Default::default() });
        let n = c.night("w1").unwrap().clone();
        assert_eq!(uid(&c, &n), "w1_c2");
        assert!(by_uid(&c, "w1_c2").is_some() && by_uid(&c, "w1").is_none());
        // an unplayed calendar doesn't count on; one kept twice isn't kept twice
        archive(&mut c);
        fresh(&mut c);
        assert_eq!(calendar(&c), 2);
        assert_eq!(past(&c).len(), 1);
        // the scrapbook lists it as a past season's, and it can be deleted
        let book = crate::career::feel::scrapbook(&c);
        assert_eq!(book.len(), 1);
        assert_eq!((book[0]["night"].as_str(), book[0]["past"].as_bool()), (Some("w1"), Some(true)));
        crate::career::feel::scrapbook_delete(&mut c, "w1").unwrap();
        assert!(past(&c).is_empty());
        assert!(crate::career::feel::scrapbook_delete(&mut c, "w1").is_err());
    }

    /// C-028: a memory of last season's "scrim1" isn't one of the new season's "scrim1"
    #[test]
    fn memories_keep_their_own_seasons_night() {
        let mut c = crate::career::new_career("cal-mem", "cstrike", 1);
        played(&mut c, "w1", &[]);
        let who = c.players.iter().find(|p| p.clan == c.clan.id).unwrap().id.clone();
        crate::career::story::remember(&mut c, &who, "memories.nightMatchWon", json!({"us": 13, "them": 4}), 1, "w1");
        fresh(&mut c);
        let m = &c.player(&who).unwrap().memories;
        assert!(m.iter().any(|m| m.night == "w1_c1"), "{m:?}");
        assert!(!m.iter().any(|m| m.night == "w1"), "{m:?}");
    }

    #[test]
    fn an_older_save_gets_its_number_and_its_lost_pictures_back() {
        let d = std::env::temp_dir().join(format!("ls-cal-migrate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let sb = crate::career::feel::art::scrapbook_dir(&d);
        std::fs::create_dir_all(&sb).unwrap();
        let mut c = crate::career::new_career("cal-2", "cstrike", 1);
        // one season played before (its history and stats), w2 of this one played since
        c.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}]));
        c.extra.insert("statsSeasons".into(), json!([{"season": "spring", "year": 2004, "matches": [
            {"night": "w1", "kind": "match", "vs": "Night Shift", "map": "de_inferno", "score": [16, 12]},
            {"night": "w2", "kind": "match", "vs": "Sauna Rush", "map": "de_nuke", "score": [9, 16]}]}]));
        played(&mut c, "w2", &["w2.png"]);
        for f in ["w1.png", "w1_shot1.png", "w2.png", "w9.png", "note.txt"] {
            let _ = std::fs::write(sb.join(f), b"png");
        }
        migrate(&mut c, &d);
        assert_eq!(calendar(&c), 2);
        let p = past(&c);
        // w1 from last season comes back; w2's was written over this season (it's this season's); w9 no stats place
        assert_eq!(p.len(), 1, "{p:?}");
        assert_eq!(p[0]["night"], "w1");
        assert_eq!(p[0]["pictures"], json!(["w1.png", "w1_shot1.png"]));
        assert_eq!((p[0]["vsName"].as_str(), p[0]["map"].as_str(), p[0]["year"].as_u64()), (Some("Night Shift"), Some("de_inferno"), Some(2004)));
        // once only
        let before = c.clone();
        migrate(&mut c, &d);
        assert_eq!(c, before);
        let _ = std::fs::remove_dir_all(&d);
    }
}
