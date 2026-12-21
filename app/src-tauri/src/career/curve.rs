//! Rival skill (CAREER-PLAN.md 9.4b): a curve, not one level. Easier at the bottom, tougher at the
//! top, the other clans getting better over a season and over the years. The setting (Gentle /
//! Normal / Steep) moves the whole curve; each clan still has its own form and growth (people.rs).
//!
//! - **Where it starts**: the CXL's clans as written, shifted by the setting when the
//!   career starts (Gentle -5, Steep +4 on aim, reflexes, nerve and teamwork).
//! - **Up the ladder**: a division's new clans are made around its level (ladder.rs), moved by the
//!   setting (Gentle lower, Steep higher, more so the higher the division), plus a point a year
//!   since the career's start (2004 unless it started in another year, length.rs) on Normal (half
//!   on Gentle, one and a half on Steep).
//! - **Over a season**: after each of your match nights, every starter of the other clans in your
//!   league may get a point in one skill (Gentle 15%, Normal 30%, Steep 45%; seeded; raised by
//!   8/6 in a short season, so a season's growth is the same).
//! - **At the World Cyber Gathering**: the six world clans are made around their own level, moved by the
//!   setting (Gentle -7, Steep +3) but not by the years: the world's best are as good in any year.
//! - **Gentle's soft top**: on Gentle, a rival bot's skill in the brain (its profile plus what its
//!   personality adds) above 82 counts half (100 plays as 91), so no rival reaches the full pro
//!   end (95). Career nights only (BotProfile_Career.db); yours play as they are, and Quick play's
//!   styles (gm_botstyle's profiles) never go through it.
//! - Changing it mid-career changes what comes next, never what's done.

use super::save::Career;
use serde_json::json;

pub const SETTINGS: &[&str] = &["gentle", "normal", "steep"];

/// Where the setting is kept: career extra "rivalSkill". (It was "rivals" before 2.0.0's cut 9, the
/// key rivalry.rs keeps its clans under: a career kept the one written last, so a rivalry could
/// turn Gentle into Normal and picking a setting could wipe the rivalries. An older save's setting
/// still at "rivals" is read from there and moved on the next set or rivalry change.)
pub const KEY: &str = "rivalSkill";
const OLD_KEY: &str = "rivals";

pub fn setting(c: &Career) -> &str {
    match c.extra.get(KEY).or_else(|| c.extra.get(OLD_KEY)).and_then(|v| v.as_str()) {
        Some("gentle") => "gentle",
        Some("steep") => "steep",
        _ => "normal",
    }
}

pub fn set(c: &mut Career, to: &str) -> Result<(), String> {
    if !SETTINGS.contains(&to) {
        return Err(crate::i18n::Msg::new("career.badRivals", "That isn't a Rival skill setting.").en());
    }
    c.extra.insert(KEY.into(), json!(to));
    // (an older save's setting under rivalry.rs's key: gone, the rivalries' own data left alone)
    if c.extra.get(OLD_KEY).is_some_and(|v| v.is_string()) {
        c.extra.remove(OLD_KEY);
    }
    Ok(())
}

/// An older save's setting kept where rivalry.rs is about to write (rivalry.rs entry): moved to
/// its own key first, so the rivalry doesn't turn Gentle or Steep into Normal
pub fn keep_old_setting(c: &mut Career) {
    if c.extra.get(KEY).is_none() {
        if let Some(old) = c.extra.get(OLD_KEY).and_then(|v| v.as_str()).filter(|v| SETTINGS.contains(v)).map(String::from) {
            c.extra.insert(KEY.into(), json!(old));
        }
    }
}

/// A save whose setting a rivalry wrote over (before cut 9): the last one picked in League, from
/// the journal, else Normal (what it has played as since). Read when the career loads (mod.rs load).
pub fn recover(c: &mut Career, journal: &str) {
    if c.extra.get(KEY).is_some() || c.extra.get(OLD_KEY).is_some_and(|v| v.is_string()) {
        return;
    }
    let last = journal
        .lines()
        .filter(|l| l.contains("\"rivals\""))
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|e| e["what"] == "rivals")
        .filter_map(|e| e["to"].as_str().filter(|t| SETTINGS.contains(t)).map(String::from))
        .last();
    if let Some(to) = last {
        c.extra.insert(KEY.into(), json!(to));
    }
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

/// The World Cyber Gathering's level moved by the setting (worlds.rs): no year term, the world's best are
/// the world's best whatever the year. Gentle -7 puts their full-pro share near Gentle Invite's.
pub fn worlds_shift(c: &Career) -> i32 {
    match setting(c) {
        "gentle" => -7,
        "steep" => 3,
        _ => 0,
    }
}

/// Where Gentle's soft top starts: a bot's skill in the brain (after its personality) above it
/// counts half, so the very best play at 91, under the full pro end (95, LsHumanPro).
pub const GENTLE_KNEE: u8 = 82;

/// The brain's weight for a bot's personality at gm_personality (cs_bot_ls.cpp LsPersonWeight):
/// 0.6 at 100, at most 0.9
fn person_weight(personality: u32) -> f32 {
    let p = personality as f32 / 100.0;
    (0.6 * p + if p > 1.0 { -0.3 * (p - 1.0) } else { 0.0 }).clamp(0.0, 0.9)
}

/// What a bot's personality adds to its skill in the brain (cs_bot_ls.cpp LsSkill), in skill
/// points: gm_people's skill trait, which a Career player gets from the aim in [people]
/// (gm_people.sma align_skill: newbie under 50, average under 65, good under 78, else pro).
/// At gm_personality 100: -15, -5, +5, +15.
pub fn personality_add(aim: u8, personality: u32) -> f32 {
    let t = match aim {
        0..=49 => 0.0,
        50..=64 => 1.0,
        65..=77 => 2.0,
        _ => 3.0,
    };
    100.0 * 0.5 * person_weight(personality) * (t / 3.0 - 0.5)
}

/// A bot's profile skill tonight (night.rs profile_skill) with Gentle's soft top on the other
/// clans: its skill in the brain (the profile plus `add`, its personality: personality_add) above
/// GENTLE_KNEE counts half, and the profile is lowered to give that. So no rival on Gentle plays
/// at 95 or more in the brain (the full pro end), personality and all. Career only (night.rs
/// profile_db, BotProfile_Career.db); Normal and Steep, your own clan and a trialist as they are.
pub fn soft_top(c: &Career, clan: &str, skill: u8, add: f32) -> u8 {
    if setting(c) != "gentle" || clan == c.clan.id || clan == super::tryouts::TRIAL {
        return skill;
    }
    let knee = GENTLE_KNEE as f32;
    let brain = (skill as f32 + add).clamp(0.0, 100.0);
    if brain <= knee {
        return skill;
    }
    let soft = knee + (brain - knee) / 2.0;
    ((soft - add).round().clamp(0.0, 100.0) as u8).min(skill)
}

/// The skill the brain plays a profile at (LsSkill: the profile plus the personality, 0-100)
pub fn brain_skill(profile: u8, add: f32) -> f32 {
    (profile as f32 + add).clamp(0.0, 100.0)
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
    fn the_setting_and_the_rivalries_keep_apart_and_older_saves_read() {
        use super::super::rivalry;
        // a new career: the rivalries from the world's past and the setting both kept
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        rivalry::add(&mut c, "ns", 35, "");
        set(&mut c, "gentle").unwrap();
        assert_eq!((setting(&c), rivalry::heat(&c, "ns")), ("gentle", 35), "picking it keeps the rivalries");
        rivalry::add(&mut c, "sr", 20, "");
        assert_eq!(setting(&c), "gentle", "a rivalry keeps the setting");
        // an older save: the setting under "rivals", no rivalries yet
        let mut old = super::super::new_career("c-2", "cstrike", 1);
        old.extra.remove(KEY);
        old.extra.insert("rivals".into(), json!("steep"));
        let old = super::super::save::from_text(&super::super::save::to_text(&old).unwrap()).unwrap();
        assert_eq!(setting(&old), "steep", "read from where it was");
        let mut o2 = old.clone();
        rivalry::add(&mut o2, "ns", 10, "");
        assert_eq!((setting(&o2), rivalry::heat(&o2, "ns")), ("steep", 10), "the first rivalry moves it, not wipes it");
        let mut o3 = old.clone();
        set(&mut o3, "normal").unwrap();
        assert_eq!((setting(&o3), o3.extra.get("rivals")), ("normal", None));
        // an older save a rivalry already wrote over: the last pick in the journal, else Normal
        let mut lost = super::super::new_career("c-3", "cstrike", 1);
        lost.extra.remove(KEY);
        rivalry::add(&mut lost, "ns", 35, "");
        let mut none = lost.clone();
        recover(&mut none, "");
        assert_eq!((setting(&none), none.extra.get(KEY)), ("normal", None));
        recover(&mut lost, "{\"at\":1,\"what\":\"rivals\",\"to\":\"steep\"}\n{\"at\":2,\"what\":\"result\"}\n{\"at\":3,\"what\":\"rivals\",\"to\":\"gentle\"}\n");
        assert_eq!((setting(&lost), rivalry::heat(&lost, "ns")), ("gentle", 35));
        // and through the save folder, as the app loads it
        let d = std::env::temp_dir().join(format!("ls-curve-recover-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut lost = super::super::new_career("c-4", "cstrike", 1);
        lost.extra.remove(KEY);
        rivalry::add(&mut lost, "ns", 35, "");
        super::super::save::save_to(&d, &lost).unwrap();
        assert_eq!(setting(&super::super::save::load_from(&d).unwrap().0), "normal");
        super::super::save::journal(&d, json!({"at": 1, "what": "rivals", "to": "gentle"}));
        assert_eq!(setting(&super::super::save::load_from(&d).unwrap().0), "gentle");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_world_finals_move_with_the_setting_not_the_years() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        assert_eq!(worlds_shift(&c), 0, "Normal is the table");
        set(&mut c, "gentle").unwrap();
        assert_eq!(worlds_shift(&c), -7);
        c.year = 2007;
        assert_eq!(worlds_shift(&c), -7, "no year term");
        set(&mut c, "steep").unwrap();
        assert_eq!(worlds_shift(&c), 3);
    }

    #[test]
    fn gentle_softens_the_very_top_of_the_other_clans() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        let me = c.clan.id.clone();
        let pro = personality_add(90, 100);
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        assert!(near(pro, 15.0) && near(personality_add(40, 100), -15.0) && near(personality_add(70, 100), 5.0) && near(personality_add(60, 100), -5.0));
        assert!(near(personality_add(90, 0), 0.0));
        assert!((personality_add(90, 200) - 22.5).abs() < 0.01, "at most 0.9 weight");
        for s in ["normal", "steep"] {
            set(&mut c, s).unwrap();
            assert_eq!(soft_top(&c, "ns", 100, pro), 100, "{s} as it is");
        }
        set(&mut c, "gentle").unwrap();
        // (no personality: 100 plays as 91; with a pro's +15, the profile drops so it plays at 91 too)
        assert_eq!(soft_top(&c, "ns", 100, 0.0), 91);
        assert_eq!(soft_top(&c, "ns", 100, pro), 76);
        assert!((brain_skill(soft_top(&c, "ns", 100, pro), pro) - 91.0).abs() < 0.01);
        assert_eq!((soft_top(&c, "ns", 67, pro), soft_top(&c, "ns", 60, 0.0)), (67, 60), "at or below the knee in the brain: as it is");
        assert_eq!(soft_top(&c, &me, 100, pro), 100, "yours play as they are");
        assert_eq!(soft_top(&c, super::super::tryouts::TRIAL, 100, pro), 100, "a trialist plays for you");
        // never above 91.5 in the brain, never raised, and it never goes down as the profile goes up
        for personality in [0, 50, 100, 150, 200] {
            for aim in [40u8, 60, 70, 90] {
                let add = personality_add(aim, personality);
                for k in 0..=100u8 {
                    let got = soft_top(&c, "ns", k, add);
                    assert!(got <= k && brain_skill(got, add) < 92.0, "{personality} {aim} {k}");
                    assert!(k == 0 || got >= soft_top(&c, "ns", k - 1, add));
                }
            }
        }
    }

    /// The cap is Career's alone: Quick play's styles (gm_botstyle's BotProfile_<style>.db, made by
    /// setup/botprofile.rs) keep their full skill on every Rival skill setting, and soft_top is
    /// only used for BotProfile_Career.db (night.rs profile_db)
    #[test]
    fn quick_play_styles_keep_their_full_skill() {
        use crate::setup::botprofile::{builtin_styles, generate, reshape, Flavour};
        let top = |style: &str| -> i64 {
            let st = builtin_styles().into_iter().find(|s| s.name == style).unwrap();
            reshape(&generate(), &st, Flavour::Team, 1).lines().filter_map(|l| l.trim().strip_prefix("Skill = ").and_then(|v| v.trim().parse().ok())).max().unwrap()
        };
        // (Gods at 100, the others up to the roster's Ace, 95: past Gentle's 91 either way)
        assert_eq!(top("Gods"), 100);
        for style in ["LockedIn", "Matchmaking", "Hackers", "Veterans", "Pub"] {
            assert!(top(style) >= 95, "{style}: {}", top(style));
        }
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut uses = Vec::new();
        let mut dirs = vec![src.clone()];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") && std::fs::read_to_string(&p).unwrap_or_default().contains("curve::soft_top(") {
                    uses.push(p.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/"));
                }
            }
        }
        // (curve.rs, where it's made and tested, aside)
        uses.retain(|u| u != "career/curve.rs");
        assert_eq!(uses, ["career/night.rs"], "only the Career profile");
        assert_eq!(super::super::night::PROFILE, "BotProfile_Career.db");
    }

    /// Bot skill shares at the pro end (CAREER-PLAN.md 9.4b, tactics-research/YARDSTICK.md): the
    /// other clans of a division (or the World Cyber Gathering) over many careers. Without `shift`, the old
    /// World Cyber Gathering: Normal's level whatever the setting. Without `knee`, no soft top.
    /// Returns (mean profile, share 95+ on the profile, share 85+ in the brain, share 95+ in the
    /// brain), the brain's skill being the profile plus the personality at `personality`.
    fn pro_end(setting: &str, at: &str, year: u32, shift: bool, knee: bool, personality: u32, careers: usize) -> (f32, f32, f32, f32) {
        let (mut n, mut sum, mut pro, mut top_b, mut pro_b) = (0f32, 0f32, 0f32, 0f32, 0f32);
        for i in 0..careers {
            let mut c = super::super::new_career(&format!("c-dist{i}"), "cstrike", 1);
            set(&mut c, if !shift && at == "worlds" { "normal" } else { setting }).unwrap();
            c.year = year;
            let clans = if at == "worlds" { super::super::worlds::world_clans(&mut c) } else { super::super::ladder::clans_for(&mut c, at) };
            set(&mut c, setting).unwrap();
            for p in c.players.iter().filter(|p| clans.contains(&p.clan)) {
                let raw = super::super::night::profile_skill(p);
                let add = personality_add(p.stats.aim, personality);
                let k = if knee { soft_top(&c, &p.clan, raw, add) } else { raw };
                let b = brain_skill(k, add);
                n += 1.0;
                sum += k as f32;
                pro += (k >= 95) as u8 as f32;
                top_b += (b >= 85.0) as u8 as f32;
                pro_b += (b >= 95.0) as u8 as f32;
            }
        }
        (sum / n, pro / n, top_b / n, pro_b / n)
    }

    #[test]
    fn the_pro_end_per_setting() {
        let n = 120;
        let before = |s: &str, at: &str| pro_end(s, at, 2007, false, false, 100, n);
        let after = |s: &str, at: &str| pro_end(s, at, 2007, true, true, 100, n);
        // before: Gentle met the World Cyber Gathering's full pros as Normal does, many more than at its own Invite
        let wn = before("normal", "worlds");
        assert_eq!(before("gentle", "worlds"), wn);
        assert!(wn.1 > 0.25 && wn.3 > 0.5 && before("gentle", "invite").1 < 0.05, "{wn:?}");
        // the shift alone: Gentle's World Cyber Gathering about as tough as its Invite
        let (ws, is) = (pro_end("gentle", "worlds", 2007, true, false, 100, n), before("gentle", "invite"));
        assert!(ws.0 < wn.0 - 5.0 && (ws.1 - is.1).abs() < 0.04, "{ws:?} {is:?}");
        // with the soft top: no rival on Gentle at the full pro end in the brain, personality and
        // all, anywhere and at any personality setting
        for personality in [0, 100, 200] {
            for (at, year) in [("premier", 2007), ("invite", 2004), ("invite", 2007), ("worlds", 2007)] {
                let a = pro_end("gentle", at, year, true, true, personality, n);
                assert_eq!((a.1, a.3), (0.0, 0.0), "{at} {year} at {personality}");
            }
        }
        assert!(after("gentle", "invite").2 < before("gentle", "invite").2);
        // Normal as it was; Steep's World Cyber Gathering tougher than Normal's
        for at in ["invite", "worlds"] {
            assert_eq!(after("normal", at), before("normal", at), "{at}");
        }
        assert_eq!(after("steep", "invite"), before("steep", "invite"));
        assert!(after("steep", "worlds").1 > wn.1 + 0.1);
    }

    /// The table for the merge note: cargo test career::curve::tests::pro_end_table -- --ignored --nocapture
    #[test]
    #[ignore]
    fn pro_end_table() {
        let n = 2000;
        println!("mean profile / 95+ profile / 85+ in the brain / 95+ in the brain (profile + personality, gm_personality 100)");
        println!("| where | setting | before | World Finals shift only | after (shift + Gentle soft top) |");
        for (at, year) in [("premier", 2007), ("invite", 2004), ("invite", 2007), ("worlds", 2004), ("worlds", 2007)] {
            for s in SETTINGS {
                let f = |x: (f32, f32, f32, f32)| format!("{:.0} / {:.1}% / {:.0}% / {:.1}%", x.0, x.1 * 100.0, x.2 * 100.0, x.3 * 100.0);
                println!("| {at} {year} | {s} | {} | {} | {} |", f(pro_end(s, at, year, false, false, 100, n)), f(pro_end(s, at, year, true, false, 100, n)), f(pro_end(s, at, year, true, true, 100, n)));
            }
        }
        for personality in [0, 200] {
            let a = pro_end("gentle", "worlds", 2007, true, true, personality, n);
            println!("gentle worlds 2007 at gm_personality {personality}: {:.0} / {:.1}% / {:.0}% / {:.1}%", a.0, a.1 * 100.0, a.2 * 100.0, a.3 * 100.0);
        }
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
