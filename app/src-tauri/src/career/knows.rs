//! Practice (CAREER-PLAN.md 2.8): how well each of your players knows each plan, and what it does.
//!
//! - **"Knows it"** per player and plan, 0-100 (the player's extra "knows" {plan: level}). A plan
//!   nobody has run yet starts at 35 (`START`). The other clans know their era books well (70).
//! - **It rises** with the rounds your side ran the plan: a dry run 6 a round, a scrim 5, a match 3
//!   (a tryout nothing), for those of yours who played it.
//! - **It fades** when a plan isn't used: after each match night, every plan your side didn't run
//!   that week loses 2 for everyone (not under 20).
//! - **What it changes in the game**: the night's maps/career.knows (bot, plan, level) for the brain
//!   (bot_ls_knows): a plan less known throws further off, waits less at its meetings and keeps its
//!   timed waits less exactly (regamedll career-plans).
//! - **The record**: each round your side's meetings made and missed, the plan's grenades thrown and
//!   the ones called off (a fight came first; gm_scrim's "rec": the brain counts each grenade once,
//!   as one or the other), shown per plan after a night.

use super::save::{Career, Night, Outcome, Round};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const START: u8 = 35;
pub const THEIRS: u8 = 70;
const FLOOR: u8 = 20;
pub const FILE: &str = "career";

pub fn level(p: &super::save::Player, plan: &str) -> u8 {
    p.extra.get("knows").and_then(|k| k.get(plan)).and_then(|v| v.as_u64()).map(|v| v.min(100) as u8).unwrap_or(START)
}

fn set_level(p: &mut super::save::Player, plan: &str, v: u8) {
    let k = p.extra.entry("knows").or_insert_with(|| json!({}));
    if !k.is_object() {
        *k = json!({});
    }
    k[plan] = json!(v.min(100));
}

/// Your side's plan in a round (the round's side is the winner's)
pub fn your_plan(r: &Round) -> Option<&str> {
    let yours = match (r.w, r.side.as_str()) {
        (0, s) => s,
        (1, "T") => "CT",
        (1, _) => "T",
        _ => return None,
    };
    let p = r.plans.get(if yours == "T" { 0 } else { 1 })?;
    (!p.is_empty()).then_some(p.as_str())
}

/// Rounds your side ran each plan tonight
pub fn rounds_by_plan(o: &Outcome) -> BTreeMap<String, u32> {
    let mut m = BTreeMap::new();
    for r in &o.log {
        if let Some(p) = your_plan(r) {
            *m.entry(p.to_string()).or_insert(0) += 1;
        }
    }
    m
}

/// After a night: those who played know tonight's plans better
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) -> Vec<(String, String, u8)> {
    let per = match n.kind.as_str() {
        "dryrun" => 6,
        "scrim" => 5,
        "match" | "lan" => 3,
        _ => 0,
    };
    let mut changed = Vec::new();
    if per == 0 {
        return changed;
    }
    let played: Vec<String> = o.teams[0].iter().filter(|l| !l.id.is_empty() && l.id != "you").map(|l| l.id.clone()).collect();
    for (plan, rounds) in rounds_by_plan(o) {
        for id in &played {
            if let Some(p) = c.player_mut(id) {
                let v = (level(p, &plan) as u32 + per * rounds).min(100) as u8;
                set_level(p, &plan, v);
                changed.push((id.clone(), plan.clone(), v));
            }
        }
    }
    changed
}

/// After a match night: plans your side didn't run since the last match fade a little
pub fn fade(c: &mut Career, used: &[String]) {
    let me = c.clan.id.clone();
    for p in c.players.iter_mut().filter(|p| p.clan == me) {
        let plans: Vec<String> = p.extra.get("knows").and_then(|k| k.as_object()).map(|o| o.keys().cloned().collect()).unwrap_or_default();
        for plan in plans {
            if used.contains(&plan) {
                continue;
            }
            let v = level(p, &plan).saturating_sub(2).max(FLOOR);
            set_level(p, &plan, v);
        }
    }
}

/// The plans your side ran since the last match night (this one included)
pub fn used_this_week(c: &Career, n: &Night) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    let i = c.nights.iter().position(|x| x.id == n.id).unwrap_or(0);
    // (back to the match before this one)
    for x in c.nights[..=i].iter().rev() {
        if x.id != n.id && x.kind == "match" {
            break;
        }
        if let Some(o) = &x.result {
            for p in rounds_by_plan(o).into_keys() {
                if !used.contains(&p) {
                    used.push(p);
                }
            }
        }
    }
    used
}

/// The night's knows file: every player of both fives with every plan of their clan's book
pub fn file_text(c: &Career, home: &[&super::save::Player], away: &[&super::save::Player], home_plans: &[String], away_plans: &[String]) -> String {
    let mut out = String::from("// Written by Loner-Strike for a Career night: how well each player knows each plan (0-100)\n");
    let clean = |s: &str| s.chars().filter(|ch| !matches!(ch, '\t' | '\n' | '\r')).collect::<String>();
    for (five, plans, ours) in [(home, home_plans, true), (away, away_plans, false)] {
        for p in five {
            for plan in plans {
                let v = if ours && p.clan == c.clan.id { level(p, plan) } else { THEIRS };
                out.push_str(&format!("{}\t{}\t{}\n", clean(&super::clan::game_name(c, p)), clean(plan), v));
            }
        }
    }
    out
}

/// Tonight's practice record per plan of yours: rounds, won, meetings made and missed, throws and
/// misses (gm_scrim's "rec" on each round)
pub fn record(o: &Outcome) -> Vec<Value> {
    let mut m: BTreeMap<String, [u32; 6]> = BTreeMap::new();
    for r in &o.log {
        let Some(p) = your_plan(r) else { continue };
        let e = m.entry(p.to_string()).or_insert([0; 6]);
        e[0] += 1;
        e[1] += (r.w == 0) as u32;
        for k in 0..4 {
            e[2 + k] += r.rec.get(k).copied().unwrap_or(0) as u32;
        }
    }
    m.into_iter().map(|(plan, v)| json!({"plan": plan, "rounds": v[0], "won": v[1], "met": v[2], "missed": v[3], "throws": v[4], "badThrows": v[5]})).collect()
}

/// A clan you scrimmed or played learns where your T rounds go (CAREER-PLAN.md 2.8: scrims leak):
/// half as much as someone you kicked, fading the same way (kick.rs knows)
pub fn leak(c: &mut Career, n: &Night, o: &Outcome) {
    let (mut a, mut b) = (0u32, 0u32);
    for r in &o.log {
        let Some(p) = your_plan(r) else { continue };
        let yours_t = matches!((r.w, r.side.as_str()), (0, "T") | (1, "CT"));
        if !yours_t {
            continue;
        }
        match super::scouting::site_of(p) {
            "A" => a += 1,
            "B" => b += 1,
            _ => {}
        }
    }
    if a + b < 4 {
        return;
    }
    let done = c.nights.iter().filter(|x| x.state == "done").count();
    if let Some(clan) = c.others.iter_mut().find(|x| x.id == n.vs) {
        clan.extra.insert("leak".into(), json!({"site": if b > a { 1 } else { 0 }, "done": done}));
    }
}

/// The sparring styles a practice match can ask for ("rival": as your rival plays)
pub const STYLES: &[&str] = &["rush", "awp", "slow", "fakes", "plain", "rival"];

/// A practice night, first in the calendar: a dry run (your five walk your plans, the other side
/// stands still) or a practice match against the sparring clan playing a style
pub fn practice_night(c: &mut Career, what: &str, style: &str) -> Result<String, String> {
    if c.nights.iter().any(|n| (n.kind == "dryrun" || n.extra.get("practice").is_some()) && n.state != "done") {
        return Err(crate::i18n::Msg::new("career.onePractice", "Play the practice night that's on first.").en());
    }
    if what != "dryrun" && what != "spar" {
        return Err(crate::i18n::Msg::new("career.badPractice", "That isn't a kind of practice.").en());
    }
    if what == "spar" && !STYLES.contains(&style) {
        return Err(crate::i18n::Msg::new("career.badStyle", "That isn't a style to practice against.").en());
    }
    let at = c.nights.iter().position(|n| n.state != "done").unwrap_or(c.nights.len());
    // (the map of the next match night: practice for it)
    let map = c.nights.iter().skip(at).find(|n| n.kind == "match").or(c.nights.get(at)).map(|n| n.map.clone()).unwrap_or_else(|| "de_dust2".into());
    let count = c.nights.iter().filter(|n| n.id.starts_with("prac_")).count() + 1;
    let id = format!("prac_{count}");
    let sparring = super::world::SPARRING.id.to_string();
    let mut n = if what == "dryrun" {
        Night { id: id.clone(), kind: "dryrun".into(), vs: sparring, map, maxrounds: 8, playall: true, state: "next".into(), ..Default::default() }
    } else {
        Night { id: id.clone(), kind: "scrim".into(), vs: sparring, map, maxrounds: 12, playall: true, state: "next".into(), ..Default::default() }
    };
    n.extra.insert("practice".into(), json!(what));
    if what == "spar" {
        n.extra.insert("style".into(), json!(style));
    }
    c.nights.insert(at, n);
    Ok(id)
}

/// The most plans a practice night drills
pub const DRILL_MAX: usize = 8;

/// The plans a practice night drills (the Practice tab's ticks): only those of your book's plans
/// are called that night, on each side that has one of them (playbook::drill). Names your clan
/// hasn't got are dropped by the book; empty: the whole book as usual.
pub fn set_drill(c: &mut Career, night: &str, drill: &[String]) {
    let mut names: Vec<String> = Vec::new();
    for d in drill.iter().map(|d| d.trim()).filter(|d| !d.is_empty() && d.len() <= 40) {
        if !names.iter().any(|x| x == d) && names.len() < DRILL_MAX {
            names.push(d.to_string());
        }
    }
    if let Some(n) = c.night_mut(night) {
        if names.is_empty() {
            n.extra.remove("drill");
        } else {
            n.extra.insert("drill".into(), json!(names));
        }
    }
}

/// A night's drilled plans (set_drill)
pub fn drill_of(n: &Night) -> Vec<String> {
    n.extra.get("drill").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

/// The career as a practice night's files see it: the sparring clan playing the asked style, and
/// your clan carrying the night's drilled plans (plan_files reads them from the clan's "drill")
pub fn styled(c: &Career, n: &Night) -> Option<Career> {
    let drill = drill_of(n);
    let Some(style) = n.extra.get("style").and_then(|v| v.as_str()) else {
        if drill.is_empty() {
            return None;
        }
        let mut c2 = c.clone();
        c2.clan.extra.insert("drill".into(), json!(drill));
        return Some(c2);
    };
    let style = if style == "rival" {
        let rival = c.league.as_ref().map(|s| s.rival.clone()).unwrap_or_default();
        let extra = c.others.iter().find(|o| o.id == rival).map(|o| o.extra.clone()).unwrap_or_default();
        super::playbook::style_of(&rival, &extra)
    } else {
        style.to_string()
    };
    let mut c2 = c.clone();
    if let Some(o) = c2.others.iter_mut().find(|o| o.id == n.vs) {
        o.extra.insert("style".into(), json!(style));
    }
    if !drill.is_empty() {
        c2.clan.extra.insert("drill".into(), json!(drill));
    }
    Some(c2)
}

/// After a dry run: what was walked, in #clan (no score, nobody's form)
pub fn after_dry_run(c: &mut Career, n: &Night, o: &Outcome) {
    let rec = record(o);
    let plans = rec.len();
    let (met, missed, throws, bad) = rec.iter().fold((0, 0, 0, 0), |a, r| {
        (a.0 + r["met"].as_u64().unwrap_or(0), a.1 + r["missed"].as_u64().unwrap_or(0), a.2 + r["throws"].as_u64().unwrap_or(0), a.3 + r["badThrows"].as_u64().unwrap_or(0))
    });
    let lead = super::story::voice(c, "celery", "lead");
    super::story::say(c, "#clan", &lead, "practice.irc.dryRun", json!({"plans": plans, "met": met, "meets": met + missed, "throws": throws.saturating_sub(bad), "thrown": throws}), &n.id);
}

/// For the page: each of your players' levels on the plans your clan has run
pub fn view(c: &Career) -> Value {
    let me = c.clan.id.clone();
    let mut plans: Vec<String> = Vec::new();
    for p in c.players.iter().filter(|p| p.clan == me) {
        for k in p.extra.get("knows").and_then(|k| k.as_object()).map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default() {
            if !plans.contains(&k) {
                plans.push(k);
            }
        }
    }
    plans.sort();
    let rows: Vec<Value> = c.players.iter().filter(|p| p.clan == me).map(|p| json!({"id": p.id, "name": p.name, "levels": plans.iter().map(|pl| level(p, pl)).collect::<Vec<_>>()})).collect();
    json!({"plans": plans, "rows": rows, "start": START, "sides": sides(c)})
}

/// The side each of your plans was run on ("T" or "CT"), from your nights' rounds
pub fn sides(c: &Career) -> BTreeMap<String, &'static str> {
    let mut m = BTreeMap::new();
    for o in c.nights.iter().filter_map(|n| n.result.as_ref()) {
        for r in &o.log {
            let yours = match (r.w, r.side.as_str()) {
                (0, s) => s,
                (1, "T") => "CT",
                (1, _) => "T",
                _ => continue,
            };
            if let Some(p) = your_plan(r) {
                m.entry(p.to_string()).or_insert(if yours == "T" { "T" } else { "CT" });
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::super::save::Line;
    use super::*;

    fn night(kind: &str) -> Night {
        Night { id: "s2".into(), kind: kind.into(), ..Default::default() }
    }

    fn out() -> Outcome {
        let r = |w: i8, side: &str, t: &str, ct: &str| Round { w, side: side.into(), plans: vec![t.into(), ct.into()], rec: vec![1, 1, 2, 1], ..Default::default() };
        Outcome {
            // you on T: won two Rush B rounds, lost one Split A round (they won on CT)
            log: vec![r(0, "T", "Rush B", "3-1-1 A"), r(0, "T", "Rush B", "3-1-1 A"), r(1, "CT", "Split A", "2-2-1 B")],
            teams: [vec![Line { id: "celery".into(), ..Default::default() }, Line { id: "you".into(), ..Default::default() }], vec![]],
            ..Default::default()
        }
    }

    #[test]
    fn practice_teaches_what_was_run() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        let o = out();
        assert_eq!(rounds_by_plan(&o).get("Rush B"), Some(&2));
        assert_eq!(rounds_by_plan(&o).get("Split A"), Some(&1));
        after_night(&mut c, &night("scrim"), &o);
        let p = c.player("celery").unwrap();
        assert_eq!(level(p, "Rush B"), START + 10);
        assert_eq!(level(p, "Split A"), START + 5);
        assert_eq!(level(c.player("leek").unwrap(), "Rush B"), START, "only who played");
        after_night(&mut c, &night("dryrun"), &o);
        assert_eq!(level(c.player("celery").unwrap(), "Rush B"), START + 22);
        assert!(after_night(&mut c, &night("tryout"), &o).is_empty());
    }

    #[test]
    fn unused_plans_fade_but_not_below_the_floor() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        set_level(c.player_mut("celery").unwrap(), "Rush B", 60);
        set_level(c.player_mut("celery").unwrap(), "Default", 21);
        fade(&mut c, &["Default".to_string()]);
        assert_eq!(level(c.player("celery").unwrap(), "Rush B"), 58);
        assert_eq!(level(c.player("celery").unwrap(), "Default"), 21, "used");
        for _ in 0..30 {
            fade(&mut c, &[]);
        }
        assert_eq!(level(c.player("celery").unwrap(), "Rush B"), FLOOR);
    }

    #[test]
    fn the_file_and_the_record() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        set_level(c.player_mut("celery").unwrap(), "Rush B", 80);
        let celery = c.player("celery").unwrap().clone();
        let them = c.players.iter().find(|p| p.clan == "ns").unwrap().clone();
        let text = file_text(&c, &[&celery], &[&them], &["Rush B".into(), "Split A".into()], &["3-1-1 A".into()]);
        assert!(text.contains("Celery\tRush B\t80\n"));
        assert!(text.contains(&format!("Celery\tSplit A\t{START}\n")));
        assert!(text.contains(&format!("{}\t3-1-1 A\t{THEIRS}\n", them.name)));
        let rec = record(&out());
        let rush = rec.iter().find(|r| r["plan"] == "Rush B").unwrap();
        assert_eq!((rush["rounds"].as_u64(), rush["won"].as_u64(), rush["met"].as_u64(), rush["throws"].as_u64()), (Some(2), Some(2), Some(2), Some(4)));
    }

    #[test]
    fn drills_and_sides() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        let id = practice_night(&mut c, "dryrun", "").unwrap();
        set_drill(&mut c, &id, &["Rush B".into(), " ".into(), "Rush B".into(), "Split A".into()]);
        let n = c.night(&id).unwrap().clone();
        assert_eq!(drill_of(&n), vec!["Rush B".to_string(), "Split A".to_string()]);
        // a dry run has no style: the drill alone makes the night's career
        let st = styled(&c, &n).unwrap();
        assert_eq!(st.clan.extra["drill"], json!(["Rush B", "Split A"]));
        set_drill(&mut c, &id, &[]);
        assert!(styled(&c, &c.night(&id).unwrap().clone()).is_none());
        // the sides: you on T ran Rush B; they won on CT against your Split A (T)
        c.nights[0].result = Some(out());
        let s = sides(&c);
        assert_eq!((s.get("Rush B").copied(), s.get("Split A").copied()), (Some("T"), Some("T")));
        assert_eq!(s.get("3-1-1 A"), None, "their plans aren't yours");
    }

    #[test]
    fn practice_nights_go_first_one_at_a_time() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        let id = practice_night(&mut c, "dryrun", "").unwrap();
        assert_eq!(c.next_night().unwrap().id, id);
        assert_eq!(c.next_night().unwrap().kind, "dryrun");
        assert!(practice_night(&mut c, "spar", "rush").is_err(), "one at a time");
        c.night_mut(&id).unwrap().state = "done".into();
        let id2 = practice_night(&mut c, "spar", "rival").unwrap();
        let n = c.night(&id2).unwrap().clone();
        assert_eq!((n.kind.as_str(), n.maxrounds), ("scrim", 12));
        // the sparring clan plays as your rival (Night Shift: AWP-heavy) that night
        let st = styled(&c, &n).unwrap();
        assert_eq!(st.others.iter().find(|o| o.id == n.vs).unwrap().extra["style"], "awp");
        assert!(styled(&c, &c.nights[0].clone()).is_none(), "no style asked: as it is");
        assert!(practice_night(&mut c, "spar", "nonsense").is_err());
    }
}
