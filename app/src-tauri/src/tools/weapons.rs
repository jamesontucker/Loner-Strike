//! Weapon Studio (Tools > Studios): custom weapons for gm_customweapons (docs/WEAPONS.md).
//! The game's weapons.ini edited with real controls, which weapons each mode offers
//! (<mode>.weapons.ini), the HUD entry each weapon needs (sprites/weapon_lsw_<name>.txt), and
//! "try it" on the player's running game (`lsw_give`).
//!
//! The file is read the way the plugin reads it (`load_weapons` / `set_key` in
//! plugins/scripting/gm_customweapons.sma): sections are weapons, keys in order, numbers clamped,
//! comments cut at `;`, `#` or `//`, the base picked from the traits when it's `auto`. Saving
//! edits the file in place (a changed key keeps its line and comment, a new weapon is a new
//! section with what differs from the defaults), and community items' marked blocks
//! (`; >>> from <id>` … `; <<< end <id>`, tools/creaturepack.rs) are kept as they were.

use crate::i18n::Msg;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const TOOL: &str = "Weapon Studio";
pub const FILE_REL: &str = "addons/amxmodx/configs/gamemodes/weapons.ini";
pub const MODES_DIR: &str = "addons/amxmodx/configs/gamemodes";
const MAX_FILE: u64 = 1 << 20;
/// gm_customweapons' MAX_W: custom weapons on a server, all modes together
pub const MAX_WEAPONS: usize = 128;
/// the HUD's command weapon_lsw_<name> must fit the client's 32
pub const MAX_NAME: usize = 24;
pub const MAX_DISPLAY: usize = 47;
/// gm_customweapons' value[400]: the longest value it reads (a longer one is left out)
pub const MAX_VALUE: usize = 399;
const NO_GAME: &str = "Set up the game on this computer first.";
/// a worker thread that didn't come back (the panel gets it translated)
fn internal() -> String {
    crate::i18n::Msg::new("tools.internalError", "Something went wrong on Loner-Strike's side.").en()
}

pub const CLASSES: [&str; 6] = ["pistol", "smg", "shotgun", "rifle", "sniper", "mg"];
pub const FIRE_MODES: [&str; 5] = ["semi", "auto", "burst", "pump", "bolt"];
pub const SPREADS: [&str; 3] = ["laser", "cone", "pattern"];
pub const PROJECTILES: [&str; 5] = ["none", "bolt", "rocket", "grenade", "plasma"];
pub const EFFECTS: [&str; 5] = ["none", "tracer", "explode", "fire", "freeze"];
pub const TEAMS: [&str; 3] = ["any", "t", "ct"];
/// how a mode hands a weapon out (<mode>.weapons.ini)
pub const GIVES: [&str; 3] = ["buy", "spawn", "off"];

/// A stock weapon a custom one stands on. Mirrors BASES in gm_customweapons.sma.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Base {
    pub name: &'static str,
    pub class: &'static str,
    pub mode: &'static str,
    /// seconds between shots
    pub rate: f32,
    pub clip: u32,
    pub ammo_max: u32,
    /// 0 primary, 1 secondary
    pub slot: u8,
    pub speed: f32,
    /// the stock buy menu's team (0 both, 1 T, 2 CT)
    pub team: u8,
}

pub const BASES: &[Base] = &[
    Base { name: "ak47", class: "rifle", mode: "auto", rate: 0.0955, clip: 30, ammo_max: 90, slot: 0, speed: 221.0, team: 1 },
    Base { name: "m4a1", class: "rifle", mode: "auto", rate: 0.0875, clip: 30, ammo_max: 90, slot: 0, speed: 230.0, team: 2 },
    Base { name: "galil", class: "rifle", mode: "auto", rate: 0.0875, clip: 35, ammo_max: 90, slot: 0, speed: 240.0, team: 1 },
    Base { name: "famas", class: "rifle", mode: "auto", rate: 0.0825, clip: 25, ammo_max: 90, slot: 0, speed: 240.0, team: 2 },
    Base { name: "aug", class: "rifle", mode: "auto", rate: 0.0825, clip: 30, ammo_max: 90, slot: 0, speed: 240.0, team: 2 },
    Base { name: "sg552", class: "rifle", mode: "auto", rate: 0.0825, clip: 30, ammo_max: 90, slot: 0, speed: 235.0, team: 1 },
    Base { name: "mp5navy", class: "smg", mode: "auto", rate: 0.075, clip: 30, ammo_max: 120, slot: 0, speed: 250.0, team: 0 },
    Base { name: "p90", class: "smg", mode: "auto", rate: 0.066, clip: 50, ammo_max: 100, slot: 0, speed: 245.0, team: 0 },
    Base { name: "ump45", class: "smg", mode: "auto", rate: 0.1, clip: 25, ammo_max: 100, slot: 0, speed: 250.0, team: 0 },
    Base { name: "mac10", class: "smg", mode: "auto", rate: 0.07, clip: 30, ammo_max: 100, slot: 0, speed: 250.0, team: 1 },
    Base { name: "tmp", class: "smg", mode: "auto", rate: 0.07, clip: 30, ammo_max: 120, slot: 0, speed: 250.0, team: 2 },
    Base { name: "m249", class: "mg", mode: "auto", rate: 0.1, clip: 100, ammo_max: 200, slot: 0, speed: 220.0, team: 0 },
    Base { name: "m3", class: "shotgun", mode: "pump", rate: 0.875, clip: 8, ammo_max: 32, slot: 0, speed: 230.0, team: 0 },
    Base { name: "xm1014", class: "shotgun", mode: "semi", rate: 0.25, clip: 7, ammo_max: 32, slot: 0, speed: 240.0, team: 0 },
    Base { name: "awp", class: "sniper", mode: "bolt", rate: 1.45, clip: 10, ammo_max: 30, slot: 0, speed: 210.0, team: 0 },
    Base { name: "scout", class: "sniper", mode: "bolt", rate: 1.25, clip: 10, ammo_max: 90, slot: 0, speed: 260.0, team: 0 },
    Base { name: "g3sg1", class: "sniper", mode: "semi", rate: 0.25, clip: 20, ammo_max: 90, slot: 0, speed: 210.0, team: 1 },
    Base { name: "sg550", class: "sniper", mode: "semi", rate: 0.25, clip: 30, ammo_max: 90, slot: 0, speed: 210.0, team: 2 },
    Base { name: "deagle", class: "pistol", mode: "semi", rate: 0.3, clip: 7, ammo_max: 35, slot: 1, speed: 250.0, team: 0 },
    Base { name: "usp", class: "pistol", mode: "semi", rate: 0.225, clip: 12, ammo_max: 100, slot: 1, speed: 250.0, team: 0 },
    Base { name: "glock18", class: "pistol", mode: "semi", rate: 0.2, clip: 20, ammo_max: 120, slot: 1, speed: 250.0, team: 0 },
    Base { name: "p228", class: "pistol", mode: "semi", rate: 0.2, clip: 13, ammo_max: 52, slot: 1, speed: 250.0, team: 0 },
    Base { name: "fiveseven", class: "pistol", mode: "semi", rate: 0.2, clip: 20, ammo_max: 100, slot: 1, speed: 250.0, team: 2 },
    Base { name: "elite", class: "pistol", mode: "semi", rate: 0.12, clip: 30, ammo_max: 120, slot: 1, speed: 250.0, team: 1 },
];

pub fn base(name: &str) -> Option<&'static Base> {
    let n = name.trim().to_ascii_lowercase();
    let n = n.strip_prefix("weapon_").unwrap_or(&n);
    BASES.iter().find(|b| b.name == n)
}

/// One custom weapon, as the game would use it. Field names are the file's keys (`name` is the
/// section; the file's `name =` is `display`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Weapon {
    pub name: String,
    pub display: String,
    /// "auto" or a stock weapon
    pub base: String,
    pub class: String,
    pub model_v: String,
    pub model_p: String,
    pub model_w: String,
    /// one or two sounds under sound/, space between
    pub snd_fire: String,
    pub snd_reload: String,
    pub damage: f32,
    pub headshot: f32,
    pub range_mod: f32,
    pub range: f32,
    pub clip: f32,
    pub reserve: f32,
    pub rate: f32,
    pub reload: f32,
    pub recoil: f32,
    pub spread: String,
    pub spread_deg: f32,
    pub pellets: f32,
    /// "yaw pitch, yaw pitch, ..." in degrees
    pub pattern: String,
    pub fire_mode: String,
    pub burst: f32,
    pub projectile: String,
    pub proj_speed: f32,
    pub proj_gravity: f32,
    pub proj_model: String,
    pub effect: String,
    pub effect_radius: f32,
    pub effect_damage: f32,
    /// the holder's walk speed (0 = the base's)
    pub speed: f32,
    pub zoom: f32,
    pub cost: f32,
    pub ammo_cost: f32,
    pub team: String,
    /// mode ids, space between ("" = every mode that takes custom weapons)
    pub modes: String,
    /// the HUD sprite (sprites/....spr; "" = the base's own icon)
    pub hud: String,
    /// the creative layer's keys (weaponlayer.rs: effects, physics, hitscan, behaviors, items),
    /// as the file writes them; a key left out is the game's default
    pub more: std::collections::BTreeMap<String, String>,
}

impl Default for Weapon {
    fn default() -> Self {
        defaults("")
    }
}

/// The plugin's defaults (gm_customweapons.sma `defaults`).
pub fn defaults(name: &str) -> Weapon {
    Weapon {
        name: name.into(),
        display: name.into(),
        base: "auto".into(),
        class: "rifle".into(),
        model_v: String::new(),
        model_p: String::new(),
        model_w: String::new(),
        snd_fire: String::new(),
        snd_reload: String::new(),
        damage: 30.0,
        headshot: 4.0,
        range_mod: 0.97,
        range: 8192.0,
        clip: 30.0,
        reserve: 90.0,
        rate: 0.1,
        reload: 2.5,
        recoil: 1.0,
        spread: "cone".into(),
        spread_deg: 1.5,
        pellets: 1.0,
        pattern: String::new(),
        fire_mode: "auto".into(),
        burst: 3.0,
        projectile: "none".into(),
        proj_speed: 2000.0,
        proj_gravity: 0.0,
        proj_model: String::new(),
        effect: "none".into(),
        effect_radius: 0.0,
        effect_damage: 0.0,
        speed: 0.0,
        zoom: 0.0,
        cost: 2500.0,
        ammo_cost: 60.0,
        team: "any".into(),
        modes: String::new(),
        hud: String::new(),
        more: Default::default(),
    }
}

/// The keys a weapon is written with, in the order a new section lists them.
pub const KEYS: &[&str] = &[
    "name", "base", "class", "model_v", "model_p", "model_w", "snd_fire", "snd_reload", "damage", "headshot", "range_mod", "range", "clip", "reserve",
    "rate", "reload", "recoil", "spread", "spread_deg", "pellets", "pattern", "fire_mode", "burst", "projectile", "proj_speed", "proj_gravity",
    "proj_model", "effect", "effect_radius", "effect_damage", "speed", "zoom", "cost", "ammo_cost", "team", "modes", "hud",
];

/// Numbers, the range the plugin keeps them in, and whether it reads a whole number.
pub const RANGES: &[(&str, f32, f32, bool)] = &[
    ("damage", 0.0, 1000.0, false),
    ("headshot", 1.0, 10.0, false),
    ("range_mod", 0.5, 1.0, false),
    ("range", 64.0, 8192.0, false),
    ("clip", 1.0, 250.0, true),
    ("reserve", 0.0, 250.0, true),
    ("rate", 0.03, 5.0, false),
    ("reload", 0.2, 10.0, false),
    ("recoil", 0.0, 5.0, false),
    ("spread_deg", 0.0, 45.0, false),
    ("pellets", 1.0, 20.0, true),
    ("burst", 2.0, 10.0, true),
    ("proj_speed", 100.0, 6000.0, false),
    ("proj_gravity", 0.0, 2.0, false),
    ("effect_radius", 0.0, 1000.0, false),
    ("effect_damage", 0.0, 1000.0, false),
    ("speed", 0.0, 400.0, false),
    ("zoom", 0.0, 2.0, true),
    ("cost", 0.0, 16000.0, true),
    ("ammo_cost", 0.0, 16000.0, true),
];

fn range_of(key: &str) -> Option<(f32, f32, bool)> {
    RANGES.iter().find(|r| r.0 == key).map(|r| (r.1, r.2, r.3))
}

/// The words a choice key takes.
fn choices(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        "class" => &CLASSES,
        "fire_mode" => &FIRE_MODES,
        "spread" => &SPREADS,
        "projectile" => &PROJECTILES,
        "effect" => &EFFECTS,
        "team" => &TEAMS,
        _ => return None,
    })
}

/// atof as the plugin's str_to_float reads it: a leading number, else 0.
fn atof(s: &str) -> f32 {
    let t = s.trim();
    let mut end = 0;
    let b = t.as_bytes();
    let mut seen_dot = false;
    for (i, c) in b.iter().enumerate() {
        if c.is_ascii_digit() || (i == 0 && (*c == b'-' || *c == b'+')) || (*c == b'.' && !seen_dot) {
            if *c == b'.' {
                seen_dot = true;
            }
            end = i + 1;
        } else {
            break;
        }
    }
    t[..end].parse().unwrap_or(0.0)
}

/// A number as weapons.ini writes it: up to 4 decimals, so a fire rate like the AK-47's 0.0955
/// (or the M4A1's 0.0875) is kept as typed, not rounded to 0.095 / 0.088 on save.
pub fn fmt_num(v: f32) -> String {
    let r = (v as f64 * 10000.0).round() / 10000.0;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        let s = format!("{r:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl Weapon {
    /// A key's value as the file writes it.
    pub fn get(&self, key: &str) -> String {
        let n = |v: f32| fmt_num(v);
        match key {
            "name" => self.display.clone(),
            "base" => self.base.clone(),
            "class" => self.class.clone(),
            "model_v" => self.model_v.clone(),
            "model_p" => self.model_p.clone(),
            "model_w" => self.model_w.clone(),
            "snd_fire" => self.snd_fire.clone(),
            "snd_reload" => self.snd_reload.clone(),
            "damage" => n(self.damage),
            "headshot" => n(self.headshot),
            "range_mod" => n(self.range_mod),
            "range" => n(self.range),
            "clip" => n(self.clip),
            "reserve" => n(self.reserve),
            "rate" => n(self.rate),
            "reload" => n(self.reload),
            "recoil" => n(self.recoil),
            "spread" => self.spread.clone(),
            "spread_deg" => n(self.spread_deg),
            "pellets" => n(self.pellets),
            "pattern" => self.pattern.clone(),
            "fire_mode" => self.fire_mode.clone(),
            "burst" => n(self.burst),
            "projectile" => self.projectile.clone(),
            "proj_speed" => n(self.proj_speed),
            "proj_gravity" => n(self.proj_gravity),
            "proj_model" => self.proj_model.clone(),
            "effect" => self.effect.clone(),
            "effect_radius" => n(self.effect_radius),
            "effect_damage" => n(self.effect_damage),
            "speed" => n(self.speed),
            "zoom" => n(self.zoom),
            "cost" => n(self.cost),
            "ammo_cost" => n(self.ammo_cost),
            "team" => self.team.clone(),
            "modes" => self.modes.clone(),
            "hud" => self.hud.clone(),
            k => self.more.get(k).cloned().unwrap_or_default(),
        }
    }

    fn num_mut(&mut self, key: &str) -> Option<&mut f32> {
        Some(match key {
            "damage" => &mut self.damage,
            "headshot" => &mut self.headshot,
            "range_mod" => &mut self.range_mod,
            "range" => &mut self.range,
            "clip" => &mut self.clip,
            "reserve" => &mut self.reserve,
            "rate" => &mut self.rate,
            "reload" => &mut self.reload,
            "recoil" => &mut self.recoil,
            "spread_deg" => &mut self.spread_deg,
            "pellets" => &mut self.pellets,
            "burst" => &mut self.burst,
            "proj_speed" => &mut self.proj_speed,
            "proj_gravity" => &mut self.proj_gravity,
            "effect_radius" => &mut self.effect_radius,
            "effect_damage" => &mut self.effect_damage,
            "speed" => &mut self.speed,
            "zoom" => &mut self.zoom,
            "cost" => &mut self.cost,
            "ammo_cost" => &mut self.ammo_cost,
            _ => return None,
        })
    }

    /// Sets a key the way the plugin's set_key does (clamped, a choice it doesn't know keeps
    /// what was there).
    pub fn set(&mut self, key: &str, value: &str) {
        let k = canonical(key);
        // (one line a value, always: control characters out, so nothing can start a new key or
        // [section] in weapons.ini, whatever the UI, MCP or a package sends)
        let clean: String = value.chars().filter(|c| !c.is_control()).collect();
        let v = clean.trim();
        if let Some((lo, hi, int)) = range_of(k) {
            let mut x = atof(v);
            if int {
                x = x.trunc();
            }
            if let Some(f) = self.num_mut(k) {
                *f = x.clamp(lo, hi);
            }
            return;
        }
        if let Some(words) = choices(k) {
            if let Some(w) = words.iter().find(|w| w.eq_ignore_ascii_case(v)) {
                let w = w.to_string();
                match k {
                    "class" => self.class = w,
                    "fire_mode" => self.fire_mode = w,
                    "spread" => self.spread = w,
                    "projectile" => self.projectile = w,
                    "effect" => self.effect = w,
                    "team" => self.team = w,
                    _ => {}
                }
            } else if k == "team" {
                self.team = "any".into();
            }
            return;
        }
        let v = v.to_string();
        match k {
            "name" => self.display = v,
            "base" => self.base = v,
            "model_v" => self.model_v = v,
            "model_p" => self.model_p = v,
            "model_w" => self.model_w = v,
            "snd_fire" => self.snd_fire = v,
            "snd_reload" => self.snd_reload = v,
            "pattern" => self.pattern = v,
            "proj_model" => self.proj_model = v,
            "modes" => self.modes = v,
            "hud" => self.hud = v,
            k if super::weaponlayer::is_key(k) => {
                let n = super::weaponlayer::normalize(k, &v);
                if n.is_empty() {
                    self.more.remove(k);
                } else {
                    self.more.insert(k.to_string(), n);
                }
            }
            _ => {}
        }
    }

    /// Every key, the base ones then the creative layer's, in the order a section writes them.
    pub fn all_keys() -> Vec<&'static str> {
        KEYS.iter().copied().chain(super::weaponlayer::keys().into_iter().map(|k| k.key)).collect()
    }

    /// Is this an item or power-up (kind = item) rather than a weapon in hand?
    pub fn is_item(&self) -> bool {
        self.more.get("kind").map(|k| k == "item").unwrap_or(false)
    }

    /// A part: only a projectile another weapon splits into (not in menus, not given).
    pub fn is_part(&self) -> bool {
        self.more.get("part").map(|k| k == "1").unwrap_or(false)
    }

    /// As the game would hold it after reading these values back.
    pub fn settled(&self) -> Weapon {
        let mut w = defaults(&self.name);
        for k in Weapon::all_keys() {
            w.set(k, &self.get(k));
        }
        w
    }

    /// The pattern's offsets (yaw, pitch) as the plugin reads them (12 at most).
    pub fn pattern_points(&self) -> Vec<(f32, f32)> {
        self.pattern
            .split(',')
            .filter_map(|p| {
                let mut it = p.split_whitespace();
                let y = it.next()?;
                let pi = it.next().unwrap_or("0");
                Some((atof(y).clamp(-45.0, 45.0), atof(pi).clamp(-45.0, 45.0)))
            })
            .take(12)
            .collect()
    }

    /// Bullets per shot, as the plugin fires them.
    pub fn pellets_fired(&self) -> u32 {
        if self.spread == "pattern" {
            self.pattern_points().len().max(1) as u32
        } else {
            self.pellets as u32
        }
    }
}

fn canonical(key: &str) -> &str {
    match key {
        "display" => "name",
        _ => key,
    }
}

/// The base a weapon stands on and why: the one written, or the stock weapon of its class and
/// fire mode whose time between shots is closest (gm_customweapons.sma `pick_base`; the two
/// must agree, tests below hold them to the same table).
pub fn pick_base(w: &Weapon) -> (&'static Base, bool) {
    if let Some(b) = base(&w.base) {
        return (b, false);
    }
    let mode = if w.fire_mode == "burst" { "auto" } else { w.fire_mode.as_str() };
    let mut best: Option<(&'static Base, f32)> = None;
    for b in BASES.iter().filter(|b| b.name != "elite") {
        let mut score = (b.rate - w.rate).abs() / w.rate.max(0.05);
        if b.class != w.class {
            score += 10.0;
        }
        if mode != b.mode && !(mode == "semi" && b.mode == "auto" && w.class != "pistol") {
            score += 3.0;
        }
        if w.team == "t" && ["m4a1", "famas", "aug"].contains(&b.name) {
            score += 0.5;
        }
        if w.team == "ct" && ["ak47", "galil", "sg552"].contains(&b.name) {
            score += 0.5;
        }
        // (the first of equal scores, as the plugin's strict "<")
        if best.map(|(_, s)| score < s).unwrap_or(true) {
            best = Some((b, score));
        }
    }
    (best.map(|(b, _)| b).unwrap_or(&BASES[0]), true)
}

/// What the player would see: damage per second at the muzzle, a one-line summary.
pub fn summary(w: &Weapon) -> String {
    let (b, auto) = pick_base(w);
    let pellets = w.pellets_fired();
    let dps = w.damage * pellets as f32 / w.rate.max(0.03);
    let spread = match w.spread.as_str() {
        "laser" => "dead accurate".to_string(),
        "pattern" => format!("a {pellets}-pellet pattern"),
        _ if pellets > 1 => format!("{pellets} pellets in a {}° cone", fmt_num(w.spread_deg)),
        _ => format!("a {}° cone", fmt_num(w.spread_deg)),
    };
    let shot = if w.projectile != "none" { format!("{} projectiles at {} u/s", w.projectile, fmt_num(w.proj_speed)) } else { spread };
    format!(
        "{} {}, {} damage, {} rounds a minute ({} damage a second), {}/{} rounds, {}. Stands on the {}{}.",
        w.fire_mode,
        w.class,
        fmt_num(w.damage),
        fmt_num((60.0 / w.rate.max(0.03)).round()),
        fmt_num(dps.round()),
        fmt_num(w.clip),
        fmt_num(w.reserve),
        shot,
        b.name,
        if auto { " (picked from its traits)" } else { "" }
    )
}

// ---- the file ----------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Line {
    Other,
    Section(String),
    /// key, value, where the value sits (start, end before the comment)
    Key { key: String, value: String, at: (usize, usize) },
}

fn comment_at(line: &str) -> usize {
    let b = line.as_bytes();
    for i in 0..b.len() {
        if b[i] == b';' || b[i] == b'#' || (b[i] == b'/' && b.get(i + 1) == Some(&b'/')) {
            return i;
        }
    }
    b.len()
}

fn classify(raw: &str) -> Line {
    let line = raw.trim_end_matches(['\r', '\n']);
    let c = comment_at(line);
    let body = &line[..c];
    let t = body.trim_matches([' ', '\t']);
    if t.is_empty() {
        return Line::Other;
    }
    if let Some(rest) = t.strip_prefix('[') {
        let name = rest.split(']').next().unwrap_or("");
        return Line::Section(name.trim().to_ascii_lowercase());
    }
    let Some(eq) = body.find('=') else { return Line::Other };
    let key = body[..eq].trim_matches([' ', '\t']).to_ascii_lowercase();
    let after = &body[eq + 1..];
    let lead = after.len() - after.trim_start_matches([' ', '\t']).len();
    let value = after.trim_matches([' ', '\t']).to_string();
    let start = eq + 1 + lead;
    Line::Key { key, value: value.clone(), at: (start, start + value.len()) }
}

fn lines_of(text: &str) -> (Vec<String>, bool, bool) {
    let crlf = text.contains("\r\n");
    let final_nl = text.is_empty() || text.ends_with('\n');
    let body = text.strip_suffix('\n').unwrap_or(text);
    let lines = if text.is_empty() { vec![] } else { body.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect() };
    (lines, crlf, final_nl)
}

fn join_lines(lines: &[String], crlf: bool, final_nl: bool) -> String {
    let nl = if crlf { "\r\n" } else { "\n" };
    let mut s = lines.join(nl);
    if final_nl && !lines.is_empty() {
        s.push_str(nl);
    }
    s
}

/// A weapon section name the plugin takes.
pub fn valid_name(n: &str) -> bool {
    !n.is_empty() && n.len() <= MAX_NAME && n.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// The weapons the plugin would have from this text, in order (MAX_WEAPONS at most; a repeated section
/// adds to the first).
pub fn parse(text: &str) -> Vec<Weapon> {
    let mut out: Vec<Weapon> = Vec::new();
    let mut cur: Option<usize> = None;
    for raw in text.lines() {
        match classify(raw) {
            Line::Section(name) => {
                cur = None;
                if !valid_name(&name) {
                    continue;
                }
                if let Some(i) = out.iter().position(|w| w.name == name) {
                    cur = Some(i);
                } else if out.len() < MAX_WEAPONS {
                    out.push(defaults(&name));
                    cur = Some(out.len() - 1);
                }
            }
            Line::Key { key, value, .. } => {
                if let Some(i) = cur {
                    out[i].set(&key, &value);
                }
            }
            Line::Other => {}
        }
    }
    out
}

/// The text with these weapons (and only these) in the player's part: changed keys edited in
/// place, new weapons appended with what differs from the defaults, gone ones removed.
pub fn write(old: &str, list: &[Weapon]) -> String {
    let (mut lines, crlf, final_nl) = lines_of(old);
    let had = parse(old);
    // sections in the file: (name, header, end)
    let sections = |lines: &[String]| -> Vec<(String, usize, usize)> {
        let mut out: Vec<(String, usize, usize)> = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            if let Line::Section(n) = classify(l) {
                if let Some(last) = out.last_mut() {
                    last.2 = i;
                }
                out.push((n, i, lines.len()));
            }
        }
        out
    };
    // gone weapons: their sections out (from the end, so the indexes hold)
    for (name, from, to) in sections(&lines).into_iter().rev() {
        if valid_name(&name) && !list.iter().any(|w| w.name == name) {
            // keep comment lines right before the next section with it
            let mut end = to;
            while end > from + 1 && lines[end - 1].trim().is_empty() {
                end -= 1;
            }
            lines.drain(from..end.max(from + 1));
            if from < lines.len() && from > 0 && lines[from].trim().is_empty() && lines[from - 1].trim().is_empty() {
                lines.remove(from);
            }
        }
    }
    for w in list {
        let w = w.settled();
        let old_w = had.iter().find(|x| x.name == w.name);
        let found = sections(&lines).into_iter().find(|s| s.0 == w.name);
        match found {
            Some(_) => {
                let was = old_w.cloned().unwrap_or_else(|| defaults(&w.name));
                for k in Weapon::all_keys() {
                    let k = &k;
                    let now = w.get(k);
                    if now == was.get(k) {
                        continue;
                    }
                    // (bounds again each key: an added line moves the section's end)
                    let Some((_, from, to)) = sections(&lines).into_iter().find(|s| s.0 == w.name) else { break };
                    let mut at_line: Option<usize> = None;
                    let mut last_key = from;
                    for (i, line) in lines.iter().enumerate().take(to).skip(from + 1) {
                        if let Line::Key { key, .. } = classify(line) {
                            if canonical(&key) == *k {
                                at_line = Some(i);
                            }
                            last_key = i;
                        }
                    }
                    match at_line {
                        // (a creative-layer key back to its default: its line goes)
                        Some(i) if now.is_empty() && super::weaponlayer::is_key(k) => {
                            lines.remove(i);
                        }
                        Some(i) => {
                            if let Line::Key { at, .. } = classify(&lines[i]) {
                                let l = &lines[i];
                                lines[i] = format!("{}{}{}", &l[..at.0], now, &l[at.1..]);
                            }
                        }
                        None => {
                            let pad = 12usize.saturating_sub(k.len());
                            lines.insert(last_key + 1, format!("{k}{} = {now}", " ".repeat(pad)));
                        }
                    }
                }
            }
            None => {
                if lines.last().map(|l| !l.trim().is_empty()).unwrap_or(false) {
                    lines.push(String::new());
                }
                lines.push(format!("[{}]", w.name));
                let d = defaults(&w.name);
                for k in Weapon::all_keys() {
                    let k = &k;
                    let v = w.get(k);
                    // name, base and class always: the section reads on its own
                    if v != d.get(k) || ["name", "base", "class"].contains(k) {
                        let pad = 12usize.saturating_sub(k.len());
                        lines.push(format!("{k}{} = {v}", " ".repeat(pad)));
                    }
                }
            }
        }
    }
    join_lines(&lines, crlf, final_nl || !lines.is_empty())
}

const HEAD: &str = "; weapons.ini: custom weapons for gm_customweapons (docs/WEAPONS.md). Made in Tools > Weapon Studio; edit freely.\n; Each [section] is a weapon: a stock weapon (base) dressed up with its own models, sounds, damage, ammo and timing.\n";

// ---- checking ----------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// the weapon ("" = the whole list)
    pub at: String,
    /// the key it's about ("" = the weapon)
    pub field: String,
    pub text: String,
    pub error: bool,
}

// (the text's key and values beside it, so the panel shows it in the app's language)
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

fn problem(at: &str, field: &str, text: impl Into<String>, error: bool) -> Problem {
    Problem { at: at.into(), field: field.into(), text: text.into(), error }
}

pub fn name_problem(n: &str) -> Option<String> {
    if n.is_empty() {
        return Some(Msg::new("tools.weapons.check.giveName", "Give it a name.").en());
    }
    if n.len() > MAX_NAME {
        return Some(Msg::new("tools.weapons.check.nameLength", "Keep the name to {{max}} characters (the HUD's weapon_lsw_ name has to fit).").arg("max", MAX_NAME).en());
    }
    if !n.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
        return Some(Msg::new("tools.weapons.check.nameChars", "Use small letters, digits and _ only (commands and plugins name it).").en());
    }
    if base(n).is_some() {
        return Some(Msg::new("tools.weapons.check.nameStock", "That's a stock weapon's name: pick another.").en());
    }
    None
}

/// Why a shown name doesn't fit: the game counts bytes, so `max` English letters, but half as many
/// Cyrillic or a third as many Chinese ones (more would be cut off in the middle of a letter).
pub fn shown_too_long(v: &str, max: usize) -> Option<String> {
    if v.len() <= max {
        return None;
    }
    Some(if v.chars().count() > max {
        Msg::new("tools.classes.shownLong", "Keep it to {{max}} characters.").arg("max", max).en()
    } else {
        Msg::new("tools.weapons.shownBytes", "That's too long for the game. It has room for {{max}} plain letters (A to Z), or about {{half}} with accents or in Cyrillic or Greek, or {{third}} in Chinese, Japanese or Korean.").arg("max", max).arg("half", max / 2).arg("third", max / 3).en()
    })
}

/// A note on a shown name in letters the game's own text can't draw (docs/notes/I18N-SCRIPTS.md):
/// it's saved as it was typed, but players see boxes, or the letters in the wrong order.
pub fn shown_undrawn(v: &str) -> Option<String> {
    let undrawn = |c: char| {
        matches!(c as u32,
            0x0530..=0x08FF // Armenian, Hebrew, Arabic
            | 0x0900..=0x0DFF // Devanagari and India's other scripts
            | 0x0E00..=0x0E7F // Thai
            | 0x10A0..=0x10FF | 0x1C90..=0x1CBF // Georgian
            | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC // Hebrew and Arabic again
            | 0x1F000.. // emoji
        )
    };
    v.chars().any(undrawn).then(|| crate::i18n::Msg::new("tools.weapons.shownUndrawn", "The game can't draw some of these letters: players see boxes, or the letters in the wrong order. English, accented, Greek, Cyrillic, Chinese, Japanese and Korean letters work.").en())
}

fn file_ok(p: &str, dir: &str, ext: &str) -> bool {
    safe_rel(p) && p.to_ascii_lowercase().starts_with(&format!("{dir}/")) && p.to_ascii_lowercase().ends_with(ext) && p.len() < 96
}

/// What's wrong with these weapons, before anything is written. Errors stop a save; notes don't.
pub fn check(list: &[Weapon]) -> Vec<Problem> {
    check_with(list, &[])
}

/// `check` for the player's own weapons: also no name the shared ones use (gb<id>_...), which would
/// merge with an installed one of that name (packages' own weapons are checked with `check_with`).
pub fn check_own(list: &[Weapon]) -> Vec<Problem> {
    let mut out = check(list);
    for w in list.iter().filter(|w| super::weaponkind::is_shared_name(&w.name)) {
        out.push(problem(&w.name, "name", Msg::new("tools.weapons.check.nameShared", "Names starting with gb and digits are for shared weapons: pick another."), true));
    }
    out
}

/// `check`, for a list whose weapons may also name these (they come on their own).
pub fn check_with(list: &[Weapon], others: &[String]) -> Vec<Problem> {
    let mut out = Vec::new();
    if list.len() > MAX_WEAPONS {
        out.push(problem("", "", Msg::new("tools.weapons.check.tooMany", "The game takes {{max}} custom weapons: remove some.").arg("max", MAX_WEAPONS), true));
    }
    for (i, w) in list.iter().enumerate() {
        let at = w.name.as_str();
        if let Some(t) = name_problem(&w.name) {
            out.push(problem(at, "name", t, true));
        }
        if list[..i].iter().any(|x| x.name == w.name) {
            out.push(problem(at, "name", Msg::new("tools.weapons.check.nameTwice", "Two weapons have this name."), true));
        }
        if w.display.trim().is_empty() {
            out.push(problem(at, "display", Msg::new("tools.weapons.check.giveShown", "Give it a name players see."), true));
        } else if let Some(t) = shown_too_long(&w.display, MAX_DISPLAY) {
            out.push(problem(at, "display", t, true));
        } else if w.display.contains(['"', ';', '%', '[', ']', '=', '|']) || w.display.chars().any(char::is_control) {
            out.push(problem(at, "display", crate::i18n::Msg::new("tools.weapons.displayChars", "The shown name can't have \" ; % [ ] = | or line breaks.").en(), true));
        }
        if let Some(t) = shown_undrawn(&w.display) {
            out.push(problem(at, "display", t, false));
        }
        if w.base != "auto" && base(&w.base).is_none() {
            out.push(problem(at, "base", Msg::new("tools.weapons.check.baseUnknown", "{{base}} isn't a stock weapon.").arg("base", &w.base), true));
        }
        for (k, v) in [("model_v", &w.model_v), ("model_p", &w.model_p), ("model_w", &w.model_w), ("proj_model", &w.proj_model)] {
            if !v.is_empty() && !file_ok(v, "models", ".mdl") && !(k == "proj_model" && file_ok(v, "sprites", ".spr")) {
                out.push(problem(at, k, Msg::new("tools.weapons.check.modelPath", "A model is a file under models/ ending in .mdl (plain names, no spaces)."), true));
            }
        }
        if !w.hud.is_empty() && !file_ok(&w.hud, "sprites", ".spr") {
            out.push(problem(at, "hud", Msg::new("tools.weapons.check.hudPath", "The HUD picture is a sprite under sprites/ ending in .spr."), true));
        }
        for (k, v) in [("snd_fire", &w.snd_fire), ("snd_reload", &w.snd_reload)] {
            let n = v.split_whitespace().count();
            if (k == "snd_fire" && n > 2) || (k == "snd_reload" && n > 1) {
                out.push(problem(at, k, if k == "snd_fire" { Msg::new("tools.weapons.check.fireSounds", "Up to two fire sounds.") } else { Msg::new("tools.weapons.check.reloadSound", "One reload sound.") }, true));
            }
            if v.split_whitespace().any(|s| !super::creatures::safe_sound(s)) {
                out.push(problem(at, k, Msg::new("tools.weapons.check.soundPath", "A sound is a .wav under sound/ (written without sound/)."), true));
            }
        }
        for (k, lo, hi, _) in RANGES {
            let v = w.get(k);
            let x: f32 = v.parse().unwrap_or(f32::NAN);
            if !x.is_finite() {
                out.push(problem(at, k, Msg::new("tools.weapons.check.number", "Type a number."), true));
            } else if x < *lo || x > *hi {
                out.push(problem(at, k, Msg::new("tools.classes.outOfRange", "The game keeps this between {{min}} and {{max}}.").arg("min", fmt_num(*lo)).arg("max", fmt_num(*hi)), false));
            }
        }
        for k in ["class", "fire_mode", "spread", "projectile", "effect", "team"] {
            let v = w.get(k);
            if !choices(k).unwrap().contains(&v.as_str()) {
                out.push(problem(at, k, Msg::new("tools.weapons.check.unknownWord", "{{word}} isn't one the game knows.").arg("word", &v), true));
            }
        }
        if w.spread == "pattern" && w.pattern_points().is_empty() {
            out.push(problem(at, "pattern", Msg::new("tools.weapons.check.patternEmpty", "A pattern needs at least one point (\"yaw pitch\", in degrees)."), true));
        }
        if w.effect == "explode" && w.effect_radius < 32.0 {
            out.push(problem(at, "effect_radius", Msg::new("tools.weapons.check.blastRadius", "An explosion needs a radius (32 or more)."), false));
        }
        if w.fire_mode == "auto" && w.rate >= 0.6 {
            out.push(problem(at, "rate", Msg::new("tools.weapons.check.slowAuto", "That's slow for an automatic: semi or bolt may suit it."), false));
        }
        // (no note for a pace far from the base's: gm_customweapons turns the client's own weapon prediction
        // off while a custom weapon is in hand, so the base's timing never shows; what's left, a shot shown
        // a ping late online, is every custom weapon's, said on the Fire rate field)
        if w.modes.split([' ', ',']).filter(|m| !m.is_empty()).any(|m| !mode_ok(m)) {
            out.push(problem(at, "modes", Msg::new("tools.weapons.check.modeIds", "Mode ids are small letters, digits and _, space between."), true));
        }
        // (gm_customweapons reads a value of 399 characters at most: a longer one is left out whole)
        for k in Weapon::all_keys() {
            if w.get(k).len() > MAX_VALUE {
                out.push(problem(at, k, Msg::new("tools.weapons.check.valueLong", "Too long for the game: it reads {{max}} characters of a value.").arg("max", MAX_VALUE), true));
            }
        }
        // the creative layer: effects, physics, behaviors, items
        let names: Vec<&str> = list.iter().map(|x| x.name.as_str()).chain(others.iter().map(String::as_str)).collect();
        out.extend(super::weaponlayer::check(at, &w.more, &names, w.is_item()));
        if w.more.contains_key("proj_split") && w.projectile == "none" {
            out.push(problem(at, "proj_split", Msg::new("tools.weapons.check.splitNeedsProjectile", "Only a projectile splits: pick a projectile first."), false));
        }
        if let Some(c) = w.more.get("proj_split").and_then(|c| list.iter().find(|x| &x.name == c)) {
            if !c.is_part() {
                out.push(problem(at, "proj_split", Msg::new("tools.weapons.check.splitNotPart", "{{name}} is also a weapon of its own: mark it as a part so it isn't sold or given.").arg("name", &c.name), false));
            }
        }
        if w.is_item() && w.more.keys().all(|k| k != "on_use" && k != "on_pickup") {
            out.push(problem(at, "on_pickup", Msg::new("tools.weapons.check.itemDoesNothing", "An item does something when it's picked up or used: add a behavior."), false));
        }
    }
    out
}

// ---- files a weapon names (safe paths) -------------------------------------------------------------

/// A game file a weapon may name, write or remove: a relative path under models/ (.mdl), sound/
/// (.wav), sprites/ (.spr, or its HUD entry weapon_lsw_<name>.txt), plain parts only: never
/// absolute, no drive letter or `:`, no backslash, no `..`, no spaces (lists of files have those
/// between them), no names Windows can't hold.
pub fn safe_rel(rel: &str) -> bool {
    let low = rel.to_ascii_lowercase();
    let parts: Vec<&str> = rel.split('/').collect();
    let kind_ok = (low.starts_with("models/") && low.ends_with(".mdl"))
        || (low.starts_with("sound/") && low.ends_with(".wav"))
        || (low.starts_with("sprites/") && low.ends_with(".spr"))
        || (parts.len() == 2 && low.starts_with("sprites/weapon_lsw_") && low.ends_with(".txt") && valid_name(&low["sprites/weapon_lsw_".len()..low.len() - 4]));
    kind_ok
        && !rel.starts_with('/')
        && !rel.contains(['\\', ':'])
        && !rel.contains(char::is_whitespace)
        && (2..=6).contains(&parts.len())
        && rel.len() <= 120
        && parts.iter().all(|p| *p != ".." && *p != "." && crate::content::safe_part(p) && !crate::setup::record::windows_unsafe(p))
}

/// `rel` under `base` when it's a safe path and stays inside `base` after links are followed
/// (the deepest folder of it that exists is resolved).
pub fn inside(base: &Path, rel: &str) -> Option<PathBuf> {
    if !safe_rel(rel) {
        return None;
    }
    let root = std::fs::canonicalize(base).ok()?;
    let p = base.join(rel);
    let mut probe = p.clone();
    while !probe.exists() {
        probe = probe.parent()?.to_path_buf();
    }
    std::fs::canonicalize(&probe).ok()?.starts_with(&root).then_some(p)
}

// ---- the HUD entry ------------------------------------------------------------------------------

/// sprites/weapon_lsw_<name>.txt: the base's own entry, with the custom sprite (one frame, the
/// whole picture) for the weapon list when there is one.
pub fn hud_txt(w: &Weapon, stock: Option<&str>) -> String {
    let (b, _) = pick_base(w);
    let mut lines: Vec<String> = match stock {
        Some(t) => t.lines().map(str::to_string).filter(|l| !l.trim().is_empty()).collect(),
        None => vec![
            "6".into(),
            "weapon\t\t\t640 640hud1\t0\t0\t170\t45".into(),
            "weapon_s\t\t640 640hud4\t0\t0\t170\t45".into(),
            "ammo\t\t\t640 640hud7\t0\t72\t24\t24".into(),
            "crosshair\t\t640 crosshairs\t24\t0\t24\t24".into(),
            "autoaim\t\t\t640 crosshairs\t0\t72\t24\t24".into(),
            "zoom\t\t\t640 sniper_scope\t0\t0\t256\t256".into(),
        ],
    };
    if !w.hud.is_empty() {
        let sheet = w.hud.trim_start_matches("sprites/").trim_end_matches(".spr");
        for l in lines.iter_mut() {
            let mut it = l.split_whitespace();
            let (Some(kind), Some(res)) = (it.next(), it.next()) else { continue };
            if kind == "weapon" || kind == "weapon_s" {
                let (wd, ht) = if res == "320" { (80, 20) } else { (170, 45) };
                *l = format!("{kind}\t\t\t{res} {sheet}\t0\t0\t{wd}\t{ht}");
            }
        }
    }
    let n = lines.iter().skip(1).count();
    if lines.first().map(|l| l.trim().parse::<usize>().is_ok()).unwrap_or(false) {
        lines[0] = n.to_string();
    }
    let _ = b;
    format!("{}\n", lines.join("\n"))
}

// ---- modes: <mode>.weapons.ini ------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Offer {
    pub weapon: String,
    /// null = the weapon's own cost
    pub price: Option<u32>,
    /// null = the weapon's own team
    pub team: Option<String>,
    /// buy, spawn or off
    pub give: String,
}

pub fn parse_offers(text: &str) -> Vec<Offer> {
    let mut out: Vec<Offer> = Vec::new();
    for raw in text.lines() {
        let l = &raw[..comment_at(raw)];
        let f: Vec<&str> = l.split_whitespace().collect();
        let Some(name) = f.first() else { continue };
        let name = name.to_ascii_lowercase();
        let name = name.strip_prefix("lsw:").unwrap_or(&name).to_string();
        if !valid_name(&name) {
            continue;
        }
        let price = f.get(1).filter(|p| **p != "-").map(|p| (atof(p).max(0.0) as u32).min(16000));
        let team = f.get(2).filter(|t| **t != "-").map(|t| t.to_ascii_lowercase()).map(|t| if TEAMS.contains(&t.as_str()) { t } else { "any".into() });
        let give = f.get(3).map(|g| g.to_ascii_lowercase()).filter(|g| GIVES.contains(&g.as_str())).unwrap_or_else(|| "buy".into());
        let o = Offer { weapon: name, price, team, give };
        match out.iter_mut().find(|x| x.weapon == o.weapon) {
            Some(x) => *x = o,
            None => out.push(o),
        }
    }
    out
}

pub fn write_offers(mode: &str, offers: &[Offer]) -> String {
    let mut s = format!("; {mode}.weapons.ini: the custom weapons this mode offers (Tools > Weapon Studio > Modes).\n; weapon  price  team (any t ct)  give (buy spawn off); - keeps the weapon's own\n");
    for o in offers {
        s.push_str(&format!(
            "{} {} {} {}\n",
            o.weapon,
            o.price.map(|p| p.to_string()).unwrap_or_else(|| "-".into()),
            // (a shared mode's graph says it: only a word the file takes)
            o.team.as_deref().filter(|t| TEAMS.contains(t)).unwrap_or("-"),
            o.give
        ));
    }
    s
}

pub fn mode_ok(m: &str) -> bool {
    !m.is_empty() && m.len() <= 31 && m.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

// ---- the files on disk --------------------------------------------------------------------------

#[derive(Clone)]
pub struct Files {
    pub hl: PathBuf,
    pub game: String,
    pub dir: PathBuf,
    pub label: String,
}

impl Files {
    pub fn ini(&self) -> PathBuf {
        self.dir.join(FILE_REL)
    }
    pub fn offers(&self, mode: &str) -> PathBuf {
        self.dir.join(MODES_DIR).join(format!("{mode}.weapons.ini"))
    }
    pub fn hud(&self, name: &str) -> PathBuf {
        self.dir.join("sprites").join(format!("weapon_lsw_{name}.txt"))
    }
}

pub fn read_text(p: &Path) -> Result<Option<String>, String> {
    match std::fs::metadata(p) {
        Err(_) => Ok(None),
        Ok(m) if m.len() > MAX_FILE => Err(crate::i18n::Msg::new("tools.weapons.fileTooBigSettings", "That file is too big to be a settings file.").en().into()),
        Ok(_) => crate::sys::read_game_text(p).map(Some).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntRead", "Couldn't read {{path}}: {{reason}}").arg("path", p.display()).arg("reason", &e).en()),
    }
}

fn put(path: &Path, text: &str, reason: &str) -> Result<(), String> {
    let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    crate::safety::before(TOOL, reason, path);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("tools.creatures.couldntSave", "Couldn't save {{file}}: {{reason}}").arg("file", &file).arg("reason", &e).en())?;
    }
    crate::sys::make_writable(path);
    crate::sys::write_game_text_atomic(path, text).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => crate::i18n::Msg::new("tools.classes.notAllowed", "Loner-Strike isn't allowed to change {{file}}.").arg("file", &file).en(),
        _ => crate::i18n::Msg::new("tools.creatures.couldntSave", "Couldn't save {{file}}: {{reason}}").arg("file", &file).arg("reason", &e).en(),
    })
}

/// The game's stock HUD entry for a base (cstrike/sprites/weapon_<base>.txt), if it has one.
fn stock_hud(f: &Files, base: &str) -> Option<String> {
    for folder in [f.game.as_str(), "cstrike", "valve"] {
        let p = f.hl.join(folder).join("sprites").join(format!("weapon_{base}.txt"));
        if let Ok(Some(t)) = read_text(&p) {
            return Some(t);
        }
    }
    None
}

/// Does a game file exist (the game's folder, its downloads, cstrike's, or Half-Life's, in any
/// letter case, as the picker lists them)? (never outside them: a path that isn't one a weapon may
/// name isn't looked for)
fn game_has(f: &Files, rel: &str) -> bool {
    super::weaponassets::find_game_file(&f.dir, &f.hl, rel).is_some()
}

/// Files a weapon names that the game doesn't have.
pub fn missing_files(f: &Files, w: &Weapon) -> Vec<Problem> {
    let mut out = Vec::new();
    for (k, v) in [("model_v", &w.model_v), ("model_p", &w.model_p), ("model_w", &w.model_w), ("proj_model", &w.proj_model), ("hud", &w.hud)] {
        if !v.is_empty() && !game_has(f, v) {
            out.push(problem(&w.name, k, Msg::new("tools.weapons.check.missingModel", "The game doesn't have {{file}}: the base's own is used.").arg("file", v), false));
        }
    }
    for (k, v) in [("snd_fire", &w.snd_fire), ("snd_reload", &w.snd_reload)] {
        for s in v.split_whitespace() {
            if !game_has(f, &format!("sound/{s}")) {
                out.push(problem(&w.name, k, Msg::new("tools.weapons.check.missingSound", "The game doesn't have sound/{{file}}: it stays quiet.").arg("file", s), false));
            }
        }
    }
    for rel in super::weaponlayer::files(&w.more) {
        if !game_has(f, &rel) {
            out.push(problem(&w.name, "", Msg::new("tools.weapons.check.missingOther", "The game doesn't have {{file}}: that effect or item uses the stock one.").arg("file", &rel), false));
        }
    }
    out
}

/// The player's own weapons and the community items' (read only), from the file's text.
pub fn split(text: &str) -> (Vec<Weapon>, Vec<(Weapon, String)>) {
    let (user, blocks) = super::creaturepack::split_blocks(text);
    let own = parse(&user);
    let mut installed = Vec::new();
    for b in &blocks {
        for w in parse(&b.body) {
            if !installed.iter().any(|(x, _): &(Weapon, String)| x.name == w.name) {
                installed.push((w, b.id.clone()));
            }
        }
    }
    (own, installed)
}

fn limits() -> Value {
    json!({
        "ranges": RANGES.iter().map(|(k, lo, hi, int)| json!({"key": k, "min": lo, "max": hi, "whole": int})).collect::<Vec<_>>(),
        "classes": CLASSES, "fireModes": FIRE_MODES, "spreads": SPREADS, "projectiles": PROJECTILES, "effects": EFFECTS, "teams": TEAMS,
        "maxWeapons": MAX_WEAPONS, "maxName": MAX_NAME, "maxDisplay": MAX_DISPLAY,
        "layer": super::weaponlayer::schema(),
    })
}

fn weapon_json(w: &Weapon) -> Value {
    let (b, auto) = pick_base(w);
    let mut v = serde_json::to_value(w).unwrap_or(Value::Null);
    v["picked"] = json!({"base": b.name, "auto": auto, "slot": b.slot, "rate": b.rate});
    v["summary"] = json!(summary(w));
    v
}

pub fn status(f: &Files) -> Result<Value, String> {
    let text = read_text(&f.ini())?;
    let (own, installed) = split(text.as_deref().unwrap_or(""));
    let mut problems = check(&own);
    for w in &own {
        problems.extend(missing_files(f, w));
    }
    let mut every = own.clone();
    every.extend(installed.iter().map(|(w, _)| w.clone()));
    if let Some(t) = super::weaponassets::precache_note(&every) {
        problems.push(problem("", "", t, false));
    }
    Ok(json!({
        "game": f.label,
        // (its translated display: the English above stays what drafts compare)
        "game_key": super::label_key(&f.label).0,
        "game_args": super::label_key(&f.label).1,
        "server": f.label.starts_with("the server"),
        "file": FILE_REL,
        "exists": text.is_some(),
        "weapons": own.iter().map(weapon_json).collect::<Vec<_>>(),
        "installed": installed.iter().map(|(w, from)| { let mut v = weapon_json(w); v["from"] = json!(from); v }).collect::<Vec<_>>(),
        "templates": templates().iter().map(|t| { let mut v = weapon_json(t); if let Some(g) = template_logic(&t.name, &t.name) { v["logic"] = g; } v }).collect::<Vec<_>>(),
        "bases": BASES,
        "problems": problems,
        "limits": limits(),
    }))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct SaveReq {
    pub weapons: Vec<Weapon>,
}

/// Saves the weapons and their HUD entries; Ok(false) when nothing changed.
pub fn save(f: &Files, req: &SaveReq) -> Result<bool, String> {
    let errors: Vec<Problem> = check_own(&req.weapons).into_iter().filter(|p| p.error).collect();
    if let Some(first) = errors.first() {
        let who = if first.at.is_empty() { String::new() } else { format!("{}: ", first.at) };
        return Err(if errors.len() == 1 { Msg::new("tools.weapons.notSaved", "Not saved: {{who}}{{text}}").arg("who", &who).arg("text", &first.text).en() } else { Msg::plural("tools.weapons.notSavedMore", "Not saved: {{who}}{{text}} (and {{count}} more to fix)", "Not saved: {{who}}{{text}} (and {{count}} more to fix)").arg("who", &who).arg("text", &first.text).count(errors.len() - 1).en() });
    }
    let old = read_text(&f.ini())?.unwrap_or_default();
    let (user, blocks) = super::creaturepack::split_blocks(&old);
    let (_, installed) = split(&old);
    if let Some((w, _)) = installed.iter().find(|(w, _)| req.weapons.iter().any(|x| x.name == w.name)) {
        return Err(Msg::new("tools.weapons.communityName", "Not saved: {{name}} is a community weapon's name. Remix it to change it, or pick another name.").arg("name", &w.name).en());
    }
    if req.weapons.len() + installed.len() > MAX_WEAPONS {
        return Err(Msg::new("tools.weapons.overWithCommunity", "Not saved: with the community's weapons that's more than the game's {{max}}.").arg("max", MAX_WEAPONS).en());
    }
    let mut new = write(&user, &req.weapons);
    if old.trim().is_empty() && !new.is_empty() {
        new = format!("{HEAD}\n{new}");
    }
    let new = super::creaturepack::join_blocks(&new, &blocks);
    let mut changed = false;
    if new != old {
        put(&f.ini(), &new, &crate::i18n::Msg::new("tools.weapons.history.saved", "Saved custom weapons").en())?;
        changed = true;
    }
    // each weapon's HUD entry (the plugin renames the slot only when it's there)
    for w in req.weapons.iter().filter(|w| !w.is_item() && !w.is_part()) {
        let (b, _) = pick_base(w);
        let txt = hud_txt(w, stock_hud(f, b.name).as_deref());
        let p = f.hud(&w.name);
        if read_text(&p).ok().flatten().as_deref() != Some(txt.as_str()) {
            put(&p, &txt, &crate::i18n::Msg::new("tools.weapons.history.savedHud", "Saved a custom weapon's HUD entry").en())?;
            changed = true;
        }
    }
    Ok(changed)
}

/// The starting points "New from…" offers.
pub fn templates() -> Vec<Weapon> {
    let mk = |name: &str, display: &str, f: &dyn Fn(&mut Weapon)| {
        let mut w = defaults(name);
        w.display = display.into();
        f(&mut w);
        w
    };
    vec![
        mk("rifle", "Assault rifle", &|w| {
            w.class = "rifle".into();
            w.damage = 33.0;
            w.rate = 0.095;
            w.clip = 30.0;
            w.reserve = 90.0;
            w.spread_deg = 1.2;
            w.cost = 2700.0;
            w.reload = 2.4;
        }),
        mk("smg", "Burst SMG", &|w| {
            w.class = "smg".into();
            w.fire_mode = "burst".into();
            w.damage = 24.0;
            w.rate = 0.065;
            w.clip = 36.0;
            w.reserve = 108.0;
            w.spread_deg = 1.8;
            w.cost = 1500.0;
            w.reload = 2.2;
        }),
        mk("shotgun", "Pump shotgun", &|w| {
            w.class = "shotgun".into();
            w.fire_mode = "pump".into();
            w.damage = 18.0;
            w.rate = 0.9;
            w.clip = 6.0;
            w.reserve = 24.0;
            w.spread = "pattern".into();
            w.spread_deg = 3.0;
            w.pattern = "0 0, -3 0, 3 0, 0 3, 0 -3, -2 2, 2 2, -2 -2, 2 -2".into();
            w.range_mod = 0.7;
            w.cost = 1800.0;
        }),
        mk("sniper", "Bolt-action sniper", &|w| {
            w.class = "sniper".into();
            w.fire_mode = "bolt".into();
            w.damage = 110.0;
            w.rate = 1.4;
            w.clip = 5.0;
            w.reserve = 20.0;
            w.spread = "laser".into();
            w.spread_deg = 0.0;
            w.zoom = 2.0;
            w.range_mod = 0.99;
            w.cost = 4200.0;
            w.reload = 3.0;
        }),
        mk("pistol", "Heavy pistol", &|w| {
            w.class = "pistol".into();
            w.fire_mode = "semi".into();
            w.damage = 45.0;
            w.rate = 0.28;
            w.clip = 8.0;
            w.reserve = 32.0;
            w.spread_deg = 1.0;
            w.cost = 700.0;
            w.reload = 2.1;
        }),
        mk("launcher", "Plasma launcher", &|w| {
            w.class = "rifle".into();
            w.fire_mode = "semi".into();
            w.damage = 40.0;
            w.rate = 0.6;
            w.clip = 8.0;
            w.reserve = 16.0;
            w.projectile = "plasma".into();
            w.proj_speed = 1600.0;
            w.effect = "explode".into();
            w.effect_radius = 160.0;
            w.effect_damage = 60.0;
            w.cost = 5000.0;
            w.reload = 3.0;
        }),
        // ---- the creative layer's examples (docs/WEAPONS.md §7.7), settings and behaviors only
        mk("translocator", "Translocator", &|w| {
            w.class = "pistol".into();
            w.base = "usp".into();
            w.fire_mode = "semi".into();
            w.damage = 0.0;
            w.clip = 1.0;
            w.reserve = 0.0;
            w.rate = 0.6;
            w.projectile = "grenade".into();
            w.proj_speed = 900.0;
            w.proj_gravity = 0.8;
            w.cost = 1000.0;
            for (k, v) in [("role", "movement"), ("ammo_use", "0"), ("proj_bounces", "4"), ("proj_elastic", "0.45"), ("proj_friction", "0.3"), ("proj_sticky", "world"), ("proj_life", "30"), ("proj_max", "1"),
                ("on_secondary", "teleport telefrag=1"), ("fx_trail", "trail color=80,160,255 size=4 life=0.6"), ("fx_bounce", "sparks")] {
                w.set(k, v);
            }
        }),
        mk("disc_launcher", "Disc launcher", &|w| {
            w.class = "rifle".into();
            w.fire_mode = "semi".into();
            w.damage = 45.0;
            w.clip = 10.0;
            w.reserve = 30.0;
            w.rate = 0.7;
            w.projectile = "plasma".into();
            w.proj_speed = 1300.0;
            w.cost = 3200.0;
            for (k, v) in [("proj_bounces", "5"), ("proj_elastic", "1"), ("proj_friction", "0"), ("proj_life", "4"), ("proj_size", "6"), ("fx_bounce", "sparks | light color=120,200,255 size=120 life=0.2"), ("fx_trail", "trail color=120,200,255 size=6 life=0.4")] {
                w.set(k, v);
            }
        }),
        mk("cluster_grenade", "Cluster grenade launcher", &|w| {
            w.class = "rifle".into();
            w.fire_mode = "semi".into();
            w.damage = 20.0;
            w.clip = 3.0;
            w.reserve = 6.0;
            w.rate = 1.2;
            w.projectile = "grenade".into();
            w.proj_speed = 800.0;
            w.proj_gravity = 1.0;
            w.effect = "explode".into();
            w.effect_radius = 180.0;
            w.effect_damage = 60.0;
            w.cost = 4500.0;
            for (k, v) in [("proj_bounces", "2"), ("proj_fuse", "1.5"), ("proj_split", "cluster_bomblet"), ("proj_split_count", "5"), ("proj_split_spread", "120"), ("fx_impact", "explosion size=25 | shake who=near")] {
                w.set(k, v);
            }
        }),
        mk("cluster_bomblet", "Cluster bomblet", &|w| {
            w.class = "rifle".into();
            w.projectile = "grenade".into();
            w.proj_speed = 350.0;
            w.proj_gravity = 1.0;
            w.effect = "explode".into();
            w.effect_radius = 120.0;
            w.effect_damage = 45.0;
            w.cost = 0.0;
            for (k, v) in [("part", "1"), ("proj_bounces", "1"), ("proj_fuse", "0.8"), ("fx_impact", "explosion size=15")] {
                w.set(k, v);
            }
        }),
        mk("chain_lightning", "Chain lightning gun", &|w| {
            w.class = "rifle".into();
            w.fire_mode = "semi".into();
            w.damage = 30.0;
            w.rate = 0.5;
            w.spread = "laser".into();
            w.cost = 3800.0;
            for (k, v) in [("chain", "3"), ("chain_range", "400"), ("chain_keep", "0.7"), ("fx_trail", "beam color=120,170,255 size=30 life=0.2"), ("fx_hit", "light color=120,170,255 size=150 life=0.3")] {
                w.set(k, v);
            }
        }),
        mk("grappling_hook", "Grappling hook", &|w| {
            w.class = "pistol".into();
            w.base = "deagle".into();
            w.fire_mode = "semi".into();
            w.damage = 0.0;
            w.clip = 1.0;
            w.reserve = 0.0;
            w.rate = 1.0;
            w.projectile = "bolt".into();
            w.proj_speed = 2500.0;
            w.cost = 1200.0;
            for (k, v) in [("role", "movement"), ("ammo_use", "0"), ("proj_sticky", "world"), ("proj_life", "6"), ("proj_max", "1"), ("on_stick", "grapple speed=900 time=4"), ("on_secondary", "release")] {
                w.set(k, v);
            }
        }),
        mk("sticky_mine", "Sticky mine", &|w| {
            w.class = "pistol".into();
            w.base = "fiveseven".into();
            w.fire_mode = "semi".into();
            w.damage = 0.0;
            w.clip = 2.0;
            w.reserve = 4.0;
            w.rate = 1.0;
            w.projectile = "grenade".into();
            w.proj_speed = 600.0;
            w.proj_gravity = 1.0;
            w.effect = "explode".into();
            w.effect_radius = 200.0;
            w.effect_damage = 90.0;
            w.cost = 900.0;
            for (k, v) in [("role", "utility"), ("proj_sticky", "world"), ("proj_mine", "120"), ("proj_arm", "1"), ("proj_life", "90"), ("proj_max", "3"), ("fx_impact", "explosion size=30 | shake who=near")] {
                w.set(k, v);
            }
        }),
        mk("medkit", "Medkit", &|w| {
            w.clip = 2.0;
            w.cost = 400.0;
            for (k, v) in [("kind", "item"), ("item_use", "carry"), ("on_use", "heal hps=50"), ("fx_fire", "light color=80,255,120 size=120 life=0.4")] {
                w.set(k, v);
            }
        }),
        mk("quad_damage", "Quad damage", &|w| {
            w.cost = 3000.0;
            for (k, v) in [("kind", "item"), ("item_use", "touch"), ("item_time", "15"), ("item_stack", "add"), ("on_pickup", "power mult=4 time=15"), ("fx_fire", "ring color=180,80,255 size=150")] {
                w.set(k, v);
            }
        }),
        // the example with a logic graph (template_logic): hits leave an implosion, kills a firework
        mk("shock_rifle", "Shock rifle (with logic)", &|w| {
            w.class = "rifle".into();
            w.fire_mode = "semi".into();
            w.damage = 38.0;
            w.rate = 0.45;
            w.spread = "laser".into();
            w.cost = 3500.0;
            for (k, v) in [("fx_trail", "beam color=200,120,255 size=20 life=0.15")] {
                w.set(k, v);
            }
        }),
    ]
}

/// The example weapon that comes with a logic graph (Game Mode Studio): `name`'s graph, for a
/// weapon of that name (Weapon Studio saves it with the weapon made from the example).
pub fn template_logic(template: &str, name: &str) -> Option<Value> {
    if template != "shock_rifle" {
        return None;
    }
    let id = super::weaponkind::logic_id(name);
    Some(json!({
        "schema": super::studio::graph::SCHEMA, "version": super::studio::graph::VERSION,
        "mode": {"id": id, "name": "Shock rifle logic", "description": "Hits implode, kills burst", "weapon": name},
        "variables": [], "comments": [],
        "nodes": [
            {"id": "n1", "type": "wpn.on_hit", "pos": {"x": 80, "y": 80}, "params": {"name": name}},
            {"id": "n2", "type": "fun.burst", "pos": {"x": 420, "y": 80}, "params": {"kind": "implosion", "count": 1}},
            {"id": "n3", "type": "wpn.on_kill", "pos": {"x": 80, "y": 320}, "params": {"name": name}},
            {"id": "n4", "type": "fun.burst", "pos": {"x": 420, "y": 320}, "params": {"kind": "firework", "count": 2, "r": 200, "g": 120, "b": 255}}
        ],
        "edges": [
            {"id": "e1", "from": {"node": "n1", "pin": "then"}, "to": {"node": "n2", "pin": "exec"}},
            {"id": "e2", "from": {"node": "n1", "pin": "pos"}, "to": {"node": "n2", "pin": "pos"}},
            {"id": "e3", "from": {"node": "n3", "pin": "then"}, "to": {"node": "n4", "pin": "exec"}},
            {"id": "e4", "from": {"node": "n3", "pin": "pos"}, "to": {"node": "n4", "pin": "pos"}}
        ]
    }))
}

/// Modes this game has, each with the custom weapons that are on in it: those its list names, and no
/// others (gm_customweapons `load_offer`: no list, none).
pub fn modes_status(f: &Files) -> Result<Value, String> {
    let text = read_text(&f.ini())?.unwrap_or_default();
    let (own, installed) = split(&text);
    let mut all = own.clone();
    all.extend(installed.into_iter().map(|(w, _)| w));
    let modes = crate::extras::parse_modes(&read_text(&f.dir.join(MODES_DIR).join("modes.ini"))?.unwrap_or_default());
    let mut out = Vec::new();
    for (id, name) in modes {
        let file = read_text(&f.offers(&id))?;
        let own_list = file.is_some();
        let offers = file.as_deref().map(parse_offers).unwrap_or_default();
        out.push(json!({"id": id, "name": name, "own": own_list, "offers": offers}));
    }
    Ok(json!({"modes": out, "weapons": all.iter().map(|w| json!({"name": w.name, "display": w.display, "cost": w.cost, "team": w.team})).collect::<Vec<_>>()}))
}

#[derive(Debug, Deserialize)]
pub struct OffersReq {
    pub mode: String,
    pub offers: Vec<Offer>,
    /// true: the file goes (no custom weapon is on in the mode)
    #[serde(default)]
    pub reset: bool,
}

pub fn save_offers(f: &Files, r: &OffersReq) -> Result<bool, String> {
    if !mode_ok(&r.mode) {
        return Err(Msg::new("tools.weapons.badModeId", "That isn't a mode's id.").en());
    }
    let p = f.offers(&r.mode);
    if r.reset {
        if p.is_file() {
            crate::safety::before(TOOL, &crate::i18n::Msg::new("tools.weapons.history.modeTakenAway", "Take a mode's custom weapons away").en(), &p);
            std::fs::remove_file(&p).map_err(|e| crate::i18n::Msg::new("tools.weapons.couldntRemove", "Couldn't remove {{path}}: {{reason}}").arg("path", p.display()).arg("reason", &e).en())?;
            return Ok(true);
        }
        return Ok(false);
    }
    for o in &r.offers {
        if !valid_name(&o.weapon) || !GIVES.contains(&o.give.as_str()) || o.team.as_deref().map(|t| !TEAMS.contains(&t)).unwrap_or(false) {
            return Err(Msg::new("tools.weapons.badOffer", "Not saved: {{name}} isn't right.").arg("name", &o.weapon).en());
        }
    }
    let text = write_offers(&r.mode, &r.offers);
    if read_text(&p)?.as_deref() == Some(text.as_str()) {
        return Ok(false);
    }
    put(&p, &text, &crate::i18n::Msg::new("tools.weapons.history.modeSaved", "Saved a mode's custom weapons").en())?;
    Ok(true)
}

// ---- the running game -----------------------------------------------------------------------

fn reply_text(r: &str) -> String {
    r.replace('\0', "").lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n")
}

fn live_error(e: crate::rcon::RconError) -> String {
    match e {
        crate::rcon::RconError::Offline => Msg::new("tools.weapons.liveOffline", "Your game isn't running a map. Start one (Play), then try again.").en(),
        crate::rcon::RconError::BadPassword => Msg::new("tools.weapons.liveBadPassword", "The game didn't let Loner-Strike in (the console password changed). Restart the map and try again.").en(),
        crate::rcon::RconError::Refused => Msg::new("tools.weapons.liveRefused", "That has characters the game's console can't take.").en(),
    }
}

/// What the running game has: does it run gm_customweapons, and which weapons did the map load.
pub fn live(g: &crate::game::Game) -> Value {
    match g.rcon.send("lsw_list") {
        Err(e) => json!({"running": false, "message": live_error(e)}),
        Ok(r) => {
            let r = reply_text(&r);
            if !r.contains("[weapons]") {
                return json!({"running": true, "plugin": false, "message": Msg::new("tools.weapons.liveNoPlugin", "The running game doesn't have custom weapons yet: restart the map.").en()});
            }
            let names: Vec<String> = r.lines().filter_map(|l| {
                let mut it = l.split_whitespace();
                it.next()?.parse::<u32>().ok()?;
                it.next().map(str::to_string)
            }).collect();
            json!({"running": true, "plugin": true, "weapons": names})
        }
    }
}

/// `lsw_give <name> <host>`: the weapon in the player's hands (a listen server's host).
pub fn give(g: &crate::game::Game, name: &str) -> Result<Value, String> {
    if !valid_name(name) {
        return Err(Msg::new("tools.weapons.badName", "That isn't a weapon's name.").en());
    }
    let r = reply_text(&g.rcon.send(&format!("lsw_give {name} #1")).map_err(live_error)?);
    if r.contains("no weapon") {
        return Err(Msg::new("tools.weapons.liveNotYet", "The running map doesn't have {{name}} yet: save, then change map (new weapons load with the map).").arg("name", name).en());
    }
    if !r.contains("[weapons]") {
        return Err(Msg::new("tools.weapons.liveNoPlugin", "The running game doesn't have custom weapons yet: restart the map.").en());
    }
    Ok(json!({"ok": true, "reply": r, "message": Msg::new("tools.weapons.given", "{{name}} is in your hands in the game.").arg("name", name).en()}))
}

// ---- names for other tools (pickers, Game Mode Studio) -------------------------------------------

/// Every custom weapon this game has: (name, shown name), own first.
pub fn names(dir: &Path) -> Vec<(String, String)> {
    every(dir).into_iter().map(|w| (w.name, w.display)).collect()
}

/// Every weapon of this game (yours, then the community's), parts left out.
pub fn every(dir: &Path) -> Vec<Weapon> {
    let text = read_text(&dir.join(FILE_REL)).ok().flatten().unwrap_or_default();
    let (own, installed) = split(&text);
    own.into_iter().chain(installed.into_iter().map(|(w, _)| w)).filter(|w| !w.is_part()).collect()
}

// ---- routes -------------------------------------------------------------------------------------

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
        return Err(Msg::new("tools.weapons.remoteServer", "This server is on another computer: send your weapons to it instead.").en());
    }
    let label = if g.dedicated { super::server_label(g.port) } else if g.name == "czero" { "Condition Zero".into() } else { "Counter-Strike 1.6".into() };
    let f = Files { hl: g.hl.clone(), game: g.name.clone(), dir: g.dir.clone(), label };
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
    weapons: Vec<Weapon>,
}

async fn api_check(State(st): State<Shared>, h: HeaderMap, Json(r): Json<CheckReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let f = target(&st).ok().map(|(_, f)| f);
    blocking(move || {
        let list: Vec<Weapon> = r.weapons.into_iter().take(MAX_WEAPONS * 2).collect();
        let mut problems = check_own(&list);
        if let Some(f) = &f {
            for w in &list {
                problems.extend(missing_files(f, w));
            }
        }
        Ok(json!({"problems": problems, "weapons": list.iter().map(|w| json!({"name": w.name, "summary": summary(w), "picked": {"base": pick_base(w).0.name, "auto": pick_base(w).1}})).collect::<Vec<_>>()}))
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
        Ok(json!({"ok": true, "changed": changed, "message": if changed { Msg::new("tools.weapons.savedNextMap", "Saved. New weapons and models load with the next map.").en() } else { Msg::new("tools.weapons.nothingChanged", "Nothing changed.").en() }, "status": status(&f)?}))
    })
    .await
}

async fn api_modes(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || modes_status(&f)).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_modes_save(State(st): State<Shared>, h: HeaderMap, Json(r): Json<OffersReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (g, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let changed = save_offers(&f, &r)?;
        // the running game reads its mode's list again (when it's that mode)
        let _ = g.rcon.send("lsw_reload");
        Ok(json!({"ok": true, "changed": changed, "message": if changed { Msg::new("tools.weapons.saved", "Saved.").en() } else { Msg::new("tools.weapons.nothingChanged", "Nothing changed.").en() }, "status": modes_status(&f)?}))
    })
    .await
}

async fn api_live(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((g, _)) => blocking(move || Ok(live(&g))).await,
        Err(e) => answer(Err(e)),
    }
}

#[derive(Deserialize)]
struct GiveReq {
    name: String,
}

async fn api_give(State(st): State<Shared>, h: HeaderMap, Json(r): Json<GiveReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match target(&st) {
        Ok((g, _)) => blocking(move || give(&g, &r.name)).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_names(State(st): State<Shared>) -> Response {
    match st.local_game() {
        Some(g) => {
            let dir = g.dir.clone();
            // (with the model it shows on the floor and whether it's an item: the map editor draws it)
            blocking(move || Ok(json!({"weapons": every(&dir).into_iter().map(|w| { let model = w.more.get("model_item").cloned().filter(|m| !m.is_empty()).unwrap_or(w.model_w.clone()); json!({"name": w.name, "display": w.display, "item": w.is_item(), "model": model}) }).collect::<Vec<_>>()}))).await
        }
        None => answer(Ok(json!({"weapons": []}))),
    }
}

/// A value an agent (or a form) gives for a key, as the file writes it.
fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => if *b { "1".into() } else { "0".into() },
        _ => String::new(),
    }
}

/// One weapon (`name`) with these keys set over the one that's there, a template (`from`) or the
/// defaults; `more` may be given as an object or flat.
pub fn merged(list: &[Weapon], name: &str, from: &str, given: &Value) -> Weapon {
    let mut w = list.iter().find(|x| x.name == name).cloned().or_else(|| templates().into_iter().find(|t| t.name == from).map(|mut t| {
        t.name = name.to_string();
        t
    })).unwrap_or_else(|| defaults(name));
    for (k, v) in given.as_object().into_iter().flatten() {
        match k.as_str() {
            "name" | "picked" | "summary" | "from" | "logic" => {}
            "more" => {
                for (mk, mv) in v.as_object().into_iter().flatten() {
                    w.set(mk, &value_text(mv));
                }
            }
            "display" => w.display = value_text(v),
            _ => w.set(k, &value_text(v)),
        }
    }
    w
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OneReq {
    name: String,
    /// keys to set (any of the file's keys, the creative layer's too)
    weapon: Value,
    /// a template to start a new one from (status.templates)
    from: String,
    remove: bool,
}

/// Saves (or removes) one weapon of yours, leaving the others as they are: what agents use, so a
/// change never takes other weapons with it.
async fn api_one(State(st): State<Shared>, h: HeaderMap, Json(r): Json<OneReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let name = r.name.trim().to_ascii_lowercase();
        if let Some(t) = name_problem(&name) {
            return Err(t);
        }
        let (mut own, _) = split(&read_text(&f.ini())?.unwrap_or_default());
        if r.remove {
            if !own.iter().any(|w| w.name == name) {
                return Err(Msg::new("tools.weapons.noneOfYours", "There's no weapon of yours called {{name}}.").arg("name", &name).en());
            }
            own.retain(|w| w.name != name);
        } else {
            let w = merged(&own, &name, &r.from, &r.weapon);
            match own.iter_mut().find(|x| x.name == name) {
                Some(x) => *x = w,
                None => own.push(w),
            }
        }
        let changed = save(&f, &SaveReq { weapons: own.clone() })?;
        let problems: Vec<Problem> = check(&own).into_iter().filter(|p| p.at == name).collect();
        let weapon = own.iter().find(|w| w.name == name).map(weapon_json);
        Ok(json!({"ok": true, "changed": changed, "removed": r.remove, "weapon": weapon, "problems": problems, "message": if r.remove { Msg::new("tools.weapons.removedOne", "Removed {{name}}.").arg("name", &name).en() } else { Msg::new("tools.weapons.savedOne", "Saved {{name}}. It loads with the next map.").arg("name", &name).en() }}))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct VizReq {
    name: String,
    /// a weapon not saved yet (keys as weapon_read gives them), instead of name
    weapon: Value,
    pitch: Option<f32>,
    wall: Option<f32>,
}

/// The visualizer as data: spread points, timeline, damage and shots to kill, projectile path.
async fn api_viz(State(st): State<Shared>, Json(r): Json<VizReq>) -> Response {
    let f = target(&st).ok().map(|(_, f)| f);
    blocking(move || {
        let (own, installed) = match &f {
            Some(f) => split(&read_text(&f.ini())?.unwrap_or_default()),
            None => (Vec::new(), Vec::new()),
        };
        let mut all: Vec<Weapon> = own.clone();
        all.extend(installed.into_iter().map(|(w, _)| w));
        let name = if r.name.is_empty() { r.weapon["name"].as_str().unwrap_or("draft").to_string() } else { r.name.clone() };
        let w = if r.weapon.is_object() { merged(&all, &name, "", &r.weapon) } else { all.iter().find(|w| w.name == name).cloned().ok_or_else(|| Msg::new("tools.weapons.noSuch", "There's no weapon called {{name}}.").arg("name", &name).en())? };
        Ok(super::weaponviz::all(&w.settled(), &all, r.pitch.unwrap_or(10.0).clamp(-60.0, 80.0), r.wall.unwrap_or(1500.0).clamp(200.0, 4000.0)))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct AssetReq {
    path: String,
    /// the key it's for (model_v, model_p, model_w, proj_model, model_item, hud, snd_fire, ...)
    slot: String,
    /// the weapon it's for (its base decides what a first-person model must play)
    weapon: String,
}

async fn api_asset(State(st): State<Shared>, Json(r): Json<AssetReq>) -> Response {
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let (own, installed) = split(&read_text(&f.ini())?.unwrap_or_default());
        let base = own.iter().chain(installed.iter().map(|(w, _)| w)).find(|w| w.name == r.weapon).map(|w| pick_base(w).0.name).unwrap_or("ak47");
        Ok(super::weaponassets::check_file(&f.dir, &f.hl, r.path.trim(), &r.slot, base))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/weapons/one", post(api_one))
        .route("/api/tools/weapons/viz", post(api_viz))
        .route("/api/tools/weapons/asset-check", post(api_asset))
        .route("/api/tools/weapons", get(api_status))
        .route("/api/tools/weapons/check", post(api_check))
        .route("/api/tools/weapons/save", post(api_save))
        .route("/api/tools/weapons/modes", get(api_modes))
        .route("/api/tools/weapons/modes/save", post(api_modes_save))
        .route("/api/tools/weapons/live", get(api_live))
        .route("/api/tools/weapons/give", post(api_give))
        .route("/api/tools/weapons/names", get(api_names))
        .route("/api/tools/weapons/models", get(api_models))
}

/// The model picker's list (weaponassets::weapon_models).
async fn api_models(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((g, f)) => {
            let app = g.app.clone();
            blocking(move || Ok(json!({"models": super::weaponassets::weapon_models(&f.hl, &f.game, &app)}))).await
        }
        Err(e) => answer(Err(e)),
    }
}

#[cfg(test)]
mod tests {
    /// The shipped examples (docs/WEAPONS.md §7.7) check clean together, survive the file, and
    /// the one with logic has a graph the Studio builds.
    /// A hostile shown name (from the UI, MCP or a package) can't add keys or a [section]: it's
    /// refused by the check, and even written as it is, it stays one line of one weapon.
    #[test]
    fn a_hostile_display_name_injects_nothing() {
        let mut w = defaults("ak");
        w.display = "AK\n[evil]\nmodel_v=models/evil.mdl".into();
        assert!(check(&[w.clone()]).iter().any(|p| p.field == "display" && p.error));
        let text = write("", &[w.clone()]);
        let back = parse(&text);
        assert_eq!(back.len(), 1, "{text}");
        assert!(back[0].model_v.is_empty(), "{text}");
        assert!(!text.lines().any(|l| l.trim() == "[evil]"), "{text}");
        let mut x = defaults("bx");
        x.set("name", "Gun\r\n[evil]");
        assert!(!x.display.contains('\n') && !x.display.contains('\r'));
        x.set("fx_hit", "sparks\n[evil]");
        assert!(!x.more["fx_hit"].contains('\n'));
        for bad in ["A=B", "A|B", "A]B", "A[B"] {
            let mut y = defaults("cx");
            y.display = bad.into();
            assert!(check(&[y]).iter().any(|p| p.field == "display" && p.error), "{bad}");
        }
    }

    #[test]
    fn the_examples_are_clean() {
        let all = templates();
        let errors: Vec<Problem> = check(&all).into_iter().filter(|p| p.error).collect();
        assert!(errors.is_empty(), "{errors:?}");
        let back = parse(&write("", &all));
        for (a, b) in all.iter().zip(back.iter()) {
            assert_eq!(a.settled(), *b, "{}", a.name);
        }
        for n in ["translocator", "disc_launcher", "cluster_grenade", "chain_lightning", "grappling_hook", "sticky_mine", "medkit", "quad_damage", "shock_rifle"] {
            assert!(all.iter().any(|w| w.name == n), "{n}");
        }
        assert!(all.iter().find(|w| w.name == "medkit").unwrap().is_item());
        assert!(all.iter().find(|w| w.name == "cluster_bomblet").unwrap().is_part());
        let g = super::super::studio::graph::parse(&template_logic("shock_rifle", "my_shock").unwrap().to_string()).unwrap();
        let problems = super::super::studio::graph::validate(&g);
        assert!(!super::super::studio::graph::has_errors(&problems), "{problems:?}");
        assert_eq!((g.mode.weapon.as_str(), g.mode.id.as_str()), ("my_shock", "lsw_my_shock"));
        assert!(template_logic("medkit", "x").is_none());
    }

    use super::*;

    #[test]
    fn parse_reads_like_the_plugin() {
        let t = "; top\n[plasma]\nname = Plasma Rifle ; shown\nrate = 0.2\nclip = 300\nfire_mode = BURST\nteam = nope\n[Bad Name]\ndamage = 9\n[plasma]\ndamage = 41\n";
        let w = parse(t);
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].display, "Plasma Rifle");
        assert_eq!(w[0].rate, 0.2);
        assert_eq!(w[0].clip, 250.0, "clamped");
        assert_eq!(w[0].fire_mode, "burst");
        assert_eq!(w[0].team, "any");
        assert_eq!(w[0].damage, 41.0, "a repeated section adds to the first");
    }

    #[test]
    fn write_keeps_comments_and_edits_in_place() {
        let old = "; my weapons\n[a]\nname = A ; the first\ndamage = 20 ; low\n\n[b]\nname = B\n";
        let mut list = parse(old);
        list[0].damage = 25.0;
        list.remove(1);
        let mut c = defaults("c");
        c.display = "C".into();
        c.rate = 0.5;
        list.push(c);
        let new = write(old, &list);
        assert!(new.contains("damage = 25 ; low"), "{new}");
        assert!(new.contains("; my weapons"));
        assert!(!new.contains("[b]"), "{new}");
        assert!(new.contains("[c]\nname         = C\nbase         = auto\nclass        = rifle\nrate         = 0.5\n"), "{new}");
        assert_eq!(parse(&new), list.iter().map(|w| w.settled()).collect::<Vec<_>>());
        // writing again changes nothing
        assert_eq!(write(&new, &list), new);
    }

    #[test]
    fn new_key_goes_after_the_sections_last_key() {
        let old = "[a]\nname = A\n; note\n[b]\nname = B\n";
        let mut list = parse(old);
        list[0].clip = 12.0;
        let new = write(old, &list);
        assert!(new.starts_with("[a]\nname = A\nclip         = 12\n; note\n[b]"), "{new}");
    }

    #[test]
    fn auto_base_matches_the_plugins_table() {
        let mut w = defaults("x");
        w.rate = 0.2;
        assert_eq!(pick_base(&w).0.name, "ak47", "the sim's test rifle stood on the ak47");
        w.class = "smg".into();
        w.fire_mode = "burst".into();
        w.rate = 0.06;
        assert_eq!(pick_base(&w).0.name, "p90");
        w.class = "shotgun".into();
        w.fire_mode = "pump".into();
        w.rate = 0.9;
        assert_eq!(pick_base(&w).0.name, "m3");
        w.class = "sniper".into();
        w.fire_mode = "bolt".into();
        w.rate = 1.4;
        assert_eq!(pick_base(&w).0.name, "awp");
        w.class = "pistol".into();
        w.fire_mode = "semi".into();
        w.rate = 0.3;
        assert_eq!(pick_base(&w).0.name, "deagle");
        w.base = "usp".into();
        assert_eq!(pick_base(&w), (base("usp").unwrap(), false));
    }

    #[test]
    fn plugin_and_app_tables_agree() {
        let src = include_str!("../../../../plugins/scripting/gm_customweapons.sma");
        for b in BASES {
            let row = src.lines().find(|l| l.trim_start().starts_with(&format!("{{ \"{}\",", b.name))).unwrap_or_else(|| panic!("{} missing in the plugin", b.name));
            let f: Vec<&str> = row.split(',').map(str::trim).collect();
            let rate: f32 = f[4].parse().unwrap();
            assert!((rate - b.rate).abs() < 1e-4, "{} rate", b.name);
            assert_eq!(f[5].parse::<u32>().unwrap(), b.clip, "{} clip", b.name);
            assert_eq!(f[7].parse::<u32>().unwrap(), b.ammo_max, "{} max", b.name);
            assert_eq!(f[8].parse::<u8>().unwrap(), b.slot, "{} slot", b.name);
        }
        for (k, lo, hi, _) in RANGES {
            assert!(src.contains(&format!("equali(key, \"{k}\")")), "the plugin reads {k}");
            let _ = (lo, hi);
        }
    }

    /// The weapon cap is the same number everywhere the plugins hold weapons by their index.
    #[test]
    fn the_weapon_cap_agrees_with_the_plugins() {
        let define = |src: &str, name: &str| -> usize {
            let l = src.lines().find(|l| l.trim_start().starts_with(&format!("#define {name} "))).unwrap_or_else(|| panic!("#define {name}"));
            l.split_whitespace().nth(2).unwrap().parse().unwrap()
        };
        assert_eq!(define(include_str!("../../../../plugins/scripting/gm_customweapons.sma"), "MAX_W"), MAX_WEAPONS);
        assert_eq!(define(include_str!("../../../../plugins/scripting/include/ls_weapons.inc"), "LSW_MAX"), MAX_WEAPONS);
        assert_eq!(define(include_str!("../../../../plugins/scripting/gm_lswzp.sma"), "MAX_W"), MAX_WEAPONS);
        assert!(include_str!("../../../../plugins/scripting/gm_classes.sma").contains(&format!("imp < LSW_IMPULSE + {MAX_WEAPONS} ")));
        // (bot chat's "buy me a <custom>" numbers can't run into its "buy <custom>" ones)
        let chat = include_str!("../../../../plugins/scripting/gm_botchat.sma");
        assert!(define(chat, "CUSTOM_W") + MAX_WEAPONS <= define(chat, "CUSTOM_SELF"));
    }

    #[test]
    fn parse_takes_max_weapons_and_check_says_past_it() {
        let text: String = (0..MAX_WEAPONS + 3).map(|i| format!("[w{i:03}]\nname = W {i}\ndamage = 30\n")).collect();
        let list = parse(&text);
        assert_eq!(list.len(), MAX_WEAPONS);
        assert_eq!(list.last().unwrap().name, format!("w{:03}", MAX_WEAPONS - 1));
        assert!(!check_own(&list).iter().any(|p| p.error && p.at.is_empty()), "{MAX_WEAPONS} fit");
        let mut over = list.clone();
        over.push(defaults("one_more"));
        assert!(check_own(&over).iter().any(|p| p.error && p.at.is_empty()), "one past is refused");
    }

    #[test]
    fn check_catches_the_basics() {
        let mut w = defaults("ak47");
        w.display = String::new();
        w.spread = "pattern".into();
        w.model_v = "models/../x.mdl".into();
        let p = check(&[w]);
        assert!(p.iter().any(|p| p.field == "name" && p.error));
        assert!(p.iter().any(|p| p.field == "display" && p.error));
        assert!(p.iter().any(|p| p.field == "pattern" && p.error));
        assert!(p.iter().any(|p| p.field == "model_v" && p.error));
        assert!(check(&templates()).iter().all(|p| !p.error), "{:?}", check(&templates()));
    }

    #[test]
    fn offers_round_trip() {
        let t = "; x\nplasma 3100 ct buy\nlsw:shotty - - spawn\nbad! 1 t buy\nplasma 2000 t off\n";
        let o = parse_offers(t);
        assert_eq!(o.len(), 2);
        assert_eq!(o[0], Offer { weapon: "plasma".into(), price: Some(2000), team: Some("t".into()), give: "off".into() });
        assert_eq!(o[1], Offer { weapon: "shotty".into(), price: None, team: None, give: "spawn".into() });
        assert_eq!(parse_offers(&write_offers("classic", &o)), o);
    }

    /// A custom weapon is on only in the modes whose list names it: not in a mode without a list,
    /// not because its own modes= names one, and not for being installed.
    #[test]
    fn weapons_are_off_until_a_mode_lists_them() {
        let dir = std::env::temp_dir().join(format!("ls-weapon-off-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let f = Files { hl: dir.clone(), game: "cstrike".into(), dir: dir.join("cstrike"), label: "Test".into() };
        std::fs::create_dir_all(f.dir.join(MODES_DIR)).unwrap();
        std::fs::write(f.dir.join(MODES_DIR).join("modes.ini"), "classic \"Classic\"\nbr \"Battle Royale\"\nmine \"My Mode\"\n").unwrap();
        std::fs::write(f.ini(), write("", &[defaults("plain"), Weapon { modes: "br".into(), ..defaults("silly") }])).unwrap();
        let on = || -> Vec<(String, usize)> { modes_status(&f).unwrap()["modes"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap().to_string(), m["offers"].as_array().unwrap().len())).collect() };
        assert!(on().iter().all(|(_, n)| *n == 0), "{:?}", on());
        let offer = Offer { weapon: "silly".into(), price: None, team: None, give: "buy".into() };
        assert!(save_offers(&f, &OffersReq { mode: "mine".into(), offers: vec![offer], reset: false }).unwrap());
        assert_eq!(on().into_iter().filter(|(_, n)| *n > 0).collect::<Vec<_>>(), vec![("mine".to_string(), 1)]);
        assert!(save_offers(&f, &OffersReq { mode: "mine".into(), offers: vec![], reset: true }).unwrap());
        assert!(on().iter().all(|(_, n)| *n == 0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn hud_txt_swaps_the_weapon_list_picture() {
        let stock = "10\nweapon\t\t\t320 320hud1\t160\t80\t80\t20\nweapon\t\t\t640 640hud10\t0\t0\t170\t45\nweapon_s\t\t640 640hud11\t0\t0\t170\t45\nammo\t\t\t640 640hud7\t72\t72\t24\t24\n";
        let mut w = defaults("p");
        w.hud = "sprites/lsw/p_hud.spr".into();
        let t = hud_txt(&w, Some(stock));
        assert!(t.starts_with("4\n"), "{t}");
        assert!(t.contains("weapon\t\t\t640 lsw/p_hud\t0\t0\t170\t45"), "{t}");
        assert!(t.contains("weapon\t\t\t320 lsw/p_hud\t0\t0\t80\t20"), "{t}");
        assert!(t.contains("ammo\t\t\t640 640hud7"));
        w.hud.clear();
        assert!(hud_txt(&w, Some(stock)).contains("640hud10"));
    }

    #[test]
    fn graduation_checks_your_names_long_values_and_say_them_by_key() {
        // a name the shared weapons use isn't one of yours to take (it would merge with theirs)
        let gb = Weapon { display: "X".into(), ..defaults("gb12_x") };
        assert!(check(&[gb.clone()]).iter().all(|p| p.field != "name"), "a package's own names are fine");
        assert!(check_own(&[gb]).iter().any(|p| p.field == "name" && p.error));
        // a value the plugin can't read whole is refused, not cut
        let mut w = defaults("long");
        w.display = "Long".into();
        w.pattern = "1 1, ".repeat(90);
        assert!(check(&[w]).iter().any(|p| p.field == "pattern" && p.error && p.text.contains("399")));
        // a check's words go out with their key, so the page can show them in the app's language
        let p = check(&[Weapon { display: String::new(), ..defaults("blank") }]).into_iter().find(|p| p.field == "display").unwrap();
        let v = serde_json::to_value(&p).unwrap();
        // (keys are found by their English, so a sentence two studios share, like Class Studio's
        // tools.classes.displayEmpty, may come back under either key: both say the same)
        let key = v["text_key"].as_str().expect("the check's key goes with it");
        let catalog: serde_json::Value = serde_json::from_str(include_str!("../../../ui/src/locales/en/server.json")).unwrap();
        let en = key.split('.').fold(&catalog, |at, k| &at[k]);
        assert_eq!(en.as_str(), Some("Give it a name players see."), "{key}");
        let p = problem("a", "rate", Msg::new("tools.classes.outOfRange", "The game keeps this between {{min}} and {{max}}.").arg("min", "0.03").arg("max", "5"), false);
        let v = serde_json::to_value(&p).unwrap();
        assert_eq!((v["text_key"].as_str(), v["text_args"]["max"].as_str()), (Some("tools.classes.outOfRange"), Some("5")));
    }

    /// For a bench server (not run by default): the app's own weapons.ini of a few shipped examples,
    /// as Weapon Studio writes them, at LS_BENCH_WEAPONS or ls-bench-weapons in the temp folder (with
    /// their HUD entries beside it).
    #[test]
    #[ignore]
    fn write_examples_for_a_bench() {
        let out = std::env::var("LS_BENCH_WEAPONS").unwrap_or_else(|_| std::env::temp_dir().join("ls-bench-weapons").display().to_string());
        println!("bench weapons: {out}");
        let want = ["launcher", "translocator", "grappling_hook", "medkit", "cluster_grenade", "cluster_bomblet", "sticky_mine", "chain_lightning", "rifle"];
        let list: Vec<Weapon> = templates().into_iter().filter(|w| want.contains(&w.name.as_str())).collect();
        assert_eq!(list.len(), want.len());
        assert!(check(&list).iter().all(|p| !p.error), "{:?}", check(&list));
        let dir = std::path::Path::new(&out);
        std::fs::create_dir_all(dir.join("sprites")).unwrap();
        std::fs::write(dir.join("weapons.ini"), format!("{HEAD}\n{}", write("", &list))).unwrap();
        for w in list.iter().filter(|w| !w.is_item() && !w.is_part()) {
            std::fs::write(dir.join("sprites").join(format!("weapon_lsw_{}.txt", w.name)), hud_txt(w, None)).unwrap();
        }
    }
}
