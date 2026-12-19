//! Pickup games (CAREER-PLAN.md additions, item 10): your players in #pickup PUGs between
//! matches, a way to find talent and to be noticed. Flavor, nothing to manage.
//!
//! - **Each match week** (Living world "pickup" on) one or two of yours join a PUG (simulated):
//!   a few lines in #pickup, a little tiredness (rest.rs), and a "noticed" count that other clans
//!   see (transfers.rs reads it for the offers' pull).
//! - **A talent** now and then (one question at most, default: invite him): someone who stood out
//!   in the PUG comes to Tryouts as a candidate, with a report already read.
//!
//! State: player extra "noticed"; career extra "pickup" {week, who [ids], find {player}, log [..]}.

use super::events;
use super::save::{Career, Event, Player};
use serde_json::{json, Value};

pub const PCT: u32 = 60;
pub const FIND_PCT: u32 = 20;

fn st(c: &Career) -> Value {
    c.extra.get("pickup").filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}))
}

fn st_mut(c: &mut Career) -> &mut Value {
    let v = c.extra.entry("pickup").or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    v
}

/// A match week: maybe one or two of yours play a PUG
pub fn after_week(c: &mut Career) {
    if !events::feature(c, "pickup") || !events::happens(c, "pickup", "pug", PCT) {
        return;
    }
    let me = c.clan.id.clone();
    let mut ours: Vec<String> = c.players.iter().filter(|p| p.clan == me && p.extra.get("away").is_none()).map(|p| p.id.clone()).collect();
    ours.sort_by_key(|id| events::roll(c, &format!("pug/{id}")));
    let n = 1 + (events::roll(c, "pugN") % 2) as usize;
    let went: Vec<String> = ours.into_iter().take(n).collect();
    if went.is_empty() {
        return;
    }
    let w = events::abs_week(c);
    // (a line by the week too, never one already said this week: the same player said the same line
    // every week, and two said the same one; K-44)
    let mut used: Vec<u32> = vec![];
    for id in &went {
        super::rest::add(c, id, super::rest::load("pickup"));
        if let Some(p) = c.player_mut(id) {
            let k = p.extra.get("noticed").and_then(|v| v.as_u64()).unwrap_or(0) + 1;
            p.extra.insert("noticed".into(), json!(k));
        }
        let start = events::roll(c, &format!("pugLine/{id}/{w}")) % PUG_LINES;
        let i = (0..PUG_LINES).map(|k| (start + k) % PUG_LINES).find(|i| !used.contains(i)).unwrap_or(start);
        used.push(i);
        super::story::say(c, "#pickup", id, &format!("more.irc.pug.{i}"), json!({}), "");
    }
    let s = st_mut(c);
    s["week"] = json!(w);
    s["who"] = json!(went);
}

/// #pickup's lines after a PUG (more.irc.pug.0..)
const PUG_LINES: u32 = 10;

/// After a PUG this week: maybe a talent stood out (returns who tells you and the question's
/// values; the find is kept until answered)
pub fn found(c: &mut Career) -> Option<(String, Value)> {
    let s = st(c);
    let w = events::abs_week(c);
    if s["week"].as_u64() != Some(w as u64) || s["find"].is_object() || !events::happens(c, "pickup", "pugFind", FIND_PCT) {
        return None;
    }
    let teller = s["who"].as_array().and_then(|a| a.first()).and_then(|v| v.as_str()).map(String::from)?;
    let mut pool = super::tryouts::candidates(c);
    if pool.is_empty() {
        return None;
    }
    let i = events::roll(c, "pugTalent") as usize % pool.len();
    let mut p: Player = pool.swap_remove(i);
    p.id = format!("pk{w}");
    p.clan = String::new();
    p.extra.insert("known".into(), json!("report"));
    p.extra.insert("from".into(), json!("pickup"));
    let a = json!({"name": p.name, "pos": p.pos, "teller": teller});
    st_mut(c)["find"] = serde_json::to_value(&p).unwrap_or(Value::Null);
    Some((teller, a))
}

/// The answer: 0 invite him to Tryouts (default), 1 pass
pub fn answered(c: &mut Career, _e: &Event, choice: usize) {
    if choice == 0 {
        let _ = invite_find(c);
    } else {
        st_mut(c).as_object_mut().map(|m| m.remove("find"));
    }
}

fn invite_find(c: &mut Career) -> Result<String, String> {
    let f = st(c)["find"].clone();
    let mut p: Player = serde_json::from_value(f).map_err(|_| crate::i18n::Msg::new("more.noFind", "Nobody from #pickup is waiting for an invite.").en())?;
    st_mut(c).as_object_mut().map(|m| m.remove("find"));
    if c.player(&p.id).is_some() {
        return Ok(p.id);
    }
    if super::tryouts::full(c) {
        return Err(super::tryouts::full_msg(c));
    }
    p.clan = super::tryouts::TRIAL.into();
    p.extra.insert("line".into(), json!(0));
    p.extra.insert("cond".into(), json!(""));
    let id = p.id.clone();
    c.players.push(p);
    super::people::assign_genders(c);
    let s = st_mut(c);
    if !s["log"].is_array() {
        s["log"] = json!([]);
    }
    if let Some(a) = s["log"].as_array_mut() {
        a.push(json!({"invited": id}));
    }
    Ok(id)
}

/// The route: invite the #pickup find (the same as answering yes)
pub fn invite(c: &mut Career, player: &str) -> Result<(), String> {
    let f = st(c)["find"].clone();
    if f["id"].as_str() != Some(player) {
        return Err(crate::i18n::Msg::new("more.noFind", "Nobody from #pickup is waiting for an invite.").en());
    }
    // (an open question about him: answered yes, so its lines are said)
    if let Some(i) = c.events.iter().position(|e| e.id == "pickupFind" && e.answer.is_none()) {
        return super::story::answer(c, i, 0);
    }
    invite_find(c).map(|_| ())
}

pub fn view(c: &Career) -> Value {
    let s = st(c);
    json!({"on": events::feature(c, "pickup"), "week": s["week"], "who": s["who"], "find": s["find"].as_object().map(|p| json!({"id": p.get("id"), "name": p.get("name"), "pos": p.get("pos")}))})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pugs_tire_a_little_and_finds_come_to_tryouts() {
        let mut c = crate::career::new_career("pk1", "cstrike", 1);
        events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
        events::set(&mut c, "lots", &[]).unwrap();
        let mut played = false;
        for _ in 0..10 {
            c.week += 1;
            after_week(&mut c);
            if st(&c)["week"].as_u64() == Some(events::abs_week(&c) as u64) {
                played = true;
                let who = st(&c)["who"][0].as_str().unwrap().to_string();
                assert!(super::super::rest::tired(c.player(&who).unwrap()) > 0);
                if found(&mut c).is_some() {
                    let id = st(&c)["find"]["id"].as_str().unwrap().to_string();
                    invite(&mut c, &id).unwrap();
                    assert_eq!(c.player(&id).unwrap().clan, super::super::tryouts::TRIAL);
                    return;
                }
            }
        }
        assert!(played, "lots: a PUG within ten weeks");
    }

    #[test]
    fn pickup_lines_dont_repeat_within_a_week() {
        // (K-44: "got kicked from a pug for being too good lol" four times in seven lines)
        let mut c = crate::career::new_career("pk3", "cstrike", 1);
        events::set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
        events::set(&mut c, "lots", &[]).unwrap();
        for _ in 0..12 {
            c.week += 1;
            let before = c.messages.len();
            after_week(&mut c);
            let keys: Vec<&str> = c.messages[before..].iter().filter(|m| m.chan == "#pickup").map(|m| m.key.as_str()).collect();
            let mut u = keys.clone();
            u.sort();
            u.dedup();
            assert_eq!(u.len(), keys.len(), "{keys:?}");
        }
    }

    #[test]
    fn focused_world_has_no_pugs() {
        let mut c = crate::career::new_career("pk2", "cstrike", 1);
        events::set_world(&mut c, "focused", &serde_json::Map::new()).unwrap();
        for _ in 0..10 {
            c.week += 1;
            after_week(&mut c);
        }
        assert!(st(&c)["week"].is_null());
    }
}
