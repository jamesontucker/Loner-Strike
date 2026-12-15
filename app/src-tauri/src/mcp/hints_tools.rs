//! Map hints for agents (tools/hints.rs): the marks a person, or an imported waypoint file,
//! puts on a map for the bot brain (camp, sniper, hold, button, jump, duck, avoid, route, base),
//! kept in maps/<map>.lsh next to the nav. The Nav fixer's and the Map editor's Hints layer edit
//! the same file. Reading is free; saving and importing ask the person, as app_call does.

use super::catalog::{ask, err, get, map_arg, map_prop, obj, post, s, Done, Kind, Spec};
use super::Ctx;
use serde_json::{json, Value};

/// The kinds a hint can be (tools/hints.rs KINDS), with what each does for the bots.
pub(super) const KINDS: &[(&str, &str)] = &[
    ("camp", "a spot to hold from cover (yaw: where to look)"),
    ("sniper", "a spot for a scoped rifle (yaw)"),
    ("hold", "a point defending bots stand near (r: how far, yaw)"),
    ("use", "a button bots press to get past (r; ent: its model *N or name when the nearest isn't it)"),
    ("jump", "bots jump here moving that way (yaw)"),
    ("duck", "bots crouch through here (r)"),
    ("avoid", "bots take another way round if there is one (r)"),
    ("route", "a way bots like: 2 to 64 points, paths along it cost a bit less (r)"),
    ("base", "a Base spot: where Base Builder's bots build (w and l: a box of walls on open ground that size, its door facing yaw; without them the bots use the walls there)"),
];

pub(super) fn hint_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "kind": {"type": "string", "enum": KINDS.iter().map(|k| k.0).collect::<Vec<_>>(), "description": KINDS.iter().map(|(k, d)| format!("{k}: {d}")).collect::<Vec<_>>().join(" | ")},
            "pts": {"type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}, "description": "[[x, y, z]]: one point; a route 2 to 64 in order"},
            "r": {"type": "number", "minimum": 8, "maximum": 4096, "description": "How far it reaches (units)"},
            "yaw": {"type": "number", "description": "Which way to look or jump; base: the side its door is on, to the nearest quarter turn (degrees, GoldSrc: 0 east, 90 north)"},
            "team": {"type": "string", "enum": ["t", "ct"], "description": "Only that side uses it"},
            "w": {"type": "number", "minimum": 128, "maximum": 512, "description": "base: the box's width, across the way its door faces (units)"},
            "l": {"type": "number", "minimum": 128, "maximum": 512, "description": "base: the box's length, along the way its door faces (units)"},
            "ent": {"type": "string", "description": "use: the button's model (*12) or name"},
            "note": {"type": "string"},
        },
        "required": ["kind", "pts"],
        "additionalProperties": false,
    })
}

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "hints_read", title: "Map hints: read", kind: Read, schema: || obj(json!({"map": map_prop()}), &["map"]),
            description: "The map's bot hints (maps/<map>.lsh, the Hints layer of the Nav fixer and Map editor): each hint's kind, points, size, direction, team and note, plus lines the file has that were skipped. Hints only steer bots on top of the nav; the brain reads them at map start (bot_ls_hints 1, the default), and Base Builder's plugin the Base spots (base)." },
        Spec { name: "hints_save", title: "Map hints: save", kind: Risky,
            schema: || obj(json!({"map": map_prop(), "hints": {"type": "array", "items": hint_schema(), "maxItems": 2000, "description": "The map's whole list of hints (it replaces the file; [] removes it)"}}), &["map", "hints"]),
            description: "Saves the map's whole list of hints (replaces maps/<map>.lsh; an empty list removes it, and the map plays as it does without). Checked like the page checks them. Asks the person first. Bots use them from the next map start. If the Nav fixer or Map editor has unsaved hint edits for this map, saving there later replaces these: read with hints_read, change the list, save it whole." },
        Spec { name: "hints_import", title: "Map hints: import waypoints", kind: Risky,
            schema: || obj(json!({"map": map_prop(), "name": {"type": "string", "description": "The waypoint file's name, e.g. de_dust2.pwf (its extension helps tell the format)"}, "data": {"type": "string", "description": "The file's bytes, base64 (a file of 2 MB at most)"}}), &["map", "name", "data"]),
            description: "Turns a SyPB, YaPB (graph), E-Bot or PODBot waypoint file into hints for the map: the format, how many waypoints, the hints it makes (camp, sniper, jump, duck, button, route...) and counts. Nothing is saved: pass the hints (with any already there from hints_read) to hints_save. Asks the person first." },
    ]
}

/// The saved hints of a map in a few numbers (editor_state, map_nav_summary); null when the
/// map isn't one the tools can find (a new editor map).
pub async fn summary(ctx: &Ctx, map: &str) -> Value {
    match get(ctx, &format!("/api/tools/hints/{map}")).await {
        Ok(v) => {
            let mut by: std::collections::BTreeMap<String, usize> = Default::default();
            for h in v["hints"].as_array().into_iter().flatten() {
                *by.entry(h["kind"].as_str().unwrap_or("?").to_string()).or_default() += 1;
            }
            json!({"exists": v["exists"], "count": by.values().sum::<usize>(), "byKind": by, "skipped": v["skipped"].as_array().map(Vec::len).unwrap_or(0)})
        }
        Err(_) => Value::Null,
    }
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "hints_read" => async {
            let m = map_arg(a)?;
            let mut v = get(ctx, &format!("/api/tools/hints/{m}")).await?;
            // (where the file is on this computer isn't the agent's business)
            if let Some(o) = v.as_object_mut() {
                o.remove("file");
            }
            Ok(v)
        }
        .await,
        "hints_save" => async {
            let m = map_arg(a)?;
            let hints = a.get("hints").and_then(Value::as_array).ok_or_else(|| err("hints is the map's whole list of hints ([] removes the file)."))?;
            let n = hints.len();
            let what = if n == 0 { format!("remove all bot hints from {m}") } else { format!("save {n} bot hint(s) for {m}, replacing its hints file") };
            ask(ctx, format!("An AI agent wants to {what}. Bots use them from the next map start. Allow it?")).await?;
            let mut v = post(ctx, &format!("/api/tools/hints/{m}/save"), json!({"hints": hints})).await?;
            if let Some(o) = v.as_object_mut() {
                o.remove("file");
            }
            Ok(v)
        }
        .await,
        "hints_import" => async {
            let m = map_arg(a)?;
            // (R-056: a plain file name, shown in quotes in the question)
            let file = s(a, "name").filter(|n| !n.is_empty() && n.len() <= 128 && !n.contains(['/', '\\']) && !n.chars().any(super::prompt::hidden)).ok_or_else(|| err("name is the waypoint file's name, e.g. de_dust2.pwf."))?;
            let data = s(a, "data").filter(|d| !d.is_empty()).ok_or_else(|| err("data is the file's bytes, base64."))?;
            if data.len() > crate::tools::hints::MAX_WAYPOINT_FILE / 3 * 4 + 4 {
                return Err(err("That file is too big for a waypoint file (2 MB at most)."));
            }
            ask(ctx, format!("An AI agent wants to read the waypoint file {} into bot hints for {m}. Nothing is saved yet. Allow it?", super::prompt::quoted(file))).await?;
            post(ctx, &format!("/api/tools/hints/{m}/import"), json!({"name": file, "data": data})).await
        }
        .await,
        _ => return None,
    })
}
