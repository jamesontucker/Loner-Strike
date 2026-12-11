//! Tactics for agents (tools/tactics.rs): the plans and playbooks people make for a map's bots, in
//! maps/<map>.lsp. Reading is free; saving asks the person, as hints_save does.

use super::catalog::{ask, err, get, map_arg, map_prop, obj, post, Done, Kind, Spec};
use super::Ctx;
use crate::tools::tactics::format;
use serde_json::{json, Value};

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "tactics_read", title: "Tactics: read a map's plans", kind: Read, schema: || obj(json!({"map": map_prop()}), &["map"]),
            description: "The plans made for a map's bots (the Tactics page): plans {name, side t or ct (another word: another mode's side, e.g. seekers), opts, groups [{name, count, opts, who, stops [{at [x,y,z], opts}], post}], finish, otherwise, lines}, books (which plan in which round), saved throws {name, opts {id, kind, at, land, how}} (made in a game with /savethrow), limits {plans, groups, stops, finish, book, name}, skipped (lines that couldn't be read: a save leaves them out), newer (made by a newer Loner-Strike: keep what you don't know) and ready-made templates. opts are settings as text: a stop's do (go, wait, hold), throw (flash, smoke, he or #<saved throw id>, up to 3, commas), for (seconds), until (seconds into the round), group (a wait for one group, 1-based), or (contact, kill, smoke: ends a wait early), on=contact (a hold keeps its throw for the first enemy), yaw; a group's for, job, gun, pri, need, move=walk, knife=1, rotate=never; a plan's when (any, pistol, broke), often (rarely, normal, often, never = only when called), buy, min, limit, deadline, extras, modes. The first stop of a group is where it sets off; stops are snapped to the bots' nav, and a stop the nav has no way to is moved by the bots to the nearest spot they can reach (250 units at most) or skipped. How the plans did in games: app_call GET /api/tools/tactics/<map>/results. Plans that came with the map: GET /api/tools/tactics/<map>/shared, added with POST /api/tools/tactics/<map>/shared/add (asks)." },
        Spec { name: "tactics_save", title: "Tactics: save a map's plans", kind: Risky,
            schema: || obj(json!({
                "map": map_prop(),
                "plans": {"type": "array", "items": {"type": "object"}, "maxItems": format::MAX_PLANS, "description": "Every plan the map should have, as tactics_read gives them (these replace the ones there; keep opts and lines you don't know, and plans of other modes' sides)"},
                "books": {"type": "array", "items": {"type": "object"}, "description": "Every playbook, as tactics_read gives them: {side, order, lines [{slot: pistol, won, lost, gun, slump or last, plan}]} (a plan name of the side, \"\" for a round of normal play)"},
                "delete_throws": {"type": "array", "items": {"type": "string"}, "description": "Ids of saved throws to delete (a stop's throw=#<id> that names one goes with it only if you take it out of the plans too)"},
                "rename_throws": {"type": "object", "additionalProperties": {"type": "string"}, "description": "New names for saved throws, by id: {\"3\": \"Xbox smoke\"} (plans name a throw by its id, so they keep using it)"},
            }), &["map", "plans", "books"]),
            description: "Saves a map's plans and playbooks, replacing the ones there (saved throws are kept unless delete_throws names them). Asks the person first. Bots use them from the next round. Read with tactics_read, change the lists, save them whole: if the person has the map open in Tactics with unsaved changes, their next save replaces these. Answers the file as it is now (what the bots read)." },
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
            let gone: Vec<String> = match a.get("delete_throws") {
                None | Some(Value::Null) => vec![],
                Some(v) => v.as_array().filter(|l| l.iter().all(Value::is_string)).map(|l| l.iter().filter_map(Value::as_str).map(String::from).collect()).ok_or_else(|| err("delete_throws is a list of saved throw ids (strings)."))?,
            };
            let names = match a.get("rename_throws") {
                None | Some(Value::Null) => json!({}),
                Some(v) if v.as_object().is_some_and(|o| o.values().all(Value::is_string)) => v.clone(),
                Some(_) => return Err(err("rename_throws is {id: new name}, names as strings.")),
            };
            let n = plans.len();
            let mut what = if n == 0 { format!("remove every bot plan from {m}") } else { format!("save {n} bot plan(s) for {m}, replacing the ones there") };
            if !gone.is_empty() {
                what.push_str(&format!(", and delete saved throw(s) {}", gone.join(", ")));
            }
            ask(ctx, format!("An AI agent wants to {what}. Bots use them from the next round. Allow it?")).await?;
            let mut v = post(ctx, &format!("/api/tools/tactics/{m}/save"), json!({"plans": plans, "books": books, "delete_throws": gone, "rename_throws": names})).await?;
            if let Some(o) = v.as_object_mut() {
                o.remove("file");
            }
            Ok(v)
        }
        .await,
        _ => return None,
    })
}
