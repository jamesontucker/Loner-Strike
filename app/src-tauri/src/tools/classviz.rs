//! Class Studio's visualizer as data (docs/CLASSES.md §6; MCP class_viz and the studio's charts
//! draw the same numbers): a class's stats against a stock player and the other classes, and the
//! ability timeline over a minute.
//!
//! - Speed: 250 with a knife, 221 with a rifle (the AK's), times `speed`.
//! - Effective health against a typical rifle: the game's armor rule (armor ratio 0.5, bonus
//!   0.5): health takes half of each hit and armor a quarter, so EHP = hp + min(2·armor, hp);
//!   per weapon, its armor-piercing ratio (the game's table) changes the half.
//! - Jump height 45 × jump / gravity units (the stock 45), its time in the air, knockback.
//! - The timeline: each ability used as soon as it's ready (cooldown from the use, uses per life
//!   respected), its active time (the longest `time=` among its behaviors), a passive one on
//!   the whole minute, and the passive timer's ticks.

use super::classes::{Class, MAX_ABILITIES, MIN_CD, TRIGGERS};
use super::weapons::fmt_num;
use serde_json::{json, Value};

pub const KNIFE_SPEED: f32 = 250.0;
pub const RIFLE_SPEED: f32 = 221.0;
pub const STOCK_JUMP: f32 = 45.0;
/// sv_gravity's stock 800 and the jump speed for 45 units with it
pub const GRAVITY: f32 = 800.0;
pub const JUMP_SPEED: f32 = 268.3;
/// the game's armor ratio and bonus (CBasePlayer::TakeDamage)
pub const ARMOR_RATIO: f32 = 0.5;
pub const ARMOR_BONUS: f32 = 0.5;
/// What each weapon multiplies the armor ratio by (the game's table): above 1 goes through
/// armor more. Weapons not listed: 1.
pub const ARMOR_PIERCE: [(&str, f32); 16] = [
    ("ak47", 1.55),
    ("galil", 1.55),
    ("m4a1", 1.4),
    ("aug", 1.4),
    ("famas", 1.4),
    ("sg552", 1.4),
    ("awp", 1.95),
    ("scout", 1.7),
    ("knife", 1.7),
    ("g3sg1", 1.65),
    ("sg550", 1.45),
    ("m249", 1.5),
    ("deagle", 1.5),
    ("fiveseven", 1.5),
    ("p90", 1.5),
    ("p228", 1.25),
];
/// The weapons the detail view lists (the rest of the game's are 1 or near it).
pub const DETAIL: [&str; 8] = ["ak47", "m4a1", "awp", "deagle", "usp", "mp5navy", "m3", "knife"];

pub fn pierce(weapon: &str) -> f32 {
    match weapon {
        "elite" | "glock18" => 1.05,
        "mac10" => 0.95,
        w => ARMOR_PIERCE.iter().find(|(n, _)| *n == w).map(|(_, r)| *r).unwrap_or(1.0),
    }
}

/// Damage it takes to kill `hp` health with `armor` armor against a weapon of armor-piercing
/// `mult` (the game's rule: health takes ratio×mult of each hit, armor bonus× the rest, until the
/// armor runs out).
pub fn ehp(hp: f32, armor: f32, mult: f32) -> f32 {
    let hp = hp.max(1.0);
    let r = (ARMOR_RATIO * mult).min(1.0);
    if armor <= 0.0 || r >= 1.0 {
        return hp;
    }
    // damage until the armor is gone, and the health lost on the way
    let to_empty = armor / ((1.0 - r) * ARMOR_BONUS);
    if r * to_empty >= hp {
        hp / r
    } else {
        to_empty + (hp - r * to_empty)
    }
}

/// A number for the JSON: to one decimal (f32 values would show their binary tails).
fn round1(x: f32) -> f64 {
    (x as f64 * 10.0).round() / 10.0
}

/// ...and to three decimals.
fn r3(x: f32) -> f64 {
    (x as f64 * 1000.0).round() / 1000.0
}

/// One class's numbers.
pub fn stats(c: &Class) -> Value {
    let g = c.gravity.max(0.1);
    let height = STOCK_JUMP * c.jump / g;
    // (the plugin sets sqrt(jump) × the stock speed: the height asked, gravity accounted)
    let air = 2.0 * JUMP_SPEED * c.jump.max(0.0).sqrt() / (GRAVITY * g);
    let by_weapon: Vec<Value> = DETAIL.iter().map(|w| json!({"weapon": w, "pierce": r3(pierce(w)), "ehp": round1(ehp(c.health, c.armor, pierce(w)))})).collect();
    json!({
        "name": c.name,
        "display": c.display,
        "health": r3(c.health),
        "armor": r3(c.armor),
        "helmet": c.helmet >= 1.0,
        "speedKnife": round1(KNIFE_SPEED * c.speed),
        "speedRifle": round1(RIFLE_SPEED * c.speed),
        "ehp": round1(ehp(c.health, c.armor, 1.0)),
        "ehpByWeapon": by_weapon,
        "jumpHeight": round1(height),
        "airTime": (air as f64 * 100.0).round() / 100.0,
        "knockback": r3(c.knockback),
        "gravity": r3(c.gravity),
    })
}

/// A behavior list's active time: the longest `time=` among its behaviors (0: instant).
pub fn active_time(behaviors: &str) -> f32 {
    super::weaponlayer::entries(behaviors)
        .iter()
        .flat_map(|(_, kv)| kv.iter().filter(|(k, _)| k == "time").map(|(_, v)| v.trim().parse::<f32>().unwrap_or(0.0)))
        .filter(|t| t.is_finite())
        .fold(0.0_f32, f32::max)
}

/// Each ability used as soon as it's ready over `secs` seconds, and the passive timer's ticks.
pub fn timeline(c: &Class, secs: f32) -> Value {
    let mut rows = Vec::new();
    // (the key each one ends up on: "menu" for the ability menu)
    let (on, _) = c.resolved_keys();
    for i in 0..MAX_ABILITIES {
        let a = c.ability(i);
        if !a.is_set() {
            continue;
        }
        let active = active_time(&a.behaviors);
        let name = if a.name.is_empty() { a.behaviors.split_whitespace().next().unwrap_or("").to_string() } else { a.name.clone() };
        if a.passive() {
            rows.push(json!({"slot": i + 1, "name": name, "key": a.key, "passive": true, "uses": [], "active": [{"from": 0.0, "to": r3(secs)}], "cooldown": [], "count": 0}));
            continue;
        }
        let cd = a.cd.max(MIN_CD);
        let limit = a.uses as usize;
        let mut uses: Vec<f64> = Vec::new();
        let mut actives: Vec<Value> = Vec::new();
        let mut cools: Vec<Value> = Vec::new();
        let mut t = 0.0_f32;
        while t < secs && (limit == 0 || uses.len() < limit) && uses.len() < 1000 {
            uses.push(r3(t));
            if active > 0.0 {
                actives.push(json!({"from": r3(t), "to": r3((t + active).min(secs))}));
            }
            cools.push(json!({"from": r3(t), "to": r3((t + cd).min(secs))}));
            t += cd;
        }
        rows.push(json!({"slot": i + 1, "name": name, "key": on.get(i).unwrap_or(&a.key), "passive": false, "cd": r3(cd), "activeTime": r3(active), "limit": limit, "uses": uses, "active": actives, "cooldown": cools, "count": uses.len()}));
    }
    let timer: Vec<f64> = if c.triggers.contains_key("on_timer") {
        let step = c.timer.max(1.0);
        (1..).map(|n| n as f32 * step).take_while(|t| *t <= secs).take(300).map(r3).collect()
    } else {
        vec![]
    };
    let passive: Vec<&str> = TRIGGERS.iter().copied().filter(|t| c.triggers.contains_key(&format!("on_{t}"))).collect();
    json!({"secs": secs, "abilities": rows, "timer": timer, "triggers": passive})
}

/// Everything the visualizer shows: this class, a stock player and the others side by side, the
/// timeline, and a line saying how it compares.
pub fn all(c: &Class, others: &[Class]) -> Value {
    let stock = {
        let mut s = super::classes::defaults("stock");
        s.display = "Stock player".into();
        s
    };
    let mine = stats(c);
    let mut compare = vec![stats(&stock)];
    compare.extend(others.iter().filter(|o| o.name != c.name).take(31).map(stats));
    let ehp_ratio = mine["ehp"].as_f64().unwrap_or(100.0) / 100.0;
    let line = crate::i18n::Msg::new("tools.classes.viz.summary", "{{name}} runs {{speed}} with a knife (stock 250), takes {{damage}} damage from a rifle to go down (stock 100, {{ratio}}×), jumps {{jump}} units (stock 45).")
        .arg("name", if c.display.is_empty() { c.name.as_str() } else { c.display.as_str() })
        .arg("speed", fmt_num(mine["speedKnife"].as_f64().unwrap_or(0.0) as f32))
        .arg("damage", fmt_num(mine["ehp"].as_f64().unwrap_or(0.0) as f32))
        .arg("ratio", fmt_num((ehp_ratio * 100.0).round() as f32 / 100.0))
        .arg("jump", fmt_num(mine["jumpHeight"].as_f64().unwrap_or(0.0) as f32))
        .en();
    json!({"stats": mine, "compare": compare, "timeline": timeline(c, 60.0), "summary": line})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::classes::defaults;

    #[test]
    fn the_armor_rule() {
        // EHP = hp + min(2A, hp) against a ratio-1 weapon
        assert_eq!(ehp(100.0, 0.0, 1.0), 100.0);
        assert_eq!(ehp(100.0, 25.0, 1.0), 150.0);
        assert_eq!(ehp(100.0, 50.0, 1.0), 200.0);
        assert_eq!(ehp(100.0, 100.0, 1.0), 200.0, "capped at twice the health");
        // an AK goes through more: less than the plain rule
        assert!(ehp(100.0, 100.0, 1.55) < 200.0 && ehp(100.0, 100.0, 1.55) > 100.0);
        // a ratio past 1 (0.5 × 2) is all health
        assert_eq!(ehp(100.0, 100.0, 2.0), 100.0);
        assert_eq!(pierce("awp"), 1.95);
        assert_eq!(pierce("usp"), 1.0);
    }

    #[test]
    fn stats_numbers() {
        let mut c = defaults("scout");
        c.speed = 1.2;
        c.jump = 1.5;
        c.gravity = 0.75;
        c.health = 90.0;
        c.armor = 30.0;
        let s = stats(&c);
        assert_eq!(s["speedKnife"], json!(300.0));
        assert_eq!(s["speedRifle"], json!(265.2));
        assert_eq!(s["jumpHeight"], json!(90.0), "45 × 1.5 / 0.75");
        assert_eq!(s["ehp"], json!(150.0), "90 + min(60, 90)");
        let stock = stats(&defaults("stock"));
        assert_eq!((stock["speedKnife"].clone(), stock["ehp"].clone(), stock["jumpHeight"].clone()), (json!(250.0), json!(100.0), json!(45.0)));
        // the stock jump is about two thirds of a second in the air
        let air = stock["airTime"].as_f64().unwrap();
        assert!((air - 0.67).abs() < 0.02, "{air}");
        assert_eq!(s["ehpByWeapon"].as_array().unwrap().len(), DETAIL.len());
    }

    #[test]
    fn the_timeline_uses_each_ability_when_ready() {
        let mut c = defaults("t");
        c.set("ability1", "dash force=700");
        c.set("ability1_cd", "6");
        c.set("ability2", "jetpack force=300 time=2 | speed factor=1.5 time=4");
        c.set("ability2_cd", "20");
        c.set("ability2_uses", "2");
        c.set("ability2_key", "nightvision");
        c.set("ability3", "wall_climb speed=200");
        c.set("ability3_key", "passive");
        c.set("on_timer", "heal hps=5");
        c.set("timer", "15");
        let t = timeline(&c, 60.0);
        let rows = t["abilities"].as_array().unwrap();
        assert_eq!(rows[0]["count"], json!(10), "0, 6, ... 54");
        assert_eq!(rows[0]["active"], json!([]), "a dash is instant");
        assert_eq!(rows[1]["uses"], json!([0.0, 20.0]), "two uses a life");
        assert_eq!(rows[1]["activeTime"], json!(4.0));
        assert_eq!(rows[2]["passive"], json!(true));
        // past the third: on the menu, every one drawn
        for n in 4..=MAX_ABILITIES {
            c.set(&format!("ability{n}"), "dash");
        }
        let full = timeline(&c, 60.0);
        assert_eq!(full["abilities"].as_array().unwrap().len(), MAX_ABILITIES);
        assert_eq!(full["abilities"][15]["key"], json!("menu"));
        assert_eq!(full["abilities"][1]["key"], json!("nightvision"));
        assert_eq!(t["timer"], json!([15.0, 30.0, 45.0, 60.0]));
        assert_eq!(active_time("dash"), 0.0);
        // all of it, with the stock player first in the comparison
        let v = all(&c, &[defaults("other"), c.clone()]);
        assert_eq!(v["compare"].as_array().unwrap().len(), 2, "stock and the other (not itself)");
        assert!(v["summary"].as_str().unwrap().contains("stock 250"));
    }
}
