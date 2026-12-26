//! Class Studio (Tools > Studios): player classes for gm_classes (docs/CLASSES.md). The game's
//! classes.ini edited with real controls, which classes each mode offers (<mode>.classes.ini),
//! the player-model check, and "try it" on the player's running game (`lsc_set`).
//!
//! The file is read the way the plugin reads it: sections are classes, keys in order, numbers
//! clamped, comments cut at `;`, `#` or `//`. Saving edits the file in place (a changed key keeps
//! its line and comment, unknown keys stay, a new class is a new section with what differs from
//! the defaults), and community items' marked blocks (`; >>> from <id>` … `; <<< end <id>`,
//! tools/creaturepack.rs) are kept as they were, read only. Abilities and passive triggers are
//! Weapon Studio's behavior lists (weaponlayer.rs, one schema) and effects its fx lists.
//!
//! Routes (the UI builds on these; every POST needs the panel header, else 403 {"error":"forbidden"};
//! a failure is HTTP 200 {"error": "<plain English>"}):
//!
//! - `GET  /api/tools/classes` → {game, server, file, exists, classes: [Class+{summary}],
//!   installed: [Class+{summary, from}], templates: [Class+{summary}], weapons: [{name, display}],
//!   problems: [{at, field, text, error}], limits: {ranges: [{key,min,max,whole}], teams, sides,
//!   roles, bots, abilityKeys, abilityBots, abilityRanges, triggers, weaponClasses, stockItems,
//!   maxClasses, maxName, maxDisplay, maxDesc, maxWeapons, maxTriggers, layer: weaponlayer schema}}
//! - `POST /api/tools/classes/check` {classes: [Class]} → {problems, classes: [{name, summary}]}
//! - `POST /api/tools/classes/save` {classes: [Class]} → {ok, changed, message, status}
//! - `POST /api/tools/classes/one` {name, class: {key: value...}, from?, remove?} → {ok, changed,
//!   removed, class, problems, message} (one class saved or removed, the others kept)
//! - `POST /api/tools/classes/viz` {name | class: {...}} → classviz::all (stats, compare, timeline)
//! - `POST /api/tools/classes/model-check` {model} → {model, path, found, from, hitGroups,
//!   missingGroups, sequences, missingSequences, problems}
//! - `GET  /api/tools/classes/modes` → {modes: [{id, name, own, pick, when, change,
//!   classes: [{class, team}]}], classes: [{name, display, team}], picks, whens, changes}
//! - `POST /api/tools/classes/modes/save` {mode, pick, when, change, classes: [{class, team}],
//!   reset?} → {ok, changed, message, status}
//! - `GET  /api/tools/classes/live` → {running, plugin?, classes?: [names], message?}
//! - `POST /api/tools/classes/try` {name} → {ok, reply, message} (`lsc_set #1 <name>` on the
//!   running game: the host becomes that class)
//! - `GET  /api/tools/classes/names` → {classes: [{name, display, team, side, role}]}
//! - classsend.rs: `GET /api/tools/classes/servers`, `POST /api/tools/classes/send`
//!   {servers, classes, remove}; classkind.rs: `GET|POST /api/tools/community/publish-class/:name`,
//!   `POST /api/tools/community/remix-class` {name, to}
//!
//! A Class in JSON: {name, display, desc, model, model_t, model_ct, team, side, role, health,
//! armor, helmet, speed, gravity, jump, knockback, weapons, strip, allow, forbid, abilities:
//! [{behaviors, name, key, cd, uses, snd, fx, bot}] (3 to 16), menu_key, low_health, timer, limit, bot, modes,
//! snd_pick, triggers: {"on_<trigger>": list, "fx_<trigger>": list}}. Sent out it also has
//! `summary`, and where its abilities end up in the game (`resolved_keys`): `abilityOn` (one per
//! ability: the key it's on, "menu" for the ability menu, "passive", "" for an empty slot) and
//! `menuOpens` (the key that opens the ability menu, "" when there's nothing in it).
//!
//! The running game's plugin (gm_classes.sma cmd_list / cmd_set) answers `lsc_list` with a
//! `[classes] mode ...` line, then one `  <name> (<shown name>) ...` line per class (and
//! `  #<id> <player>: <class>` lines); `lsc_set #<id> <class>` answers `[classes] <id> -> <class>:
//! done`, or `no such class`.

use super::weapons::{self, fmt_num, Files, Problem};
use crate::i18n::Msg;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const TOOL: &str = "Class Studio";
pub const FILE_REL: &str = "addons/amxmodx/configs/gamemodes/classes.ini";
pub const MODES_DIR: &str = weapons::MODES_DIR;
/// gm_classes' MAX_CLASSES
pub const MAX_CLASSES: usize = 32;
pub const MAX_NAME: usize = 24;
pub const MAX_DISPLAY: usize = 31;
pub const MAX_DESC: usize = 63;
/// weapons given at spawn
pub const MAX_WEAPONS: usize = 8;
/// gm_classes' LSC_SLOTS
pub const MAX_ABILITIES: usize = 16;
/// the ability slots a class always shows (the rest appear as they're added)
pub const SHOWN_ABILITIES: usize = 3;
/// passive triggers set per class
pub const MAX_TRIGGERS: usize = 8;
/// behaviors (or effects) in one list
pub const MAX_LIST: usize = 4;
const NO_GAME: &str = "Set up the game on this computer first.";
/// a worker thread that didn't come back (the panel gets it translated)
fn internal() -> String {
    Msg::new("tools.internalError", "Something went wrong on Loner-Strike's side.").en()
}
/// The characters a shown name refuses (INI and format injection), as weapons.ini's shown name.
pub const REFUSED: [char; 7] = ['"', ';', '%', '[', ']', '=', '|'];

pub const TEAMS: [&str; 3] = ["any", "t", "ct"];
pub const SIDES: [&str; 3] = ["any", "human", "zombie"];
pub const ROLES: [&str; 3] = ["any", "guard", "prisoner"];
pub const BOT_TASTES: [&str; 6] = ["assault", "support", "sniper", "scout", "tank", "stealth"];
pub const ABILITY_KEYS: [&str; 7] = ["flashlight", "nightvision", "spray", "use_hold", "jump_air", "passive", "menu"];
/// the keys that can open the ability menu, in the order the plugin tries them
pub const MENU_KEYS: [&str; 4] = ["use_hold", "nightvision", "spray", "flashlight"];
pub const ABILITY_BOTS: [&str; 6] = ["fight", "escape", "move", "heal", "support", "never"];
/// the first slots' keys when none is written (the rest: the ability menu)
pub const SLOT_KEYS: [&str; SHOWN_ABILITIES] = ["flashlight", "nightvision", "spray"];
pub const TRIGGERS: [&str; 7] = ["spawn", "kill", "hurt", "hit", "low_health", "death", "timer"];
/// the words allow/forbid take besides weapon names
pub const WEAPON_CLASSES: [&str; 7] = ["pistol", "smg", "shotgun", "rifle", "sniper", "mg", "grenade"];
/// stock items a class can be given (besides the stock guns, weapons::BASES)
pub const STOCK_ITEMS: [&str; 5] = ["knife", "hegrenade", "flashbang", "smokegrenade", "c4"];
/// how a mode hands classes out, when, and when a new pick applies
pub const PICKS: [&str; 4] = ["menu", "team", "random", "forced"];
pub const WHENS: [&str; 2] = ["spawn", "round"];
pub const CHANGES: [&str; 2] = ["next", "now"];
/// The hit groups a player model needs (the game's numbering) and what each is.
pub const HIT_GROUPS: [(i32, &str); 7] = [(1, "head"), (2, "chest"), (3, "stomach"), (4, "left arm"), (5, "right arm"), (6, "left leg"), (7, "right leg")];
/// The animations the game plays on every player (besides each weapon's aim and shoot ones).
pub const STD_SEQUENCES: [&str; 8] = ["walk", "run", "jump", "crouch_idle", "crouchrun", "death1", "death2", "death3"];
/// The weapon animation families a player model has: ref_aim_<x>, crouch_aim_<x>, ref_shoot_<x>.
pub const AIM_SUFFIXES: [&str; 11] = ["knife", "onehanded", "dualpistols", "carbine", "ak47", "mp5", "rifle", "shotgun", "m249", "grenade", "c4"];

/// Numbers, the range the plugin keeps them in, and whether it reads a whole number.
pub const RANGES: &[(&str, f32, f32, bool)] = &[
    ("health", 1.0, 10000.0, true),
    ("armor", 0.0, 255.0, true),
    ("helmet", 0.0, 1.0, true),
    ("speed", 0.3, 2.0, false),
    ("gravity", 0.1, 3.0, false),
    ("jump", 0.5, 3.0, false),
    ("knockback", 0.0, 5.0, false),
    ("strip", 0.0, 1.0, true),
    ("low_health", 1.0, 100.0, true),
    ("timer", 1.0, 300.0, false),
    ("limit", 0.0, 32.0, true),
];
/// An ability's numbers (ability<n>_cd, ability<n>_uses).
pub const ABILITY_RANGES: &[(&str, f32, f32, bool)] = &[("cd", 0.0, 300.0, false), ("uses", 0.0, 100.0, true)];
/// The shortest cooldown the plugin keeps for an ability on a key (a passive one has none).
pub const MIN_CD: f32 = 0.5;

/// One ability slot: the behaviors and how they're used.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Ability {
    /// "<behavior> key=value ... | ..." (Weapon Studio's behaviors); "" = no ability in this slot
    pub behaviors: String,
    pub name: String,
    /// flashlight nightvision spray use_hold jump_air passive menu
    pub key: String,
    /// seconds between uses
    pub cd: f32,
    /// per life, 0 = no limit
    pub uses: f32,
    /// sounds under sound/ (written without sound/), space between
    pub snd: String,
    /// effects: "<kind> key=value ... | ..."
    pub fx: String,
    /// fight escape move heal support never
    pub bot: String,
}

impl Default for Ability {
    fn default() -> Self {
        slot_default(0)
    }
}

/// The plugin's defaults for ability slot `i` (0-based).
pub fn slot_default(i: usize) -> Ability {
    Ability { behaviors: String::new(), name: String::new(), key: SLOT_KEYS.get(i).copied().unwrap_or("menu").into(), cd: 10.0, uses: 0.0, snd: String::new(), fx: String::new(), bot: "fight".into() }
}

impl Ability {
    pub fn is_set(&self) -> bool {
        !self.behaviors.trim().is_empty()
    }
    pub fn passive(&self) -> bool {
        self.key == "passive"
    }
}

/// One class, as the game would use it. Field names are the file's keys (`name` is the section;
/// the file's `name =` is `display`; ability<n>_* are `abilities[n-1]`; on_*/fx_* are `triggers`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Class {
    pub name: String,
    pub display: String,
    pub desc: String,
    /// a player model's name (models/player/<m>/<m>.mdl); "" = the team's own
    pub model: String,
    pub model_t: String,
    pub model_ct: String,
    pub team: String,
    pub side: String,
    pub role: String,
    pub health: f32,
    pub armor: f32,
    pub helmet: f32,
    /// times the weapon's own speed
    pub speed: f32,
    /// times the server's gravity
    pub gravity: f32,
    /// times the stock jump height
    pub jump: f32,
    /// times the push taken from hits and blasts
    pub knockback: f32,
    /// given at spawn: stock names and lsw:<name>, space between
    pub weapons: String,
    /// 1: the mode's default weapons go first
    pub strip: f32,
    /// only these may be bought or picked up ("" = any): names, lsw:<name>, weapon classes
    pub allow: String,
    /// never these (the same words)
    pub forbid: String,
    /// three slots or more (a slot without behaviors is no ability)
    pub abilities: Vec<Ability>,
    /// the key that opens the ability menu: use_hold nightvision spray flashlight, "" = the first free
    pub menu_key: String,
    pub low_health: f32,
    pub timer: f32,
    /// at most this many players of a side with it (0 = no limit)
    pub limit: f32,
    /// bot taste: assault support sniper scout tank stealth
    pub bot: String,
    /// mode ids it's offered in, space between ("" = every mode that takes classes)
    pub modes: String,
    pub snd_pick: String,
    /// passive triggers (`on_<trigger>`: behaviors) and their effects (`fx_<trigger>`)
    pub triggers: BTreeMap<String, String>,
}

impl Default for Class {
    fn default() -> Self {
        defaults("")
    }
}

/// The plugin's defaults.
pub fn defaults(name: &str) -> Class {
    Class {
        name: name.into(),
        display: name.into(),
        desc: String::new(),
        model: String::new(),
        model_t: String::new(),
        model_ct: String::new(),
        team: "any".into(),
        side: "any".into(),
        role: "any".into(),
        health: 100.0,
        armor: 0.0,
        helmet: 0.0,
        speed: 1.0,
        gravity: 1.0,
        jump: 1.0,
        knockback: 1.0,
        weapons: String::new(),
        strip: 0.0,
        allow: String::new(),
        forbid: String::new(),
        abilities: (0..SHOWN_ABILITIES).map(slot_default).collect(),
        menu_key: String::new(),
        low_health: 30.0,
        timer: 10.0,
        limit: 0.0,
        bot: "assault".into(),
        modes: String::new(),
        snd_pick: String::new(),
        triggers: BTreeMap::new(),
    }
}

/// The keys before the abilities, in the order a new section writes them.
const HEAD_KEYS: [&str; 19] = ["name", "desc", "model", "model_t", "model_ct", "team", "side", "role", "health", "armor", "helmet", "speed", "gravity", "jump", "knockback", "weapons", "strip", "allow", "forbid"];
const ABILITY_PARTS: [&str; 8] = ["", "_name", "_key", "_cd", "_uses", "_snd", "_fx", "_bot"];

/// Every key, in the order a new section writes them.
pub fn all_keys() -> Vec<String> {
    let mut out: Vec<String> = HEAD_KEYS.iter().map(|k| k.to_string()).collect();
    for n in 1..=MAX_ABILITIES {
        for p in ABILITY_PARTS {
            out.push(format!("ability{n}{p}"));
        }
    }
    for t in TRIGGERS {
        out.push(format!("on_{t}"));
    }
    out.push("low_health".into());
    out.push("timer".into());
    for t in TRIGGERS {
        out.push(format!("fx_{t}"));
    }
    for k in ["menu_key", "limit", "bot", "modes", "snd_pick"] {
        out.push(k.into());
    }
    out
}

fn range_of(key: &str) -> Option<(f32, f32, bool)> {
    RANGES.iter().find(|r| r.0 == key).map(|r| (r.1, r.2, r.3))
}

/// `ability<n><part>` as (slot from 0, part).
fn ability_key(key: &str) -> Option<(usize, &'static str)> {
    let rest = key.strip_prefix("ability")?;
    if rest.starts_with('0') {
        return None;
    }
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let d: usize = rest[..digits].parse().ok()?;
    if !(1..=MAX_ABILITIES).contains(&d) {
        return None;
    }
    let part = &rest[digits..];
    ABILITY_PARTS.iter().find(|p| **p == part).map(|p| (d - 1, *p))
}

/// `on_<trigger>` / `fx_<trigger>` of a trigger the plugin knows.
fn trigger_key(key: &str) -> bool {
    key.strip_prefix("on_").or_else(|| key.strip_prefix("fx_")).is_some_and(|t| TRIGGERS.contains(&t))
}

/// atof as the plugin's str_to_float reads it: a leading number, else 0.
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

fn clamp_num(v: &str, lo: f32, hi: f32, whole: bool) -> f32 {
    let mut x = atof(v);
    if whole {
        x = x.trunc();
    }
    x.clamp(lo, hi)
}

fn choose(words: &[&str], v: &str) -> Option<String> {
    words.iter().find(|w| w.eq_ignore_ascii_case(v)).map(|w| w.to_string())
}

/// A behavior or effect list as the file writes it: one space between words, " | " between entries.
pub fn list_norm(v: &str) -> String {
    v.split('|').map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" | ")
}

/// Words, one space between (weapon lists, mode ids, sounds); lower case when `lower`.
fn words_norm(v: &str, lower: bool) -> String {
    let w = v.split([' ', ',', '\t']).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
    if lower {
        w.to_ascii_lowercase()
    } else {
        w
    }
}

impl Class {
    /// At least `n` ability slots (never past the most a class can have).
    fn pad(&mut self, n: usize) {
        while self.abilities.len() < n.min(MAX_ABILITIES) {
            let i = self.abilities.len();
            self.abilities.push(slot_default(i));
        }
        self.abilities.truncate(MAX_ABILITIES);
    }

    /// The slots a class shows: three, and up to its last ability.
    fn tidy_slots(&mut self) {
        self.pad(SHOWN_ABILITIES);
        while self.abilities.len() > SHOWN_ABILITIES && self.abilities.last().is_some_and(|a| !a.is_set()) {
            self.abilities.pop();
        }
    }

    /// Where its abilities end up in the game, as gm_classes' resolve_keys does it: for each slot
    /// the key ("menu": the ability menu, "passive", "" for an empty slot), and the key that opens
    /// the menu ("" when nothing is in it). A key holds one ability, the first; the rest go to the
    /// menu. The menu's key is `menu_key`, else the first of MENU_KEYS without an ability, else
    /// use_hold; an ability on it goes to the menu too.
    pub fn resolved_keys(&self) -> (Vec<String>, String) {
        let mut on: Vec<String> = Vec::new();
        for a in self.abilities.iter().take(MAX_ABILITIES) {
            let k = if !a.is_set() {
                ""
            } else if a.passive() {
                "passive"
            } else if on.contains(&a.key) {
                "menu"
            } else {
                a.key.as_str()
            };
            on.push(k.to_string());
        }
        if !on.iter().any(|k| k == "menu") {
            return (on, String::new());
        }
        let asked = MENU_KEYS.iter().find(|k| **k == self.menu_key);
        let key = asked.or_else(|| MENU_KEYS.iter().find(|k| !on.iter().any(|o| o == *k))).copied().unwrap_or(MENU_KEYS[0]);
        for o in on.iter_mut().filter(|o| o.as_str() == key) {
            *o = "menu".to_string();
        }
        (on, key.to_string())
    }

    /// Ability slot `i` (0-based), the default when the list is short.
    pub fn ability(&self, i: usize) -> Ability {
        self.abilities.get(i).cloned().unwrap_or_else(|| slot_default(i))
    }

    /// A key's value as the file writes it.
    pub fn get(&self, key: &str) -> String {
        let n = |v: f32| fmt_num(v);
        if let Some((i, part)) = ability_key(key) {
            let a = self.ability(i);
            return match part {
                "" => a.behaviors,
                "_name" => a.name,
                "_key" => a.key,
                "_cd" => n(a.cd),
                "_uses" => n(a.uses),
                "_snd" => a.snd,
                "_fx" => a.fx,
                _ => a.bot,
            };
        }
        match key {
            "name" | "display" => self.display.clone(),
            "desc" => self.desc.clone(),
            "model" => self.model.clone(),
            "model_t" => self.model_t.clone(),
            "model_ct" => self.model_ct.clone(),
            "team" => self.team.clone(),
            "side" => self.side.clone(),
            "role" => self.role.clone(),
            "health" => n(self.health),
            "armor" => n(self.armor),
            "helmet" => n(self.helmet),
            "speed" => n(self.speed),
            "gravity" => n(self.gravity),
            "jump" => n(self.jump),
            "knockback" => n(self.knockback),
            "weapons" => self.weapons.clone(),
            "strip" => n(self.strip),
            "allow" => self.allow.clone(),
            "forbid" => self.forbid.clone(),
            "menu_key" => self.menu_key.clone(),
            "low_health" => n(self.low_health),
            "timer" => n(self.timer),
            "limit" => n(self.limit),
            "bot" => self.bot.clone(),
            "modes" => self.modes.clone(),
            "snd_pick" => self.snd_pick.clone(),
            k => self.triggers.get(k).cloned().unwrap_or_default(),
        }
    }

    fn num_mut(&mut self, key: &str) -> Option<&mut f32> {
        Some(match key {
            "health" => &mut self.health,
            "armor" => &mut self.armor,
            "helmet" => &mut self.helmet,
            "speed" => &mut self.speed,
            "gravity" => &mut self.gravity,
            "jump" => &mut self.jump,
            "knockback" => &mut self.knockback,
            "strip" => &mut self.strip,
            "low_health" => &mut self.low_health,
            "timer" => &mut self.timer,
            "limit" => &mut self.limit,
            _ => return None,
        })
    }

    /// Sets a key the way the plugin reads it (clamped; a choice it doesn't know keeps what was
    /// there, an unknown side or team reads as any). Control characters never get in: nothing
    /// can start a new key or [section] in classes.ini, whatever the UI, MCP or a package sends.
    pub fn set(&mut self, key: &str, value: &str) {
        let k = key.trim().to_ascii_lowercase();
        let k = if k == "display" { "name".to_string() } else { k };
        let clean: String = value.chars().filter(|c| !c.is_control()).collect();
        let v = clean.trim();
        if let Some((lo, hi, whole)) = range_of(&k) {
            if let Some(f) = self.num_mut(&k) {
                *f = clamp_num(v, lo, hi, whole);
            }
            return;
        }
        if let Some((i, part)) = ability_key(&k) {
            self.pad(SHOWN_ABILITIES.max(i + 1));
            let a = &mut self.abilities[i];
            match part {
                "" => a.behaviors = list_norm(v),
                "_name" => a.name = v.to_string(),
                "_key" => {
                    if let Some(w) = choose(&ABILITY_KEYS, v) {
                        a.key = w;
                    }
                }
                "_cd" => a.cd = clamp_num(v, ABILITY_RANGES[0].1, ABILITY_RANGES[0].2, false),
                "_uses" => a.uses = clamp_num(v, ABILITY_RANGES[1].1, ABILITY_RANGES[1].2, true),
                "_snd" => a.snd = words_norm(v, false),
                "_fx" => a.fx = list_norm(v),
                _ => {
                    if let Some(w) = choose(&ABILITY_BOTS, v) {
                        a.bot = w;
                    }
                }
            }
            return;
        }
        if trigger_key(&k) {
            let n = list_norm(v);
            if n.is_empty() {
                self.triggers.remove(&k);
            } else {
                self.triggers.insert(k, n);
            }
            return;
        }
        let v = v.to_string();
        match k.as_str() {
            "name" => self.display = v,
            "desc" => self.desc = v,
            "model" => self.model = v,
            "model_t" => self.model_t = v,
            "model_ct" => self.model_ct = v,
            "team" => self.team = choose(&TEAMS, &v).unwrap_or_else(|| "any".into()),
            "side" => self.side = choose(&SIDES, &v).unwrap_or_else(|| "any".into()),
            "role" => self.role = choose(&ROLES, &v).unwrap_or_else(|| "any".into()),
            "menu_key" => self.menu_key = choose(&MENU_KEYS, &v).unwrap_or_default(),
            "bot" => {
                if let Some(w) = choose(&BOT_TASTES, &v) {
                    self.bot = w;
                }
            }
            "weapons" => self.weapons = words_norm(&v, true),
            "allow" => self.allow = words_norm(&v, true),
            "forbid" => self.forbid = words_norm(&v, true),
            "modes" => self.modes = words_norm(&v, true),
            "snd_pick" => self.snd_pick = v,
            _ => {}
        }
    }

    /// As the game would hold it after reading these values back (a slot without behaviors is
    /// back to its defaults).
    pub fn settled(&self) -> Class {
        let mut c = defaults(&self.name);
        for k in all_keys() {
            c.set(&k, &self.get(&k));
        }
        for (i, a) in c.abilities.iter_mut().enumerate() {
            if !a.is_set() {
                *a = slot_default(i);
            }
        }
        c.tidy_slots();
        c
    }

    /// The abilities in use: (slot from 0, ability).
    pub fn used_abilities(&self) -> Vec<(usize, Ability)> {
        (0..MAX_ABILITIES).map(|i| (i, self.ability(i))).filter(|(_, a)| a.is_set()).collect()
    }

    /// Every word of weapons, allow and forbid, lower case.
    pub fn weapon_words(&self) -> Vec<String> {
        self.weapons.split_whitespace().chain(self.allow.split_whitespace()).chain(self.forbid.split_whitespace()).map(|w| w.to_ascii_lowercase()).collect()
    }

    /// The custom weapons it names (`lsw:<name>` in its lists, and weapons its behaviors spawn
    /// or switch to), each once.
    pub fn custom_weapons(&self) -> Vec<String> {
        let mut out: Vec<String> = self.weapon_words().iter().filter_map(|w| w.strip_prefix("lsw:").map(str::to_string)).filter(|n| weapons::valid_name(n)).collect();
        out.extend(super::weaponlayer::needs(&self.behavior_lists()));
        out.sort();
        out.dedup();
        out
    }

    /// Its behavior lists (abilities, then passive triggers) under weaponlayer keys, so the
    /// shared helpers (needs, creature types) read them: all of them as one list under a
    /// stand-in key.
    pub fn behavior_lists(&self) -> BTreeMap<String, String> {
        let mut all: Vec<String> = self.used_abilities().into_iter().map(|(_, a)| a.behaviors).collect();
        all.extend(TRIGGERS.iter().filter_map(|t| self.triggers.get(&format!("on_{t}")).cloned()));
        BTreeMap::from([(PROXY_ON.to_string(), all.join(" | "))])
    }

    /// The Creature Studio types its behaviors spawn.
    pub fn creature_types(&self) -> Vec<String> {
        super::weaponlayer::creature_types(&self.behavior_lists())
    }

    /// The player models it names (model, model_t, model_ct), each once.
    pub fn models(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for m in [&self.model, &self.model_t, &self.model_ct] {
            let m = m.trim();
            if !m.is_empty() && !out.iter().any(|x| x.eq_ignore_ascii_case(m)) {
                out.push(m.to_string());
            }
        }
        out
    }
}

/// a weaponlayer key standing in for a class's behavior lists (not on_use or on_pickup: those
/// note "items only")
const PROXY_ON: &str = "on_primary";
/// a weaponlayer effects key standing in for a class's effect lists
const PROXY_FX: &str = "fx_fire";

/// What a class's text would read as through `weaponlayer::rewrite` and back: its behavior and
/// effect lists with every file through `file` and every weapon name through `name` (sharing).
pub fn rewrite_lists(c: &Class, file: &mut dyn FnMut(&str) -> String, name: &dyn Fn(&str) -> String) -> Class {
    let mut out = c.clone();
    out.pad(SHOWN_ABILITIES);
    for a in out.abilities.iter_mut() {
        if a.is_set() {
            a.behaviors = rewrite_one(PROXY_ON, &a.behaviors, &mut *file, name);
        }
        if !a.fx.is_empty() {
            a.fx = rewrite_one(PROXY_FX, &a.fx, &mut *file, name);
        }
    }
    let keys: Vec<String> = out.triggers.keys().cloned().collect();
    for k in keys {
        let v = out.triggers.get(&k).cloned().unwrap_or_default();
        let nv = if k.starts_with("fx_") { rewrite_one(PROXY_FX, &v, &mut *file, name) } else { rewrite_one(PROXY_ON, &v, &mut *file, name) };
        out.triggers.insert(k, nv);
    }
    out
}

/// One list through `weaponlayer::rewrite` under a stand-in key.
fn rewrite_one(key: &str, v: &str, file: &mut dyn FnMut(&str) -> String, name: &dyn Fn(&str) -> String) -> String {
    let mut m = BTreeMap::new();
    m.insert(key.to_string(), v.to_string());
    super::weaponlayer::rewrite(&m, file, name).remove(key).unwrap_or_default()
}

/// A class's behavior lists with the creature types they spawn renamed (a type packed under the
/// sharer's name).
pub fn rename_creatures(c: &Class, renames: &BTreeMap<String, String>) -> Class {
    let mut out = c.clone();
    out.pad(SHOWN_ABILITIES);
    let one = |v: &str| -> String {
        let mut m = BTreeMap::new();
        m.insert(PROXY_ON.to_string(), v.to_string());
        super::weaponlayer::rename_creatures(&m, renames).remove(PROXY_ON).unwrap_or_default()
    };
    for a in out.abilities.iter_mut().filter(|a| a.is_set()) {
        a.behaviors = one(&a.behaviors);
    }
    for (k, v) in out.triggers.iter_mut() {
        if k.starts_with("on_") {
            *v = one(v.as_str());
        }
    }
    out
}

/// What the player would see in the pick menu: one line.
pub fn summary(c: &Class) -> String {
    let mut parts = vec![format!("{} health", fmt_num(c.health))];
    if c.armor > 0.0 {
        parts.push(format!("{} armor{}", fmt_num(c.armor), if c.helmet >= 1.0 { " and helmet" } else { "" }));
    }
    if (c.speed - 1.0).abs() > 0.001 {
        parts.push(format!("{}% speed", fmt_num((c.speed * 100.0).round())));
    }
    if (c.jump - 1.0).abs() > 0.001 || (c.gravity - 1.0).abs() > 0.001 {
        parts.push(format!("jumps {} units", fmt_num((45.0 * c.jump / c.gravity.max(0.1)).round())));
    }
    // (three, and how many more)
    let (on, _) = c.resolved_keys();
    let used = c.used_abilities();
    for (i, a) in used.iter().take(SHOWN_ABILITIES) {
        let n = if a.name.is_empty() { a.behaviors.split_whitespace().next().unwrap_or("").to_string() } else { a.name.clone() };
        parts.push(if a.passive() { format!("{n} (always on)") } else { format!("{n} ({}, {} s)", on.get(*i).unwrap_or(&a.key), fmt_num(a.cd.max(MIN_CD))) });
    }
    if used.len() > SHOWN_ABILITIES {
        parts.push(format!("{} more abilities", used.len() - SHOWN_ABILITIES));
    }
    parts.join(", ")
}

// ---- the file ----------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Line {
    Other,
    Section(String),
    /// key, value, where the value sits (start, end before the comment)
    Key { key: String, at: (usize, usize) },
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

fn classify(raw: &str) -> (Line, String) {
    let line = raw.trim_end_matches(['\r', '\n']);
    let c = comment_at(line);
    let body = &line[..c];
    let t = body.trim_matches([' ', '\t']);
    if t.is_empty() {
        return (Line::Other, String::new());
    }
    if let Some(rest) = t.strip_prefix('[') {
        let name = rest.split(']').next().unwrap_or("");
        return (Line::Section(name.trim().to_ascii_lowercase()), String::new());
    }
    let Some(eq) = body.find('=') else { return (Line::Other, String::new()) };
    let key = body[..eq].trim_matches([' ', '\t']).to_ascii_lowercase();
    let after = &body[eq + 1..];
    let lead = after.len() - after.trim_start_matches([' ', '\t']).len();
    let value = after.trim_matches([' ', '\t']).to_string();
    let start = eq + 1 + lead;
    (Line::Key { key, at: (start, start + value.len()) }, value)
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

/// A class section name the plugin takes.
pub fn valid_name(n: &str) -> bool {
    !n.is_empty() && n.len() <= MAX_NAME && n.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// The classes the plugin would have from this text, in order (32 at most; a repeated section
/// adds to the first).
pub fn parse(text: &str) -> Vec<Class> {
    let mut out: Vec<Class> = Vec::new();
    let mut cur: Option<usize> = None;
    for raw in text.lines() {
        match classify(raw) {
            (Line::Section(name), _) => {
                cur = None;
                if !valid_name(&name) {
                    continue;
                }
                if let Some(i) = out.iter().position(|c| c.name == name) {
                    cur = Some(i);
                } else if out.len() < MAX_CLASSES {
                    out.push(defaults(&name));
                    cur = Some(out.len() - 1);
                }
            }
            (Line::Key { key, .. }, value) => {
                if let Some(i) = cur {
                    out[i].set(&key, &value);
                }
            }
            (Line::Other, _) => {}
        }
    }
    out
}

/// A key whose line goes when its value is back to the default (abilities, triggers, effects).
fn optional(k: &str) -> bool {
    k.starts_with("ability") || trigger_key(k)
}

/// The keys a section always writes for an ability in use (it reads on its own).
fn always(k: &str, c: &Class) -> bool {
    if k == "name" {
        return true;
    }
    match ability_key(k) {
        Some((i, p)) => c.ability(i).is_set() && ["", "_name", "_key", "_cd"].contains(&p),
        None => false,
    }
}

/// The text with these classes (and only these) in the player's part: changed keys edited in
/// place, new classes appended with what differs from the defaults, gone ones removed. Lines
/// it doesn't know (other keys, comments) stay as they are.
pub fn write(old: &str, list: &[Class]) -> String {
    let (mut lines, crlf, final_nl) = lines_of(old);
    let had = parse(old);
    let sections = |lines: &[String]| -> Vec<(String, usize, usize)> {
        let mut out: Vec<(String, usize, usize)> = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            if let (Line::Section(n), _) = classify(l) {
                if let Some(last) = out.last_mut() {
                    last.2 = i;
                }
                out.push((n, i, lines.len()));
            }
        }
        out
    };
    // gone classes: their sections out (from the end, so the indexes hold)
    for (name, from, to) in sections(&lines).into_iter().rev() {
        if valid_name(&name) && !list.iter().any(|c| c.name == name) {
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
    let keys = all_keys();
    for c in list {
        let c = c.settled();
        let d = defaults(&c.name);
        let found = sections(&lines).into_iter().any(|s| s.0 == c.name);
        if found {
            let was = had.iter().find(|x| x.name == c.name).cloned().unwrap_or_else(|| defaults(&c.name));
            for k in &keys {
                let now = c.get(k);
                // (an ability taken out: every line of it goes, the ones at their defaults too)
                let gone = ability_key(k).is_some_and(|(i, _)| was.ability(i).is_set() && !c.ability(i).is_set());
                if now == was.get(k) && !gone {
                    continue;
                }
                // (bounds again each key: an added line moves the section's end)
                let Some((_, from, to)) = sections(&lines).into_iter().find(|s| s.0 == c.name) else { break };
                let mut at_line: Option<usize> = None;
                let mut last_key = from;
                for (i, line) in lines.iter().enumerate().take(to).skip(from + 1) {
                    if let (Line::Key { key, .. }, _) = classify(line) {
                        let key = if key == "display" { "name".to_string() } else { key };
                        if key == *k {
                            at_line = Some(i);
                        }
                        last_key = i;
                    }
                }
                match at_line {
                    // (an ability, trigger or effect back to its default: its line goes)
                    Some(i) if optional(k) && now == d.get(k) => {
                        lines.remove(i);
                    }
                    Some(i) => {
                        if let (Line::Key { at, .. }, _) = classify(&lines[i]) {
                            let l = &lines[i];
                            lines[i] = format!("{}{}{}", &l[..at.0], now, &l[at.1..]);
                        }
                    }
                    None if gone => {}
                    None => {
                        let pad = 12usize.saturating_sub(k.len());
                        lines.insert(last_key + 1, format!("{k}{} = {now}", " ".repeat(pad)));
                    }
                }
            }
        } else {
            if lines.last().map(|l| !l.trim().is_empty()).unwrap_or(false) {
                lines.push(String::new());
            }
            lines.push(format!("[{}]", c.name));
            for k in &keys {
                let v = c.get(k);
                if v != d.get(k) || always(k, &c) {
                    let pad = 12usize.saturating_sub(k.len());
                    lines.push(format!("{k}{} = {v}", " ".repeat(pad)));
                }
            }
        }
    }
    join_lines(&lines, crlf, final_nl || !lines.is_empty())
}

const HEAD: &str = "; classes.ini: player classes for gm_classes (docs/CLASSES.md). Made in Tools > Class Studio; edit freely.\n; Each [section] is a class: a player model, stats, weapons and up to 16 abilities on the game's own keys and the ability menu.\n";

// ---- checking ----------------------------------------------------------------------------------

fn problem(at: &str, field: &str, text: impl Into<String>, error: bool) -> Problem {
    Problem { at: at.into(), field: field.into(), text: text.into(), error }
}

pub fn name_problem(n: &str) -> Option<String> {
    if n.is_empty() {
        return Some(Msg::new("tools.classes.nameEmpty", "Give it a name.").en());
    }
    if n.len() > MAX_NAME {
        return Some(Msg::new("tools.classes.nameLong", "Keep the name to {{max}} characters.").arg("max", MAX_NAME).en());
    }
    if !n.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
        return Some(Msg::new("tools.classes.nameChars", "Use small letters, digits and _ only (commands and plugins name it).").en());
    }
    if ["none", "random", "all", "any"].contains(&n) {
        return Some(Msg::new("tools.classes.nameReserved", "That word means something else in the class commands: pick another name.").en());
    }
    None
}

/// A shown text (name, description, an ability's name): what's wrong with it, if anything.
fn shown_problem(v: &str, max: usize) -> Option<String> {
    if let Some(t) = weapons::shown_too_long(v, max) {
        return Some(t);
    }
    if v.contains(REFUSED) || v.chars().any(char::is_control) || cut_short(v) {
        return Some(Msg::new("tools.classes.shownCharsAll", "It can't have \" ; % [ ] = | # // or line breaks.").en());
    }
    None
}

/// `#` and `//` start a comment in the game's .ini files (gm_classes and the app read a line only
/// up to them): a value with one would lose the rest.
pub fn cut_short(v: &str) -> bool {
    v.contains('#') || v.contains("//")
}

fn comment_problem(at: &str, field: &str) -> Problem {
    problem(at, field, Msg::new("tools.classes.commentChars", "# and // start a comment in the game's file: everything after them would be lost.").en(), true)
}

/// A player model's name (models/player/<m>/<m>.mdl): plain, no spaces, dots or slashes.
pub fn model_name_ok(m: &str) -> bool {
    !m.is_empty()
        && m.len() <= 31
        && m.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        && !m.starts_with('-')
        && crate::content::safe_part(m)
        && !crate::setup::record::windows_unsafe(m)
}

/// Where a player model's file is (a safe relative game path), when the name is one.
pub fn player_model_rel(m: &str) -> Option<String> {
    let rel = format!("models/player/{m}/{m}.mdl");
    (model_name_ok(m) && weapons::safe_rel(&rel)).then_some(rel)
}

/// Is `w` a stock weapon or item a class can be given or named with?
pub fn stock_word(w: &str) -> bool {
    let w = w.strip_prefix("weapon_").unwrap_or(w);
    weapons::base(w).is_some() || STOCK_ITEMS.contains(&w)
}

/// What's wrong with one word of weapons / allow / forbid, if anything. `known`: the custom
/// weapons this game has; `classes_ok`: weapon classes count (allow, forbid).
pub fn weapon_word_problem(w: &str, known: &[String], classes_ok: bool) -> Option<String> {
    let w = w.to_ascii_lowercase();
    if let Some(n) = w.strip_prefix("lsw:") {
        if !weapons::valid_name(n) {
            return Some(Msg::new("tools.classes.weaponBadName", "{{word}} isn't a custom weapon's name.").arg("word", &w).en());
        }
        if !known.iter().any(|k| k == n) {
            return Some(Msg::new("tools.classes.weaponMissing", "There's no custom weapon {{name}} in this game: make it in Weapon Studio (or get it from Community), or take it out.").arg("name", n).en());
        }
        return None;
    }
    if stock_word(&w) || (classes_ok && WEAPON_CLASSES.contains(&w.as_str())) {
        return None;
    }
    if known.iter().any(|k| *k == w) {
        return Some(Msg::new("tools.classes.weaponWriteLsw", "Write custom weapons as lsw:{{name}}.").arg("name", &w).en());
    }
    Some(Msg::new("tools.classes.weaponUnknown", "{{word}} isn't a stock weapon, lsw:<name> or a weapon class.").arg("word", &w).en())
}

/// One behavior or effect list checked through Weapon Studio's schema, the problems put on
/// `field` of class `at`.
fn list_problems(at: &str, field: &str, value: &str, fx: bool, weapon_names: &[&str]) -> Vec<Problem> {
    let mut m = BTreeMap::new();
    m.insert(if fx { PROXY_FX } else { PROXY_ON }.to_string(), value.to_string());
    // (the shared check counts a weapon's trigger or event: a class's list says it its own way)
    let mut out: Vec<Problem> = super::weaponlayer::check(at, &m, weapon_names, false)
        .into_iter()
        .filter(|p| !p.text.starts_with("Up to 4 "))
        .map(|mut p| {
            p.field = field.into();
            p
        })
        .collect();
    if super::weaponlayer::entries(value).len() > MAX_LIST {
        out.push(problem(at, field, Msg::new("tools.classes.listCount", "Up to {{max}} in a list.").arg("max", MAX_LIST).en(), true));
    }
    out
}

/// What's wrong with these classes, before anything is written. Errors stop a save; notes
/// don't. `known`: the custom weapons this game has (yours and installed, parts too).
pub fn check(list: &[Class], known: &[String]) -> Vec<Problem> {
    let mut out = Vec::new();
    if list.len() > MAX_CLASSES {
        out.push(problem("", "", Msg::new("tools.classes.tooMany", "The game takes {{max}} classes: remove some.").arg("max", MAX_CLASSES).en(), true));
    }
    let weapon_names: Vec<&str> = known.iter().map(String::as_str).collect();
    for (i, c) in list.iter().enumerate() {
        let at = c.name.as_str();
        if let Some(t) = name_problem(&c.name) {
            out.push(problem(at, "name", t, true));
        }
        if list[..i].iter().any(|x| x.name == c.name) {
            out.push(problem(at, "name", Msg::new("tools.classes.nameTwice", "Two classes have this name.").en(), true));
        }
        if c.display.trim().is_empty() {
            out.push(problem(at, "display", Msg::new("tools.classes.displayEmpty", "Give it a name players see.").en(), true));
        } else if let Some(t) = shown_problem(&c.display, MAX_DISPLAY) {
            out.push(problem(at, "display", t, true));
        }
        if let Some(t) = shown_problem(&c.desc, MAX_DESC) {
            out.push(problem(at, "desc", t, true));
        }
        for (k, v) in [("display", &c.display), ("desc", &c.desc)].into_iter().map(|(k, v)| (k.to_string(), v)).chain(c.abilities.iter().take(MAX_ABILITIES).enumerate().filter(|(_, a)| a.is_set()).map(|(i, a)| (format!("ability{}_name", i + 1), &a.name))) {
            if let Some(t) = weapons::shown_undrawn(v) {
                out.push(problem(at, &k, t, false));
            }
        }
        // every other free text: one line (a value with a line break could start a key)
        for (k, v) in [("model", &c.model), ("model_t", &c.model_t), ("model_ct", &c.model_ct), ("weapons", &c.weapons), ("allow", &c.allow), ("forbid", &c.forbid), ("modes", &c.modes), ("snd_pick", &c.snd_pick)] {
            if v.chars().any(char::is_control) {
                out.push(problem(at, k, Msg::new("tools.classes.controlChars", "This can't have line breaks, tabs or other control characters.").en(), true));
            }
        }
        for (k, v) in [("model", &c.model), ("model_t", &c.model_t), ("model_ct", &c.model_ct)] {
            if !v.is_empty() && player_model_rel(v).is_none() {
                out.push(problem(at, k, Msg::new("tools.classes.modelName", "A player model is its folder's name under models/player/ (letters, digits, _ and -, 31 at most).").en(), true));
            }
        }
        for (k, words, v) in [("team", &TEAMS[..], &c.team), ("side", &SIDES[..], &c.side), ("role", &ROLES[..], &c.role), ("bot", &BOT_TASTES[..], &c.bot)] {
            if !words.contains(&v.as_str()) {
                out.push(problem(at, k, Msg::new("tools.classes.notAChoice", "{{value}} isn't one the game knows ({{words}}).").arg("value", v).arg("words", words.join(", ")).en(), true));
            }
        }
        for (k, lo, hi, _) in RANGES {
            let x: f32 = c.get(k).parse().unwrap_or(f32::NAN);
            if !x.is_finite() {
                out.push(problem(at, k, Msg::new("tools.classes.typeNumber", "Type a number.").en(), true));
            } else if x < *lo || x > *hi {
                out.push(problem(at, k, Msg::new("tools.classes.outOfRange", "The game keeps this between {{min}} and {{max}}.").arg("min", fmt_num(*lo)).arg("max", fmt_num(*hi)).en(), false));
            }
        }
        // weapons: given (8 at most), allowed, forbidden
        let given: Vec<&str> = c.weapons.split_whitespace().collect();
        if given.len() > MAX_WEAPONS {
            out.push(problem(at, "weapons", Msg::new("tools.classes.tooManyWeapons", "Up to {{max}} weapons at spawn.").arg("max", MAX_WEAPONS).en(), true));
        }
        for (k, v, classes_ok) in [("weapons", &c.weapons, false), ("allow", &c.allow, true), ("forbid", &c.forbid, true)] {
            for w in v.split_whitespace() {
                if let Some(t) = weapon_word_problem(w, known, classes_ok) {
                    out.push(problem(at, k, t, true));
                }
            }
        }
        let forbid: Vec<String> = c.forbid.split_whitespace().map(str::to_ascii_lowercase).collect();
        if let Some(w) = given.iter().find(|w| forbid.contains(&w.to_ascii_lowercase())) {
            out.push(problem(at, "forbid", Msg::new("tools.classes.givenForbidden", "{{word}} is given at spawn and forbidden: the class drops it.").arg("word", w).en(), false));
        }
        if c.modes.split_whitespace().any(|m| !weapons::mode_ok(m)) {
            out.push(problem(at, "modes", Msg::new("tools.classes.modeIds", "Mode ids are small letters, digits and _, space between.").en(), true));
        }
        if !c.snd_pick.is_empty() && !c.snd_pick.split_whitespace().all(super::creatures::safe_sound) {
            out.push(problem(at, "snd_pick", Msg::new("tools.classes.soundPath", "A sound is a .wav under sound/ (written without sound/).").en(), true));
        }
        // abilities: each a behavior list on a key (or the ability menu)
        if c.abilities.len() > MAX_ABILITIES {
            out.push(problem(at, "abilities", Msg::new("tools.classes.tooManyAbilities", "Up to {{max}} abilities.").arg("max", MAX_ABILITIES).en(), true));
        }
        if !c.menu_key.is_empty() && !MENU_KEYS.contains(&c.menu_key.as_str()) {
            out.push(problem(at, "menu_key", Msg::new("tools.classes.notAChoice", "{{value}} isn't one the game knows ({{words}}).").arg("value", &c.menu_key).arg("words", MENU_KEYS.join(", ")).en(), true));
        }
        let (_, menu_opens) = c.resolved_keys();
        let mut keys_used: Vec<String> = Vec::new();
        for (slot, a) in c.abilities.iter().take(MAX_ABILITIES).enumerate().filter(|(_, a)| a.is_set()) {
            let f = |p: &str| format!("ability{}{p}", slot + 1);
            out.extend(list_problems(at, &f(""), &a.behaviors, false, &weapon_names));
            if a.name.trim().is_empty() {
                out.push(problem(at, &f("_name"), Msg::new("tools.classes.abilityName", "Give the ability a name players see.").en(), false));
            } else if let Some(t) = shown_problem(&a.name, MAX_DISPLAY) {
                out.push(problem(at, &f("_name"), t, true));
            }
            if !ABILITY_KEYS.contains(&a.key.as_str()) {
                out.push(problem(at, &f("_key"), Msg::new("tools.classes.notAChoice", "{{value}} isn't one the game knows ({{words}}).").arg("value", &a.key).arg("words", ABILITY_KEYS.join(", ")).en(), true));
            } else if !a.passive() && a.key != "menu" {
                if keys_used.contains(&a.key) {
                    out.push(problem(at, &f("_key"), Msg::new("tools.classes.keyShared", "Another ability is on {{key}} already: this one goes on the ability menu.").arg("key", &a.key).en(), false));
                } else if a.key == menu_opens {
                    out.push(problem(at, &f("_key"), Msg::new("tools.classes.keyOpensMenu", "{{key}} opens the ability menu, so this one is in the menu. Leave a key free to keep it.").arg("key", &a.key).en(), false));
                }
                keys_used.push(a.key.clone());
            }
            if !ABILITY_BOTS.contains(&a.bot.as_str()) {
                out.push(problem(at, &f("_bot"), Msg::new("tools.classes.notAChoice", "{{value}} isn't one the game knows ({{words}}).").arg("value", &a.bot).arg("words", ABILITY_BOTS.join(", ")).en(), true));
            }
            if !a.cd.is_finite() || !a.uses.is_finite() {
                out.push(problem(at, &f("_cd"), Msg::new("tools.classes.typeNumber", "Type a number.").en(), true));
            } else {
                if !a.passive() && a.cd < MIN_CD {
                    out.push(problem(at, &f("_cd"), Msg::new("tools.classes.cdShort", "The game waits at least half a second between uses.").en(), false));
                }
                if a.cd > ABILITY_RANGES[0].2 || a.uses > ABILITY_RANGES[1].2 || a.uses < 0.0 || a.cd < 0.0 {
                    out.push(problem(at, &f("_cd"), Msg::new("tools.classes.abilityRange", "Cooldowns go up to 300 seconds and uses up to 100.").en(), false));
                }
            }
            if a.snd.split_whitespace().count() > 2 || !a.snd.split_whitespace().all(super::creatures::safe_sound) {
                out.push(problem(at, &f("_snd"), Msg::new("tools.classes.abilitySound", "Up to two sounds, each a .wav under sound/ (written without sound/).").en(), true));
            }
            if !a.fx.is_empty() {
                out.extend(list_problems(at, &f("_fx"), &a.fx, true, &weapon_names));
            }
            for v in [&a.name, &a.snd, &a.fx, &a.behaviors] {
                if v.chars().any(char::is_control) {
                    out.push(problem(at, &f(""), Msg::new("tools.classes.controlChars", "This can't have line breaks, tabs or other control characters.").en(), true));
                    break;
                }
            }
            for (part, v) in [("_snd", &a.snd), ("_fx", &a.fx), ("", &a.behaviors)] {
                if cut_short(v) {
                    out.push(comment_problem(at, &f(part)));
                }
            }
        }
        // passive triggers and their effects
        let mut on = 0;
        for (k, v) in &c.triggers {
            if !trigger_key(k) {
                out.push(problem(at, k, Msg::new("tools.classes.unknownTrigger", "{{key}} isn't a trigger the game knows ({{words}}).").arg("key", k).arg("words", TRIGGERS.join(", ")).en(), true));
                continue;
            }
            if v.chars().any(char::is_control) {
                out.push(problem(at, k, Msg::new("tools.classes.controlChars", "This can't have line breaks, tabs or other control characters.").en(), true));
            }
            if cut_short(v) {
                out.push(comment_problem(at, k));
            }
            let fx = k.starts_with("fx_");
            if !fx && !v.trim().is_empty() {
                on += 1;
            }
            out.extend(list_problems(at, k, v, fx, &weapon_names));
        }
        if on > MAX_TRIGGERS {
            out.push(problem(at, "", Msg::new("tools.classes.tooManyTriggers", "Up to {{max}} passive triggers.").arg("max", MAX_TRIGGERS).en(), true));
        }
        if c.triggers.contains_key("on_timer") && c.timer < 1.0 {
            out.push(problem(at, "timer", Msg::new("tools.classes.timerShort", "The timer runs every second at the fastest.").en(), false));
        }
        if c.used_abilities().is_empty() && c.triggers.is_empty() && c.models().is_empty() && (c.health - 100.0).abs() < 0.01 && (c.speed - 1.0).abs() < 0.001 && c.weapons.is_empty() {
            out.push(problem(at, "", Msg::new("tools.classes.plain", "This class plays like a stock player: give it something of its own.").en(), false));
        }
    }
    out
}

// ---- the player model ---------------------------------------------------------------------------

/// The hit groups of a studio model's hitboxes (raw header: count at 156, offset at 160; each
/// hitbox 32 bytes: bone, group, bbmin, bbmax), each once. Bounds-checked.
pub fn hitbox_groups(bytes: &[u8]) -> Result<Vec<i32>, String> {
    let i32_at = |at: usize| bytes.get(at..at + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if bytes.get(0..4) != Some(b"IDST".as_slice()) {
        return Err(Msg::new("tools.classes.notAModel", "It isn't a studio model.").en());
    }
    let damaged = || Msg::new("tools.classes.modelDamaged", "Its hitbox table is damaged.").en();
    let (n, off) = (i32_at(156).ok_or_else(damaged)?, i32_at(160).ok_or_else(damaged)?);
    if n == 0 {
        return Ok(vec![]);
    }
    if !(0..=512).contains(&n) || off < 0 {
        return Err(damaged());
    }
    let (n, off) = (n as usize, off as usize);
    off.checked_add(n * 32).filter(|e| *e <= bytes.len()).ok_or_else(damaged)?;
    let mut out: Vec<i32> = (0..n).filter_map(|i| i32_at(off + i * 32 + 4)).collect();
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// What a player model has against what the game needs: (hit groups missing, by name; the
/// standard animations missing, by name).
pub fn model_findings(groups: &[i32], sequences: &[String]) -> (Vec<String>, Vec<String>) {
    let missing_groups: Vec<String> = HIT_GROUPS.iter().filter(|(g, _)| !groups.contains(g)).map(|(_, n)| n.to_string()).collect();
    let has = |n: &str| sequences.iter().any(|s| s.eq_ignore_ascii_case(n));
    let mut want: Vec<String> = STD_SEQUENCES.iter().map(|s| s.to_string()).collect();
    for x in AIM_SUFFIXES {
        for p in ["ref_aim_", "crouch_aim_", "ref_shoot_"] {
            want.push(format!("{p}{x}"));
        }
    }
    let missing_seqs = want.into_iter().filter(|w| !has(w)).collect();
    (missing_groups, missing_seqs)
}

/// A model file read for the check: (hit groups, sequence names).
pub fn read_model(path: &Path) -> Result<(Vec<i32>, Vec<String>), String> {
    let bytes = crate::goldsrc::read_capped(path, "model file", crate::goldsrc::mdl::MAX_MDL).map_err(|e| e.to_string())?;
    let groups = hitbox_groups(&bytes)?;
    let m = crate::goldsrc::mdl::Model::parse(bytes).map_err(|e| e.to_string())?;
    Ok((groups, m.sequences.into_iter().map(|s| s.name).collect()))
}

/// Where the game has a file (its folder, cstrike, Half-Life's), through the safe-path check.
fn find_game_file(f: &Files, rel: &str) -> Option<(PathBuf, &'static str)> {
    for (d, from) in [(f.dir.clone(), "game"), (f.hl.join("cstrike"), "cstrike"), (f.hl.join("valve"), "valve")] {
        if let Some(p) = weapons::inside(&d, rel).filter(|p| p.is_file()) {
            return Some((p, from));
        }
    }
    None
}

/// The model check as data (`/model-check`), with its problems on class `at`, field `field`.
pub fn model_check(f: &Files, at: &str, field: &str, m: &str) -> Value {
    let Some(rel) = player_model_rel(m) else {
        return json!({"model": m, "found": false, "problems": [problem(at, field, Msg::new("tools.classes.modelName", "A player model is its folder's name under models/player/ (letters, digits, _ and -, 31 at most).").en(), true)]});
    };
    let Some((path, from)) = find_game_file(f, &rel) else {
        return json!({"model": m, "path": rel, "found": false, "problems": [problem(at, field, Msg::new("tools.classes.modelMissing", "The game doesn't have {{path}}: players keep their team's own model.").arg("path", &rel).en(), false)]});
    };
    match read_model(&path) {
        Err(e) => json!({"model": m, "path": rel, "found": true, "from": from, "problems": [problem(at, field, Msg::new("tools.classes.modelUnreadable", "{{path}} can't be read: {{reason}}").arg("path", &rel).arg("reason", &e).en(), true)]}),
        Ok((groups, seqs)) => {
            let (mg, ms) = model_findings(&groups, &seqs);
            let mut problems = Vec::new();
            if !mg.is_empty() {
                problems.push(problem(at, field, Msg::new("tools.classes.modelHitboxes", "{{path}} has no hitboxes for: {{parts}}. Shots there wouldn't count (headshots wouldn't work): use a player model with the player's hitboxes.").arg("path", &rel).arg("parts", mg.join(", ")).en(), true));
            }
            if !ms.is_empty() {
                let shown: Vec<&str> = ms.iter().take(12).map(String::as_str).collect();
                let text = if ms.len() > 12 {
                    Msg::new("tools.classes.modelSequencesMore", "{{path}} doesn't have the animations {{names}} and {{more}} more: those show the stock pose.").arg("path", &rel).arg("names", shown.join(", ")).arg("more", ms.len() - 12).en()
                } else {
                    Msg::new("tools.classes.modelSequencesFew", "{{path}} doesn't have the animations {{names}}: those show the stock pose.").arg("path", &rel).arg("names", shown.join(", ")).en()
                };
                problems.push(problem(at, field, text, false));
            }
            json!({"model": m, "path": rel, "found": true, "from": from, "hitGroups": groups, "missingGroups": mg, "sequences": seqs.len(), "missingSequences": ms, "problems": problems})
        }
    }
}

/// The model problems of a class (each model it names).
pub fn model_problems(f: &Files, c: &Class) -> Vec<Problem> {
    let mut out = Vec::new();
    for (k, m) in [("model", &c.model), ("model_t", &c.model_t), ("model_ct", &c.model_ct)] {
        if m.is_empty() {
            continue;
        }
        let v = model_check(f, &c.name, k, m);
        if let Ok(list) = serde_json::from_value::<Vec<Value>>(v["problems"].clone()) {
            for p in list {
                out.push(problem(p["at"].as_str().unwrap_or(""), p["field"].as_str().unwrap_or(""), p["text"].as_str().unwrap_or(""), p["error"] == json!(true)));
            }
        }
    }
    out
}

/// Sounds a class names that the game doesn't have (notes).
pub fn missing_sounds(f: &Files, c: &Class) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut each = |field: String, list: &str| {
        for s in list.split_whitespace().filter(|s| super::creatures::safe_sound(s)) {
            if find_game_file(f, &format!("sound/{s}")).is_none() {
                out.push(problem(&c.name, &field, Msg::new("tools.classes.soundMissing", "The game doesn't have sound/{{path}}: it stays quiet.").arg("path", s).en(), false));
            }
        }
    };
    each("snd_pick".into(), &c.snd_pick);
    for (i, a) in c.used_abilities() {
        each(format!("ability{}_snd", i + 1), &a.snd);
    }
    out
}

// ---- modes: <mode>.classes.ini ------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ClassOffer {
    pub class: String,
    /// any, t or ct (pick = team or forced: who gets it; menu or random: who may)
    #[serde(default = "any")]
    pub team: String,
}

fn any() -> String {
    "any".into()
}

/// How a mode hands classes out (its <mode>.classes.ini; Game Mode Studio's `Graph.classes`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ModeClasses {
    /// menu, team, random, forced
    pub pick: String,
    /// spawn or round
    pub when: String,
    /// next or now
    pub change: String,
    pub classes: Vec<ClassOffer>,
    /// classes the mode's own logic hands out (Game Mode Studio's Set Class) without offering them,
    /// "*" for any: its also = line. The game loads a class only when something there hands it out.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
}

impl Default for ModeClasses {
    fn default() -> Self {
        ModeClasses { pick: "menu".into(), when: "spawn".into(), change: "next".into(), classes: vec![], also: vec![] }
    }
}

impl ModeClasses {
    /// No class offered (no file: the mode offers none).
    pub fn is_empty(&self) -> bool {
        self.classes.is_empty()
    }
}

pub fn parse_mode(text: &str) -> ModeClasses {
    let mut out = ModeClasses::default();
    for raw in text.lines() {
        let l = &raw[..comment_at(raw)];
        if let Some((k, v)) = l.split_once('=') {
            let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
            match k.as_str() {
                "pick" => {
                    if let Some(w) = choose(&PICKS, v) {
                        out.pick = w;
                    }
                }
                "when" => {
                    if let Some(w) = choose(&WHENS, v) {
                        out.when = w;
                    }
                }
                "change" => {
                    if let Some(w) = choose(&CHANGES, v) {
                        out.change = w;
                    }
                }
                "also" => {
                    for w in v.split([' ', ',', '\t']).map(|w| w.trim().to_ascii_lowercase()).filter(|w| w == "*" || valid_name(w)) {
                        if !out.also.contains(&w) && out.also.len() < MAX_CLASSES {
                            out.also.push(w);
                        }
                    }
                }
                _ => {}
            }
            continue;
        }
        let f: Vec<&str> = l.split_whitespace().collect();
        let Some(name) = f.first() else { continue };
        let name = name.to_ascii_lowercase();
        let name = name.strip_prefix("lsc:").unwrap_or(&name).to_string();
        if !valid_name(&name) {
            continue;
        }
        let team = f.get(1).and_then(|t| choose(&TEAMS, t)).unwrap_or_else(any);
        let o = ClassOffer { class: name, team };
        if let Some(i) = out.classes.iter().position(|x| x.class == o.class) {
            out.classes[i] = o;
        } else if out.classes.len() < MAX_CLASSES {
            out.classes.push(o);
        }
    }
    out
}

pub fn write_mode(mode: &str, mc: &ModeClasses) -> String {
    let mut s = format!(
        "; {mode}.classes.ini: how players get a class in this mode (Tools > Class Studio > Modes).\npick   = {}\nwhen   = {}\nchange = {}\n; class   team (any t ct)\n",
        mc.pick, mc.when, mc.change
    );
    if !mc.also.is_empty() {
        s.push_str(&format!("; also: the classes the mode's own logic hands out (loaded, not offered; * any)\nalso   = {}\n", mc.also.join(" ")));
    }
    for o in &mc.classes {
        s.push_str(&format!("{} {}\n", o.class, o.team));
    }
    s
}

/// What's wrong with a mode's class list, before it's written.
pub fn mode_problem(mc: &ModeClasses) -> Option<String> {
    if !PICKS.contains(&mc.pick.as_str()) || !WHENS.contains(&mc.when.as_str()) || !CHANGES.contains(&mc.change.as_str()) {
        return Some(Msg::new("tools.classes.modeWords", "pick is menu, team, random or forced; when is spawn or round; change is next or now.").en());
    }
    if mc.classes.len() > MAX_CLASSES {
        return Some(Msg::new("tools.classes.tooMany", "The game takes {{max}} classes: remove some.").arg("max", MAX_CLASSES).en());
    }
    for o in &mc.classes {
        if !valid_name(&o.class) || !TEAMS.contains(&o.team.as_str()) {
            return Some(Msg::new("tools.classes.offerBad", "{{class}} isn't right (a class name, and any, t or ct).").arg("class", &o.class).en());
        }
    }
    if let Some(w) = mc.also.iter().find(|w| *w != "*" && !valid_name(w)) {
        return Some(Msg::new("tools.classes.offerBad", "{{class}} isn't right (a class name, and any, t or ct).").arg("class", w).en());
    }
    None
}

// ---- the files on disk --------------------------------------------------------------------------

pub fn ini(f: &Files) -> PathBuf {
    f.dir.join(FILE_REL)
}

pub fn mode_file(dir: &Path, mode: &str) -> PathBuf {
    dir.join(MODES_DIR).join(format!("{mode}.classes.ini"))
}

/// The block marker's note names what it is (the creatures' block format writes "creatures").
pub fn block_note(text: &str) -> String {
    text.replace("(shared creatures: Loner-Strike", "(shared classes: Loner-Strike")
}

fn put(path: &Path, text: &str, reason: &str) -> Result<(), String> {
    let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    crate::safety::before(TOOL, reason, path);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| Msg::new("tools.classes.couldntSave", "Couldn't save {{file}} ({{reason}}).").arg("file", &file).arg("reason", &e).en())?;
    }
    crate::sys::make_writable(path);
    crate::sys::write_game_text_atomic(path, text).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => Msg::new("tools.classes.notAllowed", "Loner-Strike isn't allowed to change {{file}}.").arg("file", &file).en(),
        _ => Msg::new("tools.classes.couldntSave", "Couldn't save {{file}} ({{reason}}).").arg("file", &file).arg("reason", &e).en(),
    })
}

/// The player's own classes and the community items' (read only, with their block id).
pub fn split(text: &str) -> (Vec<Class>, Vec<(Class, String)>) {
    let (user, blocks) = super::creaturepack::split_blocks(text);
    let own = parse(&user);
    let mut installed = Vec::new();
    for b in &blocks {
        for c in parse(&b.body) {
            if !installed.iter().any(|(x, _): &(Class, String)| x.name == c.name) {
                installed.push((c, b.id.clone()));
            }
        }
    }
    (own, installed)
}

/// Every custom weapon name this game has (yours and installed, parts too).
pub fn weapon_names(dir: &Path) -> Vec<String> {
    let text = weapons::read_text(&dir.join(weapons::FILE_REL)).ok().flatten().unwrap_or_default();
    let (own, installed) = weapons::split(&text);
    own.into_iter().map(|w| w.name).chain(installed.into_iter().map(|(w, _)| w.name)).collect()
}

/// Every class of this game (yours, then the community's).
pub fn every(dir: &Path) -> Vec<Class> {
    let text = weapons::read_text(&dir.join(FILE_REL)).ok().flatten().unwrap_or_default();
    let (own, installed) = split(&text);
    own.into_iter().chain(installed.into_iter().map(|(c, _)| c)).collect()
}

fn limits() -> Value {
    json!({
        "ranges": RANGES.iter().map(|(k, lo, hi, w)| json!({"key": k, "min": lo, "max": hi, "whole": w})).collect::<Vec<_>>(),
        "abilityRanges": ABILITY_RANGES.iter().map(|(k, lo, hi, w)| json!({"key": k, "min": lo, "max": hi, "whole": w})).collect::<Vec<_>>(),
        "teams": TEAMS, "sides": SIDES, "roles": ROLES, "bots": BOT_TASTES, "abilityKeys": ABILITY_KEYS, "abilityBots": ABILITY_BOTS,
        "slotKeys": SLOT_KEYS, "menuKeys": MENU_KEYS, "triggers": TRIGGERS, "weaponClasses": WEAPON_CLASSES, "stockItems": STOCK_ITEMS,
        "picks": PICKS, "whens": WHENS, "changes": CHANGES, "minCd": MIN_CD,
        "maxClasses": MAX_CLASSES, "maxName": MAX_NAME, "maxDisplay": MAX_DISPLAY, "maxDesc": MAX_DESC, "maxWeapons": MAX_WEAPONS,
        "maxAbilities": MAX_ABILITIES, "shownAbilities": SHOWN_ABILITIES, "maxTriggers": MAX_TRIGGERS, "maxList": MAX_LIST,
        "layer": super::weaponlayer::schema(),
    })
}

pub fn class_json(c: &Class) -> Value {
    let c = { let mut x = c.clone(); x.tidy_slots(); x };
    let mut v = serde_json::to_value(&c).unwrap_or(Value::Null);
    v["summary"] = json!(summary(&c));
    let (on, opens) = c.resolved_keys();
    v["abilityOn"] = json!(on);
    v["menuOpens"] = json!(opens);
    v
}

pub fn status(f: &Files) -> Result<Value, String> {
    let text = weapons::read_text(&ini(f))?;
    let (own, installed) = split(text.as_deref().unwrap_or(""));
    let known = weapon_names(&f.dir);
    let mut problems = check(&own, &known);
    for c in &own {
        problems.extend(model_problems(f, c));
        problems.extend(missing_sounds(f, c));
    }
    let weapon_list: Vec<Value> = weapons::every(&f.dir).iter().map(|w| json!({"name": w.name, "display": w.display, "item": w.is_item(), "class": w.class})).collect();
    Ok(json!({
        "game": f.label,
        // (its translated display: the English above stays what drafts compare)
        "game_key": super::label_key(&f.label).0,
        "game_args": super::label_key(&f.label).1,
        "server": f.label.starts_with("the server"),
        "file": FILE_REL,
        "exists": text.is_some(),
        "classes": own.iter().map(class_json).collect::<Vec<_>>(),
        "installed": installed.iter().map(|(c, from)| { let mut v = class_json(c); v["from"] = json!(from); v }).collect::<Vec<_>>(),
        "templates": templates().iter().map(class_json).collect::<Vec<_>>(),
        "weapons": weapon_list,
        "problems": problems,
        "limits": limits(),
    }))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct SaveReq {
    pub classes: Vec<Class>,
}

/// Saves the classes; Ok(false) when nothing changed. Refused (nothing written) on any error,
/// a model without the player's hitboxes included.
pub fn save(f: &Files, req: &SaveReq) -> Result<bool, String> {
    let known = weapon_names(&f.dir);
    let mut errors: Vec<Problem> = check(&req.classes, &known).into_iter().filter(|p| p.error).collect();
    for c in &req.classes {
        errors.extend(model_problems(f, c).into_iter().filter(|p| p.error));
    }
    if let Some(first) = errors.first() {
        let who = if first.at.is_empty() { String::new() } else { format!("{}: ", first.at) };
        return Err(if errors.len() == 1 {
            Msg::new("tools.classes.notSaved", "Not saved: {{who}}{{text}}").arg("who", &who).arg("text", &first.text).en()
        } else {
            Msg::new("tools.classes.notSavedMore", "Not saved: {{who}}{{text}} (and {{more}} more to fix)").arg("who", &who).arg("text", &first.text).arg("more", errors.len() - 1).en()
        });
    }
    let old = weapons::read_text(&ini(f))?.unwrap_or_default();
    let (user, blocks) = super::creaturepack::split_blocks(&old);
    let (_, installed) = split(&old);
    if let Some((c, _)) = installed.iter().find(|(c, _)| req.classes.iter().any(|x| x.name == c.name)) {
        return Err(Msg::new("tools.classes.communityName", "Not saved: {{name}} is a community class's name. Remix it to change it, or pick another name.").arg("name", &c.name).en());
    }
    // (gb<id>_ names are the community's: an own one would merge with a package of that name)
    if let Some(c) = req.classes.iter().find(|c| super::classkind::is_shared_name(&c.name)) {
        return Err(Msg::new("tools.classes.sharedPrefix", "Not saved: names like {{name}} (gb, a number and _) are for community classes. Pick another name.").arg("name", &c.name).en());
    }
    // (a class taken out while a map, a Game Mode Studio mode, a weapon or a creature still names it:
    // the modes' own lists are saved right after, by the studio)
    let gone: Vec<String> = split(&old).0.into_iter().map(|c| c.name).filter(|n| !req.classes.iter().any(|c| &c.name == n)).collect();
    let users = super::classkind::own_users_but_modes(&f.dir, &gone);
    if !users.is_empty() {
        return Err(Msg::new("tools.classes.removeUsedMany", "Not saved: still in use by {{users}}: {{names}}. Take it out there first, or keep the class.").arg("users", users.join(", ")).arg("names", gone.join(", ")).en());
    }
    if req.classes.len() + installed.len() > MAX_CLASSES {
        return Err(Msg::new("tools.classes.overWithCommunity", "Not saved: with the community's classes that's more than the game's {{max}}.").arg("max", MAX_CLASSES).en());
    }
    let mut new = write(&user, &req.classes);
    if old.trim().is_empty() && !new.is_empty() {
        new = format!("{HEAD}\n{new}");
    }
    let new = block_note(&super::creaturepack::join_blocks(&new, &blocks));
    if new == old {
        return Ok(false);
    }
    put(&ini(f), &new, &Msg::new("tools.classes.history.saved", "Saved player classes").en())?;
    Ok(true)
}

/// The starting points "New from…" offers (docs/CLASSES.md: scout, tank, medic, jumper; 2.0: crawler, a zombie).
pub fn templates() -> Vec<Class> {
    let mk = |name: &str, display: &str, desc: &str, f: &dyn Fn(&mut Class)| {
        let mut c = defaults(name);
        c.display = display.into();
        c.desc = desc.into();
        f(&mut c);
        c.settled()
    };
    vec![
        mk("scout", "Scout", "Fast and light. Dashes and jumps twice.", &|c| {
            for (k, v) in [
                ("health", "90"), ("speed", "1.15"), ("gravity", "0.9"), ("jump", "1.2"), ("weapons", "knife usp"), ("bot", "scout"),
                ("ability1", "dash force=700 up=120"), ("ability1_name", "Dash"), ("ability1_key", "flashlight"), ("ability1_cd", "6"),
                ("ability1_snd", "player/pl_jump2.wav"), ("ability1_fx", "trail color=80,200,255 size=6 life=1 | light size=80 life=0.3"), ("ability1_bot", "move"),
                ("ability2", "double_jump jumps=1 up=300"), ("ability2_name", "Double jump"), ("ability2_key", "jump_air"), ("ability2_cd", "1"), ("ability2_bot", "move"),
            ] {
                c.set(k, v);
            }
        }),
        mk("tank", "Tank", "Slow and hard to push. Shields up, screams.", &|c| {
            for (k, v) in [
                ("health", "200"), ("armor", "100"), ("helmet", "1"), ("speed", "0.85"), ("knockback", "0.4"), ("weapons", "knife m249"), ("forbid", "sniper"), ("bot", "tank"),
                ("ability1", "shield time=4 block=0.6"), ("ability1_name", "Shield"), ("ability1_key", "flashlight"), ("ability1_cd", "20"), ("ability1_bot", "fight"),
                ("ability1_fx", "ring color=120,160,255 size=120"),
                ("ability2", "scream radius=300 time=2 factor=0.3"), ("ability2_name", "Scream"), ("ability2_key", "nightvision"), ("ability2_cd", "25"), ("ability2_bot", "fight"),
                ("ability2_fx", "shake who=near"),
            ] {
                c.set(k, v);
            }
        }),
        mk("medic", "Medic", "Heals everyone near. Patches up when low.", &|c| {
            for (k, v) in [
                ("health", "100"), ("armor", "50"), ("weapons", "knife mp5navy"), ("bot", "support"),
                ("ability1", "aura hps=5 radius=250 time=8 who=team"), ("ability1_name", "Heal aura"), ("ability1_key", "flashlight"), ("ability1_cd", "30"), ("ability1_bot", "heal"),
                ("ability1_fx", "light color=80,255,120 size=150 life=0.5"),
                ("on_low_health", "heal hps=10 time=3 who=self"), ("low_health", "30"),
            ] {
                c.set(k, v);
            }
        }),
        mk("jumper", "Jumper", "Light on its feet. Flies and climbs walls.", &|c| {
            for (k, v) in [
                ("health", "85"), ("gravity", "0.7"), ("jump", "1.5"), ("weapons", "knife deagle"), ("bot", "scout"),
                ("ability1", "jetpack force=350 time=2"), ("ability1_name", "Jetpack"), ("ability1_key", "jump_air"), ("ability1_cd", "8"), ("ability1_bot", "move"),
                ("ability1_fx", "trail color=255,160,60 size=4 life=0.5"),
                ("ability2", "wall_climb speed=200"), ("ability2_name", "Wall climb"), ("ability2_key", "passive"), ("ability2_cd", "0"), ("ability2_bot", "move"),
            ] {
                c.set(k, v);
            }
        }),
        // 2.0 (UX audit C): a zombie to start from, for Zombie Plague, ZP Advanced and Zombie Escape
        // (side = zombie: gm_lsczp makes it a ZP zombie class; ZP uses its health, speed, gravity and knockback)
        mk("crawler", "Crawler", "A zombie: tough, quick, and leaps at people.", &|c| {
            for (k, v) in [
                ("side", "zombie"), ("health", "1800"), ("speed", "1.1"), ("gravity", "0.8"), ("knockback", "1.2"), ("weapons", "knife"), ("bot", "assault"),
                ("ability1", "dash force=650 up=260"), ("ability1_name", "Leap"), ("ability1_key", "flashlight"), ("ability1_cd", "7"), ("ability1_bot", "fight"),
                ("ability1_fx", "trail color=120,200,60 size=5 life=0.6"),
            ] {
                c.set(k, v);
            }
        }),
    ]
}

/// Modes this game has, each with its class list (none without its own file).
pub fn modes_status(f: &Files) -> Result<Value, String> {
    let all = every(&f.dir);
    let modes = crate::extras::parse_modes(&weapons::read_text(&f.dir.join(MODES_DIR).join("modes.ini"))?.unwrap_or_default());
    let mut out = Vec::new();
    for (id, name) in modes {
        let file = weapons::read_text(&mode_file(&f.dir, &id))?;
        let mc = file.as_deref().map(parse_mode).unwrap_or_default();
        out.push(json!({"id": id, "name": name, "own": file.is_some(), "pick": mc.pick, "when": mc.when, "change": mc.change, "classes": mc.classes}));
    }
    Ok(json!({"modes": out, "classes": all.iter().map(|c| json!({"name": c.name, "display": c.display, "team": c.team})).collect::<Vec<_>>(), "picks": PICKS, "whens": WHENS, "changes": CHANGES}))
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct ModeReq {
    pub mode: String,
    #[serde(flatten)]
    pub classes: ModeClasses,
    /// true: the file goes (the mode offers no classes)
    pub reset: bool,
}

pub fn save_mode(f: &Files, r: &ModeReq) -> Result<bool, String> {
    if !weapons::mode_ok(&r.mode) {
        return Err(Msg::new("tools.classes.notAMode", "That isn't a mode's id.").en());
    }
    let p = mode_file(&f.dir, &r.mode);
    // (a Game Mode Studio mode's also = line stays: its Set Class still needs those loaded)
    let mut mc = r.classes.clone();
    if mc.also.is_empty() {
        mc.also = weapons::read_text(&p).ok().flatten().map(|t| parse_mode(&t).also).unwrap_or_default();
    }
    if r.reset || (mc.classes.is_empty() && mc.also.is_empty()) {
        if p.is_file() {
            crate::safety::before(TOOL, &Msg::new("tools.classes.history.modeTakenAway", "Take a mode's classes away").en(), &p);
            std::fs::remove_file(&p).map_err(|e| Msg::new("tools.classes.couldntRemove", "Couldn't remove {{file}} ({{reason}}).").arg("file", p.display()).arg("reason", &e).en())?;
            return Ok(true);
        }
        return Ok(false);
    }
    if let Some(why) = mode_problem(&mc) {
        return Err(Msg::new("tools.classes.notSavedWhy", "Not saved: {{why}}").arg("why", &why).en());
    }
    let have: Vec<String> = every(&f.dir).into_iter().map(|c| c.name).collect();
    if let Some(o) = mc.classes.iter().find(|o| !have.contains(&o.class)) {
        return Err(Msg::new("tools.classes.offerMissing", "Not saved: there's no class called {{class}} in this game.").arg("class", &o.class).en());
    }
    let text = write_mode(&r.mode, &mc);
    if weapons::read_text(&p)?.as_deref() == Some(text.as_str()) {
        return Ok(false);
    }
    put(&p, &text, &Msg::new("tools.classes.history.modeSaved", "Saved a mode's classes").en())?;
    Ok(true)
}

// ---- the running game -----------------------------------------------------------------------

fn reply_text(r: &str) -> String {
    r.replace('\0', "").lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n")
}

fn live_error(e: crate::rcon::RconError) -> String {
    match e {
        crate::rcon::RconError::Offline => Msg::new("tools.classes.notRunning", "Your game isn't running a map. Start one (Play), then try again.").en(),
        crate::rcon::RconError::BadPassword => Msg::new("tools.classes.badPassword", "The game didn't let Loner-Strike in (the console password changed). Restart the map and try again.").en(),
        crate::rcon::RconError::Refused => Msg::new("tools.classes.refused", "That has characters the game's console can't take.").en(),
    }
}

/// What the running game has: does it run gm_classes, and which classes did the map load.
pub fn live(g: &crate::game::Game) -> Value {
    match g.rcon.send("lsc_list") {
        Err(e) => json!({"running": false, "message": live_error(e)}),
        Ok(r) => {
            let r = reply_text(&r);
            if !r.contains("[classes]") {
                return json!({"running": true, "plugin": false, "message": Msg::new("tools.classes.noPlugin", "The running game doesn't have classes yet: restart the map.").en()});
            }
            let names: Vec<String> = parse_list(&r);
            json!({"running": true, "plugin": true, "classes": names})
        }
    }
}

/// The class names in an `lsc_list` reply: its `  <name> (<shown>) ...` lines.
pub fn parse_list(reply: &str) -> Vec<String> {
    reply
        .lines()
        .filter(|l| l.starts_with("  ") && !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .filter(|n| valid_name(n))
        .map(str::to_string)
        .collect()
}

/// `lsc_set #1 <name>`: the host (a listen server's first player) becomes that class.
pub fn try_class(g: &crate::game::Game, name: &str) -> Result<Value, String> {
    if !valid_name(name) {
        return Err(Msg::new("tools.classes.notAClass", "That isn't a class's name.").en());
    }
    let r = reply_text(&g.rcon.send(&format!("lsc_set #1 {name}")).map_err(live_error)?);
    if r.contains("not in this game") {
        return Err(Msg::new("tools.classes.notInGame", "The running game doesn't have {{name}}: its mode doesn't offer it. Add it to that mode and change map, or start a game in a mode it's in.").arg("name", name).en());
    }
    if r.contains("no such class") {
        return Err(Msg::new("tools.classes.notLoaded", "The running map doesn't have {{name}} yet: save, then change map (new classes load with the map).").arg("name", name).en());
    }
    if !r.contains("[classes]") {
        return Err(Msg::new("tools.classes.noPlugin", "The running game doesn't have classes yet: restart the map.").en());
    }
    Ok(json!({"ok": true, "reply": r, "message": Msg::new("tools.classes.tried", "You're a {{name}} in the game now (from your next spawn if the mode says so).").arg("name", name).en()}))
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
        return Err(Msg::new("tools.classes.remoteServer", "This server is on another computer: send your classes to it instead.").en());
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

#[derive(Deserialize, Default)]
#[serde(default)]
struct CheckReq {
    /// whole classes, as the studio holds them
    classes: Vec<Class>,
    /// or one class by name (yours, a template's `from`, or new) with `class` keys over it
    name: String,
    class: Value,
    from: String,
}

async fn api_check(State(st): State<Shared>, h: HeaderMap, Json(r): Json<CheckReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let f = target(&st).ok().map(|(_, f)| f);
    blocking(move || {
        let list: Vec<Class> = if r.name.trim().is_empty() {
            r.classes.into_iter().take(MAX_CLASSES * 2).collect()
        } else {
            let own = match &f {
                Some(f) => split(&weapons::read_text(&ini(f))?.unwrap_or_default()).0,
                None => Vec::new(),
            };
            vec![merged(&own, &r.name.trim().to_ascii_lowercase(), &r.from, &r.class)]
        };
        let known = f.as_ref().map(|f| weapon_names(&f.dir)).unwrap_or_default();
        let mut problems = check(&list, &known);
        if let Some(f) = &f {
            for c in &list {
                problems.extend(model_problems(f, c));
                problems.extend(missing_sounds(f, c));
            }
        }
        Ok(json!({"problems": problems, "classes": list.iter().map(|c| json!({"name": c.name, "summary": summary(c)})).collect::<Vec<_>>()}))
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
        let message = if changed { Msg::new("tools.classes.saved", "Saved. New classes and models load with the next map.").en() } else { Msg::new("tools.classes.nothingChanged", "Nothing changed.").en() };
        Ok(json!({"ok": true, "changed": changed, "message": message, "status": status(&f)?}))
    })
    .await
}

async fn api_modes(State(st): State<Shared>) -> Response {
    match target(&st) {
        Ok((_, f)) => blocking(move || modes_status(&f)).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_modes_save(State(st): State<Shared>, h: HeaderMap, Json(r): Json<ModeReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (g, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let changed = save_mode(&f, &r)?;
        // (the running game reads its mode's list again when it's that mode; not running is fine)
        let _ = g.rcon.send("lsc_reload");
        let message = if changed { Msg::new("tools.classes.modeSaved", "Saved.").en() } else { Msg::new("tools.classes.nothingChanged", "Nothing changed.").en() };
        Ok(json!({"ok": true, "changed": changed, "message": message, "status": modes_status(&f)?}))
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
struct TryReq {
    name: String,
}

async fn api_try(State(st): State<Shared>, h: HeaderMap, Json(r): Json<TryReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    match target(&st) {
        Ok((g, _)) => blocking(move || try_class(&g, r.name.trim())).await,
        Err(e) => answer(Err(e)),
    }
}

async fn api_names(State(st): State<Shared>) -> Response {
    match st.local_game() {
        Some(g) => {
            let dir = g.dir.clone();
            blocking(move || Ok(json!({"classes": every(&dir).into_iter().map(|c| json!({"name": c.name, "display": c.display, "team": c.team, "side": c.side, "role": c.role})).collect::<Vec<_>>()}))).await
        }
        None => answer(Ok(json!({"classes": []}))),
    }
}

/// A value an agent (or a form) gives for a key, as the file writes it.
fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => if *b { "1".into() } else { "0".into() },
        Value::Array(a) => a.iter().map(value_text).collect::<Vec<_>>().join(" "),
        _ => String::new(),
    }
}

/// One class (`name`) with these keys set over the one that's there, a template (`from`) or the
/// defaults. Keys are the file's (flat: ability1, ability1_cd, on_spawn...), or `abilities` as
/// [{behaviors, name, key, ...}] and `triggers` as {on_x: ...}, as class_read gives them.
pub fn merged(list: &[Class], name: &str, from: &str, given: &Value) -> Class {
    let mut c = list
        .iter()
        .find(|x| x.name == name)
        .cloned()
        .or_else(|| {
            templates().into_iter().find(|t| t.name == from).map(|mut t| {
                t.name = name.to_string();
                t
            })
        })
        .unwrap_or_else(|| defaults(name));
    for (k, v) in given.as_object().into_iter().flatten() {
        match k.as_str() {
            "name" | "summary" | "from" | "abilityOn" | "menuOpens" => {}
            "display" => c.set("name", &value_text(v)),
            "abilities" => {
                for (i, a) in v.as_array().into_iter().flatten().take(MAX_ABILITIES).enumerate() {
                    for (ak, av) in a.as_object().into_iter().flatten() {
                        let part = match ak.as_str() {
                            "behaviors" => String::new(),
                            other => format!("_{other}"),
                        };
                        c.set(&format!("ability{}{part}", i + 1), &value_text(av));
                    }
                }
            }
            "triggers" => {
                for (tk, tv) in v.as_object().into_iter().flatten() {
                    c.set(tk, &value_text(tv));
                }
            }
            _ => c.set(k, &value_text(v)),
        }
    }
    c
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OneReq {
    name: String,
    /// keys to set
    class: Value,
    /// a template to start a new one from (status.templates)
    from: String,
    remove: bool,
}

/// Saves (or removes) one class of yours, leaving the others as they are: what agents use.
async fn api_one(State(st): State<Shared>, h: HeaderMap, Json(r): Json<OneReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || one(&f, &r.name, &r.class, &r.from, r.remove)).await
}

/// The work of `/one` (also what tests drive).
pub fn one(f: &Files, name: &str, given: &Value, from: &str, remove: bool) -> Result<Value, String> {
    let name = name.trim().to_ascii_lowercase();
    if let Some(t) = name_problem(&name) {
        return Err(t);
    }
    let (mut own, _) = split(&weapons::read_text(&ini(f))?.unwrap_or_default());
    if remove {
        if !own.iter().any(|c| c.name == name) {
            return Err(Msg::new("tools.classes.noSuchOwn", "There's no class of yours called {{name}}.").arg("name", &name).en());
        }
        let users = super::classkind::own_users(&f.dir, &name);
        if !users.is_empty() {
            return Err(Msg::new("tools.classes.removeUsed", "Not removed: {{name}} is still in use by {{users}}. Take it out there first.").arg("users", users.join(", ")).arg("name", &name).en());
        }
        own.retain(|c| c.name != name);
    } else {
        if given["abilities"].as_array().is_some_and(|a| a.len() > MAX_ABILITIES) {
            return Err(Msg::new("tools.classes.tooManyAbilities", "Up to {{max}} abilities.").arg("max", MAX_ABILITIES).en());
        }
        let c = merged(&own, &name, from, given);
        match own.iter_mut().find(|x| x.name == name) {
            Some(x) => *x = c,
            None => own.push(c),
        }
    }
    let changed = save(f, &SaveReq { classes: own.clone() })?;
    let known = weapon_names(&f.dir);
    let mut problems: Vec<Problem> = check(&own, &known).into_iter().filter(|p| p.at == name).collect();
    let class = own.iter().find(|c| c.name == name);
    if let Some(c) = class {
        problems.extend(model_problems(f, c));
        problems.extend(missing_sounds(f, c));
    }
    let message = if remove { Msg::new("tools.classes.removed", "Removed {{name}}.").arg("name", &name).en() } else { Msg::new("tools.classes.savedOne", "Saved {{name}}. It loads with the next map.").arg("name", &name).en() };
    Ok(json!({"ok": true, "changed": changed, "removed": remove, "class": class.map(class_json), "problems": problems, "message": message}))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct VizReq {
    name: String,
    /// a class not saved yet (keys as class_read gives them), instead of name
    class: Value,
}

async fn api_viz(State(st): State<Shared>, Json(r): Json<VizReq>) -> Response {
    let f = target(&st).ok().map(|(_, f)| f);
    blocking(move || {
        let all = f.as_ref().map(|f| every(&f.dir)).unwrap_or_default();
        let name = if r.name.is_empty() { r.class["name"].as_str().unwrap_or("draft").to_string() } else { r.name.clone() };
        let c = if r.class.is_object() {
            merged(&all, &name, "", &r.class)
        } else {
            all.iter().find(|c| c.name == name).cloned().ok_or_else(|| Msg::new("tools.classes.noSuch", "There's no class called {{name}}.").arg("name", &name).en())?
        };
        Ok(super::classviz::all(&c.settled(), &all))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ModelReq {
    model: String,
}

async fn api_model(State(st): State<Shared>, Json(r): Json<ModelReq>) -> Response {
    let (_, f) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || Ok(model_check(&f, "", "model", r.model.trim()))).await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/classes", get(api_status))
        .route("/api/tools/classes/check", post(api_check))
        .route("/api/tools/classes/save", post(api_save))
        .route("/api/tools/classes/one", post(api_one))
        .route("/api/tools/classes/viz", post(api_viz))
        .route("/api/tools/classes/model-check", post(api_model))
        .route("/api/tools/classes/modes", get(api_modes))
        .route("/api/tools/classes/modes/save", post(api_modes_save))
        .route("/api/tools/classes/live", get(api_live))
        .route("/api/tools/classes/try", post(api_try))
        .route("/api/tools/classes/names", get(api_names))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-classes-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn files(hl: &Path) -> Files {
        Files { hl: hl.to_path_buf(), game: "cstrike".into(), dir: hl.join("cstrike"), label: "Counter-Strike 1.6".into() }
    }

    /// Names in the app's other languages: in the file as UTF-8 (what the plugins and the game read),
    /// the same on the page, on a server, and after other edits.
    #[test]
    fn names_in_any_alphabet_are_kept() {
        let hl = tmp("alphabets");
        let f = files(&hl);
        std::fs::create_dir_all(&f.dir).unwrap();
        for name in ["Мышь", "等离子步枪", "Łódź ćma", "Işık Ğ", "Café", "Ёх"] {
            let mut w = weapons::defaults("rifle");
            w.display = name.into();
            weapons::save(&f, &weapons::SaveReq { weapons: vec![w.clone()] }).unwrap();
            let mut c = defaults("scout");
            c.display = name.into();
            c.desc = name.into();
            save(&f, &SaveReq { classes: vec![c] }).unwrap();
            for file in [f.ini(), ini(&f)] {
                let text = String::from_utf8(std::fs::read(&file).unwrap()).expect("UTF-8");
                assert!(text.contains(&format!("= {name}")), "{name} in {text}");
            }
            assert_eq!(weapons::status(&f).unwrap()["weapons"][0]["display"], name);
            assert_eq!(status(&f).unwrap()["classes"][0]["desc"], name);
            // saved again with something else changed
            w = weapons::every(&f.dir).remove(0);
            w.damage = 77.0;
            weapons::save(&f, &weapons::SaveReq { weapons: vec![w] }).unwrap();
            assert_eq!(weapons::every(&f.dir)[0].display, name);
            // and sent to a server
            let server = hl.join("server");
            std::fs::create_dir_all(&server).unwrap();
            let want = std::collections::BTreeSet::from(["rifle".to_string()]);
            super::super::weaponsend::carry(&f.dir, &server, super::super::weaponsend::ID, &want).unwrap();
            assert_eq!(weapons::every(&server)[0].display, name);
        }
        // the game counts bytes: what it would cut in the middle of a letter isn't saved
        let mut c = defaults("scout");
        c.display = "Я".repeat(16);
        let e = save(&f, &SaveReq { classes: vec![c.clone()] }).unwrap_err();
        assert!(e.contains("Cyrillic"), "{e}");
        c.display = "Я".repeat(15);
        save(&f, &SaveReq { classes: vec![c.clone()] }).unwrap();
        // letters the game can't draw are kept, with a note
        c.display = "עכבר".into();
        assert!(check(&[c.clone()], &[]).iter().any(|p| p.field == "display" && !p.error));
        save(&f, &SaveReq { classes: vec![c] }).unwrap();
        assert_eq!(every(&f.dir)[0].display, "עכבר");
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn parse_reads_like_the_plugin() {
        let t = "; top\n[scout]\nname = Scout ; shown\nhealth = 99999\nspeed = 0.1\nteam = nope\nability1 = dash   force=700 ||  up=1\nability1_key = JUMP_AIR\nability1_bot = sleep\nunknown_key = kept\n[Bad Name]\nhealth = 5\n[scout]\narmor = 50\n";
        let c = parse(t);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].display, "Scout");
        assert_eq!(c[0].health, 10000.0, "clamped");
        assert_eq!(c[0].speed, 0.3, "clamped");
        assert_eq!(c[0].team, "any");
        assert_eq!(c[0].abilities[0].behaviors, "dash force=700 | up=1");
        assert_eq!(c[0].abilities[0].key, "jump_air");
        assert_eq!(c[0].abilities[0].bot, "fight", "an unknown choice keeps the default");
        assert_eq!(c[0].armor, 50.0, "a repeated section adds to the first");
    }

    #[test]
    fn round_trip_keeps_comments_unknown_keys_and_edits_in_place() {
        let old = "; my classes\n[a]\nname = A ; the first\nhealth = 120 ; tough\nmystery = 7\n\n[b]\nname = B\n";
        let mut list = parse(old);
        list[0].health = 150.0;
        list[0].set("ability1", "dash force=500");
        list[0].set("ability1_name", "Dash");
        list.remove(1);
        let mut c = defaults("c");
        c.display = "C".into();
        c.set("on_spawn", "armor amount=50");
        c.set("fx_spawn", "teleport");
        list.push(c);
        let new = write(old, &list);
        assert!(new.contains("health = 150 ; tough"), "{new}");
        assert!(new.contains("mystery = 7"), "unknown keys stay: {new}");
        assert!(new.contains("; my classes"));
        assert!(!new.contains("[b]"), "{new}");
        assert!(new.contains("[c]\nname         = C\non_spawn     = armor amount=50\nfx_spawn     = teleport\n"), "{new}");
        assert_eq!(parse(&new), list.iter().map(|c| c.settled()).collect::<Vec<_>>());
        assert_eq!(write(&new, &list), new, "writing again changes nothing");
        // an ability taken out: its lines go
        let mut l2 = parse(&new);
        l2[0].set("ability1", "");
        let l2: Vec<Class> = l2.iter().map(Class::settled).collect();
        let t2 = write(&new, &l2);
        assert!(!t2.contains("ability1"), "{t2}");
    }

    #[test]
    fn templates_check_clean_and_survive_the_file() {
        let all = templates();
        for n in ["scout", "tank", "medic", "jumper", "crawler"] {
            assert!(all.iter().any(|c| c.name == n), "{n}");
        }
        // (the zombie modes' starter: a zombie, with its leap)
        let crawler = all.iter().find(|c| c.name == "crawler").unwrap();
        assert_eq!(crawler.side, "zombie");
        assert!(crawler.health > 1000.0 && crawler.abilities[0].behaviors.starts_with("dash"), "{crawler:?}");
        let errors: Vec<Problem> = check(&all, &[]).into_iter().filter(|p| p.error).collect();
        assert!(errors.is_empty(), "{errors:?}");
        let back = parse(&write("", &all));
        for (a, b) in all.iter().zip(back.iter()) {
            assert_eq!(a.settled(), *b, "{}", a.name);
        }
        let scout = &all[0];
        assert!(scout.abilities[0].behaviors.starts_with("dash") && scout.abilities[1].behaviors.starts_with("double_jump"));
        assert!(all[1].abilities.iter().any(|a| a.behaviors.starts_with("scream")));
        assert!(all[2].abilities[0].behaviors.starts_with("aura"));
        assert!(all[3].abilities.iter().any(|a| a.behaviors.starts_with("wall_climb")) && all[3].abilities.iter().any(|a| a.behaviors.starts_with("jetpack")));
    }

    /// A hostile shown name or description (from the UI, MCP or a package) can't add keys or a
    /// [section]: it's refused by the check, and even written as it is it stays one line.
    #[test]
    fn injection_is_refused() {
        let mut c = defaults("ok");
        c.display = "Scout\n[evil]\nhealth=9999".into();
        assert!(check(&[c.clone()], &[]).iter().any(|p| p.field == "display" && p.error));
        let text = write("", &[c.clone()]);
        let back = parse(&text);
        assert_eq!(back.len(), 1, "{text}");
        assert_eq!(back[0].health, 100.0, "{text}");
        assert!(!text.lines().any(|l| l.trim() == "[evil]"), "{text}");
        for bad in ["A=B", "A|B", "A]B", "A[B", "A;B", "A\"B", "100%", "Agent #47", "see http://x"] {
            let mut y = defaults("cx");
            y.display = bad.into();
            assert!(check(&[y.clone()], &[]).iter().any(|p| p.field == "display" && p.error), "{bad}");
            y.display = "Fine".into();
            y.desc = bad.into();
            assert!(check(&[y.clone()], &[]).iter().any(|p| p.field == "desc" && p.error), "{bad}");
            y.desc.clear();
            y.set("ability1", "dash");
            y.abilities[0].name = bad.into();
            assert!(check(&[y], &[]).iter().any(|p| p.field == "ability1_name" && p.error), "{bad}");
        }
        let mut x = defaults("bx");
        x.set("name", "Tank\r\n[evil]");
        x.set("ability1", "dash\n[evil]");
        x.set("on_spawn", "heal\r\nhealth=1");
        assert!(!x.display.contains('\n') && !x.abilities[0].behaviors.contains('\n') && !x.triggers["on_spawn"].contains('\r'));
        // a control character left in a raw value (JSON straight to save) is an error
        let mut y = defaults("cy");
        y.model = "a\tb".into();
        assert!(check(&[y], &[]).iter().any(|p| p.field == "model" && p.error));
        // (# and // would cut a list short in the game's file)
        let mut z = defaults("cz");
        z.set("ability1", "dash force=700 # up=9");
        z.set("on_spawn", "heal // x");
        let p = check(&[z], &[]);
        assert!(p.iter().any(|p| p.field == "ability1" && p.error) && p.iter().any(|p| p.field == "on_spawn" && p.error), "{p:?}");
    }

    /// Class Studio's Save: a gb<id>_ name is the community's, and a class still named by a map,
    /// a weapon or a creature can't be taken out (the modes' own lists the studio saves itself).
    #[test]
    fn save_refuses_shared_names_and_classes_still_used() {
        let hl = tmp("save-used");
        let f = files(&hl);
        std::fs::create_dir_all(f.dir.join(MODES_DIR)).unwrap();
        let mut odd = defaults("gb42_mine");
        odd.display = "Mine".into();
        odd.set("health", "120");
        assert!(save(&f, &SaveReq { classes: vec![odd] }).unwrap_err().contains("gb42_mine"));
        let mut a = defaults("tank");
        a.set("health", "200");
        let mut b = defaults("scout");
        b.set("speed", "1.2");
        save(&f, &SaveReq { classes: vec![a.clone(), b.clone()] }).unwrap();
        // a mode's list alone doesn't stop it (the studio saves that list right after)
        std::fs::write(f.dir.join(MODES_DIR).join("classic.classes.ini"), "pick = menu\nscout any\n").unwrap();
        std::fs::write(f.dir.join(super::super::creatures::FILE_REL), "[imp]\nbase = zombie\nhates = class:tank\n").unwrap();
        let e = save(&f, &SaveReq { classes: vec![b.clone()] }).unwrap_err();
        assert!(e.contains("your creature imp") && e.contains("tank"), "{e}");
        assert!(save(&f, &SaveReq { classes: vec![a] }).unwrap());
        let _ = std::fs::remove_dir_all(hl);
    }

    #[test]
    fn names_weapons_and_lists_are_checked() {
        let known = vec!["plasma".to_string(), "bomb".to_string()];
        let mut c = defaults("x");
        c.display = "X".into();
        c.set("weapons", "knife usp lsw:plasma hegrenade");
        c.set("allow", "rifle pistol lsw:plasma");
        c.set("forbid", "awp sniper");
        c.set("ability1", "spawn proj=bomb count=2");
        c.set("ability1_name", "Bombs");
        assert!(check(&[c.clone()], &known).iter().all(|p| !p.error), "{:?}", check(&[c.clone()], &known));
        let mut bad = c.clone();
        bad.set("weapons", "knife lsw:ghost plasma rifle a b c d e f");
        let p = check(&[bad], &known);
        assert!(p.iter().any(|p| p.field == "weapons" && p.text.contains("ghost")));
        assert!(p.iter().any(|p| p.field == "weapons" && p.text.contains("lsw:plasma")), "a bare custom name says how to write it");
        assert!(p.iter().any(|p| p.field == "weapons" && p.text.contains("rifle")), "classes only in allow/forbid");
        assert!(p.iter().any(|p| p.field == "weapons" && p.text.contains("Up to 8")));
        let mut two = c.clone();
        two.set("ability2", "boost force=300");
        two.set("ability2_key", "flashlight");
        assert!(check(&[two], &known).iter().any(|p| p.field == "ability2_key" && !p.error && p.text.contains("ability menu")), "a note: it's on the menu");
        let mut b = c.clone();
        b.set("ability1", "fly | dash | dash | dash | dash");
        let p = check(&[b], &known);
        assert!(p.iter().any(|p| p.field == "ability1" && p.error && p.text.contains("fly")));
        assert!(p.iter().any(|p| p.field == "ability1" && p.error && p.text.contains("Up to 4")));
        let mut fx = c.clone();
        fx.set("fx_kill", "rainbow");
        fx.set("on_jump", "dash");
        let p = check(&[fx], &known);
        assert!(p.iter().any(|p| p.field == "fx_kill" && p.error));
        // (on_jump isn't a trigger: set() never takes it, so it isn't there)
        let long = "x".repeat(25);
        for n in ["", "Big", "a b", "none", long.as_str()] {
            assert!(name_problem(n).is_some(), "{n}");
        }
        assert!(name_problem("scout_2").is_none());
    }

    #[test]
    fn clamps_and_ranges() {
        let mut c = defaults("c");
        for (k, v, want) in [("health", "0", 1.0), ("armor", "999", 255.0), ("helmet", "5", 1.0), ("gravity", "0", 0.1), ("jump", "10", 3.0), ("knockback", "-1", 0.0), ("limit", "40.7", 32.0), ("timer", "0.2", 1.0)] {
            c.set(k, v);
            assert_eq!(c.get(k).parse::<f32>().unwrap(), want, "{k}");
        }
        c.set("ability2_cd", "999");
        c.set("ability2_uses", "3.9");
        assert_eq!((c.abilities[1].cd, c.abilities[1].uses), (300.0, 3.0));
        // a value from JSON out of range: a note, not an error; not a number: an error
        let mut j = defaults("j");
        j.display = "J".into();
        j.health = 20000.0;
        j.speed = f32::NAN;
        let p = check(&[j], &[]);
        assert!(p.iter().any(|p| p.field == "health" && !p.error));
        assert!(p.iter().any(|p| p.field == "speed" && p.error));
    }

    #[test]
    fn unsafe_model_names_and_paths_are_refused() {
        let long = "m".repeat(32);
        for bad in ["../x", "a/b", "C:x", "x.mdl", "con", "a b", "-x", long.as_str(), "a\\b"] {
            assert!(player_model_rel(bad).is_none(), "{bad}");
            let mut c = defaults("m");
            c.display = "M".into();
            c.model = bad.into();
            assert!(check(&[c], &[]).iter().any(|p| p.field == "model" && p.error), "{bad}");
        }
        assert_eq!(player_model_rel("gb12_scout").as_deref(), Some("models/player/gb12_scout/gb12_scout.mdl"));
        // a link out of the game isn't followed
        #[cfg(unix)]
        {
            let hl = tmp("modellink");
            let out = tmp("modelout");
            std::fs::create_dir_all(hl.join("cstrike/models/player")).unwrap();
            std::fs::create_dir_all(out.join("evil")).unwrap();
            std::fs::write(out.join("evil/evil.mdl"), b"IDST").unwrap();
            std::os::unix::fs::symlink(out.join("evil"), hl.join("cstrike/models/player/evil")).unwrap();
            let v = model_check(&files(&hl), "c", "model", "evil");
            assert_eq!(v["found"], json!(false), "{v}");
            let _ = std::fs::remove_dir_all(&hl);
            let _ = std::fs::remove_dir_all(&out);
        }
    }

    /// A tiny studio model: the header, then hitboxes (bone, group, bbox) and sequences by name.
    pub fn tiny_mdl(groups: &[i32], seqs: &[&str]) -> Vec<u8> {
        let mut b = vec![0u8; 244];
        b[0..4].copy_from_slice(b"IDST");
        b[4..8].copy_from_slice(&10i32.to_le_bytes());
        let hb = b.len();
        for g in groups {
            let mut h = vec![0u8; 32];
            h[4..8].copy_from_slice(&g.to_le_bytes());
            b.extend(h);
        }
        b[156..160].copy_from_slice(&(groups.len() as i32).to_le_bytes());
        b[160..164].copy_from_slice(&(hb as i32).to_le_bytes());
        let sq = b.len();
        for s in seqs {
            let mut q = vec![0u8; 176];
            q[..s.len()].copy_from_slice(s.as_bytes());
            b.extend(q);
        }
        b[164..168].copy_from_slice(&(seqs.len() as i32).to_le_bytes());
        b[168..172].copy_from_slice(&(sq as i32).to_le_bytes());
        b
    }

    #[test]
    fn player_model_check_needs_hitboxes_and_names_missing_animations() {
        let hl = tmp("models");
        let f = files(&hl);
        let dir = hl.join("cstrike/models/player");
        let full: Vec<String> = {
            let mut v: Vec<String> = STD_SEQUENCES.iter().map(|s| s.to_string()).collect();
            for x in AIM_SUFFIXES {
                for p in ["ref_aim_", "crouch_aim_", "ref_shoot_"] {
                    v.push(format!("{p}{x}"));
                }
            }
            v
        };
        let full_refs: Vec<&str> = full.iter().map(String::as_str).collect();
        std::fs::create_dir_all(dir.join("good")).unwrap();
        std::fs::write(dir.join("good/good.mdl"), tiny_mdl(&[0, 1, 2, 3, 4, 5, 6, 7], &full_refs)).unwrap();
        std::fs::create_dir_all(dir.join("nohead")).unwrap();
        std::fs::write(dir.join("nohead/nohead.mdl"), tiny_mdl(&[2, 3, 4, 5, 6, 7], &["walk", "run"])).unwrap();
        let good = model_check(&f, "c", "model", "good");
        assert_eq!(good["problems"], json!([]), "{good}");
        let bad = model_check(&f, "c", "model", "nohead");
        let p = bad["problems"].as_array().unwrap();
        assert!(p.iter().any(|x| x["error"] == json!(true) && x["text"].as_str().unwrap().contains("no hitboxes for: head.")), "{bad}");
        assert!(p.iter().any(|x| x["error"] == json!(false) && x["text"].as_str().unwrap().contains("ref_aim_knife")), "{bad}");
        // the save refuses a class whose model can't take headshots; a missing model is a note
        let mut c = defaults("c");
        c.display = "C".into();
        c.model = "nohead".into();
        assert!(save(&f, &SaveReq { classes: vec![c.clone()] }).unwrap_err().contains("no hitboxes"));
        c.model = "nothere".into();
        assert!(model_problems(&f, &c).iter().all(|p| !p.error));
        assert!(save(&f, &SaveReq { classes: vec![c] }).unwrap());
        // damaged tables are errors, never panics
        let mut broken = tiny_mdl(&[1], &[]);
        broken[156..160].copy_from_slice(&999i32.to_le_bytes());
        assert!(hitbox_groups(&broken).is_err());
        assert!(hitbox_groups(b"IDS").is_err());
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn mode_files_round_trip() {
        let t = "; x\npick = random\nwhen = ROUND\nchange = later\nscout any\nlsc:tank ct\nbad! t\nscout t\n";
        let m = parse_mode(t);
        assert_eq!((m.pick.as_str(), m.when.as_str(), m.change.as_str()), ("random", "round", "next"));
        assert_eq!(m.classes, vec![ClassOffer { class: "scout".into(), team: "t".into() }, ClassOffer { class: "tank".into(), team: "ct".into() }]);
        assert_eq!(parse_mode(&write_mode("classic", &m)), m);
        assert!(mode_problem(&m).is_none());
        // also = (Game Mode Studio's Set Class): read, written back, checked
        let a = parse_mode("also = Tank, medic bad! *\nscout any\n");
        assert_eq!(a.also, ["tank", "medic", "*"]);
        assert_eq!(parse_mode(&write_mode("x", &a)), a);
        assert!(mode_problem(&a).is_none());
        let mut bad = m.clone();
        bad.pick = "vote".into();
        assert!(mode_problem(&bad).is_some());
        // saved through the studio: only classes this game has; empty takes the file away
        let hl = tmp("modes");
        let f = files(&hl);
        std::fs::create_dir_all(f.dir.join(MODES_DIR)).unwrap();
        let mut sc = defaults("scout");
        sc.display = "Scout".into();
        sc.speed = 1.2;
        save(&f, &SaveReq { classes: vec![sc] }).unwrap();
        let req = |classes: Vec<ClassOffer>| ModeReq { mode: "classic".into(), classes: ModeClasses { classes, ..Default::default() }, reset: false };
        assert!(save_mode(&f, &req(vec![ClassOffer { class: "ghost".into(), team: "any".into() }])).unwrap_err().contains("ghost"));
        assert!(save_mode(&f, &req(vec![ClassOffer { class: "scout".into(), team: "ct".into() }])).unwrap());
        assert!(mode_file(&f.dir, "classic").is_file());
        assert!(!save_mode(&f, &req(vec![ClassOffer { class: "scout".into(), team: "ct".into() }])).unwrap(), "nothing changed");
        assert!(save_mode(&f, &req(vec![])).unwrap());
        assert!(!mode_file(&f.dir, "classic").exists());
        // a mode's also = line (Game Mode Studio's Set Class) stays through the studio's saves, none offered too
        std::fs::write(mode_file(&f.dir, "classic"), "also = tank\nscout any\n").unwrap();
        assert!(save_mode(&f, &req(vec![ClassOffer { class: "scout".into(), team: "t".into() }])).unwrap());
        assert_eq!(parse_mode(&std::fs::read_to_string(mode_file(&f.dir, "classic")).unwrap()).also, ["tank"]);
        assert!(save_mode(&f, &req(vec![])).unwrap());
        let left = parse_mode(&std::fs::read_to_string(mode_file(&f.dir, "classic")).unwrap());
        assert!(left.classes.is_empty() && left.also == ["tank"], "{left:?}");
        assert!(save_mode(&f, &ModeReq { mode: "../x".into(), ..Default::default() }).is_err());
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn one_class_at_a_time_and_community_names_stay_read_only() {
        let hl = tmp("one");
        let f = files(&hl);
        let v = one(&f, "scout", &json!({"display": "Fast one", "speed": 1.3, "abilities": [{"behaviors": "dash force=600", "name": "Dash", "cd": 5}], "triggers": {"on_kill": "heal hps=20"}}), "scout", false).unwrap();
        assert_eq!(v["class"]["display"], json!("Fast one"));
        assert_eq!(v["class"]["abilities"][0]["behaviors"], json!("dash force=600"));
        assert_eq!(v["class"]["abilities"][1]["behaviors"], json!("double_jump jumps=1 up=300"), "from the template");
        one(&f, "tank", &json!({}), "tank", false).unwrap();
        let text = std::fs::read_to_string(ini(&f)).unwrap();
        assert!(text.starts_with("; classes.ini"), "{text}");
        assert_eq!(parse(&text).len(), 2);
        // a community block: kept, read only
        let block = "; >>> from mod-5\n; owner: gb5\n; types: gb5_ninja\n[gb5_ninja]\nname = Ninja\n; <<< end mod-5\n";
        std::fs::write(ini(&f), format!("{text}{block}")).unwrap();
        one(&f, "tank", &json!({"health": 250}), "", false).unwrap();
        let text = std::fs::read_to_string(ini(&f)).unwrap();
        assert!(text.contains("[gb5_ninja]\nname = Ninja\n; <<< end mod-5\n") && text.contains("(shared classes"), "{text}");
        assert!(save(&f, &SaveReq { classes: vec![Class { display: "N".into(), ..defaults("gb5_ninja") }] }).unwrap_err().contains("community"));
        one(&f, "tank", &json!({}), "", true).unwrap();
        assert!(one(&f, "tank", &json!({}), "", true).unwrap_err().contains("no class"));
        let (own, inst) = split(&std::fs::read_to_string(ini(&f)).unwrap());
        assert_eq!((own.len(), inst.len()), (1, 1));
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// The plugin's own replies (gm_classes.sma cmd_list): class lines read, player lines not.
    #[test]
    fn the_live_list_reads_the_plugins_reply() {
        let r = "[classes] mode classic: pick menu, when spawn, change next, 2 offered\n  scout (Scout) [offered] hp 90 speed 1.15 grav 0.90 jump 1.20 kb 1.00\n  tank (Tank) hp 200 speed 0.85 grav 1.00 jump 1.00 kb 0.40\n  #1 Player: scout";
        assert_eq!(parse_list(r), vec!["scout", "tank"]);
    }

    /// A class with `n` dashes (the file's own defaults for everything else).
    fn many(n: usize) -> Class {
        let mut c = defaults("many");
        c.display = "Many".into();
        for i in 1..=n {
            c.set(&format!("ability{i}"), &format!("dash force={}", 400 + i));
            c.set(&format!("ability{i}_name"), &format!("Dash {i}"));
        }
        c
    }

    #[test]
    fn sixteen_abilities_round_trip() {
        let c = many(MAX_ABILITIES);
        assert!(check(&[c.clone()], &[]).iter().all(|p| !p.error), "{:?}", check(&[c.clone()], &[]));
        let text = write("", &[c.clone()]);
        assert!(text.contains("ability16 ") && text.contains("ability16_name"), "{text}");
        let back = parse(&text);
        assert_eq!(back[0].abilities.len(), MAX_ABILITIES);
        assert_eq!(back[0].settled(), c.settled());
        // the last ones taken out: their lines go, the others stay
        let mut five = back[0].clone();
        for i in 6..=MAX_ABILITIES {
            five.set(&format!("ability{i}"), "");
        }
        let t2 = write(&text, &[five]);
        assert!(t2.contains("ability5_name") && !t2.contains("ability6"), "{t2}");
        assert!(!t2.contains("ability16"), "{t2}");
        assert_eq!(class_json(&parse(&t2)[0])["abilities"].as_array().unwrap().len(), 5);
        // seventeen: not a key, and too many in JSON
        let mut x = defaults("x");
        for k in ["ability17", "ability0", "ability01", "ability1x", "ability", "ability99999999999999999999"] {
            x.set(k, "dash");
        }
        assert!(x.used_abilities().is_empty());
        let mut over = many(MAX_ABILITIES);
        over.abilities.push(over.abilities[0].clone());
        assert!(check(&[over], &[]).iter().any(|p| p.field == "abilities" && p.error));
    }

    #[test]
    fn three_or_fewer_are_written_as_before() {
        let c = many(3);
        assert_eq!(c.abilities.len(), 3);
        let text = write("", &[c.clone()]);
        assert!(!text.contains("ability4") && !text.contains("menu"), "{text}");
        let (on, opens) = c.resolved_keys();
        assert_eq!(on, vec!["flashlight", "nightvision", "spray"]);
        assert_eq!(opens, "");
        assert_eq!(class_json(&defaults("d"))["abilities"].as_array().unwrap().len(), 3, "three empty slots");
    }

    #[test]
    fn abilities_past_the_keys_go_on_the_menu() {
        // the fourth on has no key of its own: the menu, on hold E
        let mut c = many(5);
        assert_eq!(c.resolved_keys(), (["flashlight", "nightvision", "spray", "menu", "menu"].map(String::from).to_vec(), "use_hold".to_string()));
        // hold E and the rest taken: hold E opens the menu, its ability is in it
        c.set("ability4_key", "use_hold");
        assert_eq!(c.resolved_keys(), (["flashlight", "nightvision", "spray", "menu", "menu"].map(String::from).to_vec(), "use_hold".to_string()));
        assert!(check(&[c.clone()], &[]).iter().any(|p| p.field == "ability4_key" && !p.error));
        // two on a key: the second is on the menu, which takes the first free key
        c.set("ability2_key", "flashlight");
        assert_eq!(c.resolved_keys(), (["flashlight", "menu", "spray", "use_hold", "menu"].map(String::from).to_vec(), "nightvision".to_string()));
        // asked for
        c.set("menu_key", "spray");
        assert_eq!(c.resolved_keys().1, "spray");
        assert_eq!(c.resolved_keys().0[2], "menu");
        let back = parse(&write("", &[c.clone()]));
        assert_eq!(back[0].menu_key, "spray");
        c.set("menu_key", "jump_air");
        assert_eq!(c.menu_key, "", "not a key that can open it");
        // two passives share nothing
        let mut p = many(2);
        p.set("ability1_key", "passive");
        p.set("ability2_key", "passive");
        assert_eq!(p.resolved_keys(), (["passive", "passive", ""].map(String::from).to_vec(), String::new()));
    }

    #[test]
    fn every_ability_is_shared_whole() {
        let mut c = many(MAX_ABILITIES);
        c.set("ability16", "creature type=imp | spawn proj=bomb");
        c.set("ability16_fx", "sprite sprite=sprites/mine/a.spr");
        c.set("on_timer", "creature type=wolf");
        assert_eq!(c.creature_types(), vec!["imp", "wolf"]);
        assert_eq!(c.custom_weapons(), vec!["bomb"]);
        let moved = rewrite_lists(&c, &mut |f: &str| format!("x/{f}"), &|n: &str| format!("gb5_{n}"));
        assert_eq!(moved.abilities[15].behaviors, "creature type=imp | spawn proj=gb5_bomb");
        assert_eq!(moved.abilities[15].fx, "sprite sprite=x/sprites/mine/a.spr");
        let ren = BTreeMap::from([("imp".to_string(), "gb5.imp".to_string())]);
        assert!(rename_creatures(&c, &ren).abilities[15].behaviors.starts_with("creature type=gb5.imp"));
    }

    #[test]
    fn behavior_lists_feed_the_shared_helpers() {
        let mut c = defaults("c");
        c.set("ability1", "creature type=imp count=1");
        c.set("ability2", "spawn proj=bomb");
        c.set("on_kill", "creature type=wolf");
        c.set("weapons", "knife lsw:plasma");
        assert_eq!(c.creature_types(), vec!["imp", "wolf"]);
        assert_eq!(c.custom_weapons(), vec!["bomb", "plasma"]);
        let mut ren = BTreeMap::new();
        ren.insert("imp".to_string(), "gb5.imp".to_string());
        let r = rename_creatures(&c, &ren);
        assert_eq!(r.abilities[0].behaviors, "creature type=gb5.imp count=1");
        c.set("ability1_fx", "sprite sprite=sprites/mine/a.spr");
        let moved = rewrite_lists(&c, &mut |f: &str| format!("x/{f}"), &|n: &str| format!("gb5_{n}"));
        assert_eq!(moved.abilities[0].fx, "sprite sprite=x/sprites/mine/a.spr");
        assert_eq!(moved.abilities[1].behaviors, "spawn proj=gb5_bomb");
    }

    /// Bench files for a real server (graduation check): the app's own writer output for the four
    /// starting classes, a class with all 16 abilities (the menu past the keys, slow, explode, wall
    /// climb on hold E) and one that blows up when it dies, plus classic's list. Written to
    /// `<temp>/grad-classes-bench`; run by hand: `cargo test bench_files -- --ignored`.
    #[test]
    #[ignore]
    fn bench_files() {
        let out = std::env::temp_dir().join("grad-classes-bench");
        let _ = std::fs::remove_dir_all(&out);
        let f = files(&out);
        std::fs::create_dir_all(f.dir.join(MODES_DIR)).unwrap();
        let mut all = templates();
        let mut big = defaults("brawler");
        big.display = "Brawler".into();
        big.desc = "Sixteen abilities: three on keys, the rest in the hold-E menu.".into();
        let kinds = [
            ("dash force=600 up=100", "Dash", "flashlight", "move"),
            ("scream radius=400 time=3 factor=0.3", "Scream", "nightvision", "fight"),
            ("slow time=3 factor=0.4", "Chill", "spray", "fight"),
            ("wall_climb speed=200 time=5", "Climb", "menu", "move"),
            ("freeze time=1.5", "Freeze", "menu", "fight"),
            ("heal amount=20 who=self", "Patch", "menu", "heal"),
            ("shield time=3 block=0.5", "Shield", "menu", "fight"),
            ("speed factor=1.4 time=4 who=self", "Sprint", "menu", "move"),
            ("explode radius=200 damage=40", "Blast", "menu", "fight"),
            ("knockback force=500 up=150", "Shove", "menu", "fight"),
            ("mark time=5", "Mark", "menu", "fight"),
            ("armor amount=25 max=100 who=self", "Plates", "menu", "never"),
            ("ammo amount=1 who=self", "Reload", "menu", "never"),
            ("invisible time=3 alpha=40 who=self", "Fade", "menu", "escape"),
            ("burn dps=4 time=3", "Ignite", "menu", "fight"),
            ("gravity value=0.5 time=4 who=self", "Float", "menu", "move"),
        ];
        for (i, (b, n, k, bot)) in kinds.iter().enumerate() {
            let s = i + 1;
            big.set(&format!("ability{s}"), b);
            big.set(&format!("ability{s}_name"), n);
            big.set(&format!("ability{s}_key"), k);
            big.set(&format!("ability{s}_cd"), "4");
            big.set(&format!("ability{s}_bot"), bot);
        }
        big.set("menu_key", "use_hold");
        big.set("weapons", "knife ak47");
        big.set("bot", "assault");
        all.push(big.settled());
        let mut bomb = defaults("bomber");
        bomb.display = "Bomber".into();
        bomb.desc = "Goes off when it dies.".into();
        bomb.set("health", "80");
        bomb.set("weapons", "knife p90");
        bomb.set("on_death", "explode radius=250 damage=80");
        bomb.set("bot", "assault");
        all.push(bomb.settled());
        let problems = check(&all, &[]);
        assert!(problems.iter().all(|p| !p.error), "{problems:?}");
        save(&f, &SaveReq { classes: all.clone() }).unwrap();
        let offer = all.iter().map(|c| ClassOffer { class: c.name.clone(), team: "any".into() }).collect();
        save_mode(&f, &ModeReq { mode: "classic".into(), classes: ModeClasses { classes: offer, ..Default::default() }, reset: false }).unwrap();
        println!("bench files in {}", f.dir.display());
    }
}
