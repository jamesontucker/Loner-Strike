//! Rival skill (CAREER-PLAN.md 9.4b): a curve, not one level. Easier at the bottom, tougher at the
//! top, the other clans getting better over a season and over the years. The setting (Gentle /
//! Normal / Steep) moves the whole curve; each clan still has its own form and growth (people.rs).
//!
//! - **Where it starts**: the Dial Tone League's clans as written, shifted by the setting when the
//!   career starts (Gentle -5, Steep +4 on aim, reflexes, nerve and teamwork).
//! - **Up the ladder**: a division's new clans are made around its level (ladder.rs), moved by the
//!   setting (Gentle lower, Steep higher, more so the higher the division), plus a point a year
//!   since the career's start (2004 unless it started in another year, length.rs) on Normal (half
//!   on Gentle, one and a half on Steep).
//! - **Over a season**: after each of your match nights, every starter of the other clans in your
//!   league may get a point in one skill (Gentle 15%, Normal 30%, Steep 45%; seeded; raised by
//!   8/6 in a short season, so a season's growth is the same).
//! - Changing it mid-career changes what comes next, never what's done.

use super::save::Career;
use serde_json::json;

pub const SETTINGS: &[&str] = &["gentle", "normal", "steep"];

pub fn setting(c: &Career) -> &str {
    match c.extra.get("rivals").and_then(|v| v.as_str()) {
        Some("gentle") => "gentle",
        Some("steep") => "steep",
        _ => "normal",
    }
}

pub fn set(c: &mut Career, to: &str) -> Result<(), String> {
    if !SETTINGS.contains(&to) {
        return Err(crate::i18n::Msg::new("career.badRivals", "That isn't a Rival skill setting.").en());
    }
    c.extra.insert("rivals".into(), json!(to));
    Ok(())
}

fn bump(v: &mut u8, d: i32) {
    *v = (*v as i32 + d).clamp(20, 95) as u8;
}

/// At the start: the league's other clans shifted by the setting
pub fn at_start(c: &mut Career) {
    let d = match setting(c) {
        "gentle" => -5,
        "steep" => 4,
        _ => 0,
    };
    // (a custom league's clans keep the numbers the player gave them, custom.rs)
    if d == 0 || super::custom::on(c) {
        return;
    }
    let me = c.clan.id.clone();
    for p in c.players.iter_mut().filter(|p| p.clan != me && p.clan != super::tryouts::TRIAL) {
        for v in [&mut p.stats.aim, &mut p.stats.reflexes, &mut p.stats.nerve, &mut p.stats.teamwork] {
            bump(v, d);
        }
    }
}

/// A division's level range for new clans, moved by the setting and the years since the start
pub fn level(c: &Career, division: &str, base: (u32, u32)) -> (u32, u32) {
    let step = super::ladder::DIVISIONS.iter().position(|d| *d == division).unwrap_or(0) as i32;
    let years = c.year.saturating_sub(super::length::start_year(c)) as i32;
    let (shift, per_year) = match setting(c) {
        "gentle" => (-3 - step, 0.5),
        "steep" => (2 + step * 2, 1.5),
        _ => (0, 1.0),
    };
    // (co-op: the shift set between seasons from the people on the roster: coop/mod.rs)
    let d = shift + (years as f32 * per_year).round() as i32 + super::coop::curve_shift(c);
    let m = |x: u32| (x as i32 + d).clamp(35, 92) as u32;
    (m(base.0), m(base.1))
}

fn roll(c: &Career, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in c.seed().bytes().chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    (h ^ (h >> 15)).wrapping_mul(2246822519)
}

/// After your match night: the other clans' starters in your league may get a point
pub fn after_week(c: &mut Career, night: &str) -> usize {
    // (a short season's weekly chance scaled so a season adds up the same, length.rs; co-op's balance bonus with it)
    let chance = super::length::per_week(
        c,
        match setting(c) {
            "gentle" => 15,
            "steep" => 45,
            _ => 30,
        } + super::coop::growth_bonus(c) as i32,
    ) as u32;
    let Some(s) = c.league.as_ref() else { return 0 };
    let clans: Vec<String> = s.clans.iter().filter(|id| **id != c.clan.id).cloned().collect();
    let mut who: Vec<(String, u32)> = Vec::new();
    for clan in &clans {
        for p in super::season::five(c, clan) {
            let r = roll(c, &format!("grow/{}/{}/{}/{night}", c.year, c.season, p.id));
            if r % 100 < chance {
                who.push((p.id.clone(), r / 100));
            }
        }
    }
    for (id, r) in &who {
        if let Some(p) = c.player_mut(id) {
            let v = match r % 4 {
                0 => &mut p.stats.aim,
                1 => &mut p.stats.reflexes,
                2 => &mut p.stats.nerve,
                _ => &mut p.stats.teamwork,
            };
            bump(v, 1);
        }
    }
    who.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(c: &Career, clan: &str) -> u32 {
        c.players.iter().filter(|p| p.clan == clan).map(|p| p.stats.aim as u32 + p.stats.reflexes as u32 + p.stats.nerve as u32 + p.stats.teamwork as u32).sum()
    }

    #[test]
    fn the_setting_moves_the_start() {
        let base = super::super::new_career("c-1", "cstrike", 1);
        for (s, sign) in [("gentle", -1i64), ("steep", 1)] {
            let mut c = base.clone();
            set(&mut c, s).unwrap();
            at_start(&mut c);
            assert_eq!((total(&c, "ns") as i64 - total(&base, "ns") as i64).signum(), sign, "{s}");
            assert_eq!(total(&c, "bh"), total(&base, "bh"), "yours as they are");
        }
        assert!(set(&mut base.clone(), "brutal").is_err());
    }

    #[test]
    fn steeper_up_the_ladder_and_over_the_years() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        let base = (64, 76);
        assert_eq!(level(&c, "premier", base), base, "Normal in 2004 is the table");
        set(&mut c, "steep").unwrap();
        let steep = level(&c, "premier", base);
        set(&mut c, "gentle").unwrap();
        let gentle = level(&c, "premier", base);
        assert!(steep.0 > base.0 && gentle.0 < base.0);
        assert!(level(&c, "invite", (70, 82)).0 < 70 - 3, "gentle lowers the top more");
        set(&mut c, "normal").unwrap();
        c.year = 2007;
        assert_eq!(level(&c, "premier", base), (67, 79), "three years on");
    }

    #[test]
    fn rivals_grow_over_a_season_steep_more() {
        let mut gentle = super::super::new_career("c-1", "cstrike", 1);
        set(&mut gentle, "gentle").unwrap();
        let mut steep = gentle.clone();
        set(&mut steep, "steep").unwrap();
        let (g0, s0) = (total(&gentle, "ns"), total(&steep, "ns"));
        let (mut gn, mut sn) = (0, 0);
        for w in 1..=7 {
            gn += after_week(&mut gentle, &format!("w{w}"));
            sn += after_week(&mut steep, &format!("w{w}"));
        }
        assert!(sn > gn, "{sn} > {gn}");
        assert!(total(&steep, "ns") >= s0 && total(&gentle, "ns") >= g0);
        assert_eq!(total(&steep, "bh"), total(&gentle, "bh"), "yours don't grow from this");
    }
}
