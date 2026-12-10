//! Gated player creation (CAREER-PLAN.md additions, item 11). FIRST CUT: the cap and suspicion
//! rules only; potential vs now, the voice id and the Custom world wiring are still to do (see
//! HANDOVER-career-more.md).
//!
//! - **Cap**: Open 260 points; each promotion (+20 a division up), a cup win (+5) and a LAN result
//!   (+15) raise it, up to rosters::BUDGET (340). A Custom world career has no cap.
//! - **Suspicion**: a custom player far above the league (his five skills 40+ over the cap in a
//!   non-Custom career) gets noticed: accuse.rs may pick him, and only he can be found guilty.

use super::save::Career;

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

fn total(p: &super::save::Player) -> u32 {
    let s = &p.stats;
    s.aim as u32 + s.reflexes as u32 + s.nerve as u32 + s.teamwork as u32 + s.utility as u32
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
}
