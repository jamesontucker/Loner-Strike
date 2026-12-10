//! How long a career is (the user's decision, 2026-12-10): when it starts, and how long its
//! seasons are. Both are picked on the New career screen and kept in the save.
//!
//! - **Start year**: spring 2003 to spring 2007 (default 2004). A later start finds a world that
//!   already has a past (past.rs): the league's earlier seasons and champions, veterans a few
//!   years older (some retired, new talent in their place), rivalries from those seasons, news
//!   that remembers them, and the year's rules (MR12 or MR15) and map pool from the first night.
//!   The 2007 finale and the Hall of Fame work the same; the Hall entry keeps the start year and
//!   the length, so short careers compare fairly.
//! - **Short seasons**: 6 league weeks instead of 8, then the same semifinals and final.
//!   Divisions of **six clans**: a five-week round robin (everyone meets everyone once) and the
//!   positional week 6 (1st v 2nd, 3rd v 4th, 5th v 6th by the table), then 1 v 4 and 2 v 3. It's
//!   the normal season's shape with two clans fewer, so the table stays fair: every clan plays
//!   the same six league matches, meets each other clan once, and the playoffs, relegation and
//!   the ladder read it the same way. (Eight clans in six weeks would leave each clan one
//!   opponent short, so who you missed would decide places; two groups of four would need a
//!   second table and cross-group seeding.)
//! - **What goes with the weeks**: a short season keeps a normal season's totals where they're
//!   counted by the season (`per_week` raises a weekly amount by 8/6, `span` shortens a gap in
//!   weeks by 6/8): the roster lock is the last two league weeks (after week 4), the fund's weekly
//!   money in and out, the sponsor's weekly pay, rivals' growth over a season, how often Living
//!   world things happen and the quiet after a bad one, rivalries cooling, a cup every two weeks,
//!   Real time's reschedules and vacation days a season. What happens night by night stays as it
//!   is: each week from the second still has its rest night and scrim before the match, so
//!   burnout, rest and scrims follow the week, and poaching's warning week and offer still fit
//!   (week 2 to the lock). On Real time a short season is two match nights fewer on the calendar.
//! - **Changing it**: neither changes mid-career, except short to normal between two seasons
//!   (the next season then has eight clans; never back).
//!
//! State: career extra "startYear" (2003-2007) and "length" ("normal" / "short"). A career from
//! before has neither: spring 2004, normal.

use super::save::Career;
use serde_json::{json, Value};

pub const YEARS: [u32; 5] = [2003, 2004, 2005, 2006, 2007];
pub const DEFAULT_YEAR: u32 = 2004;
pub const LENGTHS: &[&str] = &["normal", "short"];
/// League weeks in a season (the round robin and the positional week)
pub const NORMAL_WEEKS: u32 = 8;
pub const SHORT_WEEKS: u32 = 6;
/// The playoff nights after the league weeks (a semifinal and a final, if you get there)
pub const PLAYOFF_NIGHTS: u32 = 2;
/// A match week's evening at a typical mix (about half the matches played, the rest watched or
/// skipped, a scrim now and then, the Locker room and the menus), in minutes
pub const MINUTES_PER_NIGHT: u32 = 26;

pub fn start_year(c: &Career) -> u32 {
    c.extra.get("startYear").and_then(|v| v.as_u64()).map(|y| y as u32).filter(|y| YEARS.contains(y)).unwrap_or(DEFAULT_YEAR)
}

/// Short seasons picked (the setting: a season already running keeps its own size, `season_weeks`)
pub fn short(c: &Career) -> bool {
    c.extra.get("length").and_then(|v| v.as_str()) == Some("short")
}

pub fn length(c: &Career) -> &'static str {
    if short(c) {
        "short"
    } else {
        "normal"
    }
}

/// League weeks for a season made now (by the setting)
pub fn weeks_for(short: bool) -> u32 {
    if short {
        SHORT_WEEKS
    } else {
        NORMAL_WEEKS
    }
}

/// The clans in a division for a season made now (you among them): as many as its league weeks
pub fn division_size(c: &Career) -> usize {
    weeks_for(short(c)) as usize
}

/// The round-robin weeks for this many clans (an odd count has a bye a week)
pub fn round_robin_weeks(clans: usize) -> u32 {
    (clans + clans % 2).saturating_sub(1) as u32
}

/// The league weeks of the season running now (its round robin and the positional week), else
/// of the next one by the setting
pub fn season_weeks(c: &Career) -> u32 {
    match c.league.as_ref().filter(|s| s.clans.len() >= 4) {
        Some(s) => round_robin_weeks(s.clans.len()) + 1,
        None => weeks_for(short(c)),
    }
}

/// A weekly amount (money, a chance) so a season adds up to a normal season's: x 8 / weeks, rounded
pub fn per_week(c: &Career, normal: i32) -> i32 {
    let w = season_weeks(c) as i32;
    if w >= NORMAL_WEEKS as i32 {
        return normal;
    }
    (normal * NORMAL_WEEKS as i32 * 2 + w * normal.signum()) / (2 * w)
}

/// A gap in weeks (a cooldown, the weeks between cups) in a season's terms: x weeks / 8, rounded,
/// at least one
pub fn span(c: &Career, normal: u32) -> u32 {
    let w = season_weeks(c);
    if w >= NORMAL_WEEKS {
        return normal;
    }
    ((normal * w * 2 + NORMAL_WEEKS) / (2 * NORMAL_WEEKS)).max(1)
}

/// A per-season allowance (Real time's reschedules, vacation days) in a season's terms
pub fn per_season(c: &Career, normal: u64) -> u64 {
    // (a season on the calendar: its league weeks and the playoffs)
    let w = season_weeks(c) as u64 + PLAYOFF_NIGHTS as u64;
    let n = NORMAL_WEEKS as u64 + PLAYOFF_NIGHTS as u64;
    if w >= n {
        return normal;
    }
    ((normal * w * 2 + n) / (2 * n)).max(1)
}

/// The roster lock: after this week nobody new joins until the season ends (the last two league
/// weeks are locked: after week 6, or week 4 in a short season)
pub fn lock_week(c: &Career) -> u32 {
    season_weeks(c).saturating_sub(2).max(2)
}

/// Which of the year's pool slots (era.rs `pool`, eight a year) a league week plays (`w0` from 0).
/// A normal season plays them in order; a short one starts two later each season, so a year still
/// goes through every map in the pool
pub fn map_slot(season: &str, w0: usize, league_weeks: u32) -> usize {
    if league_weeks >= NORMAL_WEEKS {
        return w0;
    }
    let si = super::ladder::SEASONS.iter().position(|s| *s == season).unwrap_or(0);
    w0 + (NORMAL_WEEKS - league_weeks) as usize * si
}

/// The choices at the start (checked): the year and the length
pub fn set(c: &mut Career, year: u32, length: &str) -> Result<(), String> {
    if !YEARS.contains(&year) {
        return Err(crate::i18n::Msg::new("career.badStartYear", "A career starts in one of the years 2003 to 2007.").en());
    }
    if !LENGTHS.contains(&length) {
        return Err(crate::i18n::Msg::new("career.badLength", "Seasons are normal or short.").en());
    }
    c.extra.insert("startYear".into(), json!(year));
    c.extra.insert("length".into(), json!(length));
    Ok(())
}

/// Short seasons to normal ones, between two seasons only (the next season has eight clans);
/// never back
pub fn to_normal(c: &mut Career) -> Result<(), String> {
    if !short(c) {
        return Err(crate::i18n::Msg::new("career.alreadyNormal", "This career's seasons are already normal length.").en());
    }
    if c.league.as_ref().is_some_and(|s| s.ended.is_empty()) {
        return Err(crate::i18n::Msg::new("career.lengthBetween", "Seasons can go back to normal length between two seasons: when this one is over.").en());
    }
    c.extra.insert("length".into(), json!("normal"));
    c.extra.insert("wasShort".into(), json!({"season": c.season, "year": c.year}));
    Ok(())
}

/// Seasons from the start year's spring to the end of 2007, the era's finale
pub fn seasons_to_finale(year: u32) -> u32 {
    (super::era::FINALE_YEAR + 1).saturating_sub(year) * super::ladder::SEASONS.len() as u32
}

/// About how long a career is to the finale: its seasons, the hours at a typical mix, and on Real
/// time (with `nights` match nights a week) the months on the calendar
pub fn estimate(year: u32, short: bool, nights: u32) -> Value {
    let seasons = seasons_to_finale(year);
    let per_season = weeks_for(short) + PLAYOFF_NIGHTS;
    let total = seasons * per_season;
    let hours = (total * MINUTES_PER_NIGHT) as f64 / 60.0;
    let months = total as f64 / nights.clamp(1, 7) as f64 / (365.25 / 12.0 / 7.0);
    json!({"seasons": seasons, "nights": total, "hours": (hours * 10.0).round() / 10.0, "months": (months * 10.0).round() / 10.0})
}

/// What the New career screen needs to show the length as you choose (the same sums as `estimate`)
pub fn choices() -> Value {
    json!({
        "years": YEARS, "default": DEFAULT_YEAR, "lengths": LENGTHS, "finale": super::era::FINALE_YEAR,
        "seasonsPerYear": super::ladder::SEASONS.len(), "weeks": {"normal": NORMAL_WEEKS, "short": SHORT_WEEKS},
        "clans": {"normal": NORMAL_WEEKS, "short": SHORT_WEEKS}, "playoffNights": PLAYOFF_NIGHTS, "minutesPerNight": MINUTES_PER_NIGHT,
        "lockWeek": {"normal": NORMAL_WEEKS - 2, "short": SHORT_WEEKS - 2},
    })
}

/// For the career view
pub fn view(c: &Career) -> Value {
    let nights = super::pace::days(c).len().max(1) as u32;
    json!({
        "startYear": start_year(c), "length": length(c), "weeks": season_weeks(c), "clans": c.league.as_ref().map(|s| s.clans.len()),
        "lockWeek": lock_week(c), "toNormal": short(c) && c.league.as_ref().is_none_or(|s| !s.ended.is_empty()),
        "wasShort": c.extra.get("wasShort").cloned(), "estimate": estimate(start_year(c), short(c), nights),
    })
}

#[cfg(test)]
mod tests {
    use super::super::{league, new_career, new_career_with, season, Start};
    use super::*;
    use std::collections::BTreeMap;

    fn short_career(id: &str, year: u32) -> Career {
        new_career_with(id, "cstrike", 1, &Start { year, short: true })
    }

    /// Plays the season to its end by the quick model (your nights at 16-10), for the schedule
    fn finish(c: &mut Career) {
        c.league.as_mut().unwrap().level = "quick".into();
        for _ in 0..20 {
            let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
            let o = super::super::save::Outcome { score: [16, 10], how: "play".into(), ..Default::default() };
            c.night_mut(&n.id).unwrap().state = "done".into();
            season::after_my_night(c, &n, &o);
        }
    }

    /// Every clan plays the same count, meets every other clan once in the round robin, and nobody
    /// plays twice in a week
    fn fair(s: &season::Season, rr: u32) {
        let mut count: BTreeMap<&str, u32> = BTreeMap::new();
        let mut pairs = std::collections::BTreeSet::new();
        for w in 1..=rr + 1 {
            let mut seen = std::collections::BTreeSet::new();
            for f in s.fixtures.iter().filter(|f| f.stage == "league" && f.week == w) {
                assert!(seen.insert(f.a.as_str()) && seen.insert(f.b.as_str()), "week {w}: nobody twice");
                *count.entry(&f.a).or_default() += 1;
                *count.entry(&f.b).or_default() += 1;
                if w <= rr {
                    let k = if f.a < f.b { (f.a.clone(), f.b.clone()) } else { (f.b.clone(), f.a.clone()) };
                    assert!(pairs.insert(k), "a pair once in the round robin");
                }
            }
            assert_eq!(seen.len(), s.clans.len(), "week {w}: everyone plays");
        }
        let n = s.clans.len();
        assert_eq!(pairs.len(), n * (n - 1) / 2, "everyone met everyone");
        assert!(count.values().all(|&k| k == rr + 1), "the same count for every clan: {count:?}");
        assert_eq!(count.len(), n);
    }

    #[test]
    fn both_lengths_make_fair_schedules() {
        for (short, clans, weeks) in [(false, 8, 8), (true, 6, 6)] {
            let mut c = new_career_with("c-fair", "cstrike", 1, &Start { year: 2004, short });
            assert_eq!(c.league.as_ref().unwrap().clans.len(), clans);
            assert_eq!(season_weeks(&c), weeks);
            assert_eq!(c.nights.iter().filter(|n| n.kind == "match").count(), weeks as usize - 1, "your round-robin nights");
            finish(&mut c);
            let s = c.league.clone().unwrap();
            assert!(!s.ended.is_empty(), "the season ends");
            fair(&s, weeks - 1);
            // the positional week by the table, then the semifinals and the final after it
            assert_eq!(s.fixtures.iter().filter(|f| f.week == weeks).count(), clans / 2);
            assert!(s.fixtures.iter().filter(|f| f.stage == "semi").all(|f| f.week == weeks + 1));
            assert!(s.fixtures.iter().filter(|f| f.stage == "final").all(|f| f.week == weeks + 2));
            assert_eq!(s.fixtures.iter().filter(|f| f.stage == "semi").count(), 2);
            // every week's news, the playoffs' too
            let news: Vec<u32> = s.news.iter().filter(|n| n.key == "news.week").map(|n| n.week).collect();
            assert!((1..=weeks).all(|w| news.contains(&w)), "{news:?}");
            // each week from the second: a rest night and a scrim before the match (burnout and rest
            // go by the week)
            for w in 2..weeks {
                assert!(c.night(&format!("s{w}")).is_some() && c.night(&format!("r{w}")).is_some(), "week {w}");
            }
        }
    }

    #[test]
    fn short_seasons_through_the_ladder_stay_six_clans() {
        let mut c = short_career("c-ladder-s", 2004);
        finish(&mut c);
        assert_eq!(c.league.as_ref().unwrap().ended, "champions");
        super::super::ladder::next_season(&mut c, &|m| m.to_string()).unwrap();
        let s = c.league.clone().unwrap();
        assert_eq!((s.division.as_str(), s.clans.len()), ("main", 6));
        assert_eq!(c.others.iter().filter(|o| o.extra.get("division").and_then(|v| v.as_str()) == Some("main")).count(), 5);
        // a short season to normal between seasons: refused while it runs, then eight clans
        assert!(to_normal(&mut c).is_err());
        finish(&mut c);
        to_normal(&mut c).unwrap();
        assert!(to_normal(&mut c).is_err(), "never back, never twice");
        super::super::ladder::next_season(&mut c, &|m| m.to_string()).unwrap();
        let s = c.league.clone().unwrap();
        assert_eq!(s.clans.len(), 8);
        assert_eq!(season_weeks(&c), 8);
        let div = s.division.clone();
        if div != "open" {
            // (the division's five from before, and two more made to fill it, no name twice)
            let made: Vec<String> = c.others.iter().filter(|o| o.extra.get("division").and_then(|v| v.as_str()) == Some(div.as_str())).map(|o| o.name.clone()).collect();
            assert!(made.len() >= 7);
            let mut m2 = made.clone();
            m2.sort();
            m2.dedup();
            assert_eq!(m2.len(), made.len());
        }
        finish(&mut c);
        fair(c.league.as_ref().unwrap(), 7);
    }

    #[test]
    fn short_open_keeps_the_rival_and_a_takeover_keeps_basement_heroes() {
        let c = short_career("c-open-s", 2004);
        let s = c.league.as_ref().unwrap();
        assert!(s.clans.contains(&super::super::world::RIVAL.id.to_string()));
        assert_eq!(s.clans.len(), 6);
        let mut t = short_career("c-take-s", 2004);
        super::super::takeover::take_over(&mut t, "lb", &|m| m.to_string()).unwrap();
        let s = t.league.as_ref().unwrap();
        assert_eq!(s.clans.len(), 6);
        assert_eq!(s.clans[0], "lb");
        assert!(s.clans.contains(&"bh".to_string()), "Basement Heroes in the taken clan's place");
        assert!(s.clans.contains(&s.rival), "the rival plays in the league");
    }

    #[test]
    fn weekly_things_scale_so_a_season_adds_up_the_same() {
        let n = new_career("c-n", "cstrike", 1);
        let s = short_career("c-s", 2004);
        assert_eq!((lock_week(&n), lock_week(&s)), (6, 4));
        assert_eq!((per_week(&n, 8), per_week(&s, 8)), (8, 11));
        assert_eq!((per_week(&n, 2), per_week(&s, 2), per_week(&s, 0), per_week(&s, -8)), (2, 3, 0, -11));
        assert_eq!((span(&n, 3), span(&s, 3), span(&s, 2), span(&s, 1)), (3, 2, 2, 1));
        assert_eq!((per_season(&n, 14), per_season(&s, 14), per_season(&s, 3)), (14, 11, 2));
        // a season's sponsor money about the same: 8 weeks x $10 vs 6 x $13
        assert!((6 * per_week(&s, 10) - 80).abs() <= 3);
        // the roster lock and the transfers view
        assert_eq!(super::super::transfers::view(&s)["lockWeek"], json!(4));
        // the week's maps: a short year still goes through every map in the pool
        let mut slots = std::collections::BTreeSet::new();
        for season in super::super::ladder::SEASONS {
            for w0 in 0..6 {
                slots.insert(map_slot(season, w0, 6) % 8);
            }
        }
        assert_eq!(slots.len(), 8);
        assert_eq!((0..8).map(|w| map_slot("winter", w, 8)).collect::<Vec<_>>(), (0..8).collect::<Vec<_>>(), "a normal season as before");
    }

    #[test]
    fn the_year_brings_its_rules_and_its_pool() {
        for year in YEARS {
            for short in [false, true] {
                let c = new_career_with(&format!("c-y{year}"), "cstrike", 1, &Start { year, short });
                assert_eq!((c.year, c.season.as_str(), c.week), (year, "spring", 1));
                assert_eq!(start_year(&c), year);
                let rounds = super::super::era::maxrounds(year, "spring");
                assert_eq!(rounds, if year <= 2004 { 24 } else { 30 }, "MR12 until winter 2004, then MR15");
                assert_eq!(season::rounds(c.league.as_ref().unwrap()), rounds);
                assert!(c.nights.iter().filter(|n| n.kind == "match").all(|n| n.maxrounds == rounds), "{year}");
                // every league week's map from that year's pool
                let pool = super::super::era::pool(year);
                for f in c.league.as_ref().unwrap().fixtures.iter() {
                    assert!(pool.contains(&f.map.as_str()), "{year}: {} not in {pool:?}", f.map);
                }
                let w1 = c.night("w1").unwrap();
                assert_eq!(w1.map, pool[map_slot("spring", 0, weeks_for(short)) % pool.len()]);
            }
        }
    }

    #[test]
    fn the_estimate() {
        let e = estimate(2004, false, 2);
        assert_eq!(e["seasons"], json!(16));
        // 16 seasons of 10 nights at 26 minutes: about 70 hours; two nights a week: about 18 months
        assert!((e["hours"].as_f64().unwrap() - 69.3).abs() < 0.1, "{e}");
        assert!((e["months"].as_f64().unwrap() - 18.4).abs() < 0.1, "{e}");
        let s = estimate(2004, true, 2);
        assert!(s["hours"].as_f64() < e["hours"].as_f64() && s["months"].as_f64() < e["months"].as_f64());
        assert_eq!(estimate(2007, false, 2)["seasons"], json!(4));
        assert_eq!(estimate(2003, true, 3)["seasons"], json!(20));
        assert_eq!(seasons_to_finale(2004), 16);
    }

    #[test]
    fn old_saves_and_bad_choices() {
        // a career from before has neither: spring 2004, normal, eight clans
        let mut c = new_career("c-old", "cstrike", 1);
        c.extra.remove("startYear");
        c.extra.remove("length");
        let text = serde_json::to_string(&c).unwrap();
        let back: Career = serde_json::from_str(&text).unwrap();
        assert_eq!((start_year(&back), length(&back), season_weeks(&back), lock_week(&back)), (2004, "normal", 8, 6));
        assert_eq!(back.league.as_ref().unwrap().clans.len(), 8);
        // an older season's table still runs on: week 7 then the positional week 8
        let mut b = back.clone();
        finish(&mut b);
        fair(b.league.as_ref().unwrap(), 7);
        assert!(set(&mut c, 2002, "normal").is_err());
        assert!(set(&mut c, 2008, "normal").is_err());
        assert!(set(&mut c, 2005, "long").is_err());
        set(&mut c, 2005, "short").unwrap();
        assert_eq!((start_year(&c), length(&c)), (2005, "short"));
        let _ = league::standings(&[], &[]);
    }
}
