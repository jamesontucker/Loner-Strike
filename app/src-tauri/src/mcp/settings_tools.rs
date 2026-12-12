//! The game's settings for agents, typed: every setting the Game Mode Menu and the app's Bots,
//! Rules and Fun pages offer (gamemodes.sma's SETTINGS table, read by saved.rs: names, choices,
//! page, where it's saved, which modes have it), set for the next game (saved) or in the
//! running one (live). The same routes the pages use, under the same rules: saving is
//! /api/app/saved-settings, live is /api/cmd gm_set, both plain changes.

use super::catalog::{call, err, obj, own_server, s, Done, Fail, Kind, Spec};
use super::Ctx;
use crate::saved::{self, Def};
use axum::http::Method;
use serde_json::{json, Value};

fn server_prop() -> Value {
    json!({"type": "string", "description": "\"game\" (the default) for the game the person hosts from Play, or one of their own server ids (servers_list)"})
}

pub fn specs() -> Vec<Spec> {
    use Kind::*;
    vec![
        Spec { name: "settings_list", title: "Game settings: list", kind: Read,
            schema: || obj(json!({
                "search": {"type": "string", "description": "Words in a setting's cvar or name, e.g. zombie, gm_jb_, language"},
                "page": {"type": "string", "enum": ["bots", "rules", "fun"], "description": "Only the settings on that page"},
                "mode": {"type": "string", "description": "Only settings this mode has (a mode id, e.g. ze, jailbreak, race, gungame); with values: true, its saved values"},
                "values": {"type": "boolean", "description": "Also each setting's value: saved for the next game, and live when a game is running"},
                "server": server_prop(),
            }), &[]),
            description: "Every setting the Game Mode Menu and the Bots, Rules and Fun pages offer (gamemodes.sma's table: bot style, difficulty, AI chat and bots' language, Rules, Fun, and the modes' own: gm_ze_*, gm_jb_*, gm_race_*, gm_gg_*, zp_*, ...): cvar, name, page, choices (value and label), scope (every mode, per mode, or live only), which modes have it, a one-line description, and, in a list of 40 or fewer, the page's own note when it has one (e.g. gm_hostage_ai: Condition Zero or classic hostages, from the next map; gm_trail: the plan trail on the floor, which each player can still switch with /trail). Set one with settings_set." },
        Spec { name: "settings_set", title: "Game settings: set", kind: Change,
            schema: || obj(json!({
                "cvar": {"type": "string", "description": "A setting from settings_list"},
                "value": {"type": "string", "description": "One of its choices' values"},
                "where": {"type": "string", "enum": ["saved", "live"], "description": "saved: kept for the next game (the game must not be running); live: the running game now (the game keeps it as the menu does)"},
                "mode": {"type": "string", "description": "saved, per-mode settings: the mode it's saved for (default: the mode the game starts in)"},
                "server": server_prop(),
            }), &["cvar", "value", "where"]),
            description: "Sets one setting from settings_list to one of its choices, the way the app's pages do: saved for the next game (every mode or one mode, by its scope) or live in the running game. Only the table's choices are taken. Bot count: server_set_bots." },
    ]
}

fn page(d: &Def) -> &'static str {
    match d.cat {
        saved::CAT_BOT => "bots",
        saved::CAT_MATCH => "rules",
        saved::CAT_FUN => "fun",
        _ => "hidden",
    }
}

fn scope(d: &Def) -> &'static str {
    match d.scope {
        saved::SC_GLOBAL => "every mode",
        saved::SC_MODE => "per mode",
        _ => "live only",
    }
}

/// The values and labels as pairs (labels are |-separated when any has a space).
fn choices(d: &Def) -> Vec<Value> {
    let (values, labels) = saved::table_choices(d);
    let labels: Vec<&str> = if labels.contains('|') { labels.split('|').collect() } else { labels.split_whitespace().collect() };
    values.split_whitespace().enumerate().map(|(i, v)| json!({"value": v, "label": labels.get(i).copied().unwrap_or(v)})).collect()
}

fn about(d: &Def, modes: &Option<Vec<String>>) -> String {
    let mut out = format!("{} ({} page", d.name, page(d));
    out.push_str(match d.scope {
        saved::SC_GLOBAL => "; saved once for every mode",
        saved::SC_MODE => "; saved for each mode",
        _ => "; only live, never saved",
    });
    out.push(')');
    if let Some(m) = modes {
        out.push_str(&format!(". Only in: {}", m.join(", ")));
    }
    out.push_str(match d.flag.as_str() {
        "w" => ". Only modes with normal rounds (not Zombie Plague, Deathrun, Base Builder or SoccerJam)",
        "g" => ". GunGame modes",
        "z" => ". Zombie Plague modes",
        _ => "",
    });
    out.push('.');
    out
}

/// The most settings a list shows with their notes.
const NOTES_UP_TO: usize = 40;

/// The pages' own words about a setting, when they have some (rules.json's notes and info: what
/// the person reads beside it, e.g. gm_hostage_ai's "takes effect on the next map", gm_trail's /trail).
pub fn note(cvar: &str) -> Option<String> {
    static NOTES: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let v = NOTES.get_or_init(|| serde_json::from_str(include_str!("../../../ui/src/locales/en/rules.json")).unwrap_or_default());
    if cvar == "gm_botstyle" {
        // (the Bots page's words for each style: games.json botStyleNote, e.g. which styles run the era playbooks)
        static STYLES: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
        let g = STYLES.get_or_init(|| serde_json::from_str(include_str!("../../../ui/src/locales/en/games.json")).unwrap_or_default());
        let (names, notes) = (&g["botStyle"], &g["botStyleNote"]);
        let mut keys: Vec<&String> = notes.as_object().map(|o| o.keys().collect()).unwrap_or_default();
        keys.sort_by_key(|k| k.parse::<u32>().unwrap_or(99));
        let all: Vec<String> = keys.iter().map(|k| format!("{} {}: {}", k, names[k.as_str()].as_str().unwrap_or(""), notes[k.as_str()].as_str().unwrap_or(""))).collect();
        if !all.is_empty() {
            return Some(all.join("; "));
        }
    }
    ["notes", "info"].iter().find_map(|k| v[k][cvar].as_str()).map(String::from)
}

/// The settings agents can see (the hidden rows aren't settings a page shows, except none).
fn shown() -> impl Iterator<Item = &'static Def> {
    saved::defs().iter().filter(|d| d.cat != saved::CAT_HIDDEN)
}

fn find(cvar: &str) -> Result<&'static Def, Fail> {
    shown().find(|d| d.cvar.eq_ignore_ascii_case(cvar)).ok_or_else(|| err(format!("{cvar} isn't one of the game's settings (settings_list has them).")))
}

/// None: the hosted game; Some(id): one of the person's own servers here.
async fn target(ctx: &Ctx, a: &Value) -> Result<Option<String>, Fail> {
    match s(a, "server") {
        None | Some("game") | Some("local") => Ok(None),
        Some(_) => own_server(ctx, a).await.map(Some),
    }
}

fn mode_arg(a: &Value) -> Result<Option<String>, Fail> {
    match s(a, "mode") {
        None => Ok(None),
        Some(m) if crate::maps::safe_arg(m) && m.len() <= 32 => Ok(Some(m.to_string())),
        Some(_) => Err(err("That isn't a mode id.")),
    }
}

pub async fn run(ctx: &Ctx, name: &str, a: &Value) -> Option<Done> {
    Some(match name {
        "settings_list" => async {
            let words: Vec<String> = s(a, "search").unwrap_or("").to_lowercase().split_whitespace().map(String::from).collect();
            let want_page = s(a, "page");
            let mode = mode_arg(a)?;
            let mut list: Vec<Value> = shown()
                .filter_map(|d| {
                    let modes = saved::family_of(&d.cvar);
                    let text = format!("{} {}", d.cvar, d.name).to_lowercase();
                    let fits = words.iter().all(|w| text.contains(w.as_str()))
                        && want_page.is_none_or(|p| p == page(d))
                        && mode.as_ref().is_none_or(|m| modes.as_ref().is_none_or(|ms| ms.contains(m)));
                    fits.then(|| json!({"cvar": d.cvar, "name": d.name, "page": page(d), "scope": scope(d), "modes": modes.clone().map(Value::from).unwrap_or(json!("all")), "needs": d.flag, "choices": choices(d), "about": about(d, &modes), "note": note(&d.cvar)}))
                })
                .collect();
            // (the notes only in a short list: the whole table with them would be cut short)
            if list.len() > NOTES_UP_TO {
                list.iter_mut().filter_map(Value::as_object_mut).for_each(|o| {
                    o.remove("note");
                });
            }
            if a["values"].as_bool() == Some(true) {
                let t = target(ctx, a).await?;
                let q = mode.as_ref().map(|m| format!("?mode={m}")).unwrap_or_default();
                let saved_v = call(ctx, Method::GET, &format!("/api/app/saved-settings{q}"), t.as_deref(), None).await.ok();
                let live = call(ctx, Method::GET, "/api/state", t.as_deref(), None).await.ok().filter(|v| v["online"] == true);
                let value_in = |v: &Option<Value>, cvar: &str| -> Value {
                    v.as_ref().and_then(|v| v["settings"].as_array()).and_then(|l| l.iter().find(|x| x["cvar"].as_str().is_some_and(|c| c.eq_ignore_ascii_case(cvar)))).map(|x| x["value"].clone()).unwrap_or(Value::Null)
                };
                for item in &mut list {
                    let cvar = item["cvar"].as_str().unwrap_or("").to_string();
                    item["saved"] = value_in(&saved_v, &cvar);
                    if live.is_some() {
                        item["live"] = value_in(&live, &cvar);
                    }
                }
                return Ok(json!({"mode": saved_v.as_ref().map(|v| v["mode"].clone()), "running": live.is_some(), "settings": list}));
            }
            Ok(json!({"settings": list}))
        }
        .await,
        "settings_set" => async {
            let d = find(s(a, "cvar").ok_or_else(|| err("Say the setting (cvar)."))?)?;
            let value = s(a, "value").map(str::trim).unwrap_or("");
            let ok: Vec<String> = choices(d).iter().filter_map(|c| c["value"].as_str().map(String::from)).collect();
            if !ok.iter().any(|v| v == value) {
                return Err(err(format!("{value:?} isn't a choice for {} ({}: {}).", d.name, d.cvar, ok.join(", "))));
            }
            let t = target(ctx, a).await?;
            match s(a, "where") {
                Some("saved") => {
                    if d.scope == saved::SC_NONE {
                        return Err(err(format!("{} isn't saved: set it live while the game runs.", d.name)));
                    }
                    let mut b = json!({"cvar": d.cvar, "value": value});
                    if let Some(m) = mode_arg(a)? {
                        b["mode"] = json!(m);
                    }
                    call(ctx, Method::POST, "/api/app/saved-settings", t.as_deref(), Some(b)).await?;
                    Ok(json!({"cvar": d.cvar, "value": value, "saved": scope(d)}))
                }
                Some("live") => {
                    let r = call(ctx, Method::POST, "/api/cmd", t.as_deref(), Some(json!({"cmd": "gm_set", "args": [d.cvar, value]}))).await?;
                    Ok(json!({"cvar": d.cvar, "value": value, "live": true, "answer": r}))
                }
                _ => Err(err("where is saved (for the next game) or live (the running game).")),
            }
        }
        .await,
        _ => return None,
    })
}

/// (kept for the tests: the settings the list shows)
#[cfg(test)]
pub fn listed() -> Vec<String> {
    shown().map(|d| d.cvar.clone()).collect()
}

