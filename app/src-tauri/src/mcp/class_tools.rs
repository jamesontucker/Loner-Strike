//! Class Studio for agents (docs/MCP.md "Make a class with an agent"): player classes with every
//! setting the studio has (stats, weapons, abilities on the game's keys, passive triggers), the
//! visualizer as numbers, the checks, try-it in the running game and which modes offer them.
//! Same rules as catalog.rs and weapon_tools.rs: reading is free, making or changing one class is
//! a change, removing one and sending classes to servers ask the person first (as weapons do).
//! Publishing stays in the app.

use super::catalog::{ask, err, get, none, obj, post, s, Done, Kind, Spec};
use super::Ctx;
use serde_json::{json, Value};

fn name_prop() -> Value {
    json!({"type": "string", "description": "The class's name: small letters, digits and _ (24 at most), e.g. scout"})
}

fn class_prop() -> Value {
    json!({"type": "object", "description": "Keys to set, as class_read gives them: display, desc, model, health, armor, speed, gravity, jump, knockback, weapons, allow, forbid, team, side, role, bot, limit, modes...; abilities as [{behaviors, name, key, cd, uses, snd, fx, bot}], 16 at most, each key one ability (a second one on it, or key menu, goes on the in-game ability menu; menu_key picks the key that opens it) (or flat ability1, ability1_key...); passive triggers as triggers {on_spawn, fx_spawn...} (or flat). Left out: kept (or the template's / the defaults)"})
}

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "class_list", title: "Classes: list", kind: Read, schema: none,
            description: "The person's player classes (Class Studio, classes.ini) and the community's installed ones: name, shown name, a summary, their abilities; the templates (scout, tank, medic, jumper) a new one can start from; problems; and the schema (every key's range and choices, the ability keys and bot uses, the triggers, and Weapon Studio's behaviors and effects that abilities are made of)." },
        Spec { name: "class_read", title: "Classes: read one", kind: Read, schema: || obj(json!({"name": name_prop()}), &["name"]),
            description: "One class with every setting: stats, model, weapons given/allowed/forbidden (stock names, lsw:<custom weapon>, weapon classes in allow/forbid), its ability slots (three, or as many as it has up to 16: behaviors, name, key, cooldown, uses, sound, effects, how bots use it; abilityOn says the key each ends up on and menuOpens the ability menu's) and passive triggers, with its problems." },
        Spec { name: "class_create", title: "Classes: make one", kind: Change,
            schema: || obj(json!({"name": name_prop(), "from": {"type": "string", "description": "A template to start from: scout, tank, medic or jumper"}, "class": class_prop()}), &["name"]),
            description: "Makes a new class in classes.ini (refused when one of that name exists: use class_update), the others left as they are; checked first (errors stop it, notes come back). It loads with the next map; modes offer it once class_set_modes lists it." },
        Spec { name: "class_update", title: "Classes: change one", kind: Change,
            schema: || obj(json!({"name": name_prop(), "class": class_prop()}), &["name", "class"]),
            description: "Changes keys of one of the person's classes, the others left as they are; checked first (errors stop it, notes come back)." },
        Spec { name: "class_delete", title: "Classes: remove one", kind: Risky, schema: || obj(json!({"name": name_prop()}), &["name"]),
            description: "Removes one of the person's classes from classes.ini (refused while a mode's list, a Game Mode Studio mode or a map names it). Asks the person first." },
        Spec { name: "class_check", title: "Classes: check", kind: Read,
            schema: || obj(json!({"name": name_prop(), "from": {"type": "string", "description": "A template, for a new one"}, "class": class_prop()}), &["name"]),
            description: "Checks a class (saved, or with these keys over it, not saved) the way Save does: names and shown text, weapons, ability lists through Weapon Studio's behavior schema, effects, keys used twice, ranges; and its player model: the player's hitboxes (head, chest, stomach, arms, legs: missing ones are an error) and the animations the game plays (missing ones are named in a note)." },
        Spec { name: "class_viz", title: "Classes: the visualizer as data", kind: Read,
            schema: || obj(json!({"name": name_prop(), "class": class_prop()}), &[]),
            description: "What the studio's charts show, as numbers: run speed with a knife and a rifle, effective health against a rifle (and per weapon), jump height and time in the air, knockback, against a stock player and the other classes; and a 60 s ability timeline (each ability used as soon as it's ready, its active time and cooldown, uses per life, the passive timer)." },
        Spec { name: "class_try", title: "Classes: try it in the game", kind: Change, schema: || obj(json!({"name": name_prop()}), &["name"]),
            description: "Makes the person that class in the running game (Play or a local server with gm_classes), to try its abilities. The class must be saved and the map loaded after the save." },
        Spec { name: "class_send", title: "Classes: send to servers", kind: Risky,
            schema: || obj(json!({"servers": {"type": "array", "items": {"type": "string"}, "description": "Server ids (class_servers lists them)"}, "classes": {"type": "array", "items": name_prop()}, "remove": {"type": "array", "items": name_prop()}, "modes": {"type": "boolean", "description": "Also turn them on there, in the modes they're on in on this computer (default false). The server's own lists keep their entries"}}), &["servers"]),
            description: "Sends classes (with their files and the custom weapons they carry) to the person's servers, or takes them off (and out of its modes' lists). A class is off in a mode until its list names it: modes adds them. Asks the person first, naming the modes." },
        Spec { name: "class_servers", title: "Classes: servers", kind: Read, schema: none,
            description: "The person's servers and which of their classes each has (up to date, changed, missing)." },
        Spec { name: "class_modes", title: "Classes: which modes offer them", kind: Read, schema: none,
            description: "Each mode of the game with its class list (<mode>.classes.ini): how players get one (pick: menu, team, random, forced; when: spawn or round; change: next or now) and which classes for which team. A mode without a list offers none." },
        Spec { name: "class_set_modes", title: "Classes: set a mode's classes", kind: Change,
            schema: || obj(json!({
                "mode": {"type": "string", "description": "A mode id (class_modes lists them)"},
                "pick": {"type": "string", "enum": ["menu", "team", "random", "forced"]},
                "when": {"type": "string", "enum": ["spawn", "round"]},
                "change": {"type": "string", "enum": ["next", "now"]},
                "classes": {"type": "array", "items": {"type": "object", "properties": {"class": {"type": "string"}, "team": {"type": "string", "enum": ["any", "t", "ct"]}}, "required": ["class"]}, "description": "The classes it offers and to which team; empty: the mode offers none"}
            }), &["mode", "classes"]),
            description: "Sets which classes a mode offers and how players get them (writes <mode>.classes.ini; an empty list takes the file away). Game Mode Studio modes keep their list in the graph (its classes field) instead." },
    ]
}

/// A class's row for the list.
fn row(c: &Value) -> Value {
    let abilities: Vec<Value> = c["abilities"].as_array().into_iter().flatten().filter(|a| a["behaviors"].as_str().is_some_and(|b| !b.is_empty())).map(|a| json!({"name": a["name"], "key": a["key"], "behaviors": a["behaviors"]})).collect();
    json!({"name": c["name"], "display": c["display"], "summary": c["summary"], "abilities": abilities, "from": c.get("from")})
}

fn names(v: &[Value]) -> Vec<&str> {
    v.iter().filter_map(Value::as_str).collect()
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "class_list" => async {
            let v = get(ctx, "/api/tools/classes").await?;
            Ok(json!({
                "file": v["file"],
                "classes": v["classes"].as_array().into_iter().flatten().map(row).collect::<Vec<_>>(),
                "installed": v["installed"].as_array().into_iter().flatten().map(row).collect::<Vec<_>>(),
                "templates": v["templates"].as_array().into_iter().flatten().map(row).collect::<Vec<_>>(),
                "weapons": v["weapons"],
                "problems": v["problems"],
                "schema": v["limits"],
            }))
        }
        .await,
        "class_read" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the class's name."))?;
            let v = get(ctx, "/api/tools/classes").await?;
            let mut c = v["classes"].as_array().into_iter().flatten().chain(v["installed"].as_array().into_iter().flatten()).find(|c| c["name"].as_str() == Some(n)).cloned().ok_or_else(|| err(format!("There's no class called {n} (class_list lists them).")))?;
            let problems: Vec<Value> = v["problems"].as_array().into_iter().flatten().filter(|p| p["at"].as_str() == Some(n)).cloned().collect();
            c["problems"] = json!(problems);
            Ok(c)
        }
        .await,
        "class_create" | "class_update" => async {
            // (names in files are small letters: the app lowers what it's given)
            let low = s(a, "name").ok_or_else(|| err("Say the class's name."))?.trim().to_ascii_lowercase();
            let n = low.as_str();
            let given = match a.get("class") {
                Some(c) if c.is_object() => c.clone(),
                None if name == "class_create" => json!({}),
                _ => return Err(err("class is an object of keys to set.")),
            };
            let v = get(ctx, "/api/tools/classes").await?;
            let mine = v["classes"].as_array().into_iter().flatten().any(|c| c["name"].as_str() == Some(n));
            let theirs = v["installed"].as_array().into_iter().flatten().any(|c| c["name"].as_str() == Some(n));
            if theirs {
                return Err(err(format!("{n} came from Community: it's read only (remix it in the app to change a copy).")));
            }
            if name == "class_create" && mine {
                return Err(err(format!("There's already a class called {n}: change it with class_update, or pick another name.")));
            }
            if name == "class_update" && !mine {
                return Err(err(format!("There's no class of yours called {n} (class_create makes one).")));
            }
            post(ctx, "/api/tools/classes/one", json!({"name": n, "class": given, "from": s(a, "from").unwrap_or("")})).await
        }
        .await,
        "class_delete" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the class's name."))?;
            ask(ctx, format!("An AI agent wants to remove your class {} from classes.ini. Allow it?", super::prompt::quoted(n))).await?;
            post(ctx, "/api/tools/classes/one", json!({"name": n, "remove": true})).await
        }
        .await,
        "class_check" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the class's name."))?;
            let mut body = json!({"name": n, "from": s(a, "from").unwrap_or("")});
            body["class"] = a.get("class").filter(|c| c.is_object()).cloned().unwrap_or_else(|| json!({}));
            post(ctx, "/api/tools/classes/check", body).await
        }
        .await,
        "class_viz" => async {
            let mut body = json!({"name": s(a, "name").unwrap_or("")});
            if let Some(c) = a.get("class").filter(|c| c.is_object()) {
                body["class"] = c.clone();
            }
            post(ctx, "/api/tools/classes/viz", body).await
        }
        .await,
        "class_try" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the class's name."))?;
            post(ctx, "/api/tools/classes/try", json!({"name": n})).await
        }
        .await,
        "class_servers" => get(ctx, "/api/tools/classes/servers").await,
        "class_send" => async {
            let list = |k: &str| a.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
            let (servers, classes, remove) = (list("servers"), list("classes"), list("remove"));
            if servers.is_empty() {
                return Err(err("Say which servers (class_servers lists them)."));
            }
            // (all names, so what's asked is all there is)
            if servers.iter().chain(&classes).chain(&remove).any(|v| !v.is_string()) {
                return Err(err("servers, classes and remove are lists of names."));
            }
            let on = super::catalog::server_names(ctx, &names(&servers)).await;
            let mut what = vec![];
            if !classes.is_empty() {
                what.push(format!("send the classes {} (their files and custom weapons go there too)", super::prompt::listed(names(&classes))));
            }
            if !remove.is_empty() {
                what.push(format!("take off the classes {}", super::prompt::listed(names(&remove))));
            }
            if what.is_empty() {
                return Err(err("Say which classes to send or take off."));
            }
            let modes = a.get("modes").and_then(Value::as_bool).unwrap_or(false);
            let (lists, plans) = super::catalog::send_plan(ctx, "classes", &names(&servers), &names(&classes), &names(&remove), modes).await;
            let lists = if lists.is_empty() { String::new() } else { format!(" ({})", lists.join("; ")) };
            ask(ctx, format!("An AI agent wants to {}: {on}{lists}. Allow it?", what.join(" and "))).await?;
            post(ctx, "/api/tools/classes/send", json!({"servers": servers, "classes": classes, "remove": remove, "modes": modes, "plans": plans})).await
        }
        .await,
        "class_modes" => get(ctx, "/api/tools/classes/modes").await,
        "class_set_modes" => async {
            let mode = s(a, "mode").ok_or_else(|| err("Say which mode (class_modes lists them)."))?;
            let classes = a.get("classes").and_then(Value::as_array).cloned().unwrap_or_default();
            let mut body = json!({"mode": mode, "classes": classes, "reset": classes.is_empty()});
            for k in ["pick", "when", "change"] {
                if let Some(v) = s(a, k) {
                    body[k] = json!(v);
                }
            }
            post(ctx, "/api/tools/classes/modes/save", body).await
        }
        .await,
        _ => return None,
    })
}
