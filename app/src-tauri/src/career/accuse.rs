//! Cheating claims and demo reviews (CAREER-PLAN.md additions, item 3): rare, quick, and a false
//! claim helps you.
//!
//! - **When**: after a match you won with a huge night from one of yours (rating 1.6+, 22+ kills),
//!   or an unknown custom player far above the league (budget.rs), the other clan may claim he
//!   cheats. Rare (Normal 25% of such nights), "Cheating claims" can be off, never inside another
//!   bad thing's cooldown. A forum thread and a news line go up.
//! - **Your answer** (one click, default: send the demo when the night was recorded): send the
//!   demo, or ignore it. Nobody in Career cheats; the review only weighs proof and reputation.
//! - **Verdict** the next match week: with a demo, cleared (+8 reputation; the accuser warned, the
//!   rivalry heats); without, "not proven" (+1: a false claim still helps you, people take your side). Guilty only for
//!   a custom player far over the league's level with no demo sent (budget.rs's suspicion).
//! - **You can claim too** (an action, not an event): against a clan you lost to; with nothing
//!   found it backfires (-6).
//!
//! State: career extra "claim" {who, name, by, night, week, sent, state, verdict}, "claims" [past].

use super::save::{Career, Night, Outcome};
use serde_json::{json, Value};

pub const PCT: u32 = 25;

fn claim(c: &Career) -> Option<Value> {
    c.extra.get("claim").filter(|v| v.is_object()).cloned()
}

/// The open claim against one of yours (who), if any
pub fn open_against(c: &Career) -> Option<String> {
    claim(c).filter(|v| v["state"] == json!("open")).and_then(|v| v["who"].as_str().map(String::from))
}

/// After a won match: maybe the other clan claims your star cheats. Returns the accused's id.
pub fn maybe(c: &mut Career, n: &Night, o: &Outcome) -> Option<String> {
    if n.kind != "match" || o.score[0] <= o.score[1] || claim(c).is_some_and(|v| v["state"] == json!("open")) || !super::events::bad_ok(c) {
        return None;
    }
    let huge = o.teams[0].iter().filter(|l| l.id != "you" && !l.id.is_empty()).find(|l| (super::people::rating(l) >= 1.6 && l.k >= 22) || super::budget::suspicious(c, &l.id)).map(|l| (l.id.clone(), l.name.clone()))?;
    if !super::events::happens(c, "accuse", &format!("claim/{}", n.id), PCT) {
        return None;
    }
    let (who, name) = huge;
    let w = super::events::abs_week(c);
    c.extra.insert("claim".into(), json!({"who": who, "name": name, "by": n.vs, "night": n.id, "week": w, "sent": false, "state": "open"}));
    super::events::bad(c);
    let by = c.players.iter().filter(|p| p.clan == n.vs).max_by_key(|p| p.stats.aggression).map(|p| p.id.clone()).unwrap_or_default();
    let tag = c.clan.tag.clone();
    super::site::forum(c, &format!("claim{w}"), &by, "more.forum.claim.0", json!({"tag": tag, "name": name}));
    super::site::news(c, "more.news.claim", json!({"tag": tag, "name": name, "by": c.clan_name(&n.vs)}));
    super::rivalry::add(c, &n.vs, 10, "more.rivalry.why.claim");
    Some(who)
}

/// Whether the claimed night has a recording to send
pub fn has_demo(c: &Career) -> bool {
    claim(c).and_then(|v| v["night"].as_str().map(String::from)).and_then(|id| c.night(&id).and_then(|n| n.result.as_ref()).map(|o| o.recording.is_some())).unwrap_or(false)
}

/// The answer: 0 send the demo, 1 ignore it
pub fn answered(c: &mut Career, choice: usize) {
    let demo = has_demo(c);
    if let Some(v) = c.extra.get_mut("claim") {
        v["sent"] = json!(choice == 0 && demo);
    }
}

pub fn default_answer(c: &Career) -> usize {
    if has_demo(c) {
        0
    } else {
        1
    }
}

/// A match week: the admins decide an open claim from the week before
pub fn after_week(c: &mut Career) {
    let Some(v) = claim(c).filter(|v| v["state"] == json!("open")) else { return };
    if super::events::abs_week(c) <= v["week"].as_u64().unwrap_or(0) as u32 {
        return;
    }
    let who = v["who"].as_str().unwrap_or("").to_string();
    let by = v["by"].as_str().unwrap_or("").to_string();
    let sent = v["sent"].as_bool().unwrap_or(false);
    let verdict = if sent {
        "cleared"
    } else if super::budget::suspicious(c, &who) {
        "guilty"
    } else {
        "notProven"
    };
    match verdict {
        "cleared" => {
            super::rep::add(c, 8);
            super::rivalry::add(c, &by, 5, "");
            super::story::remember(c, &who, "more.memories.cleared", json!({}), 2, "");
        }
        "guilty" => {
            super::rep::add(c, -10);
            if let Some(p) = c.player_mut(&who) {
                p.bench = true;
                p.extra.insert("banned".into(), json!(true));
            }
        }
        _ => super::rep::add(c, 1),
    }
    let name = v["name"].as_str().unwrap_or("").to_string();
    super::site::forum(c, &format!("claim{}", v["week"]), "admin", &format!("more.forum.verdict.{verdict}"), json!({"name": name}));
    super::site::news(c, &format!("more.news.verdict.{verdict}"), json!({"name": name, "tag": c.clan.tag}));
    let mut done = v.clone();
    done["state"] = json!("decided");
    done["verdict"] = json!(verdict);
    c.extra.insert("claim".into(), done.clone());
    let past = c.extra.entry("claims").or_insert_with(|| json!([]));
    if let Some(a) = past.as_array_mut() {
        a.push(done);
    }
}

/// You claim a clan cheats (after losing to it). Nobody cheats, so it backfires (-6) and heats the
/// rivalry. Once a season.
pub fn claim_them(c: &mut Career, clan: &str) -> Result<(), String> {
    let lost = c.nights.iter().rev().filter(|n| n.state == "done" && n.kind == "match").find(|n| n.vs == clan).and_then(|n| n.result.as_ref()).is_some_and(|o| o.score[0] < o.score[1]);
    if !lost {
        return Err(crate::i18n::Msg::new("career.claimNoLoss", "You can only claim against a clan that beat you.").en());
    }
    let stamp = format!("{}-{}", c.season, c.year);
    if c.extra.get("claimedThem").and_then(|v| v.as_str()) == Some(stamp.as_str()) {
        return Err(crate::i18n::Msg::new("career.claimOnce", "One claim a season.").en());
    }
    c.extra.insert("claimedThem".into(), json!(stamp));
    super::rep::add(c, -6);
    super::rivalry::add(c, clan, 12, "more.rivalry.why.yourClaim");
    let tag = c.clan.tag.clone();
    super::site::forum(c, &format!("yours{}", super::events::abs_week(c)), "you", "more.forum.yourClaim.0", json!({"tag": tag, "them": c.clan_name(clan)}));
    super::site::forum(c, &format!("yours{}", super::events::abs_week(c)), "admin", "more.forum.verdict.backfired", json!({"tag": tag}));
    Ok(())
}

pub fn view(c: &Career) -> Value {
    json!({"claim": claim(c), "hasDemo": has_demo(c), "past": c.extra.get("claims").cloned().unwrap_or(json!([]))})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::save::Line;

    #[test]
    fn a_claim_is_answered_with_a_demo_and_cleared() {
        let mut c = crate::career::new_career("acc1", "cstrike", 1);
        c.extra.insert("events".into(), json!({"freq": "lots", "world": "full"}));
        let me = c.clan.id.clone();
        let star = c.players.iter().find(|p| p.clan == me).unwrap().clone();
        let vs = c.others.first().unwrap().id.clone();
        let mut o = Outcome { score: [16, 4], recording: Some("rec.dem".into()), ..Default::default() };
        o.teams[0] = vec![Line { id: star.id.clone(), name: star.name.clone(), k: 30, d: 8, dmg: 3600, rounds: 20, hs: 15, ..Default::default() }];
        let mut got = None;
        for i in 0..80 {
            let n = Night { id: format!("w{i}"), kind: "match".into(), vs: vs.clone(), state: "done".into(), result: Some(o.clone()), ..Default::default() };
            c.nights.push(n.clone());
            if let Some(w) = maybe(&mut c, &n, &o) {
                got = Some(w);
                break;
            }
            c.week += 1;
        }
        assert_eq!(got.as_deref(), Some(star.id.as_str()));
        assert!(open_against(&c).is_some() && has_demo(&c));
        assert_eq!(default_answer(&c), 0);
        answered(&mut c, 0);
        let r0 = super::super::rep::rep(&c);
        after_week(&mut c);
        assert!(open_against(&c).is_some(), "not the same week");
        c.week += 1;
        after_week(&mut c);
        assert_eq!(claim(&c).unwrap()["verdict"], json!("cleared"));
        assert_eq!(super::super::rep::rep(&c), r0 + 8);
        // your own claim backfires, once a season
        assert!(claim_them(&mut c, &vs).is_err(), "you didn't lose to them");
    }
}
