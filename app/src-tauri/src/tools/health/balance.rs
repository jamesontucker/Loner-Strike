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
    /// the weapon balance test's numbers (a custom weapon against stock ones), when it was one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weapons: Option<WeaponReport>,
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

// ---- the weapon balance test (Weapon Studio, docs/WEAPONS.md §7.10) --------------------------------
//
// A custom weapon against stock ones, with bots: every round one side holds the custom weapon and
// the other one stock weapon (gm_customweapons' lsw_balance). Round n (from the map's first): the
// Terrorists hold the custom weapon on odd rounds, the CTs on even ones; the stock weapon is the
// ((n - 1) / 2)th of the list, so each meets it from both sides and the map's lean cancels out.

/// What a weapon test pits: the custom weapon (its name in weapons.ini) and the stock ones.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Duel {
    pub custom: String,
    pub against: Vec<String>,
}

/// The modes a weapon test runs in as picked (rounds, two teams, buying, no weapon rules of their
/// own); any other mode picked runs it as Classic (health.rs plan).
pub const DUEL_MODES: &[&str] = &["classic", "match"];

/// The stock weapons a test can pit against (gm_customweapons' bases).
pub const STOCK: &[&str] = &[
    "ak47", "m4a1", "galil", "famas", "aug", "sg552", "mp5navy", "p90", "ump45", "mac10", "tmp", "m249", "m3", "xm1014", "awp", "scout", "g3sg1", "sg550", "deagle", "usp", "glock18", "p228", "fiveseven", "elite",
];

impl Duel {
    /// A test asked for: a custom weapon's name and up to 4 known stock weapons, each once.
    pub fn asked(custom: &str, against: &[String]) -> Result<Duel, String> {
        let custom = custom.trim().to_ascii_lowercase();
        if !super::super::weapons::valid_name(&custom) {
            return Err(crate::i18n::Msg::new("tools.health.pickOneGamesCustom", "Pick one of this game's custom weapons to test.").en().into());
        }
        let mut list: Vec<String> = Vec::new();
        for a in against {
            let a = a.trim().to_ascii_lowercase();
            if STOCK.contains(&a.as_str()) && !list.contains(&a) {
                list.push(a);
            }
        }
        list.truncate(4);
        if list.is_empty() {
            return Err(crate::i18n::Msg::new("tools.health.pickLeastOneStock", "Pick at least one stock weapon to test it against.").en().into());
        }
        Ok(Duel { custom, against: list })
    }
    /// The server's lsw_balance value.
    pub fn cvar(&self) -> String {
        format!("{} {}", self.custom, self.against.join(" "))
    }
    /// The side holding the custom weapon in round n (1-based): 1 Terrorists, 2 CTs.
    pub fn custom_side(n: usize) -> u8 {
        if n % 2 == 1 {
            1
        } else {
            2
        }
    }
    /// The stock weapon the other side holds in round n.
    pub fn stock(&self, n: usize) -> &str {
        &self.against[((n.max(1) - 1) / 2) % self.against.len()]
    }
}

/// One weapon's numbers in a weapon test.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct WeaponStat {
    pub weapon: String,
    /// rounds its side held it
    pub rounds: u32,
    /// kills made with it, and deaths of those holding it
    pub kills: u32,
    pub deaths: u32,
    /// kills / deaths (kills when none died)
    pub kd: f32,
    /// seconds from a victim's first hit by the killer to the kill (median; None without kills)
    pub ttk: Option<f32>,
    /// the times to kill measured
    pub ttk_n: u32,
    /// rounds won holding it (of the decided ones it was in)
    pub wins: u32,
    pub losses: u32,
    /// wins / (wins + losses), with Wilson's 80 % interval
    pub win_share: f32,
    pub low: f32,
    pub high: f32,
    /// "stronger", "weaker", "even", "unsure" or "few" (the custom weapon against this one, on its
    /// own row; the custom weapon's row against all of them)
    pub lean: String,
    #[serde(skip)]
    ttks: Vec<f32>,
}

/// A weapon test's result: the custom weapon's row first, then each stock weapon's (each against
/// the custom weapon), and kills with anything else (pistols, knives, grenades).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct WeaponReport {
    pub custom: String,
    pub against: Vec<String>,
    pub weapons: Vec<WeaponStat>,
    pub other_kills: u32,
    pub rounds: u32,
}

impl WeaponReport {
    pub fn new(d: &Duel) -> WeaponReport {
        let mut w = vec![WeaponStat { weapon: d.custom.clone(), ..Default::default() }];
        w.extend(d.against.iter().map(|a| WeaponStat { weapon: a.clone(), ..Default::default() }));
        WeaponReport { custom: d.custom.clone(), against: d.against.clone(), weapons: w, ..Default::default() }
    }
    fn at(&mut self, weapon: &str) -> Option<&mut WeaponStat> {
        self.weapons.iter_mut().find(|w| w.weapon == weapon)
    }
}

/// The weapon a kill row names, as the test counts it: a custom one is recorded as lsw_<name>
/// (gm_simrec asks gm_customweapons), a stock one by its short name.
fn kill_weapon(w: &str) -> String {
    let w = w.trim().to_ascii_lowercase();
    let w = w.strip_prefix("weapon_").unwrap_or(&w).to_string();
    match w.as_str() {
        "mp5" => "mp5navy".into(),
        _ => w,
    }
}

/// Adds one run's recording to a weapon test.
pub fn add_weapon_run(rep: &mut WeaponReport, d: &Duel, rec: &super::super::replay::Recording) {
    let team = |id: u8| rec.players.iter().find(|p| p.id == id).map(|p| p.team).unwrap_or(0);
    let custom_key = format!("lsw_{}", d.custom);
    // which round a moment is in (1-based, counted from the recording's first round start)
    let round_at = |t: f32| -> usize { rec.rounds.iter().take_while(|r| r.start <= t).count() };
    for (i, r) in rec.rounds.iter().enumerate() {
        let n = i + 1;
        let side = Duel::custom_side(n);
        let stock = d.stock(n).to_string();
        rep.rounds += 1;
        for (w, held_by) in [(d.custom.clone(), side), (stock.clone(), 3 - side)] {
            if let Some(s) = rep.at(&w) {
                s.rounds += 1;
                match r.winner {
                    Some(x) if x == held_by => s.wins += 1,
                    Some(1) | Some(2) => s.losses += 1,
                    _ => {}
                }
            }
        }
    }
    for k in rec.kills.iter().filter(|k| k.cause == "enemy" && !k.team_kill) {
        let n = round_at(k.t);
        if n == 0 {
            continue;
        }
        let side = Duel::custom_side(n);
        let stock = d.stock(n).to_string();
        let held = |id: u8| if team(id) == side { d.custom.clone() } else { stock.clone() };
        // the victim's side's weapon died
        let lost = held(k.victim);
        if let Some(s) = rep.at(&lost) {
            s.deaths += 1;
        }
        let w = kill_weapon(&k.weapon);
        let with = if w == custom_key { d.custom.clone() } else if w == stock && team(k.killer) != side { stock.clone() } else { String::new() };
        if with.is_empty() {
            rep.other_kills += 1;
            continue;
        }
        let Some(s) = rep.at(&with) else { continue };
        s.kills += 1;
        // time to kill: the killer's first hit on this victim in this life (10 s at most before)
        let start = rec.rounds.get(n - 1).map(|r| r.start).unwrap_or(0.0).max(k.t - 10.0);
        if let Some(h) = rec.hits.iter().filter(|h| h.attacker == k.killer && h.victim == k.victim && h.t >= start && h.t <= k.t).map(|h| h.t).reduce(f32::min) {
            s.ttks.push(k.t - h);
        }
    }
    finish_weapons(rep);
}

/// The ratios, medians, intervals and leans from the counts.
pub fn finish_weapons(rep: &mut WeaponReport) {
    let custom = rep.custom.clone();
    for s in rep.weapons.iter_mut() {
        s.kd = if s.deaths == 0 { s.kills as f32 } else { s.kills as f32 / s.deaths as f32 };
        let mut t = s.ttks.clone();
        t.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        s.ttk_n = t.len() as u32;
        s.ttk = (!t.is_empty()).then(|| if t.len() % 2 == 1 { t[t.len() / 2] } else { (t[t.len() / 2 - 1] + t[t.len() / 2]) / 2.0 });
        let n = s.wins + s.losses;
        let (low, high) = wilson(s.wins, n);
        s.win_share = if n == 0 { 0.5 } else { s.wins as f32 / n as f32 };
        s.low = low as f32;
        s.high = high as f32;
        // (read for the custom weapon: a stock weapon's row says how the custom one fares against it)
        let (lo, hi, share) = if s.weapon == custom { (low, high, s.win_share as f64) } else { (1.0 - high, 1.0 - low, 1.0 - s.win_share as f64) };
        s.lean = if n < MIN_ROUNDS {
            "few"
        } else if lo > 0.5 {
            "stronger"
        } else if hi < 0.5 {
            "weaker"
        } else if (share - 0.5).abs() <= EVEN {
            "even"
        } else {
            "unsure"
        }
        .to_string();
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

    /// A recording: one bot per side (1 T, 2 CT), rounds with winners, kills and hits.
    fn rec(rounds: &[(f32, u8)], kills: &[(f32, u8, u8, &str)], hits: &[(f32, u8, u8)]) -> super::super::super::replay::Recording {
        use super::super::super::replay::{Hit, Kill, Player, Recording, Round};
        let mut r = Recording::default();
        r.players = vec![Player { id: 1, team: 1, bot: true, ..Default::default() }, Player { id: 2, team: 2, bot: true, ..Default::default() }];
        r.rounds = rounds.iter().map(|(s, w)| Round { start: *s, end: Some(s + 50.0), winner: Some(*w) }).collect();
        r.kills = kills.iter().map(|(t, k, v, w)| Kill { t: *t, killer: *k, victim: *v, headshot: false, weapon: w.to_string(), cause: "enemy", team_kill: false, at: None, fall: None }).collect();
        r.hits = hits.iter().map(|(t, a, v)| Hit { t: *t, attacker: *a, victim: *v, damage: 30.0, hitgroup: 2, nade: false }).collect();
        r
    }

    #[test]
    fn a_weapon_test_counts_kills_deaths_time_to_kill_and_wins() {
        let d = Duel::asked("Plasma", &["ak47".into(), "nope".into(), "m4a1".into(), "ak47".into()]).unwrap();
        assert_eq!(d.against, vec!["ak47", "m4a1"]);
        assert_eq!(d.cvar(), "plasma ak47 m4a1");
        assert!(Duel::asked("plasma", &["laser".into()]).is_err() && Duel::asked("../x", &["ak47".into()]).is_err());
        // rounds 1-2 vs ak47 (custom: T then CT), 3-4 vs m4a1
        assert!(DUEL_MODES.contains(&"classic") && !DUEL_MODES.contains(&"csdm"));
        assert_eq!((Duel::custom_side(1), Duel::custom_side(2), d.stock(1), d.stock(2), d.stock(3), d.stock(5)), (1, 2, "ak47", "ak47", "m4a1", "ak47"));
        let r = rec(
            &[(0.0, 1), (60.0, 1), (120.0, 1), (180.0, 2)],
            // round 1: T (plasma) kills CT 2 s after the first hit; round 2: T (now ak47) kills the
            // plasma CT with the ak47; round 3: plasma T kills with a pistol (other); round 4: plasma CT
            &[(10.0, 1, 2, "lsw_plasma"), (70.0, 1, 2, "ak47"), (130.0, 1, 2, "deagle"), (190.0, 2, 1, "lsw_plasma")],
            &[(8.0, 1, 2), (9.0, 1, 2), (69.5, 1, 2), (189.0, 2, 1), (100.0, 2, 1)],
        );
        let mut rep = WeaponReport::new(&d);
        add_weapon_run(&mut rep, &d, &r);
        let p = &rep.weapons[0];
        assert_eq!((p.weapon.as_str(), p.rounds, p.kills, p.deaths, p.wins, p.losses), ("plasma", 4, 2, 1, 3, 1));
        assert_eq!(p.ttk, Some(1.5), "2 s and 1 s");
        assert!((p.kd - 2.0).abs() < 1e-6 && p.lean == "few");
        let ak = &rep.weapons[1];
        assert_eq!((ak.rounds, ak.kills, ak.deaths, ak.wins, ak.losses, ak.ttk), (2, 1, 1, 1, 1, Some(0.5)));
        let m4 = &rep.weapons[2];
        assert_eq!((m4.rounds, m4.kills, m4.deaths, m4.wins, m4.losses), (2, 0, 2, 0, 2));
        assert_eq!((rep.other_kills, rep.rounds), (1, 4));
        // enough rounds won holding it: stronger (and the stock row reads the same way)
        let many: Vec<(f32, u8)> = (0..24).map(|i| (i as f32 * 60.0, if i % 2 == 0 { 1 } else { 2 })).collect();
        let mut big = WeaponReport::new(&d);
        add_weapon_run(&mut big, &d, &rec(&many, &[], &[]));
        assert_eq!((big.weapons[0].wins, big.weapons[0].lean.as_str()), (24, "stronger"));
        assert_eq!(big.weapons[1].lean, "stronger");
    }
}
