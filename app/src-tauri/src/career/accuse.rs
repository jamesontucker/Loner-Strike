//! Cheating claims and demo reviews (CAREER-PLAN.md additions, item 3): rare, quick, and a false
//! claim helps you.
//!
//! - **When**: after a match you won with a huge night from one of yours (rating 1.6+, 22+ kills),
//!   or an unknown custom player far above the league (budget.rs), the other clan may claim he
//!   cheats. Rare (Normal 25% of such nights), "Cheating claims" can be off, never inside another
//!   bad thing's cooldown. A forum thread and a news line go up.
//! - **Your answer** (one click, default: send the demo when the night was recorded): send the
//!   demo, or ignore it. Nobody in Career cheats; the review weighs the proof first, then a little
//!   your reputation and your sponsor's word.
//! - **Verdict** the next match week: with a demo, cleared (+8 reputation; the accuser warned, the
//!   rivalry heats); without, "not proven" (+1: a false claim still helps you, people take your
//!   side). Guilty only for a custom player far over the league's level with no demo sent
//!   (budget.rs's suspicion), and then not always (`guilty_pct`, review item 4): 80 in 100, +15
//!   Shady, -15 Respected, -25 Famous, -5 with a division sponsor behind you, kept within 50-95, so
//!   reputation weighs in but never decides it. Guilty: -10 reputation, and he's benched.
//! - **You can claim too** (an action, not an event): against a clan you lost to; with nothing
//!   found it backfires (-6).
//!
//! State: career extra "claim" {who, name, by, night, week, sent, state, verdict}, "claims" [past].

use super::save::{Career, Night, Outcome, Player};
use serde_json::{json, Value};

pub const PCT: u32 = 25;
/// A suspicious player with no demo sent: the chance in 100 of guilty, before reputation and a
/// sponsor (`guilty_pct`), and the bounds that keep either from deciding it
pub const GUILTY_BASE: i32 = 80;
pub const GUILTY_RANGE: (i32, i32) = (50, 95);

/// The chance in 100 that the admins find a suspicious player guilty when no demo was sent: the
/// clan's name weighs in (Shady +15, Respected -15, Famous -25) and so does a division sponsor
/// standing behind it (-5), never past 50 or 95
/// Banned for the rest of the season by a guilty verdict (review item 7): extra "banned" {season,
/// year} (an older save's `true` counts the same, till the season's turn). Nobody picks him for a
/// night, yours or his clan's if he moves (night.rs lineup, season.rs five), he can't be swapped
/// or asked in, and the ban clears at the season's turn (`new_season`, from ladder.rs)
pub fn banned(p: &Player) -> bool {
    p.extra.get("banned").is_some_and(|v| v.is_object() || v.as_bool() == Some(true))
}

/// The season's bans end with it
pub fn new_season(c: &mut Career) {
    for p in c.players.iter_mut() {
        p.extra.remove("banned");
    }
}

pub fn guilty_pct(c: &Career) -> u32 {
    let rep = match super::rep::word(c) {
        "shady" => 15,
        "respected" => -15,
        "famous" => -25,
        _ => 0,
    };
    let sponsor = if super::money::current_sponsor(c).is_some() { -5 } else { 0 };
    (GUILTY_BASE + rep + sponsor).clamp(GUILTY_RANGE.0, GUILTY_RANGE.1) as u32
}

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
    // (the proof first; without it, a suspicious player is likely found guilty, less so for a clan
    // with a good name and a sponsor behind it: guilty_pct)
    let verdict = if sent {
        "cleared"
    } else if super::budget::suspicious(c, &who) && super::events::roll(c, &format!("verdict/{}/{}", v["night"].as_str().unwrap_or(""), who)) % 100 < guilty_pct(c) {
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
            let (season, year) = (c.season.clone(), c.year);
            if let Some(p) = c.player_mut(&who) {
                p.bench = true;
                p.extra.insert("banned".into(), json!({"season": season, "year": year}));
            }
            // (his place in the five: the best of the bench who isn't banned, and a caller if he
            // called; tryouts.rs, role.rs)
            super::tryouts::fill_starters(c);
            super::role::mend_caller(c);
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
    // (guiltyPct: what the admins would decide without a demo for a player far over the league, so
    // the page can say how much your name counts; review item 4)
    json!({"claim": claim(c), "hasDemo": has_demo(c), "guiltyPct": guilty_pct(c), "past": c.extra.get("claims").cloned().unwrap_or(json!([]))})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::save::Line;

    /// Review item 4: without a demo, the verdict on a player far over the league weighs the
    /// clan's name and its sponsor, a modest weight kept within 50-95 in 100 (before: always guilty)
    #[test]
    fn reputation_and_a_sponsor_weigh_in_the_verdict() {
        let mut c = crate::career::new_career("acc2", "cstrike", 1);
        assert_eq!(guilty_pct(&c), 80, "Unknown, Open: no sponsor");
        c.extra.insert("rep".into(), json!(10));
        assert_eq!(guilty_pct(&c), 95, "Shady");
        c.extra.insert("rep".into(), json!(50));
        assert_eq!(guilty_pct(&c), 65, "Respected");
        c.extra.insert("rep".into(), json!(90));
        assert_eq!(guilty_pct(&c), 55, "Famous");
        c.league.as_mut().unwrap().division = "main".into();
        assert_eq!(guilty_pct(&c), 50, "Famous with a sponsor: the floor, never lower");
        // a custom player far over the cap, no demo sent: guilty or not proven, both happen
        let me = c.clan.id.clone();
        let id = c.players.iter().find(|p| p.clan == me).unwrap().id.clone();
        {
            let p = c.player_mut(&id).unwrap();
            p.stats.aim = 95;
            p.stats.reflexes = 95;
            p.stats.nerve = 90;
            p.stats.teamwork = 90;
            p.stats.utility = 90;
            p.extra.insert("custom".into(), json!(true));
        }
        assert!(super::super::budget::suspicious(&c, &id));
        let vs = c.others.first().unwrap().id.clone();
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..40 {
            c.extra.insert("rep".into(), json!(90));
            c.extra.insert("claim".into(), json!({"who": id, "name": "him", "by": vs, "night": format!("n{i}"), "week": 0, "sent": false, "state": "open"}));
            after_week(&mut c);
            seen.insert(claim(&c).unwrap()["verdict"].as_str().unwrap().to_string());
        }
        assert!(seen.contains("guilty") && seen.contains("notProven"), "{seen:?}");
        assert!(!seen.contains("cleared"), "no demo, never cleared");
    }

    /// Review item 7: a guilty verdict's ban holds (before: the flag was written and never read,
    /// and a swap or the next night's fill put him straight back): nobody picks him, he can't be
    /// swapped in, the five is full again, and the season's turn clears it; an older save's `true`
    /// counts the same
    #[test]
    fn a_ban_keeps_him_out_till_the_season_turns() {
        let mut c = crate::career::new_career("acc3", "cstrike", 1);
        let me = c.clan.id.clone();
        let id = c.players.iter().find(|p| p.clan == me && !p.bench).unwrap().id.clone();
        {
            let p = c.player_mut(&id).unwrap();
            p.stats.aim = 95;
            p.stats.reflexes = 95;
            p.stats.nerve = 90;
            p.stats.teamwork = 90;
            p.stats.utility = 90;
            p.extra.insert("custom".into(), json!(true));
        }
        let vs = c.others.first().unwrap().id.clone();
        for i in 0..60 {
            c.extra.insert("rep".into(), json!(10));
            c.extra.insert("claim".into(), json!({"who": id, "name": "him", "by": vs, "night": format!("n{i}"), "week": 0, "sent": false, "state": "open"}));
            after_week(&mut c);
            if claim(&c).unwrap()["verdict"] == "guilty" {
                break;
            }
        }
        assert_eq!(claim(&c).unwrap()["verdict"], "guilty");
        let p = c.player(&id).unwrap();
        assert!(banned(p) && p.bench);
        assert_eq!(p.extra["banned"], json!({"season": c.season, "year": c.year}));
        // the five is five again, without him
        assert_eq!(c.players.iter().filter(|p| p.clan == me && !p.bench).count(), super::super::tryouts::NEED);
        // no night picks him, not even a man short
        let night = c.nights.iter().find(|n| n.kind == "match" && n.state != "done").unwrap().clone();
        let lineup = super::super::night::lineup(&c, &night);
        assert!(!lineup[0].iter().any(|p| p.id == id), "not in the night's lineup");
        assert!(!super::super::season::five(&c, &me).iter().any(|p| p.id == id), "not in the quick model's five");
        for p in c.players.iter_mut().filter(|p| p.clan == me && p.id != id) {
            p.bench = true;
        }
        assert!(super::super::night::lineup(&c, &night)[0].iter().all(|p| p.id != id), "a man short rather than him");
        super::super::tryouts::fill_starters(&mut c);
        assert!(c.player(&id).unwrap().bench, "the bench fill skips him");
        let starter = c.players.iter().find(|p| p.clan == me && !p.bench).unwrap().id.clone();
        let err = super::super::lineup::swap(&mut c, &starter, &id).unwrap_err();
        assert!(err.contains("banned"), "{err}");
        assert!(c.player(&id).unwrap().bench);
        // an older save's flag
        c.player_mut(&id).unwrap().extra.insert("banned".into(), json!(true));
        assert!(banned(c.player(&id).unwrap()));
        // the season's turn: free again
        new_season(&mut c);
        assert!(!banned(c.player(&id).unwrap()));
        assert!(super::super::lineup::swap(&mut c, &starter, &id).is_ok());
    }

    #[test]
    fn a_claim_is_answered_with_a_demo_and_cleared() {
        let mut c = crate::career::new_career("acc1", "cstrike", 1);
        c.extra.insert("living".into(), json!({"freq": "lots", "world": "full"}));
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
