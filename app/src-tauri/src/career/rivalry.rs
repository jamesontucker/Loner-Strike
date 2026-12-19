//! Clan rivalries (CAREER-PLAN.md additions, item 12): they grow from what happens, not from a
//! list, and they cool down when you stop meeting.
//!
//! - **Heat** per clan (0-100): a close loss, a close win, an upset either way, a playoff or LAN
//!   knockout, a player who went to them (kicked or poached), a cheating claim from them. Every
//!   match week you don't meet, it cools a little. The season's assigned rival starts warm.
//! - **Up to three active rivals** (heat 30+). Labels: "derby" (40+), "grudge" (70+).
//! - **On a rivalry night** (derby or grudge): both sides play a little fired up (nerve +3,
//!   aggression +5; night::write_files), more HLTV viewers (rep.rs), one trash-talk line in
//!   #find-a-scrim before it (only with Drama on), the head-to-head and the memorable moments on
//!   their card and both clans' sites.
//! - **Milestones**: the first win over a rival, a five-match streak: a memory for everyone and a
//!   trophy (looks.rs).
//! - **Friendly**: a rivalry that cools from 40+ to under 15 turns friendly: they answer your scrim
//!   posts first (season::scrim_partner prefers them).
//!
//! State: career extra "rivals" {clan: {heat, w, l, streak, peak, friendly, moments: [..], first}}.

use super::save::{Career, Night, Outcome, Player};
use serde_json::{json, Map, Value};

pub const ACTIVE_AT: i64 = 30;
pub const DERBY_AT: i64 = 40;
pub const GRUDGE_AT: i64 = 70;
pub const FRIENDLY_BELOW: i64 = 15;
pub const MAX_ACTIVE: usize = 3;
pub const COOL: i64 = 3;
const MAX_MOMENTS: usize = 6;

fn all(c: &Career) -> Map<String, Value> {
    c.extra.get("rivals").and_then(|v| v.as_object()).cloned().unwrap_or_default()
}

fn entry<'a>(c: &'a mut Career, clan: &str) -> &'a mut Value {
    // (an older save's Rival skill setting kept under this key: moved to its own first, curve.rs)
    super::curve::keep_old_setting(c);
    let r = c.extra.entry("rivals").or_insert_with(|| json!({}));
    if !r.is_object() {
        *r = json!({});
    }
    let e = r.as_object_mut().unwrap().entry(clan.to_string()).or_insert_with(|| json!({"heat": 0, "w": 0, "l": 0, "streak": 0, "peak": 0, "moments": []}));
    e
}

pub fn heat(c: &Career, clan: &str) -> i64 {
    all(c).get(clan).and_then(|e| e["heat"].as_i64()).unwrap_or(0)
}

/// Heats (or cools) a rivalry; remembers the peak and turns a cooled one friendly
pub fn add(c: &mut Career, clan: &str, by: i64, why: &str) {
    if clan.is_empty() || clan == c.clan.id {
        return;
    }
    let e = entry(c, clan);
    let h = (e["heat"].as_i64().unwrap_or(0) + by).clamp(0, 100);
    e["heat"] = json!(h);
    let peak = e["peak"].as_i64().unwrap_or(0).max(h);
    e["peak"] = json!(peak);
    if by > 0 {
        e["friendly"] = json!(false);
        if !why.is_empty() {
            if let Some(m) = e["why"].as_array_mut() {
                m.push(json!(why));
                let n = m.len();
                if n > 6 {
                    m.drain(..n - 6);
                }
            } else {
                e["why"] = json!([why]);
            }
        }
    } else if peak >= DERBY_AT && h < FRIENDLY_BELOW {
        e["friendly"] = json!(true);
    }
}

/// The active rivals (heat 30+), hottest first, three at most
pub fn active(c: &Career) -> Vec<(String, i64)> {
    let mut v: Vec<(String, i64)> = all(c).iter().map(|(k, e)| (k.clone(), e["heat"].as_i64().unwrap_or(0))).filter(|(_, h)| *h >= ACTIVE_AT).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(MAX_ACTIVE);
    v
}

/// A night's label against this clan: "grudge", "derby" or "" (only active rivals)
pub fn label(c: &Career, clan: &str) -> &'static str {
    let Some((_, h)) = active(c).into_iter().find(|(k, _)| k == clan) else { return "" };
    if h >= GRUDGE_AT {
        "grudge"
    } else if h >= DERBY_AT {
        "derby"
    } else {
        ""
    }
}

pub fn friendly(c: &Career, clan: &str) -> bool {
    all(c).get(clan).and_then(|e| e["friendly"].as_bool()).unwrap_or(false)
}

/// The season's assigned rival starts warm (once)
pub fn seed_rival(c: &mut Career) {
    let Some(r) = c.league.as_ref().map(|s| s.rival.clone()).filter(|r| !r.is_empty()) else { return };
    if all(c).get(&r).is_none() {
        add(c, &r, 35, "more.rivalry.why.assigned");
    }
}

/// Both sides of a rivalry night a little fired up (as written into the night's files)
pub fn fired_up(c: &Career, n: &Night, players: Vec<Player>) -> Vec<Player> {
    if label(c, &n.vs).is_empty() || !matches!(n.kind.as_str(), "match" | "cup" | "lan" | "scrim") {
        return players;
    }
    players
        .into_iter()
        .map(|mut q| {
            if q.clan == n.vs || q.clan == c.clan.id {
                q.stats.nerve = (q.stats.nerve as u32 + 3).min(99) as u8;
                q.stats.aggression = (q.stats.aggression as u32 + 5).min(99) as u8;
            }
            q
        })
        .collect()
}

fn moment(c: &mut Career, clan: &str, key: &str, args: Value) {
    let (year, season, week) = (c.year, c.season.clone(), c.week);
    let e = entry(c, clan);
    if let Some(m) = e["moments"].as_array_mut() {
        m.push(json!({"key": key, "args": args, "year": year, "season": season, "week": week}));
        let n = m.len();
        if n > MAX_MOMENTS {
            m.drain(..n - MAX_MOMENTS);
        }
    }
}

/// Where a clan stands in the table now (0 = top), if it's in the league
fn place(c: &Career, clan: &str) -> Option<usize> {
    let s = c.league.as_ref()?;
    super::league::standings(&s.clans, &s.fixtures).iter().position(|r| r.clan == clan)
}

/// After a match, cup or LAN night against a clan: heat from how it went, the head-to-head, the
/// moments and milestones. Returns the milestone key if one was reached.
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) -> Option<&'static str> {
    if !matches!(n.kind.as_str(), "match" | "cup" | "lan") || n.vs.is_empty() || o.how == "noshow" {
        return None;
    }
    let (us, them) = (o.score[0] as i64, o.score[1] as i64);
    let won = us > them;
    let close = (us - them).abs() <= 3;
    let was = label(c, &n.vs);
    let vs = n.vs.clone();
    let mut by = match (won, close) {
        (false, true) => 12,
        (true, true) => 6,
        (false, false) => 3,
        (true, false) => 2,
    };
    // an upset either way (two places or more apart in the table)
    if let (Some(a), Some(b)) = (place(c, &c.clan.id.clone()), place(c, &vs)) {
        if (won && a >= b + 2) || (!won && b >= a + 2) {
            by += 8;
        }
    }
    if n.kind == "lan" || n.id.starts_with("po") || n.extra.get("stage").and_then(|v| v.as_str()).is_some_and(|s| s != "league") {
        by += if won { 6 } else { 15 };
    }
    add(c, &vs, by, if won { "" } else if close { "more.rivalry.why.closeLoss" } else { "" });
    let e = entry(c, &vs);
    let (w, l) = (e["w"].as_i64().unwrap_or(0), e["l"].as_i64().unwrap_or(0));
    if us != them {
        e[if won { "w" } else { "l" }] = json!(if won { w + 1 } else { l + 1 });
        let s = e["streak"].as_i64().unwrap_or(0);
        e["streak"] = json!(if won { s.max(0) + 1 } else { s.min(0) - 1 });
    }
    let streak = e["streak"].as_i64().unwrap_or(0);
    let first = e["first"].as_bool().unwrap_or(false);
    // the night as a moment, when it was a rivalry night or close
    if !was.is_empty() || close {
        let best = o.teams[if won { 0 } else { 1 }].iter().max_by_key(|l| l.k).map(|l| l.name.clone()).unwrap_or_default();
        moment(c, &vs, if won { "more.rivalry.moment.won" } else { "more.rivalry.moment.lost" }, json!({"us": us, "them": them, "map": o.map, "best": best}));
    }
    // milestones
    let mut mile = None;
    // ("the first win": only when there was none before, w counted before tonight; K-37)
    if won && !first && w == 0 && heat(c, &vs) >= DERBY_AT {
        entry(c, &vs)["first"] = json!(true);
        mile = Some("firstWin");
    } else if won && streak == 5 {
        mile = Some("streak5");
    }
    if let Some(m) = mile {
        let name = c.clan_name(&vs);
        let me = c.clan.id.clone();
        let ids: Vec<String> = c.players.iter().filter(|p| p.clan == me).map(|p| p.id.clone()).collect();
        for id in ids {
            super::story::remember(c, &id, &format!("more.memories.rival.{m}"), json!({"vsName": name}), 2, &n.id);
        }
        super::looks::earn(c, &format!("rival_{m}_{vs}"), "trophy", "", json!({"kind": m, "vs": vs, "vsName": name}));
    }
    mile
}

/// A match week: rivalries you didn't meet cool a little (the friendly turn happens in `add`)
pub fn after_week(c: &mut Career, met: &str) {
    let clans: Vec<String> = all(c).keys().cloned().collect();
    for k in clans {
        if k != met {
            // (a short season cools as much over its six weeks as a normal one over eight)
            add(c, &k, -(super::length::per_week(c, COOL as i32) as i64), "");
        }
    }
}

/// The night before a rivalry night: one trash-talk line from their best in #find-a-scrim (Drama
/// on; once a night)
pub fn banter(c: &mut Career) {
    let Some(n) = c.next_night().cloned() else { return };
    let lab = label(c, &n.vs);
    if lab.is_empty() || !super::events::on(c, "drama") {
        return;
    }
    let key = format!("rivalry/{}", n.id);
    if c.extra.get("taunted").and_then(|t| t.get(&key)).is_some() {
        return;
    }
    let who = c.players.iter().filter(|p| p.clan == n.vs).max_by_key(|p| p.stats.aim).map(|p| p.id.clone());
    let Some(who) = who else { return };
    let t = c.extra.entry("taunted").or_insert_with(|| json!({}));
    t[key] = json!(true);
    let i = super::events::roll(c, &format!("banter/{}", n.id)) % 4;
    let name = c.clan.name.clone();
    super::story::say(c, "#find-a-scrim", &who, &format!("more.irc.{lab}.{i}"), json!({"clan": name}), &n.id);
}

pub fn view(c: &Career) -> Value {
    let act: Vec<String> = active(c).into_iter().map(|(k, _)| k).collect();
    let list: Vec<Value> = all(c).iter().map(|(k, e)| json!({"clan": k, "name": c.clan_name(k), "heat": e["heat"], "w": e["w"], "l": e["l"], "streak": e["streak"], "friendly": e["friendly"], "moments": e["moments"], "why": e["why"], "label": label(c, k), "active": act.contains(k)})).collect();
    json!({"rivals": list, "activeAt": ACTIVE_AT, "derbyAt": DERBY_AT, "grudgeAt": GRUDGE_AT, "max": MAX_ACTIVE})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(us: u32, them: u32) -> Outcome {
        Outcome { score: [us, them], map: "de_dust2".into(), ..Default::default() }
    }

    #[test]
    fn rivalries_grow_label_cool_and_turn_friendly() {
        let mut c = crate::career::new_career("riv1", "cstrike", 1);
        let ns = c.others.first().unwrap().id.clone();
        let n = Night { id: "w1".into(), kind: "match".into(), vs: ns.clone(), ..Default::default() };
        assert_eq!(label(&c, &ns), "");
        for _ in 0..3 {
            after_night(&mut c, &n, &out(14, 16));
        }
        assert!(heat(&c, &ns) >= 36);
        add(&mut c, &ns, 10, "more.rivalry.why.claim");
        assert_eq!(label(&c, &ns), "derby");
        // fired up both sides
        let ps: Vec<Player> = c.players.iter().filter(|p| p.clan == ns || p.clan == c.clan.id).cloned().collect();
        let before: u32 = ps.iter().map(|p| p.stats.nerve as u32).sum();
        let after: u32 = fired_up(&c, &n, ps.clone()).iter().map(|p| p.stats.nerve as u32).sum();
        assert_eq!(after, before + 3 * ps.len() as u32);
        // first win: a milestone and a trophy
        assert_eq!(after_night(&mut c, &n, &out(16, 10)), Some("firstWin"));
        assert!(c.extra["looks"].to_string().contains("firstWin"));
        // (K-37: a clan already beaten before it became a derby: no "first win" when it does)
        let other = c.others[1].id.clone();
        let m = Night { vs: other.clone(), ..n.clone() };
        after_night(&mut c, &m, &out(16, 4));
        add(&mut c, &other, 60, "");
        assert_ne!(after_night(&mut c, &m, &out(16, 12)), Some("firstWin"));
        // never more than three active
        for o in c.others.clone().iter().skip(1) {
            add(&mut c, &o.id, 50, "");
        }
        assert!(active(&c).len() <= MAX_ACTIVE);
        // cooling: friendly when it drops under 15 after being a derby
        for _ in 0..40 {
            after_week(&mut c, "");
        }
        assert!(friendly(&c, &ns));
        assert_eq!(label(&c, &ns), "");
    }
}
