//! Reputation and HLTV spectators (CAREER-PLAN.md additions, item 4).
//!
//! - **Reputation** (career extra "rep", 0-100, from 30): wins, crowds, cups, claims answered with a
//!   demo nudge it up; a claim left unanswered or a false claim of yours nudges it down. Words:
//!   shady, unknown, respected, famous.
//! - **Viewers** for a match, cup or LAN night: the division's base crowd plus what makes it big
//!   (a derby or grudge, the top two meeting, a claim thread, your reputation, a final: the
//!   league's, a cup's or the LAN's, `is_final`; a LAN night),
//!   each part shown on the page; a close game adds a little. Kept on the night (extra "viewers").
//! - **Crowds build reputation** (1,000+: +3, +5 with a win) **and draw sponsors**: a local
//!   sponsor offers its patch and a few dollars a week to a clan below Main once its season's
//!   crowds average 800+ (a one-click offer, accepted by default).
//!
//! State: career extra "rep", "localSponsor" {who, pays}.

use super::save::{Career, Night, Outcome};
use serde_json::{json, Value};

pub const START: i64 = 30;
pub const BIG_CROWD: u32 = 1000;
pub const SPONSOR_AVG: u32 = 800;
pub const LOCAL_PAYS: i32 = 6;
pub const LOCAL_SPONSORS: &[&str] = &["pixelCorner", "byteBarn", "cornerCafe"];

pub fn rep(c: &Career) -> i64 {
    c.extra.get("rep").and_then(|v| v.as_i64()).unwrap_or(START).clamp(0, 100)
}

pub fn add(c: &mut Career, by: i64) {
    let r = (rep(c) + by).clamp(0, 100);
    c.extra.insert("rep".into(), json!(r));
}

pub fn word(c: &Career) -> &'static str {
    match rep(c) {
        r if r < 20 => "shady",
        r if r < 45 => "unknown",
        r if r < 70 => "respected",
        _ => "famous",
    }
}

/// A crowd that builds reputation in the division: 1000, or four times an ordinary night's crowd
/// where that's less (Open's 120 a night never came near 1000; K-31)
pub fn big_crowd(div: &str) -> u32 {
    BIG_CROWD.min(base(div) * 4)
}

/// The season's average crowd that draws a local sponsor: three times the division's ordinary
/// night (Open: 360; 800 was out of reach there, where local sponsors are; K-31)
pub fn sponsor_avg(div: &str) -> u32 {
    SPONSOR_AVG.min(base(div) * 3)
}

fn base(div: &str) -> u32 {
    match div {
        "main" => 300,
        "premier" => 700,
        "invite" => 1500,
        _ => 120,
    }
}

/// A final (review item 8: before, only a LAN night ever got the final's crowd, as nothing set
/// extra "final"): the league's playoff final (night "final"), a weekend or regional cup's final
/// (stage "final"), the World Cyber Gathering's final games ("lan_final_<game>"). Read from the
/// night itself, so an older save's finals count too; extra "final" still marks one.
pub fn is_final(n: &Night) -> bool {
    n.extra.get("final").and_then(|v| v.as_bool()).unwrap_or(false)
        || (n.kind == "match" && n.id == "final")
        || (n.kind == super::cups::KIND && n.extra.get("stage").and_then(|v| v.as_str()) == Some("final"))
        || (n.kind == "lan" && n.id.starts_with("lan_final_"))
}

/// Who'd watch a night, and why (parts as page keys and amounts). `o` adds the closeness bonus
/// once the score is known.
pub fn viewers(c: &Career, n: &Night, o: Option<&Outcome>) -> (u32, Vec<(String, u32)>) {
    if !matches!(n.kind.as_str(), "match" | "cup" | "lan") {
        return (0, vec![]);
    }
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    let b = base(&div);
    let mut parts = vec![("base".to_string(), b)];
    match super::rivalry::label(c, &n.vs) {
        "grudge" => parts.push(("grudge".into(), b * 3)),
        "derby" => parts.push(("derby".into(), b * 2)),
        _ => {}
    }
    if let Some(s) = c.league.as_ref() {
        let t = super::league::standings(&s.clans, &s.fixtures);
        let top: Vec<&str> = t.iter().take(2).map(|r| r.clan.as_str()).collect();
        if t.iter().any(|r| r.played > 0) && top.contains(&c.clan.id.as_str()) && top.contains(&n.vs.as_str()) {
            parts.push(("topTwo".into(), b * 2));
        }
    }
    if super::accuse::open_against(c).is_some() {
        parts.push(("claim".into(), b + b / 2));
    }
    let r = rep(c);
    if r >= 45 {
        parts.push(("rep".into(), (r as u32 - 30) * b / 60));
    }
    // (a final draws the crowd: the league's, a cup's, the World Cyber Gathering's; any LAN night
    // draws the same, as its own part)
    if is_final(n) {
        parts.push(("final".into(), b * 2));
    } else if n.kind == "lan" {
        parts.push(("lan".into(), b * 2));
    }
    if n.kind == "cup" {
        parts[0].1 = b / 3;
    }
    if let Some(o) = o {
        if (o.score[0] as i64 - o.score[1] as i64).abs() <= 3 {
            parts.push(("close".into(), b / 2));
        }
    }
    (parts.iter().map(|p| p.1).sum(), parts)
}

/// After a night: its crowd kept, reputation from the result and the crowd; maybe a sponsor's
/// offer (returns true when one should be asked)
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) -> bool {
    let (v, parts) = viewers(c, n, Some(o));
    if v == 0 {
        return false;
    }
    if let Some(x) = c.night_mut(&n.id) {
        x.extra.insert("viewers".into(), json!(v));
        x.extra.insert("viewersWhy".into(), json!(parts));
    }
    let won = o.score[0] > o.score[1];
    if won {
        add(c, 1);
    }
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    if v >= big_crowd(&div) {
        add(c, if won { 5 } else { 3 });
    }
    // a local sponsor notices a clan below Main with big crowds
    super::money::sponsor(&div).is_none() && local_sponsor(c).is_none() && c.extra.get("sponsorAsked").is_none() && season_avg(c) >= sponsor_avg(&div)
}

/// The average crowd of this season's nights so far
pub fn season_avg(c: &Career) -> u32 {
    let v: Vec<u64> = c.nights.iter().filter(|n| n.state == "done").filter_map(|n| n.extra.get("viewers").and_then(|v| v.as_u64())).collect();
    if v.len() < 2 {
        return 0;
    }
    (v.iter().sum::<u64>() / v.len() as u64) as u32
}

pub fn local_sponsor(c: &Career) -> Option<String> {
    c.extra.get("localSponsor").and_then(|s| s["who"].as_str()).map(String::from)
}

/// The sponsor's offer answered: 0 yes (default), 1 no thanks
pub fn sponsor_answered(c: &mut Career, choice: usize) {
    c.extra.insert("sponsorAsked".into(), json!(c.week));
    if choice == 0 {
        let who = LOCAL_SPONSORS[super::events::roll(c, "localSponsor") as usize % LOCAL_SPONSORS.len()];
        c.extra.insert("localSponsor".into(), json!({"who": who, "pays": LOCAL_PAYS}));
        super::looks::sync_sponsor(c);
    }
}

/// A match week's local sponsor money (money.rs calls it); leaves at Main, where a real one comes
pub fn local_pay(c: &mut Career) -> Option<(String, i32)> {
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    if super::money::sponsor(&div).is_some() {
        c.extra.remove("localSponsor");
        return None;
    }
    let s = c.extra.get("localSponsor")?.clone();
    let pays = super::length::per_week(c, s["pays"].as_i64().unwrap_or(LOCAL_PAYS as i64) as i32);
    c.fund += pays;
    Some((s["who"].as_str().unwrap_or("").to_string(), pays))
}

pub fn view(c: &Career) -> Value {
    let next = c.next_night().cloned();
    let expected = next.as_ref().map(|n| viewers(c, n, None)).filter(|v| v.0 > 0).map(|(v, p)| json!({"night": next.as_ref().map(|n| n.id.clone()), "viewers": v, "why": p}));
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    json!({"rep": rep(c), "word": word(c), "expected": expected, "seasonAvg": season_avg(c), "localSponsor": c.extra.get("localSponsor").cloned(), "bigCrowd": big_crowd(&div), "sponsorAvg": sponsor_avg(&div)})
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review item 8: the final's crowd for the league's and the cups' finals too (before: only LAN
    /// nights, as nothing set extra "final"); a LAN night keeps its crowd as its own part
    #[test]
    fn a_final_draws_the_crowd() {
        let mut c = crate::career::new_career("rep-final", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        // the season played to its playoff final, as the calendar makes it
        for _ in 0..12 {
            let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
            if n.id == "final" {
                break;
            }
            let o = Outcome { score: [16, 5], how: "play".into(), ..Default::default() };
            c.night_mut(&n.id).unwrap().state = "done".into();
            super::super::season::after_my_night(&mut c, &n, &o);
        }
        let fin = c.night("final").expect("the league final's night").clone();
        let b = base("open");
        let has = |n: &Night, k: &str| viewers(&c, n, None).1.iter().any(|p| p.0 == k && p.1 == b * 2);
        assert!(is_final(&fin) && has(&fin, "final"), "the league final");
        let week = c.nights.iter().find(|n| n.id == "w1").unwrap().clone();
        assert!(!is_final(&week) && !has(&week, "final"), "a league week isn't");
        // a cup's final (regional or weekend: stage final), not its semi
        let mut cup = Night { id: super::super::regions::NIGHT_FINAL.into(), kind: super::super::cups::KIND.into(), vs: fin.vs.clone(), ..Default::default() };
        cup.extra.insert("stage".into(), json!("final"));
        assert!(viewers(&c, &cup, None).1.iter().any(|p| p.0 == "final"));
        cup.extra.insert("stage".into(), json!("semi"));
        assert!(!viewers(&c, &cup, None).1.iter().any(|p| p.0 == "final"));
        // the LAN: every night its crowd ("lan"), the final as a final
        let lan = |id: &str| Night { id: id.into(), kind: "lan".into(), vs: fin.vs.clone(), ..Default::default() };
        assert!(has(&lan("lan_g1"), "lan") && !has(&lan("lan_g1"), "final"));
        assert!(has(&lan("lan_final_1"), "final") && !has(&lan("lan_final_1"), "lan"));
    }

    #[test]
    fn crowds_grow_with_rivalry_and_build_reputation() {
        let mut c = crate::career::new_career("rep1", "cstrike", 1);
        let vs = c.others.first().unwrap().id.clone();
        let n = Night { id: "w9".into(), kind: "match".into(), vs: vs.clone(), ..Default::default() };
        let (plain, _) = viewers(&c, &n, None);
        assert!(plain > 0);
        super::super::rivalry::add(&mut c, &vs, 45, "");
        let (derby, parts) = viewers(&c, &n, None);
        assert!(derby >= plain * 3 && parts.iter().any(|p| p.0 == "derby"));
        assert_eq!(viewers(&c, &Night { kind: "scrim".into(), ..n.clone() }, None).0, 0);
        // a big crowd and a win: reputation
        super::super::rivalry::add(&mut c, &vs, 40, "");
        c.extra.insert("rep".into(), json!(90));
        let r0 = rep(&c);
        c.nights.push(n.clone());
        let o = Outcome { score: [16, 14], ..Default::default() };
        after_night(&mut c, &n, &o);
        assert!(c.night("w9").unwrap().extra["viewers"].as_u64().unwrap() >= big_crowd("open") as u64 || rep(&c) == r0 + 1);
        // (K-31: in reach in Open, where the local sponsors are; the rest as before)
        assert_eq!((big_crowd("open"), sponsor_avg("open"), big_crowd("main"), big_crowd("invite")), (480, 360, 1000, 1000));
        // the local sponsor: offered, accepted, paid weekly, patch on
        sponsor_answered(&mut c, 0);
        assert!(local_sponsor(&c).is_some());
        let f = c.fund;
        assert_eq!(local_pay(&mut c).map(|x| x.1), Some(LOCAL_PAYS));
        assert_eq!(c.fund, f + LOCAL_PAYS);
        assert!(c.extra["looks"].to_string().contains("sponsor_patch"));
    }
}
