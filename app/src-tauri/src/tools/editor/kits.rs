//! Mode map kits in the map editor (agent P5; the format is X's, docs/notes/X.md "Mode map kit
//! format", version 1). A kit says what a map needs for one game mode: markers (`ls_marker`
//! entities with `kind` = the marker id and `mode` = the mode id), the `ls_*` components it uses
//! and the creatures it spawns. The map says which modes it's made for in the worldspawn key
//! `ls_modes` (`uid:id` pairs separated by commas, the mode's permanent uid and its short id
//! for showing; old maps: plain ids separated by spaces; saved in the project and the .bsp, read by
//! Playtest and Publish).
//!   GET /api/tools/editor/kits   {folder, kits, bad, madeFor, needs}
//! The live checks list, for each mode the map is made for, what it still needs (warnings with
//! a `place` the page offers to place), and markers' keys of the wrong type.

use super::{blocking, Ed, NO_DOC};
use crate::editor::checks::{issue, Issue, Level};
use crate::editor::doc::{Entity, MapDocument};
use crate::server::Shared;
use axum::response::Response;
use axum::routing::get;
use axum::{Extension, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SCHEMA: &str = "loner-strike/mode-kit";
pub const VERSION: u32 = 1;
/// The worldspawn key that says which modes the map is made for.
pub const MODES_KEY: &str = "ls_modes";
const MAX_KITS: usize = 64;
const MAX_FILE: u64 = 256 * 1024;
const RESERVED: [&str; 14] = ["classname", "origin", "angles", "model", "targetname", "target", "mode", "kind", "order", "path", "size", "radius", "spawnflags", "angle"];
const ICONS: [&str; 10] = ["flag", "skull", "star", "crate", "door", "person", "arrow", "circle", "bolt", "heart"];
const SHAPES: [&str; 5] = ["diamond", "box", "sphere", "cylinder", "line"];

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Required {
    #[serde(default)]
    pub min: u32,
    #[serde(default)]
    pub max: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct KitKey {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub default: Value,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub help: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Draw {
    #[serde(default)]
    pub colour: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub shape: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Marker {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub description: String,
    /// point, area or path
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub required: Required,
    #[serde(default)]
    pub keys: Vec<KitKey>,
    #[serde(default)]
    pub draw: Draw,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Component {
    pub classname: String,
    #[serde(default)]
    pub min: u32,
    #[serde(default)]
    pub max: Option<u32>,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ModeInfo {
    pub id: String,
    /// the mode's permanent id (a UUID), the same when its short id or name change
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Kit {
    pub schema: String,
    pub version: u32,
    pub mode: ModeInfo,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub markers: Vec<Marker>,
    #[serde(default)]
    pub components: Vec<Component>,
    #[serde(default)]
    pub creatures: Vec<String>,
    #[serde(default)]
    pub map: Value,
    #[serde(default)]
    pub notes: String,
}

fn name_ok(s: &str, max: usize, first_letter: bool) -> bool {
    !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') && (!first_letter || s.as_bytes()[0].is_ascii_lowercase())
}

/// A UUID as text (any version; letters a-f in either case).
pub fn uid_ok(u: &str) -> bool {
    let parts: Vec<&str> = u.split('-').collect();
    parts.len() == 5 && parts.iter().zip([8, 4, 4, 4, 12]).all(|(p, n)| p.len() == n && p.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn plain(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(|c| c.is_control())
}

/// The kit, checked against the format; Err says what's wrong in plain words.
pub fn parse(text: &str) -> Result<Kit, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| crate::i18n::Msg::new("tools.editor.kits.itIsntValidJson", "It isn't valid JSON ({{reason}}).").arg("reason", &e).en())?;
    if v["schema"] != SCHEMA {
        return Err(crate::i18n::Msg::new("tools.editor.kits.itIsntAModeMap", "It isn't a mode map kit.").en().into());
    }
    // (no version: the 1.0 format; a newer one is refused whole: docs/notes/Compat.md)
    if v["version"].as_u64().unwrap_or(1) > VERSION as u64 {
        return Err(crate::compat::newer("map kit", v["app"].as_str()));
    }
    let k: Kit = serde_json::from_value(v).map_err(|e| crate::i18n::Msg::new("tools.editor.kits.itDoesntFollowTheKit", "It doesn't follow the kit format ({{reason}}).").arg("reason", &e).en())?;
    if !name_ok(&k.mode.id, 24, true) || k.mode.id.len() < 2 {
        return Err(crate::i18n::Msg::new("tools.editor.kits.modeIdIsntZ", "Its mode id isn't 2–24 of a-z, 0-9 and _ starting with a letter.").en().into());
    }
    if k.mode.uid.as_deref().is_some_and(|u| !uid_ok(u)) {
        return Err(crate::i18n::Msg::new("tools.editor.kits.itsModeUidIsntA", "Its mode uid isn't a UUID.").en().into());
    }
    if !plain(&k.mode.name, 40) || k.mode.name.trim().is_empty() || !plain(&k.mode.description, 60) || !plain(&k.notes, 600) {
        return Err(crate::i18n::Msg::new("tools.editor.kits.modeNameDescriptionNotes", "Its mode name, description or notes are too long.").en().into());
    }
    if k.markers.len() > 32 || k.components.len() > 32 || k.creatures.len() > 64 {
        return Err(crate::i18n::Msg::new("tools.editor.kits.itHasTooManyMarkers", "It has too many markers, components or creatures.").en().into());
    }
    let mut seen = Vec::new();
    for m in &k.markers {
        // (each problem one message with the marker's id in it)
        use crate::i18n::Msg;
        let id = m.id.as_str();
        if !name_ok(&m.id, 24, false) || seen.contains(&m.id) {
            return Err(Msg::new("tools.editor.kits.marker.badId", "Marker “{{id}}”: its id isn't 1–24 of a-z, 0-9 and _, or is used twice.").arg("id", id).en());
        }
        seen.push(m.id.clone());
        if !plain(&m.label, 30) || m.label.trim().is_empty() || !plain(&m.description, 200) {
            return Err(Msg::new("tools.editor.kits.marker.longLabel", "Marker “{{id}}”: its label or description is too long.").arg("id", id).en());
        }
        if !["point", "area", "path"].contains(&m.kind.as_str()) {
            return Err(Msg::new("tools.editor.kits.marker.badType", "Marker “{{id}}”: type must be point, area or path.").arg("id", id).en());
        }
        let r = &m.required;
        if r.min > 64 || r.max.is_some_and(|x| x == 0 || x > 64 || x < r.min) {
            return Err(Msg::new("tools.editor.kits.marker.badRange", "Marker “{{id}}”: required min/max are out of range.").arg("id", id).en());
        }
        if m.keys.len() > 8 {
            return Err(Msg::new("tools.editor.kits.marker.tooManyKeys", "Marker “{{id}}”: more than 8 keys.").arg("id", id).en());
        }
        for key in &m.keys {
            if !name_ok(&key.name, 24, false) || RESERVED.contains(&key.name.as_str()) {
                return Err(Msg::new("tools.editor.kits.marker.keyNotAllowed", "Marker “{{id}}”: the key “{{key}}” isn't allowed.").arg("id", id).arg("key", &key.name).en());
            }
            if !["number", "text", "bool", "choice"].contains(&key.kind.as_str()) || !plain(&key.help, 120) {
                return Err(Msg::new("tools.editor.kits.marker.keyBadType", "Marker “{{id}}”: the key “{{key}}” has an unknown type or a long help.").arg("id", id).arg("key", &key.name).en());
            }
            if key.kind == "choice" && (key.choices.is_empty() || key.choices.len() > 16 || key.choices.iter().any(|(v, l)| !name_ok(v, 24, false) || !plain(l, 40))) {
                return Err(Msg::new("tools.editor.kits.marker.keyBadChoices", "Marker “{{id}}”: the key “{{key}}” needs 1–16 choices with plain values.").arg("id", id).arg("key", &key.name).en());
            }
        }
        let d = &m.draw;
        if (!d.colour.is_empty() && !(d.colour.len() == 7 && d.colour.starts_with('#') && d.colour[1..].bytes().all(|b| b.is_ascii_hexdigit())))
            || (!d.icon.is_empty() && !ICONS.contains(&d.icon.as_str()))
            || (!d.shape.is_empty() && !SHAPES.contains(&d.shape.as_str()))
            || d.size.is_some_and(|s| s.iter().any(|x| !(1.0..=4096.0).contains(x)))
            || d.radius.is_some_and(|x| !(1.0..=4096.0).contains(&x))
        {
            return Err(Msg::new("tools.editor.kits.marker.badDraw", "Marker “{{id}}”: its draw settings (color, icon, shape, size) aren't valid.").arg("id", id).en());
        }
    }
    for c in &k.components {
        if !c.classname.starts_with("ls_") || !name_ok(&c.classname, 32, true) || c.min > 64 || c.max.is_some_and(|x| x == 0 || x > 64 || x < c.min) || !plain(&c.note, 120) {
            return Err(crate::i18n::Msg::new("tools.editor.kits.componentNotAnLsClassname", "Component “{{classname}}”: not an ls_ classname, or min/max out of range.").arg("classname", &c.classname).en());
        }
    }
    if k.creatures.iter().any(|c| !(1..=32).contains(&c.len()) || !c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')) {
        return Err(crate::i18n::Msg::new("tools.editor.kits.aCreatureNameIsntPlain", "A creature name isn't plain.").en().into());
    }
    Ok(k)
}

pub fn kits_dir() -> PathBuf {
    crate::sys::app_dir().join("kits")
}

/// Every installed kit (the newest file wins for a mode id), and the files that couldn't be used.
pub fn load(dir: &Path) -> (Vec<Kit>, Vec<Value>) {
    let mut kits: BTreeMap<String, Kit> = BTreeMap::new();
    let mut bad = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return (Vec::new(), bad) };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".kit.json")).collect();
    files.sort();
    for p in files.into_iter().take(MAX_KITS * 2) {
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let md = std::fs::symlink_metadata(&p);
        let r = match md {
            Ok(m) if m.is_file() && m.len() <= MAX_FILE => std::fs::read_to_string(&p).map_err(|_| crate::i18n::Msg::new("tools.editor.kits.itCouldntBeRead", "It couldn't be read.").en()).and_then(|t| parse(&t)),
            Ok(m) if m.is_file() => Err(crate::i18n::Msg::new("tools.editor.kits.tooBigKit", "It's too big for a kit.").en().into()),
            _ => Err(crate::i18n::Msg::new("tools.editor.kits.itIsntAPlainFile", "It isn't a plain file.").en().into()),
        };
        match r {
            Ok(k) if kits.len() < MAX_KITS || kits.contains_key(&kit_key(&k)) => {
                kits.insert(kit_key(&k), k);
            }
            Ok(_) => bad.push(json!({"file": name, "error": crate::i18n::Msg::new("tools.editor.kits.tooManyKits", "Too many kits.").en()})),
            Err(e) => bad.push(json!({"file": name, "error": e})),
        }
    }
    (kits.into_values().collect(), bad)
}

/// One kit per mode: by its uid, or its short id when it has none (old kits).
fn kit_key(k: &Kit) -> String {
    k.mode.uid.as_deref().map(str::to_ascii_lowercase).unwrap_or_else(|| k.mode.id.clone())
}

/// One mode the map is made for: its permanent uid (old maps: none) and its short id.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MadeFor {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    pub id: String,
}

/// The modes the map says it's made for (worldspawn `ls_modes`): `uid:id,uid:id`, or the old
/// plain ids separated by spaces.
pub fn made_for(doc: &MapDocument) -> Vec<MadeFor> {
    let mut v: Vec<MadeFor> = Vec::new();
    for part in doc.world.get(MODES_KEY).unwrap_or("").split([',', ';', ' ']).map(str::trim).filter(|p| !p.is_empty()) {
        let m = match part.split_once(':') {
            Some((u, id)) if uid_ok(u) && name_ok(id, 24, true) => MadeFor { uid: Some(u.to_ascii_lowercase()), id: id.to_string() },
            None if name_ok(part, 24, true) => MadeFor { uid: None, id: part.to_string() },
            _ => continue,
        };
        if !v.iter().any(|x| (x.uid.is_some() && x.uid == m.uid) || (x.uid.is_none() && m.uid.is_none() && x.id == m.id)) {
            v.push(m);
        }
    }
    v
}

/// The `ls_modes` value for these modes (the UI writes the key; the tests check the format).
#[cfg(test)]
pub fn made_for_text(list: &[MadeFor]) -> String {
    list.iter().map(|m| m.uid.as_ref().map_or_else(|| m.id.clone(), |u| format!("{u}:{}", m.id))).collect::<Vec<_>>().join(",")
}

/// The installed kit for a made-for mode: the same uid; a mode saved without one (old maps),
/// or a kit without one (old kits), by its short id.
pub fn kit_for<'a>(m: &MadeFor, kits: &'a [Kit]) -> Option<&'a Kit> {
    match &m.uid {
        Some(u) => kits.iter().find(|k| k.mode.uid.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(u))).or_else(|| kits.iter().find(|k| k.mode.uid.is_none() && k.mode.id == m.id)),
        None => kits.iter().find(|k| k.mode.id == m.id),
    }
}

/// A marker entity counts for `mode` when its `mode` is that mode, `any` or empty.
fn for_mode(e: &Entity, mode: &str) -> bool {
    matches!(e.get("mode").map(str::trim), None | Some("") | Some("any")) || e.get("mode").is_some_and(|m| m.trim() == mode)
}

/// How many a kit wants, for its "needs" messages: exactly `min`, `min`–`max`, or at least `min`
/// (a need is only said when there are fewer than `min`, so never "at most").
#[derive(Clone, Copy, PartialEq)]
enum Want {
    Exactly(u32),
    Range(u32, u32),
    AtLeast(u32),
}

fn want_of(min: u32, max: Option<u32>) -> Want {
    match max {
        Some(x) if x == min => Want::Exactly(min),
        Some(x) => Want::Range(min, x),
        None => Want::AtLeast(min),
    }
}

/// "<mode> needs 2–32 (has 0) “Spawn” markers: <what it's for>." One message for each way of
/// counting and for markers or paths; the kit's own words go in as they are.
fn marker_needs(mode: &str, want: Want, has: usize, label: &str, paths: bool, about: &str) -> String {
    use crate::i18n::Msg;
    let (m, count) = match (want, paths) {
        (Want::Exactly(c), false) => (Msg::plural("tools.editor.kits.needsMarkers", "{{mode}} needs {{count}} (has {{has}}) “{{label}}” marker: {{about}}.", "{{mode}} needs {{count}} (has {{has}}) “{{label}}” markers: {{about}}."), c),
        (Want::Exactly(c), true) => (Msg::plural("tools.editor.kits.needsPaths", "{{mode}} needs {{count}} (has {{has}}) “{{label}}” path: {{about}}.", "{{mode}} needs {{count}} (has {{has}}) “{{label}}” paths: {{about}}."), c),
        (Want::Range(lo, hi), false) => (Msg::plural("tools.editor.kits.needsMarkersRange", "{{mode}} needs {{min}}–{{count}} (has {{has}}) “{{label}}” marker: {{about}}.", "{{mode}} needs {{min}}–{{count}} (has {{has}}) “{{label}}” markers: {{about}}.").arg("min", lo), hi),
        (Want::Range(lo, hi), true) => (Msg::plural("tools.editor.kits.needsPathsRange", "{{mode}} needs {{min}}–{{count}} (has {{has}}) “{{label}}” path: {{about}}.", "{{mode}} needs {{min}}–{{count}} (has {{has}}) “{{label}}” paths: {{about}}.").arg("min", lo), hi),
        (Want::AtLeast(c), false) => (Msg::plural("tools.editor.kits.needsMarkersAtLeast", "{{mode}} needs at least {{count}} (has {{has}}) “{{label}}” marker: {{about}}.", "{{mode}} needs at least {{count}} (has {{has}}) “{{label}}” markers: {{about}}."), c),
        (Want::AtLeast(c), true) => (Msg::plural("tools.editor.kits.needsPathsAtLeast", "{{mode}} needs at least {{count}} (has {{has}}) “{{label}}” path: {{about}}.", "{{mode}} needs at least {{count}} (has {{has}}) “{{label}}” paths: {{about}}."), c),
    };
    m.count(count).arg("mode", mode).arg("has", has).arg("label", label).arg("about", about).en()
}

/// "<mode> needs at least 1 (has 0) ls_x: <its note>." for a component (with or without the kit's note).
fn component_needs(mode: &str, want: Want, has: usize, classname: &str, note: &str) -> String {
    use crate::i18n::Msg;
    let with = !note.is_empty();
    let (m, count) = match (want, with) {
        (Want::Exactly(c), false) => (Msg::plural("tools.editor.kits.needsComponent", "{{mode}} needs {{count}} (has {{has}}) {{classname}}.", "{{mode}} needs {{count}} (has {{has}}) {{classname}}."), c),
        (Want::Exactly(c), true) => (Msg::plural("tools.editor.kits.needsComponentNote", "{{mode}} needs {{count}} (has {{has}}) {{classname}}: {{note}}.", "{{mode}} needs {{count}} (has {{has}}) {{classname}}: {{note}}."), c),
        (Want::Range(lo, hi), false) => (Msg::plural("tools.editor.kits.needsComponentRange", "{{mode}} needs {{min}}–{{count}} (has {{has}}) {{classname}}.", "{{mode}} needs {{min}}–{{count}} (has {{has}}) {{classname}}.").arg("min", lo), hi),
        (Want::Range(lo, hi), true) => (Msg::plural("tools.editor.kits.needsComponentRangeNote", "{{mode}} needs {{min}}–{{count}} (has {{has}}) {{classname}}: {{note}}.", "{{mode}} needs {{min}}–{{count}} (has {{has}}) {{classname}}: {{note}}.").arg("min", lo), hi),
        (Want::AtLeast(c), false) => (Msg::plural("tools.editor.kits.needsComponentAtLeast", "{{mode}} needs at least {{count}} (has {{has}}) {{classname}}.", "{{mode}} needs at least {{count}} (has {{has}}) {{classname}}."), c),
        (Want::AtLeast(c), true) => (Msg::plural("tools.editor.kits.needsComponentAtLeastNote", "{{mode}} needs at least {{count}} (has {{has}}) {{classname}}: {{note}}.", "{{mode}} needs at least {{count}} (has {{has}}) {{classname}}: {{note}}."), c),
    };
    m.count(count).arg("mode", mode).arg("has", has).arg("classname", classname).arg("note", note).en()
}

/// What one mode still needs, as live check issues.
pub fn check_kit(doc: &MapDocument, kit: &Kit) -> Vec<Issue> {
    check_kit_with(doc, kit, &[])
}

/// `check_kit`, with the map's components packs for the kit's mode (`packs_in`): what they place
/// counts too (for now its air spawners).
pub fn check_kit_with(doc: &MapDocument, kit: &Kit, packs: &[Pack]) -> Vec<Issue> {
    let mode = &kit.mode.id;
    let name = &kit.mode.name;
    let mut out = Vec::new();
    let markers: Vec<(u64, &Entity)> = doc.entities.iter().filter(|(_, e)| e.classname() == "ls_marker" && for_mode(e, mode)).map(|(id, e)| (id.0, e)).collect();
    for m in &kit.markers {
        let spots: Vec<&(u64, &Entity)> = markers.iter().filter(|(_, e)| e.get("kind").map(str::trim) == Some(m.id.as_str())).collect();
        let n = if m.kind == "path" {
            let mut paths: BTreeMap<String, Vec<(u64, String)>> = BTreeMap::new();
            for (id, e) in &spots {
                paths.entry(e.get("path").unwrap_or("1").trim().to_string()).or_default().push((*id, e.get("order").unwrap_or("").trim().to_string()));
            }
            for (p, list) in &paths {
                if list.len() < 2 {
                    out.push(Issue { entity: Some(list[0].0), place: Some(format!("{mode}:{}", m.id)), ..issue(Level::Warning, "kit-path", crate::i18n::Msg::new("tools.editor.kits.pathOneSpot", "{{mode}}: path {{path}} of “{{label}}” has one spot; a path needs 2 or more.").arg("mode", name).arg("path", p).arg("label", &m.label).en()) });
                }
                let mut orders: Vec<&String> = list.iter().map(|x| &x.1).collect();
                orders.sort();
                if let Some(w) = orders.windows(2).find(|w| w[0] == w[1]) {
                    let id = list.iter().find(|x| &x.1 == w[0]).map(|x| x.0);
                    out.push(Issue { entity: id, ..issue(Level::Warning, "kit-path", if w[0].is_empty() {
                            crate::i18n::Msg::new("tools.editor.kits.pathSameOrderNone", "{{mode}}: path {{path}} of “{{label}}” has two spots with order (none).").arg("mode", name).arg("path", p).arg("label", &m.label).en()
                        } else {
                            crate::i18n::Msg::new("tools.editor.kits.pathSameOrder", "{{mode}}: path {{path}} of “{{label}}” has two spots with order {{order}}.").arg("mode", name).arg("path", p).arg("label", &m.label).arg("order", w[0]).en()
                        }) });
                }
            }
            paths.len()
        } else {
            spots.len()
        };
        let r = &m.required;
        if (n as u32) < r.min {
            let text = marker_needs(name, want_of(r.min, r.max), n, &m.label, m.kind == "path", m.description.trim_end_matches('.'));
            out.push(Issue { place: Some(format!("{mode}:{}", m.id)), ..issue(Level::Warning, "kit-needs", text) });
        } else if r.max.is_some_and(|x| n as u32 > x) {
            out.push(Issue { entity: spots.last().map(|s| s.0), ..issue(Level::Warning, "kit-too-many", crate::i18n::Msg::new("tools.editor.kits.tooManyMarkers", "{{mode}} uses {{max}} “{{label}}” at most; the map has {{count}}.").arg("mode", name).arg("max", r.max.unwrap_or(0)).arg("label", &m.label).arg("count", n).en()) });
        }
        // the keys, of the right type
        for (id, e) in &spots {
            for k in &m.keys {
                let Some(v) = e.get(&k.name).map(str::trim).filter(|v| !v.is_empty()) else { continue };
                let wrong = match k.kind.as_str() {
                    "number" => v.parse::<f64>().map_or(true, |x| k.min.is_some_and(|m| x < m) || k.max.is_some_and(|m| x > m)),
                    "bool" => v != "0" && v != "1",
                    "choice" => !k.choices.iter().any(|(c, _)| c == v),
                    _ => v.chars().count() > 60,
                };
                if wrong {
                    // (one message for each kind of value the key takes)
                    use crate::i18n::Msg;
                    let msg = match k.kind.as_str() {
                        "number" => match (k.min, k.max) {
                            (Some(a), Some(b)) => Msg::new("tools.editor.kits.keyNumberRange", "{{mode}}: “{{label}}” key {{key}} is “{{value}}”; it should be a number from {{min}} to {{max}}.").arg("min", a).arg("max", b),
                            _ => Msg::new("tools.editor.kits.keyNumber", "{{mode}}: “{{label}}” key {{key}} is “{{value}}”; it should be a number."),
                        },
                        "bool" => Msg::new("tools.editor.kits.keyBool", "{{mode}}: “{{label}}” key {{key}} is “{{value}}”; it should be 0 or 1."),
                        "choice" => Msg::new("tools.editor.kits.keyChoice", "{{mode}}: “{{label}}” key {{key}} is “{{value}}”; it should be one of {{choices}}.").arg("choices", k.choices.iter().map(|c| c.0.as_str()).collect::<Vec<_>>().join(", ")),
                        _ => Msg::new("tools.editor.kits.keyText", "{{mode}}: “{{label}}” key {{key}} is “{{value}}”; it should be up to 60 letters."),
                    };
                    let text = msg.arg("mode", name).arg("label", &m.label).arg("key", &k.name).arg("value", v).en();
                    out.push(Issue { entity: Some(*id), ..issue(Level::Warning, "kit-key", text) });
                }
            }
        }
    }
    for c in &kit.components {
        let n = doc.entities.values().filter(|e| e.classname() == c.classname || (e.classname() == "ls_marker" && for_mode(e, mode) && e.get("kind").map(str::trim) == Some(c.classname.as_str()))).count();
        if (n as u32) < c.min {
            let text = component_needs(name, want_of(c.min, c.max), n, &c.classname, c.note.trim_end_matches('.'));
            out.push(Issue { place: Some(format!("{mode}:{}", c.classname)), ..issue(Level::Warning, "kit-needs", text) });
        } else if c.max.is_some_and(|x| n as u32 > x) {
            out.push(issue(Level::Warning, "kit-too-many", crate::i18n::Msg::new("tools.editor.kits.tooManyComponents", "{{mode}} uses {{max}} {{classname}} at most; the map has {{count}}.").arg("mode", name).arg("max", c.max.unwrap_or(0)).arg("classname", &c.classname).arg("count", n).en()));
        }
    }
    out.extend(airspace(doc, kit, packs));
    out
}

/// The wave spawner fliers come in from (gm_components wt_air).
const AIR_SPAWNER: &str = "ls_wave_spawner";
/// A spawner this high over the floor is in the air without air=1 (gm_components wt_air).
pub const AIR_HEIGHT: f64 = 96.0;

/// A wave spawner fliers come in from: `air` = 1, or placed 96+ units over the floor (only when
/// the map's brushes are here to say where the floor is: a components pack over a compiled map
/// has none, so there it's the key alone).
fn air_spawner(e: &Entity, scan: Option<&crate::editor::checks::scan::Scan>) -> bool {
    // (the plugin reads it as a number: anything but 0)
    let key = e.get("air").map(str::trim).unwrap_or("");
    let digits: String = key.strip_prefix(['-', '+']).unwrap_or(key).chars().take_while(char::is_ascii_digit).collect();
    if digits.bytes().any(|b| b != b'0') {
        return true;
    }
    match (scan, e.origin()) {
        (Some(scan), Some(o)) => crate::editor::checks::things::floor_below(scan, o, AIR_HEIGHT).is_none(),
        _ => false,
    }
}

/// Fliers in a mode the map is made for (a kit naming a built-in flier, like Last Stand's
/// controller and stukabat) and no spawner up in the air for them, in the map or in its
/// components pack for the mode (ls_outpost has its air spawners there): a note that they'll come
/// as their stand-ins on the ground. Only once there are wave spawners (the kit's count asks for
/// those first). Air spawners in both the map and its pack: a warning that fliers would come in
/// from both (gm_components loads the pack on top of the map's own).
fn airspace(doc: &MapDocument, kit: &Kit, packs: &[Pack]) -> Vec<Issue> {
    use crate::tools::creatures;
    let fliers: Vec<creatures::Creature> = kit.creatures.iter().filter_map(|n| creatures::builtin(n)).filter(|t| t.movement == "fly").collect();
    if fliers.is_empty() || !kit.components.iter().any(|c| c.classname == AIR_SPAWNER) {
        return vec![];
    }
    let mode = &kit.mode.id;
    let is_spawner = |e: &Entity| e.classname() == AIR_SPAWNER || (e.classname() == "ls_marker" && for_mode(e, mode) && e.get("kind").map(str::trim) == Some(AIR_SPAWNER));
    let spawners: Vec<(crate::editor::doc::EntityId, &Entity)> = doc.entities.iter().filter(|(_, e)| is_spawner(e)).map(|(id, e)| (*id, e)).collect();
    let packed: Vec<(&str, &Entity)> = packs.iter().flat_map(|p| p.entities.iter().filter(|e| is_spawner(e)).map(move |e| (p.file.as_str(), e))).collect();
    if spawners.is_empty() && packed.is_empty() {
        return vec![];
    }
    let scan = (!doc.brushes.is_empty()).then(|| crate::editor::checks::scan::Scan::new(doc));
    let map_air: Vec<crate::editor::doc::EntityId> = spawners.iter().filter(|(_, e)| air_spawner(e, scan.as_ref())).map(|(id, _)| *id).collect();
    let pack_air: Vec<&str> = packed.iter().filter(|(_, e)| air_spawner(e, scan.as_ref())).map(|(f, _)| *f).collect();
    if let Some(file) = pack_air.first() {
        if map_air.is_empty() {
            return vec![];
        }
        let text = crate::i18n::Msg::plural("tools.editor.kits.airTwice", "{{mode}}: the map has {{count}} air spawner, and its components file {{file}} has {{more}} more. The game loads both, so fliers would come in from all of them. Keep them in one place: take them out of the map, or out of that file.", "{{mode}}: the map has {{count}} air spawners, and its components file {{file}} has {{more}} more. The game loads both, so fliers would come in from all of them. Keep them in one place: take them out of the map, or out of that file.")
        .count(map_air.len())
        .arg("mode", &kit.mode.name)
        .arg("file", file)
        .arg("more", pack_air.len())
        .en();
        return vec![Issue { entity: map_air.first().map(|i| i.0), ..issue(Level::Warning, "kit-air-twice", text) }];
    }
    if !map_air.is_empty() {
        return vec![];
    }
    let plural = |t: &creatures::Creature| format!("{}s", t.display.to_lowercase());
    let and = |v: Vec<String>| match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    };
    let stand_ins: Vec<String> = fliers.iter().filter_map(|t| creatures::stand_in(&t.name)).filter_map(creatures::builtin).map(|t| plural(&t)).collect();
    let fliers_text = and(fliers.iter().map(plural).collect());
    // (the creatures' names go in as they are; one message with their stand-ins named, one without)
    let text = if stand_ins.len() == fliers.len() {
        crate::i18n::Msg::new("tools.editor.kits.noAirStandIns", "{{mode}}: this map has no airspace for fliers (no {{spawner}} with air=1 or placed {{height}} units or more over the floor, in the map or its components file), so {{fliers}} will come as {{standIns}} there. Set air=1 on a spawner up in the open (high in a big room, under the sky) for them to fly in.").arg("standIns", and(stand_ins))
    } else {
        crate::i18n::Msg::new("tools.editor.kits.noAir", "{{mode}}: this map has no airspace for fliers (no {{spawner}} with air=1 or placed {{height}} units or more over the floor, in the map or its components file), so {{fliers}} will come as their stand-ins on the ground there. Set air=1 on a spawner up in the open (high in a big room, under the sky) for them to fly in.")
    };
    vec![issue(Level::Info, "kit-no-air", text.arg("mode", &kit.mode.name).arg("spawner", AIR_SPAWNER).arg("height", AIR_HEIGHT).arg("fliers", &fliers_text).en())]
}

/// A map's components pack for a mode, as gm_components loads it on top of the map's own entities:
/// one "classname x y z key=value ..." per line (`;`, `#` and `//` lines are notes).
#[derive(Debug, Clone, Default)]
pub struct Pack {
    /// where it is, as the note names it (addons/amxmodx/configs/...)
    pub file: String,
    pub entities: Vec<Entity>,
}

/// A pack's text read into entities (their origin from x y z; a value may be in quotes).
pub fn parse_pack(file: &str, text: &str) -> Pack {
    let mut entities = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let mut words = line.split_whitespace();
        let (Some(class), Some(x), Some(y), Some(z)) = (words.next(), words.next(), words.next(), words.next()) else { continue };
        if [x, y, z].iter().any(|v| v.parse::<f64>().is_err()) {
            continue;
        }
        let mut e = Entity::new(class);
        e.set("origin", &format!("{x} {y} {z}"));
        // the rest: key=value, key="a value"
        let mut rest = line;
        for _ in 0..4 {
            rest = rest.trim_start();
            rest = &rest[rest.find(char::is_whitespace).unwrap_or(rest.len())..];
        }
        let mut it = rest.trim();
        while !it.is_empty() {
            let Some((k, after)) = it.split_once('=') else { break };
            let k = k.trim();
            let (v, next) = if let Some(q) = after.strip_prefix('"') {
                q.split_once('"').unwrap_or((q, ""))
            } else {
                after.split_once(char::is_whitespace).unwrap_or((after, ""))
            };
            if !k.is_empty() && !k.contains(char::is_whitespace) {
                e.set(k, v);
            }
            it = next.trim_start();
        }
        entities.push(e);
    }
    Pack { file: file.to_string(), entities }
}

/// The components packs the game in `game_dir` loads for `map` in `mode` (gm_components
/// load_packs: configs/gamemodes/components/ then the player's own configs/components/, each
/// `<map>.ini` and `<map>.<mode>.ini`).
pub fn packs_in(game_dir: &Path, map: &str, mode: &str) -> Vec<Pack> {
    let safe = |n: &str| !n.is_empty() && n.len() <= 64 && n.chars().all(|c| c.is_ascii_alphanumeric() || "_-$.!".contains(c)) && !n.starts_with('.');
    if !safe(map) || !safe(mode) {
        return vec![];
    }
    let mut out = Vec::new();
    for sub in ["gamemodes/components", "components"] {
        for name in [format!("{map}.ini"), format!("{map}.{mode}.ini")] {
            let rel = format!("addons/amxmodx/configs/{sub}/{name}");
            let p = game_dir.join(&rel);
            if std::fs::metadata(&p).is_ok_and(|m| m.is_file() && m.len() <= 1 << 20) {
                if let Ok(t) = crate::sys::read_latin1(&p) {
                    out.push(parse_pack(&rel, &t));
                }
            }
        }
    }
    out
}

/// The live checks with the map's components packs from the game in `game_dir`. The packs are
/// looked up under the name the map compiles to (compile::project_map_name: the project's own map
/// name, else its name as the compiler writes it), which the Components panel saves under and the
/// game loads, not the document's name ("My Outpost" compiles to my_outpost) (T-014).
pub fn issues_in_game(doc: &MapDocument, doc_name: &str, kits: &[Kit], game_dir: Option<&Path>) -> Vec<Issue> {
    let map = crate::tools::compile::project_map_name(doc, doc_name);
    issues_with(doc, kits, &|mode: &str| game_dir.map(|g| packs_in(g, &map, mode)).unwrap_or_default())
}

/// The live checks for every mode the map is made for.
pub fn issues(doc: &MapDocument, kits: &[Kit]) -> Vec<Issue> {
    issues_with(doc, kits, &|_: &str| vec![])
}

/// `issues`, with the map's components packs for a mode id (`packs_in` on the game here).
pub fn issues_with(doc: &MapDocument, kits: &[Kit], packs: &dyn Fn(&str) -> Vec<Pack>) -> Vec<Issue> {
    let mut out = Vec::new();
    for m in made_for(doc) {
        match kit_for(&m, kits) {
            Some(k) => out.extend(check_kit_with(doc, k, &packs(&k.mode.id))),
            None => out.push(issue(
                Level::Info,
                "kit-unknown",
                crate::i18n::Msg::new("tools.editor.kits.unknownMode", "The map is made for the mode “{{mode}}”, which isn't installed here, so what it needs can't be checked. Install that mode (Game Mode Studio or Community) to see it.").arg("mode", &m.id).en(),
            )),
        }
    }
    out
}

/// The installed kits, read again only when a kit file changes (the live checks ask often).
pub fn cached() -> Vec<Kit> {
    use std::sync::Mutex;
    type Sig = Vec<(PathBuf, Option<std::time::SystemTime>, u64)>;
    static C: Mutex<Option<(PathBuf, Sig, Vec<Kit>)>> = Mutex::new(None);
    let dir = kits_dir();
    let sig: Sig = std::fs::read_dir(&dir)
        .map(|rd| {
            let mut v: Sig = rd.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".kit.json")).map(|e| {
                let md = e.metadata().ok();
                (e.path(), md.as_ref().and_then(|m| m.modified().ok()), md.map(|m| m.len()).unwrap_or(0))
            }).collect();
            v.sort();
            v
        })
        .unwrap_or_default();
    let mut g = C.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((d, s, k)) = g.as_ref() {
        if *d == dir && *s == sig {
            return k.clone();
        }
    }
    let (k, _) = load(&dir);
    *g = Some((dir, sig, k.clone()));
    k
}

async fn api_kits(Extension(ed): Extension<Ed>) -> Response {
    blocking(move || {
        let dir = kits_dir();
        let (kits, bad) = load(&dir);
        let g = ed.lock();
        let s = g.as_ref().ok_or(NO_DOC)?;
        let needs: Vec<Issue> = issues(&s.doc, &kits);
        Ok(json!({"folder": dir.to_string_lossy(), "kits": kits, "bad": bad, "madeFor": made_for(&s.doc), "key": MODES_KEY, "needs": needs}))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/tools/editor/kits", get(api_kits))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const LAST_STAND: &str = r##"{
      "schema": "loner-strike/mode-kit", "version": 1,
      "mode": { "id": "last_stand", "name": "Last Stand", "description": "Hold the base against waves" },
      "source": "hand",
      "markers": [
        { "id": "creature_spawn", "label": "Creature spawn", "description": "Where creatures come in.", "type": "point",
          "required": { "min": 2, "max": 32 },
          "keys": [ { "name": "wave", "type": "number", "default": 1, "min": 1, "max": 99 },
                    { "name": "side", "type": "choice", "default": "north", "choices": [["north", "North"], ["south", "South"]] } ],
          "draw": { "colour": "#c0392b", "icon": "skull", "shape": "diamond" } },
        { "id": "lst_base", "label": "Base", "type": "area", "required": { "min": 1, "max": 1 }, "draw": { "colour": "#2980b9", "shape": "box", "size": [512, 512, 128] } },
        { "id": "patrol", "label": "Patrol", "type": "path", "required": { "min": 0, "max": null } }
      ],
      "components": [ { "classname": "ls_wave_spawner", "min": 1, "max": 1, "note": "One wave spawner" } ],
      "creatures": [ "zombie", "brute" ]
    }"##;

    const UID_A: &str = "0f6c1e3a-8b2d-4c55-9a1e-2b7d3c4e5f60";
    const UID_B: &str = "7d1e2f30-1111-4222-8333-444455556666";

    #[test]
    fn made_for_by_uid_and_old_plain_ids() {
        let mut d = MapDocument::new();
        // new form, with junk and a repeat; the old form still reads
        d.world.keys.push((MODES_KEY.into(), format!("{UID_A}:last_stand, {}:royale,bad:x,{UID_A}:last_stand", UID_B.to_uppercase())));
        let m = made_for(&d);
        assert_eq!(m, vec![MadeFor { uid: Some(UID_A.into()), id: "last_stand".into() }, MadeFor { uid: Some(UID_B.into()), id: "royale".into() }]);
        assert_eq!(made_for_text(&m), format!("{UID_A}:last_stand,{UID_B}:royale"));
        let mut d2 = MapDocument::new();
        d2.world.keys.push((MODES_KEY.into(), "last_stand royale".into()));
        assert_eq!(made_for(&d2)[1], MadeFor { uid: None, id: "royale".into() });

        // kits: matched by uid, even when the short id changed; another mode with the same short id isn't taken
        let renamed = parse(&LAST_STAND.replace("\"id\": \"last_stand\"", &format!("\"id\": \"stand_v2\", \"uid\": \"{UID_A}\""))).unwrap();
        let impostor = parse(&LAST_STAND.replace("\"id\": \"last_stand\"", "\"id\": \"royale\", \"uid\": \"99999999-9999-4999-8999-999999999999\"")).unwrap();
        let old = parse(&LAST_STAND.replace("\"id\": \"last_stand\"", "\"id\": \"royale\"")).unwrap();
        let kits = vec![renamed.clone(), impostor.clone()];
        assert_eq!(kit_for(&m[0], &kits).map(|k| k.mode.id.as_str()), Some("stand_v2"));
        assert!(kit_for(&m[1], &kits).is_none(), "a different mode that happens to be called royale");
        // an old kit (no uid) is found by its short id; an old map (no uid) too
        assert_eq!(kit_for(&m[1], &[old.clone()]).map(|k| k.mode.id.as_str()), Some("royale"));
        assert_eq!(kit_for(&made_for(&d2)[1], &[impostor.clone()]).map(|k| k.mode.id.as_str()), Some("royale"));
        // not installed: a plain note
        let iss = issues(&d, &kits);
        let unknown: Vec<&Issue> = iss.iter().filter(|i| i.code == "kit-unknown").collect();
        assert_eq!(unknown.len(), 1);
        assert!(unknown[0].message.contains("“royale”, which isn't installed here"), "{}", unknown[0].message);
        assert!(parse(&LAST_STAND.replace("\"id\": \"last_stand\"", "\"id\": \"last_stand\", \"uid\": \"not-a-uuid\"")).unwrap_err().contains("UUID"));
    }

    fn marker(d: &mut MapDocument, kind: &str, mode: &str, extra: &[(&str, &str)]) {
        let mut e = Entity::new("ls_marker");
        e.keys.push(("kind".into(), kind.into()));
        if !mode.is_empty() {
            e.keys.push(("mode".into(), mode.into()));
        }
        e.keys.push(("origin".into(), "0 0 0".into()));
        for (k, v) in extra {
            e.keys.push((k.to_string(), v.to_string()));
        }
        d.insert_entity(e);
    }

    #[test]
    fn kits_are_checked_against_the_format() {
        let k = parse(LAST_STAND).unwrap();
        assert_eq!(k.markers.len(), 3);
        for (bad, why) in [
            (LAST_STAND.replace("\"version\": 1", "\"version\": 2"), "newer"),
            (LAST_STAND.replace("loner-strike/mode-kit", "other"), "isn't a mode map kit"),
            (LAST_STAND.replace("\"last_stand\"", "\"Last Stand\""), "mode id"),
            (LAST_STAND.replace("\"name\": \"wave\"", "\"name\": \"origin\""), "isn't allowed"),
            (LAST_STAND.replace("\"type\": \"area\"", "\"type\": \"blob\""), "point, area or path"),
            (LAST_STAND.replace("#c0392b", "red"), "draw settings"),
            (LAST_STAND.replace("ls_wave_spawner", "func_door"), "ls_ classname"),
            (LAST_STAND.replace("\"creature_spawn\", \"label\"", "\"lst_base\", \"label\""), "used twice"),
        ] {
            let e = parse(&bad).unwrap_err();
            assert!(e.contains(why), "{why}: {e}");
        }
    }

    /// Every kit the app ships (plugins/game/kits, copied to the app's kits folder by setup) loads:
    /// one the format refuses is missing from the map editor and the Studio (c11's Last Stand kit
    /// had a 283-character Defender spot description, over the 200 a marker may have).
    #[test]
    fn every_shipped_kit_loads() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/game/kits");
        let mut n = 0;
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let text = std::fs::read_to_string(e.path()).unwrap();
            parse(&text).unwrap_or_else(|why| panic!("{}: {why}", e.path().display()));
            n += 1;
        }
        assert!(n >= 2, "{n} kits");
    }

    #[test]
    fn what_a_mode_still_needs() {
        let kit = parse(LAST_STAND).unwrap();
        let mut d = MapDocument::new();
        d.world.keys.push((MODES_KEY.into(), "last_stand royale".into()));
        assert_eq!(made_for(&d).iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["last_stand", "royale"]);
        let iss = issues(&d, std::slice::from_ref(&kit));
        let codes: Vec<(&str, Option<&str>)> = iss.iter().map(|i| (i.code, i.place.as_deref())).collect();
        assert_eq!(
            codes,
            vec![("kit-needs", Some("last_stand:creature_spawn")), ("kit-needs", Some("last_stand:lst_base")), ("kit-needs", Some("last_stand:ls_wave_spawner")), ("kit-unknown", None)],
            "{iss:#?}"
        );
        assert!(iss[0].message.contains("2–32 (has 0)"), "{}", iss[0].message);

        // two spawns (one for any mode, one for another mode: doesn't count), a base, the spawner as a marker
        marker(&mut d, "creature_spawn", "last_stand", &[("wave", "3"), ("side", "south")]);
        marker(&mut d, "creature_spawn", "any", &[("wave", "0"), ("side", "west")]);
        marker(&mut d, "creature_spawn", "royale", &[]);
        marker(&mut d, "lst_base", "", &[("size", "512 512 128")]);
        marker(&mut d, "lst_base", "last_stand", &[]);
        marker(&mut d, "ls_wave_spawner", "last_stand", &[]);
        // a path with one spot, and one with a repeated order
        marker(&mut d, "patrol", "", &[("path", "1"), ("order", "1")]);
        marker(&mut d, "patrol", "", &[("path", "2"), ("order", "1")]);
        marker(&mut d, "patrol", "", &[("path", "2"), ("order", "1")]);
        let iss = check_kit(&d, &kit);
        let codes: Vec<&str> = iss.iter().map(|i| i.code).collect();
        assert_eq!(codes, vec!["kit-key", "kit-key", "kit-too-many", "kit-path", "kit-path"], "{iss:#?}");
        assert!(iss[0].message.contains("a number from 1 to 99"), "{}", iss[0].message);
        assert!(iss[1].message.contains("one of north, south"), "{}", iss[1].message);
    }

    /// Last Stand's fliers (controller, stukabat) come in from spawners up in the air: a map with
    /// wave spawners but none with air=1 or 96+ units over the floor gets a note that they'll
    /// come as spitters and runners; the shipped kit says so too.
    #[test]
    fn fliers_need_airspace() {
        use crate::editor::doc::Material;
        use crate::editor::math::v3;
        use crate::editor::ops::make_box;
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/game/kits/laststand.kit.json")).unwrap();
        let kit = parse(&text).unwrap();
        assert!(kit.creatures.iter().any(|c| c == "controller") && kit.creatures.iter().any(|c| c == "stukabat"));
        assert!(kit.components.iter().any(|c| c.classname == "ls_wave_spawner" && c.note.contains("air=1")));
        let no_air = |d: &MapDocument| check_kit(d, &kit).into_iter().filter(|i| i.code == "kit-no-air").collect::<Vec<_>>();
        let spawner = |d: &mut MapDocument, class: &str, keys: &[(&str, &str)]| {
            let mut e = Entity::new(class);
            for (k, v) in keys {
                e.keys.push((k.to_string(), v.to_string()));
            }
            d.insert_entity(e)
        };
        // no spawners yet: the count asks for one first
        let mut d = MapDocument::new();
        assert!(no_air(&d).is_empty());
        // one on the ground (a components pack: no brushes, so the key alone says)
        spawner(&mut d, "ls_wave_spawner", &[("origin", "0 0 500")]);
        let n = no_air(&d);
        assert_eq!(n.len(), 1, "{n:?}");
        assert_eq!(n[0].level, Level::Info);
        assert!(n[0].message.contains("no airspace for fliers") && n[0].message.contains("controllers and stukabats will come as spitters and runners"), "{}", n[0].message);
        // air=1 on any spawner (or on the kit's marker for this mode): fine
        let mut d2 = d.clone();
        spawner(&mut d2, "ls_wave_spawner", &[("origin", "0 0 0"), ("air", "1")]);
        assert!(no_air(&d2).is_empty());
        let mut d3 = d.clone();
        spawner(&mut d3, "ls_marker", &[("kind", "ls_wave_spawner"), ("mode", "laststand"), ("origin", "0 0 0"), ("air", "1")]);
        assert!(no_air(&d3).is_empty());
        let mut d4 = d.clone();
        spawner(&mut d4, "ls_marker", &[("kind", "ls_wave_spawner"), ("mode", "othermode"), ("air", "1")]);
        assert_eq!(no_air(&d4).len(), 1, "another mode's marker doesn't count");
        let mut d5 = d.clone();
        spawner(&mut d5, "ls_wave_spawner", &[("air", "0")]);
        assert_eq!(no_air(&d5).len(), 1);
        // with the map's brushes: a spawner 96+ over the floor is up in the air, one on it isn't
        let mut m = MapDocument::new();
        m.insert_brush(make_box(v3(-512.0, -512.0, -16.0), v3(512.0, 512.0, 0.0), "CRATE"));
        m.add_material(Material { name: "CRATE".into(), width: 64, height: 64, wad: None });
        spawner(&mut m, "ls_wave_spawner", &[("origin", "0 0 1")]);
        assert_eq!(no_air(&m).len(), 1);
        spawner(&mut m, "ls_wave_spawner", &[("origin", "128 0 160")]);
        assert!(no_air(&m).is_empty());
        // a kit without fliers never asks
        let plain = parse(LAST_STAND).unwrap();
        assert!(!check_kit(&d, &plain).iter().any(|i| i.code == "kit-no-air"));
    }

    /// ls_outpost's air spawners are in its Last Stand components file, not the map: the note
    /// mustn't show while that file has one (the shipped file, as the game here has it), shows
    /// without it, and air spawners in the map as well get a warning that they'd double up.
    #[test]
    fn the_maps_components_file_counts_for_airspace() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let kit = parse(&std::fs::read_to_string(root.join("plugins/game/kits/laststand.kit.json")).unwrap()).unwrap();
        let shipped = std::fs::read_to_string(root.join("plugins/configs/gamemodes/components/ls_outpost.laststand.ini")).unwrap();
        let pack = parse_pack("addons/amxmodx/configs/gamemodes/components/ls_outpost.laststand.ini", &shipped);
        // read as gm_components reads it: the mystery box and three air spawners, quoted names whole
        assert_eq!(pack.entities.len(), 4, "{pack:?}");
        let west = pack.entities.iter().find(|e| e.get("name") == Some("Over the west wall")).expect("a quoted name");
        assert_eq!((west.classname(), west.get("air"), west.get("origin")), ("ls_wave_spawner", Some("1"), Some("-430 120 330")));
        assert_eq!(pack.entities[0].get("name"), Some("Mystery box"));
        let codes = |d: &MapDocument, packs: &[Pack]| check_kit_with(d, &kit, packs).into_iter().filter(|i| i.code.starts_with("kit-air") || i.code == "kit-no-air").collect::<Vec<_>>();
        // the map's own: four ground spawners in its drains
        let mut d = MapDocument::new();
        for o in ["-1408 832 8", "-1408 -832 8", "1920 560 8", "688 -1728 8"] {
            let mut e = Entity::new("ls_wave_spawner");
            e.set("origin", o);
            e.set("team", "1");
            d.insert_entity(e);
        }
        assert!(codes(&d, std::slice::from_ref(&pack)).is_empty());
        let n = codes(&d, &[]);
        assert_eq!(n.iter().map(|i| i.code).collect::<Vec<_>>(), vec!["kit-no-air"]);
        assert!(n[0].message.contains("in the map or its components file"), "{}", n[0].message);
        // a file without air spawners (the mystery box only): the note
        let boxed = parse_pack("x.ini", "ls_mystery_box 264 312 49 angle=-41 team=ct name=\"Mystery box\"\n");
        assert_eq!(codes(&d, &[boxed]).iter().map(|i| i.code).collect::<Vec<_>>(), vec!["kit-no-air"]);
        // one in the map too: they'd double up (a warning on the map's own)
        let mut e = Entity::new("ls_wave_spawner");
        e.set("origin", "0 0 330");
        e.set("air", "1");
        let id = d.insert_entity(e);
        let w = codes(&d, std::slice::from_ref(&pack));
        assert_eq!(w.len(), 1, "{w:?}");
        assert_eq!((w[0].code, w[0].level, w[0].entity), ("kit-air-twice", Level::Warning, Some(id.0)));
        assert!(w[0].message.contains("the map has 1 air spawner, and its components file addons/amxmodx/configs/gamemodes/components/ls_outpost.laststand.ini has 3 more"), "{}", w[0].message);
        assert!(codes(&d, &[]).is_empty(), "the map's own alone is fine");
        // through the live checks: the made-for mode's packs, by its id
        let mut m = d.clone();
        m.world.keys.push((MODES_KEY.into(), "laststand".into()));
        let asked = std::sync::Mutex::new(Vec::new());
        let all = issues_with(&m, std::slice::from_ref(&kit), &|mode: &str| {
            asked.lock().unwrap().push(mode.to_string());
            vec![pack.clone()]
        });
        assert_eq!(*asked.lock().unwrap(), vec![kit.mode.id.clone()]);
        assert!(all.iter().any(|i| i.code == "kit-air-twice"));
        // the game's files: the shipped folder and the player's own, the map's and the mode's
        let g = std::env::temp_dir().join(format!("ls-kitpacks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&g);
        for rel in ["addons/amxmodx/configs/gamemodes/components/ls_x.laststand.ini", "addons/amxmodx/configs/components/ls_x.ini", "addons/amxmodx/configs/components/ls_x.br.ini"] {
            std::fs::create_dir_all(g.join(rel).parent().unwrap()).unwrap();
            std::fs::write(g.join(rel), "ls_wave_spawner 0 0 330 air=1\n").unwrap();
        }
        let found: Vec<String> = packs_in(&g, "ls_x", "laststand").into_iter().map(|p| p.file).collect();
        assert_eq!(found, ["addons/amxmodx/configs/gamemodes/components/ls_x.laststand.ini", "addons/amxmodx/configs/components/ls_x.ini"]);
        assert!(packs_in(&g, "../ls_x", "laststand").is_empty() && packs_in(&g, "ls_x", "a/b").is_empty());
        let _ = std::fs::remove_dir_all(&g);
    }

    /// T-014: the components file is looked up under the name the map compiles to, the one the
    /// Components panel saves under: "My Outpost" -> my_outpost, or the project's own map name
    #[test]
    fn components_files_are_found_under_the_compiled_map_name() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let kit = parse(&std::fs::read_to_string(root.join("plugins/game/kits/laststand.kit.json")).unwrap()).unwrap();
        let g = std::env::temp_dir().join(format!("ls-kitpacks-name-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&g);
        let put = |map: &str| {
            let p = g.join(format!("addons/amxmodx/configs/components/{map}.{}.ini", kit.mode.id));
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "ls_wave_spawner 0 0 330 team=t air=1\n").unwrap();
        };
        let mut d = MapDocument::new();
        let mut e = Entity::new("ls_wave_spawner");
        e.set("origin", "0 0 8");
        e.set("team", "1");
        d.insert_entity(e);
        d.world.keys.push((MODES_KEY.into(), kit.mode.id.clone()));
        let no_air = |d: &MapDocument, name: &str| issues_in_game(d, name, std::slice::from_ref(&kit), Some(g.as_path())).iter().any(|i| i.code == "kit-no-air");
        assert!(no_air(&d, "My Outpost"), "no file yet");
        put("my_outpost");
        assert!(!no_air(&d, "My Outpost"), "the panel's my_outpost.<mode>.ini counts");
        // a mixed-case name compiles to lower case (ls_outpost.bsp), and the file is looked for so on Linux too
        assert!(no_air(&d, "LS_Outpost"));
        put("ls_outpost");
        assert!(!no_air(&d, "LS_Outpost"));
        // a project with its own map name: that name's file, not the document's
        d.editor.map_name = Some("LS_Base_edit".into());
        assert!(no_air(&d, "My Outpost"), "my_outpost isn't the map the game loads");
        put("LS_Base_edit");
        assert!(!no_air(&d, "My Outpost"));
        assert!(issues_in_game(&d, "My Outpost", std::slice::from_ref(&kit), None).iter().any(|i| i.code == "kit-no-air"), "no game: no files");
        let _ = std::fs::remove_dir_all(&g);
    }
}
