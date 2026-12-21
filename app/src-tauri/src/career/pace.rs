//! Pace (CAREER-PLAN.md 9.4b): your own pace, or Real time, picked when a career starts.
//!
//! On Real time the match nights are on the real clock: your two nights a week at a local time
//! (default the era's Sunday and Wednesday, 7:30 pm). Each match night (World Cyber Gathering games too)
//! takes the next free slot in order, so an in-world week goes by every half real week.
//!
//! - A night opens 15 minutes before its time and has to be started by 15 minutes after
//!   (`OPEN_EARLY`, `GRACE`): played, watched, or skipped (your bench on the hidden server). Or
//!   say ahead that the bots play it (`auto`): it starts by itself at the time, or as soon as the
//!   app runs again if the computer was off.
//! - Missed (the app off, or you away) is a no-show: a forfeit, as back then. On Hardcore a
//!   no-show is a warning sign (consequences.rs), never a death by itself.
//! - The week's scrim is arranged in between and played any time before the match night; one
//!   still unplayed when the match night opens falls through.
//! - Rescheduling: asked at least three days ahead, three times a season, to a time within a week
//!   of the old one and before the next night; the other clan may say no (seeded).
//! - Vacation: up to 14 days a season, announced two days ahead; nights in it move past it.
//! - Short seasons (length.rs): two match nights fewer a season on the calendar, so two
//!   reschedules and 11 vacation days a season.
//! - Reminders: a desktop notification 30 minutes before and at the time, and a Discord webhook
//!   if you give one (kept beside the career, never in its file: exports don't carry it).
//! - Real time can be switched to your own pace, never back: the badge goes for good.
//!
//! State: the career's pace ("own" / "realtime") and extra "clock" {days, minute, vacations,
//! asked, season, lost, noShows}; each night's extra "at" (unix seconds), "auto", "moved",
//! "reminded".

use super::save::{Career, Night, Outcome};
use serde_json::{json, Value};

pub const OPEN_EARLY: u64 = 15 * 60;
pub const GRACE: u64 = 15 * 60;
pub const ASK_AHEAD: u64 = 3 * 86400;
pub const ASKS: u64 = 3;
pub const VACATION_DAYS: u64 = 14;
pub const VACATION_AHEAD: u64 = 2 * 86400;
/// The era's nights: Sunday and Wednesday (0 Sunday .. 6 Saturday), 7:30 pm
pub const DEFAULT_DAYS: [u8; 2] = [0, 3];
pub const DEFAULT_MINUTE: u32 = 19 * 60 + 30;

pub fn realtime(c: &Career) -> bool {
    c.pace == "realtime"
}

/// Seconds east of UTC at `t` (local time, with its summer time rules)
#[cfg(unix)]
pub fn offset(t: i64) -> i64 {
    // SAFETY: localtime_r only writes into the tm we pass
    unsafe {
        let tt = t as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&tt, &mut tm);
        tm.tm_gmtoff as i64
    }
}

#[cfg(windows)]
pub fn offset(t: i64) -> i64 {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime};
    // (unix seconds to a FILETIME: 100 ns since 1601)
    let ft = (t + 11_644_473_600) as u64 * 10_000_000;
    let utc_ft = FILETIME { dwLowDateTime: ft as u32, dwHighDateTime: (ft >> 32) as u32 };
    // SAFETY: each call only fills in the structs we pass
    unsafe {
        let mut utc: SYSTEMTIME = std::mem::zeroed();
        let mut local: SYSTEMTIME = std::mem::zeroed();
        if FileTimeToSystemTime(&utc_ft, &mut utc) == 0 || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) == 0 {
            return 0;
        }
        let mut lft: FILETIME = std::mem::zeroed();
        if SystemTimeToFileTime(&local, &mut lft) == 0 {
            return 0;
        }
        let l = ((lft.dwHighDateTime as u64) << 32) | lft.dwLowDateTime as u64;
        (l as i64 - ft as i64) / 10_000_000
    }
}

/// The next of your nights strictly after `after`: (unix seconds)
pub fn next_slot(after: u64, days: &[u8], minute: u32, off: &dyn Fn(i64) -> i64) -> Option<u64> {
    if days.is_empty() {
        return None;
    }
    let a = after as i64;
    let day0 = (a + off(a)).div_euclid(86400);
    (0..15).find_map(|d| {
        let day = day0 + d;
        // (1970-01-01 was a Thursday)
        let weekday = (day + 4).rem_euclid(7) as u8;
        if !days.contains(&weekday) {
            return None;
        }
        let local = day * 86400 + minute as i64 * 60;
        let t = local - off(local - off(a));
        (t > a).then_some(t as u64)
    })
}

fn clock(c: &Career) -> Value {
    c.extra.get("clock").cloned().unwrap_or_else(|| json!({}))
}

fn clock_mut(c: &mut Career) -> &mut Value {
    let v = c.extra.entry("clock").or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    v
}

pub fn days(c: &Career) -> Vec<u8> {
    let d: Vec<u8> = clock(c)["days"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).filter(|x| *x < 7).map(|x| x as u8).collect()).unwrap_or_default();
    if d.is_empty() {
        DEFAULT_DAYS.to_vec()
    } else {
        d
    }
}

pub fn minute(c: &Career) -> u32 {
    clock(c)["minute"].as_u64().map(|m| m as u32 % 1440).unwrap_or(DEFAULT_MINUTE)
}

/// Picked at the start: Real time with your nights (one to three days, a time of day)
pub fn set_up(c: &mut Career, pace: &str, nights: &[u8], minute: u32) -> Result<(), String> {
    match pace {
        "" | "own" => {
            c.pace = "own".into();
            Ok(())
        }
        "realtime" => {
            let mut d: Vec<u8> = nights.iter().copied().filter(|x| *x < 7).collect();
            d.sort();
            d.dedup();
            if d.is_empty() || d.len() > 3 {
                return Err(crate::i18n::Msg::new("career.pickNights", "Pick one to three nights a week for Real time.").en());
            }
            if minute >= 1440 {
                return Err(crate::i18n::Msg::new("career.badTime", "That isn't a time of day.").en());
            }
            c.pace = "realtime".into();
            let cl = clock_mut(c);
            cl["days"] = json!(d);
            cl["minute"] = json!(minute);
            Ok(())
        }
        _ => Err(crate::i18n::Msg::new("career.badPace", "That isn't a pace.").en()),
    }
}

/// Real time to your own pace (never back): the badge goes for good, the times go
pub fn to_own(c: &mut Career) -> Result<(), String> {
    if !realtime(c) {
        return Err(crate::i18n::Msg::new("career.alreadyOwnPace", "This career is already at your own pace.").en());
    }
    let (season, year) = (c.season.clone(), c.year);
    c.pace = "own".into();
    clock_mut(c)["lost"] = json!({"season": season, "year": year});
    for n in c.nights.iter_mut() {
        for k in ["at", "auto", "moved", "reminded"] {
            n.extra.remove(k);
        }
    }
    Ok(())
}

/// A night that's on the clock (match nights and World Cyber Gathering games)
pub fn scheduled_kind(n: &Night) -> bool {
    n.kind == "match" || n.kind == "lan" || n.kind == super::cups::KIND
}

pub fn at(n: &Night) -> Option<u64> {
    n.extra.get("at").and_then(|v| v.as_u64())
}

fn vacations(c: &Career) -> Vec<(u64, u64)> {
    clock(c)["vacations"].as_array().map(|a| a.iter().filter_map(|v| Some((v["from"].as_u64()?, v["to"].as_u64()?))).collect()).unwrap_or_default()
}

/// The season's counters start again with a new season
fn this_season(c: &mut Career) {
    let stamp = format!("{}-{}", c.season, c.year);
    if clock(c)["season"] != json!(stamp) {
        let cl = clock_mut(c);
        cl["season"] = json!(stamp);
        cl["asked"] = json!(0);
        cl["vacationDays"] = json!(0);
    }
}

/// Times for the match nights that have none yet, in order, each the next free slot after the
/// night before it (and after now), outside vacations. True when anything changed.
pub fn schedule(c: &mut Career, now: u64, off: &dyn Fn(i64) -> i64) -> bool {
    if !realtime(c) {
        return false;
    }
    this_season(c);
    let (days, minute, vac) = (days(c), minute(c), vacations(c));
    let mut last = now;
    let mut changed = hold_behind(c, now);
    for n in c.nights.iter_mut() {
        if n.state == "done" {
            if let Some(a) = at(n) {
                last = last.max(a);
            }
            continue;
        }
        if !scheduled_kind(n) {
            continue;
        }
        if let Some(a) = at(n) {
            last = last.max(a);
            continue;
        }
        let mut t = last;
        let slot = loop {
            let Some(s) = next_slot(t, &days, minute, off) else { break None };
            match vac.iter().find(|(f, to)| s >= *f && s <= *to) {
                Some((_, to)) => t = *to,
                None => break Some(s),
            }
        };
        if let Some(s) = slot {
            n.extra.insert("at".into(), json!(s));
            last = s;
            changed = true;
        }
    }
    changed
}

/// A night before them that isn't over: stopped (a crash, a quit, the bots' night held while the
/// game was open), or being played. A stopped scrim isn't one: it falls through when the match
/// night opens, as an unplayed one does (`due`).
fn blocker(c: &Career) -> Option<usize> {
    let i = c.nights.iter().position(|n| n.state != "done")?;
    let n = &c.nights[i];
    (n.state == "playing" || n.state == "simulating" || (n.state == "stopped" && n.kind != "scrim")).then_some(i)
}

/// While a night before them isn't over (`blocker`), the nights after it can't be played: once the
/// next one's time comes while it waits, the times after it are let go, and `schedule` gives them
/// the next free slots after now, in order (K-03: they waited on the clock, and when the stopped
/// night was finished days later, every one whose time had passed became a no-show at once).
/// True when anything changed.
fn hold_behind(c: &mut Career, now: u64) -> bool {
    let Some(first) = blocker(c) else { return false };
    let later = |n: &Night| n.state == "next" && scheduled_kind(n);
    if !c.nights.iter().skip(first + 1).filter(|n| later(n)).filter_map(at).any(|a| now >= a) {
        return false;
    }
    for n in c.nights.iter_mut().skip(first + 1).filter(|n| later(n)) {
        for k in ["at", "moved", "reminded"] {
            n.extra.remove(k);
        }
    }
    true
}

/// What the clock does now, for the first nights not played: a scrim that fell through (its match
/// night opened), a match night missed (a no-show), or one the bots should start. Returns the
/// night to start with bots, if any; the rest is done to the career here.
pub fn due(c: &mut Career, now: u64) -> Option<String> {
    if !realtime(c) {
        return None;
    }
    for _ in 0..c.nights.len() + 1 {
        let n = c.next_night()?.clone();
        // (a stopped scrim, dry run or tryout falls through like an unplayed one; anything else not
        // over holds the rest: hold_behind)
        if n.state != "next" && !(n.state == "stopped" && matches!(n.kind.as_str(), "scrim" | "dryrun" | "tryout")) {
            return None;
        }
        match n.kind.as_str() {
            "scrim" => {
                // (the match night after it opened: the scrim fell through)
                let opens = c.nights.iter().skip_while(|x| x.id != n.id).find(|x| scheduled_kind(x)).and_then(at).map(|a| a.saturating_sub(OPEN_EARLY));
                if opens.is_some_and(|o| now >= o) {
                    if let Some(x) = c.night_mut(&n.id) {
                        x.state = "done".into();
                        x.how = "declined".into();
                        x.note = "fellThrough".into();
                    }
                    super::story::say(c, "#clan", "*", "irc.scrimFellThrough", json!({"vs": c.clan_name(&n.vs)}), &n.id);
                    continue;
                }
                return None;
            }
            // (a dry run or a tryout you put on, not played by the time the match night after it
            // opens: it's called off, as you could have done, and the match night is the next one.
            // L-08: nothing behind it was looked at, so the match night became a no-show the moment
            // it was played or removed)
            "dryrun" | "tryout" => {
                let opens = c.nights.iter().skip_while(|x| x.id != n.id).find(|x| scheduled_kind(x)).and_then(at).map(|a| a.saturating_sub(OPEN_EARLY));
                if opens.is_some_and(|o| now >= o) {
                    c.nights.retain(|x| x.id != n.id);
                    continue;
                }
                return None;
            }
            // (a rest night passes on the clock: a day after the night before it)
            k if k == super::rest::KIND => {
                if super::rest::passes_now(c, &n, now) {
                    super::rest::pass(c, &n.id);
                    continue;
                }
                return None;
            }
            _ if scheduled_kind(&n) => {
                let a = at(&n)?;
                let auto = n.extra.get("auto").and_then(|v| v.as_bool()).unwrap_or(false);
                if auto && now >= a {
                    return Some(n.id.clone());
                }
                if now > a + GRACE {
                    return Some(format!("noshow:{}", n.id));
                }
                return None;
            }
            _ => return None,
        }
    }
    None
}

/// A no-show: the night lost by forfeit, nobody's lines
pub fn no_show(n: &Night) -> Outcome {
    let win = n.maxrounds / 2 + 1;
    Outcome { score: [0, win], map: n.map.clone(), how: "noshow".into(), ..Default::default() }
}

/// After a no-show: counted (Hardcore shows it as a warning; the channel's line is story::after_night's)
pub fn after_no_show(c: &mut Career, _n: &Night) {
    let cl = clock_mut(c);
    cl["noShows"] = json!(cl["noShows"].as_u64().unwrap_or(0) + 1);
    // (the line in #clan: story::after_night, the only thing the Locker room says about it)
}

pub fn no_shows(c: &Career) -> u64 {
    clock(c)["noShows"].as_u64().unwrap_or(0)
}

/// Whether a scheduled night may start now (opens 15 minutes before its time). Tryouts and scrims
/// aren't on the clock.
pub fn may_start(c: &Career, n: &Night, now: u64) -> Result<(), String> {
    if !realtime(c) || !scheduled_kind(n) {
        return Ok(());
    }
    match at(n) {
        Some(a) if now + OPEN_EARLY < a => Err(crate::i18n::Msg::new("career.notYet", "That night isn't on yet: it opens 15 minutes before its time.").en()),
        _ => Ok(()),
    }
}

/// The bots play it at the time (or not)
pub fn set_auto(c: &mut Career, night: &str, on: bool) -> Result<(), String> {
    let n = c.night_mut(night).filter(|n| scheduled_kind(n) && n.state == "next").ok_or_else(|| crate::i18n::Msg::new("career.notScheduled", "That night isn't on the clock.").en())?;
    n.extra.insert("auto".into(), json!(on));
    Ok(())
}

/// A seeded number for the career and a key (the other clan's answer)
fn roll(c: &Career, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in c.id.bytes().chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    (h ^ (h >> 13)).wrapping_mul(2246822519) % 100
}

/// Asks to move a match night: three days ahead, three times a season, within a week of its time
/// and between the nights around it. Whether they agreed (an asking that was refused still counts).
pub fn reschedule(c: &mut Career, night: &str, to: u64, now: u64) -> Result<bool, String> {
    if !realtime(c) {
        return Err(crate::i18n::Msg::new("career.notRealtime", "Only a Real time career has times to move.").en());
    }
    this_season(c);
    let i = c.nights.iter().position(|n| n.id == night && scheduled_kind(n) && n.state == "next").ok_or_else(|| crate::i18n::Msg::new("career.notScheduled", "That night isn't on the clock.").en())?;
    let old = at(&c.nights[i]).ok_or_else(|| crate::i18n::Msg::new("career.notScheduled", "That night isn't on the clock.").en())?;
    if now + ASK_AHEAD > old {
        return Err(crate::i18n::Msg::new("career.askAhead", "Moving a night has to be asked at least three days ahead.").en());
    }
    let asked = clock(c)["asked"].as_u64().unwrap_or(0);
    if asked >= super::length::per_season(c, ASKS) {
        return Err(crate::i18n::Msg::new("career.askedEnoughN", "You've asked to move {{n}} nights this season. The league says play them.").arg("n", asked).en());
    }
    if to < now + 3600 || to > old + 7 * 86400 {
        return Err(crate::i18n::Msg::new("career.moveWithinWeek", "Pick a time from an hour from now to a week after the night's own time.").en());
    }
    let before = c.nights[..i].iter().filter_map(at).max().unwrap_or(0);
    let after = c.nights[i + 1..].iter().filter(|n| scheduled_kind(n)).find_map(at);
    if to <= before || after.is_some_and(|a| to + 3600 > a) {
        return Err(crate::i18n::Msg::new("career.moveBetween", "Pick a time between your nights before and after it.").en());
    }
    clock_mut(c)["asked"] = json!(asked + 1);
    let vs = c.nights[i].vs.clone();
    let yes = roll(c, &format!("{night}/{asked}")) < 70;
    let theirs = c.players.iter().find(|p| p.clan == vs).map(|p| p.id.clone()).unwrap_or_else(|| "*".into());
    if yes {
        let n = &mut c.nights[i];
        n.extra.insert("at".into(), json!(to));
        n.extra.insert("moved".into(), json!(true));
        n.extra.remove("reminded");
    }
    let key = if yes { "irc.moveYes" } else { "irc.moveNo" };
    super::story::say(c, "#find-a-scrim", &theirs, key, json!({}), night);
    Ok(yes)
}

/// A vacation: two days ahead, up to 14 days a season; the match nights in it move past it
pub fn vacation(c: &mut Career, from: u64, to: u64, now: u64, off: &dyn Fn(i64) -> i64) -> Result<(), String> {
    if !realtime(c) {
        return Err(crate::i18n::Msg::new("career.notRealtime", "Only a Real time career has times to move.").en());
    }
    this_season(c);
    if from < now + VACATION_AHEAD || to <= from {
        return Err(crate::i18n::Msg::new("career.vacationAhead", "A vacation is announced at least two days ahead.").en());
    }
    let days = (to - from).div_ceil(86400);
    let used = clock(c)["vacationDays"].as_u64().unwrap_or(0);
    let max = super::length::per_season(c, VACATION_DAYS);
    if used + days > max {
        return Err(crate::i18n::Msg::new("career.vacationLonger", "That's more than the {{max}} days of vacation a season ({{left}} left).").arg("max", max).arg("left", max.saturating_sub(used)).en());
    }
    {
        let cl = clock_mut(c);
        cl["vacationDays"] = json!(used + days);
        let mut v = cl["vacations"].as_array().cloned().unwrap_or_default();
        v.push(json!({"from": from, "to": to}));
        cl["vacations"] = json!(v);
    }
    // (every night from the first in it gets a new time, in order)
    let first = c.nights.iter().position(|n| n.state != "done" && at(n).is_some_and(|a| a >= from));
    if let Some(f) = first {
        for n in c.nights[f..].iter_mut().filter(|n| n.state == "next") {
            n.extra.remove("at");
            n.extra.remove("moved");
            n.extra.remove("reminded");
        }
    }
    schedule(c, now, off);
    super::story::say(c, "#clan", "you", "irc.vacationBye", json!({"days": days}), "");
    let lead = super::story::voice(c, "celery", "lead");
    super::story::say(c, "#clan", &lead, "irc.vacationReply", json!({}), "");
    Ok(())
}

/// `reminder`'s minutes for a night that stopped and holds the next one up: that one is what to
/// finish (K-03)
pub const REMIND_BLOCKED: u64 = 1;

/// The reminder due now for the next night on the clock: (night, minutes before: 30 or 0), once each.
/// With a stopped night before it: (that night, REMIND_BLOCKED) half an hour before, as the next
/// one can't start (it gets a new time: hold_behind); nothing while a night before it is played.
pub fn reminder(c: &mut Career, now: u64) -> Option<(String, u64)> {
    if !realtime(c) {
        return None;
    }
    let n = c.nights.iter().find(|n| n.state == "next" && scheduled_kind(n))?;
    let a = at(n)?;
    let done: Vec<u64> = n.extra.get("reminded").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_u64()).collect()).unwrap_or_default();
    let step = if now >= a && now <= a + GRACE { 0 } else if now + 30 * 60 >= a && now < a { 30 } else { return None };
    if done.contains(&step) {
        return None;
    }
    let id = n.id.clone();
    let held = c.nights.iter().take_while(|x| x.id != id).find(|x| matches!(x.state.as_str(), "stopped" | "playing" | "simulating") && !(x.state == "stopped" && x.kind == "scrim")).map(|x| (x.id.clone(), x.state == "stopped"));
    let nm = c.night_mut(&id)?;
    let mut d = done;
    d.push(step);
    nm.extra.insert("reminded".into(), json!(d));
    match held {
        Some((b, true)) if step == 30 => Some((b, REMIND_BLOCKED)),
        Some(_) => None,
        None => Some((id, step)),
    }
}

/// For the page
pub fn view(c: &Career, now: u64) -> Value {
    let cl = clock(c);
    json!({
        "pace": if realtime(c) { "realtime" } else { "own" },
        "days": days(c), "minute": minute(c), "now": now,
        "openEarly": OPEN_EARLY, "grace": GRACE,
        "asked": cl["asked"].as_u64().unwrap_or(0), "asks": super::length::per_season(c, ASKS),
        "vacationDays": cl["vacationDays"].as_u64().unwrap_or(0), "vacationMax": super::length::per_season(c, VACATION_DAYS),
        "vacations": vacations(c).iter().map(|(f, t)| json!({"from": f, "to": t})).collect::<Vec<_>>(),
        "lost": cl.get("lost").cloned(), "noShows": no_shows(c),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // a fixed zone for the tests: UTC-5 all year
    fn est(_t: i64) -> i64 {
        -5 * 3600
    }

    fn career() -> Career {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        set_up(&mut c, "realtime", &[0, 3], DEFAULT_MINUTE).unwrap();
        c
    }

    // Monday 2026-12-07 12:00 local (UTC-5) = 17:00 UTC
    const MON_NOON: u64 = 1_796_662_800;

    fn local_weekday_minute(t: u64) -> (i64, i64) {
        let l = t as i64 + est(0);
        ((l.div_euclid(86400) + 4).rem_euclid(7), l.rem_euclid(86400) / 60)
    }

    #[test]
    fn slots_are_your_nights_at_your_time() {
        let a = next_slot(MON_NOON, &[0, 3], DEFAULT_MINUTE, &est).unwrap();
        assert_eq!(local_weekday_minute(a), (3, DEFAULT_MINUTE as i64), "Wednesday 7:30 pm");
        let b = next_slot(a, &[0, 3], DEFAULT_MINUTE, &est).unwrap();
        assert_eq!(local_weekday_minute(b), (0, DEFAULT_MINUTE as i64), "then Sunday");
        assert_eq!(b - a, 4 * 86400);
        assert!(next_slot(MON_NOON, &[], 0, &est).is_none());
        // the real zone's answer is a whole number of minutes
        assert_eq!(offset(1_765_000_000) % 60, 0);
    }

    #[test]
    fn match_nights_get_times_in_order_and_scrims_none() {
        let mut c = career();
        assert!(schedule(&mut c, MON_NOON, &est));
        let times: Vec<(String, Option<u64>)> = c.nights.iter().map(|n| (n.kind.clone(), at(n))).collect();
        assert!(times.iter().filter(|(k, _)| k == "scrim").all(|(_, a)| a.is_none()));
        let m: Vec<u64> = times.iter().filter_map(|(_, a)| *a).collect();
        assert!(!m.is_empty());
        assert!(m.windows(2).all(|w| w[0] < w[1]));
        assert!(!schedule(&mut c, MON_NOON, &est), "nothing new");
        let mut own = super::super::new_career("c-2", "cstrike", 1);
        assert!(!schedule(&mut own, MON_NOON, &est), "own pace has no clock");
    }

    #[test]
    fn opens_early_then_a_no_show_and_the_scrim_falls_through() {
        let mut c = career();
        schedule(&mut c, MON_NOON, &est);
        let m = c.nights.iter().find(|n| scheduled_kind(n)).unwrap().clone();
        let a = at(&m).unwrap();
        assert!(may_start(&c, &m, a - OPEN_EARLY - 60).is_err());
        assert!(may_start(&c, &m, a - OPEN_EARLY).is_ok());
        assert!(may_start(&c, &c.nights[0].clone(), MON_NOON).is_ok(), "the scrim any time");
        assert_eq!(due(&mut c, a - 3600), None);
        // the match night opened with the scrim unplayed: it fell through
        assert_eq!(due(&mut c, a - 60), None);
        assert_eq!(c.nights[0].state, "done");
        assert!(c.messages.iter().any(|x| x.key == "irc.scrimFellThrough"));
        assert_eq!(due(&mut c, a + GRACE + 1), Some(format!("noshow:{}", m.id)));
        let o = no_show(&m);
        assert_eq!(o.score, [0, m.maxrounds / 2 + 1]);
        after_no_show(&mut c, &m);
        assert_eq!(no_shows(&c), 1);
        // the bots play it when asked to
        set_auto(&mut c, &m.id, true).unwrap();
        assert_eq!(due(&mut c, a), Some(m.id.clone()));
    }

    #[test]
    fn rescheduling_rules() {
        let mut c = career();
        schedule(&mut c, MON_NOON, &est);
        let ids: Vec<(String, u64)> = c.nights.iter().filter_map(|n| at(n).map(|a| (n.id.clone(), a))).collect();
        let (id, a) = ids[1].clone();
        assert!(reschedule(&mut c, &id, a + 3600, a - 2 * 86400).is_err(), "three days ahead");
        assert!(reschedule(&mut c, &id, a + 8 * 86400, MON_NOON).is_err(), "within a week");
        assert!(reschedule(&mut c, &id, ids[2].1 + 60, MON_NOON).is_err(), "before the next night");
        let mut yes = 0;
        for _ in 0..3 {
            if reschedule(&mut c, &id, a + 3600, MON_NOON).unwrap() {
                yes += 1;
            }
        }
        assert!(reschedule(&mut c, &id, a + 7200, MON_NOON).is_err(), "three a season");
        if yes > 0 {
            assert_eq!(at(c.night(&id).unwrap()), Some(a + 3600));
        }
        assert_eq!(c.messages.iter().filter(|m| m.key == "irc.moveYes" || m.key == "irc.moveNo").count(), 3);
    }

    #[test]
    fn a_vacation_moves_the_nights_in_it() {
        let mut c = career();
        schedule(&mut c, MON_NOON, &est);
        let first = c.nights.iter().find_map(at).unwrap();
        assert!(vacation(&mut c, MON_NOON + 3600, MON_NOON + 86400 * 5, MON_NOON, &est).is_err(), "two days ahead");
        assert!(vacation(&mut c, first - 3600, first + 20 * 86400, MON_NOON, &est).is_err(), "14 days at most");
        vacation(&mut c, first - 3600, first + 6 * 86400, MON_NOON, &est).unwrap();
        let now_first = c.nights.iter().find_map(at).unwrap();
        assert!(now_first > first + 6 * 86400, "moved past it");
        assert!(c.messages.iter().any(|m| m.key == "irc.vacationBye"));
        assert!(vacation(&mut c, now_first + 86400, now_first + 9 * 86400, MON_NOON, &est).is_err(), "seven days left, eight asked");
    }

    #[test]
    fn a_stopped_night_holds_the_ones_after_it_and_is_what_gets_reminded() {
        // (K-03: the next match nights' times passed while the stopped one waited, and finishing it
        // made each a no-show at once)
        let mut c = career();
        schedule(&mut c, MON_NOON, &est);
        let ms: Vec<String> = c.nights.iter().filter(|n| scheduled_kind(n)).map(|n| n.id.clone()).collect();
        let first = c.nights.iter().position(|n| n.id == ms[0]).unwrap();
        for n in c.nights.iter_mut().take(first) {
            n.state = "done".into();
        }
        let a1 = at(c.night(&ms[1]).unwrap()).unwrap();
        c.night_mut(&ms[0]).unwrap().state = "stopped".into();
        // half an hour before the next one: the reminder is the stopped night's
        assert_eq!(reminder(&mut c, a1 - 1200), Some((ms[0].clone(), REMIND_BLOCKED)));
        assert_eq!(reminder(&mut c, a1 + 60), None, "not 'start it within 15 minutes'");
        // two days later: no no-shows, and the next one has a new time after now
        let later = a1 + 2 * 86400;
        assert!(schedule(&mut c, later, &est));
        assert_eq!(due(&mut c, later), None);
        let times: Vec<u64> = ms[1..].iter().map(|m| at(c.night(m).unwrap()).unwrap()).collect();
        assert!(times[0] > later && times.windows(2).all(|w| w[0] < w[1]), "new times after now, in order: {times:?}");
        // finished: the next one waits for its new time
        c.night_mut(&ms[0]).unwrap().state = "done".into();
        assert!(!schedule(&mut c, later + 60, &est));
        assert_eq!(due(&mut c, later + 60), None);
        assert_eq!(no_shows(&c), 0);
    }

    #[test]
    fn a_stopped_scrim_falls_through_when_the_match_night_opens() {
        let mut c = career();
        schedule(&mut c, MON_NOON, &est);
        let m = c.nights.iter().find(|n| scheduled_kind(n)).unwrap().clone();
        let s = c.nights.iter().position(|n| n.kind == "scrim").unwrap();
        c.nights[s].state = "stopped".into();
        assert_eq!(due(&mut c, at(&m).unwrap() - 60), None);
        assert_eq!((c.nights[s].state.as_str(), c.nights[s].note.as_str()), ("done", "fellThrough"));
    }

    #[test]
    fn reminders_once_each_and_own_pace_for_good() {
        let mut c = career();
        schedule(&mut c, MON_NOON, &est);
        let a = c.nights.iter().find_map(at).unwrap();
        assert_eq!(reminder(&mut c, a - 3600), None);
        assert_eq!(reminder(&mut c, a - 1200).map(|r| r.1), Some(30));
        assert_eq!(reminder(&mut c, a - 1100), None);
        assert_eq!(reminder(&mut c, a + 60).map(|r| r.1), Some(0));
        to_own(&mut c).unwrap();
        assert!(!realtime(&c));
        assert!(c.nights.iter().all(|n| at(n).is_none()));
        assert!(view(&c, 0)["lost"].is_object());
        assert!(to_own(&mut c).is_err());
        assert!(set_up(&mut c, "realtime", &[], 0).is_err());
        assert!(set_up(&mut c, "realtime", &[1, 2, 4, 5], 0).is_err());
    }
}
