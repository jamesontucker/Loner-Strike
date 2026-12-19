//! Weapon skins and player models for a dedicated server, from Get more.
//!
//! A player's game never downloads a file it already has, so a skin that replaces
//! models/v_ak47.mdl on a server would reach nobody. Here a server's skins and player
//! models go in under their own names (models/ls/<mod>/v_ak47.mdl,
//! models/player/ls<mod>/ls<mod>.mdl), and gm_content.amxx loads them and swaps them in
//! (per weapon; for everyone, one team, or admins; a player model also for one class: a skin
//! made in Skin Studio for GIGN shows only on GIGN), so players download them when they
//! join. The list lives in the server's data folder:
//!     content.json   the app's record (what, where, for whom, on or off)
//!     content.ini    what the plugin reads, written from it
//! gm_content.amxx also counts what each map loads against the engine's 512-a-kind
//! precache limit (over it the server stops) and writes content_status.json.

use crate::game::Game;
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const DATA: &str = "addons/amxmodx/data/gamemodes";
/// The engine's precache limit for models, sounds and other files, each
pub const PRECACHE_LIMIT: u32 = 512;
/// Who sees an item
pub const WHO: &[&str] = &["all", "ct", "t", "admin"];
/// The player classes a player model can be for (gm_content reads the class each player
/// picked): (class, its team). Condition Zero adds spetsnaz and militia; the VIP isn't one.
pub const CLASSES: &[(&str, &str)] = &[
    ("urban", "ct"), ("gsg9", "ct"), ("sas", "ct"), ("gign", "ct"), ("spetsnaz", "ct"),
    ("terror", "t"), ("leet", "t"), ("arctic", "t"), ("guerilla", "t"), ("militia", "t"),
];
/// Condition Zero's own classes (a Counter-Strike 1.6 server has no one playing them)
pub const CZ_CLASSES: &[&str] = &["spetsnaz", "militia"];

/// A class's team ("ct"/"t"), None for anything that isn't a class.
pub fn class_team(class: &str) -> Option<&'static str> {
    CLASSES.iter().find(|(c, _)| *c == class).map(|(_, t)| *t)
}

/// The classes players can pick on a server of this game folder (czero or cstrike).
pub fn classes_for(game_dir: &Path) -> Vec<&'static str> {
    let cz = game_dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("czero"));
    CLASSES.iter().map(|(c, _)| *c).filter(|c| cz || !CZ_CLASSES.contains(c)).collect()
}

static LOCK: Mutex<()> = Mutex::new(());

/// The weapon a view (v_), player (p_) or world (w_) model is for, from its file name:
/// ("weapon_ak47", 'v') for v_ak47.mdl. None for anything else (shields, hands...).
pub fn weapon_of(file_name: &str) -> Option<(&'static str, char)> {
    const WEAPONS: &[(&str, &str)] = &[
        ("ak47", "weapon_ak47"), ("m4a1", "weapon_m4a1"), ("awp", "weapon_awp"), ("deagle", "weapon_deagle"),
        ("usp", "weapon_usp"), ("glock18", "weapon_glock18"), ("p228", "weapon_p228"), ("elite", "weapon_elite"),
        ("fiveseven", "weapon_fiveseven"), ("m3", "weapon_m3"), ("xm1014", "weapon_xm1014"), ("mac10", "weapon_mac10"),
        ("tmp", "weapon_tmp"), ("mp5", "weapon_mp5navy"), ("ump45", "weapon_ump45"), ("p90", "weapon_p90"),
        ("aug", "weapon_aug"), ("sg552", "weapon_sg552"), ("galil", "weapon_galil"), ("famas", "weapon_famas"),
        ("scout", "weapon_scout"), ("sg550", "weapon_sg550"), ("g3sg1", "weapon_g3sg1"), ("m249", "weapon_m249"),
        ("knife", "weapon_knife"), ("hegrenade", "weapon_hegrenade"), ("flashbang", "weapon_flashbang"),
        ("smokegrenade", "weapon_smokegrenade"), ("c4", "weapon_c4"), ("backpack", "weapon_c4"),
    ];
    let lower = file_name.to_lowercase();
    let stem = lower.strip_suffix(".mdl")?;
    let (kind, rest) = stem.split_once('_')?;
    let kind = match kind {
        "v" => 'v',
        "p" => 'p',
        "w" => 'w',
        _ => return None,
    };
    WEAPONS.iter().find(|(n, _)| *n == rest).map(|(_, w)| (*w, kind))
}

/// What a download brings for a server: (files to copy: source -> path in the game, the
/// item's weapons or player model). Weapon skins keep their file names in their own
/// folder; a player model is renamed ls<mod>, its texture file (…T.mdl) with it.
pub fn plan(section: &str, mod_id: i64, files: &[PathBuf]) -> Result<(Vec<(PathBuf, String)>, Value), String> {
    let name_of = |p: &PathBuf| p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let tag = format!("ls{}", mod_id.unsigned_abs());
    let mut out = Vec::new();
    match section {
        "skins" => {
            let mut weapons = serde_json::Map::new();
            for f in files {
                let n = name_of(f);
                let Some((weapon, kind)) = weapon_of(&n) else { continue };
                let dest = format!("models/ls/{tag}/{}", n.to_lowercase());
                let entry = weapons.entry(weapon).or_insert_with(|| json!({}));
                if entry.get(kind.to_string()).is_none() {
                    entry[kind.to_string()] = json!(dest);
                    out.push((f.clone(), dest));
                }
            }
            if out.is_empty() {
                return Err(crate::i18n::Msg::new("servercontent.thatDownloadHasNoWeapon", "That download has no weapon models (v_, p_ or w_ files) to use on a server.").en().into());
            }
            Ok((out, json!({"weapons": weapons})))
        }
        "players" => {
            // the model: an .mdl that isn't a texture file (…T.mdl beside one with the same name)
            let stems: Vec<String> = files.iter().map(|f| name_of(f).to_lowercase()).filter_map(|n| n.strip_suffix(".mdl").map(String::from)).collect();
            let main = files.iter().find(|f| {
                let n = name_of(f).to_lowercase();
                n.strip_suffix(".mdl").is_some_and(|s| !(s.ends_with('t') && stems.iter().any(|o| *o == s[..s.len() - 1])))
            });
            let Some(main) = main else { return Err(crate::i18n::Msg::new("servercontent.thatDownloadHasNoPlayer", "That download has no player model (.mdl) in it.").en().into()) };
            let stem = name_of(main).to_lowercase().trim_end_matches(".mdl").to_string();
            out.push((main.clone(), format!("models/player/{tag}/{tag}.mdl")));
            if let Some(t) = files.iter().find(|f| name_of(f).to_lowercase() == format!("{stem}t.mdl")) {
                out.push((t.clone(), format!("models/player/{tag}/{tag}T.mdl")));
            }
            Ok((out, json!({"player": tag})))
        }
        _ => Err(crate::i18n::Msg::new("servercontent.onlyWeaponSkinsAndPlayer", "Only weapon skins and player models can be used on a server.").en().into()),
    }
}

fn list_path(game_dir: &Path) -> PathBuf {
    game_dir.join(DATA).join("content.json")
}

/// The server's items: [{mod, section, name, author, url, date, who, on, files, weapons | player,
/// class}] (`class`: a player model for one class only; none: the whole of `who`, as before)
pub fn load(game_dir: &Path) -> Vec<Value> {
    std::fs::read_to_string(list_path(game_dir)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// content.ini for gm_content.amxx: one line per weapon model set or player model.
///     weapon <weapon_x> <who> <v model or -> <p model or -> <w model or ->
///     player <who> <model name> [class]
pub fn ini_text(items: &[Value]) -> String {
    let mut lines = vec!["; Written by Loner-Strike: this server's skins and player models (Get more). Change them there.".to_string()];
    for it in items.iter().filter(|i| i["on"].as_bool().unwrap_or(true)) {
        let who = it["who"].as_str().filter(|w| WHO.contains(w)).unwrap_or("all");
        if let Some(weapons) = it["weapons"].as_object() {
            for (weapon, m) in weapons {
                let part = |k: &str| m[k].as_str().unwrap_or("-").to_string();
                lines.push(format!("weapon {weapon} {who} {} {} {}", part("v"), part("p"), part("w")));
            }
        }
        if let Some(p) = it["player"].as_str() {
            // one class: its team is who (an old plugin reading the line ignores the class)
            match it["class"].as_str().and_then(|c| class_team(c).map(|t| (c, t))) {
                Some((class, team)) => lines.push(format!("player {team} {p} {class}")),
                None => lines.push(format!("player {who} {p}")),
            }
        }
    }
    lines.push(String::new());
    lines.join("\r\n")
}

/// Saves the list and the plugin's file, and tells the sync a server's copy changed.
pub fn save(game_dir: &Path, items: &[Value]) -> Result<(), String> {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = game_dir.join(DATA);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&list_path(game_dir), serde_json::to_string_pretty(items).unwrap_or_default().as_bytes()).map_err(|e| crate::i18n::Msg::new("modevote.couldntSaveTheList", "Couldn't save the list ({{reason}}).").arg("reason", &e).en())?;
    crate::sys::write_atomic(&dir.join("content.ini"), ini_text(items).as_bytes()).map_err(|e| crate::i18n::Msg::new("servercontent.couldntSaveContentIni", "Couldn't save content.ini ({{reason}}).").arg("reason", &e).en())?;
    crate::servers::mark_changed_dir(game_dir);
    Ok(())
}

/// Copies an item's files in and adds it to the list (switched on, for everyone).
pub fn add(game_dir: &Path, section: &str, mod_id: i64, info: &Value, files: &[PathBuf]) -> Result<Vec<String>, String> {
    let (copies, what) = plan(section, mod_id, files)?;
    let mut items = load(game_dir);
    if items.iter().any(|i| i["mod"].as_i64() == Some(mod_id) && i["section"] == section) {
        return Err(crate::i18n::Msg::new("servercontent.thatsAlreadyOnThisServer", "That's already on this server. Remove it first to add another version.").en().into());
    }
    let mut placed = Vec::new();
    for (src, rel) in &copies {
        let Some(safe) = crate::sys::game_asset_rel(rel) else {
            return Err(crate::i18n::Msg::new("extras.couldntCopy", "Couldn't copy {{path}} ({{reason}}).").arg("path", rel).arg("reason", "not a game file's path").en());
        };
        let dest = game_dir.join(safe);
        if let Some(d) = dest.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::copy(src, &dest).map_err(|e| crate::i18n::Msg::new("extras.couldntCopy", "Couldn't copy {{path}} ({{reason}}).").arg("path", &rel).arg("reason", &e).en())?;
        placed.push(rel.clone());
    }
    let mut item = json!({
        "mod": mod_id, "section": section, "name": info["name"], "author": info["author"], "url": info["url"],
        "date": crate::sys::now() as i64, "who": "all", "on": true, "files": placed,
    });
    for (k, v) in what.as_object().into_iter().flatten() {
        item[k] = v.clone();
    }
    items.push(item);
    save(game_dir, &items)?;
    Ok(placed)
}

/// Takes an item off the server: its files and its line.
pub fn remove(game_dir: &Path, section: &str, mod_id: i64) -> Result<Vec<String>, String> {
    let mut items = load(game_dir);
    let at = items.iter().position(|i| i["mod"].as_i64() == Some(mod_id) && i["section"] == section).ok_or_else(|| crate::i18n::Msg::new("servercontent.isntServer", "That isn't on this server.").en())?;
    let item = items.remove(at);
    let files: Vec<String> = item["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str().map(String::from)).collect();
    for rel in &files {
        // only what this list put there: under models/ls/ or models/player/ls…
        let Some(safe) = crate::sys::game_asset_rel(rel) else { continue };
        if rel.starts_with("models/ls/") || rel.starts_with("models/player/ls") {
            let _ = std::fs::remove_file(game_dir.join(safe));
            if let Some(d) = game_dir.join(safe).parent() {
                let _ = std::fs::remove_dir(d);
            }
        }
    }
    save(game_dir, &items)?;
    Ok(files)
}

/// What the last map loaded, as gm_content.amxx counted it: {map, models, sounds, generic,
/// left_out} (left_out: what plugins couldn't load, include/ls_fx.inc lsfx_left_out: [{for, kind,
/// file, why, map_models}], shown by the app's LeftOut.tsx).
fn slots(g: &Game) -> Value {
    let rel = format!("{DATA}/content_status.json");
    let bytes = match &g.remote {
        Some(_) => crate::remote::game_file(g, &rel).ok().flatten(),
        None => std::fs::read(g.dir.join(&rel)).ok(),
    };
    let mut v = bytes.and_then(|b| serde_json::from_slice::<Value>(&b).ok()).unwrap_or(Value::Null);
    if g.remote.is_none() {
        drop_stale(&g.dir, &mut v);
    }
    v
}

/// When a file last changed, in Unix seconds (0: not there).
fn changed_at(p: &Path) -> i64 {
    std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Takes out of left_out what changed after that game, so its note isn't shown for something
/// already fixed: the file itself (imported again, or gone), or the list that named it (classes.ini
/// or weapons.ini, and the mode's own <mode>.classes.ini / .weapons.ini). The next game checks
/// again. `stale` counts what was taken out.
pub fn drop_stale(dir: &Path, v: &mut Value) {
    let Some(time) = v["time"].as_i64() else { return };
    let mode = v["mode"].as_str().filter(|m| crate::tools::weapons::mode_ok(m)).map(str::to_string);
    let after = |p: &Path| changed_at(p) > time;
    // (a stock Half-Life file, like models/player/barney, is in the base game's valve folder)
    let valve = dir.parent().map(|h| h.join("valve"));
    let stale = |it: &Value| -> bool {
        // (a sound is written as under sound/; only a plain game-relative path is looked at: never an
        // absolute, drive or UNC path the file could name)
        let file = it["file"].as_str().unwrap_or("");
        let file = if it["kind"] == "sound" { format!("sound/{file}") } else { file.to_string() };
        if let Some(rel) = crate::sys::game_asset_rel(&file) {
            let here = dir.join(rel);
            let there = if here.is_file() { Some(here) } else { valve.as_ref().map(|d| d.join(rel)).filter(|p| p.is_file()) };
            match there {
                None => return true,
                Some(p) if after(&p) => return true,
                _ => {}
            }
        }
        let whose = it["for"].as_str().unwrap_or("");
        let (list, ext) = if whose.starts_with("class ") {
            (crate::tools::classes::FILE_REL, "classes")
        } else if whose.starts_with("weapon ") {
            (crate::tools::weapons::FILE_REL, "weapons")
        } else {
            return false;
        };
        after(&dir.join(list)) || mode.as_ref().is_some_and(|m| after(&dir.join(crate::tools::weapons::MODES_DIR).join(format!("{m}.{ext}.ini"))))
    };
    if let Some(list) = v.get_mut("left_out").and_then(Value::as_array_mut) {
        let before = list.len();
        list.retain(|it| !stale(it));
        let n = before - list.len();
        v["stale"] = json!(n);
    }
}

/// How many precache slots an item takes (each model file one; a player model's texture
/// file isn't loaded on its own).
pub fn slots_needed(item: &Value) -> u32 {
    let weapons = item["weapons"].as_object().map(|w| w.values().map(|m| m.as_object().map(|o| o.len()).unwrap_or(0)).sum::<usize>()).unwrap_or(0);
    (weapons + usize::from(item["player"].is_string())) as u32
}

async fn api_list(State(st): State<Shared>) -> Json<Value> {
    let Some(g) = st.game() else { return Json(json!({"items": [], "slots": null})) };
    let v = tokio::task::spawn_blocking(move || {
        let items = load(&g.dir);
        let ours: u32 = items.iter().filter(|i| i["on"].as_bool().unwrap_or(true)).map(slots_needed).sum();
        json!({"items": items, "slots": slots(&g), "limit": PRECACHE_LIMIT, "ours": ours, "server": g.dedicated})
    })
    .await
    .unwrap_or_else(|_| json!({"items": []}));
    Json(v)
}

#[derive(Deserialize)]
struct SetReq {
    #[serde(rename = "mod")]
    mod_id: i64,
    section: String,
    #[serde(default)]
    who: Option<String>,
    #[serde(default)]
    on: Option<bool>,
    /// a player model: one class only ("" or none with `who`: the whole of who)
    #[serde(default, rename = "class")]
    class: Option<String>,
}

/// Who sees an item (a player model: or one class), and whether it's on.
async fn api_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SetReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(g) = st.game() else { return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("servercontent.couldntFindTheServer", "Couldn't find the server.").en()}))) };
    if req.who.as_deref().is_some_and(|w| !WHO.contains(&w)) || req.class.as_deref().is_some_and(|c| !c.is_empty() && class_team(c).is_none()) {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": crate::i18n::Msg::new("servercontent.unknownChoice", "Unknown choice.").en()})));
    }
    let r = tokio::task::spawn_blocking(move || {
        let mut items = load(&g.dir);
        let it = items.iter_mut().find(|i| i["mod"].as_i64() == Some(req.mod_id) && i["section"] == req.section.as_str()).ok_or_else(|| crate::i18n::Msg::new("servercontent.isntServer", "That isn't on this server.").en())?;
        set_who(it, req.who.as_deref(), req.class.as_deref(), &g.dir)?;
        if let Some(on) = req.on {
            it["on"] = json!(on);
        }
        save(&g.dir, &items)?;
        Ok::<_, String>(json!({"ok": true}))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("browser.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again.").en().into()));
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

/// Changes who sees an item: `who` (everyone, a team, admins) clears a player model's class;
/// `class` (a player model only) sets it and its team. A class this server's game has no one
/// playing (spetsnaz or militia on Counter-Strike 1.6) is refused.
pub fn set_who(it: &mut Value, who: Option<&str>, class: Option<&str>, game_dir: &Path) -> Result<(), String> {
    match class.filter(|c| !c.is_empty()) {
        Some(c) => {
            let team = class_team(c).ok_or_else(|| crate::i18n::Msg::new("servercontent.unknownChoice", "Unknown choice.").en())?;
            if !it["player"].is_string() {
                return Err(crate::i18n::Msg::new("servercontent.onlyPlayerModelsClass", "Only a player model can be for one class.").en());
            }
            if !classes_for(game_dir).contains(&c) {
                return Err(crate::i18n::Msg::new("servercontent.czClassOnCs", "Nobody plays {{class}} on this server: it's a Condition Zero class, and the server runs Counter-Strike 1.6.").arg("class", crate::tools::weaponskins::target_label(&format!("player:{c}"))).en());
            }
            it["who"] = json!(team);
            it["class"] = json!(c);
        }
        None => {
            if let Some(w) = who {
                it["who"] = json!(w);
            }
            if who.is_some() || class.is_some() {
                if let Some(o) = it.as_object_mut() {
                    o.remove("class");
                }
            }
        }
    }
    Ok(())
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/servercontent", get(api_list)).route("/api/servercontent/set", post(api_set))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapons_by_file_name() {
        assert_eq!(weapon_of("v_ak47.mdl"), Some(("weapon_ak47", 'v')));
        assert_eq!(weapon_of("P_MP5.MDL"), Some(("weapon_mp5navy", 'p')));
        assert_eq!(weapon_of("w_backpack.mdl"), Some(("weapon_c4", 'w')));
        for no in ["v_shield_ak47.mdl", "v_ak47.wav", "ak47.mdl", "x_ak47.mdl", "v_ak48.mdl"] {
            assert!(weapon_of(no).is_none(), "{no}");
        }
    }

    #[test]
    fn skins_and_player_models_get_their_own_names() {
        let f = |p: &str| PathBuf::from(p);
        let (copies, what) = plan("skins", 123, &[f("/x/models/v_ak47.mdl"), f("/x/models/p_ak47.mdl"), f("/x/readme.txt"), f("/x/sound/weapons/ak47-1.wav")]).unwrap();
        assert_eq!(copies.iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["models/ls/ls123/v_ak47.mdl", "models/ls/ls123/p_ak47.mdl"]);
        assert_eq!(what["weapons"]["weapon_ak47"]["v"], "models/ls/ls123/v_ak47.mdl");
        assert!(plan("skins", 1, &[f("/x/readme.txt")]).is_err());
        let (copies, what) = plan("players", 77, &[f("/x/models/player/leet2/leet2.mdl"), f("/x/models/player/leet2/leet2T.mdl")]).unwrap();
        assert_eq!(copies.iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["models/player/ls77/ls77.mdl", "models/player/ls77/ls77T.mdl"]);
        assert_eq!(what["player"], "ls77");
        assert!(plan("sounds", 1, &[]).is_err());
    }

    #[test]
    fn the_plugins_file() {
        let items = vec![
            json!({"mod": 1, "section": "skins", "who": "ct", "on": true, "weapons": {"weapon_ak47": {"v": "models/ls/ls1/v_ak47.mdl"}}}),
            json!({"mod": 2, "section": "players", "who": "admin", "on": true, "player": "ls2"}),
            json!({"mod": 3, "section": "players", "who": "all", "on": false, "player": "ls3"}),
            json!({"mod": 4, "section": "players", "who": "evil;quit", "on": true, "player": "ls4"}),
        ];
        let t = ini_text(&items);
        assert!(t.contains("\r\nweapon weapon_ak47 ct models/ls/ls1/v_ak47.mdl - -\r\n"));
        assert!(t.contains("\r\nplayer admin ls2\r\n"));
        assert!(!t.contains("ls3"), "off: left out");
        assert!(t.contains("\r\nplayer all ls4\r\n"), "an unknown choice falls back to everyone");
        assert_eq!(slots_needed(&items[0]), 1);
        assert_eq!(slots_needed(&items[1]), 1);
    }

    #[test]
    fn a_player_model_for_one_class() {
        let items = vec![
            // a Skin Studio skin for GIGN: only GIGN players wear it (the class's team is who)
            json!({"mod": 9_000_000_001i64, "section": "players", "who": "all", "on": true, "player": "ls9000000001", "class": "gign"}),
            // an older line, from before classes: the whole team, as before
            json!({"mod": 5, "section": "players", "who": "t", "on": true, "player": "ls5"}),
            // not a class: the whole of who
            json!({"mod": 6, "section": "players", "who": "ct", "on": true, "player": "ls6", "class": "zombie"}),
        ];
        let t = ini_text(&items);
        assert!(t.contains("\r\nplayer ct ls9000000001 gign\r\n"), "{t}");
        assert!(t.contains("\r\nplayer t ls5\r\n"));
        assert!(t.contains("\r\nplayer ct ls6\r\n"));
        assert_eq!(slots_needed(&items[0]), 1);

        let cs = Path::new("/x/cstrike");
        let cz = Path::new("/x/czero");
        assert_eq!(classes_for(cs).len(), 8);
        assert_eq!(classes_for(cz).len(), 10);
        let mut it = json!({"player": "ls7", "who": "all"});
        set_who(&mut it, None, Some("militia"), cz).unwrap();
        assert_eq!((it["who"].as_str(), it["class"].as_str()), (Some("t"), Some("militia")));
        assert!(set_who(&mut it.clone(), None, Some("spetsnaz"), cs).is_err(), "not on 1.6");
        assert!(set_who(&mut it.clone(), None, Some("vip"), cz).is_err());
        set_who(&mut it, Some("admin"), None, cz).unwrap();
        assert!(it.get("class").is_none() && it["who"] == "admin", "who clears the class");
        let mut weapon = json!({"weapons": {}, "who": "all"});
        assert!(set_who(&mut weapon, None, Some("gign"), cz).is_err(), "only player models");
    }

    #[test]
    fn add_and_remove() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "content-").unwrap();
        let src = dir.join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("v_awp.mdl"), b"IDST").unwrap();
        let game = dir.join("cstrike");
        let placed = add(&game, "skins", 9, &json!({"name": "Gold AWP"}), &[src.join("v_awp.mdl")]).unwrap();
        assert_eq!(placed, ["models/ls/ls9/v_awp.mdl"]);
        assert!(game.join("models/ls/ls9/v_awp.mdl").is_file());
        assert!(std::fs::read_to_string(game.join(DATA).join("content.ini")).unwrap().contains("weapon weapon_awp all models/ls/ls9/v_awp.mdl - -"));
        assert!(add(&game, "skins", 9, &json!({}), &[src.join("v_awp.mdl")]).is_err(), "once");
        remove(&game, "skins", 9).unwrap();
        assert!(!game.join("models/ls/ls9/v_awp.mdl").exists());
        assert!(load(&game).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_plain_game_paths_are_joined() {
        for bad in ["C:\\x", "C:/x", "c:x", "\\\\host\\share\\x.mdl", "//host/share/x.mdl", "/etc/x", "models/../../x", "models/./x.mdl", "models\\player\\x.mdl", "", "x.mdl", "addons/amxmodx/configs/x.ini", "models/x.mdl:stream"] {
            assert!(crate::sys::game_asset_rel(bad).is_none(), "{bad}");
        }
        for good in ["models/player/x/x.mdl", "sound/ls/x.wav", "sprites/x.spr", "Models/x.mdl"] {
            assert_eq!(crate::sys::game_asset_rel(good), Some(Path::new(good)), "{good}");
        }
        // a left_out entry naming another place isn't looked at (kept, not "gone")
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "leftout-bad-").unwrap();
        let mut v = json!({"time": 1, "left_out": [{"for": "an effect", "kind": "model", "file": "\\\\host\\share\\x.mdl", "why": "broken"}, {"for": "an effect", "kind": "model", "file": "C:\\x.mdl", "why": "broken"}]});
        drop_stale(&dir.join("cstrike"), &mut v);
        assert_eq!(v["left_out"].as_array().unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn left_out_from_before_a_change_goes() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "leftout-").unwrap();
        let game = dir.join("cstrike");
        let valve = dir.join("valve");
        for (d, rel) in [(&valve, "models/player/barney/barney.mdl"), (&game, "models/player/tank/tank.mdl"), (&game, crate::tools::classes::FILE_REL)] {
            std::fs::create_dir_all(d.join(rel).parent().unwrap()).unwrap();
            std::fs::write(d.join(rel), b"x").unwrap();
            // (an hour old, but classes.ini: changed now)
            if rel != crate::tools::classes::FILE_REL {
                let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
                std::fs::File::options().write(true).open(d.join(rel)).unwrap().set_modified(old).unwrap();
            }
        }
        let now = changed_at(&game.join(crate::tools::classes::FILE_REL));
        let status = |time: i64| {
            json!({"map": "ze_x", "mode": "ze", "time": time, "left_out": [
                {"for": "class My Scout (my_scout)", "kind": "model", "file": "models/player/barney/barney.mdl", "why": "broken"},
                {"for": "weapon Gun (gun)", "kind": "model", "file": "models/player/tank/tank.mdl", "why": "full"},
                {"for": "an effect", "kind": "model", "file": "models/gone.mdl", "why": "broken"}]})
        };
        // a game after every change: all of it stays, but a file that's gone since (the valve one is found)
        let mut v = status(now + 60);
        drop_stale(&game, &mut v);
        assert_eq!(v["left_out"].as_array().unwrap().len(), 2, "{v}");
        assert_eq!(v["stale"], 1);
        // classes.ini changed after the game: the class's note goes, the weapon's stays
        let mut v = status(now - 60);
        drop_stale(&game, &mut v);
        let left: Vec<&str> = v["left_out"].as_array().unwrap().iter().filter_map(|i| i["for"].as_str()).collect();
        assert_eq!(left, ["weapon Gun (gun)"], "{v}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
