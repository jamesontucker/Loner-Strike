//! Practice sessions: what gm_practice writes (BUILD-SPEC.md section 3) in the game's
//! `addons/amxmodx/data/gamemodes/practice/sessions/<start>-<player>.json`, read back for the
//! Practice page: the last sessions, trends, the mistakes list, lineup records and Career
//! off-nights (10+ minutes of active practice).

use super::lineups::Record;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Active practice an off-night needs (throws, kills and drill steps; idle time doesn't count)
pub const OFFNIGHT_ACTIVE_SECS: u64 = 600;

pub fn dir(game: &crate::game::Game) -> PathBuf {
    game.data.join("practice").join("sessions")
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 80 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Every session file, newest first (at most `max`)
pub fn list(game: &crate::game::Game, max: usize) -> Vec<Value> {
    let mut v: Vec<(String, Value)> = vec![];
    if let Ok(rd) = std::fs::read_dir(dir(game)) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let Some(id) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
            if !valid_id(&id) {
                continue;
            }
            if let Some(mut s) = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) {
                if s["v"].as_u64() != Some(1) {
                    continue;
                }
                s["id"] = json!(id);
                v.push((id, s));
            }
        }
    }
    v.sort_by(|a, b| b.1["started"].as_u64().unwrap_or(0).cmp(&a.1["started"].as_u64().unwrap_or(0)));
    v.into_iter().take(max).map(|(_, s)| s).collect()
}

pub fn get(game: &crate::game::Game, id: &str) -> Option<Value> {
    if !valid_id(id) {
        return None;
    }
    let mut s: Value = serde_json::from_slice(&std::fs::read(dir(game).join(format!("{id}.json"))).ok()?).ok()?;
    s["id"] = json!(id);
    Some(s)
}

fn n(s: &Value, k: &str) -> u64 {
    s[k].as_u64().unwrap_or(0)
}

fn pct(a: u64, b: u64) -> u64 {
    if b == 0 { 0 } else { (a * 100 + b / 2) / b }
}

fn median(v: &[u64]) -> Option<u64> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_unstable();
    Some(s[s.len() / 2])
}

fn cells(s: &Value, k: &str) -> Vec<u64> {
    s[k].as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).collect()).unwrap_or_default()
}

/// The numbers a session card shows (and an off-night sends: up to 3)
pub fn summary(s: &Value) -> Value {
    let kind = s["kind"].as_str().unwrap_or("");
    let active = n(s, "active_secs");
    let mut out = json!({
        "id": s["id"], "drill": s["drill"], "name": s["name"], "kind": kind, "map": s["map"], "player": s["player"],
        "started": s["started"], "ended": s["ended"], "final": s["final"],
        "minutes": (n(s, "ended").saturating_sub(n(s, "started")) + 30) / 60, "active_minutes": active / 60,
        "offnight_ok": active >= OFFNIGHT_ACTIVE_SECS,
        "throws": n(s, "throws") + n(s, "rethrows"), "landed": n(s, "landed"),
        "kills": n(s, "kills"), "hs_pct": pct(n(s, "hs"), n(s, "kills")), "hit_pct": pct(n(s, "hits"), n(s, "shots")),
        "stopped_pct": pct(n(s, "shots").saturating_sub(n(s, "moving_shots")), n(s, "shots")),
        "taps": n(s, "taps"), "bursts": n(s, "bursts"), "score": n(s, "score"), "wallbangs": n(s, "wallbangs"),
        "rounds": n(s, "rounds"), "won": n(s, "won"), "lost": n(s, "lost"), "steps": n(s, "steps"),
        "react_ms": median(&cells(s, "react_ms")), "ttd_ms": median(&cells(s, "ttd_ms")),
        "best_run_ms": cells(s, "runs_ms").into_iter().min(),
    });
    let mins = (active / 60).max(1);
    if n(s, "kills") > 0 {
        out["kpm"] = json!(n(s, "kills") / mins);
    }
    out
}

/// What an off-night sends (the Career rule: up to 3 numbers): aim = hit share, kills, head share;
/// utility (grenades) = throws, landed share
pub fn offnight_numbers(s: &Value) -> (String, Vec<u32>) {
    let kind = s["kind"].as_str().unwrap_or("");
    if kind == "grenades" {
        let t = n(s, "throws") + n(s, "rethrows");
        ("utility".into(), vec![t.min(999) as u32, pct(n(s, "landed"), t).min(100) as u32])
    } else {
        ("aim".into(), vec![pct(n(s, "hits"), n(s, "shots")).min(100) as u32, n(s, "kills").min(999) as u32, pct(n(s, "hs"), n(s, "kills")).min(100) as u32])
    }
}

/// Lineup records across all sessions on a map (tries, landed, closest)
pub fn lineup_records(game: &crate::game::Game, map: &str) -> BTreeMap<u32, Record> {
    let mut m: BTreeMap<u32, Record> = BTreeMap::new();
    for s in list(game, 400) {
        if s["map"].as_str() != Some(map) {
            continue;
        }
        for l in s["lineups"].as_array().into_iter().flatten() {
            let Some(id) = l["id"].as_u64() else { continue };
            let r = m.entry(id as u32).or_insert(Record { best: -1, ..Default::default() });
            r.tries += l["tries"].as_u64().unwrap_or(0) as u32;
            r.landed += l["landed"].as_u64().unwrap_or(0) as u32;
            if let Some(b) = l["best"].as_i64().filter(|b| *b >= 0) {
                if r.best < 0 || (b as i32) < r.best {
                    r.best = b as i32;
                }
            }
        }
    }
    m
}

/// The mistakes list: what to practice next, from the last sessions (most telling first).
/// Each entry: {type, ...numbers}; the page words it.
pub fn mistakes(game: &crate::game::Game, map: Option<&str>) -> Vec<Value> {
    let sessions: Vec<Value> = list(game, 60).into_iter().filter(|s| map.is_none_or(|m| s["map"].as_str() == Some(m))).collect();
    let mut out: Vec<(u64, Value)> = vec![];
    // lineups missed most (3+ tries)
    let mut lu: BTreeMap<(String, u64), (u64, u64)> = BTreeMap::new();
    for s in &sessions {
        let m = s["map"].as_str().unwrap_or("").to_string();
        for l in s["lineups"].as_array().into_iter().flatten() {
            let e = lu.entry((m.clone(), l["id"].as_u64().unwrap_or(0))).or_default();
            e.0 += l["tries"].as_u64().unwrap_or(0);
            e.1 += l["landed"].as_u64().unwrap_or(0);
        }
    }
    for ((m, id), (tries, landed)) in lu {
        if tries >= 3 && landed * 2 < tries {
            out.push((100 - pct(landed, tries), json!({"type": "lineup", "map": m, "id": id, "tries": tries, "landed": landed})));
        }
    }
    // prefire spots that kill you, and the slowest
    let mut spots: BTreeMap<(String, String, String), (u64, i64)> = BTreeMap::new();
    for s in &sessions {
        let key = (s["map"].as_str().unwrap_or("").to_string(), s["drill"].as_str().unwrap_or("").to_string());
        for sp in s["spots"].as_array().into_iter().flatten() {
            let e = spots.entry((key.0.clone(), key.1.clone(), sp["name"].as_str().unwrap_or("").to_string())).or_insert((0, -1));
            e.0 += sp["deaths"].as_u64().unwrap_or(0);
            if let Some(b) = sp["best_ms"].as_i64().filter(|b| *b >= 0) {
                e.1 = if e.1 < 0 { b } else { e.1.min(b) };
            }
        }
    }
    for ((m, d, name), (deaths, best)) in spots {
        if deaths >= 2 || best > 900 {
            out.push((deaths * 20 + (best.max(0) as u64) / 50, json!({"type": "spot", "map": m, "drill": d, "name": name, "deaths": deaths, "best_ms": best})));
        }
    }
    // retakes lost with time left on the bomb
    let left: Vec<u64> = sessions.iter().flat_map(|s| cells(s, "lost_time_left")).collect();
    if left.len() >= 2 {
        out.push((left.len() as u64 * 15, json!({"type": "retake_time", "lost": left.len(), "median_secs_left": median(&left)})));
    }
    // aim habits (1.6: stop before you shoot; heads)
    let (shots, moving, kills, hs, taps, bursts) = sessions.iter().filter(|s| matches!(s["kind"].as_str(), Some("aim" | "dm" | "targets" | "prefire"))).fold((0, 0, 0, 0, 0, 0), |a, s| {
        (a.0 + n(s, "shots"), a.1 + n(s, "moving_shots"), a.2 + n(s, "kills"), a.3 + n(s, "hs"), a.4 + n(s, "taps"), a.5 + n(s, "bursts"))
    });
    if shots >= 100 && pct(moving, shots) > 25 {
        out.push((pct(moving, shots), json!({"type": "moving_shots", "pct": pct(moving, shots), "shots": shots})));
    }
    if kills >= 30 && pct(hs, kills) < 30 {
        out.push((40 - pct(hs, kills).min(40), json!({"type": "headshots", "pct": pct(hs, kills), "kills": kills, "era_pct": 40})));
    }
    if taps + bursts >= 50 && taps * 5 < taps + bursts {
        out.push((20, json!({"type": "spraying", "taps": taps, "bursts": bursts})));
    }
    out.sort_by(|a, b| b.0.cmp(&a.0));
    out.into_iter().map(|(_, v)| v).take(12).collect()
}

/// Weekly trend: per week (Monday-based, days since the epoch / 7), active minutes and key numbers
pub fn trends(game: &crate::game::Game) -> Vec<Value> {
    let mut w: BTreeMap<u64, (u64, u64, u64, u64, u64, u64)> = BTreeMap::new();
    for s in list(game, 400) {
        let wk = (n(&s, "started") / 86400 + 3) / 7;
        let e = w.entry(wk).or_default();
        e.0 += n(&s, "active_secs") / 60;
        e.1 += n(&s, "kills");
        e.2 += n(&s, "hs");
        e.3 += n(&s, "throws") + n(&s, "rethrows");
        e.4 += n(&s, "landed");
        e.5 += 1;
    }
    w.into_iter().rev().take(12).map(|(wk, e)| json!({"week": wk, "active_minutes": e.0, "kills": e.1, "hs_pct": pct(e.2, e.1), "throws": e.3, "landed_pct": pct(e.4, e.3), "sessions": e.5})).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offnight_numbers_by_kind() {
        let g = json!({"kind": "grenades", "throws": 30, "rethrows": 10, "landed": 20});
        assert_eq!(offnight_numbers(&g), ("utility".to_string(), vec![40, 50]));
        let a = json!({"kind": "aim", "shots": 200, "hits": 50, "kills": 40, "hs": 16});
        assert_eq!(offnight_numbers(&a), ("aim".to_string(), vec![25, 40, 40]));
    }

    #[test]
    fn active_time_decides() {
        let s = json!({"v": 1, "kind": "aim", "started": 1000, "ended": 4600, "active_secs": 570});
        assert_eq!(summary(&s)["offnight_ok"], json!(false), "an hour open but under 10 active minutes doesn't count");
        let s = json!({"v": 1, "kind": "aim", "started": 1000, "ended": 1700, "active_secs": 600});
        assert_eq!(summary(&s)["offnight_ok"], json!(true));
    }
}
