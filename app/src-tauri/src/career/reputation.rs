//! Scrim reputation (the Week tab, mockup v5 06-week): how reliable a scrim partner your clan
//! is this season, read from the season's real scrims. Nothing is stored: it's worked out from
//! the nights each time.
//!
//! - Showing up counts: a scrim played, watched or skipped (your bots play it) is a scrim you
//!   showed up to. A no-show (Real time: nobody started it in time), a scrim that fell through
//!   (not played before the match night) and a forfeit (left a second time) are the opposite.
//! - Turning a scrim down costs a little; stopping one before its last round a little too.
//! - Practice nights you put on yourself (dry runs, practice matches against a style) aren't
//!   scrims with another clan, so they don't count.
//!
//! The view: {level, score, lines}. `level` is "new" (no scrims yet), "noshow", "flaky",
//! "reliable" or "wanted"; `score` 0..1 places it on the bar; each line is {good, key, args}
//! for the page to word (career.json "week2.rep.*").

use super::save::{Career, Night};
use serde_json::{json, Value};

/// A scrim with another clan (not a practice night of your own)
fn is_scrim(n: &Night) -> bool {
    n.kind == "scrim" && n.extra.get("practice").is_none() && n.extra.get("style").is_none()
}

#[derive(Default, Debug, PartialEq)]
struct Count {
    arranged: u32,
    showed: u32,
    to_last: u32,
    stopped: u32,
    no_shows: u32,
    fell_through: u32,
    forfeits: u32,
    /// turned down, per clan (in the order first turned down)
    declined: Vec<(String, u32)>,
}

fn count(c: &Career) -> Count {
    let mut k = Count::default();
    for n in c.nights.iter().filter(|n| is_scrim(n) && n.state == "done") {
        k.arranged += 1;
        if n.how == "declined" {
            if n.note == "fellThrough" {
                k.fell_through += 1;
            } else if let Some(e) = k.declined.iter_mut().find(|(v, _)| *v == n.vs) {
                e.1 += 1;
            } else {
                k.declined.push((n.vs.clone(), 1));
            }
            continue;
        }
        let Some(r) = &n.result else { continue };
        match r.how.as_str() {
            "noshow" => k.no_shows += 1,
            "forfeit" => k.forfeits += 1,
            _ => {
                k.showed += 1;
                let stops = n.extra.get("stops").and_then(|v| v.as_u64()).unwrap_or(0);
                if stops > 0 || r.resumed_at > 0 {
                    k.stopped += 1;
                } else {
                    k.to_last += 1;
                }
            }
        }
    }
    k
}

/// 0..1: the share of scrims you showed up to, less what the rest cost
fn score(k: &Count) -> f64 {
    if k.arranged == 0 {
        return 0.5;
    }
    let declined: u32 = k.declined.iter().map(|d| d.1).sum();
    let shown = k.showed as f64 / k.arranged as f64;
    let clean = if k.showed >= 3 && k.stopped == 0 && k.forfeits == 0 { 0.05 } else { 0.0 };
    let cost = declined as f64 * 0.04 + (k.no_shows + k.fell_through) as f64 * 0.12 + k.forfeits as f64 * 0.15 + k.stopped as f64 * 0.04;
    // (turning a scrim down is already out of the shown share: it costs less than a no-show)
    let base = shown + declined as f64 / k.arranged as f64 * 0.6;
    (base * 0.95 + clean - cost).clamp(0.0, 1.0)
}

fn level(k: &Count, s: f64) -> &'static str {
    if k.arranged == 0 {
        "new"
    } else if s < 0.25 {
        "noshow"
    } else if s < 0.55 {
        "flaky"
    } else if s < 0.88 {
        "reliable"
    } else {
        "wanted"
    }
}

pub fn view(c: &Career) -> Value {
    let k = count(c);
    let s = score(&k);
    let mut lines: Vec<Value> = Vec::new();
    let line = |good: bool, key: &str, args: Value| json!({"good": good, "key": key, "args": args});
    if k.arranged > 0 {
        lines.push(line(k.showed * 2 >= k.arranged, "showed", json!({"n": k.showed, "of": k.arranged})));
        if k.showed > 0 {
            lines.push(if k.stopped == 0 { line(true, "toLast", json!({})) } else { line(false, "stopped", json!({"count": k.stopped})) });
        }
        lines.push(if k.forfeits == 0 { line(true, "noQuit", json!({})) } else { line(false, "forfeits", json!({"count": k.forfeits})) });
        for (vs, n) in &k.declined {
            lines.push(line(false, "declined", json!({"clan": c.clan_name(vs), "count": n})));
        }
        if k.no_shows > 0 {
            lines.push(line(false, "noShows", json!({"count": k.no_shows})));
        }
        if k.fell_through > 0 {
            lines.push(line(false, "fellThrough", json!({"count": k.fell_through})));
        }
    }
    json!({"level": level(&k, s), "score": (s * 100.0).round() / 100.0, "lines": lines})
}

#[cfg(test)]
mod tests {
    use super::super::save::Outcome;
    use super::*;

    fn career() -> Career {
        super::super::new_career("c-rep", "cstrike", 1_700_000_000)
    }
    fn scrims(c: &Career) -> Vec<String> {
        c.nights.iter().filter(|n| is_scrim(n)).map(|n| n.id.clone()).collect()
    }
    fn played(c: &mut Career, id: &str, how: &str) {
        let n = c.night_mut(id).unwrap();
        n.state = "done".into();
        n.result = Some(Outcome { score: [7, 5], how: how.into(), ..Default::default() });
    }

    #[test]
    fn a_new_season_is_new() {
        let v = view(&career());
        assert_eq!(v["level"], "new");
        assert_eq!(v["lines"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn showing_up_every_time_is_wanted() {
        let mut c = career();
        let ids = scrims(&c);
        for id in ids.iter().take(4) {
            played(&mut c, id, if id == &ids[1] { "skip" } else { "play" });
        }
        let v = view(&c);
        assert_eq!(v["level"], "wanted", "{v}");
        let keys: Vec<&str> = v["lines"].as_array().unwrap().iter().map(|l| l["key"].as_str().unwrap()).collect();
        assert_eq!(keys, ["showed", "toLast", "noQuit"]);
        assert_eq!(v["lines"][0]["args"], json!({"n": 4, "of": 4}));
        assert!(v["lines"].as_array().unwrap().iter().all(|l| l["good"] == true));
    }

    #[test]
    fn turning_down_and_no_shows_cost() {
        let mut c = career();
        let ids = scrims(&c);
        for id in ids.iter().take(5) {
            played(&mut c, id, "play");
        }
        let good = view(&c)["score"].as_f64().unwrap();
        // one turned down twice (the same clan), one no-show, one stopped and gone on
        let vs = c.night(&ids[5]).unwrap().vs.clone();
        for id in [&ids[5]] {
            let n = c.night_mut(id).unwrap();
            n.state = "done".into();
            n.how = "declined".into();
        }
        c.night_mut(&ids[6]).unwrap().vs = vs.clone();
        let n = c.night_mut(&ids[6]).unwrap();
        n.state = "done".into();
        n.how = "declined".into();
        played(&mut c, &ids[0], "noshow");
        c.night_mut(&ids[1]).unwrap().extra.insert("stops".into(), json!(1));
        let v = view(&c);
        assert!(v["score"].as_f64().unwrap() < good, "{v}");
        let lines = v["lines"].as_array().unwrap();
        let declined = lines.iter().find(|l| l["key"] == "declined").unwrap();
        assert_eq!(declined["args"], json!({"clan": c.clan_name(&vs), "count": 2}));
        assert_eq!(declined["good"], false);
        assert!(lines.iter().any(|l| l["key"] == "noShows" && l["args"]["count"] == 1));
        assert!(lines.iter().any(|l| l["key"] == "stopped" && l["args"]["count"] == 1));
        assert_eq!(lines[0]["args"], json!({"n": 4, "of": 7}));
    }

    #[test]
    fn falling_through_and_forfeits_make_you_a_no_show() {
        let mut c = career();
        let ids = scrims(&c);
        for id in ids.iter().take(3) {
            let n = c.night_mut(id).unwrap();
            n.state = "done".into();
            n.how = "declined".into();
            n.note = "fellThrough".into();
        }
        played(&mut c, &ids[3], "forfeit");
        let v = view(&c);
        assert_eq!(v["level"], "noshow", "{v}");
        let lines = v["lines"].as_array().unwrap();
        assert!(lines.iter().any(|l| l["key"] == "fellThrough" && l["args"]["count"] == 3));
        assert!(lines.iter().any(|l| l["key"] == "forfeits" && l["good"] == false));
        assert!(!lines.iter().any(|l| l["key"] == "toLast"), "no scrim was played");
    }

    #[test]
    fn practice_nights_dont_count() {
        let mut c = career();
        let id = super::super::knows::practice_night(&mut c, "spar", "rush").unwrap();
        played(&mut c, &id, "play");
        assert_eq!(view(&c)["level"], "new");
    }
}
