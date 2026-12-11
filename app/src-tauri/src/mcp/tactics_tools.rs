//! Tactics for agents (tools/tactics.rs): the plans and playbooks people make for a map's bots, in
//! maps/<map>.lsp. Reading is free; saving asks the person, as hints_save does.

use super::catalog::{ask, err, get, map_arg, map_prop, obj, post, Done, Kind, Spec};
use super::Ctx;
use serde_json::{json, Value};

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "tactics_read", title: "Tactics: read a map's plans", kind: Read, schema: || obj(json!({"map": map_prop()}), &["map"]),
            description: "The plans made for a map's bots (the Tactics page): plans {name, side t or ct, opts, groups [{name, count, opts, stops [{at [x,y,z], opts}], post}], finish, otherwise, lines}, books (which plan in which round), saved throws, the limits, and ready-made templates. opts are settings as text: a stop's do (go, wait, hold), throw (flash, smoke, he or #<saved throw id>, commas), for, until; a plan's when (any, pistol, broke), often (rarely, normal, often, never) and modes (game mode ids, commas; none: normal rounds). In a mode that plays its own way T and CT are its sides: Hide and Seek (hns) hiders T and seekers CT, Jailbreak prisoners T and guards CT, Base Builder builders CT (the last stop is where they build), Last Stand defenders CT, Zombie Plague humans CT; for Battle Royale (br, br_duo, br_squads) either side, each group being one squad's drop and then its loot route." },
        Spec { name: "tactics_save", title: "Tactics: save a map's plans", kind: Risky,
            schema: || obj(json!({
                "map": map_prop(),
                "plans": {"type": "array", "items": {"type": "object"}, "maxItems": 64, "description": "Every plan the map should have, as tactics_read gives them (these replace the ones there; keep opts and lines you don't know)"},
                "books": {"type": "array", "items": {"type": "object"}, "description": "Every playbook, as tactics_read gives them: {side, order, lines [{slot: pistol, won, lost, gun, slump or last, plan}]}"},
            }), &["map", "plans", "books"]),
            description: "Saves a map's plans and playbooks, replacing the ones there (saved throws are kept). Asks the person first. Bots use them from the next round. Read with tactics_read, change the lists, save them whole: if the person has the map open in Tactics with unsaved changes, their next save replaces these." },
    ]
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "tactics_read" => async {
            let m = map_arg(a)?;
            let mut v = get(ctx, &format!("/api/tools/tactics/{m}")).await?;
            // (where the file is on this computer isn't the agent's business)
            if let Some(o) = v.as_object_mut() {
                o.remove("file");
            }
            Ok(v)
        }
        .await,
        "tactics_save" => async {
            let m = map_arg(a)?;
            let list = |k: &str| a.get(k).and_then(Value::as_array).cloned().ok_or_else(|| err(format!("{k} is the map's whole list of them (tactics_read gives it; [] for none).")));
            let (plans, books) = (list("plans")?, list("books")?);
            let n = plans.len();
            let what = if n == 0 { format!("remove every bot plan from {m}") } else { format!("save {n} bot plan(s) for {m}, replacing the ones there") };
            ask(ctx, format!("An AI agent wants to {what}. Bots use them from the next round. Allow it?")).await?;
            let mut v = post(ctx, &format!("/api/tools/tactics/{m}/save"), json!({"plans": plans, "books": books})).await?;
            if let Some(o) = v.as_object_mut() {
                o.remove("file");
            }
            Ok(v)
        }
        .await,
        _ => return None,
    })
}
