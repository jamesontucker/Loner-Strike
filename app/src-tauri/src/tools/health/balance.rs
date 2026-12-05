//! The mode balance tester: the map simulator's hidden server, run a few times at each bot
//! skill picked, and who won the rounds. Every bot plays at the same skill (bot_difficulty,
//! auto difficulty off), so a side that wins more is the mode or the map, not the bots.
//!
//! A side "looks favored" when an 80 % interval around its share of the decided rounds (Wilson's)
//! stays clear of half; with fewer than MIN_ROUNDS decided rounds it's too early to say.

use super::RoundResult;
use serde::{Deserialize, Serialize};

/// Runs and skills a test may ask for.
pub const RUNS: (u32, u32) = (1, 10);
pub const SKILLS: [u8; 4] = [0, 1, 2, 3];
/// Decided rounds before a lean is said at all.
pub const MIN_ROUNDS: u32 = 6;
/// z for an 80 % two-sided interval.
const Z: f64 = 1.2816;
/// A share this close to half, with the interval across it, is "even".
const EVEN: f64 = 0.1;

/// One skill's rounds over all its runs.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SkillResult {
    /// 0 Easy, 1 Normal, 2 Hard, 3 Expert
    pub skill: u8,
    pub runs: u32,
    /// rounds won by the Terrorists, the CTs, and not known (a draw, or no winner recorded)
    pub t: u32,
    pub ct: u32,
    pub other: u32,
    pub t_kills: u32,
    pub ct_kills: u32,
    /// the Terrorists' share of decided rounds (0..1); 0.5 with none
    pub t_share: f32,
    /// the 80 % interval around it
    pub low: f32,
    pub high: f32,
    /// "t" or "ct" (that side looks favored), "even", "unsure" (leans, can't tell yet) or "few"
    pub lean: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct BalanceReport {
    pub id: String,
    pub map: String,
    pub mode: String,
    pub mode_name: String,
    pub game: String,
    pub server: String,
    pub when: u64,
    pub minutes: u32,
    pub bots: u32,
    /// runs asked for at each skill
    pub runs: u32,
    pub skills: Vec<SkillResult>,
    /// all skills together
    pub overall: SkillResult,
    /// why it stopped before every run was done ("stopped", or the error), if it did
    pub ended_early: Option<String>,
}

/// Wilson's interval for k of n at Z.
fn wilson(k: u32, n: u32) -> (f64, f64) {
    if n == 0 {
        return (0.0, 1.0);
    }
    let (k, n) = (k as f64, n as f64);
    let p = k / n;
    let z2 = Z * Z;
    let mid = (p + z2 / (2.0 * n)) / (1.0 + z2 / n);
    let half = Z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / (1.0 + z2 / n);
    ((mid - half).max(0.0), (mid + half).min(1.0))
}

/// Fills in the share, interval and lean from the counts.
pub fn judge(r: &mut SkillResult) {
    let n = r.t + r.ct;
    let (low, high) = wilson(r.t, n);
    r.t_share = if n == 0 { 0.5 } else { r.t as f32 / n as f32 };
    r.low = low as f32;
    r.high = high as f32;
    r.lean = if n < MIN_ROUNDS {
        "few"
    } else if low > 0.5 {
        "t"
    } else if high < 0.5 {
        "ct"
    } else if (r.t_share as f64 - 0.5).abs() <= EVEN {
        "even"
    } else {
        "unsure"
    }
    .to_string();
}

/// Adds one run's rounds (and kills by side) to a skill's result.
pub fn add_run(r: &mut SkillResult, rounds: &[RoundResult], t_kills: usize, ct_kills: usize) {
    r.runs += 1;
    for x in rounds {
        match x.winner {
            1 => r.t += 1,
            2 => r.ct += 1,
            _ => r.other += 1,
        }
    }
    r.t_kills += t_kills as u32;
    r.ct_kills += ct_kills as u32;
    judge(r);
}

/// Every skill together.
pub fn overall(skills: &[SkillResult]) -> SkillResult {
    let mut o = SkillResult { skill: 255, ..Default::default() };
    for s in skills {
        o.runs += s.runs;
        o.t += s.t;
        o.ct += s.ct;
        o.other += s.other;
        o.t_kills += s.t_kills;
        o.ct_kills += s.ct_kills;
    }
    judge(&mut o);
    o
}

/// The skills a request asked for: known ones, each once, in order; Normal when none.
pub fn skills_asked(v: &[u8]) -> Vec<u8> {
    let s: Vec<u8> = SKILLS.iter().copied().filter(|k| v.contains(k)).collect();
    if s.is_empty() {
        vec![1]
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rounds(t: usize, ct: usize) -> Vec<RoundResult> {
        let mut v = vec![RoundResult { seconds: 60.0, winner: 1 }; t];
        v.extend(vec![RoundResult { seconds: 60.0, winner: 2 }; ct]);
        v.push(RoundResult { seconds: 10.0, winner: 0 });
        v
    }

    #[test]
    fn leans_need_enough_rounds() {
        let mut r = SkillResult::default();
        add_run(&mut r, &rounds(1, 4), 3, 9);
        assert_eq!((r.t, r.ct, r.other, r.runs), (1, 4, 1, 1));
        assert_eq!(r.lean, "few");
        // 9 of 25 to the T side: 64 % CT
        add_run(&mut r, &rounds(8, 12), 30, 40);
        assert_eq!(r.lean, "ct", "{r:?}");
        assert!((r.t_share - 0.36).abs() < 1e-6);
        let mut e = SkillResult::default();
        add_run(&mut e, &rounds(11, 10), 0, 0);
        assert_eq!(e.lean, "even");
        let mut u = SkillResult::default();
        add_run(&mut u, &rounds(5, 2), 0, 0);
        assert_eq!(u.lean, "unsure");
        let mut t = SkillResult::default();
        add_run(&mut t, &rounds(20, 5), 0, 0);
        assert_eq!(t.lean, "t");
    }

    #[test]
    fn overall_and_asked_skills() {
        let mut a = SkillResult { skill: 1, ..Default::default() };
        add_run(&mut a, &rounds(3, 7), 1, 2);
        let mut b = SkillResult { skill: 3, ..Default::default() };
        add_run(&mut b, &rounds(4, 6), 3, 4);
        let o = overall(&[a, b]);
        assert_eq!((o.t, o.ct, o.runs, o.t_kills, o.ct_kills), (7, 13, 2, 4, 6));
        assert_eq!(skills_asked(&[3, 9, 1, 1]), vec![1, 3]);
        assert_eq!(skills_asked(&[]), vec![1]);
    }
}
