//! Real life (CAREER-PLAN.md additions, item 5): exams, a new job, a girlfriend, parents taking the
//! PC, moving house. People miss nights; you hear about it a week ahead and plan around it.
//!
//! - **Rare and short**: a Normal chance of `PCT` a match week for the whole clan, one or two weeks
//!   at most, never inside another bad thing's cooldown (events.rs), and "Real life" can be off.
//! - **Telegraphed**: it starts the week after it's told.
//! - **One question, a sensible default**: "take the time" (he feels better about you) or "can't
//!   you play the match anyway?" (he misses only scrims, -1 morale). Unanswered: take the time.
//! - **Who plays**: someone away is left out of the lineup (night::lineup) and the bench plays; with
//!   nobody on the bench you play a man short, as clans did.
//!
//! State: player extra "away" {why, from, to, all} (from/to: events::abs_week).

use super::save::{Career, Player};
use serde_json::{json, Value};

pub const PCT: u32 = 9;
pub const WHYS: &[&str] = &["exams", "job", "girlfriend", "parents", "moving"];

/// Who may have which: exams up to 22, parents up to 18, a job from 18, the rest anyone
fn fits(p: &Player, why: &str) -> bool {
    match why {
        "exams" => p.age <= 22,
        "parents" => p.age <= 18,
        "job" => p.age >= 18,
        _ => true,
    }
}

fn away_of(p: &Player) -> Option<(String, u32, u32, bool)> {
    let a = p.extra.get("away")?;
    Some((a["why"].as_str()?.to_string(), a["from"].as_u64()? as u32, a["to"].as_u64()? as u32, a["all"].as_bool().unwrap_or(true)))
}

/// Whether a player is away for a night of this kind now
pub fn away(c: &Career, p: &Player, kind: &str) -> bool {
    let w = super::events::abs_week(c);
    away_of(p).is_some_and(|(_, from, to, all)| w >= from && w <= to && (all || kind != "match" && kind != "cup" && kind != "lan"))
}

/// A match week: maybe someone tells you about next week. Returns the player and why.
pub fn maybe(c: &mut Career, night: &str) -> Option<(String, String)> {
    if !super::events::bad_ok(c) || !super::events::happens(c, "life", "life", PCT) {
        return None;
    }
    let me = c.clan.id.clone();
    let w = super::events::abs_week(c);
    // (people have real lives already: real life is for bots only, co-op)
    let mut ours: Vec<&Player> = c.players.iter().filter(|p| p.clan == me && !super::coop::is_human(p) && p.extra.get("away").is_none_or(|_| away_of(p).is_some_and(|a| a.2 < w))).collect();
    if ours.is_empty() {
        return None;
    }
    ours.sort_by_key(|p| super::events::roll(c, &format!("lifewho/{}", p.id)));
    let p = ours[0];
    let fit: Vec<&str> = WHYS.iter().copied().filter(|why| fits(p, why)).collect();
    let why = fit[super::events::roll(c, "lifewhy") as usize % fit.len()].to_string();
    let weeks = match why.as_str() {
        "exams" | "girlfriend" => 2,
        _ => 1,
    };
    // (a girlfriend or a new job: only the scrims; the rest: everything)
    let all = !matches!(why.as_str(), "girlfriend" | "job");
    let id = p.id.clone();
    if let Some(p) = c.player_mut(&id) {
        p.extra.insert("away".into(), json!({"why": why, "from": w + 1, "to": w + weeks, "all": all}));
    }
    super::events::bad(c);
    let _ = night;
    Some((id, why))
}

/// The answer: 0 take the time (default), 1 play the matches anyway (misses only scrims, -1 morale)
pub fn answered(c: &mut Career, who: &str, choice: usize) {
    if choice == 1 {
        if let Some(p) = c.player_mut(who) {
            if let Some(a) = p.extra.get_mut("away") {
                a["all"] = json!(false);
            }
        }
    }
}

/// For the page: who's away when
pub fn view(c: &Career) -> Value {
    let me = &c.clan.id;
    let w = super::events::abs_week(c);
    let list: Vec<Value> = c.players.iter().filter(|p| &p.clan == me).filter_map(|p| away_of(p).filter(|a| a.2 >= w).map(|(why, from, to, all)| json!({"id": p.id, "why": why, "inWeeks": from.saturating_sub(w), "weeks": to + 1 - from, "now": w >= from, "all": all}))).collect();
    json!({"away": list})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn someone_is_away_next_week_and_misses_nights() {
        let mut c = crate::career::new_career("life1", "cstrike", 1);
        c.extra.insert("living".into(), json!({"freq": "lots", "world": "full"}));
        let mut got = None;
        for wk in 1..120 {
            c.week = wk;
            if let Some(x) = maybe(&mut c, "m") {
                got = Some(x);
                break;
            }
        }
        let (who, why) = got.expect("real life happens sometime");
        assert!(WHYS.contains(&why.as_str()));
        let p = c.player(&who).unwrap().clone();
        // told a week ahead: not away yet
        assert!(!away(&c, &p, "scrim"));
        c.week += 1;
        assert!(away(&c, &p, "scrim"));
        // never two bad things in a row
        assert!(maybe(&mut c, "m").is_none());
        // play the matches anyway
        answered(&mut c, &who, 1);
        let p = c.player(&who).unwrap().clone();
        assert!(away(&c, &p, "scrim") && !away(&c, &p, "match"));
        c.week += 3;
        assert!(!away(&c, &p, "scrim"));
        // turned off: never
        c.extra.insert("living".into(), json!({"freq": "lots", "off": ["life"]}));
        for wk in 1..200 {
            c.week = 200 + wk;
            assert!(maybe(&mut c, "m").is_none());
        }
    }
}
