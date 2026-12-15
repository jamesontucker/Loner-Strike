//! Practice for agents (practice/mod.rs): drills, the grenade lineup library, starting a drill,
//! actions in a running drill, session results with the mistakes list, and Career off-nights.
//! "Set up smoke practice on inferno banana, then tell me which lineups I miss most" works with
//! these alone: practice_lineups (pick the lineup), practice_start, then practice_sessions.

use super::catalog::{ask, err, get, map_arg, map_prop, obj, post, Done, Kind, Spec};
use super::Ctx;
use serde_json::{json, Value};

fn id_arg(a: &Value, k: &str) -> Result<String, super::catalog::Fail> {
    let v = a.get(k).and_then(Value::as_str).unwrap_or("");
    if v.is_empty() || v.len() > 80 || !v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err(err(format!("{k} is an id from the lists (letters, digits, - and _).")));
    }
    Ok(v.to_string())
}

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "practice_overview", title: "Practice: what's there", kind: Read, schema: || obj(json!({}), &[]),
            description: "Play > Practice at a glance: the kinds of drill (grenades, aim, targets, dm, prefire, retake, execute, custom), every drill (built-in and the person's: id, name, kind, map or * for any map), maps with lineup and route counts, the last session, whether a practice game runs now, and Career off-night status (the host's Career: off-nights left this week; co-op clans joined)." },
        Spec { name: "practice_lineups", title: "Practice: a map's grenade lineups", kind: Read, schema: || obj(json!({"map": map_prop()}), &["map"]),
            description: "The grenade lineups for a map: id, kind (smoke, flash, he), how (stand, duck, jump, run), name, tip, at [x,y,z] (where to stand), view [pitch, yaw], land [x,y,z], r (counts as landed within r units), source (era = fit from 2008-09 pro demos and checked by an exact rethrow on our map, with n = times pros threw it; book; mine = the person's /savethrow; community), from/to callouts, the plans that use it, and the person's record (tries, landed, best distance). Also the map's mistakes list (lineups missed most...)." },
        Spec { name: "practice_drills", title: "Practice: drills in full", kind: Read, schema: || obj(json!({}), &[]),
            description: "Every drill in full (the drill format): kind, map, tools, loadout, rules (timer, score, goal, reset, order, respawn, hs_only, bot settings, retake sizes ct/t, warmup phases...), bots [{x,y,z,yaw,pitch,stance,move,fight,react_ms,team,weapon,order,name,site}], spawns, plants (retake bomb spots), plan (executes), lineups. Built-in ones can't change; copy one under a new id to make your own." },
        Spec { name: "practice_placed", title: "Practice: spots placed in game", kind: Read,
            schema: || obj(json!({"map": {"type": "string", "description": "Only this map's (optional)"}}), &[]),
            description: "Bot spots, spawns and bomb spots the person saved in game for the practice builder (F3 > Build a drill here, or .place_bot ct, .place_spawn t, .place_plant a): {bots [{map,x,y,z,yaw,pitch,stance,team}], spawns [{map,x,y,z,yaw,team}], plants [{map,x,y,z,site}]}. Put them into a drill with practice_drill_save." },
        Spec { name: "practice_drill_save", title: "Practice: save a drill", kind: Risky,
            schema: || obj(json!({"drill": {"type": "object", "description": "A whole drill as practice_drills gives them (a new id makes a new one; the id of one of the person's drills replaces it; built-in ids can't be used). Spots belong to one map: set map first."}}), &["drill"]),
            description: "Saves one of the person's own practice drills (a practice builder drill: map, bot spots and spawns, weapons and equipment, timers, scoring and the reset rule). It shows on the Practice page and can be started with practice_start. Saving under the id of one of the person's drills replaces it, so that asks the person first; a new id doesn't." },
        Spec { name: "practice_start", title: "Practice: start a drill", kind: Risky,
            schema: || obj(json!({
                "drill": {"type": "string", "description": "The drill's id (practice_overview lists them)"},
                "map": {"type": "string", "description": "The map, for a drill made for any map (map *)"},
                "lineup": {"type": "integer", "description": "Grenades: the lineup id to start on (practice_lineups)"},
                "site": {"type": "string", "enum": ["a", "b"], "description": "Prefire and retakes on any map: the bomb site (none: A for prefire, both for retakes)"},
                "plan": {"type": "string", "description": "Executes: the plan to run (practice_plans lists them)"},
                "side": {"type": "string", "enum": ["t", "ct"], "description": "Executes: your side"},
                "style": {"type": "string", "enum": ["rush", "awp", "slow", "fakes", "plain"], "description": "Executes: how the other side plays (a sparring style's era book)"},
                "dryrun": {"type": "boolean", "description": "Executes: a dry run (the other side stands still)"},
            }), &["drill"]),
            description: "Starts the person's game in a practice drill on a map (or switches a running game to it). Asks the person first. In the game F3 opens the drill's menu." },
        Spec { name: "practice_plans", title: "Practice: plans an execute can run", kind: Read, schema: || obj(json!({"map": map_prop()}), &["map"]),
            description: "The plans an execute drill can run on a map, by side (the person's Tactics plans; a side with none: the plain era book), and the sparring styles the other side can play. Needs the map's nav and bomb sites." },
        Spec { name: "practice_do", title: "Practice: act in the running drill", kind: Change,
            schema: || obj(json!({
                "action": {"type": "string", "description": "rethrow, back, next, prev, lineup (arg: id), save (arg: name), clear, show, preview, trail, flashcheck, noclip, god, reset, skip, weapon (arg: ak47...), bots_more, bots_less, move (arg: hold|strafe|rush|peek), speed (arg: 0-4), pattern, jump, crouch, look, armor (arg: none|kevlar|helmet), hs, fight, respawn_fast, regen, refill, range (arg: n 3), oneside, level (arg: 1-4), light, metronome (arg: bpm), challenge (arg: kills), tap, nospread, pen, reload, dmg_bots (arg: %), dmg_you (arg: %), targets (arg: fast|grid|intensive|reflex|burst|angles|sliding|tracking, or 'amount 50'...), stop, end"},
                "arg": {"type": "string", "description": "The action's argument, if it takes one"},
            }), &["action"]),
            description: "Does one thing in the person's running practice drill, for them (as the in-game menu would): rethrow the last grenade, go to the next lineup, reset the route, change the bots, start a target drill... Only while a practice game runs." },
        Spec { name: "practice_sessions", title: "Practice: results and mistakes", kind: Read,
            schema: || obj(json!({"map": {"type": "string", "description": "Only this map's sessions (optional)"}}), &[]),
            description: "Practice results: the last sessions (drill, kind, map, minutes and active minutes, throws and landed, kills, head %, hit %, stopped-shot %, taps and bursts, reaction and time to damage medians, retake rounds won/lost, whether it can count as a Career off-night and whether it did), the mistakes list (lineups missed most, prefire spots that kill you or are slow, retakes lost with time left, shooting while moving, low head share, spraying), and weekly trends." },
        Spec { name: "practice_session", title: "Practice: one session in full", kind: Read, schema: || obj(json!({"id": {"type": "string"}}), &["id"]),
            description: "One practice session as the game wrote it (every lineup, spot, reaction, run time and flash), with its summary." },
        Spec { name: "practice_offnight", title: "Practice: count a session as an off-night", kind: Risky,
            schema: || obj(json!({
                "session": {"type": "string", "description": "The session id (practice_sessions); it needs 10+ active minutes"},
                "joined": {"type": "string", "description": "A co-op clan the person joined as a friend (its id); leave out for the person's own Career"},
            }), &["session"]),
            description: "Counts a practice session of 10+ minutes of active practice as a Career off-night for the person's own player: aim (+0.05 form) or, for grenade practice, utility; at most two a week, each session once. Asks the person first." },
    ]
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "practice_overview" => get(ctx, "/api/practice").await,
        "practice_lineups" => async {
            let m = map_arg(a)?;
            get(ctx, &format!("/api/practice/lineups/{m}")).await
        }
        .await,
        "practice_drills" => get(ctx, "/api/practice/drills").await,
        "practice_plans" => async {
            let m = map_arg(a)?;
            get(ctx, &format!("/api/practice/plans/{m}")).await
        }
        .await,
        "practice_placed" => async {
            match a.get("map").and_then(Value::as_str) {
                Some(m) if crate::practice::drill::valid_map(m) && m != "*" => get(ctx, &format!("/api/practice/placed?map={m}")).await,
                Some(_) => Err(err("map is a map name (like de_dust2).")),
                None => get(ctx, "/api/practice/placed").await,
            }
        }
        .await,
        "practice_drill_save" => async {
            let d = a.get("drill").filter(|d| d.is_object()).cloned().ok_or_else(|| err("drill is a whole drill object (practice_drills shows them)."))?;
            // (R-039: one of the person's own replaced, as app_call asks too)
            if let Some(name) = d.get("id").and_then(Value::as_str).and_then(crate::practice::drill::yours_named) {
                ask(ctx, format!("An AI agent wants to save over your practice drill {} (the drill you have with that id is replaced). Allow it?", super::prompt::quoted(&name))).await?;
            }
            post(ctx, "/api/practice/drills/save", d).await
        }
        .await,
        "practice_start" => async {
            let d = id_arg(a, "drill")?;
            let map = a.get("map").and_then(Value::as_str).map(str::to_string);
            if let Some(m) = &map {
                if !crate::practice::drill::valid_map(m) || m == "*" {
                    return Err(err("map is a map name (like de_dust2)."));
                }
            }
            let lineup = a.get("lineup").and_then(Value::as_u64);
            let pick = |k: &str, ok: &[&str]| a.get(k).and_then(Value::as_str).filter(|v| ok.contains(v)).map(str::to_string);
            let site = pick("site", &["a", "b"]);
            let side = pick("side", &["t", "ct"]);
            let style = pick("style", &["rush", "awp", "slow", "fakes", "plain"]);
            let plan: Option<String> = a.get("plan").and_then(Value::as_str).map(|p| p.chars().filter(|c| !c.is_control()).take(40).collect());
            let dryrun = a.get("dryrun").and_then(Value::as_bool);
            let on = map.as_deref().map(|m| format!(" on {m}")).unwrap_or_default();
            ask(ctx, format!("An AI agent wants to start your game in the practice drill \"{d}\"{on}. Allow it?")).await?;
            post(ctx, "/api/practice/start", json!({"drill": d, "map": map, "lineup": lineup, "site": site, "plan": plan, "side": side, "style": style, "dryrun": dryrun})).await
        }
        .await,
        "practice_do" => async {
            let action = a.get("action").and_then(Value::as_str).unwrap_or("").to_string();
            if !crate::practice::ACTIONS.contains(&action.as_str()) {
                return Err(err("action is one of the practice actions (see the tool's description)."));
            }
            let arg = a.get("arg").and_then(Value::as_str).unwrap_or("").to_string();
            post(ctx, "/api/practice/do", json!({"action": action, "arg": arg})).await
        }
        .await,
        "practice_sessions" => async {
            match a.get("map").and_then(Value::as_str) {
                Some(m) if crate::practice::drill::valid_map(m) && m != "*" => get(ctx, &format!("/api/practice/sessions?map={m}")).await,
                Some(_) => Err(err("map is a map name (like de_dust2).")),
                None => get(ctx, "/api/practice/sessions").await,
            }
        }
        .await,
        "practice_session" => async {
            let id = id_arg(a, "id")?;
            get(ctx, &format!("/api/practice/sessions/{id}")).await
        }
        .await,
        "practice_offnight" => async {
            let s = id_arg(a, "session")?;
            let joined = match a.get("joined").and_then(Value::as_str) {
                Some(_) => Some(id_arg(a, "joined")?),
                None => None,
            };
            let whose = if joined.is_some() { "your player in a co-op clan you joined" } else { "your own player in your Career" };
            ask(ctx, format!("An AI agent wants to count practice session {s} as a Career off-night for {whose} (+0.05 form, or utility for grenade practice; two a week). Allow it?")).await?;
            post(ctx, "/api/practice/offnight", json!({"session": s, "joined": joined})).await
        }
        .await,
        _ => return None,
    })
}
