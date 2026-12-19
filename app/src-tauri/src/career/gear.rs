//! Gear from the clan fund (CAREER-PLAN.md additions, item 6): comfort, never skill.
//!
//! - **For a player**: a 19" CRT (tiredness builds 15% slower), an optical mouse, a closed headset
//!   (each +1 morale and a good memory when given; with two comfort items a low mood lifts a step
//!   each match week). **For the clan**: a spare parts box (the next broken PC is fixed for free).
//! - **A broken PC**: rare, mostly on old PCs, said the night before a match (never the same week as
//!   other bad luck: events.rs). With spare parts it's a one-line non-event; otherwise one question
//!   with a sensible default: the fund pays the repair if it can, else he plays on a laptop (a
//!   small dip that night).
//!
//! State: player extra "gear" [items], "laptop" (tonight on a laptop), "oldPc"; career extra
//! "gear" {spares}.

use super::save::Career;
use serde_json::{json, Value};

pub struct Item {
    pub id: &'static str,
    pub cost: i32,
    pub clan: bool,
}

pub const ITEMS: &[Item] = &[
    Item { id: "crt", cost: 35, clan: false },
    Item { id: "mouse", cost: 9, clan: false },
    Item { id: "headset", cost: 14, clan: false },
    Item { id: "spares", cost: 18, clan: true },
];
pub const REPAIR: i32 = 15;
/// Normal chance a week that someone's PC breaks (old PCs three times as likely)
pub const BREAK_PCT: u32 = 6;

pub fn has(c: &Career, who: &str, item: &str) -> bool {
    c.player(who).and_then(|p| p.extra.get("gear")).and_then(|g| g.as_array()).is_some_and(|a| a.iter().any(|x| x.as_str() == Some(item)))
}

/// How much (percent) gear softens tiredness for a player
pub fn softens(c: &Career, who: &str) -> i64 {
    if has(c, who, "crt") {
        15
    } else {
        0
    }
}

pub fn spares(c: &Career) -> i64 {
    c.extra.get("gear").and_then(|g| g.get("spares")).and_then(|v| v.as_i64()).unwrap_or(0)
}

fn set_spares(c: &mut Career, n: i64) {
    let g = c.extra.entry("gear").or_insert_with(|| json!({}));
    g["spares"] = json!(n.max(0));
}

/// An old PC: seeded per player (about a third)
pub fn old_pc(c: &Career, who: &str) -> bool {
    if let Some(v) = c.player(who).and_then(|p| p.extra.get("oldPc")).and_then(|v| v.as_bool()) {
        return v;
    }
    who.bytes().fold(31u32, |h, b| h.wrapping_mul(33) ^ b as u32) % 3 == 0
}

/// Buys an item from the fund (for a player of yours, or the clan)
pub fn buy(c: &mut Career, item: &str, who: &str) -> Result<(), String> {
    let it = ITEMS.iter().find(|i| i.id == item).ok_or_else(|| crate::i18n::Msg::new("career.noSuchGear", "That isn't in the shop.").en())?;
    if c.fund < it.cost {
        return Err(crate::i18n::Msg::new("career.fundShort", "The clan fund doesn't have that much.").en());
    }
    if it.clan {
        c.fund -= it.cost;
        let n = spares(c);
        set_spares(c, n + 1);
        super::money::ledger(c, json!({"key": "more.money.gear", "item": item, "amount": -it.cost}));
        return Ok(());
    }
    let me = c.clan.id.clone();
    if !c.player(who).is_some_and(|p| p.clan == me) || who == "you" {
        return Err(crate::i18n::Msg::new("career.notYours", "That player isn't in your clan.").en());
    }
    if has(c, who, item) {
        return Err(crate::i18n::Msg::new("career.hasGear", "That player already has one.").en());
    }
    c.fund -= it.cost;
    if let Some(p) = c.player_mut(who) {
        let g = p.extra.entry("gear").or_insert_with(|| json!([]));
        if let Some(a) = g.as_array_mut() {
            a.push(json!(item));
        }
        p.morale = (p.morale + 1).clamp(-5, 5);
        p.feel = (p.feel + 1).clamp(-5, 5);
        if item == "crt" {
            p.extra.insert("oldPc".into(), json!(false));
        }
    }
    super::money::ledger(c, json!({"key": "more.money.gear", "item": item, "who": who, "amount": -it.cost}));
    super::story::remember(c, who, "more.memories.gotGear", json!({"item": item}), 1, "");
    super::story::say(c, "#clan", who, &format!("more.irc.gear.{item}"), json!({}), "");
    Ok(())
}

/// A match week: two comfort items lift a low mood a step
pub fn after_week(c: &mut Career) {
    let me = c.clan.id.clone();
    let ids: Vec<String> = c.players.iter().filter(|p| p.clan == me).map(|p| p.id.clone()).collect();
    for id in ids {
        let comfort = ["mouse", "headset", "crt"].iter().filter(|i| has(c, &id, i)).count();
        if comfort >= 2 {
            if let Some(p) = c.player_mut(&id).filter(|p| p.morale < 1) {
                p.morale += 1;
            }
        }
    }
}

/// The night before a match: maybe someone's PC breaks. Spare parts fix it quietly; else one
/// question (more.rs asks it). Returns the player whose PC broke and whether it's fixed already.
pub fn maybe_break(c: &mut Career, night: &str) -> Option<(String, bool)> {
    if !super::events::bad_ok(c) || !super::events::on(c, "gear") {
        return None;
    }
    let me = c.clan.id.clone();
    // (a person's PC never breaks in the story: co-op)
    let starters: Vec<String> = c.players.iter().filter(|p| p.clan == me && !p.bench && !super::coop::is_human(p)).map(|p| p.id.clone()).collect();
    let who = starters.into_iter().find(|id| {
        let pct = if old_pc(c, id) { BREAK_PCT * 3 } else { BREAK_PCT / 2 };
        super::events::happens(c, "gear", &format!("pc/{id}"), pct / 2)
    })?;
    super::events::bad(c);
    if spares(c) > 0 {
        let n = spares(c);
        set_spares(c, n - 1);
        if let Some(p) = c.player_mut(&who) {
            p.extra.insert("oldPc".into(), json!(false));
        }
        super::story::say(c, "#clan", &who, "more.irc.pcFixedSpares", json!({}), night);
        return Some((who, true));
    }
    Some((who, false))
}

/// The answer to a broken PC: 0 the fund pays, 1 a laptop tonight, 2 he sits out (story.rs's
/// choice table does the sitting out and the morale)
pub fn answered(c: &mut Career, who: &str, choice: usize) {
    match choice {
        0 if c.fund >= REPAIR => {
            c.fund -= REPAIR;
            super::money::ledger(c, json!({"key": "more.money.repair", "who": who, "amount": -REPAIR}));
            if let Some(p) = c.player_mut(who) {
                p.extra.insert("oldPc".into(), json!(false));
            }
        }
        0 | 1 => {
            if let Some(p) = c.player_mut(who) {
                p.extra.insert("laptop".into(), json!(true));
            }
        }
        _ => {}
    }
}

/// The default answer: the fund pays if it can, else the laptop
pub fn default_answer(c: &Career) -> usize {
    if c.fund >= REPAIR {
        0
    } else {
        1
    }
}

/// Tonight on a laptop: (aim, nerve) dip
pub fn dip(p: &super::save::Player) -> (f32, f32) {
    if p.extra.get("laptop").is_some() {
        (-0.06, -0.02)
    } else {
        (0.0, 0.0)
    }
}

/// After a night: the laptop goes back
pub fn after_night(c: &mut Career) {
    for p in c.players.iter_mut() {
        p.extra.remove("laptop");
    }
}

pub fn view(c: &Career) -> Value {
    let me = &c.clan.id;
    let who: Vec<Value> = c.players.iter().filter(|p| &p.clan == me).map(|p| json!({"id": p.id, "gear": p.extra.get("gear").cloned().unwrap_or(json!([])), "oldPc": old_pc(c, &p.id)})).collect();
    json!({"items": ITEMS.iter().map(|i| json!({"id": i.id, "cost": i.cost, "clan": i.clan})).collect::<Vec<_>>(), "spares": spares(c), "repair": REPAIR, "players": who})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buying_gear_and_a_broken_pc() {
        let mut c = crate::career::new_career("gear1", "cstrike", 1);
        c.fund = 60;
        let me = c.clan.id.clone();
        let a = c.players.iter().find(|p| p.clan == me).unwrap().id.clone();
        buy(&mut c, "crt", &a).unwrap();
        assert_eq!(c.fund, 25);
        assert!(has(&c, &a, "crt") && softens(&c, &a) == 15);
        assert!(buy(&mut c, "crt", &a).is_err());
        assert!(buy(&mut c, "crt", &a).is_err());
        assert!(buy(&mut c, "headset", "nobody").is_err());
        buy(&mut c, "spares", "").unwrap();
        assert_eq!(spares(&c), 1);
        assert!(buy(&mut c, "spares", "").is_err(), "fund too low");
        // a broken PC with spares: fixed quietly; never twice inside the cooldown
        c.extra.insert("living".into(), json!({"freq": "lots", "world": "full"}));
        let mut broke = None;
        for w in 1..200 {
            c.week = w;
            if let Some(b) = maybe_break(&mut c, "x") {
                broke = Some((w, b));
                break;
            }
        }
        let (w, (_who, fixed)) = broke.expect("a PC breaks sometime");
        assert!(fixed && spares(&c) == 0);
        c.week = w + 1;
        assert!(maybe_break(&mut c, "x").is_none());
        // the laptop answer
        c.fund = 0;
        assert_eq!(default_answer(&c), 1);
        answered(&mut c, &a, 0);
        assert!(dip(c.player(&a).unwrap()).0 < 0.0);
        after_night(&mut c);
        assert_eq!(dip(c.player(&a).unwrap()).0, 0.0);
    }
}
