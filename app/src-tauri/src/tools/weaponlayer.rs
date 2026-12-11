//! Weapon Studio's creative layer (docs/WEAPONS.md §7): effects on events, projectile physics,
//! hitscan extras, behaviors on triggers, items and power-ups. One table of keys that the app,
//! the UI (sent with the status) and MCP all read, matching gm_customweapons.sma `set_key_more`,
//! include/ls_fx.inc `lsfx_parse` and include/ls_abilities.inc `lsab_parse`.
//!
//! Values are kept as the file writes them (`Weapon::more`); an empty value is the game's default
//! and isn't written.

use crate::i18n::Msg;
use super::weapons::{fmt_num, Problem};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Kind {
    /// a number the game keeps between min and max (whole: read as a whole number)
    Num { min: f32, max: f32, whole: bool, default: f32 },
    /// one of these words (the first is the default)
    Choice { words: &'static [&'static str] },
    /// another weapon of this list, by its name ("" none)
    Weapon,
    /// a game file (models/*.mdl, sound/*.wav written without sound/)
    File { dir: &'static str, ext: &'static str },
    /// effects: "<kind> key=value ... | ..." (| between: weapons.ini takes ; as a comment)
    Effects,
    /// behaviors: "<behavior> key=value ... | ..."
    Behaviors,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Key {
    pub key: &'static str,
    /// the studio's group: effects, projectile, hitscan, behaviors, item, other
    pub group: &'static str,
    #[serde(flatten)]
    pub kind: Kind,
}

const fn num(key: &'static str, group: &'static str, min: f32, max: f32, whole: bool, default: f32) -> Key {
    Key { key, group, kind: Kind::Num { min, max, whole, default } }
}
const fn choice(key: &'static str, group: &'static str, words: &'static [&'static str]) -> Key {
    Key { key, group, kind: Kind::Choice { words } }
}

/// Effect events (fx_<event>) and triggers (on_<trigger>), in the plugin's order.
pub const FX_EVENTS: [&str; 8] = ["fire", "hit", "world", "trail", "impact", "bounce", "kill", "headshot"];
pub const TRIGGERS: [&str; 17] = [
    "primary", "secondary", "reload", "held", "timer", "hit", "kill", "bounce", "stick", "pierce", "split", "return", "expire", "proj_hit", "impact", "use", "pickup",
];
/// Effect kinds (ls_fx.inc LSFX_WORDS) and Game Mode Studio's name for each.
pub const FX_KINDS: [(&str, &str); 19] = [
    ("light", "Dynamic Light"),
    ("smoke", "Effect Burst"),
    ("sparks", "Effect Burst"),
    ("tracer", "Tracer"),
    ("beam", "Beam"),
    ("trail", "Trail"),
    ("decal", "Place Decal"),
    ("blood", "Effect Burst"),
    ("explosion", "Explosion"),
    ("ring", "Beam Ring"),
    ("streak", "Streak Splash"),
    ("sprite", "Sprite At"),
    ("firework", "Effect Burst"),
    ("implosion", "Effect Burst"),
    ("tar", "Effect Burst"),
    ("teleport", "Effect Burst"),
    ("lava", "Effect Burst"),
    ("shake", "Screen Shake"),
    ("fade", "Screen Fade"),
];
pub const FX_KEYS: [&str; 8] = ["color", "size", "life", "count", "bright", "sprite", "decal", "who"];
/// Behaviors (ls_abilities.inc LSAB_WORDS) and the keys each reads.
pub const BEHAVIORS: [(&str, &[&str]); 37] = [
    ("teleport", &["to", "telefrag"]),
    ("knockback", &["force", "up"]),
    ("boost", &["force", "up"]),
    ("pull", &["force", "who"]),
    ("grapple", &["speed", "time"]),
    ("release", &[]),
    ("freeze", &["time", "who"]),
    ("slow", &["time", "factor", "who"]),
    ("burn", &["dps", "time", "who"]),
    ("poison", &["dps", "time", "who"]),
    ("heal", &["hps", "time", "max", "who"]),
    ("lifesteal", &["part"]),
    ("mine", &["radius", "arm"]),
    ("detonate", &[]),
    ("homing", &["strength", "cone"]),
    ("gravity", &["value", "time", "who"]),
    ("shield", &["time", "block", "deflect"]),
    ("creature", &["type", "count"]),
    ("zoom", &["level"]),
    ("charge", &["time", "mult"]),
    ("mode", &["to"]),
    ("steal_ammo", &["amount"]),
    ("mark", &["time", "color", "who"]),
    ("damage", &["amount", "radius"]),
    ("explode", &["radius", "damage"]),
    ("spawn", &["proj", "count", "spread"]),
    ("dash", &["force", "up"]),
    ("jetpack", &["force", "time"]),
    ("speed", &["factor", "time", "who"]),
    ("invisible", &["time", "alpha", "who"]),
    ("power", &["mult", "time", "who"]),
    ("armor", &["amount", "max", "who"]),
    ("ammo", &["amount", "who"]),
    // shared with Class Studio (docs/CLASSES.md §2), at the end of ls_abilities.inc's list
    ("double_jump", &["jumps", "up", "time"]),
    ("wall_climb", &["speed", "time"]),
    ("aura", &["hps", "radius", "time", "who"]),
    ("scream", &["radius", "time", "factor"]),
];

pub const ROLES: [&str; 3] = ["gun", "utility", "movement"];
pub const KINDS: [&str; 2] = ["weapon", "item"];

/// Every creative-layer key, in the order a new section writes them.
pub fn keys() -> Vec<Key> {
    let mut out = vec![
        choice("kind", "other", &KINDS),
        choice("role", "other", &ROLES),
        num("part", "other", 0.0, 1.0, true, 0.0),
        num("ammo_use", "other", 0.0, 10.0, true, 1.0),
        num("alt_rate", "other", 0.05, 10.0, false, 0.5),
        num("timer", "other", 0.1, 60.0, false, 1.0),
        // projectile physics
        num("proj_accel", "projectile", -5000.0, 5000.0, false, 0.0),
        num("proj_drag", "projectile", 0.0, 10.0, false, 0.0),
        num("proj_bounces", "projectile", 0.0, 20.0, true, 0.0),
        num("proj_elastic", "projectile", 0.0, 1.5, false, 0.6),
        num("proj_friction", "projectile", 0.0, 1.0, false, 0.2),
        choice("proj_sticky", "projectile", &["none", "world", "players", "both"]),
        num("proj_pierce", "projectile", 0.0, 10.0, true, 0.0),
        num("proj_life", "projectile", 0.1, 120.0, false, 8.0),
        num("proj_fuse", "projectile", 0.0, 60.0, false, 0.0),
        num("proj_arm", "projectile", 0.0, 10.0, false, 0.0),
        num("proj_homing", "projectile", 0.0, 20.0, false, 0.0),
        num("proj_home_cone", "projectile", 5.0, 180.0, false, 60.0),
        num("proj_retarget", "projectile", 0.0, 10.0, false, 0.0),
        num("proj_return", "projectile", 0.0, 10.0, false, 0.0),
        num("proj_orbit", "projectile", 0.0, 400.0, false, 0.0),
        num("proj_orbit_speed", "projectile", -1080.0, 1080.0, false, 180.0),
        Key { key: "proj_split", group: "projectile", kind: Kind::Weapon },
        num("proj_split_count", "projectile", 1.0, 8.0, true, 4.0),
        choice("proj_split_on", "projectile", &["impact", "timer", "expire", "bounce"]),
        num("proj_split_spread", "projectile", 0.0, 180.0, false, 30.0),
        num("proj_split_time", "projectile", 0.05, 30.0, false, 1.0),
        num("proj_remote", "projectile", 0.0, 1.0, true, 0.0),
        num("proj_size", "projectile", 0.0, 32.0, false, 0.0),
        num("proj_spin", "projectile", -1440.0, 1440.0, false, 0.0),
        num("proj_max", "projectile", 0.0, 24.0, true, 0.0),
        num("proj_mine", "projectile", 0.0, 500.0, false, 0.0),
        // hitscan
        num("ricochet", "hitscan", 0.0, 5.0, true, 0.0),
        num("ricochet_angle", "hitscan", 1.0, 90.0, false, 30.0),
        num("penetrate", "hitscan", 0.0, 64.0, false, 0.0),
        num("penetrate_keep", "hitscan", 0.0, 1.0, false, 0.6),
        num("chain", "hitscan", 0.0, 8.0, true, 0.0),
        num("chain_range", "hitscan", 50.0, 1000.0, false, 300.0),
        num("chain_keep", "hitscan", 0.0, 1.0, false, 0.7),
        num("beam_heal", "hitscan", 0.0, 1.0, true, 0.0),
        num("cone_area", "hitscan", 0.0, 90.0, false, 0.0),
        num("cone_range", "hitscan", 50.0, 1000.0, false, 300.0),
        // items
        choice("item_use", "item", &["touch", "carry"]),
        num("item_time", "item", 0.0, 600.0, false, 0.0),
        choice("item_stack", "item", &["restart", "add", "keep"]),
        Key { key: "model_item", group: "item", kind: Kind::File { dir: "models", ext: ".mdl" } },
        Key { key: "snd_use", group: "item", kind: Kind::File { dir: "sound", ext: ".wav" } },
    ];
    for e in FX_EVENTS {
        out.push(Key { key: leak(format!("fx_{e}")), group: "effects", kind: Kind::Effects });
    }
    for t in TRIGGERS {
        out.push(Key { key: leak(format!("on_{t}")), group: "behaviors", kind: Kind::Behaviors });
    }
    out
}

// (the fx_/on_ keys are built once; a handful of short strings for the program's life)
fn leak(s: String) -> &'static str {
    use std::sync::Mutex;
    static KEEP: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut k = KEEP.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(x) = k.iter().find(|x| **x == s) {
        return x;
    }
    let x: &'static str = Box::leak(s.into_boxed_str());
    k.push(x);
    x
}

pub fn find(key: &str) -> Option<Key> {
    keys().into_iter().find(|k| k.key == key)
}

pub fn is_key(key: &str) -> bool {
    find(key).is_some()
}

/// atof as the plugin reads it.
fn atof(s: &str) -> f32 {
    let t = s.trim();
    let mut end = 0;
    let mut dot = false;
    for (i, c) in t.bytes().enumerate() {
        if c.is_ascii_digit() || (i == 0 && (c == b'-' || c == b'+')) || (c == b'.' && !dot) {
            dot |= c == b'.';
            end = i + 1;
        } else {
            break;
        }
    }
    t[..end].parse().unwrap_or(0.0)
}

/// A value as the game would hold it ("" = the default, not written).
pub fn normalize(key: &str, value: &str) -> String {
    let v = value.trim();
    let Some(k) = find(key) else { return String::new() };
    if v.is_empty() {
        return String::new();
    }
    match k.kind {
        Kind::Num { min, max, whole, default } => {
            let mut x = atof(v);
            if whole {
                x = x.trunc();
            }
            let x = x.clamp(min, max);
            if x == default {
                String::new()
            } else {
                fmt_num(x)
            }
        }
        Kind::Choice { words } => match words.iter().find(|w| w.eq_ignore_ascii_case(v)) {
            Some(w) if *w != words[0] => w.to_string(),
            _ => String::new(),
        },
        Kind::Weapon => v.to_ascii_lowercase(),
        // lists: one space between words, " | " between entries
        Kind::Effects | Kind::Behaviors => v
            .split('|')
            .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" | "),
        Kind::File { .. } => v.to_string(),
    }
}

/// One entry of an effect or behavior list: its word and key=value pairs.
pub fn entries(text: &str) -> Vec<(String, Vec<(String, String)>)> {
    text.split('|')
        .filter_map(|p| {
            let mut it = p.split_whitespace();
            let word = it.next()?.to_ascii_lowercase();
            let kv = it.filter_map(|x| x.split_once('=').map(|(a, b)| (a.to_ascii_lowercase(), b.to_string()))).collect();
            Some((word, kv))
        })
        .collect()
}

fn fx_kind(w: &str) -> bool {
    FX_KINDS.iter().any(|(k, _)| *k == w) || ["dlight", "dynamic_light", "flash"].contains(&w)
}

fn behavior_keys(w: &str) -> Option<&'static [&'static str]> {
    let w = match w {
        "stealammo" | "steal" => "steal_ammo",
        "reveal" => "mark",
        x => x,
    };
    BEHAVIORS.iter().find(|(k, _)| *k == w).map(|(_, keys)| *keys)
}

/// A sprite an effect names: a safe path under sprites/.
fn sprite_ok(p: &str) -> bool {
    super::weapons::safe_rel(p) && p.to_ascii_lowercase().starts_with("sprites/") && p.len() < 96
}

/// What's wrong with one weapon's creative-layer values. `names`: every weapon in the list (for
/// split children and mode switches).
pub fn check(at: &str, more: &std::collections::BTreeMap<String, String>, names: &[&str], items: bool) -> Vec<Problem> {
    let p = |field: &str, text: String, error: bool| Problem { at: at.into(), field: field.into(), text, error };
    let mut out = Vec::new();
    for (key, value) in more {
        let Some(k) = find(key) else {
            out.push(p(key, Msg::new("tools.weapons.check.unknownKey", "{{key}} isn't a setting the game knows (it's kept, and ignored).").arg("key", key).en(), false));
            continue;
        };
        let v = value.trim();
        if v.is_empty() {
            continue;
        }
        match k.kind {
            Kind::Num { min, max, .. } => {
                let x: f32 = v.parse().unwrap_or(f32::NAN);
                if !x.is_finite() {
                    out.push(p(key, Msg::new("tools.weapons.check.number", "Type a number.").en(), true));
                } else if x < min || x > max {
                    out.push(p(key, Msg::new("tools.weapons.check.between", "The game keeps this between {{min}} and {{max}}.").arg("min", fmt_num(min)).arg("max", fmt_num(max)).en(), false));
                }
            }
            Kind::Choice { words } => {
                if !words.iter().any(|w| w.eq_ignore_ascii_case(v)) {
                    out.push(p(key, Msg::new("tools.weapons.check.unknownChoice", "{{word}} isn't one the game knows ({{words}}).").arg("word", v).arg("words", words.join(", ")).en(), true));
                }
            }
            Kind::Weapon => {
                if v == at {
                    out.push(p(key, Msg::new("tools.weapons.check.splitSelf", "A weapon can't split into itself.").en(), true));
                } else if !names.contains(&v) {
                    out.push(p(key, Msg::new("tools.weapons.check.noSuchWeapon", "There's no weapon named {{name}} in this list.").arg("name", v).en(), true));
                }
            }
            Kind::File { dir, ext } => {
                let ok = if dir == "sound" {
                    super::creatures::safe_sound(v)
                } else {
                    super::weapons::safe_rel(v) && v.to_ascii_lowercase().starts_with(&format!("{dir}/")) && v.to_ascii_lowercase().ends_with(ext) && v.len() < 96
                };
                if !ok {
                    out.push(p(key, Msg::new("tools.weapons.check.filePath", "This is a file under {{dir}}/ ending in {{ext}} (plain names, no spaces).").arg("dir", dir).arg("ext", ext).en(), true));
                }
            }
            Kind::Effects => {
                let list = entries(v);
                if list.len() > 4 {
                    out.push(p(key, Msg::new("tools.weapons.check.fxCount", "Up to 4 effects an event.").en(), true));
                }
                for (word, kv) in &list {
                    if !fx_kind(word) {
                        out.push(p(key, Msg::new("tools.weapons.check.fxUnknown", "{{word}} isn't an effect the game knows.").arg("word", word).en(), true));
                        continue;
                    }
                    for (k2, v2) in kv {
                        if !FX_KEYS.contains(&k2.as_str()) && k2 != "colour" {
                            out.push(p(key, Msg::new("tools.weapons.check.fxKey", "{{word}}: {{key}} isn't one of its settings ({{keys}}).").arg("word", word).arg("key", k2).arg("keys", FX_KEYS.join(", ")).en(), false));
                        } else if k2 == "sprite" && !sprite_ok(v2) {
                            out.push(p(key, Msg::new("tools.weapons.check.fxSprite", "{{word}}: a sprite is a file under sprites/ ending in .spr.").arg("word", word).en(), true));
                        }
                    }
                }
            }
            Kind::Behaviors => {
                let list = entries(v);
                if list.len() > 4 {
                    out.push(p(key, Msg::new("tools.weapons.check.bhCount", "Up to 4 behaviors a trigger.").en(), true));
                }
                for (word, kv) in &list {
                    let Some(allowed) = behavior_keys(word) else {
                        out.push(p(key, Msg::new("tools.weapons.check.bhUnknown", "{{word}} isn't a behavior the game knows.").arg("word", word).en(), true));
                        continue;
                    };
                    for (k2, v2) in kv {
                        if !allowed.contains(&k2.as_str()) {
                            out.push(p(key, if allowed.is_empty() { Msg::new("tools.weapons.check.bhKeyNone", "{{word}}: {{key}} isn't one of its settings (it has none).").arg("word", word).arg("key", k2).en() } else { Msg::new("tools.weapons.check.bhKey", "{{word}}: {{key}} isn't one of its settings ({{keys}}).").arg("word", word).arg("key", k2).arg("keys", allowed.join(", ")).en() }, false));
                        } else if (k2 == "proj" || (k2 == "to" && word == "mode")) && !names.contains(&v2.as_str()) {
                            out.push(p(key, Msg::new("tools.weapons.check.bhNoWeapon", "{{word}}: there's no weapon named {{name}} in this list.").arg("word", word).arg("name", v2).en(), true));
                        } else if k2 == "to" && word == "teleport" && !["proj", "hit", "aim"].contains(&v2.as_str()) {
                            out.push(p(key, Msg::new("tools.weapons.check.teleportTo", "teleport: to is proj, hit or aim.").en(), true));
                        } else if k2 == "type" && !super::weapons::valid_name(v2) && !super::creaturepack::is_shared_name(v2) {
                            out.push(p(key, Msg::new("tools.weapons.check.creatureType", "creature: type is a Creature Studio type's name.").en(), true));
                        } else if k2 == "who" && word == "aura" && !["team", "enemy"].contains(&v2.to_ascii_lowercase().as_str()) {
                            out.push(p(key, Msg::new("tools.weapons.check.auraWho", "aura: who is team or enemy.").en(), true));
                        }
                    }
                }
                if key == "on_use" || key == "on_pickup" {
                    if !items {
                        out.push(p(key, Msg::new("tools.weapons.check.itemTrigger", "Only items use this trigger (set Kind to item).").en(), false));
                    }
                }
            }
        }
    }
    out
}

/// The schema the studio and MCP draw their fields from.
pub fn schema() -> Value {
    json!({
        "keys": keys(),
        "fxEvents": FX_EVENTS,
        "fxKinds": FX_KINDS.iter().map(|(k, t)| json!({"kind": k, "title": t})).collect::<Vec<_>>(),
        "fxKeys": FX_KEYS,
        "triggers": TRIGGERS,
        "behaviors": BEHAVIORS.iter().map(|(k, keys)| json!({"behavior": k, "keys": keys})).collect::<Vec<_>>(),
        "caps": {"fxShot": 6, "fxSecond": 60, "fxFrame": 48, "projPlayer": 24, "projServer": 128, "splitChildren": 8, "splitDepth": 3, "edictRoom": 64, "tracesFrame": 192, "creaturesPlayer": 4, "creaturesServer": 16, "perEvent": 4},
    })
}

/// Game files a weapon's layer values name (sprites in effects, item model and sound), for
/// sending, sharing and FastDL.
pub fn files(more: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for (key, v) in more {
        match find(key).map(|k| k.kind) {
            Some(Kind::Effects) => {
                for (_, kv) in entries(v) {
                    for (k2, v2) in kv {
                        if k2 == "sprite" && sprite_ok(&v2) {
                            out.push(v2);
                        }
                    }
                }
            }
            Some(Kind::File { dir, .. }) if !v.trim().is_empty() => out.push(if dir == "sound" { format!("sound/{}", v.trim()) } else { v.trim().to_string() }),
            _ => {}
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The other weapons this one needs (split children, mode switches, spawned projectiles).
pub fn needs(more: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for (key, v) in more {
        match find(key).map(|k| k.kind) {
            Some(Kind::Weapon) if !v.trim().is_empty() => out.push(v.trim().to_ascii_lowercase()),
            Some(Kind::Behaviors) => {
                for (word, kv) in entries(v) {
                    for (k2, v2) in kv {
                        if k2 == "proj" || (k2 == "to" && word == "mode") {
                            out.push(v2.to_ascii_lowercase());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The Creature Studio types a weapon's behaviors spawn (`creature type=<name>`), lower case.
pub fn creature_types(more: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for (key, v) in more {
        if !matches!(find(key).map(|k| k.kind), Some(Kind::Behaviors)) {
            continue;
        }
        for (word, kv) in entries(v) {
            if word == "creature" {
                for (k2, v2) in kv {
                    if k2 == "type" && !v2.trim().is_empty() {
                        out.push(v2.trim().to_ascii_lowercase());
                    }
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The values with the creature types its behaviors spawn renamed (a type packed under the
/// sharer's name); every other value as it was.
pub fn rename_creatures(more: &std::collections::BTreeMap<String, String>, renames: &std::collections::BTreeMap<String, String>) -> std::collections::BTreeMap<String, String> {
    let mut out = more.clone();
    for (key, v) in more {
        if !matches!(find(key).map(|k| k.kind), Some(Kind::Behaviors)) || !v.contains("creature") {
            continue;
        }
        let nv = entries(v)
            .into_iter()
            .map(|(word, kv)| {
                let mut parts = vec![word.clone()];
                for (k2, v2) in kv {
                    let v3 = if word == "creature" && k2 == "type" { renames.get(&v2.trim().to_ascii_lowercase()).cloned().unwrap_or(v2) } else { v2 };
                    parts.push(format!("{k2}={v3}"));
                }
                parts.join(" ")
            })
            .collect::<Vec<_>>()
            .join(" | ");
        out.insert(key.clone(), nv);
    }
    out
}

/// The values with every file passed through `file` (a game path in, the path to write out) and
/// every other weapon's name through `name` (sharing relocates files and renames weapons).
pub fn rewrite(
    more: &std::collections::BTreeMap<String, String>,
    file: &mut dyn FnMut(&str) -> String,
    name: &dyn Fn(&str) -> String,
) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    for (key, v) in more {
        let nv = match find(key).map(|k| k.kind) {
            Some(Kind::Weapon) if !v.trim().is_empty() => name(v.trim()),
            Some(Kind::File { dir, .. }) if !v.trim().is_empty() => {
                if dir == "sound" {
                    file(&format!("sound/{}", v.trim())).trim_start_matches("sound/").to_string()
                } else {
                    file(v.trim())
                }
            }
            Some(Kind::Effects) | Some(Kind::Behaviors) => entries(v)
                .into_iter()
                .map(|(word, kv)| {
                    let mut parts = vec![word.clone()];
                    for (k2, v2) in kv {
                        let v3 = if k2 == "sprite" && sprite_ok(&v2) {
                            file(&v2)
                        } else if k2 == "proj" || (k2 == "to" && word == "mode") {
                            name(&v2)
                        } else {
                            v2
                        };
                        parts.push(format!("{k2}={v3}"));
                    }
                    parts.join(" ")
                })
                .collect::<Vec<_>>()
                .join(" | "),
            _ => v.clone(),
        };
        out.insert(key.clone(), nv);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn m(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn normalizes_like_the_plugin() {
        assert_eq!(normalize("proj_bounces", "3.7"), "3");
        assert_eq!(normalize("proj_bounces", "99"), "20");
        assert_eq!(normalize("proj_elastic", "0.6"), "", "the default isn't written");
        assert_eq!(normalize("proj_sticky", "WORLD"), "world");
        assert_eq!(normalize("proj_sticky", "none"), "");
        assert_eq!(normalize("proj_sticky", "glue"), "");
        assert_eq!(normalize("fx_hit", " sparks   count=2 || light color=1,2,3 "), "sparks count=2 | light color=1,2,3");
        assert_eq!(normalize("nope", "1"), "");
    }

    /// A list survives weapons.ini: written and read back whole (the file takes ; and # as
    /// comments, so entries are split by |).
    #[test]
    fn lists_survive_the_file() {
        let mut w = super::super::weapons::defaults("zoo");
        w.set("on_hit", "knockback force=600 | freeze time=1 | mark time=3 color=255,0,0");
        w.set("fx_hit", "light color=1,2,3 | sparks count=2");
        w.set("proj_bounces", "3");
        let text = super::super::weapons::write("", &[w.clone()]);
        let back = super::super::weapons::parse(&text);
        assert_eq!(back[0].more, w.more, "{text}");
        assert_eq!(entries(&back[0].more["on_hit"]).len(), 3);
        // and edited in place, a key back to its default leaves the file
        let mut w2 = back[0].clone();
        w2.set("proj_bounces", "0");
        w2.set("fx_hit", "");
        let text2 = super::super::weapons::write(&text, &[w2]);
        assert!(!text2.contains("proj_bounces") && !text2.contains("fx_hit") && text2.contains("on_hit"), "{text2}");
    }

    #[test]
    fn every_trigger_and_event_is_a_key() {
        for t in TRIGGERS {
            assert!(is_key(&format!("on_{t}")));
        }
        for e in FX_EVENTS {
            assert!(is_key(&format!("fx_{e}")));
        }
    }

    #[test]
    fn checks_lists_and_references() {
        let names = ["disc", "bomb"];
        let ok = check("disc", &m(&[("fx_hit", "sparks | light color=255,0,0 size=100"), ("on_secondary", "teleport telefrag=1"), ("proj_split", "bomb")]), &names, false);
        assert!(ok.iter().all(|p| !p.error), "{ok:?}");
        let bad = check("disc", &m(&[("fx_hit", "rainbow"), ("on_hit", "explode radius=1 | teleport to=moon"), ("proj_split", "ghost"), ("on_fire", "zoom")]), &names, false);
        assert!(bad.iter().any(|p| p.field == "fx_hit" && p.error));
        assert!(bad.iter().any(|p| p.field == "on_hit" && p.error && p.text.contains("proj, hit or aim")));
        assert!(bad.iter().any(|p| p.field == "proj_split" && p.error));
        assert!(bad.iter().any(|p| p.field == "on_fire" && !p.error), "an unknown key is a note");
        let me = check("disc", &m(&[("proj_split", "disc")]), &names, false);
        assert!(me.iter().any(|p| p.error && p.text.contains("itself")));
        let five = check("disc", &m(&[("fx_fire", "sparks | sparks | sparks | sparks | sparks")]), &names, false);
        assert!(five.iter().any(|p| p.error));
    }

    #[test]
    fn hostile_paths_are_refused() {
        for bad in ["sprites/../../evil.spr", "/etc/x.spr", "sprites\\x.spr", "C:/x.spr", "models/x.spr"] {
            let p = check("w", &m(&[("fx_hit", &format!("sprite sprite={bad}"))]), &["w"], false);
            assert!(p.iter().any(|x| x.error), "{bad}");
        }
        let p = check("w", &m(&[("model_item", "models/../x.mdl")]), &["w"], true);
        assert!(p.iter().any(|x| x.error));
        assert!(files(&m(&[("fx_hit", "sprite sprite=sprites/../x.spr")])).is_empty());
        assert_eq!(files(&m(&[("fx_hit", "sprite sprite=sprites/a/b.spr"), ("snd_use", "items/x.wav")])), vec!["sound/items/x.wav", "sprites/a/b.spr"]);
    }

    #[test]
    fn rewrite_moves_files_and_renames() {
        let more = m(&[("fx_hit", "sprite sprite=sprites/my/a.spr size=3"), ("snd_use", "my/x.wav"), ("proj_split", "bomb"), ("on_secondary", "mode to=alt | heal hps=5"), ("proj_bounces", "2")]);
        let out = rewrite(&more, &mut |f: &str| format!("moved/{f}"), &|n: &str| format!("gb1_{n}"));
        assert_eq!(out["fx_hit"], "sprite sprite=moved/sprites/my/a.spr size=3");
        assert_eq!(out["snd_use"], "moved/sound/my/x.wav".trim_start_matches("sound/"));
        assert_eq!(out["proj_split"], "gb1_bomb");
        assert_eq!(out["on_secondary"], "mode to=gb1_alt | heal hps=5");
        assert_eq!(out["proj_bounces"], "2");
    }

    /// The UI's test fixture (app/ui/tests/weapons-layer.schema.json) is this schema: the studio
    /// is tested against what the app sends. Refresh with UPDATE_UI_FIXTURES=1.
    #[test]
    fn the_ui_fixture_is_the_schema() {
        fn round(v: &Value) -> Value {
            match v {
                Value::Number(n) => json!((n.as_f64().unwrap_or(0.0) * 1000.0).round() / 1000.0),
                Value::Array(a) => Value::Array(a.iter().map(round).collect()),
                Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), round(v))).collect()),
                x => x.clone(),
            }
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/weapons-layer.schema.json");
        let now = round(&schema());
        if std::env::var("UPDATE_UI_FIXTURES").is_ok() {
            std::fs::write(&path, serde_json::to_string(&now).unwrap()).unwrap();
            return;
        }
        let fixture: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(round(&fixture), now, "refresh app/ui/tests/weapons-layer.schema.json with UPDATE_UI_FIXTURES=1");
    }

    /// Class Studio's shared behaviors (docs/CLASSES.md §2) are behaviors for weapons too, with
    /// their keys; an aura is for the team or the enemy.
    #[test]
    fn the_class_behaviors_are_shared() {
        let ok = check("w", &m(&[("on_secondary", "double_jump jumps=2 up=300 time=0 | wall_climb speed=200 time=3"), ("on_hit", "aura hps=-5 radius=200 time=4 who=enemy | scream radius=300 time=2 factor=0")]), &["w"], false);
        assert!(ok.is_empty(), "{ok:?}");
        let bad = check("w", &m(&[("on_hit", "aura who=everyone | scream color=1")]), &["w"], false);
        assert!(bad.iter().any(|p| p.error && p.text.contains("team or enemy")), "{bad:?}");
        assert!(bad.iter().any(|p| !p.error && p.text.contains("scream: color")), "{bad:?}");
        for b in ["double_jump", "wall_climb", "aura", "scream"] {
            assert!(behavior_keys(b).is_some(), "{b}");
        }
        // (the end of the list, as ls_abilities.inc adds them)
        assert_eq!(BEHAVIORS[BEHAVIORS.len() - 4].0, "double_jump");
    }

    #[test]
    fn needs_lists_other_weapons() {
        assert_eq!(needs(&m(&[("proj_split", "bomb"), ("on_secondary", "mode to=alt | spawn proj=bomb count=2")])), vec!["alt", "bomb"]);
    }
}
