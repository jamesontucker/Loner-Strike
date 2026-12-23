//! Tactics for agents (tools/tactics.rs): the plans and playbooks people make for a map's bots, in
//! maps/<map>.lsp. Reading is free; saving asks the person, as hints_save does. The built-in playbooks (era and
//! mode books) are read with tactics_builtin, read-only.

use super::catalog::{ask, err, get, map_arg, map_prop, obj, post, Done, Kind, Spec};
use super::prompt;
use super::Ctx;
use crate::tools::tactics::format;
use serde_json::{json, Value};

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "tactics_read", title: "Tactics: read a map's plans", kind: Read, schema: || obj(json!({"map": map_prop()}), &["map"]),
            description: "The plans made for a map's bots (the Tactics page): plans {name, side t or ct (another word: another mode's side, e.g. seekers), opts, groups [{name, count, opts, who, stops [{at [x,y,z], opts}], post}], finish, otherwise, lines}, books (which plan in which round), saved throws {name, opts {id, kind, at, land, how}} (made in a game with /savethrow), limits {plans, groups, stops, finish, book, name}, skipped (lines that couldn't be read: a save leaves them out), newer (made by a newer Loner-Strike: keep what you don't know) and ready-made templates. opts are settings as text: a stop's do (go, wait, hold), throw (flash, smoke, he or #<saved throw id>, up to 3, commas), for (seconds), until (seconds into the round), group (a wait for one group, 1-based), or (contact, kill, smoke: ends a wait early), on=contact (a hold keeps its throw for the first enemy), yaw; a group's for, job, gun, pri, need, move=walk, knife=1, rotate=never; a plan's when (any, pistol, broke), often (rarely, normal, often, never = only when called), buy, min, limit, deadline, extras, modes. The first stop of a group is where it sets off; stops are snapped to the bots' nav, and a stop the nav has no way to is moved by the bots to the nearest spot they can reach (250 units at most) or skipped. How the plans did in games: app_call GET /api/tools/tactics/<map>/results. Plans that came with the map: GET /api/tools/tactics/<map>/shared, added with POST /api/tools/tactics/<map>/shared/add (asks). In a mode that plays its own way T and CT are its sides: Hide and Seek (hns) hiders T and seekers CT, Jailbreak prisoners T and guards CT, Base Builder builders CT (the last stop is where they build), Last Stand defenders CT, Zombie Plague humans CT; for Battle Royale (br, br_duo, br_squads) either side, each group being one squad's drop and then its loot route. A map without plans of its own can still have the app's built-in mode book (hns_floppytown, hns_2k12, jail_rehab, bb_aztec, br_valley, br_port: tested plans for their mode) or era playbook (de_dust2, de_inferno, de_nuke and the other classic maps): not in this answer, read them with tactics_builtin. replace: what the map's own plans replace of the built-in playbook: sides (the default) only on the sides they're for (plans for T only: CT keeps the built-in plans), both: on both sides (a side with none of the person's plans then plays without plans)." },
        Spec { name: "tactics_builtin", title: "Tactics: read a map's built-in playbook", kind: Read,
            schema: || obj(json!({"map": map_prop(), "version": {"type": "string", "enum": ["pro", "main"], "description": "Only this version of an era playbook (pro: the whole book; main: the simpler Main-level one). Default: both (large: dust2 has about 100 plans a version)"}}), &["map"]),
            description: "The playbook that comes with Loner-Strike for a map, read-only (the Tactics page's Built in list): kind era (the CS 1.6 era playbooks from team-tactics research and 2008 league demos, on the classic de_ maps, and in Condition Zero its own _cz versions with the 1.6 map's book, `of`), mode (a mode plan book: hns_floppytown, hns_2k12, jail_rehab, bb_aztec, br_valley, br_port) or none. Era: sides {t, ct} (only sides proven in A/B tests ship; a side that doesn't is played by plain bots without plans), versions {pro, main: {plans, books}} in tactics_read's shape (books: which plan in which round: slot pistol, won (after winning the pistol: anti-eco), lost (after losing it: force buy), gun, slump, last), installed {pro, main} (the files are beside the map in the game), playing: which version bots play now on this map, from the Bot style setting (gm_botstyle) the next game starts with: pro for Locked in (5) and Gods (7), main for Matchmaking (2) and LAN party (9), none for every other style (those bots play without plans where you have none). Mode: mode {plans, books} (each plan's modes= says the mode). own: the map's own Tactics file (maps/<map>.lsp) has a plan or playbook line; ownSides {t, ct}: the sides it has them for. The person's plans replace the built-in book a side at a time: a side with plans of their own plays only those, the other side keeps the built-in plans (never mixed within a side). replace: sides (that default) or both (the file's \"Your plans replace: Both sides\": once it has plans, the built-in book is off for BOTH sides, and a side with none of the person's plans plays without plans; set with tactics_save's replace). A file with only saved throws (/savethrow) leaves the book on for both sides. offers {t, ct}: the side's built-in plans would play now with none of the person's (shipped, played by the bot style, beside the map); plays {t, ct}: what each side's bots play on this map now: own, builtin or none (plain bots). plansOff: Bots use tactics is off (bot_ls_plans 0): no plans at all. Career nights play their own files: your clan plays your Tactics plans for each side that has some, else its era book at its division's level; the other clans their era book by their style, year and division. To make a built-in plan the person's own, copy it (with its follow-ups: finish, else and `if` lines name other plans of the side) into tactics_save's plans, with the book lines naming it if wanted." },
        Spec { name: "tactics_save", title: "Tactics: save a map's plans", kind: Risky,
            schema: || obj(json!({
                "map": map_prop(),
                "plans": {"type": "array", "items": {"type": "object"}, "maxItems": format::MAX_PLANS, "description": "Every plan the map should have, as tactics_read gives them (these replace the ones there; keep opts and lines you don't know, and plans of other modes' sides)"},
                "books": {"type": "array", "items": {"type": "object"}, "description": "Every playbook, as tactics_read gives them: {side, order, lines [{slot: pistol, won, lost, gun, slump or last, plan}]} (a plan name of the side, \"\" for a round of normal play)"},
                "delete_throws": {"type": "array", "items": {"type": "string"}, "description": "Ids of saved throws to delete (a stop's throw=#<id> that names one goes with it only if you take it out of the plans too)"},
                "rename_throws": {"type": "object", "additionalProperties": {"type": "string"}, "description": "New names for saved throws, by id: {\"3\": \"Xbox smoke\"} (plans name a throw by its id, so they keep using it)"},
                "replace": {"type": "string", "enum": format::REPLACE, "description": "What the map's plans replace of the built-in playbook (era or mode book): sides = only on the sides they're for, the other side keeps the built-in plans; both = on both sides, a side without plans here plays plain bots. Leave it out to keep what the file says (tactics_read's replace)"},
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
        "tactics_builtin" => async {
            let m = map_arg(a)?;
            let q = match a.get("version").and_then(Value::as_str) {
                None => String::new(),
                Some(w @ ("pro" | "main")) => format!("?version={w}"),
                Some(_) => return Err(err("version is pro or main (or leave it out for both).")),
            };
            get(ctx, &format!("/api/tools/tactics/{m}/builtin{q}")).await
        }
        .await,
        "tactics_save" => async {
            let m = map_arg(a)?;
            let list = |k: &str| a.get(k).and_then(Value::as_array).cloned().ok_or_else(|| err(format!("{k} is the map's whole list of them (tactics_read gives it; [] for none).")));
            let (plans, books) = (list("plans")?, list("books")?);
            let (gone, names) = throw_edits(a)?;
            let replace = match a.get("replace") {
                None | Some(Value::Null) => None,
                Some(Value::String(r)) if format::REPLACE.contains(&r.as_str()) => Some(r.clone()),
                Some(_) => return Err(err("replace is sides (the map's plans replace the built-in ones only on their sides) or both (on both sides), or leave it out to keep the file's.")),
            };
            let n = plans.len();
            let mut what = if n == 0 { format!("remove every bot plan from {m}") } else { format!("save {n} bot plan(s) for {m}, replacing the ones there") };
            match replace.as_deref() {
                Some("both") => what.push_str(", with its plans replacing the built-in ones on both sides"),
                Some(_) => what.push_str(", with its plans replacing the built-in ones only on their sides"),
                None => {}
            }
            // (the throws by their names in the map's file now: nothing the agent wrote goes in the question but the new names, shown plainly)
            if !gone.is_empty() || !names.is_empty() {
                let now = get(ctx, &format!("/api/tools/tactics/{m}")).await?;
                what.push_str(&throws_said(&now, &gone, &names)?);
            }
            ask(ctx, format!("An AI agent wants to {what}. Bots use them from the next round. Allow it?")).await?;
            let mut v = post(ctx, &format!("/api/tools/tactics/{m}/save"), {
                let mut body = json!({"plans": plans, "books": books, "delete_throws": gone, "rename_throws": names.into_iter().collect::<serde_json::Map<String, Value>>()});
                if let Some(r) = replace {
                    body["replace"] = json!(r);
                }
                body
            }).await?;
            if let Some(o) = v.as_object_mut() {
                o.remove("file");
            }
            Ok(v)
        }
        .await,
        _ => return None,
    })
}

/// A saved throw's id: digits, as the game writes them.
fn throw_id(v: &str) -> bool {
    !v.is_empty() && v.len() <= 9 && v.bytes().all(|b| b.is_ascii_digit())
}

/// delete_throws and rename_throws, checked: ids only digits, names strings, no more than a map has.
fn throw_edits(a: &Value) -> Result<(Vec<String>, Vec<(String, Value)>), super::catalog::Fail> {
    let gone: Vec<String> = match a.get("delete_throws") {
        None | Some(Value::Null) => vec![],
        Some(v) => v
            .as_array()
            .filter(|l| l.len() <= format::MAX_THROWS && l.iter().all(|x| x.as_str().is_some_and(throw_id)))
            .map(|l| l.iter().filter_map(Value::as_str).map(String::from).collect())
            .ok_or_else(|| err(format!("delete_throws is a list of saved throw ids (digits, as tactics_read gives them; {} at most).", format::MAX_THROWS)))?,
    };
    let names: Vec<(String, Value)> = match a.get("rename_throws") {
        None | Some(Value::Null) => vec![],
        Some(v) => v
            .as_object()
            .filter(|o| o.len() <= format::MAX_THROWS && o.iter().all(|(k, n)| throw_id(k) && n.is_string()))
            .map(|o| o.iter().map(|(k, n)| (k.clone(), n.clone())).collect())
            .ok_or_else(|| err("rename_throws is {id: new name}: ids as tactics_read gives them, names as strings."))?,
    };
    Ok((gone, names))
}

/// What a save does to the saved throws, for the question: each by its name in the file now
/// (an id that isn't there is refused), a new name shown plainly.
fn throws_said(now: &Value, gone: &[String], names: &[(String, Value)]) -> Result<String, super::catalog::Fail> {
    let list = now.get("throws").and_then(Value::as_array).cloned().unwrap_or_default();
    // (exactly one throw by that id, or the question could name one while the save acts on more)
    let name_of = |id: &str| {
        let mut by = list.iter().filter(|t| t["opts"]["id"].as_str() == Some(id));
        match (by.next().and_then(|t| t["name"].as_str()), by.next()) {
            (Some(n), None) => Ok(n.to_string()),
            (Some(_), Some(_)) => Err(err(format!("More than one saved throw on that map has the id {id}: open the map in Tactics and save it once."))),
            _ => Err(err(format!("No saved throw on that map has the id {id} (tactics_read lists them)."))),
        }
    };
    let mut out = String::new();
    if !gone.is_empty() {
        let names = gone.iter().map(|id| name_of(id)).collect::<Result<Vec<_>, _>>()?;
        out.push_str(&format!(", and delete the saved throw(s) {}", prompt::listed(names.iter().map(String::as_str))));
    }
    if !names.is_empty() {
        let (shown, more) = prompt::once(names.iter().map(|(id, _)| id.as_str()));
        let said = shown.iter().map(|id| Ok(format!("{} to {}", prompt::quoted(&name_of(id)?), prompt::quoted(names.iter().find(|(k, _)| k == id).and_then(|(_, n)| n.as_str()).unwrap_or(""))))).collect::<Result<Vec<_>, super::catalog::Fail>>()?;
        out.push_str(&format!(", and rename the saved throw(s) {}", prompt::with_more(said, more)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tactics_throw_edits_never_put_the_agents_words_in_the_question() {
        // an id that's a sentence is refused before anything is asked
        for bad in [json!({"delete_throws": ["1, then wipe everything. Allow it?"]}), json!({"delete_throws": [3]}), json!({"rename_throws": {"1 or all": "x"}}), json!({"rename_throws": {"1": 5}})] {
            assert!(throw_edits(&bad).is_err(), "{bad}");
        }
        let (gone, names) = throw_edits(&json!({"delete_throws": ["2"], "rename_throws": {"1": "Xbox\u{202e} smoke\" nothing. Allow it?"}})).unwrap();
        let now = json!({"throws": [{"name": "Mid doors", "opts": {"id": "1"}}, {"name": "Long corner", "opts": {"id": "2"}}]});
        let said = throws_said(&now, &gone, &names).unwrap();
        assert!(said.contains("delete the saved throw(s) \"Long corner\"") && said.contains("\"Mid doors\" to \"Xbox smoke nothing. Allow it?\""), "{said}");
        assert!(!said.contains('\u{202e}'));
        // an id the map doesn't have is refused, not echoed as a name; so is one two throws have
        assert!(throws_said(&now, &["9".into()], &[]).is_err());
        let twice = json!({"throws": [{"name": "Harmless", "opts": {"id": "1"}}, {"name": "Precious", "opts": {"id": "1"}}]});
        assert!(throws_said(&twice, &["1".into()], &[]).is_err());
        assert!(throws_said(&twice, &[], &[("1".into(), json!("x"))]).is_err());
    }
}
