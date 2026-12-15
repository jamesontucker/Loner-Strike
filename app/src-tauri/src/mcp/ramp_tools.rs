//! Surf ramps for agents (tools/editor/ramps.rs, editor/ramp.rs): the map editor's Ramp tool.
//! Reading is free (the ramps on the open map, a preview of any settings); making, editing or
//! keeping a ramp as plain brushes are plain changes to the open map, one undo step each.

use super::catalog::{err, get, obj, post, Done, Kind, Spec};
use super::Ctx;
use serde_json::{json, Value};

fn spec_schema() -> Value {
    let point = json!({"type": "object", "properties": {
        "at": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": "[x, y, z]: the top middle of the ramp here (GoldSrc units, Z up)"},
        "bank": {"type": "number", "minimum": -30, "maximum": 30, "description": "Twist in degrees: positive leans the ramp to its right (right face steeper, left flatter); blended between points"},
        "radius": {"type": "number", "minimum": 0, "description": "curve arcs: how round this corner is (0: sharp; a sharp corner is refused unless it barely turns)"}},
        "required": ["at"], "additionalProperties": false});
    let tex = |what: &str| json!({"type": "string", "description": format!("Texture for {what} (editor_textures lists them; default OUT_WALL5)")});
    json!({"type": "object", "description": "A ramp's settings (all but points have defaults)", "properties": {
        "points": {"type": "array", "items": point, "minItems": 2, "maxItems": 64, "description": "The path, in order: control points along the ramp's top"},
        "curve": {"type": "string", "enum": ["spline", "arcs"], "description": "spline (default): a smooth curve through every point; arcs: straight runs joined by round corners of each point's radius"},
        "angle": {"type": "number", "minimum": 46, "maximum": 80, "description": "The surf faces' slope in degrees from level (default 55; 45.6 or flatter can be stood on, so it's refused)"},
        "width": {"type": "number", "minimum": 32, "maximum": 8192, "description": "Width across (default 512)"},
        "height": {"type": "number", "minimum": 16, "maximum": 8192, "description": "Top to bottom (default 384); at least what the faces drop at this width and angle"},
        "lip": {"type": "number", "minimum": 0, "description": "A flat strip along the top (default 0: a sharp top edge)"},
        "sides": {"type": "string", "enum": ["both", "left", "right"], "description": "Which faces are surf faces (default both; one-sided ramps have a wall on the other side)"},
        "segments": {"type": "integer", "minimum": 1, "maximum": 64, "description": "Pieces in each curve (default 8); straight stretches are always one piece"},
        "grid": {"type": "integer", "enum": [1, 2, 4, 8, 16], "description": "Corners are rounded to this grid (default 1)"},
        "clip": {"type": "boolean", "description": "A thin CLIP layer over the surf faces (default off)"},
        "clip_lift": {"type": "number", "minimum": 1, "maximum": 16, "description": "How far the clip layer sits above the faces (default 1)"},
        "cap": {"type": "string", "enum": ["none", "start", "end", "both"], "description": "End caps: the end slopes down instead of a flat wall (default none)"},
        "cap_length": {"type": "number", "minimum": 0, "maximum": 4096, "description": "How far an end cap reaches (0: as far as keeps the surf angle)"},
        "textures": {"type": "object", "properties": {"surf": tex("the surf faces"), "lip": tex("the lip"), "under": tex("the sides under the faces, the bottom and a one-sided ramp's back"), "ends": tex("the ends")}, "additionalProperties": false}},
        "required": ["points"], "additionalProperties": false})
}

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "editor_ramps", title: "Editor: surf ramps", kind: Read, schema: || obj(json!({}), &[]),
            description: "The surf ramps on the open map (made with the Ramp tool) and how surfable its joints are. ramps [{group (its id for edit), name, spec (its settings, moved along when the ramp was moved as a whole), state (same: brushes are what the settings make; moved; changed: edited by hand since, so editing replaces those edits), brushes, cost {brushes, faces, drawnFaces, clipnodes, planes}, angle [lowest, highest] (the real surf angles after rounding), joints, length, notes, seams near it}], and for the whole map: surfFaces, exactJoints (joints where both pieces share every corner), seams [{brush, other, at, step, kind step|corners}] (steps are where surfers get stopped dead: a ramp bug) and offGrid (ramp brushes at a joint with corners between whole units)." },
        Spec { name: "editor_ramp_preview", title: "Editor: preview a surf ramp", kind: Read,
            schema: || obj(json!({"spec": spec_schema(), "group": {"type": "integer", "description": "The ramp being edited (its own brushes are left out of the map's budget)"}}), &["spec"]),
            description: "What a surf ramp with these settings would be, without changing the map: pieces [{kind ramp|clip|cap, faces [{role surf|lip|under|ends|joint|clip, texture, points}]}], joints, angle [lowest, highest] after rounding to the grid, walkable (a part can be stood on), rounding (how far rounding moved a corner at most), notes, path, length, cost, and budget {bars [{name brushes|faces|clipnodes, ramp, map, max, percent, status}], tips}. An error says what to change (a curve too tight for the width, too short for the angle...)." },
        Spec { name: "editor_ramp_add", title: "Editor: add a surf ramp", kind: Change,
            schema: || obj(json!({"spec": spec_schema(), "name": {"type": "string", "description": "Its name in the Outline (default \"Surf ramp\")"}}), &["spec"]),
            description: "Makes a surf ramp along a path as one undo step: GoldSrc brushes with surf faces too steep to stand on, every joint between pieces sharing its corners exactly on whole units (no ramp bugs from seams). It's one object (a group holding its settings): editor_ramp_edit changes it later, after a save and reopen too; the compilers see plain brushes. Returns group and created.brushes. Try editor_ramp_preview first to see the cost and any problem." },
        Spec { name: "editor_ramp_edit", title: "Editor: change a surf ramp", kind: Change,
            schema: || obj(json!({"group": {"type": "integer", "description": "The ramp's group id (editor_ramps)"}, "spec": spec_schema(), "name": {"type": "string", "description": "A new name (optional)"},
                "replace_hand_edits": {"type": "boolean", "description": "The ramp's brushes were changed by hand since (state changed): make it again anyway, replacing those edits (default false: refused)"}}), &["group", "spec"]),
            description: "Makes a surf ramp again from new settings (all of them: start from its spec in editor_ramps), one undo step; its brush ids are used again in order. Refused when its brushes were edited by hand since unless replace_hand_edits." },
        Spec { name: "editor_ramp_keep_brushes", title: "Editor: keep a surf ramp as brushes", kind: Change,
            schema: || obj(json!({"group": {"type": "integer", "description": "The ramp's group id"}}), &["group"]),
            description: "Stops a surf ramp being a ramp: its brushes stay (still grouped) and can be edited by hand freely, but the Ramp tool can't change it any more. One undo step." },
    ]
}

fn qs(v: &str) -> String {
    v.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn body(op: &str, a: &Value, keys: &[&str]) -> Value {
    let mut m = super::catalog::pick(a, keys);
    m.insert("op".into(), json!(op));
    Value::Object(m)
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "editor_ramps" => get(ctx, "/api/tools/editor/ramps").await,
        "editor_ramp_preview" => async {
            let spec = a.get("spec").filter(|s| s.is_object()).ok_or_else(|| err("spec is the ramp's settings (an object with points)."))?;
            let mut path = format!("/api/tools/editor/ramp/preview?spec={}", qs(&spec.to_string()));
            if let Some(g) = a.get("group").and_then(Value::as_u64) {
                path.push_str(&format!("&group={g}"));
            }
            get(ctx, &path).await
        }
        .await,
        "editor_ramp_add" => post(ctx, "/api/tools/editor/ramp", body("add", a, &["spec", "name"])).await,
        "editor_ramp_edit" => post(ctx, "/api/tools/editor/ramp", body("edit", a, &["group", "spec", "name", "replace_hand_edits"])).await,
        "editor_ramp_keep_brushes" => post(ctx, "/api/tools/editor/ramp", body("keep_brushes", a, &["group"])).await,
        _ => return None,
    })
}
