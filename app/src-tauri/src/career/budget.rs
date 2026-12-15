//! Gated player creation (CAREER-PLAN.md additions, item 11).
//!
//! - **Cap**: Open 260 points; each promotion (+20 a division up), a cup win (+5) and a LAN result
//!   (+15) raise it, up to rosters::BUDGET (340). A Custom world career has no cap.
//! - **Suspicion**: a custom player far above the league (his five skills 40+ over the cap in a
//!   non-Custom career) gets noticed: accuse.rs may pick him, and only he can be found guilty.
//! - **Potential vs now** (`bring_in`): a made or imported player is scaled to the cap (as the
//!   over-budget rule does), those numbers become his potential, and he starts 20% lower; he grows
//!   toward it with nights played (2 points a match, cup or scrim, 1 a practice night: about a
//!   season and a half). Rival rosters are only scaled. A Custom world keeps the numbers as is.
//! - **Voice**: player extra "voice", a voice pack name ([a-z0-9_], up to 23, the voice agent's
//!   format, e.g. "m0208"), exported in .lsplayer.

use super::save::{Career, Player};
use serde_json::{json, Value};

/// How much lower a made or imported player starts than his potential
pub const START_SHARE: f32 = 0.8;

pub const OPEN_CAP: u32 = 260;

pub fn custom_world(c: &Career) -> bool {
    c.extra.get("customWorld").and_then(|v| v.as_bool()).unwrap_or(false)
}

/// The points a made or imported player may have now
pub fn cap(c: &Career) -> u32 {
    if custom_world(c) {
        return super::rosters::BUDGET;
    }
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    let by_div = match div.as_str() {
        "main" => 20,
        "premier" => 40,
        "invite" => 60,
        _ => 0,
    };
    let cups = c.extra.get("cupWins").and_then(|v| v.as_u64()).unwrap_or(0) as u32 * 5;
    let lans = c.extra.get("lanResults").and_then(|v| v.as_u64()).unwrap_or(0) as u32 * 15;
    (OPEN_CAP + by_div + cups + lans).min(super::rosters::BUDGET)
}

/// A player's five skills added up (what the cap holds)
pub(crate) fn total(p: &super::save::Player) -> u32 {
    let s = &p.stats;
    s.aim as u32 + s.reflexes as u32 + s.nerve as u32 + s.teamwork as u32 + s.utility as u32
}

fn skills(p: &mut Player) -> [&mut u8; 5] {
    let s = &mut p.stats;
    [&mut s.aim, &mut s.reflexes, &mut s.nerve, &mut s.teamwork, &mut s.utility]
}

/// Scales a player's five skills down to the cap (nothing in a Custom world)
pub fn fit(c: &Career, p: &mut Player) {
    if custom_world(c) {
        return;
    }
    let cap = cap(c);
    let t = total(p);
    if t > cap {
        let k = cap as f32 / t as f32;
        for v in skills(p) {
            *v = ((*v as f32 * k).floor() as u8).max(super::rosters::MIN_STAT);
        }
    }
}

/// A made or imported player joins: fitted to the cap, that's his potential, and he starts lower
pub fn bring_in(c: &Career, p: &mut Player) {
    if custom_world(c) {
        return;
    }
    fit(c, p);
    let s = p.stats.clone();
    p.extra.insert("potential".into(), json!({"aim": s.aim, "reflexes": s.reflexes, "nerve": s.nerve, "teamwork": s.teamwork, "utility": s.utility}));
    p.extra.insert("ceiling".into(), json!(s.aim.max(s.reflexes)));
    for v in skills(p) {
        *v = ((*v as f32 * START_SHARE).round() as u8).max(super::rosters::MIN_STAT);
    }
}

/// His potential's numbers, if he has one
pub fn potential(p: &Player) -> Option<[u8; 5]> {
    let v = p.extra.get("potential")?;
    let g = |k: &str| v.get(k).and_then(|x| x.as_u64()).unwrap_or(0) as u8;
    Some([g("aim"), g("reflexes"), g("nerve"), g("teamwork"), g("utility")])
}

/// After a night he played: up to `steps` points toward his potential (the skill furthest below
/// first). True when he reached it all.
pub fn grow(p: &mut Player, steps: u32) -> bool {
    let Some(pot) = potential(p) else { return false };
    for _ in 0..steps {
        let mut best: Option<(usize, u8)> = None;
        {
            let now = [p.stats.aim, p.stats.reflexes, p.stats.nerve, p.stats.teamwork, p.stats.utility];
            for i in 0..5 {
                let gap = pot[i].saturating_sub(now[i]);
                if gap > 0 && best.is_none_or(|b| gap > b.1) {
                    best = Some((i, gap));
                }
            }
        }
        let Some((i, _)) = best else { break };
        let mut sk = skills(p);
        *sk[i] += 1;
    }
    let now = [p.stats.aim, p.stats.reflexes, p.stats.nerve, p.stats.teamwork, p.stats.utility];
    let done = (0..5).all(|i| now[i] >= pot[i]);
    if done {
        p.extra.remove("potential");
    }
    done
}

/// A voice id as the voice agent's packs name them: [a-z0-9_], 1-23 characters
pub fn valid_voice(v: &str) -> bool {
    !v.is_empty() && v.len() <= 23 && v.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// For the page: the cap now, the full budget, and each custom player's now vs potential
pub fn view(c: &Career) -> Value {
    let me = &c.clan.id;
    let ps: Vec<Value> = c.players.iter().filter(|p| &p.clan == me || p.clan == super::tryouts::TRIAL).filter_map(|p| potential(p).map(|pot| json!({"id": p.id, "now": total(p), "potential": pot.iter().map(|x| *x as u32).sum::<u32>()}))).collect();
    json!({"cap": cap(c), "full": super::rosters::BUDGET, "open": OPEN_CAP, "custom": custom_world(c), "growing": ps, "startShare": START_SHARE})
}

/// A custom player far over the league's level (not in a Custom world)
pub fn suspicious(c: &Career, id: &str) -> bool {
    !custom_world(c) && c.player(id).is_some_and(|p| p.extra.get("custom").is_some() && total(p) >= cap(c) + 40)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cap_grows_and_suspicion() {
        let mut c = crate::career::new_career("bud1", "cstrike", 1);
        if let Some(s) = c.league.as_mut() {
            s.division = "open".into();
        }
        assert_eq!(cap(&c), OPEN_CAP);
        c.extra.insert("cupWins".into(), serde_json::json!(2));
        assert_eq!(cap(&c), OPEN_CAP + 10);
        let id = c.players[0].id.clone();
        if let Some(p) = c.player_mut(&id) {
            p.stats.aim = 95;
            p.stats.reflexes = 95;
            p.stats.nerve = 80;
            p.stats.teamwork = 80;
            p.stats.utility = 80;
            p.extra.insert("custom".into(), serde_json::json!(true));
        }
        assert!(suspicious(&c, &id));
        c.extra.insert("customWorld".into(), serde_json::json!(true));
        assert!(!suspicious(&c, &id));
        assert_eq!(cap(&c), super::super::rosters::BUDGET);
    }

    #[test]
    fn made_players_fit_the_cap_start_lower_and_grow() {
        let mut c = crate::career::new_career("bud2", "cstrike", 1);
        if let Some(s) = c.league.as_mut() {
            s.division = "open".into();
        }
        let mut p = c.players[0].clone();
        p.stats.aim = 95;
        p.stats.reflexes = 95;
        p.stats.nerve = 80;
        p.stats.teamwork = 80;
        p.stats.utility = 80;
        bring_in(&c, &mut p);
        let pot: u32 = potential(&p).unwrap().iter().map(|x| *x as u32).sum();
        assert!(pot <= OPEN_CAP, "fitted to the cap");
        assert!(total(&p) as f32 <= pot as f32 * 0.82, "starts about 20% lower");
        let mut nights = 0;
        while !grow(&mut p, 2) {
            nights += 1;
            assert!(nights < 60);
        }
        assert!((20..=40).contains(&nights), "about a season and a half: {nights}");
        assert!(potential(&p).is_none());
        assert!(valid_voice("m0208") && !valid_voice("M0208") && !valid_voice("../x") && !valid_voice(&"a".repeat(24)));
        // a Custom world keeps the numbers
        c.extra.insert("customWorld".into(), json!(true));
        let mut q = c.players[1].clone();
        let before = q.stats.clone();
        bring_in(&c, &mut q);
        assert_eq!(q.stats, before);
    }
}
