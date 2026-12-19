//! The quick model (CAREER-PLAN.md 3, "Keeping Quick fair"): a league match without a server,
//! round by round, in the same shape as a real night (score, round log, box score), so the table,
//! the news and the coach's notes on rivals read the same. It's never shown as real: its how is
//! "quick", and the page says "from the league report".
//!
//! How strong a five is: each player's aim, reflexes, nerve and teamwork weighted (WEIGHTS). A round
//! goes to the stronger side more often (SLOPE: the strength gap that turns a coin flip into
//! about 62/38), and to the T side a little more (T_EDGE). Utility (grenades: flashes and smokes
//! for entries and retakes) leans each round a little on top, by the five's average (UTIL_LOGIT).
//! Kills and headshots follow aim. The same seed gives the same match, so a rerun is the same
//! match, not a new draw.
//!
//! Calibration: the constants come from bench runs and are checked each release against real
//! ones (the plan's rule: within a few points of real win rates at each strength gap, or it
//! doesn't ship); `CALIBRATED` names the runs they came from.

use super::save::{Line, Outcome, Player, Round};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

/// (aim, reflexes, nerve, teamwork) in a player's part of their five's strength
pub const WEIGHTS: [f32; 4] = [0.45, 0.2, 0.15, 0.2];
/// How much a strength gap moves a round (logistic: a round's log-odds go up 0.49 per SLOPE points).
/// Calibration set 3 (2026-12-09, gm_hb_career_spread 4.5, both clans on plans, 8 MR15 matches):
/// a 10-point gap wins about 56% of rounds, so about three MR15s in four; 15 points about 83%
pub const SLOPE: f32 = 21.3;
/// How much more often T wins a round between equal fives (de_dust2), on the log-odds (half of it:
/// x = 2 * T_EDGE). Slice 0: T won 317 of 500 rounds (63%) between the same two fives
pub const T_EDGE: f32 = 0.27;
/// How much a five's average utility leans a round: its log-odds go up this much per point of the
/// gap (K-12: Utility counts in Quick and Light too, as it does in a real night through the brain).
/// Bench (ls-120util, de_dust2, both sides on the era book every round, $16000, the same fives at
/// skill 70 rated 10 or 90, two builds): a T five rated 90 against CT rated 10 won 65 of 80 rounds,
/// rated 10 against 90 60 of 80 - log-odds 1.47 against 1.10, 0.0023 a point of utility gap (noisy:
/// one pair of runs gave 33 against 28 of 40, the other 32 and 32). Halved: that bench buys every
/// grenade every round, a Career night has an economy. So about a twentieth of a strength point
/// (0.0012 / (0.49 / SLOPE)) a utility point - a quarter of teamwork's weight; 90 against 10 between
/// equal fives is about 2 points of round win rate, a 40-point gap about 1
pub const UTIL_LOGIT: f32 = 0.0012;
/// Where the numbers come from. The side edge is measured; the strength slope and weights are
/// first guesses until bench runs between fives of different strength set them
pub const CALIBRATED: &str = "T edge: Slice 0 bench, 2026-12-09, de_dust2, 500 rounds between equal fives: T 63%. Slope: calibration set 3, 2026-12-09, gm_hb_career_spread 4.5, 8 MR15 matches between league clans 0.4-15 points apart (the stronger won 7, 57% of rounds; fitted 10 points = 56% of rounds, about 74% of MR15s). Weights: first guesses. Utility: ls-120util bench 2026-12-18, de_dust2, 160 rounds rated 10 against 90 (T 65/80 rated 90, 60/80 rated 10), halved for a night's economy";

/// A five's strength, 0-100
pub fn strength(five: &[&Player]) -> f32 {
    if five.is_empty() {
        return 0.0;
    }
    let one = |p: &Player| WEIGHTS[0] * p.stats.aim as f32 + WEIGHTS[1] * p.stats.reflexes as f32 + WEIGHTS[2] * p.stats.nerve as f32 + WEIGHTS[3] * p.stats.teamwork as f32;
    // (as they play tonight: form and morale)
    five.iter().map(|p| one(&super::people::tonight(p))).sum::<f32>() / five.len() as f32
}

/// A five's average utility, 0-100 (as they play tonight)
pub fn utility(five: &[&Player]) -> f32 {
    if five.is_empty() {
        return 0.0;
    }
    five.iter().map(|p| super::people::tonight(p).stats.utility.min(100) as f32).sum::<f32>() / five.len() as f32
}

/// The chance the first five wins a round, on that side ("T" or "CT")
pub fn round_chance(a: f32, b: f32, a_side: &str) -> f32 {
    round_chance_util(a, b, 0.0, 0.0, a_side)
}

/// ...with each five's utility (`ua`, `ub`): a little on top of the strength gap
pub fn round_chance_util(a: f32, b: f32, ua: f32, ub: f32, a_side: &str) -> f32 {
    let edge = if a_side == "T" { T_EDGE } else { -T_EDGE };
    // logistic on the gap, plus the side's edge and the utility gap on the log-odds
    let x = (a - b) / SLOPE * 0.49 + edge * 2.0 + (ua - ub) * UTIL_LOGIT;
    1.0 / (1.0 + (-x).exp())
}

/// A whole match from the quick model: regulation (the night's max rounds; first past half wins),
/// then on a tie, when it has overtime, blocks of six (first to four; 3-3 plays another block).
/// `seed` makes it the same match every time.
pub fn play(a: &[&Player], b: &[&Player], maxrounds: u32, overtime: bool, seed: u64) -> Outcome {
    run(a, b, maxrounds, overtime, false, seed, &[], "CT")
}

/// The rest of a stopped night from the quick model: `before` the rounds already played (to a
/// half or an overtime block's start, as night::resume_point gives), `side` the first five's side
/// in the next round. Only the new rounds and kills are in the result (night::merge joins them);
/// the score is the whole night's.
pub fn go_on(a: &[&Player], b: &[&Player], maxrounds: u32, overtime: bool, playall: bool, seed: u64, before: &[Round], side: &str) -> Outcome {
    run(a, b, maxrounds, overtime, playall, seed, before, side)
}

/// A scrim from the quick model: every round played (a scrim plays all its rounds), no overtime
pub fn play_all(a: &[&Player], b: &[&Player], maxrounds: u32, seed: u64) -> Outcome {
    run(a, b, maxrounds, false, true, seed, &[], "CT")
}

#[allow(clippy::too_many_arguments)]
fn run(a: &[&Player], b: &[&Player], maxrounds: u32, overtime: bool, playall: bool, seed: u64, before: &[Round], side0: &str) -> Outcome {
    let mut rng = StdRng::seed_from_u64(seed);
    let (sa, sb) = (strength(a), strength(b));
    let (ua, ub) = (utility(a), utility(b));
    let aims: [Vec<f32>; 2] = [a.iter().map(|p| p.stats.aim as f32).collect(), b.iter().map(|p| p.stats.aim as f32).collect()];
    let half = maxrounds / 2;
    let mut score = [0u32; 2];
    for x in before {
        match x.w {
            0 => score[0] += 1,
            1 => score[1] += 1,
            _ => {}
        }
    }
    let from = before.len() as u32;
    let mut log = Vec::new();
    let mut lines: [Vec<Line>; 2] = [a.iter().map(|p| line(p)).collect(), b.iter().map(|p| line(p)).collect()];
    // a starts CT (the knife round's pick doesn't change the odds); sides switch at half-time and
    // halfway through each overtime block
    let mut a_side = if before.is_empty() { "CT" } else if side0 == "T" { "T" } else { "CT" };
    let round = |score: &mut [u32; 2], a_side: &str, log: &mut Vec<Round>, lines: &mut [Vec<Line>; 2], rng: &mut StdRng| -> usize {
        let won = rng.gen::<f32>() < round_chance_util(sa, sb, ua, ub, a_side);
        let w = if won { 0 } else { 1 };
        score[w] += 1;
        let side = if won { a_side } else if a_side == "CT" { "T" } else { "CT" };
        let why = match (side, rng.gen_range(0..100)) {
            ("T", x) if x < 45 => "bomb",
            ("CT", x) if x < 20 => "defuse",
            ("CT", x) if x < 28 => "time",
            _ => "elim",
        };
        log.push(Round { w: w as i8, side: side.into(), why: why.into(), ..Default::default() });
        kills(lines, &aims, w, rng);
        w
    };
    let switch = |s: &str| if s == "CT" { "T" } else { "CT" };
    for r in from..maxrounds {
        if !playall && (score[0] > half || score[1] > half) {
            break;
        }
        // (going on from a stop, the side given is already this round's)
        if r == half && !(r == from && from > 0) {
            a_side = switch(a_side);
        }
        round(&mut score, a_side, &mut log, &mut lines, &mut rng);
    }
    // overtime: at most ten blocks (a tie after that stays a tie)
    let mut blocks = 0;
    while overtime && score[0] == score[1] && from + log.len() as u32 >= maxrounds && blocks < 10 {
        let mut ob = [0u32; 2];
        for i in 0..6 {
            if ob[0] == 4 || ob[1] == 4 {
                break;
            }
            if i == 3 {
                a_side = switch(a_side);
            }
            let w = round(&mut score, a_side, &mut log, &mut lines, &mut rng);
            ob[w] += 1;
        }
        blocks += 1;
    }
    let new = log.len() as u32;
    let rounds = from + new;
    for (t, team) in lines.iter_mut().enumerate() {
        for (i, l) in team.iter_mut().enumerate() {
            l.rounds = new;
            // damage: about 85 a kill, and some that didn't finish anyone
            l.dmg = l.k * 85 + (rng.gen_range(0..40) as f32 * aims[t].get(i).copied().unwrap_or(50.0) / 100.0) as u32 * new / 4;
        }
        team.sort_by(|x, y| y.k.cmp(&x.k).then(x.d.cmp(&y.d)));
    }
    Outcome { score, rounds, overtime: rounds > maxrounds, teams: lines, log, how: "quick".into(), ..Default::default() }
}

fn line(p: &Player) -> Line {
    Line { name: p.name.clone(), id: p.id.clone(), bot: 1, ..Default::default() }
}

/// A round's kills: the winners take the losers' five (a round's loser is wiped out or out of
/// time: close enough for a box score), and one to three of theirs fall too; a killer is likelier
/// the better their aim, and so is a headshot (a quarter to a half of kills)
fn kills(lines: &mut [Vec<Line>; 2], aims: &[Vec<f32>; 2], w: usize, rng: &mut StdRng) {
    let l = 1 - w;
    let losers_dead = lines[l].len().min(5);
    let winners_dead = rng.gen_range(0..=3usize).min(lines[w].len().saturating_sub(1));
    for (killers, victims, n) in [(w, l, losers_dead), (l, w, winners_dead)] {
        let mut alive: Vec<usize> = (0..lines[victims].len()).collect();
        for _ in 0..n {
            if alive.is_empty() || lines[killers].is_empty() {
                break;
            }
            let k = pick(&aims[killers], rng);
            let v = alive.remove(rng.gen_range(0..alive.len()));
            let aim = aims[killers].get(k).copied().unwrap_or(50.0);
            let x = &mut lines[killers][k];
            x.k += 1;
            if rng.gen::<f32>() < 0.25 + 0.25 * (aim / 100.0) {
                x.hs += 1;
            }
            lines[victims][v].d += 1;
        }
    }
}

/// A killer: by aim, squared (a sharp shooter takes clearly more of the kills)
fn pick(aims: &[f32], rng: &mut StdRng) -> usize {
    let total: f32 = aims.iter().map(|a| a * a).sum();
    let mut x = rng.gen::<f32>() * total.max(1.0);
    for (i, a) in aims.iter().enumerate() {
        x -= a * a;
        if x <= 0.0 {
            return i;
        }
    }
    aims.len().saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::super::save::Stats;
    use super::*;

    fn five(level: u8, tag: &str) -> Vec<Player> {
        (0..5).map(|i| Player { id: format!("{tag}{i}"), name: format!("{tag}{i}"), stats: Stats { aim: level, reflexes: level, nerve: level, teamwork: level, aggression: 50, utility: 50 }, ..Default::default() }).collect()
    }

    #[test]
    fn strength_and_round_odds() {
        let a = five(70, "a");
        let refs: Vec<&Player> = a.iter().collect();
        assert!((strength(&refs) - 70.0).abs() < 0.01);
        // equal fives: T a little more often, CT a little less
        assert!((round_chance(70.0, 70.0, "T") - 0.634).abs() < 0.01);
        assert!((round_chance(70.0, 70.0, "CT") - 0.366).abs() < 0.01);
        // ten points better: about 56% of rounds on average over the sides (calibration set 3)
        let avg = (round_chance(80.0, 70.0, "T") + round_chance(80.0, 70.0, "CT")) / 2.0;
        assert!((avg - 0.56).abs() < 0.02, "{avg}");
    }

    #[test]
    fn utility_leans_the_rounds_a_little() {
        let mut a = five(70, "a");
        let mut b = five(70, "b");
        for p in a.iter_mut() {
            p.stats.utility = 90;
        }
        for p in b.iter_mut() {
            p.stats.utility = 10;
        }
        let (ra, rb): (Vec<&Player>, Vec<&Player>) = (a.iter().collect(), b.iter().collect());
        assert!((utility(&ra) - 90.0).abs() < 0.01 && (utility(&rb) - 10.0).abs() < 0.01);
        // equal strength, 90 against 10: better on both sides, by a few points of round win rate
        let avg = |ua: f32, ub: f32| (round_chance_util(70.0, 70.0, ua, ub, "T") + round_chance_util(70.0, 70.0, ua, ub, "CT")) / 2.0;
        let gain = avg(90.0, 10.0) - 0.5;
        assert!(round_chance_util(70.0, 70.0, 90.0, 10.0, "T") > round_chance(70.0, 70.0, "T"));
        assert!(round_chance_util(70.0, 70.0, 90.0, 10.0, "CT") > round_chance(70.0, 70.0, "CT"));
        assert!((0.01..0.04).contains(&gain), "{gain}");
        // modest: an 80-point utility gap is worth less than 10 points of strength
        let strength10 = (round_chance(80.0, 70.0, "T") + round_chance(80.0, 70.0, "CT")) / 2.0 - 0.5;
        assert!(gain < strength10, "{gain} {strength10}");
        // equal utility changes nothing
        assert_eq!(round_chance_util(75.0, 70.0, 40.0, 40.0, "T"), round_chance(75.0, 70.0, "T"));
        // and over matches: the better utility wins more of them between equal fives
        let wins = (0..300).filter(|s| { let o = play(&ra, &rb, 30, true, *s); o.score[0] > o.score[1] }).count();
        assert!((155..=215).contains(&wins), "{wins}");
    }

    #[test]
    fn a_match_in_a_real_nights_shape() {
        let (a, b) = (five(75, "a"), five(65, "b"));
        let (ra, rb): (Vec<&Player>, Vec<&Player>) = (a.iter().collect(), b.iter().collect());
        let o = play(&ra, &rb, 30, true, 7);
        assert_eq!(o.how, "quick");
        assert!(o.score[0] == 16 || o.score[1] == 16 || o.overtime, "{:?}", o.score);
        assert_eq!(o.log.len() as u32, o.rounds);
        assert_eq!(o.log.iter().filter(|r| r.w == 0).count() as u32, o.score[0]);
        assert_eq!(o.teams[0].len(), 5);
        let kills: u32 = o.teams.iter().flatten().map(|l| l.k).sum();
        let deaths: u32 = o.teams.iter().flatten().map(|l| l.d).sum();
        assert_eq!(kills, deaths);
        // the same seed, the same match
        assert_eq!(play(&ra, &rb, 30, true, 7), o);
        // over many: ten points stronger wins about three MR15s in four (65-85%), not all
        let wins = (0..200).filter(|s| { let o = play(&ra, &rb, 30, true, *s); o.score[0] > o.score[1] }).count();
        assert!((130..=170).contains(&wins), "{wins}");
        // a scrim: all twelve
        assert_eq!(play_all(&ra, &rb, 12, 5).rounds, 12);
        // MR12 without overtime: past half wins, or a 12-12 tie
        for seed in 0..50 {
            let o = play(&ra, &rb, 24, false, seed);
            assert!(o.score[0] == 13 || o.score[1] == 13 || o.score == [12, 12], "{:?}", o.score);
        }
        // overtime: decided in blocks of six, first to four
        for seed in 0..300 {
            let o = play(&ra, &rb, 30, true, seed);
            if o.overtime {
                let extra = o.rounds - 30;
                assert!(o.score[0] != o.score[1] || extra == 60, "{:?}", o.score);
                if o.score[0] != o.score[1] {
                    assert_eq!(o.score[0].max(o.score[1]) - 15, (extra + 5) / 6 * 3 + 1, "{:?} after {extra}", o.score);
                }
            }
        }
    }
}
