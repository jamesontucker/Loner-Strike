//! Burnout and rest nights (CAREER-PLAN.md additions, item 7): a gentle nudge, not homework.
//!
//! - **Tired** (player extra "tired", 0-100): a scrim adds the most, a match night some, a practice
//!   night or a #pickup game a little (a good monitor slows it: gear.rs). A night sat out takes a
//!   little off. Your own player never gets tired.
//! - **The dip**: from 50 a small one (aim -1.5%, nerve -3%), from 75 ("worn out") a bit more
//!   (aim -4%, nerve -6%), on top of form and morale (people::tonight_stats).
//! - **Rest nights** (night kind "rest", one before each week's scrim from week 2): everyone loses a
//!   third and more. **Own pace: never a wait.** A rest night is passed with one click, or passes
//!   by itself when you start a later night. **Real time**: it passes on the clock, a day after
//!   the night before it (or when the next match night opens), or when you start a later night.
//! - **Rest instead**: the next scrim becomes a rest night. Nobody grumbles when someone is worn
//!   out; otherwise the keenest grumbles a little, as with turning a scrim down.

use super::save::{Career, Night, Outcome, Player};
use serde_json::{json, Value};

pub const KIND: &str = "rest";
pub const TIRED_AT: i64 = 50;
pub const WORN_AT: i64 = 75;
/// What a rest night takes off everyone
pub const REST: i64 = 35;
/// What a night sat out takes off
pub const SAT_OUT: i64 = 8;

/// How tiring a night is for those who played it
pub fn load(kind: &str) -> i64 {
    match kind {
        "scrim" => 16,
        "match" | "cup" | "lan" => 10,
        "practice" | "dryrun" => 6,
        "pickup" => 6,
        _ => 0,
    }
}

pub fn tired(p: &Player) -> i64 {
    p.extra.get("tired").and_then(|v| v.as_i64()).unwrap_or(0).clamp(0, 100)
}

fn set_tired(p: &mut Player, v: i64) {
    let v = v.clamp(0, 100);
    if v == 0 {
        p.extra.remove("tired");
    } else {
        p.extra.insert("tired".into(), json!(v));
    }
}

/// "fresh", "tired" or "worn" (the page's word)
pub fn word(p: &Player) -> &'static str {
    match tired(p) {
        t if t >= WORN_AT => "worn",
        t if t >= TIRED_AT => "tired",
        _ => "fresh",
    }
}

/// Tonight's dip from tiredness: (aim share, nerve share), both <= 0
pub fn dip(p: &Player) -> (f32, f32) {
    match tired(p) {
        t if t >= WORN_AT => (-0.04, -0.06),
        t if t >= TIRED_AT => (-0.015, -0.03),
        _ => (0.0, 0.0),
    }
}

/// Adds tiredness to one player (gear softens it); not for you
pub fn add(c: &mut Career, id: &str, amount: i64) {
    // (burnout is for bots: people get tired for real, co-op)
    if id == "you" || c.player(id).is_some_and(super::coop::is_human) {
        return;
    }
    let soft = super::gear::softens(c, id);
    if let Some(p) = c.player_mut(id) {
        let a = if amount > 0 { amount * (100 - soft) / 100 } else { amount };
        let t = tired(p);
        set_tired(p, t + a);
    }
}

/// After one of your nights: who played it gets tired, your others who sat it out rest a little
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) {
    let kind = if n.extra.get("practice").is_some() { "practice" } else { n.kind.as_str() };
    let l = load(kind);
    if l == 0 {
        return;
    }
    let played: Vec<String> = o.teams[0].iter().map(|x| x.id.clone()).filter(|i| !i.is_empty() && i != "you").collect();
    let me = c.clan.id.clone();
    let mine: Vec<String> = c.players.iter().filter(|p| p.clan == me).map(|p| p.id.clone()).collect();
    for id in mine {
        if played.contains(&id) {
            add(c, &id, l);
        } else {
            add(c, &id, -SAT_OUT);
        }
    }
}

/// Everyone of yours rests
pub fn rest_all(c: &mut Career, by: i64) {
    let me = c.clan.id.clone();
    for p in c.players.iter_mut().filter(|p| p.clan == me) {
        let t = tired(p);
        set_tired(p, t - by);
    }
}

/// A rest night passed: done, everyone rests
pub fn pass(c: &mut Career, id: &str) -> bool {
    let Some(n) = c.night_mut(id).filter(|n| n.kind == KIND && n.state != "done") else { return false };
    n.state = "done".into();
    n.how = "rested".into();
    rest_all(c, REST);
    true
}

/// Starting `night`: every rest night before it passes by itself, on Real time too (K-10: there
/// it waited for the clock, so the week's scrim couldn't start the evening after a match, and with
/// two match nights in a row every scrim fell through). Returns how many passed.
pub fn pass_before(c: &mut Career, night: &str) -> usize {
    let ids: Vec<String> = c.nights.iter().take_while(|n| n.id != night).filter(|n| n.kind == KIND && n.state != "done").map(|n| n.id.clone()).collect();
    if c.night(night).is_none() {
        return 0;
    }
    ids.iter().filter(|id| pass(c, id)).count()
}

/// The next night is a rest night: pass it (the Rest button). Own pace only.
pub fn rest_now(c: &mut Career) -> Result<String, String> {
    if super::pace::realtime(c) {
        return Err(crate::i18n::Msg::new("career.restClock", "In Real time a rest night passes on the clock.").en());
    }
    let n = c.next_night().filter(|n| n.kind == KIND).map(|n| n.id.clone()).ok_or_else(|| crate::i18n::Msg::new("career.noRest", "The next night isn't a rest night.").en())?;
    pass(c, &n);
    Ok(n)
}

/// Real time: whether a rest night passes now (a day after the night before it was played, or
/// once the next match night has opened)
pub fn passes_now(c: &Career, n: &Night, now: u64) -> bool {
    let before = c.nights.iter().take_while(|x| x.id != n.id).filter(|x| x.state == "done").filter_map(|x| super::pace::at(x).or(Some(x.started).filter(|s| *s > 0))).max();
    let next_open = c.nights.iter().skip_while(|x| x.id != n.id).find(|x| super::pace::scheduled_kind(x)).and_then(super::pace::at).map(|a| a.saturating_sub(super::pace::OPEN_EARLY));
    before.is_some_and(|b| now >= b + 86400) || next_open.is_some_and(|o| now >= o) || before.is_none() && next_open.is_none()
}

/// "Rest instead": the next scrim becomes a rest night. Nobody minds when someone of yours is
/// worn out; otherwise the keenest on practice grumbles (-1 morale).
pub fn rest_instead(c: &mut Career, night: &str) -> Result<(), String> {
    let next = c.next_night().map(|n| n.id.clone());
    let n = c.night(night).cloned().ok_or_else(|| crate::i18n::Msg::new("career.notTonight", "That night isn't the next one.").en())?;
    let first_scrim = c.nights.iter().find(|x| x.state != "done" && x.kind != KIND).map(|x| x.id.clone());
    if n.kind != "scrim" || n.state != "next" || (next.as_deref() != Some(night) && first_scrim.as_deref() != Some(night)) {
        return Err(crate::i18n::Msg::new("career.cantRest", "Only the next scrim can become a rest night.").en());
    }
    let me = c.clan.id.clone();
    let someone_worn = c.players.iter().any(|p| p.clan == me && tired(p) >= WORN_AT);
    if let Some(x) = c.night_mut(night) {
        x.kind = KIND.into();
        x.extra.insert("wasScrim".into(), json!(x.vs.clone()));
        x.vs.clear();
    }
    if !someone_worn {
        if let Some(p) = c.players.iter_mut().filter(|p| p.clan == me && !p.bench).max_by_key(|p| p.stats.teamwork) {
            p.morale = (p.morale - 1).clamp(-5, 5);
            let id = p.id.clone();
            super::story::say(c, "#clan", &id, "more.irc.restInsteadGrumble", json!({}), night);
        }
    } else {
        let who = super::story::voice(c, "celery", "lead");
        super::story::say(c, "#clan", &who, "more.irc.restInsteadThanks", json!({}), night);
    }
    Ok(())
}

/// A rest night for week `week` (before its scrim)
pub fn night_for(week: u32) -> Night {
    Night { id: format!("r{week}"), kind: KIND.into(), state: "next".into(), ..Default::default() }
}

/// For the page: everyone's tiredness, and who should rest
pub fn view(c: &Career) -> Value {
    let me = &c.clan.id;
    let ps: Vec<Value> = c.players.iter().filter(|p| &p.clan == me).map(|p| json!({"id": p.id, "tired": tired(p), "word": word(p)})).collect();
    let hint: Vec<&str> = c.players.iter().filter(|p| &p.clan == me && tired(p) >= WORN_AT).map(|p| p.id.as_str()).collect();
    json!({"players": ps, "restHint": hint, "tiredAt": TIRED_AT, "wornAt": WORN_AT, "clock": super::pace::realtime(c)})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::save::Line;

    fn career() -> Career {
        let mut c = crate::career::new_career("rest1", "cstrike", 1);
        c.nights.clear();
        c
    }

    fn played(ids: &[&str]) -> Outcome {
        let mut o = Outcome::default();
        o.teams[0] = ids.iter().map(|i| Line { id: i.to_string(), name: i.to_string(), ..Default::default() }).collect();
        o
    }

    #[test]
    fn tired_from_scrims_rested_by_rest_nights() {
        let mut c = career();
        let ids: Vec<String> = c.players.iter().filter(|p| p.clan == c.clan.id).map(|p| p.id.clone()).collect();
        let a = ids[0].clone();
        let scrim = Night { id: "s2".into(), kind: "scrim".into(), ..Default::default() };
        for _ in 0..4 {
            after_night(&mut c, &scrim, &played(&[&a, "you"]));
        }
        let p = c.player(&a).unwrap();
        assert_eq!(tired(p), 64);
        assert_eq!(word(p), "tired");
        assert!(dip(p).0 < 0.0);
        // the one who sat out stays fresh
        assert_eq!(tired(c.player(&ids[1]).unwrap()), 0);
        // own pace: starting a later night passes the rest nights before it at once
        c.nights = vec![night_for(2), Night { id: "s2".into(), kind: "scrim".into(), state: "next".into(), ..Default::default() }];
        assert_eq!(pass_before(&mut c, "s2"), 1);
        assert_eq!(tired(c.player(&a).unwrap()), 29);
        assert_eq!(c.next_night().unwrap().id, "s2");
        // the Rest button
        c.nights.insert(0, night_for(3));
        assert_eq!(rest_now(&mut c).unwrap(), "r3");
        assert!(rest_now(&mut c).is_err());
    }

    #[test]
    fn real_time_rest_runs_on_the_clock_and_rest_instead() {
        let mut c = career();
        c.pace = "realtime".into();
        c.nights = vec![night_for(2), Night { id: "s2".into(), kind: "scrim".into(), vs: "sr".into(), state: "next".into(), ..Default::default() }];
        assert!(rest_now(&mut c).is_err(), "no Rest button on the clock");
        // (K-10: starting the scrim passes it on Real time too, or the scrim couldn't start)
        let mut s = c.clone();
        assert_eq!(pass_before(&mut s, "s2"), 1);
        assert_eq!(s.next_night().unwrap().id, "s2");
        c.pace = "own".into();
        // rest instead: the scrim becomes a rest night; nobody worn out, so someone grumbles
        rest::pass(&mut c, "r2");
        let before: i32 = c.players.iter().map(|p| p.morale as i32).sum();
        rest_instead(&mut c, "s2").unwrap();
        assert_eq!(c.night("s2").unwrap().kind, KIND);
        let after: i32 = c.players.iter().map(|p| p.morale as i32).sum();
        assert_eq!(after, before - 1);
    }
    use crate::career::rest;
}
