//! 2.0 (editor parity with Hammer 3.5 and J.A.C.K.) for agents: decals, the sky box, per-map
//! texture lights, path_corner chains and compile profiles, through the same routes the editor
//! page uses (tools/editor/parity.rs, tools/compileprofiles.rs). Same rules as editor_tools.rs:
//! reading is free; edits to the open map need "Allow changes" and are one undo step each;
//! deleting one of the person's compile profiles, or saving over one, asks them first.

use super::catalog::{ask, err, get, limit, none, obj, pick, post, s, vec3, Done, Kind, Spec};
use super::Ctx;
use crate::tools::compile::Stage;
use serde_json::{json, Value};

fn switches_prop(stage: &str) -> Value {
    json!({"type": "string", "description": format!("{stage}'s switches as typed, e.g. \"-bounce 4 -smooth 50\" (compile_profiles lists every switch with its range; checked one by one, a typo is refused)")})
}

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        // ---- reading -----------------------------------------------------------------
        Spec { name: "editor_decals", title: "Editor: decals", kind: Read,
            schema: || obj(json!({"search": {"type": "string", "description": "Words in the decal's name, e.g. blood, scorch, shot"}, "limit": {"type": "integer", "minimum": 1, "maximum": 500}}), &[]),
            description: "The decals in the game's decals.wad (name, width, height): what an infodecal's texture can be. Place one with editor_place_decal; the picture is GET /api/tools/editor/decal/<name>.png." },
        Spec { name: "editor_skies", title: "Editor: sky boxes", kind: Read, schema: none,
            description: "The sky boxes the map can use: each name in the game's gfx/env and in the map's own folders (from: game or map), which of its six sides are there (complete: all six; a missing side draws black in the game), and the map's current sky. Set it with editor_world {set: {skyname: <name>}}." },
        Spec { name: "editor_texlights", title: "Editor: texture lights", kind: Read, schema: none,
            description: "The open map's own texture lights (its info_texlights entity, read by the compiler's lighting stage): [{texture, value}] where value is a brightness or \"red green blue brightness\"; suggest lists textures the map uses that look like lights and have none yet. Change them with editor_set_texlights." },
        Spec { name: "compile_profiles", title: "Compiler: profiles and switches", kind: Read, schema: none,
            description: "The compile profiles: built in (Fast, Normal, Final) and the person's own, each with the stages it runs (VIS and RAD can be left out), its switches per stage and the command line each stage gets; every switch the bundled SDHLT takes per stage (csg, bsp, vis, rad) with what it takes (flag, int, number, choice, rgb, with ranges) and plain help; and the switches that aren't allowed, with why. compile_start {profile} compiles with one; Playtest in the editor uses the one picked in the Compile panel." },
        Spec { name: "compile_check_switches", title: "Compiler: check switches", kind: Read,
            schema: || obj(json!({"stage": {"type": "string", "enum": ["csg", "bsp", "vis", "rad"]}, "switches": switches_prop("The stage")}), &["stage", "switches"]),
            description: "Checks one stage's switches the way saving a profile does: ok with the arguments the program would get, or every problem in plain words (an unknown switch with the closest real one, a value out of range, a switch the app sets itself). Nothing is saved." },
        // ---- edits (one undo step each) ----------------------------------------------
        Spec { name: "editor_place_decal", title: "Editor: place a decal", kind: Change,
            schema: || obj(json!({"point": vec3("A point on the wall, floor or ceiling the decal goes on [x, y, z] (the game puts it on the surfaces round that point)"), "decal": {"type": "string", "description": "A name from editor_decals, e.g. {scorch1"}}), &["point", "decal"]),
            description: "Places an infodecal (a decal from decals.wad on a surface, as in the game) at point. Returns the new entity id; move it with editor_transform, change it with editor_set_keys (key texture), delete it with editor_delete." },
        Spec { name: "editor_path", title: "Editor: path_corner chains", kind: Change,
            schema: || obj(json!({
                "action": {"type": "string", "enum": ["add_next", "insert", "reverse"], "description": "add_next: a new corner after entity, named after it (path1 -> path2) and linked in (entity sets it off; it sets off what entity did); insert: a new corner halfway between entity and the corner it sets off; reverse: the whole chain entity is in runs the other way (a loop stays a loop)"},
                "entity": {"type": "integer", "description": "A path_corner or path_track id"},
                "at": vec3("add_next: where the new corner goes (default: one more step along the chain)")}), &["action", "entity"]),
            description: "Hammer's path tool and J.A.C.K.'s path commands for trains and moving things (func_train, func_tracktrain): add the next corner, insert one between two, reverse a chain. Duplicating one corner (editor_duplicate) also links the copy in after it." },
        Spec { name: "editor_set_texlights", title: "Editor: set texture lights", kind: Change,
            schema: || obj(json!({"lights": {"type": "array", "items": {"type": "object", "properties": {
                    "texture": {"type": "string", "description": "A texture name, e.g. +0~LIGHT3A"},
                    "brightness": {"type": "number", "minimum": 0, "description": "How bright (a few hundred to tens of thousands; 10000 is a strong ceiling light)"},
                    "color": {"type": "array", "items": {"type": "integer", "minimum": 0, "maximum": 255}, "minItems": 3, "maxItems": 3, "description": "Red, green, blue (leave out: the texture's own color)"}},
                "required": ["texture", "brightness"]}, "description": "Every texture light the map should have (the whole list: ones left out are removed; empty removes them all)"}}), &["lights"]),
            description: "Sets the open map's texture lights: faces with those textures give off light when the map is compiled (the compiler's info_texlights; the game never sees it). One undo step." },
        Spec { name: "compile_profile_save", title: "Compiler: save a profile", kind: Risky,
            schema: || obj(json!({
                "name": {"type": "string", "description": "1 to 40 letters, digits, spaces and - _ ( ) . , + ' (not Fast, Normal or Final)"},
                "note": {"type": "string"},
                "vis": {"type": "boolean", "description": "Run VIS (default true)"},
                "rad": {"type": "boolean", "description": "Run RAD (default true; off: the map is fully bright)"},
                "csg": switches_prop("CSG"), "bsp": switches_prop("BSP"), "vis_switches": switches_prop("VIS"), "rad_switches": switches_prop("RAD"),
                "replace": {"type": "boolean", "description": "Overwrite the person's profile of that name (asks the person first; default false: refused)"}}), &["name"]),
            description: "Saves a compile profile for the person (checked first: a typo or an out-of-range value is refused with why). It shows in the Compile panel beside Fast, Normal and Final. Saving over one of the person's own profiles (replace) asks them first: its stages, switches and note can't be brought back." },
        Spec { name: "compile_profile_delete", title: "Compiler: delete a profile", kind: Risky,
            schema: || obj(json!({"name": {"type": "string"}}), &["name"]),
            description: "Deletes one of the person's compile profiles. Asks the person first." },
    ]
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "editor_decals" => async {
            let v = get(ctx, "/api/tools/editor/decals").await?;
            let q = s(a, "search").unwrap_or("").to_ascii_lowercase();
            let n = limit(a, 200, 500);
            let all: Vec<Value> = v["decals"].as_array().into_iter().flatten().filter(|d| d["name"].as_str().unwrap_or("").contains(&q)).cloned().collect();
            Ok(json!({"decals": all.iter().take(n).collect::<Vec<_>>(), "count": all.len(), "wad": v["wad"], "noGame": v["noGame"]}))
        }
        .await,
        "editor_skies" => get(ctx, "/api/tools/editor/skies").await,
        "editor_texlights" => get(ctx, "/api/tools/editor/texlights").await,
        "compile_profiles" => get(ctx, "/api/tools/compile/profiles").await,
        "compile_check_switches" => {
            let stage = s(a, "stage").and_then(|x| Stage::ALL.into_iter().find(|st| st.id() == x));
            match stage {
                None => Err(err("stage must be csg, bsp, vis or rad.")),
                Some(st) => Ok(match crate::tools::compileprofiles::check(st, s(a, "switches").unwrap_or("")) {
                    Ok(args) => json!({"ok": true, "program": st.program(), "args": args}),
                    Err(errors) => json!({"ok": false, "program": st.program(), "errors": errors}),
                }),
            }
        }
        "editor_place_decal" => {
            let mut b = pick(a, &["point", "decal"]);
            b.insert("op".into(), json!("place_decal"));
            post(ctx, "/api/tools/editor/parity", Value::Object(b)).await
        }
        "editor_path" => {
            let mut b = pick(a, &["action", "entity", "at"]);
            b.insert("op".into(), json!("path"));
            post(ctx, "/api/tools/editor/parity", Value::Object(b)).await
        }
        "editor_set_texlights" => async {
            let mut lights = Vec::new();
            for l in a.get("lights").and_then(Value::as_array).ok_or_else(|| err("lights must be a list."))? {
                let t = l["texture"].as_str().ok_or_else(|| err("Each light needs a texture."))?;
                let b = l["brightness"].as_f64().filter(|b| b.is_finite() && *b >= 0.0).ok_or_else(|| err("Each light needs a brightness of 0 or more."))?;
                let value = match l.get("color").and_then(Value::as_array) {
                    Some(c) if c.len() == 3 && c.iter().all(|x| x.as_u64().is_some_and(|n| n <= 255)) => format!("{} {} {} {}", c[0], c[1], c[2], crate::editor::mapfile::fmt_num(b)),
                    Some(_) => return Err(err("color is [red, green, blue], each 0 to 255.")),
                    None => crate::editor::mapfile::fmt_num(b),
                };
                lights.push(json!([t, value]));
            }
            post(ctx, "/api/tools/editor/parity", json!({"op": "set_texlights", "lights": lights})).await
        }
        .await,
        "compile_profile_save" => async {
            let mut b = pick(a, &["name", "note", "replace"]);
            b.insert("stages".into(), json!({"vis": a.get("vis").and_then(Value::as_bool).unwrap_or(true), "rad": a.get("rad").and_then(Value::as_bool).unwrap_or(true)}));
            b.insert("switches".into(), json!({"csg": s(a, "csg").unwrap_or(""), "bsp": s(a, "bsp").unwrap_or(""), "vis": s(a, "vis_switches").unwrap_or(""), "rad": s(a, "rad_switches").unwrap_or("")}));
            // (S-015: one of the person's own replaced, as app_call asks too)
            if a.get("replace").and_then(Value::as_bool) == Some(true) {
                if let Some(name) = s(a, "name").and_then(crate::tools::compileprofiles::yours_named) {
                    ask(ctx, format!("An AI agent wants to save over your compile profile {} (its stages, switches and note are replaced). Allow it?", super::prompt::quoted(&name))).await?;
                }
            }
            post(ctx, "/api/tools/compile/profiles/save", Value::Object(b)).await
        }
        .await,
        "compile_profile_delete" => async {
            let n = s(a, "name").ok_or_else(|| err("name is the profile to delete."))?.to_string();
            ask(ctx, format!("An AI agent wants to delete your compile profile \"{}\". Allow it?", super::prompt::shown(&n, 60))).await?;
            post(ctx, "/api/tools/compile/profiles/delete", json!({"name": n})).await
        }
        .await,
        _ => return None,
    })
}
