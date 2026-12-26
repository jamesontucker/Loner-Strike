//! Creature Studio (Tools > Studios): the brain's creatures.ini (docs/CREATURES.md §2) edited with
//! real controls, the wave mixes a mode can read (waves.ini), the models and sounds a type can
//! use, and "apply live" on the player's own running game (`ls_creature reload` / `spawn`).
//!
//! The file is read the way the fork reads it (`LsLoadTypes` / `LsSetTypeKey` in
//! regamedll/dlls/creature/creature.cpp): built-in types first, then each `[section]` adds a
//! type or overrides one by name, keys in order, `base =` copies a type above, numbers clamped,
//! comments cut at `;`, `#` or `//`. What the form shows is what the game would use.
//!
//! Saving edits the file in place: a changed key keeps its line (and its comment), a new key
//! goes after the section's last key, a new type is a new section with only what differs from
//! its base, and everything else (comments, unknown keys like `mm =`) stays as it was. After
//! writing, the result is read back as the game would and must give exactly the types asked
//! for, or nothing is written.

use crate::i18n::Msg;
use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const TOOL: &str = "Creature Studio";
pub const FILE_REL: &str = "addons/amxmodx/configs/gamemodes/creatures.ini";
pub const WAVES_REL: &str = "addons/amxmodx/configs/gamemodes/waves.ini";
const MAX_FILE: u64 = 1 << 20;
/// LS_CREATURE_MAX_TYPES
pub const MAX_TYPES: usize = 48;
/// the fork reads a line into char[512]
const MAX_LINE: usize = 511;
const NO_GAME: &str = "Set up the game on this computer first.";
/// a worker thread that didn't come back (the panel gets it translated)
fn internal() -> String {
    Msg::new("tools.internalError", "Something went wrong on Loner-Strike's side.").en()
}

pub const CATEGORIES: [&str; 6] = ["infected", "alien", "wildlife", "mechanical", "boss", "special"];
pub const BEHAVIOURS: [&str; 6] = ["idle", "wander", "patrol", "guard", "chase", "flee"];
pub const ATTACKS: [&str; 3] = ["none", "melee", "ranged"];
pub const TARGETS: [&str; 4] = ["nearest", "weakest", "attacker", "random"];
/// (anim_roost: a flier hanging from its ceiling)
pub const ANIMS: [&str; 7] = ["anim_idle", "anim_walk", "anim_run", "anim_attack", "anim_flinch", "anim_die", "anim_roost"];
/// (snd_fly: a flier's wings)
pub const SOUNDS: [&str; 8] = ["snd_idle", "snd_alert", "snd_attack", "snd_hit", "snd_miss", "snd_pain", "snd_die", "snd_fly"];
/// `movement`: walks on the nav mesh, or flies (creature_fly.cpp)
pub const MOVEMENTS: [&str; 2] = ["walk", "fly"];

/// The keys a type is written with, in the order a new section lists them.
pub const KEYS: &[&str] = &[
    "name", "category", "hp", "speed", "walk_speed", "aggression", "detect_radius", "detect_fov", "hearing", "attack", "damage", "attack_range",
    "attack_rate", "attack_delay", "spread", "flee_hp", "behaviour", "radius", "target", "hates", "respawn", "corpse_time", "moves", "frags", "money",
    "model", "skin", "body", "scale", "hull_min", "hull_max", "glow", "fallback_glow", "blood", "anim_idle", "anim_walk", "anim_run", "anim_attack",
    "anim_flinch", "anim_die", "anim_roost", "snd_idle", "snd_alert", "snd_attack", "snd_hit", "snd_miss", "snd_pain", "snd_die", "snd_fly",
    "friendly", "flee_home", "enrage_below", "enrage_speed", "enrage_damage", "enrage_anim", "tier2_skin", "tier2_body", "tier2_hp", "tier3_skin", "tier3_body", "tier3_hp",
    "drops", "resist",
    // fliers and projectiles (ls_creature_ver 5)
    "movement", "cruise_height", "hover_range", "roost", "flock", "projectile", "projectile_speed", "projectile_sprite", "volley", "head_damage",
];

/// The weapon classes a creature can resist (`resist = <class> <times> ...`; gm_customweapons
/// reads them): the stock classes, a custom weapon's own class, and how it hurts.
pub const RESIST_CLASSES: [&str; 11] = ["knife", "pistol", "smg", "shotgun", "rifle", "sniper", "mg", "explosive", "fire", "shock", "cold"];
/// At most this many drops (`drops = <item> <chance> ...`).
pub const MAX_DROPS: usize = 4;

/// `drops` as the plugin reads it: `<item> <percent>` pairs, an item a stock weapon or item name or
/// `lsw:<custom weapon>`, the percent 1-100; anything else left out.
pub fn clean_drops(v: &str) -> String {
    let toks: Vec<String> = v.split_whitespace().map(|t| t.to_ascii_lowercase()).collect();
    let mut out: Vec<String> = Vec::new();
    for pair in toks.chunks(2) {
        let [item, pct] = pair else { break };
        let name = item.strip_prefix("lsw:").unwrap_or(item);
        let ok_item = !name.is_empty() && name.len() <= 24 && name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_');
        let Ok(p) = pct.parse::<u32>() else { continue };
        if ok_item && out.len() < MAX_DROPS * 2 {
            out.push(item.clone());
            out.push(p.clamp(1, 100).to_string());
        }
    }
    out.join(" ")
}

/// `resist` as the plugin reads it: `<class> <times>` pairs (0 immune, 0.5 half, 2 double; at
/// most 4), each class once.
pub fn clean_resist(v: &str) -> String {
    let toks: Vec<String> = v.split_whitespace().map(|t| t.to_ascii_lowercase()).collect();
    let mut out: Vec<(String, f32)> = Vec::new();
    for pair in toks.chunks(2) {
        let [class, x] = pair else { break };
        let Ok(x) = x.parse::<f32>() else { continue };
        if !x.is_finite() || !RESIST_CLASSES.contains(&class.as_str()) || out.iter().any(|(c, _)| c == class) {
            continue;
        }
        out.push((class.clone(), x.clamp(0.0, 4.0)));
    }
    out.iter().map(|(c, x)| format!("{c} {}", fmt_num(*x))).collect::<Vec<_>>().join(" ")
}

/// Numbers and the range the fork keeps them in (LsSetTypeKey).
pub const RANGES: &[(&str, f32, f32)] = &[
    ("hp", 1.0, 100000.0),
    ("speed", 0.0, 2000.0),
    ("walk_speed", 0.0, 2000.0),
    ("aggression", 0.0, 1.0),
    ("detect_radius", 0.0, 8192.0),
    ("detect_fov", 10.0, 360.0),
    ("hearing", 0.0, 10.0),
    ("damage", 0.0, 10000.0),
    ("attack_range", 16.0, 8192.0),
    ("attack_rate", 0.1, 20.0),
    ("attack_delay", 0.0, 3.0),
    ("spread", 0.0, 45.0),
    ("flee_hp", 0.0, 1.0),
    ("radius", 32.0, 8192.0),
    ("respawn", 0.0, 3600.0),
    ("corpse_time", 0.0, 120.0),
    ("frags", -100.0, 100.0),
    ("money", -16000.0, 16000.0),
    ("skin", 0.0, 255.0),
    ("body", 0.0, 255.0),
    ("scale", 0.1, 4.0),
    ("enrage_below", 0.0, 0.95),
    ("enrage_speed", 1.0, 3.0),
    ("enrage_damage", 1.0, 5.0),
    ("enrage_anim", 1.0, 3.0),
    ("tier2_skin", -1.0, 255.0),
    ("tier3_skin", -1.0, 255.0),
    ("tier2_body", -1.0, 255.0),
    ("tier3_body", -1.0, 255.0),
    ("tier2_hp", 0.1, 20.0),
    ("tier3_hp", 0.1, 20.0),
    ("cruise_height", 32.0, 1024.0),
    // (each of the two numbers)
    ("hover_range", 0.0, 4096.0),
    ("flock", 1.0, 8.0),
    ("projectile_speed", 50.0, 3000.0),
    ("volley", 1.0, 8.0),
    ("head_damage", 0.0, 10.0),
];

/// Text sizes in the fork's LsCreatureType (one less than the array: the terminator).
const MAX_NAME: usize = 31;
const MAX_DISPLAY: usize = 47;
const MAX_MODELS: usize = 255;
const MAX_ANIM: usize = 31;
const MAX_SOUND: usize = 159;
/// char projectileSprite[64]: shorter than 64 or it isn't taken
const MAX_SPRITE: usize = 63;

/// One creature type, as the game would use it. Field names are the file's keys.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Creature {
    /// the section name (the type, as commands and plugins name it)
    pub name: String,
    /// `base =`: the type this one starts from ("" = none, or the built-in of the same name)
    pub base: String,
    /// `name =` in the file: what players see
    pub display: String,
    pub category: String,
    pub hp: f32,
    pub speed: f32,
    pub walk_speed: f32,
    pub aggression: f32,
    pub detect_radius: f32,
    pub detect_fov: f32,
    pub hearing: f32,
    pub attack: String,
    pub damage: f32,
    pub attack_range: f32,
    pub attack_rate: f32,
    pub attack_delay: f32,
    pub spread: f32,
    pub flee_hp: f32,
    pub behaviour: String,
    pub radius: f32,
    pub target: String,
    pub hates: String,
    pub respawn: f32,
    pub corpse_time: f32,
    pub moves: bool,
    /// on the players' side (a bought turret): attacks creatures only; creatures attack it,
    /// players and bots don't
    pub friendly: bool,
    /// a flee heads back toward where it spawned (and it comes back from there), not just away
    pub flee_home: bool,
    pub frags: i32,
    pub money: i32,
    /// candidates, space separated: the first file that exists wins
    pub model: String,
    pub skin: i32,
    pub body: i32,
    pub scale: f32,
    pub hull_min: [f32; 3],
    pub hull_max: [f32; 3],
    /// 0 0 0 = none
    pub glow: [f32; 3],
    pub fallback_glow: [f32; 3],
    pub blood: String,
    /// idle, walk, run, attack, flinch, die, roost (ANIMS; a shorter list leaves the rest "")
    #[serde(deserialize_with = "padded")]
    pub anim: [String; 7],
    /// idle, alert, attack, hit, miss, pain, die, fly (SOUNDS)
    #[serde(deserialize_with = "padded")]
    pub snd: [String; 8],
    /// enraged below this part of its health (0 = never): faster, harder, quicker swings, a roar
    /// and a pulsing red shell
    pub enrage_below: f32,
    pub enrage_speed: f32,
    pub enrage_damage: f32,
    pub enrage_anim: f32,
    /// tiers 2 and 3 (a mode spawns `tier=2|3`): the same shell on every type; a skin / body
    /// where the model has one (-1 = its own) and health times (1 = the mode decides)
    pub tier2_skin: i32,
    pub tier2_body: i32,
    pub tier2_hp: f32,
    pub tier3_skin: i32,
    pub tier3_body: i32,
    pub tier3_hp: f32,
    /// what it leaves when killed: `<item> <percent>` pairs (clean_drops; gm_customweapons drops
    /// each as a pickup)
    pub drops: String,
    /// damage taken by weapon class: `<class> <times>` pairs (clean_resist; 1 = normal)
    pub resist: String,
    /// `movement`: "walk" or "fly" (a flier has its own mover: creature_fly.cpp)
    pub movement: String,
    /// a flier: how high over the floor it flies (capped by the ceiling)
    pub cruise_height: f32,
    /// a flier that isn't a biter: [min, max] it keeps from its target ([0, 0] = from its
    /// attack_range). Also read from "300 700" or one number (N: 0.8 N to 1.2 N), as the file has it.
    #[serde(deserialize_with = "pair_f32")]
    pub hover_range: [f32; 2],
    /// a flier: hangs from a ceiling until it notices someone
    pub roost: bool,
    /// a flier: [min, max] a wave brings together. Also read from "3 5" or "3".
    #[serde(deserialize_with = "pair_i32")]
    pub flock: [i32; 2],
    /// a ranged attack fires a visible, slow ball (ls_creature_ball) instead of hitting at once
    pub projectile: bool,
    pub projectile_speed: f32,
    /// `sprites/<name>.spr` ("" = sprites/xspark4.spr)
    pub projectile_sprite: String,
    /// shots per ranged attack, 0.2 s apart
    pub volley: i32,
    /// times damage to the head (0 = the model's own hitgroups: head x3)
    pub head_damage: f32,
}

/// `anim` / `snd` from JSON: up to N strings (an older list of 6 or 7 leaves the new ones "").
fn padded<'de, D: serde::Deserializer<'de>, const N: usize>(d: D) -> Result<[String; N], D::Error> {
    let v: Vec<Option<String>> = Vec::deserialize(d)?;
    if v.len() > N {
        return Err(serde::de::Error::custom(format!("at most {N} values")));
    }
    let mut out: [String; N] = std::array::from_fn(|_| String::new());
    for (i, x) in v.into_iter().enumerate() {
        out[i] = x.unwrap_or_default();
    }
    Ok(out)
}

/// Two numbers from JSON: [a, b], a number, or text the way the file has it ("300 700").
fn pair_value(v: &Value) -> Option<Vec<f64>> {
    match v {
        Value::Array(a) => a.iter().map(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.trim().parse().ok()))).collect(),
        Value::Number(n) => n.as_f64().map(|x| vec![x]),
        _ => None,
    }
}

fn pair_f32<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[f32; 2], D::Error> {
    let v = Value::deserialize(d)?;
    if let Some(s) = v.as_str() {
        let mut t = defaults("");
        set_key(&mut t, "hover_range", s);
        return Ok(t.hover_range);
    }
    match pair_value(&v).as_deref() {
        Some([a]) => Ok([*a as f32 * 0.8, *a as f32 * 1.2]),
        Some([a, b]) => Ok([*a as f32, *b as f32]),
        _ => Err(serde::de::Error::custom("hover_range is [min, max]")),
    }
}

fn pair_i32<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[i32; 2], D::Error> {
    let v = Value::deserialize(d)?;
    if let Some(s) = v.as_str() {
        let mut t = defaults("");
        set_key(&mut t, "flock", s);
        return Ok(t.flock);
    }
    let whole = |x: f64| if x.is_finite() { x.clamp(i32::MIN as f64, i32::MAX as f64) as i32 } else { 0 };
    match pair_value(&v).as_deref() {
        Some([a]) => Ok([whole(*a); 2]),
        Some([a, b]) => Ok([whole(*a), whole(*b)]),
        _ => Err(serde::de::Error::custom("flock is [min, max]")),
    }
}

impl Default for Creature {
    fn default() -> Self {
        defaults("")
    }
}

/// LsTypeDefaults: a type the file names without a base.
pub fn defaults(name: &str) -> Creature {
    Creature {
        name: name.into(),
        base: String::new(),
        display: name.into(),
        category: "infected".into(),
        hp: 100.0,
        speed: 230.0,
        walk_speed: 80.0,
        aggression: 1.0,
        detect_radius: 1200.0,
        detect_fov: 160.0,
        hearing: 1.0,
        attack: "melee".into(),
        damage: 20.0,
        attack_range: 64.0,
        attack_rate: 1.0,
        attack_delay: 0.4,
        spread: 3.0,
        flee_hp: 0.0,
        behaviour: "wander".into(),
        radius: 400.0,
        target: "nearest".into(),
        hates: "all".into(),
        respawn: 0.0,
        corpse_time: 8.0,
        moves: true,
        friendly: false,
        flee_home: true,
        frags: 1,
        money: 0,
        model: "models/zombie.mdl models/hostage.mdl".into(),
        skin: 0,
        body: 0,
        scale: 1.0,
        hull_min: [-16.0, -16.0, 0.0],
        hull_max: [16.0, 16.0, 72.0],
        glow: [0.0; 3],
        fallback_glow: [40.0, 140.0, 20.0],
        blood: "red".into(),
        anim: Default::default(),
        snd: [
            "zombie/zo_idle1.wav zombie/zo_idle2.wav zombie/zo_idle3.wav zombie/zo_idle4.wav".into(),
            "zombie/zo_alert10.wav zombie/zo_alert20.wav zombie/zo_alert30.wav".into(),
            "zombie/zo_attack1.wav zombie/zo_attack2.wav".into(),
            "zombie/claw_strike1.wav zombie/claw_strike2.wav zombie/claw_strike3.wav | weapons/knife_hit1.wav weapons/knife_hit2.wav".into(),
            "zombie/claw_miss1.wav zombie/claw_miss2.wav | weapons/knife_slash1.wav weapons/knife_slash2.wav".into(),
            "zombie/zo_pain1.wav zombie/zo_pain2.wav | player/pl_pain2.wav player/pl_pain4.wav".into(),
            "zombie/zo_pain2.wav | player/die1.wav player/die3.wav".into(),
            String::new(),
        ],
        enrage_below: 0.0,
        enrage_speed: 1.35,
        enrage_damage: 1.3,
        enrage_anim: 1.25,
        tier2_skin: -1,
        tier2_body: -1,
        tier2_hp: 1.0,
        tier3_skin: -1,
        tier3_body: -1,
        tier3_hp: 1.0,
        drops: String::new(),
        resist: String::new(),
        movement: "walk".into(),
        cruise_height: 128.0,
        hover_range: [0.0, 0.0],
        roost: false,
        flock: [1, 1],
        projectile: false,
        projectile_speed: 600.0,
        projectile_sprite: String::new(),
        volley: 1,
        head_damage: 0.0,
    }
}

/// LsBuiltinTypes: the types the fork always has (the templates).
pub fn builtins() -> Vec<Creature> {
    let mut out = Vec::new();
    let mut t = defaults("zombie");
    t.display = "Zombie".into();
    out.push(t);

    let mut t = defaults("runner");
    t.display = "Runner".into();
    (t.hp, t.speed, t.walk_speed, t.damage, t.attack_rate, t.attack_delay) = (60.0, 300.0, 110.0, 10.0, 1.6, 0.25);
    t.behaviour = "chase".into();
    t.blood = "yellow".into();
    t.model = "models/houndeye.mdl models/hostage.mdl".into();
    (t.hull_min, t.hull_max) = ([-16.0, -16.0, 0.0], [16.0, 16.0, 36.0]);
    t.fallback_glow = [160.0, 160.0, 20.0];
    t.snd[0] = "houndeye/he_idle1.wav houndeye/he_idle2.wav houndeye/he_idle3.wav".into();
    t.snd[1] = "houndeye/he_alert1.wav houndeye/he_alert2.wav houndeye/he_alert3.wav".into();
    t.snd[2] = "houndeye/he_attack1.wav houndeye/he_attack3.wav".into();
    t.snd[5] = "houndeye/he_pain1.wav houndeye/he_pain3.wav | player/pl_pain2.wav".into();
    t.snd[6] = "houndeye/he_die1.wav houndeye/he_die2.wav | player/die1.wav".into();
    out.push(t);

    let mut t = defaults("brute");
    t.enrage_below = 0.4; // a heavy: enraged below 40%
    t.display = "Brute".into();
    (t.hp, t.speed, t.walk_speed, t.damage, t.attack_range, t.attack_rate, t.attack_delay) = (450.0, 170.0, 70.0, 40.0, 72.0, 0.7, 0.6);
    t.category = "alien".into();
    t.frags = 3;
    t.blood = "yellow".into();
    t.model = "models/agrunt.mdl models/hostage.mdl".into();
    t.fallback_glow = [120.0, 20.0, 20.0];
    t.snd[0] = "agrunt/ag_idle1.wav agrunt/ag_idle2.wav agrunt/ag_idle3.wav agrunt/ag_idle4.wav".into();
    t.snd[1] = "agrunt/ag_alert1.wav agrunt/ag_alert3.wav agrunt/ag_alert4.wav".into();
    t.snd[2] = "agrunt/ag_attack1.wav agrunt/ag_attack2.wav agrunt/ag_attack3.wav".into();
    t.snd[5] = "agrunt/ag_pain1.wav agrunt/ag_pain2.wav agrunt/ag_pain3.wav | player/pl_pain2.wav".into();
    t.snd[6] = "agrunt/ag_die1.wav agrunt/ag_die4.wav | player/die1.wav".into();
    out.push(t);

    let mut t = defaults("spitter");
    t.display = "Spitter".into();
    t.category = "alien".into();
    (t.hp, t.speed) = (80.0, 220.0);
    t.attack = "ranged".into();
    (t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.spread, t.flee_hp) = (8.0, 900.0, 0.8, 0.5, 4.0, 0.3);
    t.blood = "yellow".into();
    t.model = "models/bullsquid.mdl models/hostage.mdl".into();
    (t.hull_min, t.hull_max) = ([-16.0, -16.0, 0.0], [16.0, 16.0, 36.0]);
    t.fallback_glow = [120.0, 200.0, 40.0];
    t.snd = [
        "bullchicken/bc_idle1.wav bullchicken/bc_idle2.wav bullchicken/bc_idle3.wav".into(),
        "bullchicken/bc_idle4.wav bullchicken/bc_idle5.wav".into(),
        "bullchicken/bc_attack2.wav bullchicken/bc_attack3.wav | weapons/sg550-1.wav".into(),
        "bullchicken/bc_spithit1.wav bullchicken/bc_spithit2.wav".into(),
        String::new(),
        "bullchicken/bc_pain1.wav bullchicken/bc_pain2.wav | player/pl_pain2.wav".into(),
        "bullchicken/bc_die1.wav bullchicken/bc_die2.wav | player/die1.wav".into(),
        String::new(),
    ];
    // (projectile = 1: a glob you can see coming; off as built)
    t.projectile_sprite = "sprites/bigspit.spr".into();
    t.projectile_speed = 700.0;
    out.push(t);

    let mut t = defaults("hound");
    t.display = "Hound".into();
    t.category = "wildlife".into();
    (t.hp, t.speed, t.walk_speed, t.aggression) = (70.0, 280.0, 90.0, 0.35);
    t.behaviour = "guard".into();
    (t.radius, t.damage, t.flee_hp) = (350.0, 12.0, 0.35);
    t.blood = "yellow".into();
    t.model = "models/houndeye.mdl models/hostage.mdl".into();
    (t.hull_min, t.hull_max) = ([-16.0, -16.0, 0.0], [16.0, 16.0, 36.0]);
    t.fallback_glow = [200.0, 120.0, 20.0];
    t.snd[0] = "houndeye/he_idle1.wav houndeye/he_idle2.wav houndeye/he_idle3.wav".into();
    t.snd[1] = "houndeye/he_alert1.wav houndeye/he_alert2.wav houndeye/he_alert3.wav".into();
    t.snd[2] = "houndeye/he_attack1.wav houndeye/he_attack3.wav".into();
    t.snd[5] = "houndeye/he_pain1.wav houndeye/he_pain3.wav | player/pl_pain2.wav".into();
    t.snd[6] = "houndeye/he_die1.wav houndeye/he_die2.wav | player/die1.wav".into();
    out.push(t);

    let mut t = defaults("turret");
    t.display = "Sentry".into();
    t.category = "mechanical".into();
    t.hp = 150.0;
    t.moves = false;
    (t.speed, t.walk_speed) = (0.0, 0.0);
    t.attack = "ranged".into();
    (t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.spread, t.detect_fov, t.hearing) = (6.0, 1200.0, 4.0, 0.05, 3.0, 360.0, 0.0);
    t.behaviour = "guard".into();
    t.blood = "none".into();
    t.corpse_time = 15.0;
    t.model = "models/sentry.mdl models/hostage.mdl".into();
    // (sentry.mdl has no activities: its sequences by name)
    (t.anim[0], t.anim[3], t.anim[5]) = ("spin".into(), "fire".into(), "die".into());
    (t.hull_min, t.hull_max) = ([-16.0, -16.0, 0.0], [16.0, 16.0, 48.0]);
    t.fallback_glow = [40.0, 80.0, 200.0];
    t.snd = Default::default();
    t.snd[1] = "turret/tu_deploy.wav | weapons/zoom.wav".into();
    t.snd[2] = "turret/tu_fire1.wav | weapons/m249-1.wav".into();
    t.snd[6] = "turret/tu_die.wav turret/tu_die2.wav | weapons/debris1.wav".into();
    out.push(t);

    let mut t = defaults("boss");
    t.enrage_below = 0.4; // a heavy: enraged below 40%
    t.display = "Abomination".into();
    t.category = "boss".into();
    (t.hp, t.speed, t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.detect_radius) = (3000.0, 200.0, 60.0, 80.0, 0.6, 0.7, 2000.0);
    t.behaviour = "chase".into();
    (t.scale, t.frags) = (0.7, 10);
    t.blood = "yellow".into();
    t.model = "models/garg.mdl models/hostage.mdl".into();
    t.fallback_glow = [160.0, 0.0, 160.0];
    t.snd[0] = "garg/gar_idle1.wav garg/gar_idle2.wav garg/gar_idle3.wav garg/gar_breathe1.wav".into();
    t.snd[1] = "garg/gar_alert1.wav garg/gar_alert2.wav garg/gar_alert3.wav".into();
    t.snd[2] = "garg/gar_attack1.wav garg/gar_attack2.wav garg/gar_attack3.wav".into();
    t.snd[3] = "garg/gar_stomp1.wav | weapons/knife_hit1.wav".into();
    t.snd[5] = "garg/gar_pain1.wav garg/gar_pain2.wav garg/gar_pain3.wav | player/pl_pain2.wav".into();
    t.snd[6] = "garg/gar_die1.wav garg/gar_die2.wav | player/die1.wav".into();
    out.push(t);

    let mut t = defaults("headcrab");
    t.display = "Headcrab".into();
    (t.hp, t.speed, t.walk_speed, t.damage, t.attack_range, t.attack_delay, t.detect_radius) = (25.0, 200.0, 60.0, 8.0, 72.0, 0.3, 800.0);
    t.blood = "yellow".into();
    t.model = "models/headcrab.mdl models/hostage.mdl".into();
    t.anim[3] = "jump".into(); // (its leap is a range attack in the model; MELEE_ATTACK2 is a looping turn)
    (t.hull_min, t.hull_max) = ([-16.0, -16.0, 0.0], [16.0, 16.0, 36.0]);
    t.fallback_glow = [200.0, 200.0, 120.0];
    t.snd[0] = "headcrab/hc_idle1.wav headcrab/hc_idle2.wav headcrab/hc_idle3.wav headcrab/hc_idle4.wav headcrab/hc_idle5.wav".into();
    t.snd[1] = "headcrab/hc_alert1.wav headcrab/hc_alert2.wav".into();
    t.snd[2] = "headcrab/hc_attack1.wav headcrab/hc_attack2.wav headcrab/hc_attack3.wav".into();
    t.snd[3] = "headcrab/hc_headbite.wav | weapons/knife_hit1.wav".into();
    t.snd[4] = String::new();
    t.snd[5] = "headcrab/hc_pain1.wav headcrab/hc_pain2.wav headcrab/hc_pain3.wav | player/pl_pain2.wav".into();
    t.snd[6] = "headcrab/hc_die1.wav headcrab/hc_die2.wav | player/die1.wav".into();
    out.push(t);

    // Half-Life's other monsters (valve/models, shared depot 1: CS-only and CZ-only installs have them).
    // shot_fx / hops / flank (the vortigaunt's zap, the assassin's hops, flanking) aren't form fields yet.
    let mut t = defaults("vortigaunt");
    t.display = "Vortigaunt".into();
    t.category = "alien".into();
    (t.hp, t.speed, t.walk_speed) = (70.0, 190.0, 60.0);
    t.attack = "ranged".into();
    (t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.spread) = (12.0, 750.0, 0.6, 0.8, 2.0);
    t.blood = "yellow".into();
    t.model = "models/islave.mdl models/hostage.mdl".into();
    t.fallback_glow = [60.0, 200.0, 60.0];
    t.snd = [
        "aslave/slv_word1.wav aslave/slv_word2.wav aslave/slv_word3.wav aslave/slv_word4.wav".into(),
        "aslave/slv_alert1.wav aslave/slv_alert3.wav aslave/slv_alert4.wav".into(),
        "weapons/electro4.wav weapons/electro5.wav weapons/electro6.wav".into(),
        String::new(),
        String::new(),
        "aslave/slv_pain1.wav aslave/slv_pain2.wav | player/pl_pain2.wav".into(),
        "aslave/slv_die1.wav aslave/slv_die2.wav | player/die1.wav".into(),
        String::new(),
    ];
    out.push(t);

    let mut t = defaults("babygarg");
    t.enrage_below = 0.4; // a heavy: enraged below 40%
    t.display = "Baby gargantua".into();
    t.category = "boss".into();
    (t.hp, t.speed, t.walk_speed, t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.detect_radius) = (900.0, 210.0, 80.0, 35.0, 72.0, 0.8, 0.5, 1600.0);
    t.behaviour = "chase".into();
    (t.scale, t.frags) = (0.45, 5);
    t.blood = "yellow".into();
    t.model = "models/babygarg.mdl models/garg.mdl models/hostage.mdl".into();
    t.fallback_glow = [160.0, 0.0, 160.0];
    t.snd[0] = "garg/gar_idle1.wav garg/gar_idle2.wav garg/gar_breathe1.wav".into();
    t.snd[1] = "garg/gar_alert1.wav garg/gar_alert2.wav".into();
    t.snd[2] = "garg/gar_attack1.wav garg/gar_attack2.wav".into();
    t.snd[3] = "garg/gar_stomp1.wav | weapons/knife_hit1.wav".into();
    t.snd[5] = "garg/gar_pain1.wav garg/gar_pain2.wav | player/pl_pain2.wav".into();
    t.snd[6] = "garg/gar_die1.wav | player/die1.wav".into();
    out.push(t);

    let mut t = defaults("snark");
    t.display = "Snark".into();
    (t.hp, t.speed, t.walk_speed, t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.detect_radius, t.detect_fov) =
        (6.0, 320.0, 160.0, 4.0, 48.0, 2.5, 0.1, 1000.0, 360.0);
    t.behaviour = "chase".into();
    (t.corpse_time, t.frags) = (0.5, 0);
    t.blood = "yellow".into();
    t.model = "models/w_squeak.mdl models/headcrab.mdl".into();
    (t.anim[0], t.anim[1], t.anim[2], t.anim[3]) = ("idle".into(), "run".into(), "run".into(), "jump".into());
    (t.hull_min, t.hull_max) = ([-8.0, -8.0, 0.0], [8.0, 8.0, 30.0]);
    t.fallback_glow = [200.0, 60.0, 60.0];
    t.snd = Default::default();
    t.snd[0] = "squeek/sqk_hunt1.wav squeek/sqk_hunt2.wav squeek/sqk_hunt3.wav".into();
    t.snd[1] = "squeek/sqk_deploy1.wav".into();
    t.snd[2] = "squeek/sqk_hunt2.wav".into();
    t.snd[6] = "squeek/sqk_blast1.wav squeek/sqk_die1.wav".into();
    out.push(t);

    let mut t = defaults("babycrab");
    t.display = "Baby headcrab".into();
    (t.hp, t.speed, t.walk_speed, t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.detect_radius) = (8.0, 230.0, 80.0, 3.0, 56.0, 2.0, 0.2, 900.0);
    t.behaviour = "chase".into();
    (t.corpse_time, t.frags) = (1.5, 0);
    t.blood = "yellow".into();
    t.model = "models/baby_headcrab.mdl models/headcrab.mdl".into();
    (t.hull_min, t.hull_max) = ([-8.0, -8.0, 0.0], [8.0, 8.0, 30.0]);
    t.fallback_glow = [200.0, 200.0, 120.0];
    t.snd = Default::default();
    t.snd[2] = "headcrab/hc_attack1.wav headcrab/hc_attack2.wav".into();
    t.snd[3] = "headcrab/hc_headbite.wav".into();
    t.snd[6] = "headcrab/hc_die1.wav headcrab/hc_die2.wav".into();
    out.push(t);

    let mut t = defaults("miniturret");
    t.display = "Mini turret".into();
    t.category = "mechanical".into();
    t.hp = 80.0;
    t.moves = false;
    (t.speed, t.walk_speed) = (0.0, 0.0);
    t.attack = "ranged".into();
    (t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.spread, t.detect_fov, t.hearing) = (4.0, 900.0, 6.0, 0.05, 4.0, 360.0, 0.0);
    t.behaviour = "guard".into();
    t.blood = "none".into();
    t.corpse_time = 15.0;
    t.model = "models/miniturret.mdl models/sentry.mdl".into();
    (t.anim[0], t.anim[3], t.anim[5]) = ("spin".into(), "fire".into(), "die".into());
    (t.hull_min, t.hull_max) = ([-16.0, -16.0, 0.0], [16.0, 16.0, 32.0]);
    t.snd = Default::default();
    t.snd[1] = "turret/tu_alert.wav turret/tu_spinup.wav".into();
    t.snd[2] = "turret/tu_fire1.wav".into();
    t.snd[6] = "turret/tu_die.wav turret/tu_die2.wav turret/tu_die3.wav".into();
    out.push(t);

    let mut t = defaults("assassin");
    t.display = "Assassin".into();
    t.category = "special".into();
    (t.hp, t.speed, t.walk_speed) = (60.0, 320.0, 90.0);
    t.attack = "ranged".into();
    (t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.spread, t.flee_hp, t.detect_fov) = (8.0, 650.0, 2.0, 0.15, 4.0, 0.3, 200.0);
    t.model = "models/hassassin.mdl models/hostage.mdl".into();
    t.fallback_glow = [20.0, 20.0, 20.0];
    t.snd = Default::default();
    t.snd[2] = "weapons/pl_gun1.wav weapons/pl_gun2.wav | weapons/usp1.wav".into();
    t.snd[5] = "player/pl_pain2.wav player/pl_pain4.wav".into();
    t.snd[6] = "player/die1.wav player/die3.wav".into();
    out.push(t);

    let mut t = defaults("soldier");
    t.display = "Soldier".into();
    t.category = "special".into();
    (t.hp, t.speed, t.walk_speed) = (110.0, 250.0, 70.0);
    t.attack = "ranged".into();
    (t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.spread, t.flee_hp) = (6.0, 1200.0, 4.0, 0.1, 5.0, 0.25);
    t.model = "models/hgrunt.mdl models/player/gign/gign.mdl".into();
    t.anim[3] = "standing_mp5".into();
    t.fallback_glow = [0.0; 3];
    t.snd = Default::default();
    t.snd[0] = "hgrunt/gr_idle1.wav hgrunt/gr_idle2.wav hgrunt/gr_idle3.wav".into();
    t.snd[1] = "hgrunt/gr_alert1.wav".into();
    t.snd[2] = "hgrunt/gr_mgun1.wav hgrunt/gr_mgun2.wav hgrunt/gr_mgun3.wav | weapons/mp5-1.wav".into();
    t.snd[5] = "hgrunt/gr_pain1.wav hgrunt/gr_pain2.wav hgrunt/gr_pain3.wav | player/pl_pain2.wav".into();
    t.snd[6] = "hgrunt/gr_die1.wav hgrunt/gr_die2.wav hgrunt/gr_die3.wav | player/die1.wav".into();
    out.push(t);

    let mut t = defaults("gonarch");
    t.enrage_below = 0.4; // a heavy: enraged below 40%
    t.display = "Gonarch".into();
    t.category = "boss".into();
    (t.hp, t.speed, t.walk_speed, t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.detect_radius) = (3500.0, 190.0, 90.0, 50.0, 96.0, 0.7, 0.6, 2000.0);
    t.behaviour = "chase".into();
    (t.scale, t.frags) = (0.55, 10);
    t.blood = "yellow".into();
    t.model = "models/big_mom.mdl models/hostage.mdl".into();
    t.fallback_glow = [200.0, 160.0, 40.0];
    t.snd = Default::default();
    t.snd[0] = "gonarch/gon_sack1.wav gonarch/gon_sack2.wav gonarch/gon_sack3.wav".into();
    t.snd[1] = "gonarch/gon_alert1.wav gonarch/gon_alert2.wav gonarch/gon_alert3.wav".into();
    t.snd[2] = "gonarch/gon_attack1.wav gonarch/gon_attack2.wav gonarch/gon_attack3.wav".into();
    t.snd[3] = "gonarch/gon_step1.wav | weapons/knife_hit1.wav".into();
    t.snd[5] = "gonarch/gon_pain2.wav gonarch/gon_pain4.wav gonarch/gon_pain5.wav | player/pl_pain2.wav".into();
    t.snd[6] = "gonarch/gon_die1.wav | player/die1.wav".into();
    out.push(t);

    // fliers (creature_fly.cpp). Half-Life's own models only: with no model the type isn't loaded
    // and a wave's stand-in (a spitter, a runner) comes instead
    let mut t = defaults("controller");
    t.display = "Controller".into();
    t.category = "alien".into();
    (t.hp, t.speed, t.walk_speed, t.detect_radius, t.detect_fov) = (140.0, 260.0, 140.0, 1600.0, 240.0);
    t.attack = "ranged".into(); // three slow energy balls a volley, dodgeable
    (t.damage, t.attack_range, t.attack_rate, t.attack_delay, t.spread) = (12.0, 1100.0, 0.45, 0.7, 2.0);
    t.volley = 3;
    t.projectile = true;
    t.projectile_speed = 520.0;
    t.projectile_sprite = "sprites/xspark4.spr".into();
    t.movement = "fly".into();
    t.cruise_height = 192.0;
    t.hover_range = [300.0, 700.0];
    t.head_damage = 2.0; // (its hitboxes have no groups: a hit by the head bone)
    t.behaviour = "chase".into();
    t.frags = 2;
    t.blood = "yellow".into();
    t.model = "models/controller.mdl".into();
    (t.anim[0], t.anim[1], t.anim[2], t.anim[3], t.anim[5]) = ("float".into(), "forward".into(), "forward".into(), "attack1".into(), "die1".into());
    (t.hull_min, t.hull_max) = ([-16.0, -16.0, -8.0], [16.0, 16.0, 64.0]);
    t.fallback_glow = [0.0; 3];
    t.snd = Default::default();
    t.snd[0] = "controller/con_idle1.wav controller/con_idle2.wav controller/con_idle3.wav controller/con_idle4.wav controller/con_idle5.wav".into();
    t.snd[1] = "controller/con_alert1.wav controller/con_alert2.wav controller/con_alert3.wav".into();
    t.snd[2] = "controller/con_attack1.wav controller/con_attack2.wav controller/con_attack3.wav".into();
    t.snd[3] = "weapons/electro4.wav weapons/electro5.wav".into();
    t.snd[5] = "controller/con_pain1.wav controller/con_pain2.wav controller/con_pain3.wav | player/pl_pain2.wav".into();
    t.snd[6] = "controller/con_die1.wav controller/con_die2.wav | player/die1.wav".into();
    out.push(t);

    // (Half-Life shipped the model but cut the monster: it hangs from a ceiling - Land_ceiling,
    // then the IDLE fidgets - and flies Flying_cycler, Hover, Attack_claw, Death_fall_simple; no
    // sounds of its own, so a bird's and a bite)
    let mut t = defaults("stukabat");
    t.display = "Stukabat".into();
    t.category = "alien".into();
    (t.hp, t.speed, t.walk_speed, t.detect_radius, t.detect_fov, t.hearing) = (40.0, 420.0, 220.0, 1400.0, 300.0, 1.5);
    t.attack = "melee".into(); // a swoop and a bite on the way through
    (t.damage, t.attack_range, t.attack_rate, t.attack_delay) = (10.0, 64.0, 1.1, 0.2);
    t.movement = "fly".into();
    t.cruise_height = 128.0;
    t.roost = true;
    t.flock = [3, 5];
    t.behaviour = "chase".into();
    t.corpse_time = 5.0;
    t.blood = "yellow".into();
    t.model = "models/stukabat.mdl".into();
    (t.anim[0], t.anim[1], t.anim[2], t.anim[3], t.anim[5]) = ("Hover".into(), "Flying_cycler".into(), "Flying_cycler".into(), "Attack_claw".into(), "Death_fall_simple".into());
    (t.hull_min, t.hull_max) = ([-16.0, -16.0, -4.0], [16.0, 16.0, 32.0]);
    t.fallback_glow = [0.0; 3];
    t.snd = Default::default();
    t.snd[0] = "boid/boid_idle1.wav boid/boid_idle2.wav boid/boid_idle3.wav".into();
    t.snd[1] = "boid/boid_alert1.wav boid/boid_alert2.wav".into();
    t.snd[2] = "headcrab/hc_attack1.wav headcrab/hc_attack2.wav".into();
    t.snd[3] = "bullchicken/bc_bite2.wav bullchicken/bc_bite3.wav | weapons/knife_hit1.wav".into();
    t.snd[4] = "weapons/cbar_miss1.wav | weapons/knife_slash1.wav".into();
    t.snd[5] = "headcrab/hc_pain1.wav headcrab/hc_pain2.wav | player/pl_pain2.wav".into();
    t.snd[6] = "headcrab/hc_die1.wav headcrab/hc_die2.wav | player/die1.wav".into();
    t.snd[7] = "weapons/cbar_miss1.wav | weapons/knife_slash1.wav".into();
    out.push(t);
    out
}

pub fn builtin(name: &str) -> Option<Creature> {
    builtins().into_iter().find(|t| t.name.eq_ignore_ascii_case(name))
}

// ---- reading values the way the fork does ---------------------------------------------------

/// atof: the longest number at the start ("12abc" = 12, "abc" = 0).
fn atof(s: &str) -> f32 {
    let s = s.trim_start();
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let mut digits = false;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        digits = true;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            digits = true;
        }
    }
    if digits && i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            i = j;
        }
    }
    if !digits {
        return 0.0;
    }
    s[..i].parse::<f64>().map(|v| v as f32).unwrap_or(0.0)
}

/// strtof at the start of `s` (after white space): the number (inf / nan too) and the rest, or
/// None when there's no number.
fn c_float(s: &str) -> Option<(f32, &str)> {
    let s = s.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
    let b = s.as_bytes();
    let mut i = 0;
    let neg = !b.is_empty() && b[0] == b'-';
    if !b.is_empty() && (b[0] == b'+' || b[0] == b'-') {
        i = 1;
    }
    let low = s[i..].to_ascii_lowercase();
    for (word, v) in [("infinity", f32::INFINITY), ("inf", f32::INFINITY), ("nan", f32::NAN)] {
        if low.starts_with(word) {
            return Some((if neg { -v } else { v }, &s[i + word.len()..]));
        }
    }
    let mut digits = false;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        digits = true;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            digits = true;
        }
    }
    if !digits {
        return None;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            i = j;
        }
    }
    let v = s[..i].parse::<f64>().map(|v| v as f32).unwrap_or(0.0);
    Some((v, &s[i..]))
}

/// sscanf(value, "%f %f"): how many it read, and the two (0.0 for one not read).
fn scan_floats(value: &str) -> (usize, f32, f32) {
    let Some((a, rest)) = c_float(value) else { return (0, 0.0, 0.0) };
    match c_float(rest) {
        Some((b, _)) => (2, a, b),
        None => (1, a, 0.0),
    }
}

/// strtol-like %d at the start of `s` (after white space).
fn c_int(s: &str) -> Option<(i32, &str)> {
    let s = s.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
    let b = s.as_bytes();
    let mut i = usize::from(!b.is_empty() && (b[0] == b'+' || b[0] == b'-'));
    let start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == start {
        return None;
    }
    let v = s[..i].parse::<i64>().unwrap_or(if b[0] == b'-' { i64::MIN } else { i64::MAX });
    Some((v.clamp(i32::MIN as i64, i32::MAX as i64) as i32, &s[i..]))
}

/// sscanf(value, "%d %d") or, with `dash`, "%d-%d": how many it read and the two (`keep`'s for
/// one not read).
fn scan_ints(value: &str, dash: bool, keep: [i32; 2]) -> (usize, i32, i32) {
    let Some((a, rest)) = c_int(value) else { return (0, keep[0], keep[1]) };
    let rest = if dash {
        match rest.strip_prefix('-') {
            Some(r) => r,
            None => return (1, a, keep[1]),
        }
    } else {
        rest
    };
    match c_int(rest) {
        Some((b, _)) => (2, a, b),
        None => (1, a, keep[1]),
    }
}

fn atoi(s: &str) -> i32 {
    let v = atof(s.split(['.', 'e', 'E']).next().unwrap_or(""));
    v.clamp(i32::MIN as f32, i32::MAX as f32) as i32
}

fn finite(v: f32) -> bool {
    v.is_finite() && v.abs() < 1e30
}

/// LsNum: not finite keeps the old value, the rest clamped.
fn num(value: &str, lo: f32, hi: f32, keep: f32) -> f32 {
    let v = atof(value);
    if !finite(v) {
        return keep;
    }
    v.clamp(lo, hi)
}

fn range(key: &str) -> (f32, f32) {
    RANGES.iter().find(|r| r.0 == key).map(|r| (r.1, r.2)).unwrap_or((f32::MIN, f32::MAX))
}

/// LsNameIndex: a name from the list (any case), or its number, else keep.
fn name_index(value: &str, names: &[&str], keep: &str) -> String {
    if let Some(n) = names.iter().find(|n| n.eq_ignore_ascii_case(value)) {
        return n.to_string();
    }
    if value.starts_with(|c: char| c.is_ascii_digit()) {
        let n = atoi(value);
        if n >= 0 && (n as usize) < names.len() {
            return names[n as usize].to_string();
        }
    }
    keep.to_string()
}

/// LsParseVector: three numbers within +-8192, else keep.
fn vector(value: &str, keep: [f32; 3]) -> [f32; 3] {
    let parts: Vec<&str> = value.split_whitespace().collect();
    if parts.len() < 3 {
        return keep;
    }
    let mut v = [0.0; 3];
    for i in 0..3 {
        let Ok(x) = parts[i].parse::<f32>() else { return keep };
        if !finite(x) || !(-8192.0..=8192.0).contains(&x) {
            return keep;
        }
        v[i] = x;
    }
    v
}

fn color(value: &str, keep: [f32; 3]) -> [f32; 3] {
    vector(value, keep).map(|c| c.clamp(0.0, 255.0))
}

/// Q_strlcpy into char[max + 1]: at most `max` bytes.
fn cut(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}

/// LsSetTypeKey for everything but `base` (which needs the types above: `resolve`).
fn set_key(t: &mut Creature, key: &str, value: &str) {
    let k = key.to_ascii_lowercase();
    let n = |keep: f32, key: &str| {
        let (lo, hi) = range(key);
        num(value, lo, hi, keep)
    };
    match k.as_str() {
        "name" | "display" => t.display = cut(value, MAX_DISPLAY),
        "category" => t.category = name_index(value, &CATEGORIES, &t.category),
        "hp" | "health" => t.hp = n(t.hp, "hp"),
        "speed" => t.speed = n(t.speed, "speed"),
        "walk_speed" => t.walk_speed = n(t.walk_speed, "walk_speed"),
        "aggression" => t.aggression = n(t.aggression, "aggression"),
        "detect_radius" | "detect" => t.detect_radius = n(t.detect_radius, "detect_radius"),
        "detect_fov" | "fov" => t.detect_fov = n(t.detect_fov, "detect_fov"),
        "hearing" => t.hearing = n(t.hearing, "hearing"),
        "attack" => t.attack = name_index(value, &ATTACKS, &t.attack),
        "damage" => t.damage = n(t.damage, "damage"),
        "attack_range" => t.attack_range = n(t.attack_range, "attack_range"),
        "attack_rate" => t.attack_rate = n(t.attack_rate, "attack_rate"),
        "attack_delay" => t.attack_delay = n(t.attack_delay, "attack_delay"),
        "spread" => t.spread = n(t.spread, "spread"),
        "flee_hp" => t.flee_hp = n(t.flee_hp, "flee_hp"),
        "behaviour" | "behavior" => t.behaviour = name_index(value, &BEHAVIOURS, &t.behaviour),
        "radius" | "guard_radius" => t.radius = n(t.radius, "radius"),
        "target" => t.target = name_index(value, &TARGETS, &t.target),
        "hates" => {
            let v = value.to_ascii_lowercase();
            t.hates = if is_class_hates(&v) { v.as_str() } else if ["t", "terrorist", "1"].contains(&v.as_str()) { "t" } else if ["ct", "2"].contains(&v.as_str()) { "ct" } else { "all" }.into();
        }
        "respawn" => t.respawn = n(t.respawn, "respawn"),
        "corpse_time" => t.corpse_time = n(t.corpse_time, "corpse_time"),
        "moves" => t.moves = atoi(value) != 0,
        "friendly" => t.friendly = atoi(value) != 0,
        "flee_home" => t.flee_home = atoi(value) != 0,
        "frags" => t.frags = atoi(value).clamp(-100, 100),
        "money" => t.money = atoi(value).clamp(-16000, 16000),
        "model" | "models" => t.model = cut(value, MAX_MODELS),
        "skin" => t.skin = atoi(value).clamp(0, 255),
        "body" => t.body = atoi(value).clamp(0, 255),
        "scale" => t.scale = n(t.scale, "scale"),
        "hull_min" => t.hull_min = vector(value, t.hull_min),
        "hull_max" => t.hull_max = vector(value, t.hull_max),
        "glow" => t.glow = color(value, t.glow),
        "fallback_glow" => t.fallback_glow = color(value, t.fallback_glow),
        "enrage_below" => t.enrage_below = n(t.enrage_below, "enrage_below"),
        "enrage_speed" => t.enrage_speed = n(t.enrage_speed, "enrage_speed"),
        "enrage_damage" => t.enrage_damage = n(t.enrage_damage, "enrage_damage"),
        "enrage_anim" => t.enrage_anim = n(t.enrage_anim, "enrage_anim"),
        "tier2_skin" => t.tier2_skin = atoi(value).clamp(-1, 255),
        "tier3_skin" => t.tier3_skin = atoi(value).clamp(-1, 255),
        "tier2_body" => t.tier2_body = atoi(value).clamp(-1, 255),
        "tier3_body" => t.tier3_body = atoi(value).clamp(-1, 255),
        "tier2_hp" => t.tier2_hp = n(t.tier2_hp, "tier2_hp"),
        "tier3_hp" => t.tier3_hp = n(t.tier3_hp, "tier3_hp"),
        "drops" => t.drops = clean_drops(value),
        "resist" => t.resist = clean_resist(value),
        "movement" => t.movement = (if ["fly", "flies"].iter().any(|x| x.eq_ignore_ascii_case(value)) || value == "1" { "fly" } else { "walk" }).into(),
        "cruise_height" => t.cruise_height = n(t.cruise_height, "cruise_height"),
        "hover_range" => {
            // "300 700" (or one number: that far, give or take a fifth); "0 0" = it closes in
            let (got, mut a, mut b) = scan_floats(value);
            let (a0, b0) = (t.hover_range[0], t.hover_range[1]);
            if got == 0 {
                (a, b) = (a0, b0);
            } else if got == 1 {
                b = a * 1.2;
                a *= 0.8;
            }
            if got >= 1 && finite(a) && finite(b) {
                let (a, b) = (a.clamp(0.0, 4096.0), b.clamp(0.0, 4096.0));
                t.hover_range = [a.min(b), a.max(b)];
            }
        }
        "roost" => t.roost = atoi(value) != 0,
        "flock" => {
            // "3 5" (or "3-5", or one number): with a '-' the brain reads "%d-%d", else "%d %d"
            let (got, a, mut b) = scan_ints(value, value.contains('-'), t.flock);
            if got == 1 {
                b = a;
            }
            if got >= 1 {
                let (a, b) = (a.clamp(1, 8), b.clamp(1, 8));
                t.flock = [a.min(b), a.max(b)];
            }
        }
        "projectile" => t.projectile = atoi(value) != 0,
        "projectile_speed" => t.projectile_speed = n(t.projectile_speed, "projectile_speed"),
        "projectile_sprite" => {
            // (a sprite file: sprites/<name>.spr; anything else leaves it as it was)
            if value.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("sprites/")) && value.len() <= MAX_SPRITE && !value.contains("..") {
                t.projectile_sprite = value.to_string();
            }
        }
        "volley" => t.volley = atoi(value).clamp(1, 8),
        "head_damage" => t.head_damage = n(t.head_damage, "head_damage"),
        "blood" => {
            let v = value.to_ascii_lowercase();
            t.blood = if v == "yellow" { "yellow" } else if v == "none" { "none" } else { "red" }.into();
        }
        "sounds" => {
            t.snd = Default::default();
            t.snd[0] = cut(value, MAX_SOUND);
        }
        "ls" => {
            // ls = model=<path> anims=<walk> <run> <attack> <die>
            const ORDER: [usize; 4] = [1, 2, 3, 5];
            let mut next: Option<usize> = None;
            for tok in value.split_whitespace() {
                if tok.len() >= 6 && tok[..6].eq_ignore_ascii_case("model=") {
                    t.model = cut(&tok[6..], MAX_MODELS);
                    next = None;
                } else if tok.len() >= 6 && tok[..6].eq_ignore_ascii_case("anims=") {
                    next = Some(0);
                    if tok.len() > 6 {
                        t.anim[ORDER[0]] = cut(&tok[6..], MAX_ANIM);
                        next = Some(1);
                    }
                } else if let Some(i) = next.filter(|i| *i < ORDER.len()) {
                    t.anim[ORDER[i]] = cut(tok, MAX_ANIM);
                    next = Some(i + 1);
                }
            }
        }
        other => {
            if let Some(i) = ANIMS.iter().position(|a| *a == other) {
                t.anim[i] = cut(value, MAX_ANIM);
            } else if let Some(i) = SOUNDS.iter().position(|s| *s == other) {
                t.snd[i] = cut(value, MAX_SOUND);
            }
            // (mm, bot: the kit's backends; anything else: ignored, as the fork does)
        }
    }
}

/// What the fork does to every type once read: walk no faster than run, a bad hull back to
/// the default (LsLoadTypes / LsCheckHull).
pub fn hull_ok(min: [f32; 3], max: [f32; 3]) -> bool {
    min[2] <= 0.0 && min[2] >= -64.0 && max[2] >= 30.0 && (0..3).all(|i| finite(min[i]) && finite(max[i]) && min[i] < max[i] && max[i] - min[i] <= 256.0)
}

fn settle(t: &mut Creature) {
    if t.walk_speed > t.speed {
        t.walk_speed = t.speed;
    }
    if !hull_ok(t.hull_min, t.hull_max) {
        t.hull_min = [-16.0, -16.0, 0.0];
        t.hull_max = [16.0, 16.0, 72.0];
    }
    // never wider than a player: the engine moves anything wider with the 64-unit hull
    if t.hull_min[0] < -16.0 || t.hull_min[1] < -16.0 || t.hull_max[0] > 16.0 || t.hull_max[1] > 16.0 {
        (t.hull_min[0], t.hull_min[1], t.hull_max[0], t.hull_max[1]) = (-16.0, -16.0, 16.0, 16.0);
    }
}

// ---- writing values ---------------------------------------------------------------------

/// A number as the file writes it: whole numbers plain, else up to 3 decimals.
pub fn fmt_num(v: f32) -> String {
    let r = (v as f64 * 1000.0).round() / 1000.0;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        let s = format!("{r:.3}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn fmt_vec(v: [f32; 3]) -> String {
    v.iter().map(|x| fmt_num(*x)).collect::<Vec<_>>().join(" ")
}

impl Creature {
    /// One key's value as the file writes it (canonical key names, see KEYS).
    pub fn get(&self, key: &str) -> String {
        match key {
            "name" => self.display.clone(),
            "category" => self.category.clone(),
            "hp" => fmt_num(self.hp),
            "speed" => fmt_num(self.speed),
            "walk_speed" => fmt_num(self.walk_speed),
            "aggression" => fmt_num(self.aggression),
            "detect_radius" => fmt_num(self.detect_radius),
            "detect_fov" => fmt_num(self.detect_fov),
            "hearing" => fmt_num(self.hearing),
            "attack" => self.attack.clone(),
            "damage" => fmt_num(self.damage),
            "attack_range" => fmt_num(self.attack_range),
            "attack_rate" => fmt_num(self.attack_rate),
            "attack_delay" => fmt_num(self.attack_delay),
            "spread" => fmt_num(self.spread),
            "flee_hp" => fmt_num(self.flee_hp),
            "behaviour" => self.behaviour.clone(),
            "radius" => fmt_num(self.radius),
            "target" => self.target.clone(),
            "hates" => self.hates.clone(),
            "respawn" => fmt_num(self.respawn),
            "corpse_time" => fmt_num(self.corpse_time),
            "moves" => (if self.moves { "1" } else { "0" }).into(),
            "friendly" => (if self.friendly { "1" } else { "0" }).into(),
            "flee_home" => (if self.flee_home { "1" } else { "0" }).into(),
            "frags" => self.frags.to_string(),
            "money" => self.money.to_string(),
            "model" => self.model.clone(),
            "skin" => self.skin.to_string(),
            "body" => self.body.to_string(),
            "scale" => fmt_num(self.scale),
            "hull_min" => fmt_vec(self.hull_min),
            "hull_max" => fmt_vec(self.hull_max),
            "glow" => fmt_vec(self.glow),
            "fallback_glow" => fmt_vec(self.fallback_glow),
            "blood" => self.blood.clone(),
            "enrage_below" => fmt_num(self.enrage_below),
            "enrage_speed" => fmt_num(self.enrage_speed),
            "enrage_damage" => fmt_num(self.enrage_damage),
            "enrage_anim" => fmt_num(self.enrage_anim),
            "tier2_skin" => self.tier2_skin.to_string(),
            "tier3_skin" => self.tier3_skin.to_string(),
            "tier2_body" => self.tier2_body.to_string(),
            "tier3_body" => self.tier3_body.to_string(),
            "tier2_hp" => fmt_num(self.tier2_hp),
            "tier3_hp" => fmt_num(self.tier3_hp),
            "drops" => self.drops.clone(),
            "resist" => self.resist.clone(),
            "movement" => self.movement.clone(),
            "cruise_height" => fmt_num(self.cruise_height),
            // (always two: one number would read as N give or take a fifth)
            "hover_range" => format!("{} {}", fmt_num(self.hover_range[0]), fmt_num(self.hover_range[1])),
            "roost" => (if self.roost { "1" } else { "0" }).into(),
            "flock" => if self.flock[0] == self.flock[1] { self.flock[0].to_string() } else { format!("{} {}", self.flock[0], self.flock[1]) },
            "projectile" => (if self.projectile { "1" } else { "0" }).into(),
            "projectile_speed" => fmt_num(self.projectile_speed),
            "projectile_sprite" => self.projectile_sprite.clone(),
            "volley" => self.volley.to_string(),
            "head_damage" => fmt_num(self.head_damage),
            k => {
                if let Some(i) = ANIMS.iter().position(|a| *a == k) {
                    self.anim[i].clone()
                } else if let Some(i) = SOUNDS.iter().position(|s| *s == k) {
                    self.snd[i].clone()
                } else {
                    String::new()
                }
            }
        }
    }

    /// Everything the game would use, as one comparable string.
    fn fingerprint(&self) -> String {
        let mut s = self.name.to_ascii_lowercase();
        for k in KEYS {
            s.push('\u{1}');
            s.push_str(&self.get(k));
        }
        s
    }

    /// As the game would hold it after reading these values back (clamped, cut, settled).
    pub fn settled(&self) -> Creature {
        let mut t = defaults(&self.name);
        for k in KEYS {
            set_key(&mut t, k, &self.get(k));
        }
        t.base = self.base.clone();
        settle(&mut t);
        t
    }
}

/// The canonical key for a key the file uses (aliases folded), or None for keys the Studio
/// doesn't edit (`ls`, `sounds`, `mm`, `bot`, unknown ones).
fn canonical(key: &str) -> Option<&'static str> {
    let k = key.to_ascii_lowercase();
    let k = match k.as_str() {
        "display" => "name",
        "health" => "hp",
        "detect" => "detect_radius",
        "fov" => "detect_fov",
        "behavior" => "behaviour",
        "guard_radius" => "radius",
        "models" => "model",
        other => other,
    };
    KEYS.iter().find(|x| **x == k).copied()
}

// ---- the file: lines, sections, keys --------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Line {
    Other,
    Section(String),
    /// key, value, and where the value sits in the raw line (start, end: before the comment)
    Key { key: String, value: String, at: (usize, usize) },
}

/// Where a line's comment starts (the fork cuts at the first ; # or //).
fn comment_at(line: &str) -> usize {
    let b = line.as_bytes();
    for i in 0..b.len() {
        if b[i] == b';' || b[i] == b'#' || (b[i] == b'/' && b.get(i + 1) == Some(&b'/')) {
            return i;
        }
    }
    b.len()
}

/// One line as the fork reads it.
fn classify(raw: &str) -> Line {
    // (the fork reads 511 bytes of a line; the rest is skipped)
    let mut end = raw.len().min(MAX_LINE);
    while !raw.is_char_boundary(end) {
        end -= 1;
    }
    let line = &raw[..end];
    let line = line.trim_end_matches(['\r', '\n']);
    let c = comment_at(line);
    let body = &line[..c];
    let t = body.trim_matches([' ', '\t']);
    if t.is_empty() {
        return Line::Other;
    }
    if let Some(rest) = t.strip_prefix('[') {
        let name = rest.split(']').next().unwrap_or("");
        return Line::Section(name.trim_matches([' ', '\t']).to_string());
    }
    let Some(eq) = body.find('=') else { return Line::Other };
    let key = body[..eq].trim_matches([' ', '\t']).to_string();
    let after = &body[eq + 1..];
    let lead = after.len() - after.trim_start_matches([' ', '\t']).len();
    let value = after.trim_matches([' ', '\t']).to_string();
    let start = eq + 1 + lead;
    Line::Key { key, value: value.clone(), at: (start, start + value.len()) }
}

/// The file's text in lines, with its line ends kept.
#[derive(Debug, Clone)]
pub struct Doc {
    lines: Vec<String>,
    crlf: bool,
    /// the last line ended with a line break
    final_nl: bool,
}

impl Doc {
    pub fn parse(text: &str) -> Doc {
        let crlf = text.contains("\r\n");
        let final_nl = text.is_empty() || text.ends_with('\n');
        let body = text.strip_suffix('\n').unwrap_or(text);
        let lines = if text.is_empty() { vec![] } else { body.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect() };
        Doc { lines, crlf, final_nl }
    }

    pub fn text(&self) -> String {
        let nl = if self.crlf { "\r\n" } else { "\n" };
        let mut s = self.lines.join(nl);
        if self.final_nl && !self.lines.is_empty() {
            s.push_str(nl);
        }
        s
    }

    fn kinds(&self) -> Vec<Line> {
        self.lines.iter().map(|l| classify(l)).collect()
    }

    /// Sections: (name, header line, end line exclusive), in file order.
    fn sections(&self) -> Vec<(String, usize, usize)> {
        let kinds = self.kinds();
        let mut out: Vec<(String, usize, usize)> = Vec::new();
        for (i, k) in kinds.iter().enumerate() {
            if let Line::Section(n) = k {
                if let Some(last) = out.last_mut() {
                    last.2 = i;
                }
                out.push((n.clone(), i, kinds.len()));
            }
        }
        out
    }
}

/// A type as read from the file: what the game uses, and where it came from.
#[derive(Debug, Clone, Serialize)]
pub struct Resolved {
    #[serde(flatten)]
    pub t: Creature,
    pub builtin: bool,
    #[serde(rename = "inFile")]
    pub in_file: bool,
    /// keys the file sets for it (canonical where the Studio knows them)
    pub set: Vec<String>,
    /// past the fork's 32 types: skipped
    pub skipped: bool,
}

/// The types the game would have from this file, in the fork's order (built-ins first).
pub fn resolve(doc: &Doc) -> Vec<Resolved> {
    let mut list: Vec<Resolved> = builtins().into_iter().map(|t| Resolved { t, builtin: true, in_file: false, set: vec![], skipped: false }).collect();
    let mut cur: Option<usize> = None;
    for k in doc.kinds() {
        match k {
            Line::Section(name) => {
                cur = match list.iter().position(|r| !r.skipped && r.t.name.eq_ignore_ascii_case(&name)) {
                    Some(i) => Some(i),
                    None if name.is_empty() => None,
                    None if list.iter().filter(|r| !r.skipped).count() >= MAX_TYPES => {
                        if !list.iter().any(|r| r.t.name.eq_ignore_ascii_case(&name)) {
                            list.push(Resolved { t: defaults(&cut(&name, MAX_NAME)), builtin: false, in_file: true, set: vec![], skipped: true });
                        }
                        None
                    }
                    None => {
                        list.push(Resolved { t: defaults(&cut(&name, MAX_NAME)), builtin: false, in_file: true, set: vec![], skipped: false });
                        Some(list.len() - 1)
                    }
                };
                if let Some(i) = cur {
                    list[i].in_file = true;
                }
            }
            Line::Key { key, value, .. } => {
                let Some(i) = cur else { continue };
                let low = key.to_ascii_lowercase();
                if low == "base" {
                    // copies a type above (any but itself), keeps the name
                    if let Some(b) = list.iter().position(|r| !r.skipped && r.t.name.eq_ignore_ascii_case(&value)).filter(|b| *b != i) {
                        let name = list[i].t.name.clone();
                        let mut copy = list[b].t.clone();
                        copy.name = name;
                        list[i].t = copy;
                    }
                    list[i].t.base = value.clone();
                } else {
                    set_key(&mut list[i].t, &key, &value);
                }
                let shown = canonical(&low).map(String::from).unwrap_or(low);
                if !list[i].set.contains(&shown) {
                    list[i].set.push(shown);
                }
            }
            Line::Other => {}
        }
    }
    for r in &mut list {
        settle(&mut r.t);
    }
    list
}

// ---- checking -------------------------------------------------------------------------------

/// (Serialized by hand: `text_key` / `text_args` go beside the English; 1.2, i18n.rs key_of.)
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// the type's name ("" = the whole file)
    pub at: String,
    /// the key it's about ("" = the type)
    pub field: String,
    pub text: String,
    pub error: bool,
}

impl Serialize for Problem {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(None)?;
        m.serialize_entry("at", &self.at)?;
        m.serialize_entry("field", &self.field)?;
        crate::i18n::put_text(&mut m, "text", &self.text)?;
        m.serialize_entry("error", &self.error)?;
        m.end()
    }
}

/// Shown on a type whose model list has a CS player model (the brain skips it for the hostage).
pub const PLAYER_MODEL_WARNING: Msg = Msg::new("creatures.check.playerModel", "CS player models (gign, terror…) aren't supported for creatures yet: they'd stand in the floor. Use an NPC for human characters, or a Half-Life-style model (like hgrunt).");

fn problem(at: &str, field: &str, text: impl Into<String>, error: bool) -> Problem {
    Problem { at: at.into(), field: field.into(), text: text.into(), error }
}

/// A type name commands and plugins can use: letters, digits and _, not a number (an entity
/// index) and not "all".
pub fn name_problem(n: &str) -> Option<String> {
    if n.is_empty() {
        return Some(Msg::new("creatures.check.giveName", "Give it a name.").en());
    }
    if n.len() > MAX_NAME {
        return Some(Msg::new("creatures.check.nameLength", "Keep the name to {{max}} characters.").arg("max", MAX_NAME).en());
    }
    if !n.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
        return Some(Msg::new("creatures.check.nameChars", "Use small letters, digits and _ only (commands and plugins name it).").en());
    }
    if n.bytes().all(|c| c.is_ascii_digit()) {
        return Some(Msg::new("creatures.check.nameDigits", "A name can't be only digits: commands would read it as an entity number.").en());
    }
    if n == "all" {
        return Some(Msg::new("creatures.check.nameAll", "\"all\" means every creature in commands: pick another name.").en());
    }
    None
}

/// A model candidate path: models/....mdl, plain parts.
pub fn safe_model(p: &str) -> bool {
    let parts: Vec<&str> = p.split('/').collect();
    (2..=5).contains(&parts.len())
        && parts[0].eq_ignore_ascii_case("models")
        && parts.iter().all(|x| crate::content::safe_part(x) && !x.contains(' '))
        && p.to_ascii_lowercase().ends_with(".mdl")
        && p.len() < 64
}

/// A sound path under sound/: plain parts, .wav.
pub fn safe_sound(p: &str) -> bool {
    let parts: Vec<&str> = p.split('/').collect();
    (1..=4).contains(&parts.len()) && parts.iter().all(|x| crate::content::safe_part(x) && !x.contains(' ')) && p.to_ascii_lowercase().ends_with(".wav") && p.len() < 64
}

/// What's wrong with these types, before anything is written. Errors stop a save; notes don't.
pub fn check(types: &[Creature]) -> Vec<Problem> {
    check_with(types, 0)
}

/// `check` with `installed` types from community items in the file too (they count toward the
/// game's 48).
pub fn check_with(types: &[Creature], installed: usize) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let builtin_names: Vec<String> = builtins().into_iter().map(|t| t.name).collect();
    let extra = types.iter().filter(|t| !builtin_names.contains(&t.name)).count();
    if builtin_names.len() + extra + installed > MAX_TYPES {
        let over = builtin_names.len() + extra + installed - MAX_TYPES;
        out.push(problem(
            "",
            "",
            if installed > 0 {
                Msg::new("creatures.check.tooManyInstalled", "The game holds {{max}} types at most ({{builtin}} built in, {{installed}} installed, {{yours}} of yours): remove {{over}}.").arg("max", MAX_TYPES).arg("builtin", builtin_names.len()).arg("installed", installed).arg("yours", extra).arg("over", over).en()
            } else {
                Msg::new("creatures.check.tooMany", "The game holds {{max}} types at most ({{builtin}} built in + {{yours}} of yours): remove {{over}}.").arg("max", MAX_TYPES).arg("builtin", builtin_names.len()).arg("yours", MAX_TYPES - builtin_names.len()).arg("over", over).en()
            },
            true,
        ));
    }
    for (i, t) in types.iter().enumerate() {
        let at = t.name.as_str();
        if let Some(p) = name_problem(&t.name) {
            out.push(problem(at, "name", p, true));
        }
        if seen.contains(&t.name) {
            out.push(problem(at, "name", Msg::new("creatures.check.nameTaken", "There's already a type called {{name}}.").arg("name", &t.name).en(), true));
        }
        seen.push(t.name.clone());
        if !t.base.is_empty() {
            let above = builtin_names.iter().any(|b| b.eq_ignore_ascii_case(&t.base)) || types[..i].iter().any(|x| x.name.eq_ignore_ascii_case(&t.base));
            if t.base.eq_ignore_ascii_case(&t.name) && !builtin_names.contains(&t.name) {
                out.push(problem(at, "base", Msg::new("creatures.check.baseSelf", "A type can't start from itself.").en(), true));
            } else if !above {
                out.push(problem(at, "base", Msg::new("creatures.check.baseUnknown", "It starts from \"{{base}}\", which isn't a built-in type or one listed above it.").arg("base", &t.base).en(), true));
            }
        }
        // text: the file cuts a value at ; # or //, and each has a size
        for key in KEYS {
            let v = t.get(key);
            // (the file's `name =` is the shown name: reported as "display", apart from the type's name)
            let k: &str = if *key == "name" { "display" } else { key };
            if comment_at(&v) < v.len() {
                out.push(problem(at, k, Msg::new("creatures.check.noComment", "No ; # or // in a value: the game reads them as the start of a note and cuts the rest.").en(), true));
            }
            if v.contains(['\r', '\n', '[', ']']) && k != "display" {
                out.push(problem(at, k, Msg::new("creatures.check.noBreaks", "No line breaks or [ ] in a value.").en(), true));
            }
            // (tab, null and the other control characters: the file can't hold them safely)
            if v.chars().any(|c| c.is_control() && c != '\r' && c != '\n') {
                out.push(problem(at, k, Msg::new("creatures.check.noControl", "No control characters (tab, null and the like) in a value.").en(), true));
            }
            if v.len() + key.len() + 3 > MAX_LINE {
                out.push(problem(at, k, Msg::new("creatures.check.lineTooLong", "Too long for one line of the file ({{max}} characters).").arg("max", MAX_LINE).en(), true));
            }
        }
        if t.display.len() > MAX_DISPLAY {
            out.push(problem(at, "display", Msg::new("creatures.check.displayLength", "The shown name is {{length}} characters; the game keeps {{max}}.").arg("length", t.display.len()).arg("max", MAX_DISPLAY).en(), true));
        }
        if let Some(n) = super::weapons::shown_undrawn(&t.display) {
            out.push(problem(at, "display", n, false));
        }
        if t.display.contains(['\r', '\n']) {
            out.push(problem(at, "display", Msg::new("creatures.check.displayBreaks", "No line breaks in the shown name.").en(), true));
        }
        // numbers: the game clamps, so out of range is a mistake to fix here
        let nums: [(&str, f32); 39] = [
            ("hp", t.hp), ("speed", t.speed), ("walk_speed", t.walk_speed), ("aggression", t.aggression), ("detect_radius", t.detect_radius),
            ("detect_fov", t.detect_fov), ("hearing", t.hearing), ("damage", t.damage), ("attack_range", t.attack_range), ("attack_rate", t.attack_rate),
            ("attack_delay", t.attack_delay), ("spread", t.spread), ("flee_hp", t.flee_hp), ("radius", t.radius), ("respawn", t.respawn),
            ("corpse_time", t.corpse_time), ("frags", t.frags as f32), ("money", t.money as f32), ("skin", t.skin as f32), ("body", t.body as f32), ("scale", t.scale),
            ("enrage_below", t.enrage_below), ("enrage_speed", t.enrage_speed), ("enrage_damage", t.enrage_damage), ("enrage_anim", t.enrage_anim),
            ("tier2_skin", t.tier2_skin as f32), ("tier3_skin", t.tier3_skin as f32), ("tier2_body", t.tier2_body as f32), ("tier3_body", t.tier3_body as f32),
            ("tier2_hp", t.tier2_hp), ("tier3_hp", t.tier3_hp),
            ("cruise_height", t.cruise_height), ("hover_range", t.hover_range[0]), ("hover_range", t.hover_range[1]), ("flock", t.flock[0] as f32), ("flock", t.flock[1] as f32),
            ("projectile_speed", t.projectile_speed), ("volley", t.volley as f32), ("head_damage", t.head_damage),
        ];
        for (k, v) in nums {
            let (lo, hi) = range(k);
            if !finite(v) {
                out.push(problem(at, k, Msg::new("creatures.check.notNumber", "That isn't a number.").en(), true));
            } else if v < lo || v > hi {
                out.push(problem(at, k, Msg::new("creatures.check.range", "Keep it between {{min}} and {{max}}: the game would use {{value}}.").arg("min", fmt_num(lo)).arg("max", fmt_num(hi)).arg("value", fmt_num(v.clamp(lo, hi))).en(), true));
            }
        }
        for (k, v) in [("glow", t.glow), ("fallback_glow", t.fallback_glow)] {
            if v.iter().any(|c| !finite(*c) || *c < 0.0 || *c > 255.0) {
                out.push(problem(at, k, Msg::new("creatures.check.color", "Colors are three numbers from 0 to 255.").en(), true));
            }
        }
        let picks: [(&str, &str, &[&str]); 5] = [("category", &t.category, &CATEGORIES), ("attack", &t.attack, &ATTACKS), ("behaviour", &t.behaviour, &BEHAVIOURS), ("target", &t.target, &TARGETS), ("movement", &t.movement, &MOVEMENTS)];
        for (k, v, list) in picks {
            if !list.contains(&v) {
                out.push(problem(at, k, Msg::new("creatures.check.pickOne", "Pick one of: {{choices}}.").arg("choices", list.join(", ")).en(), true));
            }
        }
        if !["all", "t", "ct"].contains(&t.hates.as_str()) && !is_class_hates(&t.hates) {
            out.push(problem(at, "hates", Msg::new("creatures.check.hates", "Pick all, t, ct, class:<name> or !class:<name> (a-z, 0-9, _).").en(), true));
        }
        if !["red", "yellow", "none"].contains(&t.blood.as_str()) {
            out.push(problem(at, "blood", Msg::new("creatures.check.blood", "Pick red, yellow or none.").en(), true));
        }
        // hull: a bad one falls back to the default, quietly in the form: say so
        let hv = t.hull_min.iter().chain(t.hull_max.iter()).all(|v| finite(*v) && v.abs() <= 8192.0);
        if !hv || !hull_ok(t.hull_min, t.hull_max) {
            out.push(problem(at, "hull_min", Msg::new("creatures.check.hull", "Its size doesn't work: the bottom must be at 0 or a little below (to -64), the top at least 30 up, each side smaller than the other and at most 256 across. The game would use a person's size instead.").en(), true));
        }
        if hv && hull_ok(t.hull_min, t.hull_max) && (t.hull_min[0] < -16.0 || t.hull_min[1] < -16.0 || t.hull_max[0] > 16.0 || t.hull_max[1] > 16.0) {
            out.push(problem(at, "hull_min", Msg::new("creatures.check.hullWide", "Wider than a player: the game narrows it to 32 so it fits through the doors the bots' nav leads through. Make the model look bigger with Size instead.").en(), false));
        }
        // models
        let models: Vec<&str> = t.model.split_whitespace().collect();
        if models.is_empty() {
            out.push(problem(at, "model", Msg::new("creatures.check.pickModel", "Pick a model.").en(), true));
        }
        for m in &models {
            if !safe_model(m) {
                out.push(problem(at, "model", Msg::new("creatures.check.modelPath", "\"{{model}}\" isn't a model path like models/zombie.mdl.").arg("model", m).en(), true));
            }
        }
        // (the brain skips them: a player model's origin is the person's middle, a creature's its feet)
        if models.iter().any(|m| m.to_ascii_lowercase().starts_with("models/player/")) {
            out.push(problem(at, "model", PLAYER_MODEL_WARNING.en(), false));
        }
        for (i, a) in t.anim.iter().enumerate() {
            if a.contains(char::is_whitespace) {
                out.push(problem(at, ANIMS[i], Msg::new("creatures.check.animSpaces", "One sequence name, no spaces.").en(), true));
            }
            if a.len() > MAX_ANIM {
                out.push(problem(at, ANIMS[i], Msg::new("creatures.check.animLength", "Sequence names are {{max}} characters at most.").arg("max", MAX_ANIM).en(), true));
            }
        }
        for (i, s) in t.snd.iter().enumerate() {
            for f in s.split(|c: char| c.is_whitespace() || c == '|').filter(|x| !x.is_empty()) {
                if !safe_sound(f) {
                    out.push(problem(at, SOUNDS[i], Msg::new("creatures.check.soundPath", "\"{{sound}}\" isn't a sound path like zombie/zo_idle1.wav (inside sound/).").arg("sound", f).en(), true));
                }
            }
            if s.len() > MAX_SOUND {
                out.push(problem(at, SOUNDS[i], Msg::new("creatures.check.soundsLength", "Too many sounds: the game keeps {{max}} characters of the list.").arg("max", MAX_SOUND).en(), true));
            }
        }
        // notes: allowed, but probably not what was meant
        if t.walk_speed > t.speed && t.moves {
            out.push(problem(at, "walk_speed", Msg::new("creatures.check.walkFaster", "Walking is faster than running: the game walks it at its running speed.").en(), false));
        }
        if !t.moves && t.behaviour != "guard" && t.behaviour != "idle" {
            out.push(problem(at, "behaviour", Msg::new("creatures.check.stillBehaviour", "It doesn't move, so it can only stand guard or stand still.").en(), false));
        }
        if t.attack == "melee" && t.attack_range > 200.0 {
            out.push(problem(at, "attack_range", Msg::new("creatures.check.meleeRange", "A melee attack that reaches this far looks odd: ranged, maybe?").en(), false));
        }
        if t.attack != "none" && t.damage == 0.0 {
            out.push(problem(at, "damage", Msg::new("creatures.check.noDamage", "It attacks but does no damage.").en(), false));
        }
        if t.aggression == 0.0 && t.flee_hp == 0.0 && t.attack == "none" {
            out.push(problem(at, "aggression", Msg::new("creatures.check.wanders", "It never fights and never runs away: it'll just wander about.").en(), false));
        }
        if t.detect_radius < 100.0 {
            out.push(problem(at, "detect_radius", Msg::new("creatures.check.detectClose", "It'll only notice someone almost touching it.").en(), false));
        }
        // fliers and projectiles
        if !t.projectile_sprite.is_empty() && !safe_sprite(&t.projectile_sprite) {
            out.push(problem(at, "projectile_sprite", Msg::new("creatures.check.spritePath", "\"{{sprite}}\" isn't a sprite path like sprites/xspark4.spr (under 64 characters).").arg("sprite", &t.projectile_sprite).en(), true));
        }
        if t.flock[0] > t.flock[1] || t.hover_range[0] > t.hover_range[1] {
            out.push(problem(at, if t.flock[0] > t.flock[1] { "flock" } else { "hover_range" }, Msg::new("creatures.check.pairOrder", "The first number is the smallest: the game swaps them.").en(), false));
        }
        let flies = t.movement == "fly";
        if !flies {
            let ignored = [
                ("cruise_height", t.cruise_height != 128.0),
                ("hover_range", t.hover_range != [0.0, 0.0]),
                ("roost", t.roost),
                ("flock", t.flock != [1, 1]),
                ("anim_roost", !t.anim[6].is_empty()),
                ("snd_fly", !t.snd[7].is_empty()),
            ];
            for (k, _) in ignored.iter().filter(|(_, on)| *on) {
                out.push(problem(at, k, Msg::new("creatures.check.fliersOnly", "Only fliers use this: it walks, so the game ignores it (set Movement to Fly).").en(), false));
            }
        } else {
            if !t.moves {
                out.push(problem(at, "moves", Msg::new("creatures.check.flierStill", "A flier that doesn't move just hangs in the air where it came in: turn Moves on.").en(), false));
            }
            if t.attack == "melee" && t.hover_range != [0.0, 0.0] {
                out.push(problem(at, "hover_range", Msg::new("creatures.check.hoverMelee", "A melee flier swoops in to bite: it doesn't keep its distance, so the game ignores the hover range.").en(), false));
            }
            if t.attack == "ranged" && t.hover_range[1] > t.attack_range {
                out.push(problem(at, "hover_range", Msg::new("creatures.check.hoverFar", "It keeps further away than it can shoot ({{range}} units): it'll close in before each volley.").arg("range", fmt_num(t.attack_range)).en(), false));
            }
        }
        if t.attack != "ranged" {
            if t.projectile {
                out.push(problem(at, "projectile", Msg::new("creatures.check.projectileRanged", "Only a ranged attack fires projectiles: the game ignores this one.").en(), false));
            }
            if t.volley > 1 {
                out.push(problem(at, "volley", Msg::new("creatures.check.volleyRanged", "Only a ranged attack fires volleys: the game ignores this one.").en(), false));
            }
        }
    }
    out
}

/// The default projectile sprite (`projectile_sprite = ""`): Half-Life's, in valve/.
pub const DEFAULT_SPRITE: &str = "sprites/xspark4.spr";

/// A projectile sprite the brain takes: sprites/....spr, plain parts, shorter than 64.
pub fn safe_sprite(p: &str) -> bool {
    let parts: Vec<&str> = p.split('/').collect();
    (2..=4).contains(&parts.len())
        && parts[0].eq_ignore_ascii_case("sprites")
        && parts.iter().all(|x| crate::content::safe_part(x) && !x.contains(' '))
        && p.to_ascii_lowercase().ends_with(".spr")
        && p.len() <= MAX_SPRITE
}

fn rate_words(r: f32) -> String {
    if (r - 1.0).abs() < 0.05 {
        "once a second".into()
    } else if r < 1.0 {
        format!("every {} s", fmt_num((1.0 / r * 10.0).round() / 10.0))
    } else {
        format!("{} times a second", fmt_num(r))
    }
}

/// One line in plain words about how a type plays.
pub fn summary(t: &Creature) -> String {
    let speed = |v: f32| if v >= 280.0 { "fast" } else if v >= 200.0 { "quick" } else if v >= 120.0 { "slow" } else { "very slow" };
    let mut s = String::new();
    let tough = if t.hp >= 1500.0 { "a boss-tough" } else if t.hp >= 300.0 { "a tough" } else if t.hp <= 60.0 { "a fragile" } else { "an average" };
    let what = if !t.moves { "turret" } else { t.category.as_str() };
    s.push_str(&format!("{tough} {}{what}", if t.friendly { "friendly " } else { "" }));
    let flies = t.movement == "fly";
    if t.moves && flies {
        let how = match speed(t.speed) {
            "fast" => "fast",
            "quick" => "quickly",
            "slow" => "slowly",
            _ => "very slowly",
        };
        s.push_str(&format!(", flies {how}"));
    } else if t.moves {
        s.push_str(&format!(", {} on its feet", speed(t.speed)));
    }
    let mood = if t.friendly {
        "on the players' side: shoots the creatures it notices"
    } else if t.aggression >= 0.8 {
        "attacks anyone it notices"
    } else if t.aggression > 0.0 {
        "attacks whoever comes close"
    } else if t.flee_hp > 0.0 || t.attack == "none" {
        "never starts a fight and runs from people"
    } else {
        "only fights back"
    };
    s.push_str(&format!(", {mood}"));
    match t.attack.as_str() {
        "melee" => s.push_str(&format!(" (hits for {} {})", fmt_num(t.damage), rate_words(t.attack_rate))),
        "ranged" => {
            let volley = if t.volley > 1 { format!(", {} shots a volley", t.volley) } else { String::new() };
            if t.projectile {
                s.push_str(&format!(" (fires slow, dodgeable projectiles for {} {} from up to {} units{volley})", fmt_num(t.damage), rate_words(t.attack_rate), fmt_num(t.attack_range)));
            } else {
                s.push_str(&format!(" (shoots for {} {} from up to {} units{volley})", fmt_num(t.damage), rate_words(t.attack_rate), fmt_num(t.attack_range)));
            }
        }
        _ => {}
    }
    let home = match t.behaviour.as_str() {
        "chase" => "hunts the nearest enemy down".to_string(),
        "guard" => format!("guards its spot ({} units)", fmt_num(t.radius)),
        "patrol" => "patrols a route".to_string(),
        "wander" => "wanders around until it notices someone".to_string(),
        "flee" => "keeps away from people".to_string(),
        _ => "stands still until it notices someone".to_string(),
    };
    s.push_str(&format!("; {home}"));
    if flies && t.roost {
        s.push_str(", roosts on ceilings");
    }
    if flies && t.flock[1] > 1 {
        s.push_str(&if t.flock[0] == t.flock[1] { format!(", in flocks of {}", t.flock[0]) } else { format!(", in flocks of {}-{}", t.flock[0], t.flock[1]) });
    }
    if t.flee_hp > 0.0 && t.aggression > 0.0 {
        s.push_str(&format!(", runs when below {}% health", (t.flee_hp * 100.0).round()));
    }
    if t.respawn > 0.0 {
        s.push_str(&format!(", comes back {} s after dying", fmt_num(t.respawn)));
    }
    let mut out = s;
    if let Some(c) = out.get_mut(0..1) {
        c.make_ascii_uppercase();
    }
    out.push('.');
    out
}

// ---- saving ---------------------------------------------------------------------------------

/// What a type would be with none of its own keys: its base, or the built-in of the same
/// name, or the neutral defaults. `before`: the types above it (as asked for).
fn inherited(t: &Creature, before: &[Creature]) -> Creature {
    let from = if !t.base.is_empty() {
        before.iter().rev().find(|x| x.name.eq_ignore_ascii_case(&t.base)).cloned().or_else(|| builtin(&t.base))
    } else {
        builtin(&t.name)
    };
    let mut c = from.unwrap_or_else(|| defaults(&t.name));
    c.name = t.name.clone();
    c.base = t.base.clone();
    c
}

fn replace_value(raw: &str, at: (usize, usize), value: &str) -> String {
    let (a, b) = at;
    let mut s = String::new();
    s.push_str(&raw[..a]);
    if a > 0 && !raw[..a].ends_with([' ', '\t']) && !value.is_empty() {
        s.push(' ');
    }
    s.push_str(value);
    let rest = &raw[b..];
    // (a value that got longer or shorter: one space before a note that follows)
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) && !value.is_empty() {
        s.push(' ');
    }
    s.push_str(rest);
    s
}

/// Writes these types into the file's text (see the module notes). `types`: every type the
/// player has, built-ins included; a section the list doesn't name is taken out (a built-in
/// goes back to how the game has it).
pub fn write(old: &str, types: &[Creature]) -> Result<String, String> {
    let mut doc = Doc::parse(old);
    let mut want: Vec<Creature> = Vec::new();
    for t in types {
        let mut s = t.settled();
        // (an empty sprite can't be written over one it inherits: the game keeps that; "" plays
        // the default anyway, so the default is written)
        if s.projectile_sprite.is_empty() && !inherited(&s, &want).projectile_sprite.is_empty() {
            s.projectile_sprite = DEFAULT_SPRITE.into();
        }
        want.push(s);
    }

    // 1. sections nobody wants any more go (header to the next header)
    let keep = |n: &str| want.iter().any(|t| t.name.eq_ignore_ascii_case(n));
    let gone: Vec<(usize, usize)> = doc.sections().into_iter().filter(|(n, _, _)| !keep(n)).map(|(_, a, b)| (a, b)).collect();
    for (a, b) in gone.into_iter().rev() {
        // (keep notes that belong to what follows: trailing comment lines just above the next section)
        let mut end = b;
        while end > a + 1 && end < doc.lines.len() && !matches!(classify(&doc.lines[end - 1]), Line::Key { .. }) {
            end -= 1;
        }
        doc.lines.drain(a..end);
        // (no double blank line where it was)
        if a > 0 && a < doc.lines.len() && doc.lines[a - 1].trim().is_empty() && doc.lines[a].trim().is_empty() {
            doc.lines.remove(a);
        }
        // (nor a trailing one at the end)
        while end >= b && doc.lines.last().is_some_and(|l| l.trim().is_empty()) && doc.lines.len() > 1 && a >= doc.lines.len() {
            doc.lines.pop();
        }
    }

    // 2. each wanted type: edit its section in place, or add one
    for (i, t) in want.iter().enumerate() {
        let base_of = inherited(t, &want[..i]);
        let in_file = doc.sections().iter().any(|(n, _, _)| n.eq_ignore_ascii_case(&t.name));
        if !in_file {
            let diff: Vec<&str> = KEYS.iter().copied().filter(|k| t.get(k) != base_of.get(k)).collect();
            if diff.is_empty() && t.base.is_empty() && builtin(&t.name).is_some() {
                continue; // a built-in as the game has it: nothing to write
            }
            let mut add = Vec::new();
            if doc.lines.last().is_some_and(|l| !l.trim().is_empty()) {
                add.push(String::new());
            }
            add.push(format!("[{}]", t.name));
            if !t.base.is_empty() {
                add.push(format!("base = {}", t.base));
            }
            for k in diff {
                add.push(format!("{k} = {}", t.get(k)));
            }
            if doc.lines.is_empty() {
                doc.final_nl = true;
            }
            doc.lines.extend(add);
            continue;
        }
        edit_section(&mut doc, t);
    }

    // 3. read back as the game would: it must be exactly what was asked for
    let text = doc.text();
    let back = resolve(&Doc::parse(&text));
    for t in &want {
        match back.iter().find(|r| !r.skipped && r.t.name.eq_ignore_ascii_case(&t.name)) {
            Some(r) if r.t.fingerprint() == t.fingerprint() => {}
            Some(r) => {
                let k = KEYS.iter().find(|k| r.t.get(k) != t.get(k)).copied().unwrap_or("?");
                return Err(crate::i18n::Msg::new("tools.creatures.notSavedWouldCome", "Not saved: {{name}} would come out different in the game ({{setting}}: {{got}} instead of {{wanted}}). The file may have something the Studio doesn't understand there.").arg("name", &t.name).arg("setting", &k).arg("got", &(r.t.get(k))).arg("wanted", &(t.get(k))).en());
            }
            None => return Err(crate::i18n::Msg::new("tools.creatures.notSavedWouldntGame", "Not saved: {{name}} wouldn't be in the game (too many types?).").arg("name", &t.name).en()),
        }
    }
    Ok(text)
}

/// Edits one type's section(s): a key the file sets keeps its line, a key that now differs
/// from what it inherits is added after the last key of its last section; then whatever still
/// comes out wrong (a later `ls =`, `sounds =` or `base =` line) is set again at the end.
fn edit_section(doc: &mut Doc, t: &Creature) {
    let secs: Vec<(usize, usize)> = doc.sections().into_iter().filter(|(n, _, _)| n.eq_ignore_ascii_case(&t.name)).map(|(_, a, b)| (a, b)).collect();
    let Some(&(last_a, _)) = secs.last() else { return };
    // base: set or changed
    let base_line = secs.iter().flat_map(|(a, b)| (*a + 1..*b).collect::<Vec<_>>()).find(|i| matches!(classify(&doc.lines[*i]), Line::Key { ref key, .. } if key.eq_ignore_ascii_case("base")));
    match base_line {
        Some(i) => {
            if let Line::Key { value, at, .. } = classify(&doc.lines[i]) {
                if !value.eq_ignore_ascii_case(&t.base) {
                    if t.base.is_empty() {
                        doc.lines.remove(i);
                        return edit_section(doc, t);
                    }
                    doc.lines[i] = replace_value(&doc.lines[i], at, &t.base);
                }
            }
        }
        None if !t.base.is_empty() => {
            doc.lines.insert(secs[0].0 + 1, format!("base = {}", t.base));
            return edit_section(doc, t);
        }
        None => {}
    }
    let secs: Vec<(usize, usize)> = doc.sections().into_iter().filter(|(n, _, _)| n.eq_ignore_ascii_case(&t.name)).map(|(_, a, b)| (a, b)).collect();
    // what the file gives it now: keys that already come out right are left alone
    let now = resolve(doc).into_iter().find(|r| !r.skipped && r.t.name.eq_ignore_ascii_case(&t.name)).map(|r| r.t);
    let mut adds: Vec<String> = Vec::new();
    for k in KEYS {
        let want = t.get(k);
        if now.as_ref().is_some_and(|n| n.get(k) == want) {
            continue;
        }
        // the last line in its sections that sets this key (aliases count)
        let found = secs.iter().flat_map(|(a, b)| (*a + 1..*b).collect::<Vec<_>>()).filter(|i| matches!(classify(&doc.lines[*i]), Line::Key { ref key, .. } if canonical(key) == Some(k))).last();
        match found {
            Some(i) => {
                if let Line::Key { at, .. } = classify(&doc.lines[i]) {
                    doc.lines[i] = replace_value(&doc.lines[i], at, &want);
                }
            }
            None => adds.push(format!("{k} = {want}")),
        }
    }
    if !adds.is_empty() {
        let (a, b) = doc.sections().into_iter().filter(|(n, _, _)| n.eq_ignore_ascii_case(&t.name)).map(|(_, a, b)| (a, b)).last().unwrap_or((last_a, last_a + 1));
        let after = (a + 1..b).filter(|i| matches!(classify(&doc.lines[*i]), Line::Key { .. })).last().unwrap_or(a);
        for (n, line) in adds.into_iter().enumerate() {
            doc.lines.insert(after + 1 + n, line);
        }
    }
    // anything still different (a later ls/sounds/base line wins over ours): set it again last
    let text = doc.text();
    let back = resolve(&Doc::parse(&text));
    if let Some(r) = back.iter().find(|r| r.t.name.eq_ignore_ascii_case(&t.name)) {
        let wrong: Vec<&str> = KEYS.iter().copied().filter(|k| r.t.get(k) != t.settled().get(k)).collect();
        if !wrong.is_empty() {
            let (a, b) = doc.sections().into_iter().filter(|(n, _, _)| n.eq_ignore_ascii_case(&t.name)).map(|(_, a, b)| (a, b)).last().unwrap_or((last_a, last_a + 1));
            let after = (a + 1..b).filter(|i| matches!(classify(&doc.lines[*i]), Line::Key { .. })).last().unwrap_or(a);
            for (n, k) in wrong.into_iter().enumerate() {
                doc.lines.insert(after + 1 + n, format!("{k} = {}", t.get(k)));
            }
        }
    }
}

// ---- waves (a mix per mode, for modes that read waves.ini) ----------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WaveRow {
    /// first wave this row is for
    pub from: u32,
    /// last wave (None = this one and every wave after)
    pub to: Option<u32>,
    /// (type, weight): how likely each enemy is of that type
    pub mix: Vec<(String, u32)>,
    /// these waves' own "Creatures hunt players" (None: the set's / the mode's)
    #[serde(default)]
    pub hunt: Option<bool>,
    /// these waves' own "Flee when badly hurt": "never" or "own" (None: the set's / the mode's)
    #[serde(default)]
    pub flee: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct WaveSet {
    pub mode: String,
    /// the boss wave's type ("" = none)
    pub boss: String,
    /// a boss every n waves (0 = never)
    pub boss_every: u32,
    /// times the mode's own number of enemies
    pub count_scale: f32,
    /// times the mode's own health for each enemy
    pub hp_scale: f32,
    /// true: each enemy keeps its type's health (creatures.ini) instead of the mode's table
    pub type_hp: bool,
    /// true: the mode keeps its own boss waves, pack rounds and heavies (boss and boss_every
    /// aren't used); the rows only give the everyday mix
    pub own_rounds: bool,
    /// "Creatures hunt players" (None: the mode's, on unless the mode says otherwise; false: each
    /// type's own aggression). Written only when set, so older files stay as they were.
    pub hunt: Option<bool>,
    /// "Flee when badly hurt": None (the mode's, never unless it says otherwise), "never" or "own"
    pub flee: Option<String>,
    pub rows: Vec<WaveRow>,
}

impl Default for WaveSet {
    fn default() -> Self {
        WaveSet { mode: String::new(), boss: String::new(), boss_every: 0, count_scale: 1.0, hp_scale: 1.0, type_hp: false, own_rounds: false, hunt: None, flee: None, rows: vec![] }
    }
}

/// Last Stand's round table (gm_components.sma `WT_ROSTER*`, W1): each type's role, the round
/// it starts in, its weight within its role, and the type that stands in for it on a game
/// that doesn't have it yet.
const ROSTER: &[(&str, u8, u32, u32, &str)] = &[
    // (type, role 0 fodder 1 flanker 2 ranged 3 tank, from round, weight, stand-in)
    ("zombie", 0, 1, 4, ""),
    ("babycrab", 0, 4, 1, "headcrab"),
    ("runner", 1, 2, 3, ""),
    ("spitter", 2, 4, 3, ""),
    ("brute", 3, 5, 3, ""),
    ("vortigaunt", 2, 8, 2, "spitter"),
    ("assassin", 1, 9, 2, "runner"),
    ("soldier", 3, 10, 2, "brute"),
    ("controller", 2, 12, 2, "spitter"),
    ("stukabat", 1, 14, 1, "runner"),
];
/// The round table's own rounds: hound packs and snark swarms, the heavy, the bosses.
const ROUND_EXTRAS: &[(&str, &str)] = &[("hound", "runner"), ("snark", "headcrab"), ("babygarg", "boss"), ("boss", ""), ("gonarch", "boss")];

/// Every type the round table names (all built in now: the fliers became types with the brain's
/// ls_creature_ver 5; a stand-in still comes on a map with no airspace or a game without the model).
pub fn planned_types() -> impl Iterator<Item = &'static str> {
    ROSTER.iter().map(|r| r.0).chain(ROUND_EXTRAS.iter().map(|r| r.0))
}

/// The type that stands in for one of the round table's when the game can't have it there (a
/// flier on a map with no airspace or a game without its model: gm_components wt_type_fallback).
pub fn stand_in(t: &str) -> Option<&'static str> {
    ROSTER.iter().map(|r| (r.0, r.4)).chain(ROUND_EXTRAS.iter().copied()).find(|r| r.0.eq_ignore_ascii_case(t)).map(|r| r.1).filter(|s| !s.is_empty())
}

/// The round table's everyday mix for round n (wt_builtin_type): fodder 20, flankers 4 + n,
/// ranged 2 + n/2, tanks 2 + 2n/5 once a role has a type, shared out by the types' weights;
/// times 5, so wave 1 is "zombie 100".
fn round_mix(n: u32) -> Vec<(String, u32)> {
    let role_w = |r: u8| match r {
        0 => 20.0,
        1 => 4.0 + n as f32,
        2 => 2.0 + (n / 2) as f32,
        _ => 2.0 + (2 * n / 5) as f32,
    };
    let mut out = Vec::new();
    for t in ROSTER.iter().filter(|t| t.2 <= n) {
        let sum: u32 = ROSTER.iter().filter(|x| x.1 == t.1 && x.2 <= n).map(|x| x.3).sum();
        let w = (5.0 * role_w(t.1) * t.3 as f32 / sum as f32).round() as u32;
        out.push((t.0.to_string(), w.max(1)));
    }
    out
}

/// Last Stand's built-in round table as a wave set: its everyday mix by round (the table
/// changes every round to 14, then slowly: 15-19, 20-29 and 30 on), with `own_rounds` on, so
/// the mode keeps its own boss waves (a baby garg at 7, then a boss or a gonarch every 5th
/// from 10), hound and snark rounds every 6th and heavies from 11. Saving it with one type
/// added keeps every type the mode had.
pub fn laststand_default() -> WaveSet {
    let mut rows: Vec<WaveRow> = (1..=14u32).map(|n| WaveRow { from: n, to: Some(n), mix: round_mix(n), hunt: None, flee: None }).collect();
    for (from, to, at) in [(15, Some(19), 17), (20, Some(29), 24), (30, None, 30)] {
        rows.push(WaveRow { from, to, mix: round_mix(at), hunt: None, flee: None });
    }
    WaveSet { mode: "laststand".into(), boss: "boss".into(), boss_every: 5, count_scale: 1.0, hp_scale: 1.0, type_hp: false, own_rounds: true, hunt: None, flee: None, rows }
}

/// The creature types a map loads for this set from wave 1 to `upto` (gm_components wt_types):
/// the rows' types, the boss, and with `own_rounds` the mode's specials, heavies and bosses,
/// each with the type that stands in for it.
pub fn wave_types(w: &WaveSet, upto: u32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |t: &str| {
        if !t.is_empty() && !out.iter().any(|x| x.eq_ignore_ascii_case(t)) {
            out.push(t.to_ascii_lowercase());
        }
    };
    let stand_in = |t: &str| ROSTER.iter().map(|r| (r.0, r.4)).chain(ROUND_EXTRAS.iter().copied()).find(|r| r.0.eq_ignore_ascii_case(t)).map(|r| r.1).unwrap_or("");
    for r in w.rows.iter().filter(|r| r.from <= upto) {
        for (t, _) in r.mix.iter().filter(|(_, n)| *n > 0) {
            add(t);
            if w.own_rounds {
                add(stand_in(t));
            }
        }
    }
    if w.own_rounds {
        if upto >= 6 {
            for (t, s) in ROUND_EXTRAS {
                add(t);
                add(s);
            }
        }
    } else if !w.boss.is_empty() && w.boss_every > 0 && w.boss_every <= upto {
        add(&w.boss);
    }
    if out.is_empty() {
        out.push("zombie".into());
    }
    out
}

/// A mode id: what modes.ini and the file's sections use.
pub fn mode_ok(m: &str) -> bool {
    !m.is_empty() && m.len() <= 24 && m.starts_with(|c: char| c.is_ascii_lowercase()) && m.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

fn wave_key(k: &str) -> Option<(u32, Option<u32>)> {
    let r = k.strip_prefix("wave")?.trim();
    if let Some(a) = r.strip_suffix('+') {
        return Some((a.trim().parse().ok()?, None));
    }
    if let Some((a, b)) = r.split_once('-') {
        return Some((a.trim().parse().ok()?, Some(b.trim().parse().ok()?)));
    }
    let n: u32 = r.parse().ok()?;
    Some((n, Some(n)))
}

/// The wave sets in a waves.ini (one per [mode] section).
pub fn parse_waves(text: &str) -> Vec<WaveSet> {
    let mut out: Vec<WaveSet> = Vec::new();
    for raw in text.lines() {
        match classify(raw) {
            Line::Section(m) => out.push(WaveSet { mode: m.to_ascii_lowercase(), ..Default::default() }),
            Line::Key { key, value, .. } => {
                let Some(w) = out.last_mut() else { continue };
                let k = key.to_ascii_lowercase();
                match k.as_str() {
                    "boss" => w.boss = value,
                    "boss_every" => w.boss_every = atoi(&value).clamp(0, 1000) as u32,
                    "count_scale" => w.count_scale = num(&value, 0.1, 10.0, 1.0),
                    "hp_scale" => w.hp_scale = num(&value, 0.1, 10.0, 1.0),
                    "type_hp" => w.type_hp = atoi(&value) != 0,
                    "own_rounds" => w.own_rounds = atoi(&value) != 0,
                    "hunt" => w.hunt = Some(atoi(&value) != 0),
                    "flee" => w.flee = Some(if value.trim().eq_ignore_ascii_case("own") { "own" } else { "never" }.into()),
                    _ => {
                        if let Some((from, to)) = wave_key(&k) {
                            // (this wave's own hunt=0|1 and flee=never|own, anywhere in the line)
                            let mut hunt = None;
                            let mut flee = None;
                            let toks: Vec<&str> = value
                                .split_whitespace()
                                .filter(|t| {
                                    let l = t.to_ascii_lowercase();
                                    if let Some(v) = l.strip_prefix("hunt=") {
                                        hunt = Some(atoi(v) != 0);
                                    } else if let Some(v) = l.strip_prefix("flee=") {
                                        flee = Some(if v == "own" { "own" } else { "never" }.to_string());
                                    } else {
                                        return true;
                                    }
                                    false
                                })
                                .collect();
                            let mix = toks.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0].to_ascii_lowercase(), atoi(c[1]).clamp(0, 1000) as u32)).collect();
                            w.rows.push(WaveRow { from, to, mix, hunt, flee });
                        }
                    }
                }
            }
            Line::Other => {}
        }
    }
    out
}

fn waves_section(w: &WaveSet) -> Vec<String> {
    let mut v = vec![format!("[{}]", w.mode)];
    v.push(format!("boss = {}", w.boss));
    v.push(format!("boss_every = {}", w.boss_every));
    v.push(format!("count_scale = {}", fmt_num(w.count_scale)));
    v.push(format!("hp_scale = {}", fmt_num(w.hp_scale)));
    v.push(format!("type_hp = {}", if w.type_hp { 1 } else { 0 }));
    if w.own_rounds {
        v.push("own_rounds = 1".into());
    }
    if let Some(h) = w.hunt {
        v.push(format!("hunt = {}", if h { 1 } else { 0 }));
    }
    if let Some(f) = &w.flee {
        v.push(format!("flee = {f}"));
    }
    let mut rows = w.rows.clone();
    rows.sort_by_key(|r| r.from);
    for r in rows {
        let key = match r.to {
            None => format!("wave {}+", r.from),
            Some(t) if t == r.from => format!("wave {}", r.from),
            Some(t) => format!("wave {}-{t}", r.from),
        };
        let mut mix: Vec<String> = r.mix.iter().filter(|(_, n)| *n > 0).map(|(t, n)| format!("{t} {n}")).collect();
        if let Some(h) = r.hunt {
            mix.push(format!("hunt={}", if h { 1 } else { 0 }));
        }
        if let Some(f) = &r.flee {
            mix.push(format!("flee={f}"));
        }
        v.push(format!("{key} = {}", mix.join(" ")));
    }
    v
}

const WAVES_HEAD: &str = "; waves.ini: which enemies each wave brings, per game mode (made in Tools > Creature Studio).
; [mode]                    the mode's id, as in modes.ini
; boss = boss               the boss wave's creature type (empty = none)
; boss_every = 5            a boss every 5th wave (0 = never)
; count_scale = 1           times the mode's own number of enemies a wave
; hp_scale = 1              times the mode's own health for each enemy
; type_hp = 0               1 = each enemy has its type's health from creatures.ini (times hp_scale)
; own_rounds = 1            the mode keeps its own boss waves, pack rounds and heavies (boss lines unused)
; wave 3 = zombie 10 runner 7     a wave's mix: type and weight (how likely), as many as you like
; wave 4-6 = ...            waves 4 to 6;  wave 10+ = ...  wave 10 and every one after
; hunt = 0                  creatures keep their type's own aggression (default: they hunt the players)
; flee = own                creatures flee at their type's flee point (default: never)
; wave 8 = hound 5 hunt=0 flee=own   one wave's own hunt / flee
; A wave with no line of its own uses the closest line before it.";

/// Puts one mode's set into a waves.ini's text: its section replaced (or added), everything
/// else as it was.
pub fn write_waves(old: &str, w: &WaveSet) -> String {
    let mut doc = Doc::parse(old);
    if doc.lines.is_empty() {
        doc.lines = WAVES_HEAD.lines().map(String::from).collect();
        doc.final_nl = true;
    }
    let new = waves_section(w);
    let secs: Vec<(usize, usize)> = doc.sections().into_iter().filter(|(n, _, _)| n.eq_ignore_ascii_case(&w.mode)).map(|(_, a, b)| (a, b)).collect();
    // (a mode listed twice: the later copies go first, from the end, so the first's lines stay put)
    for (a, b) in secs.iter().skip(1).rev() {
        doc.lines.drain(*a..*b);
    }
    if let Some(&(a, b)) = secs.first() {
        // (notes and blank lines at the end of the section stay: they lead into what follows)
        let mut end = b;
        while end > a + 1 && !matches!(classify(&doc.lines[end - 1]), Line::Key { .. }) {
            end -= 1;
        }
        doc.lines.splice(a..end, new);
    } else {
        if doc.lines.last().is_some_and(|l| !l.trim().is_empty()) {
            doc.lines.push(String::new());
        }
        doc.lines.extend(new);
    }
    doc.text()
}

pub fn check_waves(w: &WaveSet, types: &[String]) -> Vec<Problem> {
    let mut out = Vec::new();
    let at = "waves";
    if !mode_ok(&w.mode) {
        out.push(problem(at, "mode", Msg::new("creatures.check.modeId", "A mode id is small letters, digits and _ (starting with a letter), 24 at most.").en(), true));
    }
    let flee_ok = |f: &Option<String>| f.as_deref().is_none_or(|f| f == "never" || f == "own");
    if !flee_ok(&w.flee) || w.rows.iter().any(|r| !flee_ok(&r.flee)) {
        out.push(problem(at, "flee", Msg::new("creatures.check.flee", "Flee when badly hurt is \"never\" or \"own\".").en(), true));
    }
    let known = |t: &str| types.iter().any(|x| x.eq_ignore_ascii_case(t));
    if !w.boss.is_empty() && !known(&w.boss) {
        out.push(problem(at, "boss", Msg::new("creatures.check.noSuchBoss", "There's no creature type called {{name}}.").arg("name", &w.boss).en(), true));
    }
    if w.rows.is_empty() {
        out.push(problem(at, "rows", Msg::new("creatures.check.addWave", "Add at least one wave.").en(), true));
    }
    if w.rows.len() > 100 {
        out.push(problem(at, "rows", Msg::new("creatures.check.waveLines", "100 lines at most.").en(), true));
    }
    let mut rows = w.rows.clone();
    rows.sort_by_key(|r| r.from);
    for (i, r) in rows.iter().enumerate() {
        // one message per kind of label ("Wave 3 and after", "Wave 3", "Waves 3-5")
        let label = |after: Msg, one: Msg, range: Msg| {
            let m = match r.to {
                None => after,
                Some(t) if t == r.from => one,
                Some(t) => range.arg("to", t),
            };
            m.arg("from", r.from)
        };
        if r.from == 0 || r.from > 1000 || r.to.is_some_and(|t| t < r.from || t > 1000) {
            out.push(problem(at, "rows", label(
                    Msg::new("creatures.check.waveOrderAfter", "Wave {{from}} and after: waves are numbered from 1, and the last can't come before the first."),
                    Msg::new("creatures.check.waveOrderOne", "Wave {{from}}: waves are numbered from 1, and the last can't come before the first."),
                    Msg::new("creatures.check.waveOrderRange", "Waves {{from}}-{{to}}: waves are numbered from 1, and the last can't come before the first."),
                )
                .en(), true));
        }
        if let Some(next) = rows.get(i + 1) {
            if r.to.is_none_or(|t| t >= next.from) {
                out.push(problem(at, "rows", label(
                        Msg::new("creatures.check.waveOverlapAfter", "Wave {{from}} and after overlaps the line for wave {{next}}."),
                        Msg::new("creatures.check.waveOverlapOne", "Wave {{from}} overlaps the line for wave {{next}}."),
                        Msg::new("creatures.check.waveOverlapRange", "Waves {{from}}-{{to}} overlap the line for wave {{next}}."),
                    )
                    .arg("next", next.from)
                    .en(), true));
            }
        }
        if r.mix.iter().all(|(_, n)| *n == 0) {
            out.push(problem(at, "rows", label(
                    Msg::new("creatures.check.waveNoWeightAfter", "Wave {{from}} and after: give at least one type a weight."),
                    Msg::new("creatures.check.waveNoWeightOne", "Wave {{from}}: give at least one type a weight."),
                    Msg::new("creatures.check.waveNoWeightRange", "Waves {{from}}-{{to}}: give at least one type a weight."),
                )
                .en(), true));
        }
        for (t, n) in &r.mix {
            if !known(t) && *n > 0 {
                out.push(problem(at, "rows", label(
                        Msg::new("creatures.check.waveNoTypeAfter", "Wave {{from}} and after: there's no creature type called {{name}}."),
                        Msg::new("creatures.check.waveNoTypeOne", "Wave {{from}}: there's no creature type called {{name}}."),
                        Msg::new("creatures.check.waveNoTypeRange", "Waves {{from}}-{{to}}: there's no creature type called {{name}}."),
                    )
                    .arg("name", t)
                    .en(), true));
            }
            if *n > 1000 {
                out.push(problem(at, "rows", label(
                        Msg::new("creatures.check.waveWeightAfter", "Wave {{from}} and after: weights go up to 1000."),
                        Msg::new("creatures.check.waveWeightOne", "Wave {{from}}: weights go up to 1000."),
                        Msg::new("creatures.check.waveWeightRange", "Waves {{from}}-{{to}}: weights go up to 1000."),
                    )
                    .en(), true));
            }
        }
    }
    if rows.first().is_some_and(|r| r.from > 1) {
        out.push(problem(at, "rows", Msg::new("creatures.check.noWaveOne", "There's no line for wave 1: the mode's own mix plays until the first line.").en(), false));
    }
    if !(0.1..=10.0).contains(&w.count_scale) || !(0.1..=10.0).contains(&w.hp_scale) {
        out.push(problem(at, "count_scale", Msg::new("creatures.check.scales", "Keep the scales between 0.1 and 10.").en(), true));
    }
    out
}

// ---- models and sounds in the game's folders ------------------------------------------------

/// The folders the game reads, in its order (its own, its downloads, CS for CZ, Half-Life).
pub fn search_dirs(hl: &Path, game: &str) -> Vec<(String, PathBuf)> {
    let mut names = vec![game.to_string(), format!("{game}_downloads")];
    if game != "cstrike" {
        names.push("cstrike".into());
        names.push("cstrike_downloads".into());
    }
    names.push("valve".into());
    names.into_iter().map(|n| (n.clone(), hl.join(n))).filter(|(_, d)| d.is_dir()).collect()
}

pub fn imported_models(app: &Path) -> Vec<String> {
    let v: Value = std::fs::read(app.join("tools").join("imported_models.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({}));
    v["files"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(|s| s.to_lowercase())).collect()
}

/// Who has a file: everyone with the game, most players (Half-Life's own), or only those who
/// download it from the server.
pub fn availability(folder: &str, rel: &str, imported: &[String]) -> (&'static str, Msg) {
    if folder == "valve" {
        return ("hl", Msg::new("tools.creatures.fileHalfLife", "Half-Life's own file: most players have it (Steam's shared files); anyone without it sees an error model. It's never offered for download."));
    }
    let low = rel.to_lowercase();
    let parts: Vec<&str> = low.split('/').collect();
    // the game's own: models/<file>.mdl, and its own player models; anything in another
    // folder under models/ came with a map or an add-on
    const STOCK_PLAYERS: &[&str] = &["arctic", "gign", "gsg9", "guerilla", "leet", "sas", "terror", "urban", "vip", "spetsnaz", "militia"];
    let stock_place = parts.len() == 2 || (parts.len() == 4 && parts[1] == "player" && STOCK_PLAYERS.contains(&parts[2]));
    if folder.ends_with("_downloads") || imported.contains(&format!("{folder}/{low}")) || !stock_place {
        return ("custom", custom_file_note());
    }
    ("game", stock_file_note())
}

/// A file players get from your server (or see an error model).
pub fn custom_file_note() -> Msg {
    Msg::new("tools.creatures.fileCustom", "Not one of the game's own files: players get it from your server when they join (downloads on, or FastDL), or see an error model.")
}

/// A file every copy of the game has.
pub fn stock_file_note() -> Msg {
    Msg::new("tools.creatures.fileStock", "Comes with the game: everyone has it.")
}

/// Where a model or sound is (the first folder that has it), or None.
pub fn find_in(dirs: &[(String, PathBuf)], rel: &str) -> Option<(String, PathBuf)> {
    let f = crate::mapcopy::Finder::default();
    dirs.iter().find_map(|(n, d)| f.find(d, rel).map(|p| (n.clone(), p)))
}

/// Each model candidate of a type: where it is and who has it; and which one the game picks.
pub fn model_report(hl: &Path, game: &str, app: &Path, models: &str) -> Value {
    let dirs = search_dirs(hl, game);
    let imported = imported_models(app);
    let mut picked: Option<usize> = None;
    let list: Vec<Value> = models
        .split_whitespace()
        .enumerate()
        .map(|(i, m)| {
            if !safe_model(m) {
                return json!({"path": m, "found": false, "kind": "bad", "note": crate::i18n::Msg::new("tools.creatures.notAModelPath", "Not a model path.").en()});
            }
            match find_in(&dirs, m) {
                Some((folder, _)) => {
                    picked.get_or_insert(i);
                    let (kind, note) = availability(&folder, m, &imported);
                    json!({"path": m, "found": true, "folder": folder, "kind": kind, "note": note.en()})
                }
                None => json!({"path": m, "found": false, "kind": "missing", "note": crate::i18n::Msg::new("tools.creatures.notInYourGamesFolders", "Not in your game's folders.").en()}),
            }
        })
        .collect();
    json!({"candidates": list, "picked": picked, "standIn": picked.is_some_and(|p| p > 0)})
}

/// Sounds: "a b | c" picks the first group with a file there; which group, and what's missing.
pub fn sound_report(hl: &Path, game: &str, list: &str) -> Value {
    let dirs = search_dirs(hl, game);
    let mut used: Option<usize> = None;
    let groups: Vec<Value> = list
        .split('|')
        .enumerate()
        .map(|(gi, g)| {
            let files: Vec<Value> = g
                .split_whitespace()
                .map(|f| {
                    let found = safe_sound(f) && find_in(&dirs, &format!("sound/{f}")).is_some();
                    if found && used.is_none() {
                        used = Some(gi);
                    }
                    json!({"file": f, "found": found})
                })
                .collect();
            json!({"files": files})
        })
        .collect();
    json!({"groups": groups, "used": used})
}

const MAX_LIST: usize = 4000;
/// At most this many model files are looked at (a game with years of server downloads).
const MAX_WALK: usize = 50_000;

/// One model file the game can load: its folder ("cstrike", "cstrike_downloads"...), its game path
/// as the file is named (`models/custom/v_gun.mdl`) and where it is.
pub struct ModelFile {
    pub folder: String,
    pub rel: String,
    pub path: PathBuf,
}

/// Every model in the game's folders (models/ and up to three folders under it), the first folder's
/// when two have one, without a model's texture and sequence files (`xT.mdl`, `x01.mdl`), sorted by
/// path. Nothing is cut before the sort: a list cut while walking loses whatever comes late.
pub fn model_files(hl: &Path, game: &str) -> Vec<ModelFile> {
    model_files_capped(hl, game, MAX_WALK)
}

fn model_files_capped(hl: &Path, game: &str, cap: usize) -> Vec<ModelFile> {
    let mut out: Vec<ModelFile> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    'folders: for (folder, dir) in search_dirs(hl, game) {
        // (models/ itself in any letter case)
        let top = std::fs::read_dir(&dir).into_iter().flatten().flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("models") && e.path().is_dir()).map(|e| e.path());
        let Some(top) = top else { continue };
        let mut stack = vec![(top, "models".to_string(), 0)];
        while let Some((d, rel, depth)) = stack.pop() {
            let entries: Vec<(String, PathBuf, bool)> = std::fs::read_dir(&d)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| (e.file_name().to_string_lossy().to_string(), e.path(), e.file_type().map(|t| t.is_dir()).unwrap_or(false)))
                .collect();
            let names: std::collections::HashSet<String> = entries.iter().filter(|e| !e.2).map(|e| e.0.to_lowercase()).collect();
            for (name, path, is_dir) in entries {
                if !crate::content::safe_part(&name) || name.contains(' ') {
                    continue;
                }
                if is_dir {
                    if depth < 3 {
                        stack.push((path, format!("{rel}/{name}"), depth + 1));
                    }
                    continue;
                }
                let low = name.to_lowercase();
                let Some(stem) = low.strip_suffix(".mdl") else { continue };
                // the texture/animation parts of another model
                if stem.ends_with('t') && names.contains(&format!("{}.mdl", &stem[..stem.len() - 1])) {
                    continue;
                }
                if stem.len() > 2 && stem[stem.len() - 2..].bytes().all(|c| c.is_ascii_digit()) && names.contains(&format!("{}.mdl", &stem[..stem.len() - 2])) {
                    continue;
                }
                let r = format!("{rel}/{name}");
                if !safe_model(&r) || !seen.insert(r.to_lowercase()) {
                    continue; // the game uses the first folder's
                }
                out.push(ModelFile { folder: folder.clone(), rel: r, path });
                if out.len() >= cap {
                    break 'folders;
                }
            }
        }
    }
    out.sort_by(|a, b| a.rel.to_lowercase().cmp(&b.rel.to_lowercase()));
    out
}

/// Models a creature could use (no weapon models), with who has each.
pub fn list_models(hl: &Path, game: &str, app: &Path) -> Vec<Value> {
    let imported = imported_models(app);
    let mut files: Vec<ModelFile> = model_files(hl, game).into_iter().filter(|m| {
        let file = m.rel.rsplit('/').next().unwrap_or("").to_lowercase();
        !["v_", "p_", "w_"].iter().any(|p| file.starts_with(p))
    }).collect();
    // (too many: the game's own folders' before the downloads folders')
    if files.len() > MAX_LIST {
        files.sort_by_key(|m| m.folder.ends_with("_downloads"));
        files.truncate(MAX_LIST);
        files.sort_by(|a, b| a.rel.to_lowercase().cmp(&b.rel.to_lowercase()));
    }
    files
        .into_iter()
        .map(|m| {
            let (kind, note) = availability(&m.folder, &m.rel, &imported);
            let low = m.rel.to_lowercase();
            let file = low.rsplit('/').next().unwrap_or("");
            let group = if low.starts_with("models/player/") {
                "Player models"
            } else if file.contains("hostage") || file.contains("scientist") {
                "People"
            } else {
                "Creatures and props"
            };
            // (the note with its key here: a long list is past what the reply middleware reads)
            let mut v = json!({"path": m.rel, "folder": m.folder, "kind": kind, "group": group, "size": std::fs::metadata(&m.path).map(|x| x.len()).unwrap_or(0)});
            note.put(&mut v, "note");
            v
        })
        .collect()
}

/// Sounds under sound/ (relative to it), the game's folders in order.
pub fn list_sounds(hl: &Path, game: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (folder, dir) in search_dirs(hl, game) {
        let mut stack = vec![(dir.join("sound"), String::new(), 0)];
        while let Some((d, rel, depth)) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !crate::content::safe_part(&name) || name.contains(' ') {
                    continue;
                }
                let r = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    if depth < 3 {
                        stack.push((e.path(), r, depth + 1));
                    }
                } else if safe_sound(&r) && seen.insert(r.to_lowercase()) {
                    out.push(json!({"file": r, "folder": folder}));
                    if out.len() >= MAX_LIST {
                        return out;
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a["file"].as_str().unwrap_or("").cmp(b["file"].as_str().unwrap_or("")));
    out
}

// GoldSrc activities (activity.h) the fork looks for, in its order (roost: a flier hanging from
// its ceiling plays the model's IDLE: stukabat.mdl's idles are its hanging fidgets)
const ACTS: [[i32; 3]; 7] = [[1, 1, 1], [3, 4, 1], [4, 3, 1], [30, 31, 28], [26, 27, 71], [36, 38, 37], [1, 1, 1]];
/// a ranged attacker spits: its range attack before any melee one
const RANGED_ACTS: [i32; 3] = [28, 29, 30];
const PLAYER_NAMES: [&str; 7] = ["idle1", "walk", "run", "ref_shoot_knife", "gutshot", "death1", "idle1"];

/// The sequences in a model and which one the game would play for idle, walk, run, attack,
/// flinch, death and roost (SetAnim: the type's name, else by activity, else player-model names).
pub fn sequences(path: &Path, anims: &[String; 7], ranged: bool) -> Result<Value, String> {
    let bytes = crate::goldsrc::read_capped(path, "model file", crate::goldsrc::mdl::MAX_MDL).map_err(|e| e.to_string())?;
    let m = crate::goldsrc::mdl::Model::parse(bytes).map_err(|e| e.to_string())?;
    let find_name = |n: &str| m.sequences.iter().position(|s| s.name.eq_ignore_ascii_case(n));
    let picks: Vec<Value> = (0..ANIMS.len())
        .map(|i| {
            let by_name = (!anims[i].is_empty()).then(|| find_name(&anims[i])).flatten();
            let (seq, how) = match by_name {
                Some(s) => (Some(s), "name"),
                None => match (if i == 3 && ranged { &RANGED_ACTS } else { &ACTS[i] }).iter().find_map(|a| m.sequences.iter().position(|s| s.activity == *a)) {
                    Some(s) => (Some(s), "activity"),
                    None => (find_name(PLAYER_NAMES[i]), "player"),
                },
            };
            json!({"seq": seq, "how": if seq.is_some() { how } else { "none" }, "missing": !anims[i].is_empty() && by_name.is_none()})
        })
        .collect();
    let seqs: Vec<Value> = m.sequences.iter().enumerate().map(|(i, s)| json!({"index": i, "name": s.name, "activity": s.activity, "fps": s.fps, "frames": s.frames})).collect();
    // (ResolveAnims: no run of its own when run comes out as the walk; the game plays the walk faster)
    let no_run = picks[2]["seq"].is_null() || picks[2]["seq"] == picks[1]["seq"];
    Ok(json!({"sequences": seqs, "picks": picks, "noRun": no_run}))
}

// ---- the files on disk ----------------------------------------------------------------------

#[derive(Clone)]
pub struct Files {
    pub hl: PathBuf,
    pub game: String,
    pub dir: PathBuf,
    pub app: PathBuf,
    pub label: String,
}

impl Files {
    fn ini(&self) -> PathBuf {
        self.dir.join(FILE_REL)
    }
    fn waves(&self) -> PathBuf {
        self.dir.join(WAVES_REL)
    }
}

fn read_text(p: &Path) -> Result<Option<String>, String> {
    match std::fs::metadata(p) {
        Err(_) => Ok(None),
        Ok(m) if m.len() > MAX_FILE => Err(Msg::new("tools.people.fileTooBig", "{{file}} is too big to be a settings file.").arg("file", p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).en()),
        Ok(_) => crate::sys::read_game_text(p).map(Some).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntRead", "Couldn't read {{path}}: {{reason}}").arg("path", &p.display()).arg("reason", &e).en()),
    }
}

/// Writes a file whole, through the safety net (History, Undo).
fn put(path: &Path, text: &str, reason: &str) -> Result<(), String> {
    let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    crate::safety::before(TOOL, reason, path);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntSave", "Couldn't save {{file}}: {{reason}}").arg("file", &file).arg("reason", &e).en())?;
    }
    crate::sys::make_writable(path);
    crate::sys::write_game_text_atomic(path, text).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => Msg::new("tools.classes.notAllowed", "Loner-Strike isn't allowed to change {{file}}.").arg("file", &file).en(),
        _ => Msg::new("tools.creatures.couldntSave", "Couldn't save {{file}}: {{reason}}").arg("file", &file).arg("reason", &e).en(),
    })
}

fn limits() -> Value {
    json!({
        "ranges": RANGES.iter().map(|(k, lo, hi)| json!({"key": k, "min": lo, "max": hi})).collect::<Vec<_>>(),
        "categories": CATEGORIES, "behaviours": BEHAVIOURS, "attacks": ATTACKS, "targets": TARGETS,
        "maxTypes": MAX_TYPES, "maxDisplay": MAX_DISPLAY, "maxName": MAX_NAME,
    })
}

pub fn status(f: &Files) -> Result<Value, String> {
    let text = read_text(&f.ini())?;
    // the player's own sections; community items' blocks are listed apart, read only
    let (user, _) = super::creaturepack::split_blocks(text.as_deref().unwrap_or(""));
    let installed = installed_list(text.as_deref().unwrap_or(""));
    let authors = if installed.is_empty() { HashMap::new() } else { library_authors() };
    let doc = Doc::parse(&user);
    let types = resolve(&doc);
    let plain: Vec<Creature> = types.iter().filter(|r| !r.skipped).map(|r| r.t.clone()).collect();
    let mut problems = check_with(&plain, installed.len());
    for r in types.iter().filter(|r| r.skipped) {
        problems.push(problem(&r.t.name, "", Msg::new("creatures.check.pastMax", "{{name}} is past the game's {{max}} types: the game skips it.").arg("name", &r.t.name).arg("max", MAX_TYPES).en(), false));
    }
    Ok(json!({
        "game": f.label,
        // (its translated display: the English above stays what drafts compare)
        "game_key": super::label_key(&f.label).0,
        "game_args": super::label_key(&f.label).1,
        // a server on this computer (its own folder) rather than the player's own game
        "server": f.label.starts_with("the server"),
        "file": FILE_REL,
        "exists": text.is_some(),
        "types": types.iter().map(|r| {
            let mut v = serde_json::to_value(r).unwrap_or(Value::Null);
            v["summary"] = json!(summary(&r.t));
            v
        }).collect::<Vec<_>>(),
        "templates": builtins(),
        // installed with community items: read only here (remix one to change it)
        "installed": installed.iter().map(|(t, from)| with_label(json!({"name": t.name, "display": t.display, "base": t.base, "model": t.model, "category": t.category, "from": from, "summary": summary(t), "type": t}), &t.name, from, &authors, &index_maker)).collect::<Vec<_>>(),
        "problems": problems,
        "limits": limits(),
        "placed": placed(),
    }))
}

/// The types community items installed (their marked blocks in creatures.ini), each as the game
/// reads it (its base filled in), with the packages that bring it. A type two items share is
/// listed once.
pub fn installed_list(text: &str) -> Vec<(Creature, Vec<String>)> {
    let (_, blocks) = super::creaturepack::split_blocks(text);
    let mut out: Vec<(Creature, Vec<String>)> = Vec::new();
    for b in &blocks {
        let read = resolve(&Doc::parse(&b.body));
        for name in &b.types {
            let n = name.to_ascii_lowercase();
            if let Some(e) = out.iter_mut().find(|(t, _)| t.name == n) {
                if !e.1.contains(&b.id) {
                    e.1.push(b.id.clone());
                }
                continue;
            }
            if let Some(r) = read.iter().find(|r| r.t.name.eq_ignore_ascii_case(&n)) {
                out.push((r.t.clone(), vec![b.id.clone()]));
            }
        }
    }
    out
}

/// Creatures a mapper places in the map editor instead of a mode spawning them in waves: the
/// `ls_barnacle` entity and the types that don't move (turrets, placed as `ls_creature`), with
/// their map settings from lonerstrike.fgd.
pub fn placed() -> Vec<Value> {
    let classes = crate::editor::fgd::parse(&crate::editor::fgd::shipped()).unwrap_or_default();
    let keys_of = |class: &str, skip: &[&str]| -> Vec<Value> {
        classes
            .iter()
            .find(|c| c.name == class)
            .map(|c| c.keys.iter().filter(|k| !skip.contains(&k.name.as_str())).map(|k| json!(k)).collect())
            .unwrap_or_default()
    };
    let mut out = vec![json!({
        "id": "ls_barnacle",
        "entity": "ls_barnacle",
        "type": "",
        "title": "Barnacle",
        "model": "models/barnacle.mdl",
        "about": "Hangs under a ceiling with its tongue down to the floor. A player who walks into the tongue is hauled up and bitten until someone shoots it. It comes back every round.",
        "how": "Map editor: Gameplay > Components > Creatures > Barnacle, or an ls_barnacle entity. Place it right under the ceiling.",
        "keys": keys_of("ls_barnacle", &[]),
    })];
    for t in builtins().into_iter().filter(|t| !t.moves) {
        out.push(json!({
            "id": format!("ls_creature:{}", t.name),
            "entity": "ls_creature",
            "type": t.name,
            "title": t.display,
            "model": t.model,
            "about": summary(&t),
            "how": format!("Map editor: Gameplay > Components > Creatures > Creature with Type \"{}\", or an ls_creature entity with type {}. Empty settings use the type's own (edit the type above).", t.display, t.name),
            "keys": keys_of("ls_creature", &["type", "behaviour", "path", "radius", "speed"]),
        }));
    }
    out
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct SaveReq {
    pub types: Vec<Creature>,
}

/// Saves the types; Ok(false) when nothing changed.
pub fn save(f: &Files, req: &SaveReq) -> Result<bool, String> {
    let errors: Vec<Problem> = check(&req.types).into_iter().filter(|p| p.error).collect();
    if let Some(first) = errors.first() {
        // (the check's own words as {{text}}: translated as a message of their own; 1.2)
        let more = errors.len() - 1;
        return Err(match (first.at.is_empty(), more) {
            (true, 0) => crate::i18n::Msg::new("tools.creatures.notSaved", "Not saved: {{text}}").arg("text", &first.text).en(),
            (false, 0) => crate::i18n::Msg::new("tools.creatures.notSavedType", "Not saved ({{name}}): {{text}}").arg("name", &first.at).arg("text", &first.text).en(),
            (true, _) => crate::i18n::Msg::plural("tools.creatures.notSavedMore", "Not saved: {{text}} (and {{count}} more to fix)", "Not saved: {{text}} (and {{count}} more to fix)").arg("text", &first.text).count(more).en(),
            (false, _) => crate::i18n::Msg::plural("tools.creatures.notSavedTypeMore", "Not saved ({{name}}): {{text}} (and {{count}} more to fix)", "Not saved ({{name}}): {{text}} (and {{count}} more to fix)").arg("name", &first.at).arg("text", &first.text).count(more).en(),
        });
    }
    let old = read_text(&f.ini())?.unwrap_or_default();
    // (community items' blocks aren't the player's: set aside, written back as they were)
    let (user, blocks) = super::creaturepack::split_blocks(&old);
    let installed = installed_list(&old).len();
    if let Some(p) = check_with(&req.types, installed).into_iter().find(|p| p.error && p.at.is_empty()) {
        return Err(crate::i18n::Msg::new("tools.creatures.notSaved", "Not saved: {{text}}").arg("text", &p.text).en());
    }
    let mut new = write(&user, &req.types)?;
    if old.is_empty() && !new.is_empty() {
        new = format!("; creatures.ini: creature types for the game (docs/CREATURES.md). Made in Tools > Creature Studio; edit freely.\n; A [type] adds a type or changes a built-in one (zombie runner brute spitter hound turret boss) by name.\n\n{new}");
    }
    let new = super::creaturepack::join_blocks(&new, &blocks);
    if new == old {
        return Ok(false);
    }
    put(&f.ini(), &new, &Msg::new("tools.creatures.history.saved", "Saved creature types").en())?;
    Ok(true)
}

pub fn waves_status(f: &Files) -> Result<Value, String> {
    let text = read_text(&f.waves())?;
    let sets = parse_waves(text.as_deref().unwrap_or(""));
    let types = wave_type_names(f)?;
    Ok(json!({"file": WAVES_REL, "exists": text.is_some(), "sets": sets, "defaults": {"laststand": laststand_default()}, "types": types,
              "modes": [{"id": "laststand", "name": "Last Stand", "reads": true, "note": crate::i18n::Msg::new("tools.creatures.lastStandReadsLaststand", "Last Stand reads [laststand] at map start (types it names are loaded for that map).").en()}]}))
}

/// The types a wave can name: the game's and creatures.ini's (and the round table's, all built in).
fn wave_type_names(f: &Files) -> Result<Vec<String>, String> {
    let text = read_text(&f.ini())?.unwrap_or_default();
    let mut types: Vec<String> = resolve(&Doc::parse(&text)).into_iter().filter(|r| !r.skipped).map(|r| r.t.name).collect();
    // (community items' types too: installed ones a mode's waves may use)
    for (t, _) in installed_list(&text) {
        if !types.contains(&t.name) {
            types.push(t.name);
        }
    }
    for t in planned_types() {
        if !types.iter().any(|x| x.eq_ignore_ascii_case(t)) {
            types.push(t.to_string());
        }
    }
    Ok(types)
}

pub fn save_waves(f: &Files, w: &WaveSet) -> Result<bool, String> {
    let types = wave_type_names(f)?;
    let errors: Vec<Problem> = check_waves(w, &types).into_iter().filter(|p| p.error).collect();
    if let Some(first) = errors.first() {
        return Err(crate::i18n::Msg::new("tools.creatures.notSaved", "Not saved: {{text}}").arg("text", &first.text).en());
    }
    let old = read_text(&f.waves())?.unwrap_or_default();
    let new = write_waves(&old, w);
    if new == old {
        return Ok(false);
    }
    put(&f.waves(), &new, &waves_msg(&w.mode, Msg::new("tools.creatures.history.savedLastStandWaves", "Saved Last Stand's waves"), Msg::new("tools.creatures.history.savedWaves", "Saved {{mode}}'s waves")).en())?;
    Ok(true)
}

/// A mode's name for people ("Last Stand"), else its id.
/// A message about a mode's waves: Last Stand's own wording, or the other with the mode's id
/// as {{mode}} (mode_name's "x's" made a message of each).
fn waves_msg(mode: &str, last_stand: Msg, other: Msg) -> Msg {
    if mode == "laststand" {
        last_stand
    } else {
        other.arg("mode", mode)
    }
}

pub fn mode_name(id: &str) -> String {
    match id {
        "laststand" => "Last Stand's".into(),
        _ => format!("{id}'s"),
    }
}

/// A waves.ini without the mode's section(s): everything else as it was.
pub fn drop_waves(old: &str, mode: &str) -> String {
    let mut doc = Doc::parse(old);
    let secs: Vec<(usize, usize)> = doc.sections().into_iter().filter(|(n, _, _)| n.eq_ignore_ascii_case(mode)).map(|(_, a, b)| (a, b)).collect();
    for (a, b) in secs.iter().rev() {
        // (notes and blank lines at the end of the section lead into what follows: they stay)
        let mut end = *b;
        while end > a + 1 && !matches!(classify(&doc.lines[end - 1]), Line::Key { .. }) {
            end -= 1;
        }
        doc.lines.drain(*a..end);
    }
    doc.text()
}

/// "Reset to the mode's own": its section goes, so the mode plays its built-in round table.
pub fn reset_waves(f: &Files, mode: &str) -> Result<bool, String> {
    if !mode_ok(mode) {
        return Err(crate::i18n::Msg::new("tools.creatures.thatIsntAModeId", "That isn't a mode id.").en().into());
    }
    let Some(old) = read_text(&f.waves())? else { return Ok(false) };
    let new = drop_waves(&old, mode);
    if new == old {
        return Ok(false);
    }
    put(&f.waves(), &new, &waves_msg(mode, Msg::new("tools.creatures.history.resetLastStandWaves", "Reset Last Stand's waves"), Msg::new("tools.creatures.history.resetWaves", "Reset {{mode}}'s waves")).en())?;
    Ok(true)
}

// ---- live: the player's own running game ----------------------------------------------------

/// The console's answer with the game's padding gone.
fn reply_text(r: &str) -> String {
    r.replace('\0', "").lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n")
}

fn live_error(e: crate::rcon::RconError) -> String {
    match e {
        crate::rcon::RconError::Offline => Msg::new("tools.classes.notRunning", "Your game isn't running a map. Start one (Play), then try again.").en(),
        crate::rcon::RconError::BadPassword => Msg::new("tools.classes.badPassword", "The game didn't let Loner-Strike in (the console password changed). Restart the map and try again.").en(),
        crate::rcon::RconError::Refused => Msg::new("admins.thatHasCharactersTheGames", "That has characters the game's console can't take.").en(),
    }
}

fn no_creatures(reply: &str) -> bool {
    reply.contains("Unknown command") || reply.trim().is_empty()
}

/// The running game has no creatures (no bot brain), as the panel gets it.
fn no_fork() -> String {
    Msg::new("tools.creatures.noBrain", "The running game doesn't have creatures: they come with Loner-Strike's bot brain (its own game DLL). Turn the brain on, restart the map, and try again.").en()
}

/// `ls_creature reload`: the running game reads creatures.ini again.
pub fn reload(g: &crate::game::Game) -> Result<Value, String> {
    let r = reply_text(&g.rcon.send("ls_creature reload").map_err(live_error)?);
    if no_creatures(&r) {
        return Err(no_fork());
    }
    Ok(json!({"ok": true, "reply": r, "message": crate::i18n::Msg::new("tools.creatures.theGameReadYourCreature", "The game read your creature types again. New models, new sounds and turning Projectile on wait for the next map.").en()}))
}

/// The map the game is on, from `status`.
fn current_map(status: &str) -> Option<String> {
    status.lines().find_map(|l| {
        let t = l.trim();
        let rest = t.strip_prefix("map")?.trim_start().strip_prefix(':')?;
        let name = rest.split_whitespace().next()?;
        crate::maps::safe_arg(name).then(|| name.to_string())
    })
}

/// `GM aim x y z [yaw]` from gamemodes.sma's gm_aim (where the host is looking), if it has it.
fn parse_aim(reply: &str) -> Option<([f32; 3], f32)> {
    reply.lines().find_map(|l| {
        let rest = l.trim().strip_prefix("GM aim ")?;
        let n: Vec<f32> = rest.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if n.len() < 3 || n.iter().any(|v| !v.is_finite() || v.abs() > 8192.0) {
            return None;
        }
        Some(([n[0], n[1], n[2]], n.get(3).copied().unwrap_or(0.0)))
    })
}

/// A spawn on the map to put a test creature at (Terrorist spawns first: the mode's
/// enemies' side), as (where, facing).
fn spawn_point(g: &crate::game::Game, map: &str) -> Option<([f32; 3], f32)> {
    let m = crate::tools::mapinfo::locate(g, map)?;
    let lite = crate::tools::mapinfo::read_lite(&m.bsp, false).ok()?;
    for class in ["info_player_deathmatch", "info_player_start"] {
        if let Some(e) = lite.entities.iter().find(|e| e.classname() == class) {
            let o = e.origin()?;
            return Some((o, e.angles().map(|a| a[1]).unwrap_or(0.0)));
        }
    }
    None
}

#[derive(Debug, Deserialize)]
pub struct SpawnReq {
    #[serde(rename = "type")]
    pub kind: String,
    /// spawn it standing still (behaviour idle) to look at it
    #[serde(default)]
    pub calm: bool,
}

/// `ls_creature spawn <type> <x y z> [yaw]`: where the player looks if the game can say,
/// else at a spawn.
pub fn spawn(g: &crate::game::Game, req: &SpawnReq) -> Result<Value, String> {
    if name_problem(&req.kind).is_some() {
        return Err(crate::i18n::Msg::new("tools.creatures.thatIsntACreatureTypes", "That isn't a creature type's name.").en().into());
    }
    let aim = g.rcon.send("gm_aim").ok().and_then(|r| parse_aim(&r));
    // looking: put where the player looks (else at a Terrorist spawn)
    let (at, yaw, looking) = match aim {
        Some((o, yaw)) => (o, yaw + 180.0, true),
        None => {
            let st = g.rcon.send("status").map_err(live_error)?;
            let map = current_map(&st).ok_or_else(|| crate::i18n::Msg::new("tools.creatures.couldntTellWhichMap", "Couldn't tell which map the game is on.").en())?;
            let (o, yaw) = spawn_point(g, &map).ok_or_else(|| crate::i18n::Msg::new("tools.creatures.couldntFindSpawnPut", "Couldn't find a spawn on {{map}} to put it at.").arg("map", &map).en())?;
            (o, yaw, false)
        }
    };
    let mut line = format!("ls_creature spawn {} {} {} {} {}", req.kind, fmt_num(at[0]), fmt_num(at[1]), fmt_num(at[2]), fmt_num(yaw.rem_euclid(360.0)));
    if req.calm {
        line.push_str(" behaviour=idle");
    }
    let r = reply_text(&g.rcon.send(&line).map_err(live_error)?);
    if no_creatures(&r) {
        return Err(no_fork());
    }
    if not_loaded(&r) {
        // Last Stand is running when its cvar answers
        let lst = g.rcon.send("lst_waves").map(|x| reply_text(&x)).unwrap_or_default();
        return Err(not_loaded_text(&req.kind, lst.contains("\"lst_waves\" is")));
    }
    if r.contains("unknown type") {
        return Err(crate::i18n::Msg::new("tools.creatures.gameDoesntKnowSave", "The game doesn't know {{kind}} yet: save, then Apply to game first.").arg("kind", &req.kind).en());
    }
    if !r.contains("spawned") {
        return Err(if r.is_empty() { Msg::new("tools.creatures.gameSaidNothing", "The game didn't say whether it worked.").en() } else { Msg::new("tools.creatures.gameSaid", "The game said: {{reply}}").arg("reply", &r).en() });
    }
    Ok(json!({"ok": true, "reply": r, "at": at, "message": if looking { crate::i18n::Msg::new("tools.creatures.spawnedWhereLooking", "A {{kind}} is in the game where you're looking.") } else { crate::i18n::Msg::new("tools.creatures.spawnedAtSpawn", "A {{kind}} is in the game at a Terrorist spawn.") }.arg("kind", &req.kind).en()}))
}

/// The brain's answer for a type the map didn't load ("type 'x' wasn't precached when the map
/// loaded - add it to ls_creature_precache ...").
fn not_loaded(reply: &str) -> bool {
    ["wasn't precached", "isn't precached", "not precached"].iter().any(|w| reply.contains(w))
}

/// What to do about a type the map didn't load. Last Stand sets `ls_creature_precache` itself
/// as each map loads (the types its waves use), so there the type has to go in its waves;
/// elsewhere the cvar is the way.
fn not_loaded_text(kind: &str, last_stand: bool) -> String {
    if last_stand {
        Msg::new("tools.creatures.notLoadedLastStand", "{{kind}} wasn't loaded with this map, so it can't come in now. Last Stand loads the types its waves use: add {{kind}} to its waves (Waves tab), save, then change map.").arg("kind", kind).en()
    } else {
        Msg::new("tools.creatures.notLoaded", "{{kind}} wasn't loaded with this map, so it can't come in now. Set ls_creature_precache to all (or add {{kind}} to it), then change map.").arg("kind", kind).en()
    }
}

/// What the running game has: its types (and stand-ins) and the creatures alive.
pub fn live(g: &crate::game::Game) -> Value {
    match g.rcon.send("ls_creature types") {
        Err(e) => json!({"running": false, "message": live_error(e)}),
        Ok(r) => {
            let r = reply_text(&r);
            if no_creatures(&r) {
                return json!({"running": true, "creatures": false, "message": no_fork()});
            }
            let types: Vec<Value> = r
                .lines()
                .filter_map(|l| {
                    let name = l.split_whitespace().next()?;
                    (name_problem(name).is_none() || builtin(name).is_some() || super::creaturepack::is_shared_name(name)).then(|| json!({"name": name, "precached": !l.contains("(not precached)"), "standIn": l.contains("(stand-in)"), "flies": l.contains(" flies")}))
                })
                .collect();
            let list = g.rcon.send("ls_creature list").map(|x| reply_text(&x)).unwrap_or_default();
            let alive = list.lines().filter(|l| l.contains(" alive ")).count();
            json!({"running": true, "creatures": true, "types": types, "alive": alive})
        }
    }
}

// ---- names and "Used by" (shared creatures: the pickers, the editor's Checks) ----------------

/// Every section in creatures.ini with the community packages that brought it (empty: the
/// player's own). Installed types live in app-managed blocks (`; >>> from <package>` …
/// `; <<< end <package>`, tools/creaturepack.rs).
pub fn sections_with_source(text: &str) -> Vec<(String, Vec<String>)> {
    let (user, _) = super::creaturepack::split_blocks(text);
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for raw in user.lines() {
        if let Line::Section(n) = classify(raw) {
            let n = n.trim().to_ascii_lowercase();
            if !n.is_empty() && !out.iter().any(|(x, _)| *x == n) {
                out.push((n, vec![]));
            }
        }
    }
    for (t, from) in installed_list(text) {
        if !out.iter().any(|(x, _)| *x == t.name) {
            out.push((t.name, from));
        }
    }
    out
}

/// A shared type's name for people: "<type> by <author>". The type's maker is the member in
/// its gb<id> namespace: a package that brought it names the author only when its verified
/// uploader is that member (a package may carry someone else's type unchanged); else the
/// community index's name for that member (`maker`), else "by member <id>". The stored name
/// stays the full one.
pub fn shown_name(name: &str, from: &[String], library: &HashMap<String, (String, i64)>, maker: &dyn Fn(i64) -> Option<String>) -> String {
    shown_label(name, from, library, maker).map_or_else(|| name.to_string(), |m| m.en())
}

/// shown_name as a message the panel can translate; None for a name that isn't a shared one
/// (shown as it is).
pub fn shown_label(name: &str, from: &[String], library: &HashMap<String, (String, i64)>, maker: &dyn Fn(i64) -> Option<String>) -> Option<Msg> {
    let (ns, t) = name.split_once('.')?;
    let by = Msg::new("tools.creatures.label.by", "{{name}} by {{author}}").arg("name", t);
    let Some(member) = ns.strip_prefix("gb").filter(|d| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit())).and_then(|d| d.parse::<i64>().ok()) else {
        return Some(by.arg("author", ns));
    };
    let own = from.iter().filter_map(|k| library.get(k)).find(|(a, owner)| *owner == member && !a.trim().is_empty()).map(|(a, _)| a.trim().to_string());
    Some(match own.or_else(|| maker(member).filter(|a| !a.trim().is_empty())) {
        Some(a) => by.arg("author", a),
        None => Msg::new("tools.creatures.label.byMember", "{{name}} by member {{member}}").arg("name", t).arg("member", member),
    })
}

/// `v` with its "label" (shown_label, with its key: "x by y" is too short for the reply
/// middleware to tell apart).
fn with_label(mut v: Value, name: &str, from: &[String], library: &HashMap<String, (String, i64)>, maker: &dyn Fn(i64) -> Option<String>) -> Value {
    match shown_label(name, from, library, maker) {
        Some(m) => m.put(&mut v, "label"),
        None => v["label"] = json!(name),
    }
    v
}

/// The community library by package key (what a block in creatures.ini is named by): its
/// author and verified uploader's member id.
fn library_authors() -> HashMap<String, (String, i64)> {
    super::communitylib::load_all(&super::communitylib::lib_dir()).into_iter().map(|i| (i.key(), (i.author, i.owner_id))).collect()
}

/// The community index's name for a member (who uploaded something listed).
fn index_maker(member: i64) -> Option<String> {
    super::community::index_cached().items.into_iter().find(|i| i.owner_id == member && !i.author.trim().is_empty()).map(|i| i.author)
}

/// What a creature type field can name: the built-in types, the user's own and the installed
/// ones (each with its package).
pub fn type_names(ini: &str) -> Value {
    type_names_with(ini, &library_authors(), &index_maker)
}

pub fn type_names_with(ini: &str, authors: &HashMap<String, (String, i64)>, maker: &dyn Fn(i64) -> Option<String>) -> Value {
    let built: Vec<String> = builtins().into_iter().map(|t| t.name).collect();
    let mut own: Vec<String> = Vec::new();
    let mut installed: Vec<Value> = Vec::new();
    for (n, from) in sections_with_source(ini) {
        if built.contains(&n) {
            continue;
        }
        if from.is_empty() {
            own.push(n);
        } else {
            installed.push(with_label(json!({"name": n, "from": from}), &n, &from, authors, maker));
        }
    }
    json!({"builtin": built, "planned": planned_types().filter(|t| builtin(t).is_none()).collect::<Vec<_>>(), "own": own, "installed": installed})
}

/// Every name a creature type field may hold in this game (built-in, the round table's types,
/// and every section of creatures.ini), lower case.
pub fn known_names(ini: &str) -> BTreeSet<String> {
    let mut k: BTreeSet<String> = builtins().into_iter().map(|t| t.name).collect();
    k.extend(planned_types().map(String::from));
    k.extend(sections_with_source(ini).into_iter().map(|(n, _)| n));
    k
}

/// Entity keys that name creature types: (class, key, a list of names).
pub const ENTITY_TYPE_KEYS: &[(&str, &str, bool)] = &[("ls_creature", "type", false), ("ls_wave_spawner", "types", true)];
/// Game Mode Studio params that name a creature type: (node type, param).
pub const NODE_TYPE_PARAMS: &[(&str, &str)] = &[("creature.spawn", "kind"), ("turret.setup", "type"), ("creature.for_each", "type"), ("creature.of_type", "type"), ("creature.nearest", "type")];

/// The creature types an entity names (lower case).
pub fn entity_types(class: &str, get: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut out = Vec::new();
    for (c, k, list) in ENTITY_TYPE_KEYS {
        if !class.eq_ignore_ascii_case(c) {
            continue;
        }
        // (ls_creature's type defaults to zombie: an empty key names nothing new)
        let v = get(k).unwrap_or_default();
        if *list {
            out.extend(v.split([' ', ',']).map(str::trim).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase));
        } else if !v.trim().is_empty() {
            out.push(v.trim().to_ascii_lowercase());
        }
    }
    out
}

/// The creature types a Studio graph names.
pub fn graph_types(g: &super::studio::graph::Graph) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for n in &g.nodes {
        for (kind, param) in NODE_TYPE_PARAMS {
            if n.kind == *kind {
                if let Some(v) = n.params.get(*param).and_then(|v| v.as_str()) {
                    if !v.trim().is_empty() {
                        out.insert(v.trim().to_ascii_lowercase());
                    }
                }
            }
        }
    }
    out
}

/// Editor Checks: a creature type no one has on this computer (not built in, not in
/// creatures.ini). `ini`: None when the game isn't set up (nothing to compare with).
pub fn editor_issues(doc: &crate::editor::doc::MapDocument, ini: Option<&str>) -> Vec<crate::editor::checks::Issue> {
    use crate::editor::checks::{issue, Issue, Level};
    let Some(ini) = ini else { return vec![] };
    let known = known_names(ini);
    let mut out = Vec::new();
    for (id, e) in &doc.entities {
        let get = |k: &str| e.get(k).map(String::from);
        for t in entity_types(e.classname(), &get) {
            if !known.contains(&t) {
                out.push(Issue { entity: Some(id.0), ..issue(Level::Warning, "unknown-creature", Msg::new("tools.creatures.unknownType", "{{entity}} names the creature type \"{{type}}\", which this game doesn't have. Make it in the Creature Studio, or pick another.").arg("entity", e.classname()).arg("type", &t).en()) });
            }
        }
    }
    out
}

/// The game's creatures.ini for the editor's Checks (None: the game isn't set up).
pub fn game_ini(hl: Option<&Path>, game: &str) -> Option<String> {
    let dir = hl?.join(game);
    if !dir.is_dir() {
        return None;
    }
    Some(std::fs::read(dir.join(FILE_REL)).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default())
}

/// Something that uses a type: a map, a mode or a waves.ini section.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct User {
    pub kind: &'static str,
    pub name: String,
    pub id: String,
}

/// Which of the user's things use each type: maps (editor projects in the recent list and maps
/// the compiler made, by their entities), Studio modes (their graphs) and waves.ini sections. A
/// type used through another's `base =` counts too (a runner_x made from my_runner uses it).
pub fn used_by(ini: &str, waves: &str, maps: &[(String, Vec<String>)], modes: &[(String, String, BTreeSet<String>)]) -> BTreeMap<String, Vec<User>> {
    // base chains from the file (custom types only; built-ins have none worth listing)
    let doc = Doc::parse(ini);
    let bases: HashMap<String, String> = resolve(&doc).into_iter().map(|r| (r.t.name.to_ascii_lowercase(), r.t.base.to_ascii_lowercase())).collect();
    let chain = |t: &str| {
        let mut v = vec![t.to_string()];
        let mut cur = t.to_string();
        while let Some(b) = bases.get(&cur).filter(|b| !b.is_empty() && !v.contains(b)) {
            v.push(b.clone());
            cur = b.clone();
        }
        v
    };
    let mut out: BTreeMap<String, Vec<User>> = BTreeMap::new();
    let mut add = |t: &str, u: User| {
        for x in chain(t) {
            let list = out.entry(x).or_default();
            if !list.contains(&u) {
                list.push(u.clone());
            }
        }
    };
    for (name, types) in maps {
        for t in types {
            add(t, User { kind: "map", name: name.clone(), id: name.clone() });
        }
    }
    for (id, name, types) in modes {
        for t in types {
            add(t, User { kind: "mode", name: name.clone(), id: id.clone() });
        }
    }
    let mut sets = parse_waves(waves);
    // Last Stand with no [laststand] of its own plays its built-in round table (a new player's
    // game: waves.ini holds only its header until Creature Studio saves a set)
    if !sets.iter().any(|w| w.mode == "laststand") {
        sets.push(laststand_default());
    }
    for w in sets {
        let mut types: BTreeSet<String> = w.rows.iter().flat_map(|r| r.mix.iter().filter(|(_, n)| *n > 0).map(|(t, _)| t.clone())).collect();
        if !w.own_rounds && !w.boss.is_empty() && w.boss_every > 0 {
            types.insert(w.boss.to_ascii_lowercase());
        }
        // Last Stand keeping its own rounds: its hound packs, snark swarms and bosses
        if w.own_rounds && w.mode == "laststand" {
            types.extend(ROUND_EXTRAS.iter().map(|r| r.0.to_string()));
        }
        let name = if w.mode == "laststand" { "Last Stand's waves".to_string() } else { format!("{}'s waves", w.mode) };
        for t in types {
            add(&t, User { kind: "waves", name: name.clone(), id: w.mode.clone() });
        }
    }
    out
}

/// The user's maps and modes, read for `used_by` (editor projects in the recent list, maps the
/// compiler made that are in the game, Studio graphs). Bounded: 200 of each, 8 MB a file.
fn users_here(game_dir: &Path) -> (Vec<(String, Vec<String>)>, Vec<(String, String, BTreeSet<String>)>) {
    let mut maps: Vec<(String, Vec<String>)> = Vec::new();
    for p in super::editor::recent_projects().into_iter().take(200) {
        let Ok(text) = crate::caps::read_text(&p, "map project", 64 << 20) else { continue };
        let Ok(doc) = crate::editor::doc::MapDocument::from_json_no_pictures(&text) else { continue };
        let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let types: Vec<String> = doc.entities.values().flat_map(|e| entity_types(e.classname(), &|k| e.get(k).map(String::from))).collect();
        maps.push((name, types));
    }
    // maps the compiler made (made.json) that are in the game's maps folder
    let made: Value = std::fs::read(crate::localdata::dir("tools/compile").join("made.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({}));
    for m in made["maps"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).filter(|m| crate::maps::safe_arg(m)).take(200) {
        if maps.iter().any(|(n, _)| n.eq_ignore_ascii_case(m)) {
            continue;
        }
        let bsp = game_dir.join("maps").join(format!("{m}.bsp"));
        let Ok(lite) = crate::tools::mapinfo::read_lite(&bsp, false) else { continue };
        let types: Vec<String> = lite.entities.iter().flat_map(|e| entity_types(e.classname(), &|k| e.get(k).map(String::from))).collect();
        maps.push((m.to_string(), types));
    }
    let mut modes = Vec::new();
    if let Ok(rd) = std::fs::read_dir(super::studio::graphs_dir()) {
        for e in rd.flatten().take(200) {
            let p = e.path();
            if !p.to_string_lossy().ends_with(".json") {
                continue;
            }
            let Ok(text) = crate::caps::read_text(&p, "mode's graph", 2 << 20) else { continue };
            let Ok(g) = super::studio::graph::parse(&text) else { continue };
            let name = if g.mode.name.is_empty() { g.mode.id.clone() } else { g.mode.name.clone() };
            modes.push((g.mode.id.clone(), name, graph_types(&g)));
        }
    }
    (maps, modes)
}

// ---- routes ---------------------------------------------------------------------------------

fn answer(r: Result<Value, String>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => Json(json!({"error": e})).into_response(),
    }
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Response {
    answer(tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err(internal())))
}

fn target(st: &Shared) -> Result<(Arc<crate::game::Game>, Files), String> {
    let g = st.local_game().ok_or(NO_GAME)?;
    if g.remote.is_some() {
        return Err(crate::i18n::Msg::new("tools.creatures.thisServerIsOnAnother", "This server is on another computer: edit its creatures there.").en().into());
    }
    let label = if g.dedicated { super::server_label(g.port) } else if g.name == "czero" { "Condition Zero".into() } else { "Counter-Strike 1.6".into() };
    let f = Files { hl: g.hl.clone(), game: g.name.clone(), dir: g.dir.clone(), app: g.app.clone(), label };
    Ok((g, f))
}

async fn api_status(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || status(&f)).await,
        Err(e) => answer(Err(e)),
    }
}

#[derive(Deserialize)]
struct CheckReq {
    types: Vec<Creature>,
    /// the type to report models and sounds for
    #[serde(default)]
    look: Option<String>,
}

async fn api_check(State(st): State<Shared>, h: HeaderMap, Json(r): Json<CheckReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let f = target(&st).ok().map(|(_, f)| f);
    blocking(move || {
        let types: Vec<Creature> = r.types.into_iter().take(MAX_TYPES * 2).collect();
        let installed = f.as_ref().and_then(|f| read_text(&f.ini()).ok().flatten()).map(|t| installed_list(&t).len()).unwrap_or(0);
        let mut out = json!({"problems": check_with(&types, installed), "summaries": types.iter().map(|t| json!({"name": t.name, "summary": summary(t)})).collect::<Vec<_>>()});
        if let (Some(f), Some(t)) = (f, r.look.and_then(|n| types.iter().find(|t| t.name == n).cloned())) {
            out["models"] = model_report(&f.hl, &f.game, &f.app, &t.model);
            out["sounds"] = json!(t.snd.iter().map(|s| sound_report(&f.hl, &f.game, s)).collect::<Vec<_>>());
            // a projectile's sprite: a game without it fires the old way (hits at once)
            if t.projectile && t.attack == "ranged" {
                let sprite = if t.projectile_sprite.is_empty() { DEFAULT_SPRITE } else { t.projectile_sprite.as_str() };
                // (Half-Life's own sprites are mostly inside valve/pak0.pak: on Valve's list counts)
                let loose = safe_sprite(sprite).then(|| find_in(&search_dirs(&f.hl, &f.game), sprite)).flatten();
                let stock = safe_sprite(sprite) && super::doctor::is_stock(sprite, &f.game);
                out["sprite"] = json!({"path": sprite, "found": loose.is_some() || stock, "folder": loose.map(|x| x.0).or_else(|| stock.then(|| "valve".to_string()))});
            }
        }
        Ok(out)
    })
    .await
}

async fn api_save(State(st): State<Shared>, h: HeaderMap, Json(r): Json<SaveReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let changed = save(&f, &r)?;
        // (the message with its key here: the status can be past what the reply middleware reads)
        let mut v = json!({"ok": true, "changed": changed, "status": status(&f)?});
        let m = if changed { Msg::new("tools.creatures.savedApply", "Saved. Apply to game to use it in the running map.") } else { Msg::new("tools.classes.nothingChanged", "Nothing changed.") };
        m.put(&mut v, "message");
        Ok(v)
    })
    .await
}

async fn api_models(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || Ok(json!({"models": list_models(&f.hl, &f.game, &f.app)}))).await,
        Err(e) => answer(Err(e)),
    }
}

#[derive(Deserialize)]
struct ModelQ {
    /// the type's candidates ("models/zombie.mdl models/hostage.mdl")
    models: String,
    /// the type's anim_* names, comma separated (idle,walk,run,attack,flinch,die,roost)
    #[serde(default)]
    anims: String,
    /// a ranged attacker (its attack sequence is picked differently)
    #[serde(default)]
    ranged: bool,
}

async fn api_model(State(st): State<Shared>, Query(q): Query<ModelQ>) -> Response {
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        if q.models.len() > 400 {
            return Err(crate::i18n::Msg::new("tools.creatures.tooManyModels", "Too many models.").en().into());
        }
        let report = model_report(&f.hl, &f.game, &f.app, &q.models);
        let mut anims: [String; 7] = Default::default();
        for (i, a) in q.anims.split(',').take(ANIMS.len()).enumerate() {
            anims[i] = cut(a.trim(), MAX_ANIM);
        }
        let picked = report["picked"].as_u64().map(|i| i as usize);
        let picked_path = picked.map(|i| report["candidates"][i]["path"].as_str().unwrap_or("").to_string());
        let mut out = json!({"report": report});
        if let Some(path) = picked_path {
            if let Some((folder, file)) = find_in(&search_dirs(&f.hl, &f.game), &path) {
                out["model"] = json!({"folder": folder, "path": path});
                match sequences(&file, &anims, q.ranged) {
                    Ok(s) => {
                        out["sequences"] = s["sequences"].clone();
                        out["picks"] = s["picks"].clone();
                        out["noRun"] = s["noRun"].clone();
                    }
                    Err(e) => out["modelError"] = json!(e),
                }
            }
        }
        Ok(out)
    })
    .await
}

async fn api_sounds(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || Ok(json!({"sounds": list_sounds(&f.hl, &f.game)}))).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_live(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((g, _)) => blocking(move || Ok(live(&g))).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_reload(State(st): State<Shared>, h: HeaderMap) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match target(&st) {
        Ok((g, _)) => blocking(move || reload(&g)).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_spawn(State(st): State<Shared>, h: HeaderMap, Json(r): Json<SpawnReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match target(&st) {
        Ok((g, _)) => blocking(move || spawn(&g, &r)).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_waves(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || waves_status(&f)).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_waves_save(State(st): State<Shared>, h: HeaderMap, Json(w): Json<WaveSet>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let changed = save_waves(&f, &w)?;
        let mut v = json!({"ok": true, "changed": changed, "status": waves_status(&f)?});
        let m = if changed { waves_msg(&w.mode, Msg::new("tools.creatures.savedLastStandWaves", "Saved Last Stand's waves."), Msg::new("tools.creatures.savedWaves", "Saved {{mode}}'s waves.")) } else { Msg::new("tools.classes.nothingChanged", "Nothing changed.") };
        m.put(&mut v, "message");
        Ok(v)
    })
    .await
}

async fn api_names(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || Ok(type_names(&read_text(&f.ini())?.unwrap_or_default()))).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_used_by(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => {
            blocking(move || {
                let (maps, modes) = users_here(&f.dir);
                let ini = read_text(&f.ini())?.unwrap_or_default();
                let waves = read_text(&f.waves())?.unwrap_or_default();
                let mut users = used_by(&ini, &waves, &maps, &modes);
                // custom weapons whose behaviors spawn a type (Weapon Studio)
                for w in super::weapons::parse(&crate::sys::read_game_text(&f.dir.join(super::weapons::FILE_REL)).unwrap_or_default()) {
                    for t in super::weaponlayer::creature_types(&w.more) {
                        let u = User { kind: "weapon", name: if w.display.is_empty() { w.name.clone() } else { w.display.clone() }, id: w.name.clone() };
                        let list = users.entry(t).or_default();
                        if !list.contains(&u) {
                            list.push(u);
                        }
                    }
                }
                Ok(json!({"usedBy": users}))
            })
            .await
        }
        Err(e) => answer(Err(e)),
    }
}

#[derive(Deserialize)]
struct ResetReq {
    mode: String,
}

async fn api_waves_reset(State(st): State<Shared>, h: HeaderMap, Json(r): Json<ResetReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let changed = reset_waves(&f, &r.mode)?;
        let mut v = json!({"ok": true, "changed": changed, "status": waves_status(&f)?});
        let m = if changed {
            waves_msg(&r.mode, Msg::new("tools.creatures.backToLastStandWaves", "Back to Last Stand's own waves."), Msg::new("tools.creatures.backToWaves", "Back to {{mode}}'s own waves."))
        } else {
            waves_msg(&r.mode, Msg::new("tools.creatures.lastStandWavesOwn", "Last Stand's waves were already the mode's own."), Msg::new("tools.creatures.wavesOwn", "{{mode}}'s waves were already the mode's own."))
        };
        m.put(&mut v, "message");
        Ok(v)
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/creatures", get(api_status))
        .route("/api/tools/creatures/check", post(api_check))
        .route("/api/tools/creatures/save", post(api_save))
        .route("/api/tools/creatures/models", get(api_models))
        .route("/api/tools/creatures/model", get(api_model))
        .route("/api/tools/creatures/sounds", get(api_sounds))
        .route("/api/tools/creatures/live", get(api_live))
        .route("/api/tools/creatures/reload", post(api_reload))
        .route("/api/tools/creatures/spawn", post(api_spawn))
        .route("/api/tools/creatures/waves", get(api_waves))
        .route("/api/tools/creatures/waves/save", post(api_waves_save))
        .route("/api/tools/creatures/waves/reset", post(api_waves_reset))
        .route("/api/tools/creatures/names", get(api_names))
        .route("/api/tools/creatures/used-by", get(api_used_by))
}

/// `class:<name>` (only players of that class) or `!class:<name>` (all but them), as the brain reads it
fn is_class_hates(v: &str) -> bool {
    let name = v.strip_prefix('!').unwrap_or(v).strip_prefix("class:").unwrap_or("");
    !name.is_empty() && name.len() <= 24 && name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

#[cfg(test)]
mod tests {
    /// (player report, 2.0.1: "sometimes it won't detect the model") With more models than the
    /// list holds (years of server downloads), the walk stopped where it was and sent them
    /// unsorted: which models made it depended on the order folders were read in. Now the game's
    /// own folder comes before the downloads, and the list is always sorted.
    #[test]
    fn a_long_model_list_keeps_the_games_own_and_stays_sorted() {
        let hl = std::env::temp_dir().join(format!("ls-creatures-many-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&hl);
        std::fs::create_dir_all(hl.join("cstrike/models/zz")).unwrap();
        std::fs::create_dir_all(hl.join("cstrike_downloads/models/maps")).unwrap();
        for i in 0..MAX_LIST + 50 {
            std::fs::write(hl.join(format!("cstrike_downloads/models/maps/m{i:05}.mdl")), b"IDST").unwrap();
        }
        std::fs::write(hl.join("cstrike/models/zz/own.mdl"), b"IDST").unwrap();
        std::fs::write(hl.join("cstrike/models/aa_own.mdl"), b"IDST").unwrap();
        let list = list_models(&hl, "cstrike", &hl.join("app"));
        let paths: Vec<&str> = list.iter().map(|m| m["path"].as_str().unwrap()).collect();
        assert_eq!(paths.len(), MAX_LIST);
        assert!(paths.contains(&"models/zz/own.mdl") && paths.contains(&"models/aa_own.mdl"));
        assert!(paths.windows(2).all(|w| w[0].to_lowercase() <= w[1].to_lowercase()), "sorted");
        // every one of them is a model the game can load (the weapon list has them all)
        assert_eq!(model_files(&hl, "cstrike").len(), MAX_LIST + 52);
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn hates_takes_a_class() {
        let t = types_of("[a]\nhates = class:scout\n[b]\nhates = !Class:Tank_2\n[c]\nhates = class:bad-name\n[d]\nhates = class:\n");
        let h: Vec<&str> = t.iter().filter(|x| x.name.len() == 1).map(|x| x.hates.as_str()).collect();
        assert_eq!(h, ["class:scout", "!class:tank_2", "all", "all"]);
        assert!(super::is_class_hates("class:scout") && !super::is_class_hates("class:a b"));
    }

    #[test]
    fn placed_lists_the_barnacle_and_turrets_with_their_map_keys() {
        let p = super::placed();
        let barnacle = p.iter().find(|x| x["entity"] == "ls_barnacle").expect("barnacle");
        let keys: Vec<&str> = barnacle["keys"].as_array().unwrap().iter().map(|k| k["name"].as_str().unwrap()).collect();
        for k in ["health", "damage", "length", "speed", "hates"] {
            assert!(keys.contains(&k), "barnacle key {k}");
        }
        assert!(p.iter().any(|x| x["type"] == "miniturret"));
        assert!(p.iter().filter(|x| x["entity"] == "ls_creature").all(|x| !x["keys"].as_array().unwrap().is_empty()));
    }

    use super::*;

    /// The example creatures.ini in docs/CREATURES.md §2 (the brain's own documentation).
    fn doc_example() -> String {
        let md = include_str!("../../../../docs/CREATURES.md");
        let start = md.find("```ini\n").unwrap() + 7;
        let end = start + md[start..].find("```").unwrap();
        md[start..end].to_string()
    }

    fn fixture() -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tools/testdata/creatures.ini")).unwrap()
    }

    fn types_of(text: &str) -> Vec<Creature> {
        resolve(&Doc::parse(text)).into_iter().filter(|r| !r.skipped).map(|r| r.t).collect()
    }

    #[test]
    fn files_round_trip_untouched() {
        for text in [doc_example(), fixture(), String::new(), "; only a note\n".into(), "[zombie]\nhp=5".into()] {
            let types = types_of(&text);
            assert_eq!(write(&text, &types).unwrap(), text, "{text}");
            let crlf = text.replace('\n', "\r\n");
            assert_eq!(write(&crlf, &types_of(&crlf)).unwrap(), crlf);
        }
    }

    #[test]
    fn reads_like_the_fork() {
        let t = types_of(&doc_example());
        let runner = t.iter().find(|x| x.name == "runner").unwrap();
        // base = zombie, then the keys; `ls =` comes after model = and wins
        assert_eq!(runner.hp, 60.0);
        assert_eq!(runner.speed, 300.0);
        assert_eq!(runner.model, "models/zombie.mdl");
        assert_eq!(runner.anim, ["".to_string(), "walk".into(), "run".into(), "attack1".into(), "".into(), "die".into(), "".into()]);
        assert_eq!(runner.snd[0], "zombie/zo_idle1.wav zombie/zo_idle2.wav | player/pl_pain2.wav");
        assert_eq!(runner.fallback_glow, [160.0, 160.0, 20.0]);
        assert_eq!(runner.glow, [0.0; 3]);
        assert_eq!(t.len(), builtins().len());
        // clamps, aliases, comments, a bad hull, walk over run, base copies, numbers for names
        let t = types_of("[a]\nhealth = 500000 ; huge\ndetect = -5\nfov = 1\nwalk_speed = 900\nspeed = 100\nhull_min = 0 0 10\nname = Big // shown\ncategory = 3\nattack = ranged\nhates = terrorist\nmoves = 0\nmoney = 99999\n[b]\nbase = a\nhp = 7\n");
        let a = t.iter().find(|x| x.name == "a").unwrap();
        assert_eq!((a.hp, a.detect_radius, a.detect_fov, a.walk_speed), (100000.0, 0.0, 10.0, 100.0));
        assert_eq!(a.hull_min, [-16.0, -16.0, 0.0]);
        assert_eq!((a.display.as_str(), a.category.as_str(), a.attack.as_str(), a.hates.as_str(), a.moves, a.money), ("Big", "mechanical", "ranged", "t", false, 16000));
        let b = t.iter().find(|x| x.name == "b").unwrap();
        assert_eq!((b.hp, b.display.as_str(), b.base.as_str()), (7.0, "Big", "a"));
        // past 32 types: skipped
        let many: String = (0..MAX_TYPES).map(|i| format!("[t{i}]\n")).collect();
        let r = resolve(&Doc::parse(&many));
        assert_eq!(r.iter().filter(|x| !x.skipped).count(), MAX_TYPES);
        assert_eq!(r.iter().filter(|x| x.skipped).count(), builtins().len());
    }

    #[test]
    fn edits_change_only_what_changed() {
        let text = fixture();
        let mut types = types_of(&text);
        let r = types.iter_mut().find(|x| x.name == "runner").unwrap();
        r.hp = 75.0;
        let new = write(&text, &types).unwrap();
        let changed: Vec<(&str, &str)> = text.lines().zip(new.lines()).filter(|(a, b)| a != b).collect();
        assert_eq!(new.lines().count(), text.lines().count(), "{new}");
        assert_eq!(changed.len(), 1, "{changed:?}");
        assert!(changed[0].1.starts_with("hp = 75") && changed[0].1.contains("; a bit tougher"), "{changed:?}");
        assert_eq!(types_of(&new).iter().find(|x| x.name == "runner").unwrap().hp, 75.0);
        // a key the section doesn't have goes after its last key; aliases are edited in place
        types.iter_mut().find(|x| x.name == "runner").unwrap().behaviour = "wander".into();
        types.iter_mut().find(|x| x.name == "my_hound").unwrap().behaviour = "guard".into();
        let new = write(&text, &types).unwrap();
        assert!(new.contains("mm = monster_zombie ; the kit's MonsterMod mapping\nbehaviour = wander\n# a note in the middle"), "{new}");
        assert!(new.contains("behavior = guard\n"));
        assert_eq!(new.lines().count(), text.lines().count() + 1);
        // a new type from a template: only what differs
        let mut types = types_of(&text);
        let mut fast = builtin("zombie").unwrap();
        fast.name = "fast_zombie".into();
        fast.base = "zombie".into();
        fast.speed = 320.0;
        types.push(fast);
        let new = write(&text, &types).unwrap();
        assert!(new.ends_with("\n[fast_zombie]\nbase = zombie\nspeed = 320\n"), "{new}");
        // taking a section out: a built-in goes back to how the game has it
        let types: Vec<Creature> = types_of(&text).into_iter().filter(|t| t.name != "spitter_big").collect();
        let new = write(&text, &types).unwrap();
        assert!(!new.contains("[spitter_big]"));
        assert!(new.contains("; the end"));
        // a later sounds = line would undo our snd_idle: set again after it
        let t = "[zombie]\nsnd_idle = a.wav\nsounds = b.wav\n";
        let mut types = types_of(t);
        types[0].snd[1] = "zombie/x.wav".into();
        let new = write(t, &types).unwrap();
        assert_eq!(types_of(&new)[0].snd[1], "zombie/x.wav");
        // CRLF stays CRLF on edit
        let crlf = text.replace('\n', "\r\n");
        let mut types = types_of(&crlf);
        types.iter_mut().find(|x| x.name == "brute").unwrap().damage = 45.0;
        let new = write(&crlf, &types).unwrap();
        assert!(!new.replace("\r\n", "").contains('\n'));
        assert!(new.contains("damage = 45\r\n"));
    }

    /// Fliers and projectiles (ls_creature_ver 5): the built-ins as the brain has them, its
    /// parsing and clamps, files without the keys unchanged, and the checks' notes.
    #[test]
    fn fliers_read_and_write_like_the_brain() {
        let c = builtin("controller").unwrap();
        assert_eq!((c.movement.as_str(), c.cruise_height, c.hover_range, c.volley, c.projectile, c.projectile_speed), ("fly", 192.0, [300.0, 700.0], 3, true, 520.0));
        assert_eq!((c.projectile_sprite.as_str(), c.head_damage, c.model.as_str(), c.fallback_glow), ("sprites/xspark4.spr", 2.0, "models/controller.mdl", [0.0; 3]));
        assert_eq!((c.hull_min, c.hull_max, c.anim[0].as_str(), c.anim[6].as_str(), c.snd[4].as_str(), c.snd[7].as_str()), ([-16.0, -16.0, -8.0], [16.0, 16.0, 64.0], "float", "", "", ""));
        let b = builtin("stukabat").unwrap();
        assert_eq!((b.movement.as_str(), b.roost, b.flock, b.attack.as_str(), b.hearing, b.corpse_time, b.projectile), ("fly", true, [3, 5], "melee", 1.5, 5.0, false));
        assert_eq!((b.anim[1].as_str(), b.snd[7].as_str()), ("Flying_cycler", "weapons/cbar_miss1.wav | weapons/knife_slash1.wav"));
        let sp = builtin("spitter").unwrap();
        assert_eq!((sp.projectile, sp.projectile_sprite.as_str(), sp.projectile_speed), (false, "sprites/bigspit.spr", 700.0));
        // the built-ins pass their own checks (notes allowed) and settle as they are
        for t in builtins() {
            assert!(check(std::slice::from_ref(&t)).iter().all(|p| !p.error), "{}: {:?}", t.name, check(std::slice::from_ref(&t)));
            assert_eq!(t.settled().fingerprint(), t.fingerprint(), "{}", t.name);
        }
        assert!(summary(&c).contains("flies") && summary(&c).contains("projectiles") && summary(&c).contains("3 shots a volley"), "{}", summary(&c));
        assert!(summary(&b).contains("flies fast") && summary(&b).contains("roosts") && summary(&b).contains("flocks of 3-5"), "{}", summary(&b));
        assert!(!summary(&builtin("zombie").unwrap()).contains("flies"));

        // the brain's parsing (LsSetTypeKey)
        let one = |k: &str, v: &str| {
            let mut t = defaults("x");
            set_key(&mut t, k, v);
            t
        };
        for (v, fly) in [("fly", true), ("FLIES", true), ("1", true), ("walk", false), ("2", false), ("", false)] {
            assert_eq!(one("movement", v).movement == "fly", fly, "{v}");
        }
        assert_eq!(one("cruise_height", "5").cruise_height, 32.0);
        assert_eq!(one("cruise_height", "5000").cruise_height, 1024.0);
        assert_eq!(one("hover_range", "700 300").hover_range, [300.0, 700.0]);
        assert_eq!(one("hover_range", "500").hover_range, [400.0, 600.0]);
        assert_eq!(one("hover_range", "-5 9999").hover_range, [0.0, 4096.0]);
        assert_eq!(one("hover_range", "abc").hover_range, [0.0, 0.0]);
        assert_eq!(one("hover_range", "inf 5").hover_range, [0.0, 0.0], "not finite: kept");
        assert_eq!(one("flock", "3 5").flock, [3, 5]);
        assert_eq!(one("flock", "4").flock, [4, 4]);
        assert_eq!(one("flock", "9 0").flock, [1, 8]);
        assert_eq!(one("flock", "x").flock, [1, 1]);
        assert_eq!(one("flock", "3-5").flock, [3, 5]);
        assert_eq!(one("flock", "5-3").flock, [3, 5]);
        assert_eq!(one("flock", "-2").flock, [1, 1]);
        assert_eq!(one("flock", "3 -").flock, [3, 3]);
        assert_eq!(one("volley", "12").volley, 8);
        assert_eq!(one("volley", "0").volley, 1);
        assert_eq!(one("projectile_speed", "10").projectile_speed, 50.0);
        assert_eq!(one("head_damage", "11").head_damage, 10.0);
        assert_eq!(one("projectile_sprite", "sprites/a.spr").projectile_sprite, "sprites/a.spr");
        for bad in ["models/a.spr", "sprites/../x.spr", &format!("sprites/{}.spr", "a".repeat(60)), "", "spr"] {
            assert_eq!(one("projectile_sprite", bad).projectile_sprite, "", "{bad}");
        }
        assert_eq!(one("anim_roost", "Subtle_fidget").anim[6], "Subtle_fidget");
        assert_eq!(one("snd_fly", "boid/boid_idle1.wav").snd[7], "boid/boid_idle1.wav");

        // a file that sets none of the new keys comes back as it was, and gets none written
        let text = "[runner]\nhp = 70\n\n[my_bat]\nbase = stukabat\nhp = 50\n";
        let types = types_of(text);
        assert_eq!(write(text, &types).unwrap(), text);
        assert_eq!(types.iter().find(|t| t.name == "my_bat").unwrap().flock, [3, 5], "a base's flier keys carry over");
        // a new flier: only what differs, written as the brain reads it
        let mut types = types_of("");
        let mut f = defaults("my_flier");
        f.movement = "fly".into();
        f.cruise_height = 256.0;
        f.hover_range = [200.0, 500.0];
        f.roost = true;
        f.flock = [2, 4];
        f.attack = "ranged".into();
        f.projectile = true;
        f.projectile_speed = 450.0;
        f.projectile_sprite = "sprites/bigspit.spr".into();
        f.volley = 2;
        f.head_damage = 4.0;
        f.anim[6] = "Subtle_fidget".into();
        f.snd[7] = "boid/boid_idle1.wav".into();
        types.push(f.clone());
        let new = write("", &types).unwrap();
        for line in ["movement = fly", "cruise_height = 256", "hover_range = 200 500", "roost = 1", "flock = 2 4", "projectile = 1", "projectile_speed = 450", "projectile_sprite = sprites/bigspit.spr", "volley = 2", "head_damage = 4", "anim_roost = Subtle_fidget", "snd_fly = boid/boid_idle1.wav"] {
            assert!(new.contains(&format!("\n{line}\n")), "{line}: {new}");
        }
        let back = types_of(&new).into_iter().find(|t| t.name == "my_flier").unwrap();
        assert_eq!(back.fingerprint(), f.settled().fingerprint());
        // an emptied sprite over an inherited one: the default is written (the game would keep the old one)
        let mut types = types_of("[spit2]\nbase = spitter\n");
        types.iter_mut().find(|t| t.name == "spit2").unwrap().projectile_sprite = String::new();
        let new = write("[spit2]\nbase = spitter\n", &types).unwrap();
        assert!(new.contains("projectile_sprite = sprites/xspark4.spr"), "{new}");
        // JSON: older lists of 6 anims / 7 sounds, and pairs as the file writes them
        let j: Creature = serde_json::from_value(json!({"name": "j", "anim": ["a", "b", "c", "d", "e", "f"], "snd": ["", "", "", "", "", "", "x.wav"], "hover_range": "300 700", "flock": "3 5"})).unwrap();
        assert_eq!((j.anim[5].as_str(), j.anim[6].as_str(), j.snd[6].as_str(), j.snd[7].as_str(), j.hover_range, j.flock), ("f", "", "x.wav", "", [300.0, 700.0], [3, 5]));
        let j: Creature = serde_json::from_value(json!({"name": "j", "hover_range": 500, "flock": [2, 6]})).unwrap();
        assert_eq!((j.hover_range, j.flock), ([400.0, 600.0], [2, 6]));
        assert!(serde_json::from_value::<Creature>(json!({"anim": vec!["a"; 8]})).is_err());

        // checks: errors for what the brain refuses, notes for what it ignores
        let probs = |t: &Creature| check(std::slice::from_ref(t));
        let has = |t: &Creature, field: &str, error: bool| probs(t).iter().any(|p| p.field == field && p.error == error);
        let mut w = defaults("walker");
        w.roost = true;
        w.cruise_height = 300.0;
        w.projectile = true;
        assert!(has(&w, "roost", false) && has(&w, "cruise_height", false) && has(&w, "projectile", false), "{:?}", probs(&w));
        let mut x = f.clone();
        x.movement = "hover".into();
        assert!(has(&x, "movement", true));
        let mut x = f.clone();
        x.projectile_sprite = "models/x.spr".into();
        assert!(has(&x, "projectile_sprite", true));
        let mut x = f.clone();
        (x.volley, x.cruise_height, x.flock) = (9, 10.0, [0, 3]);
        assert!(has(&x, "volley", true) && has(&x, "cruise_height", true) && has(&x, "flock", true));
        let mut x = f.clone();
        x.moves = false;
        assert!(has(&x, "moves", false));
        let mut x = f.clone();
        x.attack = "melee".into();
        x.attack_range = 64.0;
        assert!(has(&x, "hover_range", false) && has(&x, "projectile", false) && has(&x, "volley", false));
        assert!(probs(&f).iter().all(|p| !p.error), "{:?}", probs(&f));
    }

    #[test]
    fn a_player_model_is_warned_about() {
        let mut t = builtin("zombie").unwrap();
        t.name = "my_zombie".into();
        assert!(!check(std::slice::from_ref(&t)).iter().any(|p| p.text == PLAYER_MODEL_WARNING.en()));
        t.model = "models/hgrunt.mdl models/player/gign/gign.mdl".into();
        let p = check(std::slice::from_ref(&t));
        assert!(p.iter().any(|p| p.text == PLAYER_MODEL_WARNING.en() && p.field == "model" && !p.error), "{p:?}");
    }

    #[test]
    fn values_refuse_control_characters_but_line_ends_are_their_own_check() {
        use super::*;
        let mut t = builtin("zombie").unwrap();
        t.name = "my_zombie".into();
        let ctl = |t: &Creature| check(std::slice::from_ref(t)).into_iter().any(|p| p.error && p.text.contains("control characters"));
        assert!(!ctl(&t));
        for bad in ["a\tb", "a\0b", "a\u{7}b", "a\u{1b}b", "a\u{7f}b", "a\u{85}b"] {
            let mut x = t.clone();
            x.display = bad.into();
            assert!(ctl(&x), "display {bad:?}");
            let mut y = t.clone();
            y.snd[0] = format!("zombie/{bad}.wav");
            assert!(ctl(&y), "sound {bad:?}");
        }
        // \r and \n have their own message (line breaks), not this one
        let mut x = t.clone();
        x.snd[0] = "a\nb".into();
        let p = check(std::slice::from_ref(&x));
        assert!(p.iter().any(|p| p.error && p.text.contains("line breaks")) && !p.iter().any(|p| p.text.contains("control characters")), "{p:?}");
    }

    #[test]
    fn drops_and_resistance_by_weapon_class_read_back_clean() {
        use super::*;
        assert_eq!(clean_drops("lsw:gb5_medkit 50 AK47 200 hp:50 10 bad/x 5 he"), "lsw:gb5_medkit 50 ak47 100");
        assert_eq!(clean_drops("a 1 b 2 c 3 d 4 e 5"), "a 1 b 2 c 3 d 4");
        assert_eq!(clean_resist("rifle 0.5 shotgun 9 fire 0 rifle 2 laser 3 knife x"), "rifle 0.5 shotgun 4 fire 0");
        let doc = Doc::parse("[tank]\nbase = brute\ndrops = lsw:gb5_medkit 25\nresist = explosive 0.25 knife 2\n");
        let r = resolve(&doc);
        let t = &r.iter().find(|x| x.t.name == "tank").unwrap().t;
        assert_eq!((t.drops.as_str(), t.resist.as_str()), ("lsw:gb5_medkit 25", "explosive 0.25 knife 2"));
        // written back as it reads, and a shared weapon a drop names counts as used
        let text = write("", std::slice::from_ref(t)).unwrap();
        assert!(text.contains("drops = lsw:gb5_medkit 25") && text.contains("resist = explosive 0.25 knife 2"), "{text}");
        assert!(super::super::weaponkind::refs_in_text(&text).contains("gb5_medkit"));
    }

    #[test]
    fn checks_hold_the_brains_limits() {
        let mut t = builtin("zombie").unwrap();
        t.name = "my_zombie".into();
        assert!(check(std::slice::from_ref(&t)).iter().all(|p| !p.error), "{:?}", check(&[t.clone()]));
        let err = |t: &Creature, field: &str| check(std::slice::from_ref(t)).into_iter().any(|p| p.error && p.field == field);
        for (k, v) in [("hp", 0.0), ("hp", 100001.0), ("speed", 2001.0), ("damage", 10001.0), ("detect_radius", 9000.0), ("attack_rate", 0.0), ("scale", 5.0), ("flee_hp", 1.5)] {
            let mut x = t.clone();
            match k {
                "hp" => x.hp = v,
                "speed" => x.speed = v,
                "damage" => x.damage = v,
                "detect_radius" => x.detect_radius = v,
                "attack_rate" => x.attack_rate = v,
                "scale" => x.scale = v,
                _ => x.flee_hp = v,
            }
            assert!(err(&x, k), "{k} {v}");
        }
        let mut x = t.clone();
        x.damage = 20000.0;
        let p = check(&[x]).into_iter().find(|p| p.field == "damage").unwrap();
        assert!(p.text.contains("10000"), "{}", p.text);
        let mut x = t.clone();
        x.hull_min = [-16.0, -16.0, 5.0];
        assert!(err(&x, "hull_min"));
        x.hull_min = [-200.0, -16.0, 0.0];
        x.hull_max = [200.0, 16.0, 72.0];
        assert!(err(&x, "hull_min"));
        for bad in ["", "All", "all", "123", "a b", "x;y", &"a".repeat(32)] {
            let mut x = t.clone();
            x.name = bad.into();
            assert!(err(&x, "name"), "{bad}");
        }
        let mut x = t.clone();
        x.display = "Nice ; name".into();
        assert!(err(&x, "display"));
        let mut x = t.clone();
        x.model = "../../liblist.gam".into();
        assert!(err(&x, "model"));
        x.model = "models/../x.mdl".into();
        assert!(err(&x, "model"));
        let mut x = t.clone();
        x.snd[0] = "../x.wav".into();
        assert!(err(&x, "snd_idle"));
        let mut x = t.clone();
        x.base = "later".into();
        let mut later = t.clone();
        later.name = "later".into();
        assert!(check(&[x.clone(), later.clone()]).iter().any(|p| p.error && p.field == "base"));
        assert!(!check(&[later, x]).iter().any(|p| p.error && p.field == "base"));
        // two of a name; too many types
        assert!(check(&[t.clone(), t.clone()]).iter().any(|p| p.error && p.field == "name"));
        let many: Vec<Creature> = (0..MAX_TYPES + 1).map(|i| Creature { name: format!("t{i}"), ..t.clone() }).collect();
        assert!(check(&many).iter().any(|p| p.error && p.at.is_empty()));
        // notes, not errors
        let mut x = t.clone();
        x.walk_speed = 500.0;
        assert!(check(&[x]).iter().any(|p| !p.error && p.field == "walk_speed"));
        // a save is refused with errors, before anything is written
        let dir = std::env::temp_dir().join(format!("ls-creatures-check-{}", std::process::id()));
        let f = Files { hl: dir.clone(), game: "cstrike".into(), dir: dir.join("cstrike"), app: dir.join("app"), label: "test".into() };
        let mut x = t.clone();
        x.damage = -1.0;
        assert!(save(&f, &SaveReq { types: vec![x] }).unwrap_err().starts_with("Not saved"));
        assert!(!f.ini().exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn safe_paths() {
        for ok in ["models/zombie.mdl", "models/player/gign/gign.mdl", "models/hostage.MDL"] {
            assert!(safe_model(ok), "{ok}");
        }
        for bad in ["zombie.mdl", "models/../x.mdl", "models//x.mdl", "/models/x.mdl", "models/x.wav", "models/a b.mdl", "models\\x.mdl", "models/.x.mdl", "c:/models/x.mdl"] {
            assert!(!safe_model(bad), "{bad}");
        }
        for ok in ["zombie/zo_idle1.wav", "x.wav"] {
            assert!(safe_sound(ok), "{ok}");
        }
        for bad in ["../x.wav", "a/../../x.wav", "/x.wav", "x.mp3", "a b.wav", ""] {
            assert!(!safe_sound(bad), "{bad}");
        }
        for ok in ["laststand", "my_mode2"] {
            assert!(mode_ok(ok));
        }
        for bad in ["", "Last", "../x", "2mode", "a-b", &"a".repeat(25)] {
            assert!(!mode_ok(bad), "{bad}");
        }
        // parse_aim and current_map never take junk
        assert_eq!(parse_aim("GM aim 1 2 3 90"), Some(([1.0, 2.0, 3.0], 90.0)));
        assert_eq!(parse_aim("GM aim 1 2 99999"), None);
        assert_eq!(parse_aim("Unknown command: gm_aim"), None);
        assert_eq!(current_map("hostname: x\nmap     :  de_dust2 at: 0 x, 0 y, 0 z\n").as_deref(), Some("de_dust2"));
        assert_eq!(current_map("map : ../../x at"), None);
    }

    #[test]
    fn saves_through_the_safety_net_in_the_game_folder() {
        let dir = std::env::temp_dir().join(format!("ls-creatures-save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let f = Files { hl: dir.clone(), game: "cstrike".into(), dir: dir.join("cstrike"), app: dir.join("app"), label: "test".into() };
        let mut types = builtins();
        assert!(!save(&f, &SaveReq { types: types.clone() }).unwrap(), "built-ins as they are: nothing to write");
        assert!(!f.ini().exists());
        types[1].hp = 61.0;
        assert!(save(&f, &SaveReq { types: types.clone() }).unwrap());
        let text = std::fs::read_to_string(f.ini()).unwrap();
        assert!(text.starts_with("; creatures.ini"));
        assert!(text.contains("\n\n[runner]\nhp = 61\n"), "{text}");
        assert!(!save(&f, &SaveReq { types }).unwrap());
        let st = status(&f).unwrap();
        assert_eq!(st["types"].as_array().unwrap().len(), builtins().len());
        assert_eq!(st["types"][1]["inFile"], true);
        assert_eq!(st["types"][1]["set"], json!(["hp"]));
        // waves next to it
        let w = laststand_default();
        assert!(save_waves(&f, &w).unwrap());
        assert_eq!(parse_waves(&std::fs::read_to_string(f.waves()).unwrap()), vec![w.clone()]);
        let mut bad = w.clone();
        bad.rows[0].mix = vec![("dragon".into(), 5)];
        assert!(save_waves(&f, &bad).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn waves_round_trip_and_match_last_stand() {
        let w = laststand_default();
        // the round table (gm_components wt_builtin_type), times 5: wave 1 zombies only; wave 4
        // fodder 20 (zombie 4 : babycrab 1), flankers 8, ranged 4
        assert_eq!(w.rows[0].mix, vec![("zombie".to_string(), 100)]);
        assert_eq!(w.rows[3].mix, vec![("zombie".to_string(), 80), ("babycrab".into(), 20), ("runner".into(), 40), ("spitter".into(), 20)]);
        assert_eq!(w.rows.last().unwrap().to, None);
        assert!(w.own_rounds && w.rows.len() <= 32 && w.rows.iter().all(|r| r.mix.len() <= 16));
        let text = write_waves("", &w);
        assert!(text.starts_with("; waves.ini"));
        assert!(text.contains("own_rounds = 1\n") && text.contains("wave 1 = zombie 100\n") && text.contains("wave 30+ = "), "{text}");
        assert_eq!(parse_waves(&text), vec![w.clone()]);
        // another mode's section and notes stay; this one is replaced
        let other = format!("{text}\n; mine\n[othermode]\nboss =\nwave 1 = zombie 1\n");
        let mut w2 = w.clone();
        w2.boss_every = 0;
        let out = write_waves(&other, &w2);
        assert!(out.contains("; mine\n[othermode]\nboss =\nwave 1 = zombie 1\n"));
        assert_eq!(parse_waves(&out)[0].boss_every, 0);
        assert!(!parse_waves(&out)[1].own_rounds);
        assert_eq!(write_waves(&out, &w2), out);
        let mut types: Vec<String> = builtins().into_iter().map(|t| t.name).collect();
        types.extend(planned_types().map(String::from));
        assert!(check_waves(&w, &types).iter().all(|p| !p.error));
        let mut bad = w.clone();
        bad.rows[3].to = Some(7);
        assert!(check_waves(&bad, &types).iter().any(|p| p.error && p.text.contains("overlap the line")));
    }

    /// QA4-T1 T1-1: saving the waves with one type added keeps every type Last Stand's round
    /// table had (the map loaded 17 with the turret: 16 from the table), so 18 in all.
    #[test]
    fn wave_hunt_and_flee_round_trip_and_default_to_nothing_written() {
        // (unset: nothing written, so an older waves.ini saves as it was)
        let plain = write_waves("", &laststand_default());
        assert!(!plain.lines().filter(|l| !l.starts_with(';')).any(|l| l.starts_with("hunt") || l.starts_with("flee") || l.contains("hunt=") || l.contains("flee=")), "{plain}");
        let mut w = laststand_default();
        w.hunt = Some(false);
        w.flee = Some("own".into());
        w.rows[7].hunt = Some(true);
        w.rows[7].flee = Some("never".into());
        let text = write_waves("", &w);
        assert!(text.contains("\nhunt = 0\n") && text.contains("\nflee = own\n") && text.contains("hunt=1 flee=never"), "{text}");
        let back = parse_waves(&text).into_iter().find(|x| x.mode == "laststand").unwrap();
        assert_eq!(back, w);
        assert!(check_waves(&back, &builtins().iter().map(|t| t.name.clone()).collect::<Vec<_>>()).iter().all(|p| p.field != "flee"));
        let mut bad = w.clone();
        bad.flee = Some("sometimes".into());
        assert!(check_waves(&bad, &builtins().iter().map(|t| t.name.clone()).collect::<Vec<_>>()).iter().any(|p| p.field == "flee" && p.error));
    }

    #[test]
    fn saving_waves_keeps_every_last_stand_type() {
        let before: Vec<&str> = "zombie babycrab headcrab runner spitter brute vortigaunt assassin soldier controller stukabat hound snark babygarg boss gonarch".split(' ').collect();
        let mut have = wave_types(&laststand_default(), 1000);
        have.sort();
        let mut want: Vec<String> = before.iter().map(|s| s.to_string()).collect();
        want.sort();
        assert_eq!(have, want, "the default loads what the round table loads");

        let dir = std::env::temp_dir().join(format!("ls-creatures-waves18-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let f = Files { hl: dir.clone(), game: "cstrike".into(), dir: dir.join("cstrike"), app: dir.join("app"), label: "test".into() };
        let mut types = builtins();
        let mut mine = types[1].clone();
        mine.name = "qa_runner_".into();
        mine.base = "runner".into();
        mine.hp = 77.0;
        types.push(mine);
        assert!(save(&f, &SaveReq { types }).unwrap());
        // the Waves tab: start from the mode's own, add one type at weight 50 on wave 1, save
        let mut w = laststand_default();
        w.rows[0].mix.push(("qa_runner_".into(), 50));
        assert!(save_waves(&f, &w).unwrap(), "controller and stukabat may be named before the game has them");
        let back = parse_waves(&std::fs::read_to_string(f.waves()).unwrap()).into_iter().find(|s| s.mode == "laststand").unwrap();
        assert!(back.own_rounds, "boss waves, packs and heavies stay the mode's own");
        let mut loads = wave_types(&back, 1000);
        loads.push("turret".into()); // gm_laststand adds the defenders' turret
        assert_eq!(loads.len(), 18, "{loads:?}");
        for t in before.iter().chain(["turret", "qa_runner_"].iter()) {
            assert!(loads.iter().any(|x| x == t), "{t} kept: {loads:?}");
        }
        // Reset to Last Stand's own: the section goes, another mode's stays
        let text = std::fs::read_to_string(f.waves()).unwrap();
        std::fs::write(f.waves(), format!("{text}\n[othermode]\nwave 1 = zombie 1\n")).unwrap();
        assert!(reset_waves(&f, "laststand").unwrap());
        let left = parse_waves(&std::fs::read_to_string(f.waves()).unwrap());
        assert_eq!(left.iter().map(|s| s.mode.as_str()).collect::<Vec<_>>(), vec!["othermode"]);
        assert!(!reset_waves(&f, "laststand").unwrap());
        assert!(reset_waves(&f, "../x").is_err());
        assert_eq!(mode_name("laststand"), "Last Stand's");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn spawn_of_a_type_the_map_did_not_load() {
        // the brain's own words (ls-next3)
        assert!(not_loaded("ls_creature: type 'qa_runner_' wasn't precached when the map loaded - add it to ls_creature_precache (or set it to all) and change map"));
        assert!(!not_loaded("ls_creature: spawned #196 zombie"));
        // Last Stand sets the list itself (and the cvar reads "" afterwards): the way is its waves
        let t = not_loaded_text("qa_runner_", true);
        assert!(t.contains("waves") && !t.contains("ls_creature_precache"), "{t}");
        // another mode: the cvar
        assert!(not_loaded_text("qa_runner_", false).contains("ls_creature_precache"));
    }

    /// Community items' blocks in creatures.ini: Save edits the player's sections only and writes
    /// every block back byte for byte; status lists installed types apart (read only), they count
    /// toward the 48 and waves may name them.
    #[test]
    fn save_keeps_installed_blocks_byte_identical() {
        let dir = std::env::temp_dir().join(format!("ls-creatures-blocks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let f = Files { hl: dir.clone(), game: "cstrike".into(), dir: dir.join("cstrike"), app: dir.join("app"), label: "test".into() };
        let block = "; >>> from mode-77\n; types: jo.ghoul\n[jo.ghoul]\nbase = zombie\nname = Ghoul\nhp = 333\n; <<< end mode-77\n";
        let mine = "; mine\n[my_runner]\nbase = runner\nhp = 70\n";
        std::fs::create_dir_all(f.ini().parent().unwrap()).unwrap();
        // (as the app writes a block: its own note on the first line)
        let first = super::super::creaturepack::join_blocks(mine, &super::super::creaturepack::split_blocks(&format!("{mine}{block}")).1);
        let block = first[mine.len()..].to_string();
        let block = block.as_str();
        std::fs::write(f.ini(), &first).unwrap();
        let st = status(&f).unwrap();
        assert!(st["types"].as_array().unwrap().iter().all(|t| t["name"] != "jo.ghoul"), "installed types aren't the player's");
        assert_eq!(st["installed"][0]["name"], "jo.ghoul");
        assert_eq!(st["installed"][0]["from"], json!(["mode-77"]));
        assert!(st["installed"][0]["summary"].as_str().unwrap().len() > 5);
        // edit my_runner, save: the block is written back as it was
        let mut types: Vec<Creature> = st["types"].as_array().unwrap().iter().filter(|t| t["skipped"] != true).map(|t| serde_json::from_value(t.clone()).unwrap()).collect();
        types.iter_mut().find(|t| t.name == "my_runner").unwrap().hp = 71.0;
        assert!(save(&f, &SaveReq { types: types.clone() }).unwrap());
        let text = std::fs::read_to_string(f.ini()).unwrap();
        assert!(text.contains("hp = 71"), "{text}");
        assert!(text.ends_with(block), "the block, byte for byte, at the end: {text}");
        assert_eq!(text.matches("[jo.ghoul]").count(), 1);
        // removing every type of mine keeps the block too
        let only_builtins: Vec<Creature> = types.into_iter().filter(|t| t.name != "my_runner").collect();
        assert!(save(&f, &SaveReq { types: only_builtins }).unwrap());
        let text = std::fs::read_to_string(f.ini()).unwrap();
        assert!(text.contains(block) && !text.contains("[my_runner]"), "{text}");
        // the 48 count installed ones
        let many: Vec<Creature> = (0..(MAX_TYPES - builtins().len())).map(|i| Creature { name: format!("t{i}"), ..defaults("zombie") }).collect();
        assert!(check_with(&many, 0).iter().all(|p| !(p.error && p.at.is_empty())));
        let p = check_with(&many, 1).into_iter().find(|p| p.error && p.at.is_empty()).unwrap();
        assert!(p.text.contains("1 installed") && p.text.contains("remove 1"), "{}", p.text);
        assert!(save(&f, &SaveReq { types: many }).unwrap_err().contains("installed"));
        // waves may name an installed type
        assert!(wave_type_names(&f).unwrap().contains(&"jo.ghoul".to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Shared creatures (CP-ui): the picker's names, "Used by" through base chains, and the
    /// editor's check for a type the game doesn't have.
    #[test]
    fn names_used_by_and_unknown_types() {
        let ini = "[my_runner]\nbase = runner\nhp = 70\n\n[runner_x]\nbase = my_runner\n\n[zombie]\nhp = 120\n; >>> from mode-123\n; types: jo.ghoul\n[jo.ghoul]\nbase = zombie\n; <<< end mode-123\n";
        let n = type_names_with(ini, &HashMap::new(), &|_| None);
        assert_eq!(n["own"], json!(["my_runner", "runner_x"]));
        assert_eq!(n["installed"], json!([{"name": "jo.ghoul", "label": "ghoul by jo", "label_key": "tools.creatures.label.by", "label_args": {"author": "jo", "name": "ghoul"}, "from": ["mode-123"]}]));
        // "<type> by <author>": the library's author, else the member id of a gb<id> namespace
        let lib: HashMap<String, (String, i64)> = [("mod-5".to_string(), ("Jo Smith".to_string(), 123)), ("mod-6".to_string(), ("Carrier".to_string(), 999))].into_iter().collect();
        let nobody = |_: i64| None;
        assert_eq!(shown_name("gb123.runner_x", &["mod-5".into()], &lib, &nobody), "runner_x by Jo Smith");
        // a package carrying another member's type (an unchanged copy) doesn't lend its uploader's name
        assert_eq!(shown_name("gb123.runner_x", &["mod-6".into()], &lib, &nobody), "runner_x by member 123");
        assert_eq!(shown_name("gb123.runner_x", &["mod-6".into()], &lib, &|m| (m == 123).then(|| "Jo Smith".to_string())), "runner_x by Jo Smith");
        // both bring it: the maker's own package names it
        assert_eq!(shown_name("gb123.runner_x", &["mod-6".into(), "mod-5".into()], &lib, &nobody), "runner_x by Jo Smith");
        // an unverified install (owner 0) never names anyone
        let old: HashMap<String, (String, i64)> = [("mod-7".to_string(), ("Someone".to_string(), 0))].into_iter().collect();
        assert_eq!(shown_name("gb123.runner_x", &["mod-7".into()], &old, &nobody), "runner_x by member 123");
        assert_eq!(shown_name("my_runner", &[], &lib, &nobody), "my_runner");
        assert!(n["builtin"].as_array().unwrap().iter().any(|x| x == "zombie"));
        // (the round table's fliers are built-in types now: nothing is only planned)
        assert_eq!(n["planned"], json!([]));
        assert!(["controller", "stukabat"].iter().all(|f| n["builtin"].as_array().unwrap().iter().any(|x| x == f)));
        // a map with runner_x, a mode with jo.ghoul, waves with my_runner
        let maps = vec![("ls_test".to_string(), vec!["runner_x".to_string()])];
        let modes = vec![("horde".to_string(), "Horde".to_string(), ["jo.ghoul".to_string()].into_iter().collect::<BTreeSet<_>>())];
        let waves = "[laststand]\nboss =\nboss_every = 0\nwave 1 = my_runner 10\n";
        let u = used_by(ini, waves, &maps, &modes);
        let names = |t: &str| u.get(t).map(|v| v.iter().map(|x| format!("{}:{}", x.kind, x.name)).collect::<Vec<_>>()).unwrap_or_default();
        assert_eq!(names("runner_x"), vec!["map:ls_test"]);
        // my_runner: its own waves, and the map through runner_x's base
        assert_eq!(names("my_runner"), vec!["map:ls_test", "waves:Last Stand's waves"]);
        assert_eq!(names("runner"), vec!["map:ls_test", "waves:Last Stand's waves"], "the chain reaches the built-in");
        assert_eq!(names("jo.ghoul"), vec!["mode:Horde"]);
        assert!(names("hound").is_empty(), "this [laststand] has no rounds of its own");
        // no [laststand] (a new game's waves.ini is only its header): the mode's own round table
        let u = used_by(ini, "; waves.ini: header only\n", &[], &[]);
        let names = |t: &str| u.get(t).map(|v| v.iter().map(|x| format!("{}:{}", x.kind, x.name)).collect::<Vec<_>>()).unwrap_or_default();
        for t in ["zombie", "runner", "stukabat", "hound", "boss"] {
            assert_eq!(names(t), vec!["waves:Last Stand's waves"], "{t}");
        }
        assert!(names("turret").is_empty() && names("headcrab").is_empty());
        // the editor: ls_creature and ls_wave_spawner names, unknown ones flagged
        let mut doc = crate::editor::doc::MapDocument::default();
        let mut e = crate::editor::doc::Entity::new("ls_creature");
        e.set("type", "jo.ghoul");
        doc.entities.insert(crate::editor::doc::EntityId(1), e);
        let mut e = crate::editor::doc::Entity::new("ls_wave_spawner");
        e.set("types", "runner_x nobody_here");
        doc.entities.insert(crate::editor::doc::EntityId(2), e);
        let found = editor_issues(&doc, Some(ini));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].code, "unknown-creature");
        assert_eq!(found[0].entity, Some(2));
        assert!(found[0].message.contains("nobody_here"));
        assert!(editor_issues(&doc, None).is_empty(), "no game: nothing to compare with");
        // a Studio graph's creature params
        let g = crate::tools::studio::graph::parse(r#"{"schema":"loner-strike/graph","version":3,"mode":{"id":"m","name":"M"},"nodes":[{"id":"a","type":"creature.spawn","params":{"kind":"Jo.Ghoul"}},{"id":"b","type":"creature.for_each","params":{"type":""}}]}"#).unwrap();
        assert_eq!(graph_types(&g).into_iter().collect::<Vec<_>>(), vec!["jo.ghoul"]);
    }

    #[test]
    fn summaries_read_plainly() {
        let s = summary(&builtin("turret").unwrap());
        assert!(s.starts_with("A") && s.contains("turret") && s.contains("shoots"), "{s}");
        let s = summary(&builtin("hound").unwrap());
        assert!(s.contains("guards its spot") && s.contains("35%"), "{s}");
    }

    #[test]
    #[ignore]
    fn sequences_of_real_models() {
        let Ok(hl) = std::env::var("LS_TEST_GAME") else { return };
        let p = Path::new(&hl).join("valve/models/zombie.mdl");
        if !p.exists() {
            return;
        }
        let v = sequences(&p, &Default::default(), false).unwrap();
        println!("{v:#}");
        assert!(v["picks"][1]["seq"].is_u64());
    }
}
