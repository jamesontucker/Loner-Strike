//! The Rules page's tables: a mode's list-like settings that live in a mod's own files, so a host
//! never edits them by hand (2.0, "ideally no reason to edit an ini file").
//!
//! - Zombie Plague 5 (zp5, ZE): the zombie and human classes (configs/zp50/zp_zombieclasses.ini,
//!   zp_humanclasses.ini) and the extra items' costs (zp_extraitems.ini): amx_settings_api files,
//!   `[section]` then `KEY = value`, which ZP writes on its first run with what it registers.
//! - Zombie Plague 4.3 (zombie): its zombie classes (configs/zp_zombieclasses.ini) and its item
//!   costs (zombieplague.ini: [Hard Coded Items Costs], and the weapons' COSTS list).
//! - SuperHero: each hero's level, health, armor, speed, gravity and cooldown (cvars in
//!   configs/shero/shconfig.cfg).
//! - Battle Royale's loot tables: `<data>/br.loot.ini`, which gm_components reads after
//!   loot.ini and configs/gamemodes/br.loot.ini (a table there replaces the one of that name).
//!
//! The mods read these files when a map starts, so a change counts from the next map. Some are
//! files Loner-Strike ships (an update puts them back), so every change is also kept in
//! `<data>/tables.ini` (`file<TAB>section<TAB>key<TAB>value`) and written into its file again
//! before each start of the game or a server (`before_start`; a server on a Linux machine: in the
//! copy here, then sent up, see "reading and writing" below). New classes and weapons are Class
//! Studio's and Weapon Studio's; these tables tune what's there.
//!
//! Routes: `GET /api/app/mode-tables?mode=<id>` (`{mode, tables: [{id, cols, rows}]}`),
//! `POST /api/app/mode-tables` `{mode, table, rows: [{id, values: {col: "value"}}]}` or, for a
//! loot table, `{mode, table: "loot", name, items: [{item, weight, tier}] | null}` (null: back to
//! the shipped table). MCP: a change.

use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

/// Where the changes are kept, in the game's data folder (data/gamemodes)
const KEPT: &str = "tables.ini";
const ZP5_ZOMBIES: &str = "addons/amxmodx/configs/zp50/zp_zombieclasses.ini";
const ZP5_HUMANS: &str = "addons/amxmodx/configs/zp50/zp_humanclasses.ini";
const ZP5_ITEMS: &str = "addons/amxmodx/configs/zp50/zp_extraitems.ini";
const ZP4_ZOMBIES: &str = "addons/amxmodx/configs/zp_zombieclasses.ini";
const ZP4_SETTINGS: &str = "addons/amxmodx/configs/zombieplague.ini";
const SH_CONFIG: &str = "addons/amxmodx/configs/shero/shconfig.cfg";
const DM_GUNS: &str = "addons/amxmodx/configs/gamemodes/dm_guns.ini";
const LST_SHOP: &str = "addons/amxmodx/configs/gamemodes/laststand.shop.ini";
const WC3_ITEMS: &str = "addons/amxmodx/configs/war3ft/items.ini";
const DM_GUNS_SHIPPED: &str = include_str!("../../../plugins/configs/gamemodes/dm_guns.ini");
const LST_SHOP_SHIPPED: &str = include_str!("../../../plugins/configs/gamemodes/laststand.shop.ini");
const WC3_ITEMS_SHIPPED: &str = include_str!("../../../mods/war3/addons/amxmodx/configs/war3ft/items.ini");
/// The files as Loner-Strike ships them: what "Back to the defaults" puts back
const ZP4_ZOMBIES_SHIPPED: &str = include_str!("../../../mods/zombie/addons/amxmodx/configs/zp_zombieclasses.ini");
const ZP4_SETTINGS_SHIPPED: &str = include_str!("../../../mods/zombie/addons/amxmodx/configs/zombieplague.ini");
const SH_SHIPPED: &str = include_str!("../../../mods/shero/addons/amxmodx/configs/shero/shconfig.cfg");
const LOOT_SHIPPED: &str = include_str!("../../../plugins/configs/gamemodes/loot.ini");
const BR_LOOT_SHIPPED: &str = include_str!("../../../plugins/configs/gamemodes/br.loot.ini");

/// Zombie Plague 5's own classes (zp50_class_*.sma): name, health, speed (x the gun's), gravity, knockback
const ZP5_ZOMBIE_DEFAULTS: &[(&str, &str, &str, &str, &str)] = &[
    ("Classic Zombie", "1800", "0.75", "1.0", "1.0"),
    ("Raptor Zombie", "900", "0.90", "1.0", "1.5"),
    ("Light Zombie", "1400", "0.75", "0.75", "1.25"),
    ("Fat Zombie", "2700", "0.65", "1.0", "0.5"),
    ("Leech Zombie", "1300", "0.75", "1.0", "1.25"),
    ("Rage Zombie", "2250", "0.80", "1.0", "1.0"),
];
const ZP5_HUMAN_DEFAULTS: &[(&str, &str, &str, &str)] = &[("Classic Human", "100", "1.0", "1.0"), ("Raptor Human", "50", "1.2", "1.2")];
/// zp5's extra items (zp50_item_*.sma; the weapons' names from zp50/zombieplague.ini) and their costs
const ZP5_ITEM_DEFAULTS: &[(&str, &str)] = &[
    ("Antidote", "15"),
    ("Infection Bomb", "20"),
    ("Zombie Madness", "15"),
    ("Nightvision", "15"),
    ("Napalm Nade", "10"),
    ("Frost Nade", "10"),
    ("Flare", "10"),
    ("AWP Magnum Sniper", "10"),
    ("M249 Para Machinegun", "10"),
    ("SG550 Auto-Sniper", "10"),
    ("G3SG1 Auto-Sniper", "10"),
];
/// ZE loads only the humans' items (ze.plugins.ini: no antidote, madness or infection bomb)
const ZE_NO_ITEMS: &[&str] = &["Antidote", "Infection Bomb", "Zombie Madness"];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Num {
    Int,
    Float,
    /// 1 on, 0 off (a checkbox)
    Bool,
}

struct Col {
    key: &'static str,
    num: Num,
    min: f64,
    max: f64,
}

const fn col(key: &'static str, num: Num, min: f64, max: f64) -> Col {
    Col { key, num, min, max }
}

/// Where one cell's value lives
#[derive(Clone, Debug, PartialEq)]
enum Loc {
    /// an amx_settings_api ini's `[section]` `KEY = value`
    Key { file: &'static str, section: String, key: String },
    /// the n-th entry of a `KEY = a , b , c` list (ZP 4.3's weapon costs)
    List { file: &'static str, section: &'static str, key: &'static str, idx: usize },
    /// a cvar's line in a cfg
    Cvar { file: &'static str, cvar: String },
}

struct Cell {
    loc: Loc,
    value: String,
    default: Option<String>,
}

struct Row {
    id: String,
    label: String,
    cells: Vec<Option<Cell>>,
}

struct Table {
    id: &'static str,
    cols: &'static [Col],
    rows: Vec<Row>,
}

const ZP5_ZOMBIE_COLS: &[Col] = &[col("HEALTH", Num::Int, 1.0, 100000.0), col("SPEED", Num::Float, 0.1, 3.0), col("GRAVITY", Num::Float, 0.1, 3.0), col("KNOCKBACK", Num::Float, 0.0, 5.0)];
const ZP5_HUMAN_COLS: &[Col] = &[col("HEALTH", Num::Int, 1.0, 10000.0), col("SPEED", Num::Float, 0.1, 3.0), col("GRAVITY", Num::Float, 0.1, 3.0)];
const COST_COLS: &[Col] = &[col("COST", Num::Int, 0.0, 1000.0)];
const ZP4_ZOMBIE_COLS: &[Col] = &[col("HEALTH", Num::Int, 1.0, 100000.0), col("SPEED", Num::Int, 50.0, 2000.0), col("GRAVITY", Num::Float, 0.1, 3.0), col("KNOCKBACK", Num::Float, 0.0, 5.0)];
const ON_COLS: &[Col] = &[col("ON", Num::Bool, 0.0, 1.0)];
const SHOP_COLS: &[Col] = &[col("ON", Num::Bool, 0.0, 1.0), col("PRICE", Num::Int, 0.0, 16000.0)];
const PRICE_COLS: &[Col] = &[col("COST", Num::Int, 0.0, 16000.0)];
const SH_COLS: &[Col] = &[
    col("level", Num::Int, 0.0, 99.0),
    col("health", Num::Int, 1.0, 10000.0),
    col("armor", Num::Int, 0.0, 10000.0),
    col("speed", Num::Int, 50.0, 2000.0),
    col("gravity", Num::Float, 0.05, 3.0),
    col("cooldown", Num::Float, 0.0, 600.0),
];

// ---- the file formats ----------------------------------------------------------------------

fn eol(text: &str) -> &'static str {
    if text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

/// `[section]` -> its `KEY = value` lines (amx_settings_api; keys compared without case)
fn amx_sections(text: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for l in text.lines().map(str::trim) {
        if l.starts_with(';') || l.is_empty() {
            continue;
        }
        if let Some(s) = l.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            out.push((s.to_string(), Vec::new()));
        } else if let (Some((k, v)), Some(last)) = (l.split_once('='), out.last_mut()) {
            last.1.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    out
}

fn amx_get(text: &str, section: &str, key: &str) -> Option<String> {
    amx_sections(text).into_iter().find(|(s, _)| s == section)?.1.into_iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v)
}

/// `text` with `[section]`'s KEY set (added to the section, or the section added, when missing)
fn amx_set(text: &str, section: &str, key: &str, value: &str) -> String {
    let nl = eol(text);
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let head = lines.iter().position(|l| l.trim() == format!("[{section}]"));
    let Some(head) = head else {
        let mut out = text.to_string();
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(nl);
        }
        out.push_str(&format!("{nl}[{section}]{nl}{key} = {value}{nl}"));
        return out;
    };
    let end = lines.iter().enumerate().skip(head + 1).find(|(_, l)| l.trim().starts_with('[')).map(|(i, _)| i).unwrap_or(lines.len());
    let found = (head + 1..end).find(|&i| lines[i].split_once('=').is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key)) && !lines[i].trim().starts_with(';'));
    match found {
        Some(i) => {
            let k = lines[i].split_once('=').map(|(k, _)| k.trim().to_string()).unwrap_or_else(|| key.to_string());
            lines[i] = format!("{k} = {value}");
        }
        None => {
            // after the section's last line that isn't blank
            let at = (head + 1..end).rev().find(|&i| !lines[i].trim().is_empty()).map(|i| i + 1).unwrap_or(head + 1);
            lines.insert(at, format!("{key} = {value}"));
        }
    }
    let mut out = lines.join(nl);
    if text.ends_with('\n') {
        out.push_str(nl);
    }
    out
}

fn list_items(v: &str) -> Vec<String> {
    v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

fn list_set(text: &str, section: &str, key: &str, idx: usize, value: &str) -> String {
    let mut items = amx_get(text, section, key).map(|v| list_items(&v)).unwrap_or_default();
    if idx >= items.len() {
        return text.to_string();
    }
    items[idx] = value.to_string();
    amx_set(text, section, key, &items.join(" , "))
}

/// A cvar's value in a cfg (`cvar value`, or `cvar "value"`)
fn cfg_get(text: &str, cvar: &str) -> Option<String> {
    text.lines().map(str::trim).filter(|l| !l.starts_with("//")).find_map(|l| {
        let (k, rest) = l.split_once(char::is_whitespace)?;
        (k == cvar).then(|| rest.trim().split("//").next().unwrap_or("").trim().trim_matches('"').to_string())
    })
}

fn cfg_set(text: &str, cvar: &str, value: &str) -> String {
    let nl = eol(text);
    let mut done = false;
    let mut lines: Vec<String> = text
        .lines()
        .map(|l| {
            let t = l.trim_start();
            if !done && !t.starts_with("//") && t.split_once(char::is_whitespace).is_some_and(|(k, _)| k == cvar) {
                done = true;
                format!("{cvar} {value}")
            } else {
                l.to_string()
            }
        })
        .collect();
    if !done {
        lines.push(format!("{cvar} {value}"));
    }
    let mut out = lines.join(nl);
    if text.ends_with('\n') || !done {
        out.push_str(nl);
    }
    out
}

fn loc_get(text: &str, loc: &Loc) -> Option<String> {
    match loc {
        Loc::Key { section, key, .. } => amx_get(text, section, key),
        Loc::List { section, key, idx, .. } => amx_get(text, section, key).and_then(|v| list_items(&v).get(*idx).cloned()),
        Loc::Cvar { cvar, .. } => cfg_get(text, cvar),
    }
}

fn loc_set(text: &str, loc: &Loc, value: &str) -> String {
    match loc {
        Loc::Key { section, key, .. } => amx_set(text, section, key, value),
        Loc::List { section, key, idx, .. } => list_set(text, section, key, *idx, value),
        Loc::Cvar { cvar, .. } => cfg_set(text, cvar, value),
    }
}

fn file_of(loc: &Loc) -> &'static str {
    match loc {
        Loc::Key { file, .. } | Loc::List { file, .. } | Loc::Cvar { file, .. } => file,
    }
}

/// A value for a column: a number in its range, as the mod writes it (None: not a number, or out of range)
fn tidy(c: &Col, v: &str) -> Option<String> {
    let f: f64 = v.trim().parse().ok()?;
    if !f.is_finite() || f < c.min || f > c.max {
        return None;
    }
    Some(match c.num {
        Num::Int | Num::Bool => format!("{}", f.round() as i64),
        Num::Float => {
            let s = format!("{f:.2}");
            let s = s.trim_end_matches('0');
            if s.ends_with('.') {
                format!("{s}0")
            } else {
                s.to_string()
            }
        }
    })
}

// ---- the tables -----------------------------------------------------------------------------

/// The files a mode's tables read, by their path in the game folder
type Files = BTreeMap<&'static str, String>;

fn files_for(mode: &str) -> &'static [&'static str] {
    match mode {
        "zp5" => &[ZP5_ZOMBIES, ZP5_HUMANS, ZP5_ITEMS],
        "ze" => &[ZP5_ITEMS],
        "zombie" => &[ZP4_ZOMBIES, ZP4_SETTINGS],
        "shero" => &[SH_CONFIG],
        "csdm" | "csdm_ffa" => &[DM_GUNS],
        "laststand" => &[LST_SHOP],
        "war3" => &[WC3_ITEMS],
        _ => &[],
    }
}

fn amx_row(file: &'static str, section: &str, cols: &[Col], text: &str, defaults: &[&str]) -> Row {
    Row {
        id: section.to_string(),
        label: amx_get(text, section, "NAME").filter(|n| !n.is_empty()).unwrap_or_else(|| section.to_string()),
        cells: cols
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let loc = Loc::Key { file, section: section.to_string(), key: c.key.to_string() };
                let default = defaults.get(i).map(|d| d.to_string());
                let value = loc_get(text, &loc).or_else(|| default.clone())?;
                Some(Cell { loc, value, default })
            })
            .collect(),
    }
}

/// The sections of a file not in `known`, as more rows (Class Studio's classes, Weapon Studio's items)
fn other_sections(text: &str, known: &[&str]) -> Vec<String> {
    amx_sections(text).into_iter().map(|(s, _)| s).filter(|s| !known.contains(&s.as_str())).collect()
}

fn tables(mode: &str, files: &Files) -> Vec<Table> {
    let text = |f: &str| files.get(f).map(String::as_str).unwrap_or("");
    let mut out = Vec::new();
    match mode {
        "zp5" | "ze" => {
            if mode == "zp5" {
                let t = text(ZP5_ZOMBIES);
                let known: Vec<&str> = ZP5_ZOMBIE_DEFAULTS.iter().map(|d| d.0).collect();
                let mut rows: Vec<Row> = ZP5_ZOMBIE_DEFAULTS.iter().map(|d| amx_row(ZP5_ZOMBIES, d.0, ZP5_ZOMBIE_COLS, t, &[d.1, d.2, d.3, d.4])).collect();
                rows.extend(other_sections(t, &known).iter().map(|s| amx_row(ZP5_ZOMBIES, s, ZP5_ZOMBIE_COLS, t, &[])));
                out.push(Table { id: "zp5_zombies", cols: ZP5_ZOMBIE_COLS, rows });
                let t = text(ZP5_HUMANS);
                let known: Vec<&str> = ZP5_HUMAN_DEFAULTS.iter().map(|d| d.0).collect();
                let mut rows: Vec<Row> = ZP5_HUMAN_DEFAULTS.iter().map(|d| amx_row(ZP5_HUMANS, d.0, ZP5_HUMAN_COLS, t, &[d.1, d.2, d.3])).collect();
                rows.extend(other_sections(t, &known).iter().map(|s| amx_row(ZP5_HUMANS, s, ZP5_HUMAN_COLS, t, &[])));
                out.push(Table { id: "zp5_humans", cols: ZP5_HUMAN_COLS, rows });
            }
            let t = text(ZP5_ITEMS);
            let items: Vec<&(&str, &str)> = ZP5_ITEM_DEFAULTS.iter().filter(|d| mode == "zp5" || !ZE_NO_ITEMS.contains(&d.0)).collect();
            let known: Vec<&str> = ZP5_ITEM_DEFAULTS.iter().map(|d| d.0).collect();
            let mut rows: Vec<Row> = items.iter().map(|d| amx_row(ZP5_ITEMS, d.0, COST_COLS, t, &[d.1])).collect();
            rows.extend(other_sections(t, &known).iter().map(|s| amx_row(ZP5_ITEMS, s, COST_COLS, t, &[])));
            out.push(Table { id: "zp5_items", cols: COST_COLS, rows });
        }
        "zombie" => {
            let t = text(ZP4_ZOMBIES);
            // (once each: a file ZP 4.3 appended classes to again, before its Windows line ends were read right,
            // has them twice; ZP uses the first, as amx_get does)
            let mut seen: Vec<String> = Vec::new();
            let rows = amx_sections(t)
                .iter()
                .filter(|(s, _)| !seen.contains(s) && {
                    seen.push(s.clone());
                    true
                })
                .map(|(s, _)| {
                    let d: Vec<String> = ZP4_ZOMBIE_COLS.iter().map(|c| amx_get(ZP4_ZOMBIES_SHIPPED, s, c.key).unwrap_or_default()).collect();
                    let d: Vec<&str> = d.iter().map(String::as_str).filter(|v| !v.is_empty()).collect();
                    let none: &[&str] = &[];
                    amx_row(ZP4_ZOMBIES, s, ZP4_ZOMBIE_COLS, t, if d.len() == ZP4_ZOMBIE_COLS.len() { &d[..] } else { none })
                })
                .collect();
            out.push(Table { id: "zp4_zombies", cols: ZP4_ZOMBIE_COLS, rows });
            let t = text(ZP4_SETTINGS);
            let mut rows = Vec::new();
            const HARD: &str = "Hard Coded Items Costs";
            for (k, _) in amx_sections(t).into_iter().find(|(s, _)| s == HARD).map(|s| s.1).unwrap_or_default() {
                let loc = Loc::Key { file: ZP4_SETTINGS, section: HARD.into(), key: k.clone() };
                let value = loc_get(t, &loc).unwrap_or_default();
                let default = loc_get(ZP4_SETTINGS_SHIPPED, &loc);
                rows.push(Row { id: k.clone(), label: title_case(&k), cells: vec![Some(Cell { loc, value, default })] });
            }
            const WEAPONS: &str = "Extra Items: Weapons and their costs";
            let names = amx_get(t, WEAPONS, "NAMES").map(|v| list_items(&v)).unwrap_or_default();
            let shipped = amx_get(ZP4_SETTINGS_SHIPPED, WEAPONS, "NAMES").map(|v| list_items(&v)).unwrap_or_default();
            for (i, n) in names.iter().enumerate() {
                let loc = Loc::List { file: ZP4_SETTINGS, section: WEAPONS, key: "COSTS", idx: i };
                let Some(value) = loc_get(t, &loc) else { continue };
                // (the shipped cost when it's still the shipped weapon at that place)
                let default = (shipped.get(i) == Some(n)).then(|| loc_get(ZP4_SETTINGS_SHIPPED, &loc)).flatten();
                rows.push(Row { id: format!("weapon:{i}"), label: n.clone(), cells: vec![Some(Cell { loc, value, default })] });
            }
            out.push(Table { id: "zp4_items", cols: COST_COLS, rows });
        }
        "csdm" | "csdm_ffa" => out.push(Table { id: "dm_guns", cols: ON_COLS, rows: shipped_rows(DM_GUNS, DM_GUNS_SHIPPED, ON_COLS, text(DM_GUNS)) }),
        "laststand" => out.push(Table { id: "lst_shop", cols: SHOP_COLS, rows: shipped_rows(LST_SHOP, LST_SHOP_SHIPPED, SHOP_COLS, text(LST_SHOP)) }),
        "war3" => out.push(Table { id: "wc3_items", cols: PRICE_COLS, rows: shipped_rows(WC3_ITEMS, WC3_ITEMS_SHIPPED, PRICE_COLS, text(WC3_ITEMS)) }),
        "shero" => {
            let t = text(SH_CONFIG);
            let heroes: Vec<String> = t
                .lines()
                .map(str::trim)
                .filter(|l| !l.starts_with("//"))
                .filter_map(|l| l.split_whitespace().next()?.strip_suffix("_level").map(String::from))
                .filter(|h| !h.is_empty() && h != "sh")
                .collect();
            let rows = heroes
                .iter()
                .map(|h| Row {
                    id: h.clone(),
                    label: hero_name(h),
                    cells: SH_COLS
                        .iter()
                        .map(|c| {
                            let loc = Loc::Cvar { file: SH_CONFIG, cvar: format!("{h}_{}", c.key) };
                            let value = loc_get(t, &loc)?;
                            Some(Cell { default: loc_get(SH_SHIPPED, &loc), loc, value })
                        })
                        .collect(),
                })
                .collect();
            out.push(Table { id: "sh_heroes", cols: SH_COLS, rows });
        }
        _ => {}
    }
    out
}

/// The rows of a file Loner-Strike ships (its [section]s in order, each labelled by the "; name" comment above it),
/// the values from the game's copy and the defaults from the shipped one
fn shipped_rows(file: &'static str, shipped: &str, cols: &[Col], text: &str) -> Vec<Row> {
    let mut label = String::new();
    let mut out = Vec::new();
    for l in shipped.lines().map(str::trim) {
        if let Some(c) = l.strip_prefix(';') {
            label = c.trim().to_string();
        } else if let Some(s) = l.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            let d: Vec<String> = cols.iter().map(|c| amx_get(shipped, s, c.key).unwrap_or_default()).collect();
            let d: Vec<&str> = d.iter().map(String::as_str).collect();
            let mut r = amx_row(file, s, cols, if text.is_empty() { shipped } else { text }, &d);
            r.label = if label.is_empty() { s.to_string() } else { label.clone() };
            out.push(r);
            label.clear();
        }
    }
    out
}

/// The files Loner-Strike ships (the rest ZP writes itself on its first run)
fn shipped_of(file: &str) -> Option<&'static str> {
    [(ZP4_ZOMBIES, ZP4_ZOMBIES_SHIPPED), (ZP4_SETTINGS, ZP4_SETTINGS_SHIPPED), (SH_CONFIG, SH_SHIPPED), (DM_GUNS, DM_GUNS_SHIPPED), (LST_SHOP, LST_SHOP_SHIPPED), (WC3_ITEMS, WC3_ITEMS_SHIPPED)]
        .into_iter()
        .find(|(f, _)| *f == file)
        .map(|(_, t)| t)
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let w = w.to_lowercase();
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// A hero's name from its cvars' prefix (shconfig.cfg: batman_, nightc_, wolv_...)
fn hero_name(prefix: &str) -> String {
    let known = [
        ("captaina", "Captain America"),
        ("blackpanther", "Black Panther"),
        ("nightc", "Nightcrawler"),
        ("wolv", "Wolverine"),
        ("ironman", "Iron Man"),
        ("htorch", "Human Torch"),
        ("invisman", "Invisible Man"),
        ("masterchief", "Master Chief"),
        ("greenlantern", "Green Lantern"),
        ("darth", "Darth Maul"),
        ("subzero", "Sub-Zero"),
        ("jugger", "Juggernaut"),
        ("spiderman", "Spider-Man"),
        ("daredevil", "Daredevil"),
        ("bomberman", "Bomberman"),
        ("thing", "The Thing"),
    ];
    let p = prefix.to_lowercase();
    known.iter().find(|(k, _)| *k == p).map(|(_, n)| n.to_string()).unwrap_or_else(|| title_case(&p))
}

fn table_json(t: &Table) -> Value {
    json!({
        "id": t.id,
        "cols": t.cols.iter().map(|c| json!({"key": c.key, "kind": match c.num { Num::Int => "int", Num::Float => "float", Num::Bool => "bool" }, "min": c.min, "max": c.max})).collect::<Vec<_>>(),
        "rows": t.rows.iter().map(|r| json!({
            "id": r.id,
            "label": r.label,
            "values": r.cells.iter().zip(t.cols).filter_map(|(c, col)| c.as_ref().map(|c| (col.key.to_string(), json!(c.value)))).collect::<serde_json::Map<_, _>>(),
            "defaults": r.cells.iter().zip(t.cols).filter_map(|(c, col)| c.as_ref().and_then(|c| c.default.as_ref()).map(|d| (col.key.to_string(), json!(d)))).collect::<serde_json::Map<_, _>>(),
        })).collect::<Vec<_>>(),
    })
}

// ---- loot (Battle Royale) ------------------------------------------------------------------

/// [table] -> its "item weight tier" lines
fn loot_tables(text: &str) -> Vec<(String, Vec<(String, u32, u32)>)> {
    let mut out: Vec<(String, Vec<(String, u32, u32)>)> = Vec::new();
    for l in text.lines().map(str::trim) {
        if l.is_empty() || l.starts_with(';') || l.starts_with("//") {
            continue;
        }
        if let Some(n) = l.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            out.push((n.trim().to_string(), Vec::new()));
            continue;
        }
        let w: Vec<&str> = l.split_whitespace().collect();
        if let (Some(last), Some(item)) = (out.last_mut(), w.first()) {
            let weight = w.get(1).and_then(|v| v.parse().ok()).unwrap_or(1);
            let tier = w.get(2).and_then(|v| v.parse().ok()).unwrap_or(1);
            last.1.push((item.to_string(), weight, tier));
        }
    }
    out
}

/// The tables one after the other, a later file's table replacing an earlier one's (gm_components load_loot)
fn merge_loot(files: &[&str]) -> Vec<(String, Vec<(String, u32, u32)>)> {
    let mut out: Vec<(String, Vec<(String, u32, u32)>)> = Vec::new();
    for f in files {
        for (n, items) in loot_tables(f) {
            match out.iter_mut().find(|(m, _)| *m == n) {
                Some(t) => t.1 = items,
                None => out.push((n, items)),
            }
        }
    }
    out
}

fn loot_item_ok(item: &str) -> bool {
    !item.is_empty() && item.len() <= 23 && item.chars().all(|c| c.is_ascii_alphanumeric() || "_:-.".contains(c))
}

fn loot_text(tables: &[(String, Vec<(String, u32, u32)>)]) -> String {
    let mut s = String::from("; Battle Royale's loot tables changed on the Rules page (Loner-Strike): each one replaces the table\n; of that name in loot.ini and configs/gamemodes/br.loot.ini. \"item  weight  tier\"\n");
    for (n, items) in tables {
        s.push_str(&format!("\n[{n}]\n"));
        for (i, w, t) in items {
            s.push_str(&format!("{i:<14}{w:>3}  {t}\n"));
        }
    }
    s
}

// ---- reading and writing a game's files ------------------------------------------------------

// A server on a Linux machine (STAB H1, M2): its files are read as the server has them (ZP writes
// its own on its first run there), held to the server's folder (remote::read_in: never through a
// link out of it); and every change is written on the machine the way every other writer there
// writes (remote::write_in: in the game's limits, folders made, written whole or not at all, never
// through a link out of the folder) and into this computer's copy of the server too
// (remote::put_game_file), tables.ini included. The copy here is the one source of truth for what
// the host changed: before every start (servers.rs, here and on a machine) and after an update
// goes into the copy (setup_api put_in), before_start writes those changes into the copy's files
// again, and what it changed goes up with the sync. So an update that lays the shipped
// zombieplague.ini or shconfig.cfg into the copy, and the upload after it, never undo them.

fn read(g: &crate::game::Game, rel: &str) -> Result<Option<String>, String> {
    if let Some((r, dir)) = &g.remote {
        return crate::remote::read_in(r, &format!("{dir}/{rel}")).map(|b| b.map(|b| crate::rcon::latin1(&b)));
    }
    let p = g.dir.join(rel);
    Ok(p.is_file().then(|| crate::sys::read_latin1(&p).unwrap_or_default()))
}

fn write(g: &crate::game::Game, rel: &str, text: &str) -> Result<(), String> {
    if g.remote.is_some() {
        return crate::remote::put_game_file(g, rel, &crate::sys::latin1_bytes(text));
    }
    let p = g.dir.join(rel);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    crate::sys::write_latin1_atomic(&p, text).map_err(|e| e.to_string())
}

const DATA: &str = "addons/amxmodx/data/gamemodes";

/// tables.ini: the changes kept, one a line (a later one for the same place wins)
fn kept_lines(text: &str) -> Vec<[String; 4]> {
    text.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            (p.len() == 4 && !l.starts_with(';')).then(|| [p[0].to_string(), p[1].to_string(), p[2].to_string(), p[3].to_string()])
        })
        .collect()
}

fn loc_line(loc: &Loc) -> (String, String) {
    match loc {
        Loc::Key { section, key, .. } => (section.clone(), key.clone()),
        Loc::List { section, key, idx, .. } => (section.to_string(), format!("{key}#{idx}")),
        Loc::Cvar { cvar, .. } => (String::new(), cvar.clone()),
    }
}

/// A kept line back to where it goes (only the files these tables know)
fn loc_of(file: &str, section: &str, key: &str) -> Option<Loc> {
    let file: &'static str = [ZP5_ZOMBIES, ZP5_HUMANS, ZP5_ITEMS, ZP4_ZOMBIES, ZP4_SETTINGS, SH_CONFIG, DM_GUNS, LST_SHOP, WC3_ITEMS].into_iter().find(|f| *f == file)?;
    if file == SH_CONFIG {
        return Some(Loc::Cvar { file, cvar: key.to_string() });
    }
    if let Some((k, i)) = key.split_once('#') {
        return (file == ZP4_SETTINGS && k == "COSTS" && section == "Extra Items: Weapons and their costs").then(|| Loc::List { file, section: "Extra Items: Weapons and their costs", key: "COSTS", idx: i.parse().unwrap_or(usize::MAX) });
    }
    Some(Loc::Key { file, section: section.to_string(), key: key.to_string() })
}

/// Before Play or a server's start (on this computer, or the copy here of one on a Linux machine),
/// and after an update goes into a server's copy: the tables' changes back in their files (an
/// update puts the shipped zombieplague.ini or shconfig.cfg back). Whether it changed a file (a
/// server on a machine then gets them with a sync). Never stops the start.
pub fn before_start(game_dir: &Path) -> bool {
    let Ok(kept) = std::fs::read_to_string(game_dir.join(DATA).join(KEPT)) else { return false };
    let mut wrote = false;
    let mut by_file: BTreeMap<&'static str, Vec<(Loc, String)>> = BTreeMap::new();
    for [f, s, k, v] in kept_lines(&kept) {
        if let Some(loc) = loc_of(&f, &s, &k) {
            by_file.entry(file_of(&loc)).or_default().push((loc, v));
        }
    }
    for (rel, changes) in by_file {
        let p = game_dir.join(rel);
        let Ok(text) = crate::sys::read_latin1(&p) else { continue };
        let mut new = text.clone();
        for (loc, v) in &changes {
            if loc_get(&new, loc).as_deref() != Some(v.as_str()) {
                new = loc_set(&new, loc, v);
            }
        }
        if new != text {
            match crate::sys::write_latin1_atomic(&p, &new) {
                Ok(()) => wrote = true,
                Err(e) => crate::diagnostics::log_error("mode tables", &format!("{rel}: {e}")),
            }
        }
    }
    wrote
}

// ---- routes ---------------------------------------------------------------------------------

#[derive(Deserialize)]
struct GetQuery {
    mode: String,
}

fn loot_mode(mode: &str) -> Option<&'static str> {
    matches!(mode, "br" | "br_duo" | "br_squads").then_some("br")
}

fn loot_json(g: &crate::game::Game, key: &str) -> Result<Value, String> {
    let cfg = read(g, "addons/amxmodx/configs/gamemodes/loot.ini")?.unwrap_or_else(|| LOOT_SHIPPED.into());
    let own = read(g, &format!("addons/amxmodx/configs/gamemodes/{key}.loot.ini"))?.unwrap_or_else(|| BR_LOOT_SHIPPED.into());
    let changed = read(g, &format!("{DATA}/{key}.loot.ini"))?.unwrap_or_default();
    let shipped = merge_loot(&[&cfg, &own]);
    let changed_names: Vec<String> = loot_tables(&changed).into_iter().map(|t| t.0).collect();
    let all = merge_loot(&[&cfg, &own, &changed]);
    let items = |v: &[(String, u32, u32)]| v.iter().map(|(i, w, t)| json!({"item": i, "weight": w, "tier": t})).collect::<Vec<_>>();
    Ok(json!(all
        .iter()
        .map(|(n, v)| json!({"name": n, "items": items(&v[..]), "changed": changed_names.contains(n), "shipped": shipped.iter().find(|(m, _)| m == n).map(|(_, s)| items(&s[..]))}))
        .collect::<Vec<_>>()))
}

async fn api_get(State(st): State<Shared>, Query(q): Query<GetQuery>) -> Json<Value> {
    let Some(g) = st.game() else { return Json(json!({"error": crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en()})) };
    let v = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        if !crate::maps::safe_arg(&q.mode) {
            return Err(crate::i18n::Msg::new("modetables.isntMode", "That isn't a mode.").en().into());
        }
        let mut files = Files::new();
        for f in files_for(&q.mode) {
            if let Some(t) = read(&g, f)? {
                files.insert(f, t);
            }
        }
        let mut v = json!({"mode": q.mode, "tables": tables(&q.mode, &files).iter().map(table_json).collect::<Vec<_>>()});
        if let Some(key) = loot_mode(&q.mode) {
            v["loot"] = loot_json(&g, key)?;
        }
        Ok(v)
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|r| r);
    Json(v.unwrap_or_else(|e| json!({"error": e})))
}

#[derive(Deserialize)]
struct RowEdit {
    id: String,
    values: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct SetReq {
    mode: String,
    table: String,
    #[serde(default)]
    rows: Vec<RowEdit>,
    /// loot: the table's name and its items (None: back to the shipped table)
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    items: Option<Vec<LootItem>>,
}

#[derive(Deserialize)]
struct LootItem {
    item: String,
    weight: u32,
    tier: u32,
}

fn save(g: &crate::game::Game, req: SetReq) -> Result<usize, String> {
    let _held = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if req.table == "loot" {
        let key = loot_mode(&req.mode).ok_or_else(|| crate::i18n::Msg::new("modetables.modeHasNoLoot", "That mode has no loot tables.").en())?;
        let name = req.name.as_deref().filter(|n| !n.is_empty() && n.len() <= 31 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).ok_or_else(|| crate::i18n::Msg::new("modetables.isntLootTable", "That isn't a loot table.").en())?;
        let rel = format!("{DATA}/{key}.loot.ini");
        let mut tables = loot_tables(&read(g, &rel)?.unwrap_or_default());
        tables.retain(|(n, _)| n != name);
        if let Some(items) = req.items {
            if items.is_empty() || items.len() > 64 {
                return Err(crate::i18n::Msg::new("modetables.lootTableNeedsItems", "A loot table needs 1 to 64 items.").en().into());
            }
            let mut out = Vec::new();
            for i in items {
                if !loot_item_ok(&i.item) {
                    return Err(crate::i18n::Msg::new("modetables.notLootItem", "\"{{item}}\" isn't an item a loot table can give.").arg("item", &i.item).en());
                }
                if !(1..=1000).contains(&i.weight) || !(1..=5).contains(&i.tier) {
                    return Err(crate::i18n::Msg::new("modetables.weightTier", "{{item}}: a weight from 1 to 1000 and a tier from 1 to 5.").arg("item", &i.item).en());
                }
                out.push((i.item, i.weight, i.tier));
            }
            tables.push((name.to_string(), out));
        }
        write(g, &rel, &loot_text(&tables))?;
        return Ok(1);
    }
    let mut files = Files::new();
    for f in files_for(&req.mode) {
        if let Some(t) = read(g, f)? {
            files.insert(f, t);
        }
    }
    let all = tables(&req.mode, &files);
    let table = all.iter().find(|t| t.id == req.table).ok_or_else(|| crate::i18n::Msg::new("modetables.tableIsntOneModes", "That table isn't one of this mode's.").en())?;
    let mut changes: Vec<(Loc, String)> = Vec::new();
    for e in &req.rows {
        let row = table.rows.iter().find(|r| r.id == e.id).ok_or_else(|| crate::i18n::Msg::new("modetables.notInTable", "\"{{row}}\" isn't in that table.").arg("row", &e.id).en())?;
        for (k, v) in &e.values {
            let (i, c) = table.cols.iter().enumerate().find(|(_, c)| c.key == k).ok_or_else(|| crate::i18n::Msg::new("modetables.notColumn", "\"{{column}}\" isn't one of its columns.").arg("column", k).en())?;
            let Some(Some(cell)) = row.cells.get(i) else { continue };
            let num = |x: f64| if c.num == Num::Float { format!("{x}") } else { format!("{}", x as i64) };
            let v = tidy(c, v).ok_or_else(|| crate::i18n::Msg::new("modetables.numberRange", "{{row}} ({{column}}): type a number from {{min}} to {{max}}.").arg("row", &row.label).arg("column", c.key.to_lowercase()).arg("min", num(c.min)).arg("max", num(c.max)).en())?;
            if v != cell.value {
                changes.push((cell.loc.clone(), v));
            }
        }
    }
    let mut by_file: BTreeMap<&'static str, String> = BTreeMap::new();
    for (loc, v) in &changes {
        let f = file_of(loc);
        // (a file not in the game yet: what Loner-Strike ships, then the change)
        let text = by_file.entry(f).or_insert_with(|| files.get(f).cloned().or_else(|| shipped_of(f).map(String::from)).unwrap_or_default());
        *text = loc_set(text, loc, v);
    }
    for (f, text) in &by_file {
        if files.get(f) != Some(text) {
            write(g, f, text)?;
        }
    }
    // kept for before_start (after an update): the later line for a place wins, so it's rewritten whole
    let kept_rel = format!("{DATA}/{KEPT}");
    let mut kept = kept_lines(&read(g, &kept_rel)?.unwrap_or_default());
    for (loc, v) in &changes {
        let (s, k) = loc_line(loc);
        let f = file_of(loc).to_string();
        kept.retain(|l| !(l[0] == f && l[1] == s && l[2] == k));
        kept.push([f, s, k, v.clone()]);
    }
    let mut text = String::from("; The Rules page's tables (Loner-Strike): put back into these files before each start\n");
    for l in &kept {
        text.push_str(&l.join("\t"));
        text.push('\n');
    }
    write(g, &kept_rel, &text)?;
    Ok(changes.len())
}

async fn api_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SetReq>) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(g) = st.game() else { return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en()}))) };
    if !crate::maps::safe_arg(&req.mode) {
        return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("modetables.isntMode", "That isn't a mode.").en()})));
    }
    let r = tokio::task::spawn_blocking(move || save(&g, req)).await.unwrap_or_else(|e| Err(e.to_string()));
    match r {
        Ok(n) => (StatusCode::OK, Json(json!({"ok": true, "changed": n}))),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/app/mode-tables", get(api_get).post(api_set))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amx_ini_edits_keep_the_rest() {
        let t = "; head\r\n[Classic Zombie]\r\nNAME = Classic Zombie\r\nHEALTH = 1800\r\nSPEED = 190\r\n\r\n[Raptor Zombie]\r\nHEALTH = 900\r\n";
        let n = amx_set(t, "Classic Zombie", "HEALTH", "2500");
        assert!(n.contains("HEALTH = 2500\r\nSPEED = 190") && n.contains("[Raptor Zombie]\r\nHEALTH = 900\r\n"), "{n}");
        assert_eq!(amx_get(&n, "Raptor Zombie", "health").as_deref(), Some("900"));
        // a key the section doesn't have, a section the file doesn't have (ZP fills in the rest on its next run)
        let n = amx_set(&n, "Classic Zombie", "GRAVITY", "0.8");
        assert!(n.contains("SPEED = 190\r\nGRAVITY = 0.8\r\n\r\n[Raptor"), "{n}");
        let n = amx_set("", "Antidote", "COST", "20");
        assert_eq!(amx_get(&n, "Antidote", "COST").as_deref(), Some("20"));
        let l = "[Extra Items: Weapons and their costs]\nNAMES = A , B , C\nCOSTS = 6 , 6 , 8\n";
        let n = list_set(l, "Extra Items: Weapons and their costs", "COSTS", 1, "9");
        assert!(n.contains("COSTS = 6 , 9 , 8\n"), "{n}");
    }

    #[test]
    fn cfg_edits_and_numbers() {
        let t = "// batman\nbatman_level 0\nbatman_health 125\n";
        assert_eq!(cfg_get(t, "batman_health").as_deref(), Some("125"));
        assert_eq!(cfg_set(t, "batman_health", "200"), "// batman\nbatman_level 0\nbatman_health 200\n");
        let c = col("X", Num::Float, 0.1, 3.0);
        assert_eq!((tidy(&c, "0.8").as_deref(), tidy(&c, "1").as_deref(), tidy(&c, "9"), tidy(&c, "x"), tidy(&c, "")), (Some("0.8"), Some("1.0"), None, None, None));
        assert_eq!(tidy(&col("H", Num::Int, 1.0, 100000.0), "2500.4").as_deref(), Some("2500"));
    }

    #[test]
    fn the_shipped_files_make_tables() {
        let mut f = Files::new();
        f.insert(ZP4_ZOMBIES, ZP4_ZOMBIES_SHIPPED.into());
        f.insert(ZP4_SETTINGS, ZP4_SETTINGS_SHIPPED.into());
        let t = tables("zombie", &f);
        let z = &t[0];
        assert_eq!((z.id, z.rows[0].label.as_str(), z.rows[0].cells[0].as_ref().map(|c| c.value.as_str())), ("zp4_zombies", "Classic Zombie", Some("1800")));
        let items = &t[1];
        assert!(items.rows.iter().any(|r| r.id == "ANTIDOTE") && items.rows.iter().any(|r| r.label == "AWP Magnum Sniper"), "the hard-coded costs and the weapons' list");
        let mut f = Files::new();
        f.insert(SH_CONFIG, SH_SHIPPED.into());
        let h = &tables("shero", &f)[0];
        let bat = h.rows.iter().find(|r| r.id == "batman").expect("batman");
        assert_eq!(bat.cells[1].as_ref().map(|c| c.value.as_str()), Some("125"));
        assert!(h.rows.len() >= 40 && h.rows.iter().any(|r| r.label == "Wolverine"));
        // zp5 before its first run: ZP's own numbers, the file written on the first change
        let t = tables("zp5", &Files::new());
        assert_eq!(t.iter().map(|t| t.id).collect::<Vec<_>>(), ["zp5_zombies", "zp5_humans", "zp5_items"]);
        assert_eq!(t[0].rows[1].cells[0].as_ref().map(|c| c.value.as_str()), Some("900"));
        assert!(!tables("ze", &Files::new())[0].rows.iter().any(|r| r.id == "Antidote"), "ZE has no antidote");
        let loot = merge_loot(&[LOOT_SHIPPED, BR_LOOT_SHIPPED]);
        assert!(loot.iter().any(|(n, v)| n == "default" && v.iter().any(|i| i.0 == "vest1")), "br.loot.ini's default replaces loot.ini's");
    }

    #[test]
    fn kept_changes_come_back_after_an_update() {
        let dir = std::env::temp_dir().join(format!("ls-modetables-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(DATA)).unwrap();
        std::fs::create_dir_all(dir.join("addons/amxmodx/configs/shero")).unwrap();
        std::fs::write(dir.join(SH_CONFIG), "batman_level 0\nbatman_health 125\n").unwrap();
        std::fs::write(dir.join(DATA).join(KEPT), format!("; x\n{SH_CONFIG}\t\tbatman_health\t300\nnot\ta line\n")).unwrap();
        before_start(&dir);
        assert_eq!(std::fs::read_to_string(dir.join(SH_CONFIG)).unwrap(), "batman_level 0\nbatman_health 300\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A server on a Linux machine, its copy here with the shipped shconfig.cfg, the machine stood in for
    /// (remote::stand_in) with it too and ZP 5's own zp_zombieclasses.ini (ZP wrote it on its first run
    /// there, in a folder the copy here doesn't have)
    fn linux_server(root: &Path) -> (crate::game::Game, String, crate::remote::stand_in::Guard) {
        let mut g = crate::game::Game::with_app_dir(&root.join("srv"), "cstrike", &root.join("app"));
        let there = "loner-strike/servers/t/cstrike".to_string();
        g.remote = Some((crate::remote::RemoteInfo { host: "192.0.2.1".into(), user: "ls".into(), key: root.join("key"), ssh_port: 22, host_key: None }, there.clone()));
        std::fs::create_dir_all(g.dir.join("addons/amxmodx/configs/shero")).unwrap();
        std::fs::write(g.dir.join(SH_CONFIG), SH_SHIPPED).unwrap();
        let zp5 = "[Classic Zombie]\nNAME = Classic Zombie\nHEALTH = 1800\n";
        let (sh_there, zp_there) = (format!("{there}/{SH_CONFIG}"), format!("{there}/{ZP5_ZOMBIES}"));
        let m = crate::remote::stand_in::machine(&[(sh_there.as_str(), SH_SHIPPED.as_bytes()), (zp_there.as_str(), zp5.as_bytes())]);
        (g, there, m)
    }

    /// The edits linux_server's tests make: a hero, a ZP 5 class, a loot table
    fn edit_linux_server(g: &crate::game::Game) {
        let edit = |mode: &str, table: &str, id: &str, k: &str, v: &str| {
            let req: SetReq = serde_json::from_value(json!({"mode": mode, "table": table, "rows": [{"id": id, "values": {k: v}}]})).unwrap();
            save(g, req)
        };
        assert_eq!(edit("shero", "sh_heroes", "batman", "health", "200"), Ok(1));
        assert_eq!(edit("zp5", "zp5_zombies", "Classic Zombie", "HEALTH", "2500"), Ok(1));
        let req: SetReq = serde_json::from_value(json!({"mode": "br", "table": "loot", "name": "default", "items": [{"item": "vest1", "weight": 5, "tier": 1}]})).unwrap();
        assert_eq!(save(g, req), Ok(1));
    }

    /// STAB H1: a Linux server's tables are read and written held to its folder: every write through
    /// the fenced writer (remote::write_in: the game's limits, folders made, whole or not at all,
    /// never through a link out of the folder), never plain SFTP
    #[test]
    fn a_linux_servers_tables_go_through_the_fence() {
        use crate::remote::stand_in;
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "modetables-fence-").unwrap();
        let (g, there, m) = linux_server(&root);
        edit_linux_server(&g);
        let writes = stand_in::with(|m| m.writes.clone());
        assert!(!writes.is_empty() && writes.iter().all(|(how, _)| *how == "write_in"), "every write fenced: {writes:?}");
        let on_machine = |rel: &str| stand_in::with(|m| m.files.get(&format!("{there}/{rel}")).map(|b| crate::rcon::latin1(b)));
        assert_eq!(on_machine(SH_CONFIG).as_deref().and_then(|t| cfg_get(t, "batman_health")).as_deref(), Some("200"));
        assert_eq!(on_machine(ZP5_ZOMBIES).as_deref().and_then(|t| amx_get(t, "Classic Zombie", "HEALTH")).as_deref(), Some("2500"));
        assert!(on_machine(&format!("{DATA}/{KEPT}")).is_some_and(|t| t.contains("batman_health\t200")));
        drop(m);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// STAB M2: every change on a Linux server is in this computer's copy too, tables.ini with it (the
    /// one source of truth), so an app update laying the shipped file into the copy, then the start
    /// (before_start on the copy: what the sync then sends up), keep the host's change
    #[test]
    fn a_linux_servers_table_changes_stay_in_the_copy() {
        use crate::remote::stand_in;
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "modetables-copy-").unwrap();
        let (g, there, m) = linux_server(&root);
        edit_linux_server(&g);
        // the copy here: the same files as the machine, tables.ini and the loot table too (folders made)
        let rels = [SH_CONFIG.to_string(), ZP5_ZOMBIES.to_string(), format!("{DATA}/{KEPT}"), format!("{DATA}/br.loot.ini")];
        for rel in &rels {
            let (a, b) = (std::fs::read(g.dir.join(rel)).ok(), stand_in::with(|m| m.files.get(&format!("{there}/{rel}")).cloned()));
            assert!(a.is_some() && a == b, "{rel}: here {:?}, there {:?}", a.map(|b| crate::rcon::latin1(&b)), b.map(|b| crate::rcon::latin1(&b)));
        }
        let here = |rel: &str| std::fs::read(g.dir.join(rel)).ok().map(|b| crate::rcon::latin1(&b));
        // an app update lays the shipped shconfig.cfg into the copy: the start (or the update's own
        // put_in) writes the change back before anything goes up, and says so (the sync follows)
        std::fs::write(g.dir.join(SH_CONFIG), SH_SHIPPED).unwrap();
        assert!(before_start(&g.dir), "the change back in the copy");
        assert_eq!(here(SH_CONFIG).as_deref().and_then(|t| cfg_get(t, "batman_health")).as_deref(), Some("200"));
        assert!(!before_start(&g.dir), "nothing more to do");
        drop(m);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The routes as the Rules page calls them, on the files Loner-Strike ships: each table edited, the
    /// file changed in that one place (comments and other sections kept), bad numbers refused, and back
    /// to the defaults leaves the file as it was. LS_MT_OUT=<dir>: the edited files are copied there too
    /// (the bench's in-game check).
    #[tokio::test]
    async fn tables_through_the_routes() {
        use crate::server::{self, AppState, Listener};
        use axum::body::Body;
        use axum::http::Request;
        use std::sync::{Arc, Mutex, OnceLock, RwLock};
        use tower::ServiceExt;
        const HOST: &str = "127.0.0.1:8027";
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "modetables-").unwrap();
        let (hl, app) = (root.join("Half-Life"), root.join("app"));
        let dir = hl.join("cstrike");
        let shipped: [(&str, &str); 8] = [
            (DM_GUNS, DM_GUNS_SHIPPED),
            (LST_SHOP, LST_SHOP_SHIPPED),
            (WC3_ITEMS, WC3_ITEMS_SHIPPED),
            (ZP4_ZOMBIES, ZP4_ZOMBIES_SHIPPED),
            (ZP4_SETTINGS, ZP4_SETTINGS_SHIPPED),
            (SH_CONFIG, SH_SHIPPED),
            ("addons/amxmodx/configs/gamemodes/loot.ini", LOOT_SHIPPED),
            ("addons/amxmodx/configs/gamemodes/br.loot.ini", BR_LOOT_SHIPPED),
        ];
        for (rel, text) in shipped {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, text).unwrap();
        }
        std::fs::create_dir_all(dir.join("maps")).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        let game = crate::game::Game::with_app_dir(&hl, "cstrike", &app);
        let st: server::Shared = Arc::new(AppState {
            current: RwLock::new(Some(Arc::new(game))),
            hosts: RwLock::new(vec![HOST.into()]),
            lan_hosts: RwLock::new(vec![]),
            token: RwLock::new("testtoken0123456789".into()),
            app: OnceLock::new(),
            phone: Mutex::new(crate::app_api::Phone::default()),
        });
        let call = |method: &'static str, uri: String, body: Option<Value>| {
            let st = st.clone();
            async move {
                let b = Request::builder().method(method).uri(uri).header("host", HOST).header("x-panel", "1");
                let req = match body {
                    Some(v) => b.header("content-type", "application/json").body(Body::from(v.to_string())).unwrap(),
                    None => b.body(Body::empty()).unwrap(),
                };
                let res = server::router(st, Listener::Local).oneshot(req).await.unwrap();
                let bytes = axum::body::to_bytes(res.into_body(), 1 << 24).await.unwrap();
                serde_json::from_slice::<Value>(&bytes).unwrap()
            }
        };
        let post = |v: Value| call("POST", "/api/app/mode-tables".into(), Some(v));
        let file = |rel: &str| std::fs::read_to_string(dir.join(rel)).unwrap_or_default();
        let changed_lines = |a: &str, b: &str| a.lines().zip(b.lines()).filter(|(x, y)| x != y).count() + a.lines().count().abs_diff(b.lines().count());

        // zp5 before its first run: the tables from ZP's own numbers; the first change writes the file
        let v = call("GET", "/api/app/mode-tables?mode=zp5".into(), None).await;
        assert_eq!(v["tables"][0]["rows"][0]["values"]["HEALTH"], "1800", "{v}");
        let r = post(json!({"mode": "zp5", "table": "zp5_zombies", "rows": [{"id": "Classic Zombie", "values": {"HEALTH": "2500", "SPEED": "0.9"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        let r = post(json!({"mode": "zp5", "table": "zp5_items", "rows": [{"id": "Antidote", "values": {"COST": "3"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!((amx_get(&file(ZP5_ZOMBIES), "Classic Zombie", "HEALTH").as_deref(), amx_get(&file(ZP5_ITEMS), "Antidote", "COST").as_deref()), (Some("2500"), Some("3")));
        // bad numbers: refused, saying the range; nothing written
        let r = post(json!({"mode": "zp5", "table": "zp5_zombies", "rows": [{"id": "Raptor Zombie", "values": {"HEALTH": ""}}]})).await;
        assert!(r["error"].as_str().unwrap().contains("from 1 to 100000"), "{r}");
        let r = post(json!({"mode": "zp5", "table": "zp5_zombies", "rows": [{"id": "Raptor Zombie", "values": {"GRAVITY": "9"}}]})).await;
        assert!(r["error"].as_str().unwrap().contains("Raptor Zombie (gravity): type a number from 0.1 to 3"), "{r}");
        assert_eq!(amx_get(&file(ZP5_ZOMBIES), "Raptor Zombie", "GRAVITY"), None);

        // ZP 4.3: one line each, the rest of the shipped files as they were
        let r = post(json!({"mode": "zombie", "table": "zp4_zombies", "rows": [{"id": "Classic Zombie", "values": {"SPEED": "300"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(changed_lines(&file(ZP4_ZOMBIES), ZP4_ZOMBIES_SHIPPED), 1);
        assert!(file(ZP4_ZOMBIES).contains("SPEED = 300\r\n") && file(ZP4_ZOMBIES).starts_with("; ----"), "CRLF and the comments kept");
        let r = post(json!({"mode": "zombie", "table": "zp4_items", "rows": [{"id": "ANTIDOTE", "values": {"COST": "5"}}, {"id": "weapon:3", "values": {"COST": "9"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        let z = file(ZP4_SETTINGS);
        assert_eq!(changed_lines(&z, ZP4_SETTINGS_SHIPPED), 2);
        assert!(z.contains("ANTIDOTE = 5\r\n") && z.contains("COSTS = 6 , 6 , 6 , 9 , 10 , 12 , 12\r\n"), "{z}");

        // SuperHero: a hero's cvars in shconfig.cfg
        let r = post(json!({"mode": "shero", "table": "sh_heroes", "rows": [{"id": "batman", "values": {"health": "200", "level": "5"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(changed_lines(&file(SH_CONFIG), SH_SHIPPED), 2);
        assert_eq!((cfg_get(&file(SH_CONFIG), "batman_health").as_deref(), cfg_get(&file(SH_CONFIG), "batman_level").as_deref()), (Some("200"), Some("5")));

        // Battle Royale's loot: the host's table in the data folder; a bad weight refused
        let r = post(json!({"mode": "br_squads", "table": "loot", "name": "default", "items": [{"item": "deagle", "weight": 0, "tier": 1}]})).await;
        assert!(r["error"].as_str().unwrap().contains("weight from 1 to 1000"), "{r}");
        let r = post(json!({"mode": "br_squads", "table": "loot", "name": "default", "items": [{"item": "deagle", "weight": 10, "tier": 1}, {"item": "vest1", "weight": 5, "tier": 1}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        let v = call("GET", "/api/app/mode-tables?mode=br".into(), None).await;
        let d = v["loot"].as_array().unwrap().iter().find(|t| t["name"] == "default").unwrap().clone();
        assert_eq!((d["changed"].as_bool(), d["items"].as_array().map(|a| a.len())), (Some(true), Some(2)), "{d}");
        assert!(file(&format!("{DATA}/br.loot.ini")).contains("[default]\ndeagle"));

        // Deathmatch's guns, Last Stand's armory, Warcraft 3's prices: a value each, a bad one refused
        let r = post(json!({"mode": "csdm", "table": "dm_guns", "rows": [{"id": "awp", "values": {"ON": "0"}}, {"id": "glock18", "values": {"ON": "0"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        let r = post(json!({"mode": "csdm_ffa", "table": "dm_guns", "rows": [{"id": "m249", "values": {"ON": "2"}}]})).await;
        assert!(r["error"].as_str().unwrap().contains("from 0 to 1"), "{r}");
        let r = post(json!({"mode": "laststand", "table": "lst_shop", "rows": [{"id": "medkit", "values": {"PRICE": "250"}}, {"id": "turret", "values": {"ON": "0"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        let r = post(json!({"mode": "war3", "table": "wc3_items", "rows": [{"id": "boots", "values": {"COST": "1200"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        let r = post(json!({"mode": "war3", "table": "wc3_items", "rows": [{"id": "mole", "values": {"COST": "20000"}}]})).await;
        assert!(r["error"].as_str().unwrap().contains("from 0 to 16000"), "{r}");
        assert_eq!((changed_lines(&file(DM_GUNS), DM_GUNS_SHIPPED), changed_lines(&file(LST_SHOP), LST_SHOP_SHIPPED), changed_lines(&file(WC3_ITEMS), WC3_ITEMS_SHIPPED)), (2, 2, 1));
        assert_eq!((amx_get(&file(DM_GUNS), "awp", "ON").as_deref(), amx_get(&file(LST_SHOP), "medkit", "PRICE").as_deref(), amx_get(&file(WC3_ITEMS), "boots", "COST").as_deref()), (Some("0"), Some("250"), Some("1200")));
        let v = call("GET", "/api/app/mode-tables?mode=laststand".into(), None).await;
        let t = &v["tables"][0];
        assert_eq!((t["id"].as_str(), t["cols"][0]["kind"].as_str(), t["rows"][4]["label"].as_str()), (Some("lst_shop"), Some("bool"), Some("Medkit (+50 HP)")), "{t}");

        if let Some(out) = std::env::var_os("LS_MT_OUT") {
            let out = std::path::PathBuf::from(out);
            for rel in [ZP5_ZOMBIES, ZP5_ITEMS, ZP4_ZOMBIES, ZP4_SETTINGS, SH_CONFIG, DM_GUNS, LST_SHOP, WC3_ITEMS, &format!("{DATA}/br.loot.ini")] {
                let to = out.join(rel);
                std::fs::create_dir_all(to.parent().unwrap()).unwrap();
                std::fs::copy(dir.join(rel), to).unwrap();
            }
        }

        // kept for after an update: the shipped shconfig.cfg back, then a start puts the change back in
        std::fs::write(dir.join(SH_CONFIG), SH_SHIPPED).unwrap();
        before_start(&dir);
        assert_eq!(cfg_get(&file(SH_CONFIG), "batman_health").as_deref(), Some("200"));

        // back to the defaults (what the page's button sends): the shipped files again, byte for byte
        let r = post(json!({"mode": "zombie", "table": "zp4_zombies", "rows": [{"id": "Classic Zombie", "values": {"SPEED": "190"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        let r = post(json!({"mode": "zombie", "table": "zp4_items", "rows": [{"id": "ANTIDOTE", "values": {"COST": "15"}}, {"id": "weapon:3", "values": {"COST": "8"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        let r = post(json!({"mode": "shero", "table": "sh_heroes", "rows": [{"id": "batman", "values": {"health": "125", "level": "0"}}]})).await;
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!((file(ZP4_ZOMBIES) == ZP4_ZOMBIES_SHIPPED, file(ZP4_SETTINGS) == ZP4_SETTINGS_SHIPPED, file(SH_CONFIG) == SH_SHIPPED), (true, true, true));
        for (mode, table, rows) in [
            ("csdm", "dm_guns", json!([{"id": "awp", "values": {"ON": "1"}}, {"id": "glock18", "values": {"ON": "1"}}])),
            ("laststand", "lst_shop", json!([{"id": "medkit", "values": {"PRICE": "500"}}, {"id": "turret", "values": {"ON": "1"}}])),
            ("war3", "wc3_items", json!([{"id": "boots", "values": {"COST": "2500"}}])),
        ] {
            let r = post(json!({"mode": mode, "table": table, "rows": rows})).await;
            assert_eq!(r["ok"], true, "{r}");
        }
        assert_eq!((file(DM_GUNS) == DM_GUNS_SHIPPED, file(LST_SHOP) == LST_SHOP_SHIPPED, file(WC3_ITEMS) == WC3_ITEMS_SHIPPED), (true, true, true));
        let r = post(json!({"mode": "br", "table": "loot", "name": "default", "items": null})).await;
        assert_eq!(r["ok"], true, "{r}");
        let v = call("GET", "/api/app/mode-tables?mode=br".into(), None).await;
        assert!(v["loot"].as_array().unwrap().iter().all(|t| t["changed"] == false), "{v}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

