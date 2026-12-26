//! Weapon Studio for agents (docs/MCP.md "Make a weapon with an agent"): custom weapons, items and
//! power-ups with every setting the studio has, the visualizer as numbers, file checks, test-fire
//! in the running game, send to servers and share. Same rules as catalog.rs: reading is free,
//! saving one weapon is a change, removing, sending and publishing ask the person first.
//! A weapon's logic graph is a Game Mode Studio graph (id lsw_<name>, mode.weapon = name): the
//! studio_* tools edit it.

use super::catalog::{ask, err, get, none, obj, post, s, Done, Kind, Spec};
use super::Ctx;
use serde_json::{json, Value};

fn name_prop() -> Value {
    json!({"type": "string", "description": "The weapon's name: small letters, digits and _ (24 at most), e.g. translocator"})
}

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "weapon_list", title: "Weapons: list", kind: Read, schema: none,
            description: "The person's custom weapons, items and power-ups (Weapon Studio, weapons.ini) and the community's installed ones: name, shown name, kind (weapon or item), role, base, a summary, problems; and the templates (examples) a new one can start from." },
        Spec { name: "weapon_read", title: "Weapons: read one", kind: Read, schema: || obj(json!({"name": name_prop()}), &["name"]),
            description: "One weapon with every setting: the base keys (damage, rate, clip, spread, projectile, models, sounds, cost...) and `more`, the creative layer (effects fx_<event>, physics proj_*, bullet extras, behaviors on_<trigger>, item keys). weapon_schema says what each key takes." },
        Spec { name: "weapon_schema", title: "Weapons: every setting", kind: Read, schema: none,
            description: "Every key a weapon takes, with ranges and choices: the base keys and the creative layer (effect kinds and their keys, behaviors and theirs, triggers, effect events), plus the safety caps. Lists are written `kind key=value ... | kind ...` (| between entries)." },
        Spec { name: "weapon_save", title: "Weapons: save one", kind: Change,
            schema: || obj(json!({"name": name_prop(), "weapon": {"type": "object", "description": "Keys to set, as weapon_read gives them (flat, or creative-layer keys under more); left out: kept (or the template's / the defaults for a new one)"}, "from": {"type": "string", "description": "A template to start a new one from (weapon_list's templates), e.g. translocator"}}), &["name", "weapon"]),
            description: "Saves one weapon into weapons.ini, the others left as they are; checked against the game's limits first (errors stop it; notes come back). It loads with the next map." },
        Spec { name: "weapon_delete", title: "Weapons: remove one", kind: Risky, schema: || obj(json!({"name": name_prop()}), &["name"]),
            description: "Removes one of the person's weapons from weapons.ini. Asks the person first." },
        Spec { name: "weapon_visualize", title: "Weapons: the visualizer as data", kind: Read,
            schema: || obj(json!({"name": name_prop(), "weapon": {"type": "object", "description": "A weapon not saved yet (keys as weapon_save takes), instead of name"}, "pitch": {"type": "number", "description": "Aim up in degrees for the projectile path (default 10)"}, "wall": {"type": "number", "description": "A wall this many units ahead (default 1500)"}}), &[]),
            description: "What the studio's charts show, as numbers: spread points (degrees), a 6 s timeline of shots and reloads, damage and shots to kill by distance and hit area, damage per second, and for a projectile its path in a side view with bounces, sticks and splits (children too)." },
        Spec { name: "weapon_check_file", title: "Weapons: check a file", kind: Read,
            schema: || obj(json!({"path": {"type": "string", "description": "A game path: models/....mdl, sprites/....spr, or a sound (with or without sound/)"}, "slot": {"type": "string", "description": "The key it's for: model_v, model_p, model_w, proj_model, model_item, hud, snd_fire, snd_reload, snd_use, fx"}, "weapon": name_prop()}), &["path", "slot"]),
            description: "Checks a file a weapon names: there, its header and version, a first-person model's idle/shoot/reload/draw sequences against its base's, a sprite's header, size limits; and whether it's the game's own (stock) or custom (it travels with the weapon). Import files with the Content Browser's import tools first; sounds are converted there." },
        Spec { name: "weapon_models", title: "Weapons: models to pick", kind: Read,
            schema: || obj(json!({"q": {"type": "string", "description": "Only models whose path has this (e.g. v_, custom/, ak47)"}, "slot": {"type": "string", "description": "v, p or w: only models named for that slot (v_..., p_..., w_...)"}}), &[]),
            description: "The models a weapon can name (the studio's model picker): every model in the game's folders, with slot (v, p or w by its name), kind (game, hl: Half-Life's, custom), yours (one the person added: it can be replaced by importing a file of the same name with replace: true, or removed with weapon_remove_model) and usedBy (the weapons naming it)." },
        Spec { name: "weapon_remove_model", title: "Weapons: remove a model you added", kind: Risky,
            schema: || obj(json!({"path": {"type": "string", "description": "The model's game path, as weapon_models gives it (one marked yours), e.g. models/custom/v_disc.mdl"}}), &["path"]),
            description: "Removes a model the person added (weapon_models marks them yours) from the game, with its textures file; the game's own and downloaded ones can't be. Weapons naming it go back to their base's own model until another is picked. Asks the person first, naming them." },
        Spec { name: "weapon_test_fire", title: "Weapons: try it in the game", kind: Change, schema: || obj(json!({"name": name_prop()}), &["name"]),
            description: "Puts the weapon in the person's hands in the running game (Play or a local server with gm_customweapons), to try. The weapon must be saved and the map loaded after the save." },
        Spec { name: "weapon_send", title: "Weapons: send to servers", kind: Risky,
            schema: || obj(json!({"servers": {"type": "array", "items": {"type": "string"}, "description": "Server ids (weapon_servers lists them)"}, "weapons": {"type": "array", "items": name_prop()}, "remove": {"type": "array", "items": name_prop()}, "modes": {"type": "boolean", "description": "Also turn them on there, in the modes they're on in on this computer (default false). The server's own lists keep their entries"}}), &["servers"]),
            description: "Sends weapons (with their files and logic) to the person's servers, or takes them off (and out of its modes' lists). A weapon is off in a mode until its list names it: modes adds them. Asks the person first, naming the modes." },
        Spec { name: "weapon_servers", title: "Weapons: servers", kind: Read, schema: none,
            description: "The person's servers and which of their weapons each has (up to date, changed, missing)." },
        Spec { name: "weapon_balance", title: "Weapons: balance test with bots", kind: Risky,
            schema: || obj(json!({"name": name_prop(), "against": {"type": "array", "items": {"type": "string"}, "description": "Stock weapons to pit it against (1 to 4), e.g. [\"ak47\", \"m4a1\"]"}, "map": {"type": "string", "description": "A map with a nav (default de_dust2)"}, "mode": {"type": "string", "description": "A round-based mode id (default classic)"}, "runs": {"type": "integer", "description": "Runs at each skill (1 to 10, default 2)"}, "skills": {"type": "array", "items": {"type": "integer"}, "description": "Bot skills, 0 Easy to 3 Expert (default [1])"}, "minutes": {"type": "integer", "description": "Minutes a run (default 5)"}, "bots": {"type": "integer", "description": "Bots (default 10)"}}), &["name", "against"]),
            description: "Pits a custom weapon against stock ones with bots on a hidden server (the Mode balance tester): every round one side holds it and the other a stock weapon, sides swapping. Starts the test and returns its id; weapon_balance_result reads it. Heavy on the CPU; asks the person first." },
        Spec { name: "weapon_balance_result", title: "Weapons: balance test results", kind: Read,
            schema: || obj(json!({"id": {"type": "string", "description": "The test's id (weapon_balance gives it); left out: the newest weapon test"}}), &[]),
            description: "A weapon balance test's numbers per weapon: rounds, kills, deaths, K/D, median time to kill (seconds from the first hit), win share with its 80 % interval, and a lean (stronger, weaker, even, unsure, few), with the run's progress while it's going." },
        Spec { name: "weapon_share_check", title: "Weapons: ready to share?", kind: Read, schema: || obj(json!({"name": name_prop()}), &["name"]),
            description: "Whether a weapon can be shared on Community: the files that go with it, the weapons it needs (split children, mode switches), its logic graph, and anything in the way. Publishing itself is done in the app (it needs a preview picture and the person's GameBanana account)." },
    ]
}

fn names(v: &[Value]) -> Vec<&str> {
    v.iter().filter_map(Value::as_str).collect()
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "weapon_list" => async {
            let v = get(ctx, "/api/tools/weapons").await?;
            let row = |w: &Value| json!({"name": w["name"], "display": w["display"], "kind": w["more"]["kind"].as_str().unwrap_or("weapon"), "role": w["more"]["role"].as_str().unwrap_or("gun"), "part": w["more"]["part"] == "1", "base": w["picked"]["base"], "summary": w["summary"], "from": w.get("from")});
            Ok(json!({
                "file": v["file"],
                "weapons": v["weapons"].as_array().into_iter().flatten().map(row).collect::<Vec<_>>(),
                "installed": v["installed"].as_array().into_iter().flatten().map(row).collect::<Vec<_>>(),
                "templates": v["templates"].as_array().into_iter().flatten().map(|t| json!({"name": t["name"], "display": t["display"], "withLogic": t.get("logic").is_some()})).collect::<Vec<_>>(),
                "problems": v["problems"],
            }))
        }
        .await,
        "weapon_read" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the weapon's name."))?;
            let v = get(ctx, "/api/tools/weapons").await?;
            let mut w = v["weapons"].as_array().into_iter().flatten().chain(v["installed"].as_array().into_iter().flatten()).find(|w| w["name"].as_str() == Some(n)).cloned().ok_or_else(|| err(format!("There's no weapon called {n} (weapon_list lists them).")))?;
            let problems: Vec<Value> = v["problems"].as_array().into_iter().flatten().filter(|p| p["at"].as_str() == Some(n)).cloned().collect();
            w["problems"] = json!(problems);
            Ok(w)
        }
        .await,
        "weapon_schema" => async {
            let v = get(ctx, "/api/tools/weapons").await?;
            Ok(json!({"limits": v["limits"], "bases": v["bases"]}))
        }
        .await,
        "weapon_save" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the weapon's name."))?;
            let given = a.get("weapon").filter(|w| w.is_object()).cloned().ok_or_else(|| err("weapon is an object of keys to set."))?;
            post(ctx, "/api/tools/weapons/one", json!({"name": n, "weapon": given, "from": s(a, "from").unwrap_or("")})).await
        }
        .await,
        "weapon_delete" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the weapon's name."))?;
            ask(ctx, format!("An AI agent wants to remove your custom weapon {} from weapons.ini. Allow it?", super::prompt::quoted(n))).await?;
            post(ctx, "/api/tools/weapons/one", json!({"name": n, "remove": true})).await
        }
        .await,
        "weapon_visualize" => async {
            let mut body = json!({"name": s(a, "name").unwrap_or("")});
            if let Some(w) = a.get("weapon").filter(|w| w.is_object()) {
                body["weapon"] = w.clone();
            }
            for k in ["pitch", "wall"] {
                if let Some(x) = a.get(k).and_then(Value::as_f64) {
                    body[k] = json!(x);
                }
            }
            post(ctx, "/api/tools/weapons/viz", body).await
        }
        .await,
        "weapon_check_file" => async {
            let p = s(a, "path").ok_or_else(|| err("Say the file's path."))?;
            post(ctx, "/api/tools/weapons/asset-check", json!({"path": p, "slot": s(a, "slot").unwrap_or("model_w"), "weapon": s(a, "weapon").unwrap_or("")})).await
        }
        .await,
        "weapon_models" => async {
            let v = get(ctx, "/api/tools/weapons/models").await?;
            let q = s(a, "q").unwrap_or("").to_ascii_lowercase();
            let slot = s(a, "slot").unwrap_or("");
            let list: Vec<Value> = v["models"].as_array().into_iter().flatten().filter(|m| m["path"].as_str().is_some_and(|p| p.to_ascii_lowercase().contains(&q)) && (slot.is_empty() || m["slot"].as_str() == Some(slot))).cloned().collect();
            let n = list.len();
            Ok(json!({"models": list.into_iter().take(400).collect::<Vec<_>>(), "count": n, "more": n > 400}))
        }
        .await,
        "weapon_remove_model" => async {
            let p = s(a, "path").ok_or_else(|| err("Say the model's path (weapon_models lists them)."))?;
            let v = get(ctx, "/api/tools/weapons/models").await?;
            let m = v["models"].as_array().into_iter().flatten().find(|m| m["path"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(p))).cloned().ok_or_else(|| err(format!("There's no model {p} in the game (weapon_models lists them).")))?;
            if m["yours"] != json!(true) {
                return Err(err(format!("{p} isn't one the person added: only those can be removed.")));
            }
            let used: Vec<String> = m["usedBy"].as_array().into_iter().flatten().filter_map(|w| w["name"].as_str().map(String::from)).collect();
            let uses = if used.is_empty() { String::new() } else { format!(" The weapons {} use it and go back to their base's own model.", super::prompt::listed(used.iter().map(String::as_str))) };
            // (every file that goes: its own textures and sequence files too)
            let files: Vec<String> = m["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(String::from)).collect();
            let files = if files.is_empty() { vec![p.to_string()] } else { files };
            ask(ctx, format!("An AI agent wants to remove the model {} you added from your game: the files {} go (each is backed up).{uses} Allow it?", super::prompt::quoted(p), super::prompt::listed(files.iter().map(String::as_str)))).await?;
            post(ctx, "/api/tools/assets/remove", json!({"kind": "model", "path": m["path"]})).await
        }
        .await,
        "weapon_test_fire" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the weapon's name."))?;
            post(ctx, "/api/tools/weapons/give", json!({"name": n})).await
        }
        .await,
        "weapon_servers" => get(ctx, "/api/tools/weapons/servers").await,
        "weapon_send" => async {
            let list = |k: &str| a.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
            let (servers, weapons, remove) = (list("servers"), list("weapons"), list("remove"));
            if servers.is_empty() {
                return Err(err("Say which servers (weapon_servers lists them)."));
            }
            // (all names, so what's asked is all there is)
            if servers.iter().chain(&weapons).chain(&remove).any(|v| !v.is_string()) {
                return Err(err("servers, weapons and remove are lists of names."));
            }
            let on = super::catalog::server_names(ctx, &names(&servers)).await;
            let mut what = vec![];
            if !weapons.is_empty() {
                what.push(format!("send the weapons {} (their files go there too)", super::prompt::listed(names(&weapons))));
            }
            if !remove.is_empty() {
                what.push(format!("take off the weapons {}", super::prompt::listed(names(&remove))));
            }
            if what.is_empty() {
                return Err(err("Say which weapons to send or take off."));
            }
            let modes = a.get("modes").and_then(Value::as_bool).unwrap_or(false);
            let (lists, plans) = super::catalog::send_plan(ctx, "weapons", &names(&servers), &names(&weapons), &names(&remove), modes).await;
            let lists = if lists.is_empty() { String::new() } else { format!(" ({})", lists.join("; ")) };
            ask(ctx, format!("An AI agent wants to {}: {on}{lists}. Allow it?", what.join(" and "))).await?;
            post(ctx, "/api/tools/weapons/send", json!({"servers": servers, "weapons": weapons, "remove": remove, "modes": modes, "plans": plans})).await
        }
        .await,
        "weapon_balance" => async {
            let n = s(a, "name").ok_or_else(|| err("Say the weapon's name."))?;
            let against = a.get("against").and_then(Value::as_array).cloned().unwrap_or_default();
            if against.is_empty() {
                return Err(err("Say which stock weapons to pit it against (against: [\"ak47\"])."));
            }
            let num = |k: &str, d: u64| a.get(k).and_then(Value::as_u64).unwrap_or(d);
            let body = json!({
                "map": s(a, "map").unwrap_or("de_dust2"), "mode": s(a, "mode").unwrap_or("classic"),
                "weapon": n, "against": against, "runs": num("runs", 2), "minutes": num("minutes", 5), "bots": num("bots", 10),
                "skills": a.get("skills").and_then(Value::as_array).cloned().unwrap_or_else(|| vec![json!(1)]),
            });
            ask(ctx, format!("An AI agent wants to run a weapon balance test of {n} with bots on a hidden server (heavy on the CPU for a few minutes each run). Allow it?")).await?;
            post(ctx, "/api/tools/balance/start", body).await
        }
        .await,
        "weapon_balance_result" => async {
            let v = get(ctx, "/api/tools/balance/reports").await?;
            let id = s(a, "id");
            let rep = v["reports"].as_array().into_iter().flatten().find(|r| !r["weapons"].is_null() && id.map_or(true, |i| r["id"].as_str() == Some(i))).cloned();
            let progress = get(ctx, "/api/tools/health/progress").await.unwrap_or(Value::Null);
            match rep {
                Some(r) => Ok(json!({"id": r["id"], "map": r["map"], "mode": r["mode"], "when": r["when"], "endedEarly": r["endedEarly"], "weapons": r["weapons"], "overall": r["overall"], "running": progress["run"]})),
                None => Ok(json!({"report": null, "running": progress["run"], "note": "No weapon test with that id yet: it may still be running (see running)."})),
            }
        }
        .await,
        "weapon_share_check" => async {
            let n = s(a, "name").filter(|n| !n.is_empty() && n.len() <= 24 && n.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')).ok_or_else(|| err("Say the weapon's name (small letters, digits and _)."))?;
            get(ctx, &format!("/api/tools/community/publish-weapon/{n}")).await
        }
        .await,
        _ => return None,
    })
}
