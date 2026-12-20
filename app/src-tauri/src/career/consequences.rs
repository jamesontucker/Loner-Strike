//! Consequences (CAREER-PLAN.md 9.4): Relaxed / Standard / Hardcore, picked when a career starts.
//!
//! - **Relaxed**: a lost (or tied) night can be replayed: the career goes back to just before it
//!   (a copy kept in before.json each time a night ends), and a stopped night can start over.
//! - **Standard**: results stick. A stopped night goes on from where it stopped (the crash rule),
//!   never from the start.
//! - **Hardcore**: as Standard, and
//!   - no copy to take anywhere: the career moves to another computer only with a one-way transfer
//!     file (making it locks the career here; each file has a one-time id, and an id this computer
//!     has seen is refused);
//!   - leaving a played night a second time is a forfeit; a genuine crash never counts as leaving
//!     (crash.rs tells crash / quit / unknown apart; unknown is let go once a night);
//!   - the clan can die, only when earned, with warnings first: in the bottom of Open two seasons
//!     running, the bills unpaid too many match weeks of one season, or three of the four who play
//!     with you walking out in one off-season. Then a memorial (the record, the players, the best
//!     moments), and a choice: the end, or go on as Standard with the Hardcore badge gone for good.
//!   - a losing clan loses its people: on Hardcore, while more league matches are lost than won, a
//!     player this unhappy wants out whatever they think of you (`Hard::quit_morale`; people.rs
//!     wants_out), and the warnings say who's close.
//!     (S-06: before, a clan that lost on purpose for ten seasons never died: nobody left a losing
//!     clan, and "broke" needed every week of a season unpaid.)
//! - Hardcore can be made easier mid-career, never turned on later.
//!
//! State in the career's extra: "fate" {dead, broke, unpaid, weeks, warned, lost}, "moved" {at,
//! tid}, "transfer" (the last transfer id).

use super::save::{self, Career, Night, Outcome};
use serde_json::{json, Value};
use std::path::Path;

pub const LEVELS: &[&str] = &["relaxed", "standard", "hardcore"];
/// The copy of the career from just before the last night's result (Relaxed's replay)
pub const BEFORE: &str = "before.json";
/// Transfer ids this computer has made or taken in (one file for all careers)
const USED: &str = "transfers.json";
/// Starters (besides you) leaving in one off-season that kill a Hardcore clan
pub const WALKOUT: usize = 3;

/// Hardcore's pressures, in one place (S-06). Standard and Relaxed never read them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hard {
    /// A player at this morale or lower wants out of a Hardcore clan, whatever they think of you
    pub quit_morale: i8,
    /// Match weeks of one season the fund couldn't pay its bills that end the clan
    pub broke_weeks: u64,
    /// The bottom places of Open that count toward the league dropping you (two seasons running)
    pub drop_zone: usize,
    /// The server and Vent are paid first, from what's in the fund, before the week's chip-ins
    /// (rent paid up front, as servers were): a fund spent to nothing misses its bills
    pub bills_first: bool,
    /// Losing seasons in a row (this one counted) before a miserable player leaves whatever they
    /// feel: a clan that keeps losing, not one bad season
    pub losing_seasons: usize,
}

pub const HARD: Hard = Hard { quit_morale: -4, broke_weeks: 5, drop_zone: 1, bills_first: true, losing_seasons: 2 };

/// Hardcore's pressures now (one function, so a test build's soak can try others)
pub fn hard() -> Hard {
    HARD
}

/// Hardcore, while the clan keeps losing (`Hard::losing_seasons` in a row, this one counted): the
/// morale at which a player wants out whatever they feel. None on other levels, or otherwise.
pub fn quit_morale(c: &Career) -> Option<i8> {
    (hardcore(c) && keeps_losing(c)).then(|| hard().quit_morale)
}

/// More of this season's league matches lost than won
pub fn losing(c: &Career) -> bool {
    let Some(s) = c.league.as_ref() else { return false };
    super::league::standings(&s.clans, &s.fixtures).iter().find(|r| r.clan == c.clan.id).is_some_and(|r| r.lost > r.won)
}

/// Losing this season, and the seasons before it (`Hard::losing_seasons` in all) too
pub fn keeps_losing(c: &Career) -> bool {
    let before = hard().losing_seasons.saturating_sub(1);
    let h = super::ladder::history(c);
    losing(c) && h.len() >= before && h.iter().rev().take(before).all(|e| e["lost"].as_u64().unwrap_or(0) > e["won"].as_u64().unwrap_or(0))
}

/// Hardcore: the bills come first (`Hard::bills_first`)
pub fn bills_first(c: &Career) -> bool {
    hardcore(c) && hard().bills_first
}

pub fn valid(level: &str) -> bool {
    LEVELS.contains(&level)
}

/// The career's level ("standard" for anything else, as careers from before had)
pub fn level(c: &Career) -> &str {
    match c.consequences.as_str() {
        "relaxed" => "relaxed",
        "hardcore" => "hardcore",
        _ => "standard",
    }
}

pub fn hardcore(c: &Career) -> bool {
    level(c) == "hardcore"
}

/// A stopped night may start over from 0-0 (else it goes on from where it stopped)
pub fn may_start_over(c: &Career) -> bool {
    level(c) == "relaxed"
}

fn fate(c: &Career) -> Value {
    c.extra.get("fate").cloned().unwrap_or_else(|| json!({}))
}

fn fate_mut(c: &mut Career) -> &mut Value {
    let f = c.extra.entry("fate").or_insert_with(|| json!({}));
    if !f.is_object() {
        *f = json!({});
    }
    f
}

/// How the clan died (Hardcore), when it did and nobody went on
pub fn dead(c: &Career) -> Option<Value> {
    fate(c).get("dead").filter(|d| d.is_object()).cloned()
}

/// The career moved to another computer with a transfer file
pub fn moved(c: &Career) -> bool {
    c.extra.get("moved").is_some_and(|m| m.is_object())
}

/// Whether the career can change: not moved away, not dead
pub fn check_open(c: &Career) -> Result<(), String> {
    if moved(c) {
        return Err(crate::i18n::Msg::new("career.moved", "This career moved to another computer. It's played there now.").en());
    }
    if dead(c).is_some() {
        return Err(crate::i18n::Msg::new("career.dead", "This clan is gone. Its memorial stays in the Graveyard.").en());
    }
    Ok(())
}

/// Changes the level mid-career: easier only (Hardcore goes for good, and is never turned on later)
pub fn change(c: &mut Career, to: &str) -> Result<bool, String> {
    if !valid(to) {
        return Err(crate::i18n::Msg::new("career.badConsequences", "That isn't one of the levels.").en());
    }
    let from = level(c).to_string();
    if from == to {
        return Ok(false);
    }
    if to == "hardcore" {
        return Err(crate::i18n::Msg::new("career.hardcoreAtStart", "Hardcore is picked when a career starts. It can't be turned on later.").en());
    }
    if from == "hardcore" {
        let (season, year) = (c.season.clone(), c.year);
        fate_mut(c)["lost"] = json!({"season": season, "year": year});
    }
    c.consequences = to.into();
    Ok(true)
}

/// The Hardcore badge was given up (eased, or went on after the clan died)
pub fn badge_lost(c: &Career) -> Option<Value> {
    fate(c).get("lost").filter(|v| v.is_object()).cloned()
}

// ---- Relaxed: replay a night -----------------------------------------------------------------

/// Before a night's result goes in: on Relaxed, the career as it is now (to replay it); other
/// levels keep no copy
pub fn keep_before(folder: &Path, c: &Career, night: &str) {
    let file = folder.join(BEFORE);
    if level(c) != "relaxed" {
        let _ = std::fs::remove_file(file);
        return;
    }
    if let Ok(text) = save::to_text(c) {
        let v = json!({"night": night, "career": text});
        let _ = crate::sys::write_atomic(&file, v.to_string().as_bytes());
    }
}

/// The night a replay would take back (the last one played, lost or tied, on Relaxed), if any
pub fn replayable(folder: &Path, c: &Career) -> Option<String> {
    if level(c) != "relaxed" || c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") {
        return None;
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(folder.join(BEFORE)).ok()?).ok()?;
    let night = v["night"].as_str()?.to_string();
    let before = save::from_text(v["career"].as_str()?)?;
    let n = c.night(&night)?;
    let o = n.result.as_ref()?;
    let done = |k: &Career| k.nights.iter().filter(|n| n.state == "done").count();
    let same_time = before.id == c.id && before.season == c.season && before.year == c.year;
    let just_that = done(&before) + 1 == done(c) && before.night(&night).is_some_and(|b| b.state != "done");
    (o.score[0] <= o.score[1] && same_time && just_that).then_some(night)
}

/// Relaxed: the career back to just before `night` was played (it's the next night again)
pub fn replay(folder: &Path, c: &Career, night: &str) -> Result<Career, String> {
    if level(c) != "relaxed" {
        return Err(crate::i18n::Msg::new("career.replayRelaxed", "Only a Relaxed career can replay a night.").en());
    }
    if replayable(folder, c).as_deref() != Some(night) {
        return Err(crate::i18n::Msg::new("career.cantReplay", "That night can't be replayed: only the last night played, when it wasn't won.").en());
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(folder.join(BEFORE)).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let mut back = save::from_text(v["career"].as_str().unwrap_or_default()).ok_or("the copy is damaged")?;
    let tries = c.night(night).and_then(|n| n.extra.get("replays")).and_then(|v| v.as_u64()).unwrap_or(0) + 1;
    let n = back.night_mut(night).ok_or("the night isn't in the copy")?;
    n.state = "next".into();
    n.so_far = None;
    n.how.clear();
    n.note.clear();
    n.seen = false;
    n.extra.insert("replays".into(), json!(tries));
    // (the league's match that may have been running then isn't now)
    if let Some(s) = back.league.as_mut() {
        s.running = None;
    }
    // (Real time: the night gets a new slot, and the ones after it follow in order; its old time
    // had passed, so it was a no-show within a minute: K-09)
    if super::pace::realtime(&back) {
        let from = back.nights.iter().position(|x| x.id == night).unwrap_or(0);
        for x in back.nights.iter_mut().skip(from).filter(|x| x.state == "next" && super::pace::scheduled_kind(x)) {
            for k in ["at", "moved", "reminded"] {
                x.extra.remove(k);
            }
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        super::pace::schedule(&mut back, now, &super::pace::offset);
    }
    // (what you set since stays: the level, recordings settings)
    back.consequences = c.consequences.clone();
    back.played = c.played;
    let vs = back.night(night).map(|n| back.clan_name(&n.vs)).unwrap_or_default();
    let key = if back.night(night).is_some_and(|n| n.kind == "match") { "irc.replayMatch" } else { "irc.replayScrim" };
    super::story::say(&mut back, "#clan", "*", key, json!({"vs": vs}), night);
    let _ = std::fs::remove_file(folder.join(BEFORE));
    Ok(back)
}

// ---- Hardcore: leaving a night ---------------------------------------------------------------

/// A played night stopped (the game closed mid-match) and the stop counts as leaving (crash.rs
/// judged it: a crash never counts): counted, and on Hardcore the second counted stop of the same
/// night is a forfeit. True when this one is.
pub fn count_stop(c: &mut Career, night: &str, counts: bool) -> bool {
    let hard = hardcore(c);
    let Some(n) = c.night_mut(night) else { return false };
    // (co-op: the night server dying counts; a friend's or the host's game closing doesn't stop it)
    if !counts || !(n.how == "play" || n.how == "watch" || n.how == "coop") {
        return false;
    }
    let stops = n.extra.get("stops").and_then(|v| v.as_u64()).unwrap_or(0) + 1;
    n.extra.insert("stops".into(), json!(stops));
    hard && stops >= 2
}

/// A forfeit: the night so far, lost by the forfeit score (the rounds to win, against what you had)
pub fn forfeit(n: &Night) -> Outcome {
    let mut o = n.so_far.clone().unwrap_or_default();
    let win = n.maxrounds / 2 + 1;
    let them = o.score[1].max(win);
    o.score = [o.score[0].min(them.saturating_sub(1)), them];
    o.map = if o.map.is_empty() { n.map.clone() } else { o.map };
    o.how = "forfeit".into();
    o.rounds = o.log.len() as u32;
    o
}

// ---- Hardcore: moving to another computer ----------------------------------------------------

fn used_file(root: &Path) -> std::path::PathBuf {
    root.join(USED)
}

fn used(root: &Path) -> Vec<String> {
    std::fs::read_to_string(used_file(root)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn mark_used(root: &Path, tid: &str) -> Result<(), String> {
    let mut all = used(root);
    if !all.iter().any(|t| t == tid) {
        all.push(tid.into());
    }
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&used_file(root), serde_json::to_string(&all).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())
}

/// Hardcore's only copy, step one: a fresh one-time id in the career (for its transfer file),
/// after checking it can move. Nothing is kept yet: commit_transfer remembers the id once the
/// file is safely written, and lock_moved stops the career here (mod.rs api_transfer).
pub fn begin_transfer(c: &mut Career) -> Result<String, String> {
    check_open(c)?;
    if !hardcore(c) {
        return Err(crate::i18n::Msg::new("career.transferHardcore", "Only a Hardcore career moves with a transfer file. Export this one instead.").en());
    }
    if c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") {
        return Err(crate::i18n::Msg::new("career.transferBusy", "Finish or stop the night that's on first.").en());
    }
    use rand::Rng;
    let tid: String = (0..16).map(|_| format!("{:x}", rand::thread_rng().gen_range(0..16u8))).collect();
    c.extra.insert("transfer".into(), json!(tid));
    Ok(tid)
}

/// The transfer id remembered here, so its file can't come back to this computer
pub fn commit_transfer(root: &Path, tid: &str) -> Result<(), String> {
    mark_used(root, tid)
}

/// The transfer file a moved career keeps in its own folder (its tid: what lock_moved wrote), so
/// a lost download or a cancelled save can be made again (R-006)
pub fn moved_tid(c: &Career) -> Option<String> {
    let t = c.extra.get("moved")?.get("tid")?.as_str()?;
    (t.len() == 16 && t.bytes().all(|b| b.is_ascii_hexdigit())).then(|| t.to_string())
}

/// Where a moved Hardcore career keeps its transfer file: its own folder, named by the tid
pub fn transfer_path(folder: &Path, tid: &str) -> std::path::PathBuf {
    folder.join(format!("transfer-{tid}.lscareer"))
}

/// The transfer file was saved where the person picked (the computer's save dialog), or is known to
/// be whole on another device (the phone's share sheet saved it, or the downloaded file was picked
/// and read back whole: T-018): the copy in the career's folder isn't the only one now
pub fn note_transfer_saved(c: &mut Career, at: u64) {
    if let Some(m) = c.extra.get_mut("moved").and_then(|m| m.as_object_mut()) {
        m.insert("saved".into(), json!(at));
    }
}

/// The transfer file was handed to a phone or tablet's browser as a download. A browser never says
/// whether a download finished, so this isn't a copy the app knows of (transfer_only_here stays):
/// it's noted so the delete question can say what happened instead of "only saved here" (T-018)
pub fn note_transfer_downloaded(c: &mut Career, at: u64) {
    if let Some(m) = c.extra.get_mut("moved").and_then(|m| m.as_object_mut()) {
        m.insert("downloaded".into(), json!(at));
    }
}

/// When the transfer file was last downloaded to a phone or tablet without the app knowing it
/// finished (note_transfer_downloaded)
pub fn transfer_downloaded(c: &Career) -> Option<u64> {
    c.extra.get("moved")?.get("downloaded")?.as_u64()
}

/// A moved career whose transfer file is only in its own folder here: never saved where the
/// person picked. Deleting the career would delete the only copy, and the career could never be
/// moved anywhere again, so a delete asks about that on its own (S-014).
pub fn transfer_only_here(folder: &Path, c: &Career) -> bool {
    let saved = c.extra.get("moved").and_then(|m| m.get("saved")).is_some_and(|v| v.as_u64().is_some());
    !saved && moved_tid(c).is_some_and(|tid| transfer_path(folder, &tid).is_file())
}

/// After the file is made: the career here stops
pub fn lock_moved(c: &mut Career, tid: &str, at: u64) {
    c.extra.insert("moved".into(), json!({"at": at, "tid": tid}));
}

/// A Hardcore career coming in: only from a transfer file whose id this computer hasn't seen. Nothing
/// is kept yet: the transfer id it returns is marked used by `import_done` once the career is saved
/// (a save that failed used it up for good, the career playable nowhere: STAB-C7)
pub fn accept_import(root: &Path, c: &mut Career, file: &Value) -> Result<Option<String>, String> {
    c.extra.remove("moved");
    if !hardcore(c) {
        return Ok(None);
    }
    if dead(c).is_some() {
        return Ok(None);
    }
    let tid = file["transfer"].as_str().unwrap_or_default();
    let ours = c.extra.get("transfer").and_then(|v| v.as_str()).unwrap_or_default();
    if tid.is_empty() || tid != ours {
        return Err(crate::i18n::Msg::new("career.needTransfer", "A Hardcore career moves only with its transfer file.").en());
    }
    if used(root).iter().any(|t| t == tid) {
        return Err(crate::i18n::Msg::new("career.transferUsed", "That transfer file was already used on this computer.").en());
    }
    Ok(Some(tid.to_string()))
}

/// The imported career is saved: its transfer file (accept_import's id) is used on this computer
pub fn import_done(root: &Path, tid: Option<&str>) -> Result<(), String> {
    tid.map_or(Ok(()), |t| mark_used(root, t))
}

// ---- Hardcore: warnings and the clan dying ---------------------------------------------------

fn division(c: &Career) -> String {
    c.league.as_ref().map(|s| if s.division.is_empty() { "open".to_string() } else { s.division.clone() }).unwrap_or_else(|| "open".into())
}

/// Your place in the table now (1 the top) and how many clans
fn place(c: &Career) -> (usize, usize) {
    let Some(s) = c.league.as_ref() else { return (0, 0) };
    let table = super::league::standings(&s.clans, &s.fixtures);
    (table.iter().position(|r| r.clan == c.clan.id).map_or(0, |p| p + 1), table.len())
}

/// A place (1 the top) in the bottom `zone` of a table of `clans`
fn in_zone(place: usize, clans: usize, zone: usize) -> bool {
    clans > 0 && place > 0 && place + zone > clans
}

/// In the bottom of Open (Hardcore's drop zone) the season before (from the history)
fn bottom_of_open_before(c: &Career) -> bool {
    let h = super::ladder::history(c);
    h.last().is_some_and(|e| {
        let clans = e["clans"].as_u64().unwrap_or(super::world::LEAGUE.len() as u64 + 1) as usize;
        e["division"] == "open" && in_zone(e["place"].as_u64().unwrap_or(0) as usize, clans, hard().drop_zone)
    })
}

/// After each match week's money: the weeks this season, how many in a row were broke, and (on
/// Hardcore) how many of the season's were. A week is broke when the fund couldn't pay the server
/// or Vent you keep (`unpaid`, money.rs week's lines marked broke). (K-15: it was "the fund under
/// $0", which the fund never goes: bills that can't be paid aren't paid.)
pub fn after_week(c: &mut Career, unpaid: bool) {
    let hard = hardcore(c);
    let f = fate_mut(c);
    f["weeks"] = json!(f["weeks"].as_u64().unwrap_or(0) + 1);
    f["broke"] = json!(if unpaid { f["broke"].as_u64().unwrap_or(0) + 1 } else { 0 });
    if hard && unpaid {
        f["unpaid"] = json!(f["unpaid"].as_u64().unwrap_or(0) + 1);
    }
}

/// Hardcore: this season's match weeks the bills went unpaid
pub fn unpaid_weeks(c: &Career) -> u64 {
    fate(c)["unpaid"].as_u64().unwrap_or(0)
}

/// Hardcore: your starters one bad week from wanting out (morale just above the quitting line,
/// not wanting out yet)
fn slipping(c: &Career) -> Vec<String> {
    let Some(quit) = quit_morale(c) else { return vec![] };
    let out = super::people::wants_out(c);
    c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench && !super::coop::is_human(p) && p.morale == quit + 1 && !out.contains(&p.id)).map(|p| p.name.clone()).collect()
}

/// The warnings showing now (all levels see who wants out; the rest are Hardcore's), as
/// {key, args}: the page words them, and each goes to #clan once a season
pub fn warnings(c: &Career) -> Vec<Value> {
    let mut out = Vec::new();
    let leaving: Vec<String> = super::people::wants_out(c).iter().filter_map(|id| c.player(id).map(|p| p.name.clone())).collect();
    if hardcore(c) && dead(c).is_none() {
        let (p, n) = place(c);
        let played = c.league.as_ref().map(|s| s.fixtures.iter().filter(|f| f.score.is_some() && (f.a == c.clan.id || f.b == c.clan.id)).count()).unwrap_or(0);
        // (in the drop zone now, or one place above it)
        let zone = hard().drop_zone;
        if division(c) == "open" && bottom_of_open_before(c) && n > 0 && in_zone(p, n, zone + 1) && played >= 2 {
            out.push(json!({"key": "relegation", "args": {"place": p, "clans": n, "count": zone}}));
        }
        let unpaid = unpaid_weeks(c);
        if unpaid > 0 {
            let fund = if c.fund < 0 { format!("-${}", -c.fund) } else { format!("${}", c.fund) };
            let now = fate(c)["broke"].as_u64().unwrap_or(0) > 0;
            out.push(json!({"key": "broke", "args": {"count": unpaid, "weeks": fate(c)["broke"], "fund": fund, "limit": hard().broke_weeks, "now": now}}));
        }
        // (the bills come first on Hardcore: a fund under them misses them next match week)
        let bills = week_bills(c);
        if bills_due(c) {
            let fund = if c.fund < 0 { format!("-${}", -c.fund) } else { format!("${}", c.fund) };
            out.push(json!({"key": "billsDue", "args": {"fund": fund, "bills": bills}}));
        }
        let missed = super::pace::no_shows(c);
        if missed > 0 {
            out.push(json!({"key": "noShows", "args": {"count": missed}}));
        }
        let starters = super::people::wants_out(c).iter().filter(|id| c.player(id).is_some_and(|p| !p.bench)).count();
        if starters >= WALKOUT - 1 {
            out.push(json!({"key": "walkout", "args": {"names": leaving.join(", "), "count": starters}}));
        }
        let close = slipping(c);
        if !close.is_empty() {
            out.push(json!({"key": "slipping", "args": {"names": close.join(", "), "count": close.len()}}));
        }
    }
    if !leaving.is_empty() && !out.iter().any(|w| w["key"] == "walkout") {
        out.push(json!({"key": "leaving", "args": {"names": leaving.join(", "), "count": leaving.len()}}));
    }
    out
}

/// The server and Vent you keep, a match week
fn week_bills(c: &Career) -> i32 {
    [("server", super::money::SERVER), ("vent", super::money::VENT)].iter().filter(|(w, _)| super::money::wants(c, w)).map(|(_, v)| super::length::per_week(c, *v)).sum()
}

/// Hardcore: next match week's bills are more than the fund has (they're paid first), mid-season
fn bills_due(c: &Career) -> bool {
    let bills = week_bills(c);
    bills_first(c) && bills > 0 && c.fund < bills && c.league.as_ref().is_some_and(|s| s.ended.is_empty())
}

/// Hardcore's three ways to die, each with how close it is now, for Home's meters (UX-d P3; the same
/// rules as `death`): the money (this season's unpaid match weeks of `broke_weeks`, whether the last
/// one went unpaid, next week's bills), the roster (starters who want out of `WALKOUT`, and who's one
/// bad week from it), the table (the bottom of Open last season, and the place now). Null unless a
/// living Hardcore clan.
pub fn risk(c: &Career) -> Value {
    if !hardcore(c) || dead(c).is_some() {
        return Value::Null;
    }
    let h = hard();
    let leaving = super::people::wants_out(c);
    let out: Vec<String> = leaving.iter().filter_map(|id| c.player(id)).filter(|p| !p.bench).map(|p| p.name.clone()).collect();
    let (place, clans) = place(c);
    let played = c.league.as_ref().map(|s| s.fixtures.iter().filter(|f| f.score.is_some() && (f.a == c.clan.id || f.b == c.clan.id)).count()).unwrap_or(0);
    json!({
        "money": {"unpaid": unpaid_weeks(c), "limit": h.broke_weeks, "now": fate(c)["broke"].as_u64().unwrap_or(0) > 0, "billsDue": bills_due(c), "bills": week_bills(c), "fund": c.fund},
        "roster": {"out": out.len(), "limit": WALKOUT, "names": out, "slipping": slipping(c)},
        "table": {"open": division(c) == "open", "before": bottom_of_open_before(c), "place": place, "clans": clans, "zone": h.drop_zone, "played": played},
    })
}

/// New warnings into #clan (each once a season)
pub fn post_warnings(c: &mut Career, night: &str) {
    let stamp = format!("{}-{}", c.season, c.year);
    for w in warnings(c) {
        let key = w["key"].as_str().unwrap_or_default().to_string();
        if fate(c)["warned"][&key] == json!(stamp) {
            continue;
        }
        let f = fate_mut(c);
        if !f["warned"].is_object() {
            f["warned"] = json!({});
        }
        f["warned"][&key] = json!(stamp);
        super::story::say(c, "#clan", "*", &format!("warnings.{key}.irc"), w["args"].clone(), night);
    }
}

/// At the end of a season (before the next starts), whether a Hardcore clan dies, and how:
/// "relegated" (in the bottom of Open twice running), "broke" (`Hard::broke_weeks` match weeks of
/// the season the fund couldn't pay the server or Vent, and still broke at the end: the last week
/// paid is a way out), "walkout" (three or more of the four who play with you leaving)
pub fn death(c: &Career, leaving: &[String]) -> Option<&'static str> {
    if !hardcore(c) || dead(c).is_some() {
        return None;
    }
    let (p, n) = place(c);
    if division(c) == "open" && in_zone(p, n, hard().drop_zone) && bottom_of_open_before(c) {
        return Some("relegated");
    }
    if unpaid_weeks(c) >= hard().broke_weeks && fate(c)["broke"].as_u64().unwrap_or(0) > 0 {
        return Some("broke");
    }
    let starters = leaving.iter().filter(|id| c.player(id).is_some_and(|p| !p.bench)).count();
    if starters >= WALKOUT {
        return Some("walkout");
    }
    None
}

/// A season's best moments from its nights (kept in the history: past seasons' nights go): the
/// biggest win, the closest, aces and clutches
pub fn moments(c: &Career) -> Vec<Value> {
    let mut out = Vec::new();
    let done: Vec<&Night> = c.nights.iter().filter(|n| n.state == "done" && n.kind != "tryout").collect();
    let wins: Vec<(&Night, &Outcome)> = done.iter().filter_map(|n| n.result.as_ref().map(|o| (*n, o))).filter(|(_, o)| o.score[0] > o.score[1]).collect();
    if let Some((n, o)) = wins.iter().max_by_key(|(_, o)| o.score[0] as i64 - o.score[1] as i64) {
        out.push(json!({"key": "bigWin", "night": n.id, "vs": c.clan_name(&n.vs), "us": o.score[0], "them": o.score[1], "map": n.map, "recording": o.recording}));
    }
    if let Some((n, o)) = wins.iter().filter(|(_, o)| o.score[0] - o.score[1] <= 2).max_by_key(|(_, o)| o.rounds) {
        out.push(json!({"key": "closeWin", "night": n.id, "vs": c.clan_name(&n.vs), "us": o.score[0], "them": o.score[1], "map": n.map, "recording": o.recording}));
    }
    for n in &done {
        let Some(o) = n.result.as_ref() else { continue };
        for l in o.teams[0].iter().filter(|l| l.k5 > 0 || l.clutch >= 2) {
            let name = if l.id == "you" { "you".to_string() } else { l.name.clone() };
            let key = if l.k5 > 0 { "ace" } else { "clutches" };
            out.push(json!({"key": key, "night": n.id, "who": name, "count": if l.k5 > 0 { l.k5 } else { l.clutch }, "vs": c.clan_name(&n.vs), "map": n.map, "recording": o.recording}));
        }
    }
    out.truncate(6);
    out
}

/// The memorial: how it ended, the record, the players, the moments (every season's)
pub fn memorial(c: &Career, how: &str, at: u64) -> Value {
    let hist = super::ladder::history(c);
    let (mut won, mut lost) = (0u64, 0u64);
    let mut moments_all: Vec<Value> = Vec::new();
    let mut best: Option<(usize, u64)> = None;
    for e in &hist {
        won += e["won"].as_u64().unwrap_or(0);
        lost += e["lost"].as_u64().unwrap_or(0);
        if let Some(m) = e["moments"].as_array() {
            moments_all.extend(m.iter().cloned());
        }
        let d = super::ladder::DIVISIONS.iter().position(|x| e["division"] == *x).unwrap_or(0);
        let p = e["place"].as_u64().unwrap_or(99);
        if best.is_none_or(|(bd, bp)| d > bd || (d == bd && p < bp)) {
            best = Some((d, p));
        }
    }
    // (this season too)
    if let Some(s) = c.league.as_ref() {
        let table = super::league::standings(&s.clans, &s.fixtures);
        if let Some(me) = table.iter().find(|r| r.clan == c.clan.id) {
            won += me.won as u64;
            lost += me.lost as u64;
        }
    }
    moments_all.extend(moments(c));
    let titles = hist.iter().filter(|e| e["ended"] == "champions").count();
    // (the starters first, so "The five" is the five: you and four, or a Coach's five; K-34)
    let mut mine: Vec<&super::save::Player> = c.players.iter().filter(|p| p.clan == c.clan.id).collect();
    mine.sort_by_key(|p| p.bench);
    let players: Vec<Value> = mine.iter().map(|p| json!({"id": p.id, "name": p.name, "pos": p.pos, "age": p.age, "aim": p.stats.aim})).collect();
    let (p, n) = place(c);
    json!({
        "how": how, "at": at, "season": c.season, "year": c.year, "division": division(c), "place": p, "clans": n,
        "seasons": hist.len() + 1, "won": won, "lost": lost, "titles": titles,
        // (how the career was set up, so careers compare fairly in the Hall of Fame: length.rs)
        "startYear": super::length::start_year(c), "length": super::length::length(c),
        "best": best.map(|(d, p)| json!({"division": super::ladder::DIVISIONS[d], "place": p})),
        "players": players, "moments": moments_all, "fund": c.fund, "coach": super::role::coach(c),
    })
}

/// The clan dies: the memorial written (with the numbers that ended it, for the death screen to
/// say: who left, the unpaid weeks, the two places), the career closed
pub fn die(c: &mut Career, how: &str, at: u64) {
    let mut m = memorial(c, how, at);
    m["why"] = why(c, how);
    fate_mut(c)["dead"] = m;
}

/// What ended the clan, in numbers
fn why(c: &Career, how: &str) -> Value {
    match how {
        "walkout" => {
            let names: Vec<String> = super::people::wants_out(c).iter().filter_map(|id| c.player(id)).filter(|p| !p.bench).map(|p| p.name.clone()).collect();
            json!({"names": names.join(", "), "count": names.len()})
        }
        "broke" => {
            let fund = if c.fund < 0 { format!("-${}", -c.fund) } else { format!("${}", c.fund) };
            json!({"count": unpaid_weeks(c), "fund": fund})
        }
        "relegated" => {
            let (p, n) = place(c);
            let before = super::ladder::history(c).last().and_then(|e| e["place"].as_u64()).unwrap_or(0);
            json!({"place": p, "clans": n, "before": before})
        }
        _ => json!({}),
    }
}

/// Going on after the clan died, as Standard: the badge gone for good, the memorial kept (as
/// "fell"), and what killed it put right enough to go on (a debt paid by an old member, the clan
/// staying in Open). The season then turns as usual.
pub fn go_on(c: &mut Career) -> Result<String, String> {
    let Some(d) = dead(c) else { return Err(crate::i18n::Msg::new("career.notDead", "This clan is still alive.").en()) };
    let how = d["how"].as_str().unwrap_or_default().to_string();
    let lost = json!({"season": c.season, "year": c.year, "fell": true});
    let f = fate_mut(c);
    f["fell"] = d;
    f.as_object_mut().map(|o| o.remove("dead"));
    f["lost"] = lost;
    c.consequences = "standard".into();
    if how == "broke" {
        c.fund = 0;
    }
    let f = fate_mut(c);
    f["broke"] = json!(0);
    if let Some(o) = f.as_object_mut() {
        o.remove("unpaid");
    }
    Ok(how)
}

/// A new season: the week counts start again
pub fn new_season(c: &mut Career) {
    let f = fate_mut(c);
    f["weeks"] = json!(0);
    f["broke"] = json!(0);
    if let Some(o) = f.as_object_mut() {
        o.remove("unpaid");
    }
}

/// For the page: the level, the badge, warnings, the memorial, a replay, a transfer lock
pub fn view(folder: &Path, c: &Career) -> Value {
    json!({
        "level": level(c),
        "levels": LEVELS,
        "badgeLost": badge_lost(c),
        "warnings": warnings(c),
        "risk": risk(c),
        "dead": dead(c),
        "fell": fate(c).get("fell").cloned(),
        "moved": c.extra.get("moved").cloned(),
        "transferOnlyHere": transfer_only_here(folder, c),
        "replay": replayable(folder, c),
        "startOver": may_start_over(c),
        "stops": c.next_night().and_then(|n| n.extra.get("stops")).cloned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn career(level: &str) -> Career {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        c.consequences = level.into();
        c
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ls-conseq-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn lost(n: &mut Night, us: u32, them: u32) {
        n.state = "done".into();
        n.result = Some(Outcome { score: [us, them], rounds: us + them, ..Default::default() });
    }

    #[test]
    fn easier_only_and_hardcore_never_later() {
        let mut c = career("hardcore");
        assert!(change(&mut c, "standard").unwrap());
        assert_eq!(level(&c), "standard");
        assert!(badge_lost(&c).is_some(), "the badge goes for good");
        assert!(change(&mut c, "hardcore").is_err());
        assert!(change(&mut c, "relaxed").unwrap());
        assert!(change(&mut c, "standard").unwrap(), "relaxed and standard both ways");
        assert!(change(&mut c, "nope").is_err());
        let mut s = career("");
        assert_eq!(level(&s), "standard", "careers from before are standard");
        assert!(!change(&mut s, "standard").unwrap());
    }

    #[test]
    fn relaxed_replays_the_last_lost_night_only() {
        let dir = scratch("replay");
        let mut c = career("relaxed");
        let id = c.nights[0].id.clone();
        keep_before(&dir, &c, &id);
        let fund = c.fund;
        lost(&mut c.nights[0], 4, 8);
        c.fund += 50;
        c.messages.clear();
        assert_eq!(replayable(&dir, &c).as_deref(), Some(id.as_str()));
        let back = replay(&dir, &c, &id).unwrap();
        assert_eq!(back.nights[0].state, "next");
        assert_eq!(back.fund, fund, "everything the night changed goes back");
        assert_eq!(back.nights[0].extra["replays"], 1);
        assert!(back.messages.iter().any(|m| m.key == "irc.replayScrim"));
        assert!(replayable(&dir, &back).is_none(), "the copy is used up");
        // a win isn't replayed
        keep_before(&dir, &back, &id);
        let mut w = back.clone();
        lost(&mut w.nights[0], 9, 3);
        assert!(replayable(&dir, &w).is_none());
        // nor on Standard (no copy kept)
        let mut s = career("standard");
        keep_before(&dir, &s, &id);
        assert!(!dir.join(BEFORE).exists());
        lost(&mut s.nights[0], 1, 9);
        assert!(replay(&dir, &s, &id).is_err());
    }

    #[test]
    fn a_replayed_real_time_night_gets_a_new_time() {
        // (K-09: it kept its old time, already past, and was a no-show within a minute)
        let dir = scratch("replay-rt");
        let mut c = career("relaxed");
        super::super::pace::set_up(&mut c, "realtime", &[0, 3], super::super::pace::DEFAULT_MINUTE).unwrap();
        super::super::pace::schedule(&mut c, 1_700_000_000, &|_| 0);
        let m = c.nights.iter().position(|n| n.kind == "match").unwrap();
        for n in c.nights.iter_mut().take(m) {
            n.state = "done".into();
        }
        let id = c.nights[m].id.clone();
        keep_before(&dir, &c, &id);
        lost(&mut c.nights[m], 5, 13);
        let back = replay(&dir, &c, &id).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let times: Vec<u64> = back.nights.iter().skip(m).filter(|n| super::super::pace::scheduled_kind(n)).filter_map(super::super::pace::at).collect();
        assert!(times[0] > now && times.windows(2).all(|w| w[0] < w[1]), "{times:?}");
        assert_eq!(super::super::pace::due(&mut back.clone(), now + 60), None, "not a no-show");
    }

    #[test]
    fn a_second_stop_on_hardcore_is_a_forfeit() {
        let mut c = career("hardcore");
        let id = c.nights[0].id.clone();
        c.nights[0].how = "play".into();
        c.nights[0].maxrounds = 30;
        c.nights[0].so_far = Some(Outcome { score: [9, 3], log: vec![Default::default(); 12], ..Default::default() });
        assert!(!count_stop(&mut c, &id, false) && !count_stop(&mut c, &id, false), "crashes never count");
        assert!(!count_stop(&mut c, &id, true), "the first leaving is counted");
        assert!(count_stop(&mut c, &id, true), "the second is a forfeit");
        let o = forfeit(&c.nights[0]);
        assert_eq!(o.score, [9, 16]);
        assert_eq!(o.how, "forfeit");
        let mut s = career("standard");
        s.nights[0].how = "play".into();
        let id = s.nights[0].id.clone();
        assert!(!count_stop(&mut s, &id, true) && !count_stop(&mut s, &id, true), "Standard never forfeits");
        let mut k = career("hardcore");
        k.nights[0].how = "skip".into();
        let id = k.nights[0].id.clone();
        assert!(!count_stop(&mut k, &id, true) && !count_stop(&mut k, &id, true), "a sim stopping isn't leaving");
    }

    #[test]
    fn a_transfer_goes_one_way() {
        let root = scratch("transfer");
        let mut c = career("hardcore");
        let tid = begin_transfer(&mut c).unwrap();
        commit_transfer(&root, &tid).unwrap();
        let file = json!({"format": "lscareer", "transfer": tid, "career": c.clone()});
        assert_eq!(moved_tid(&c), None, "not moved before it's locked");
        lock_moved(&mut c, &tid, 5);
        assert!(check_open(&c).is_err(), "locked here");
        assert_eq!(moved_tid(&c).as_deref(), Some(tid.as_str()));
        // the file can't come back to this computer
        let mut back: Career = serde_json::from_value(file["career"].clone()).unwrap();
        assert!(accept_import(&root, &mut back, &file).is_err());
        // on another computer it comes in once
        let other = scratch("transfer-other");
        let mut there: Career = serde_json::from_value(file["career"].clone()).unwrap();
        let t = accept_import(&other, &mut there, &file).unwrap();
        import_done(&other, t.as_deref()).unwrap();
        assert!(check_open(&there).is_ok());
        let mut again: Career = serde_json::from_value(file["career"].clone()).unwrap();
        assert!(accept_import(&other, &mut again, &file).is_err(), "once");
        // a Hardcore career without its transfer id doesn't come in
        let mut plain: Career = serde_json::from_value(file["career"].clone()).unwrap();
        assert!(accept_import(&scratch("plain"), &mut plain, &json!({"format": "lscareer"})).is_err());
        // Standard careers move freely, and have no transfer
        let mut s = career("standard");
        assert!(begin_transfer(&mut s).is_err());
        assert!(accept_import(&root, &mut s, &json!({})).is_ok());
    }

    #[test]
    fn broke_is_a_week_the_fund_couldnt_pay_its_bills() {
        // (K-15: through the week's real money: the fund at $0, the server and Vent kept, and
        // nobody chipping in: everyone sulking)
        let mut c = career("hardcore");
        c.fund = 0;
        let me = c.clan.id.clone();
        for p in c.players.iter_mut().filter(|p| p.clan == me) {
            p.morale = -1;
        }
        let lines = super::super::money::week(&mut c, "w1");
        let unpaid = lines.iter().any(|l| l["broke"].as_bool() == Some(true));
        assert!(unpaid, "{lines:?}");
        assert!(c.fund >= 0, "the fund never goes under $0");
        after_week(&mut c, unpaid);
        assert!(warnings(&c).iter().any(|w| w["key"] == "broke"));
        // a fund that can pay: not broke
        let mut r = career("hardcore");
        r.fund = 500;
        let lines = super::super::money::week(&mut r, "w1");
        assert!(!lines.iter().any(|l| l["broke"].as_bool() == Some(true)));
    }

    #[test]
    fn deaths_need_earning_and_warn_first() {
        // broke: every match week of the season the bills went unpaid
        let mut c = career("hardcore");
        c.fund = 0;
        for _ in 0..7 {
            after_week(&mut c, true);
        }
        assert!(warnings(&c).iter().any(|w| w["key"] == "broke"));
        assert_eq!(death(&c, &[]), Some("broke"));
        after_week(&mut c, false);
        assert_eq!(death(&c, &[]), None, "one paid week clears it");
        // Standard never dies
        let mut s = career("standard");
        for _ in 0..7 {
            after_week(&mut s, true);
        }
        assert_eq!(death(&s, &[]), None);
        assert!(!warnings(&s).iter().any(|w| w["key"] == "broke"));
        // walkout: three starters
        let k = career("hardcore");
        let four: Vec<String> = k.players.iter().filter(|p| p.clan == k.clan.id && !p.bench).map(|p| p.id.clone()).take(3).collect();
        assert_eq!(death(&k, &four[..2]), None);
        assert_eq!(death(&k, &four), Some("walkout"));
    }

    #[test]
    fn hardcore_counts_the_seasons_unpaid_weeks_and_a_paid_last_week_is_a_way_out() {
        // (S-06: "broke" needed every match week of a season unpaid, so it never happened)
        let lim = hard().broke_weeks;
        let mut c = career("hardcore");
        for _ in 0..lim - 1 {
            after_week(&mut c, true);
        }
        let w = warnings(&c).into_iter().find(|w| w["key"] == "broke").expect("warned from the first unpaid week");
        assert_eq!((w["args"]["count"].as_u64(), w["args"]["limit"].as_u64()), (Some(lim - 1), Some(lim)));
        assert_eq!(death(&c, &[]), None, "one short of the limit");
        after_week(&mut c, false);
        after_week(&mut c, true);
        assert_eq!(unpaid_weeks(&c), lim, "the season's weeks, not only a run");
        assert_eq!(death(&c, &[]), Some("broke"), "the limit, and still broke at the end");
        after_week(&mut c, false);
        assert_eq!(death(&c, &[]), None, "the bills paid in the last week: a way out");
        assert!(warnings(&c).iter().any(|w| w["key"] == "broke" && w["args"]["now"] == false), "still counted, so still warned");
        new_season(&mut c);
        assert_eq!(unpaid_weeks(&c), 0);
        assert!(!warnings(&c).iter().any(|w| w["key"] == "broke"));
        // Standard: never counted, never warned, never dies
        let mut s = career("standard");
        for _ in 0..10 {
            after_week(&mut s, true);
        }
        assert_eq!(unpaid_weeks(&s), 0);
        assert!(s.extra["fate"].get("unpaid").is_none(), "nothing new in a Standard save");
        assert_eq!(death(&s, &[]), None);
        // going on after dying broke starts clean
        let mut d = career("hardcore");
        for _ in 0..lim {
            after_week(&mut d, true);
        }
        die(&mut d, "broke", 1);
        go_on(&mut d).unwrap();
        assert_eq!(unpaid_weeks(&d), 0);
    }

    #[test]
    fn a_losing_hardcore_clan_loses_its_people() {
        let q = hard().quit_morale;
        let mut c = career("hardcore");
        let me = c.clan.id.clone();
        // (a losing season: every match of yours lost so far)
        let s = c.league.as_mut().unwrap();
        let mut played = 0;
        for f in s.fixtures.iter_mut().filter(|f| f.a == me || f.b == me).take(3) {
            f.score = Some(if f.a == me { [5, 16] } else { [16, 5] });
            played += 1;
        }
        assert_eq!(played, 3);
        assert!(losing(&c));
        // (one bad season is a scare, not the end: the season before has to have been lost too)
        c.extra.insert("history".into(), json!([{"division": "open", "place": 3, "clans": 8, "won": 5, "lost": 2}]));
        assert!(!keeps_losing(&c) && quit_morale(&c).is_none());
        c.extra.insert("history".into(), json!([{"division": "open", "place": 6, "clans": 8, "won": 2, "lost": 5}]));
        assert!(keeps_losing(&c));
        let four: Vec<String> = c.players.iter().filter(|p| p.clan == me && !p.bench).map(|p| p.id.clone()).take(4).collect();
        for id in &four {
            let p = c.player_mut(id).unwrap();
            p.feel = 1;
            p.morale = 0;
        }
        assert!(super::super::people::wants_out(&c).is_empty());
        // one step above the line: warned by name, not leaving yet
        c.player_mut(&four[0]).unwrap().morale = q + 1;
        let w = warnings(&c).into_iter().find(|w| w["key"] == "slipping").expect("slipping");
        assert_eq!(w["args"]["count"], 1);
        assert!(super::super::people::wants_out(&c).is_empty());
        // at the line: wants out though they like you
        c.player_mut(&four[0]).unwrap().morale = q;
        assert_eq!(super::super::people::wants_out(&c), vec![four[0].clone()]);
        assert!(warnings(&c).iter().any(|w| w["key"] == "leaving"));
        assert!(!warnings(&c).iter().any(|w| w["key"] == "slipping"), "named once, as leaving");
        // three starters that miserable: warned at two, the clan dies at the season's end
        c.player_mut(&four[1]).unwrap().morale = q;
        assert!(warnings(&c).iter().any(|w| w["key"] == "walkout"));
        c.player_mut(&four[2]).unwrap().morale = q;
        assert_eq!(death(&c, &super::super::people::wants_out(&c)), Some("walkout"));
        // winning, the same people stay: it's a losing clan that loses them
        let mut w = c.clone();
        for f in w.league.as_mut().unwrap().fixtures.iter_mut().filter(|f| f.score.is_some()) {
            f.score = Some(if f.a == me { [16, 5] } else { [5, 16] });
        }
        assert!(!losing(&w));
        assert!(super::super::people::wants_out(&w).is_empty());
        assert_eq!(death(&w, &super::super::people::wants_out(&w)), None);
        // the same clan on Standard: low morale alone isn't enough there, nothing changes
        let mut s = c.clone();
        s.consequences = "standard".into();
        assert!(super::super::people::wants_out(&s).is_empty());
        assert!(!warnings(&s).iter().any(|w| w["key"] == "slipping" || w["key"] == "walkout"));
        assert_eq!(death(&s, &super::super::people::wants_out(&s)), None);
    }

    #[test]
    fn hardcore_warns_when_the_fund_cant_cover_next_weeks_bills() {
        let mut c = career("hardcore");
        c.fund = 6;
        let w = warnings(&c).into_iter().find(|w| w["key"] == "billsDue").expect("billsDue");
        assert_eq!((w["args"]["fund"].as_str(), w["args"]["bills"].as_i64()), (Some("$6"), Some(10)));
        c.fund = 10;
        assert!(!warnings(&c).iter().any(|w| w["key"] == "billsDue"), "it holds them");
        // without Vent the bill is the server's $8
        super::super::money::set_wants(&mut c, "vent", false);
        c.fund = 7;
        assert!(warnings(&c).iter().any(|w| w["key"] == "billsDue" && w["args"]["bills"] == 8));
        let mut s = career("standard");
        s.fund = 0;
        assert!(!warnings(&s).iter().any(|w| w["key"] == "billsDue"), "Standard: the chip-ins pay them, no warning");
    }

    #[test]
    fn risk_says_how_close_each_way_to_die_is() {
        // (UX-d P3: Home's meters read these, the same rules as `death`)
        let mut c = career("hardcore");
        let r = risk(&c);
        assert_eq!((r["money"]["unpaid"].as_u64(), r["money"]["limit"].as_u64()), (Some(0), Some(hard().broke_weeks)));
        assert_eq!((r["roster"]["out"].as_u64(), r["roster"]["limit"].as_u64()), (Some(0), Some(WALKOUT as u64)));
        assert_eq!((r["table"]["open"].as_bool(), r["table"]["before"].as_bool()), (Some(true), Some(false)));
        after_week(&mut c, true);
        after_week(&mut c, true);
        c.fund = 3;
        let r = risk(&c);
        assert_eq!((r["money"]["unpaid"].as_u64(), r["money"]["now"].as_bool(), r["money"]["billsDue"].as_bool()), (Some(2), Some(true), Some(true)));
        // a starter who wants out counts; a bench one doesn't
        let me = c.clan.id.clone();
        let starter = c.players.iter().find(|p| p.clan == me && !p.bench).map(|p| p.id.clone()).unwrap();
        let bench = c.players.iter().find(|p| p.clan == me && p.bench).map(|p| p.id.clone()).expect("the story clan has a bench");
        for p in c.players.iter_mut().filter(|p| p.id == starter || p.id == bench) {
            p.feel = -5;
        }
        let r = risk(&c);
        assert_eq!(r["roster"]["out"].as_u64(), Some(1), "starters only");
        // Standard: nothing
        assert!(risk(&career("standard")).is_null());
    }

    #[test]
    fn the_drop_zone_counts_from_the_bottom() {
        assert!(in_zone(8, 8, 1) && !in_zone(7, 8, 1));
        assert!(in_zone(7, 8, 2) && in_zone(8, 8, 2) && !in_zone(6, 8, 2));
        assert!(!in_zone(0, 8, 2) && !in_zone(1, 0, 1), "not in a table: never");
    }

    #[test]
    fn last_in_open_twice_is_the_end() {
        let mut c = career("hardcore");
        let s = c.league.as_mut().unwrap();
        let me = c.clan.id.clone();
        // every match of yours lost
        for f in s.fixtures.iter_mut() {
            f.score = Some(if f.a == me { [0, 16] } else if f.b == me { [16, 0] } else { [16, 14] });
        }
        assert_eq!(death(&c, &[]), None, "the first time is a warning");
        let n = c.league.as_ref().unwrap().clans.len();
        c.extra.insert("history".into(), json!([{"division": "open", "place": n, "clans": n, "won": 0, "lost": 7}]));
        assert!(warnings(&c).iter().any(|w| w["key"] == "relegation"));
        assert_eq!(death(&c, &[]), Some("relegated"));
    }

    #[test]
    fn the_memorial_and_going_on() {
        let mut c = career("hardcore");
        lost(&mut c.nights[0], 13, 2);
        c.nights[0].result.as_mut().unwrap().teams[0].push(super::super::save::Line { name: "Celery".into(), id: "celery".into(), k5: 1, ..Default::default() });
        c.extra.insert("history".into(), json!([{"division": "main", "place": 2, "won": 5, "lost": 2, "ended": "champions", "moments": [{"key": "bigWin"}]}]));
        for _ in 0..hard().broke_weeks {
            after_week(&mut c, true);
        }
        die(&mut c, "broke", 9);
        let d = dead(&c).unwrap();
        assert_eq!(d["how"], "broke");
        assert_eq!(d["why"]["count"], hard().broke_weeks, "the death screen's numbers");
        assert_eq!(d["titles"], 1);
        assert_eq!(d["best"]["division"], "main");
        assert!(d["moments"].as_array().unwrap().iter().any(|m| m["key"] == "ace" && m["who"] == "Celery"));
        assert!(check_open(&c).is_err());
        c.fund = -30;
        assert_eq!(go_on(&mut c).unwrap(), "broke");
        assert!(check_open(&c).is_ok());
        assert_eq!(level(&c), "standard");
        assert_eq!(c.fund, 0, "an old member paid the debt");
        assert!(badge_lost(&c).is_some());
        assert!(c.extra["fate"]["fell"].is_object(), "the memorial stays");
    }
}
