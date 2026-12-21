//! Scouting (CAREER-PLAN.md 2.9, Slice 5): what a clan really ran, from the plan each side began
//! every round with (gm_scrim's round log, `plans`), in your nights against them and in their
//! league matches the bots played on the hidden server. The coach reads it before you meet them.

use super::save::{Career, Round};
use serde::Serialize;
use std::collections::BTreeMap;

/// One side's picks: plan, rounds it was run, rounds it won
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Pick {
    pub plan: String,
    pub runs: u32,
    pub won: u32,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
pub struct Report {
    pub clan: String,
    /// rounds seen on each side
    pub t_rounds: u32,
    pub ct_rounds: u32,
    /// most run first
    pub t: Vec<Pick>,
    pub ct: Vec<Pick>,
    /// the site their T rounds went for most ("A", "B" or ""), from the plans' names
    pub t_site: String,
    /// where it came from: your nights and their league matches
    pub nights: u32,
    pub matches: u32,
}

/// Which side a clan was on in a round of a night's log, and whether it won: `us` true when the
/// clan is team 0 of the log (your clan in your nights, the fixture's first clan in a league match)
fn side_of(r: &Round, us: bool) -> Option<(&'static str, bool)> {
    let won_side = match r.side.as_str() {
        "T" => "T",
        "CT" => "CT",
        _ => return None,
    };
    let other = if won_side == "T" { "CT" } else { "T" };
    let clan_won = (r.w == 0) == us;
    if r.w < 0 {
        return None;
    }
    Some(if clan_won { (won_side, true) } else { (other, false) })
}

fn add(into: &mut BTreeMap<String, (u32, u32)>, plan: &str, won: bool) {
    if plan.is_empty() {
        return;
    }
    let e = into.entry(plan.to_string()).or_default();
    e.0 += 1;
    e.1 += won as u32;
}

fn sorted(m: BTreeMap<String, (u32, u32)>) -> Vec<Pick> {
    let mut v: Vec<Pick> = m.into_iter().map(|(plan, (runs, won))| Pick { plan, runs, won }).collect();
    v.sort_by(|a, b| b.runs.cmp(&a.runs).then(a.plan.cmp(&b.plan)));
    v
}

/// The site a plan's name points at ("Rush B", "Pick, then A", "Fake B, hit A": the one hit)
pub fn site_of(plan: &str) -> &'static str {
    let p = plan.trim();
    let hit = p.rsplit(|c: char| c == ',' || c == ' ').next().unwrap_or("");
    match hit {
        "A" => "A",
        "B" => "B",
        _ => "",
    }
}

/// Everything known about a clan's plans
pub fn report(c: &Career, clan: &str) -> Report {
    let mut t = BTreeMap::new();
    let mut ct = BTreeMap::new();
    let (mut tr, mut ctr, mut nights, mut matches) = (0, 0, 0, 0);
    let mut take = |log: &[Round], us: bool| {
        let mut any = false;
        for r in log {
            let Some((side, won)) = side_of(r, us) else { continue };
            let plan = r.plans.get(if side == "T" { 0 } else { 1 }).map(String::as_str).unwrap_or("");
            if plan.is_empty() {
                continue;
            }
            any = true;
            if side == "T" {
                tr += 1;
                add(&mut t, plan, won);
            } else {
                ctr += 1;
                add(&mut ct, plan, won);
            }
        }
        any
    };
    // your nights against them: they're team 1
    for n in c.nights.iter().filter(|n| n.vs == clan) {
        if let Some(o) = &n.result {
            if take(&o.log, false) {
                nights += 1;
            }
        }
    }
    // their league matches the bots played (kept with the fixture)
    if let Some(s) = &c.league {
        for f in s.fixtures.iter().filter(|f| (f.a == clan || f.b == clan) && !f.log.is_empty()) {
            if take(&f.log, f.a == clan) {
                matches += 1;
            }
        }
    }
    let t = sorted(t);
    // the site: by rounds run toward each
    let (mut a, mut b) = (0, 0);
    for p in &t {
        match site_of(&p.plan) {
            "A" => a += p.runs,
            "B" => b += p.runs,
            _ => {}
        }
    }
    let t_site = if a > b * 3 / 2 { "A" } else if b > a * 3 / 2 { "B" } else { "" };
    Report { clan: clan.into(), t_rounds: tr, ct_rounds: ctr, t, ct: sorted(ct), t_site: t_site.into(), nights, matches }
}

#[cfg(test)]
mod tests {
    use super::super::league::Fixture;
    use super::super::save::Outcome;
    use super::*;

    fn r(w: i8, side: &str, t: &str, ct: &str) -> Round {
        Round { w, side: side.into(), why: "elim".into(), plans: vec![t.into(), ct.into()], ..Default::default() }
    }

    #[test]
    fn what_they_ran_from_your_nights_and_their_matches() {
        let mut c = super::super::new_career("c-scout", "cstrike", 1);
        // your night vs Rampage Gaming: they're team 1. Round 1: they won on T with "Pick, then A";
        // round 2: you won on CT (they were T, "Pick, then A" lost); round 3: you won on T (they CT "3-1-1 A")
        let o = Outcome { log: vec![r(1, "T", "Pick, then A", "2-1-2"), r(0, "CT", "Pick, then A", "3-1-1 A"), r(0, "T", "Execute A", "3-1-1 A")], ..Default::default() };
        let n = c.night_mut("w1").unwrap();
        n.state = "done".into();
        n.result = Some(o);
        // a league match, Rampage Gaming as the fixture's second clan: they won on T with "Pick, then B"
        let s = c.league.as_mut().unwrap();
        s.fixtures.push(Fixture { a: "lb".into(), b: "ns".into(), log: vec![r(1, "T", "Pick, then B", "2-2-1 B")], score: Some([0, 1]), ..Default::default() });
        let rep = report(&c, "ns");
        assert_eq!((rep.t_rounds, rep.ct_rounds, rep.nights, rep.matches), (3, 1, 1, 1));
        assert_eq!(rep.t[0], Pick { plan: "Pick, then A".into(), runs: 2, won: 1 });
        assert_eq!(rep.ct[0], Pick { plan: "3-1-1 A".into(), runs: 1, won: 0 });
        assert_eq!(rep.t_site, "A");
        assert_eq!((site_of("Fake B, hit A"), site_of("Rush B"), site_of("Default")), ("A", "B", ""));
        // nobody seen: an empty report
        assert_eq!(report(&c, "cad").t_rounds, 0);
    }
}
