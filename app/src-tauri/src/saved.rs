//! Settings saved for the next game: without a game running, the Bots, Rules, Fun and
//! Add-ons pages read and change the files the Game Mode Menu applies when a map starts
//! (data/gamemodes/global.cfg, mode_<id>.cfg, addons.txt, addon_<id>.cfg), written the way
//! the menu writes them. A running game holds these in memory and writes them back over
//! anything changed here, so while one runs the pages change it live and these refuse.
//!
//! What settings there are (names, choices, which page, saved for every mode or per mode)
//! comes from the plugin's own SETTINGS table, read from its source at build time, so the
//! pages work before a game has ever run.

use crate::app_api::{cfg_values, current_mode, effective, known_mode, save_bots, set_cfg_values};
use crate::game::Game;
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

const PLUGIN: &str = include_str!("../../../plugins/scripting/gamemodes.sma");
/// The bots' languages (LS_LANG_CODE / LS_LANG_NAME), gm_botlang's choices.
const BOTLANG: &str = include_str!("../../../plugins/scripting/include/ls_botlang.inc");

/// The plugin's page numbers (CAT_*) and where a setting is saved (SC_*).
pub const CAT_HIDDEN: u8 = 0;
pub const CAT_BOT: u8 = 1;
pub const CAT_MATCH: u8 = 2;
pub const CAT_FUN: u8 = 3;
pub const SC_NONE: u8 = 0;
pub const SC_GLOBAL: u8 = 1;
pub const SC_MODE: u8 = 2;

/// One row of gamemodes.sma's SETTINGS table.
#[derive(Debug, Clone, PartialEq)]
pub struct Def {
    pub cvar: String,
    pub name: String,
    pub values: String,
    pub labels: String,
    pub cat: u8,
    pub scope: u8,
    /// the mode flag it needs (modes.ini: "w" normal rounds, "g" GunGame, "z" Zombie Plague), or ""
    pub flag: String,
}

/// The SETTINGS table's rows, from `{ "cvar", "Name", "values", "labels", CAT_X, SC_Y, "flag" }`.
pub fn parse_defs(src: &str) -> Vec<Def> {
    let Some(start) = src.find("new const SETTINGS[][SettingData] =") else { return vec![] };
    let mut out = Vec::new();
    for line in src[start..].lines().skip(2) {
        let l = line.trim();
        if l == "}" {
            break;
        }
        if !l.starts_with('{') {
            continue;
        }
        let quoted: Vec<&str> = l.split('"').skip(1).step_by(2).collect();
        let cat = ["CAT_HIDDEN", "CAT_BOT", "CAT_MATCH", "CAT_FUN"].iter().position(|c| l.contains(c));
        let scope = ["SC_NONE", "SC_GLOBAL", "SC_MODE"].iter().position(|c| l.contains(c));
        if let (true, Some(cat), Some(scope)) = (quoted.len() >= 4, cat, scope) {
            out.push(Def { cvar: quoted[0].into(), name: quoted[1].into(), values: quoted[2].into(), labels: quoted[3].into(), cat: cat as u8, scope: scope as u8, flag: quoted.get(4).copied().unwrap_or("").into() });
        }
    }
    out
}

pub fn defs() -> &'static [Def] {
    static DEFS: OnceLock<Vec<Def>> = OnceLock::new();
    DEFS.get_or_init(|| parse_defs(PLUGIN))
}

/// gamemodes.sma's MODE_FAMILIES: a cvar prefix and the modes whose rows start with it (the
/// first prefix that fits a cvar decides; any other row is every mode's).
pub fn families() -> Vec<(String, Vec<String>)> {
    let Some(i) = PLUGIN.find("new const MODE_FAMILIES[][][] =") else { return vec![] };
    let r = &PLUGIN[i..];
    let q: Vec<&str> = r[..r.find("\n}").unwrap_or(r.len())].split('"').skip(1).step_by(2).collect();
    q.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0].to_string(), c[1].split_whitespace().map(String::from).collect())).collect()
}

/// The modes a setting belongs to (None: every mode), as the plugin's family_ok decides.
pub fn family_of(cvar: &str) -> Option<Vec<String>> {
    families().into_iter().find(|(p, _)| cvar.starts_with(p.as_str())).map(|(_, m)| m)
}

/// The bot and fun settings every mode shares: what Reset bot and fun settings clears.
fn shared_bot_fun(d: &Def) -> bool {
    d.scope == SC_GLOBAL && (d.cat == CAT_BOT || d.cat == CAT_FUN)
}

/// Pawn's parse(): words, or "quoted strings".
pub(crate) fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line.trim_start();
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('"') {
            let end = r.find('"').unwrap_or(r.len());
            out.push(r[..end].to_string());
            rest = r.get(end + 1..).unwrap_or("");
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            out.push(rest[..end].to_string());
            rest = &rest[end..];
        }
        rest = rest.trim_start();
    }
    out
}

/// Lines of a config file that aren't blank or comments.
fn entries(text: &str) -> impl Iterator<Item = Vec<String>> + '_ {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';') && !l.starts_with('/')).map(words)
}

fn read(p: &Path) -> String {
    crate::sys::read_latin1(p).unwrap_or_default()
}

/// The last value a list of config files gives a cvar, in order.
fn last_value(files: &[std::path::PathBuf], cvar: &str) -> Option<String> {
    files.iter().flat_map(|p| cfg_values(p)).filter(|(k, _)| k.eq_ignore_ascii_case(cvar)).last().map(|(_, v)| v)
}

/// What the last game said (status.json stays after it closes): setting and add-on setting values.
fn last_status(g: &Game) -> HashMap<String, String> {
    read(&g.data.join("status.json"))
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["t"] == "setting" || v["t"] == "addonset")
        .filter_map(|v| Some((v["cvar"].as_str()?.to_lowercase(), v["value"].as_str()?.to_string())))
        .collect()
}

/// A setting's choices here: the Enhanced bot roster only where its file is (as setting_choices).
fn choices(g: &Game, d: &Def) -> (String, String) {
    if d.cvar == "bot_profile_db" && !g.dir.join("BotProfileEnhanced.db").is_file() {
        return ("BotProfile.db".into(), "Classic".into());
    }
    table_choices(d)
}

/// `new const NAME[] = "..."` from the plugin's source.
fn const_str(src: &str, name: &str) -> String {
    let key = format!("new const {name}[] = \"");
    src.find(&key).map(|i| &src[i + key.len()..]).map(|r| r[..r.find('"').unwrap_or(r.len())].to_string()).unwrap_or_default()
}

/// The quoted items of `stock const NAME[..][] = { "a", "b", ... }`.
fn const_list(src: &str, name: &str) -> Vec<String> {
    let Some(i) = src.find(&format!("stock const {name}[")) else { return vec![] };
    let r = &src[i..];
    let (Some(a), Some(b)) = (r.find('{'), r.find('}')) else { return vec![] };
    r[a + 1..b].split('"').skip(1).step_by(2).map(String::from).collect()
}

/// A setting's choices as the game's menu offers them (gamemodes.sma setting_choices): the
/// server language's ("@lang") and the bots' languages filled in, else the table's own.
pub fn table_choices(d: &Def) -> (String, String) {
    if d.values == "@lang" {
        return (const_str(PLUGIN, "LANG_VALUES"), const_str(PLUGIN, "LANG_LABELS"));
    }
    let main = d.cvar == "gm_botlang";
    if main || d.cvar == "gm_botlang_other" {
        let (codes, names) = (const_list(BOTLANG, "LS_LANG_CODE"), const_list(BOTLANG, "LS_LANG_NAME"));
        let (mut values, mut labels) = if main { ("auto".to_string(), "Same as the app".to_string()) } else { ("en any".to_string(), "English|Any".to_string()) };
        for (c, n) in codes.iter().zip(&names).skip(usize::from(!main)) {
            values.push_str(&format!(" {c}"));
            labels.push_str(&format!("|{n}"));
        }
        return (values, labels);
    }
    (d.values.clone(), d.labels.clone())
}

fn cfg_dir(g: &Game) -> std::path::PathBuf {
    g.dir.join("addons/amxmodx/configs/gamemodes")
}

/// The modes modes.ini lists, as the plugin reports them.
pub(crate) fn modes(g: &Game) -> Vec<Value> {
    entries(&read(&cfg_dir(g).join("modes.ini")))
        .filter(|w| w.len() >= 2 && crate::maps::safe_arg(&w[0]))
        .map(|w| {
            let get = |i: usize| w.get(i).cloned().unwrap_or_default();
            json!({"id": w[0], "name": w[1], "desc": get(2), "flags": get(4), "options": i32::from(!get(3).is_empty())})
        })
        .collect()
}

/// The add-ons addons.ini lists: [id, name, plugins, description, command].
fn addon_rows(g: &Game) -> Vec<Vec<String>> {
    entries(&read(&cfg_dir(g).join("addons.ini"))).filter(|w| w.len() >= 3 && crate::maps::safe_arg(&w[0])).collect()
}

fn addons_on(g: &Game) -> Vec<String> {
    read(&g.data.join("addons.txt")).lines().map(|l| l.trim().to_lowercase()).filter(|l| !l.is_empty()).collect()
}

/// An add-on's settings (configs/gamemodes/addons/<id>.ini): [cvar, name, values, labels].
fn addon_sets(g: &Game, id: &str) -> Vec<Vec<String>> {
    entries(&read(&cfg_dir(g).join(format!("addons/{id}.ini")))).filter(|w| w.len() >= 4).collect()
}

/// Everything the pages show for the next game in `mode`.
fn saved_view(g: &Game, mode: &str) -> Value {
    let status = last_status(g);
    // (what someone chose: in the saved files, not only the configs' defaults; Career's plan trail
    // switch shows the Career default, on, until it's someone's choice)
    let saved: Vec<(String, String)> = [g.data.join("global.cfg"), g.data.join(format!("mode_{mode}.cfg"))].iter().flat_map(|p| cfg_values(p)).collect();
    let settings: Vec<Value> = defs()
        .iter()
        // (live-only ones, like freezing the bots, aren't saved: nothing to set before a game)
        .filter(|d| d.cat != CAT_HIDDEN && d.scope != SC_NONE)
        .map(|d| {
            let (values, labels) = choices(g, d);
            let lower = d.cvar.to_lowercase();
            let value = effective(g, mode, &lower).or_else(|| status.get(&lower).cloned()).unwrap_or_default();
            let own = saved.iter().any(|(k, _)| k.eq_ignore_ascii_case(&lower));
            json!({"cvar": d.cvar, "name": d.name, "cat": d.cat, "scope": d.scope, "value": value, "values": values, "labels": labels, "visible": 1, "own": own})
        })
        .collect();
    let on = addons_on(g);
    let mut addons = Vec::new();
    let mut addonsets = Vec::new();
    for w in addon_rows(g) {
        let id = &w[0];
        let is_on = on.contains(&id.to_lowercase());
        // (offline nothing is loaded yet: what's on is what the next game loads)
        addons.push(json!({"id": id, "name": w[1], "desc": w.get(3).cloned().unwrap_or_default(), "on": i32::from(is_on), "loaded": i32::from(is_on)}));
        if !is_on {
            continue;
        }
        let files = [cfg_dir(g).join(format!("addons/{id}.cfg")), g.data.join(format!("addon_{id}.cfg"))];
        for s in addon_sets(g, id) {
            let value = last_value(&files, &s[0]).or_else(|| status.get(&s[0].to_lowercase()).cloned()).unwrap_or_default();
            addonsets.push(json!({"addon": id, "cvar": s[0], "name": s[1], "value": value, "values": s[2], "labels": s[3]}));
        }
    }
    let bots = crate::app_api::saved_bot_count(&g.data, mode);
    let map = read(&g.data.join("lastmap.txt")).trim().to_string();
    let foundation = crate::setup::record::Record::open(&g.dir).component_ids().iter().any(|c| c == "foundation");
    json!({"mode": mode, "map": map, "bots": bots, "modes": modes(g), "settings": settings, "addons": addons, "addonsets": addonsets, "foundation": foundation})
}

/// blocked's words as templates the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const BLOCKED_TEXTS: [crate::i18n::Msg; 2] = [
    crate::i18n::Msg::new("saved.remoteOffline", "Changing settings before a game isn't possible for a server on another machine yet. Start the server to change them."),
    crate::i18n::Msg::new("saved.changeLive", "The game is running now: change it live instead."),
];

/// Why the saved settings can't be changed from here now, if they can't.
pub(crate) fn blocked(g: &Game) -> Option<&'static str> {
    if g.remote.is_some() {
        return Some("Changing settings before a game isn't possible for a server on another machine yet. Start the server to change them.");
    }
    if crate::backup::restoring_game(&g.hl) {
        return Some(crate::backup::RESTORING_GAME);
    }
    // (starting counts too: the console doesn't answer for the first 10-30 seconds, and the
    // plugin writes what it holds back over a change made meanwhile once the map starts)
    let starting = if g.dedicated { crate::servers::running_at(&g.hl) } else { crate::game::game_open() };
    if starting || g.state()["online"] == json!(true) {
        return Some("The game is running now: change it live instead.");
    }
    None
}

type Reply = (StatusCode, Json<Value>);

fn answer(r: Result<Value, String>) -> Reply {
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

/// Runs a change to the saved files, off the async threads, once nothing stands in its way.
async fn change(st: Shared, headers: HeaderMap, f: impl FnOnce(&Game) -> Result<(), String> + Send + 'static) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(g) = st.game() else { return answer(Err(crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en().into())) };
    let r = tokio::task::spawn_blocking(move || {
        // (one change at a time: two at once would each write back the file as they read it)
        static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(why) = blocked(&g) {
            return Err(why.to_string());
        }
        std::fs::create_dir_all(&g.data).map_err(|e| crate::i18n::Msg::new("browser.couldntSaveWhy", "Couldn't save it ({{reason}}).").arg("reason", &e).en())?;
        f(&g)
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("saved.couldntSave", "Couldn't save it.").en().into()));
    answer(r.map(|()| json!({"ok": true})))
}

#[derive(Deserialize)]
struct ViewQuery {
    #[serde(default)]
    mode: Option<String>,
}

/// The settings the next game starts with, for `mode` (or the mode it starts in).
async fn api_saved(State(st): State<Shared>, Query(q): Query<ViewQuery>) -> Json<Value> {
    let Some(g) = st.game() else { return Json(json!({"error": crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en()})) };
    if g.remote.is_some() {
        return Json(json!({"error": blocked(&g).unwrap_or_default()}));
    }
    let v = tokio::task::spawn_blocking(move || {
        let mode = q.mode.filter(|m| crate::maps::safe_arg(m) && known_mode(&g, m)).unwrap_or_else(|| current_mode(&g));
        saved_view(&g, &mode)
    })
    .await
    .unwrap_or_else(|_| json!({"error": crate::i18n::Msg::new("saved.couldntReadTheSettings", "Couldn't read the settings.").en()}));
    Json(v)
}

#[derive(Deserialize)]
struct SetReq {
    /// the mode a per-mode setting is saved for (the mode it starts in when left out)
    #[serde(default)]
    mode: Option<String>,
    cvar: String,
    value: String,
}

/// Where one setting goes, checked against the plugin's table: (file, cvar, value).
fn place(g: &Game, req: &SetReq) -> Result<std::path::PathBuf, String> {
    let d = defs().iter().find(|d| d.cvar.eq_ignore_ascii_case(&req.cvar) && d.cat != CAT_HIDDEN).ok_or_else(|| crate::i18n::Msg::new("saved.isntSettingHere", "That isn't a setting here.").en())?;
    if !choices(g, d).0.split_whitespace().any(|v| v == req.value) {
        return Err(crate::i18n::Msg::new("saved.notAChoice", "{{value}} isn't a choice for {{setting}}.").arg("value", &req.value).arg("setting", &d.name).en());
    }
    match d.scope {
        SC_GLOBAL => Ok(g.data.join("global.cfg")),
        SC_MODE => {
            let mode = req.mode.clone().unwrap_or_else(|| current_mode(g));
            if !crate::maps::safe_arg(&mode) || !known_mode(g, &mode) {
                return Err(crate::i18n::Msg::new("saved.thatModeIsntInstalled", "That mode isn't installed.").en().into());
            }
            Ok(g.data.join(format!("mode_{mode}.cfg")))
        }
        _ => Err(crate::i18n::Msg::new("saved.thatSettingIsntSaved", "That setting isn't saved.").en().into()),
    }
}

async fn api_saved_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SetReq>) -> Reply {
    change(st, headers, move |g| {
        let file = place(g, &req)?;
        set_cfg_values(&file, &[(req.cvar.to_lowercase(), req.value)]).map_err(|e| crate::i18n::Msg::new("crashes.couldntSaveSettingWhy", "Couldn't save the setting ({{reason}}).").arg("reason", &e).en())
    })
    .await
}

#[derive(Deserialize)]
struct BotsReq {
    bots: u32,
    /// the mode the count is picked for (Play's, Settings' mode picker): its own count picked in
    /// game goes, so this one is what it starts with
    #[serde(default)]
    mode: Option<String>,
}

async fn api_saved_bots(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<BotsReq>) -> Reply {
    change(st, headers, move |g| save_bots(&g.dir, req.mode.as_deref(), req.bots).map_err(|e| crate::i18n::Msg::new("saved.couldntSaveTheBotCount", "Couldn't save the bot count ({{reason}}).").arg("reason", &e).en()))
        .await
}

#[derive(Deserialize)]
struct AddonReq {
    id: String,
    /// switch it on or off...
    #[serde(default)]
    on: Option<bool>,
    /// ...or change one of its settings
    #[serde(default)]
    cvar: Option<String>,
    #[serde(default)]
    value: Option<String>,
}

async fn api_saved_addon(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<AddonReq>) -> Reply {
    change(st, headers, move |g| {
        let ini = cfg_dir(g).join("addons.ini");
        if let Some(on) = req.on {
            // what the plugin writes when one is switched (sounds.rs does the same for Sounds)
            let (txt, plugins) = crate::sounds::write_addons_offline(&read(&ini), &read(&g.data.join("addons.txt")), &req.id, on)?;
            crate::safety::before("Settings", &crate::i18n::Msg::new("saved.history.addon", "Switched the {{addon}} add-on").arg("addon", &req.id).en(), &g.data.join("addons.txt"));
            crate::sys::write_latin1_atomic(&g.data.join("addons.txt"), &txt).map_err(|e| e.to_string())?;
            crate::sys::write_latin1_atomic(&g.dir.join("addons/amxmodx/configs/plugins-gmaddons.ini"), &plugins).map_err(|e| e.to_string())?;
            return Ok(());
        }
        let (Some(cvar), Some(value)) = (req.cvar, req.value) else { return Err(crate::i18n::Msg::new("saved.nothingToChange", "Nothing to change.").en().into()) };
        let id = addon_rows(g).into_iter().map(|w| w[0].clone()).find(|i| i.eq_ignore_ascii_case(&req.id)).ok_or_else(|| crate::i18n::Msg::new("sounds.thatAddOnIsntInstalled", "That add-on isn't installed.").en())?;
        let set = addon_sets(g, &id).into_iter().find(|s| s[0].eq_ignore_ascii_case(&cvar)).ok_or_else(|| crate::i18n::Msg::new("saved.isntOneSettings", "That isn't one of its settings.").en())?;
        if !set[2].split_whitespace().any(|v| v == value) || !crate::maps::safe_arg(&value) {
            return Err(crate::i18n::Msg::new("saved.notAChoice", "{{value}} isn't a choice for {{setting}}.").arg("value", &value).arg("setting", &set[1]).en());
        }
        set_cfg_values(&g.data.join(format!("addon_{id}.cfg")), &[(set[0].clone(), value)]).map_err(|e| crate::i18n::Msg::new("crashes.couldntSaveSettingWhy", "Couldn't save the setting ({{reason}}).").arg("reason", &e).en())
    })
    .await
}

#[derive(Deserialize)]
struct ResetReq {
    /// "shared": every bot and fun setting all modes share; "mode": one mode's own settings
    what: String,
    #[serde(default)]
    mode: Option<String>,
}

/// global.cfg without the shared bot and fun settings (the bot count and the rest stay).
fn without_shared(text: &str) -> String {
    let keep: Vec<&str> = text
        .lines()
        .filter(|l| {
            let cvar = l.split_whitespace().next().unwrap_or("");
            !defs().iter().any(|d| shared_bot_fun(d) && d.cvar.eq_ignore_ascii_case(cvar))
        })
        .collect();
    keep.join("\n") + "\n"
}

async fn api_saved_reset(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ResetReq>) -> Reply {
    change(st, headers, move |g| match req.what.as_str() {
        "shared" => {
            let path = g.data.join("global.cfg");
            if !path.is_file() {
                return Ok(());
            }
            crate::safety::before("Settings", &crate::i18n::Msg::new("saved.history.resetShared", "Reset the shared bot and fun settings").en(), &path);
            crate::sys::write_latin1_atomic(&path, &without_shared(&read(&path))).map_err(|e| crate::i18n::Msg::new("saved.couldntResetWhy", "Couldn't reset them ({{reason}}).").arg("reason", &e).en())
        }
        "mode" => {
            let mode = req.mode.unwrap_or_else(|| current_mode(g));
            if !crate::maps::safe_arg(&mode) || !known_mode(g, &mode) {
                return Err(crate::i18n::Msg::new("saved.thatModeIsntInstalled", "That mode isn't installed.").en().into());
            }
            crate::safety::before("Settings", &crate::i18n::Msg::new("saved.history.resetMode", "Reset the {{mode}} mode's settings").arg("mode", &mode).en(), &g.data.join(format!("mode_{mode}.cfg")));
            match std::fs::remove_file(g.data.join(format!("mode_{mode}.cfg"))) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(crate::i18n::Msg::new("saved.couldntResetWhy", "Couldn't reset them ({{reason}}).").arg("reason", &e).en()),
                _ => Ok(()),
            }
        }
        _ => Err(crate::i18n::Msg::new("saved.nothingToReset", "Nothing to reset.").en().into()),
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/app/saved-settings", get(api_saved).post(api_saved_set))
        .route("/api/app/saved-settings/bots", post(api_saved_bots))
        .route("/api/app/saved-settings/addon", post(api_saved_addon))
        .route("/api/app/saved-settings/reset", post(api_saved_reset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_table_reads() {
        let d = defs();
        assert!(d.len() > 100);
        let style = d.iter().find(|d| d.cvar == "gm_botstyle").unwrap();
        assert_eq!((style.cat, style.scope), (CAT_BOT, SC_GLOBAL));
        assert!(style.labels.starts_with("Original|"));
        let ff = d.iter().find(|d| d.cvar == "mp_friendlyfire").unwrap();
        assert_eq!((ff.values.as_str(), ff.scope), ("0 1", SC_MODE));
        // the last row, without a comma after it
        assert!(d.iter().any(|d| d.cvar == "gm_infmoney"));
        assert_eq!(d.iter().find(|d| d.cvar == "bot_quota").unwrap().cat, CAT_HIDDEN);
    }

    /// The choices the game fills in itself (setting_choices): every server and bot language,
    /// one label per value; ls_heal_slot is saved per mode.
    #[test]
    fn filled_in_choices() {
        let row = |c: &str| defs().iter().find(|d| d.cvar == c).unwrap_or_else(|| panic!("{c}"));
        for c in ["amx_language", "gm_botlang", "gm_botlang_other"] {
            let (v, l) = table_choices(row(c));
            let n = v.split_whitespace().count();
            assert!(n > 30, "{c}: {v}");
            assert_eq!(l.split('|').count(), n, "{c}: one label per value");
        }
        assert!(table_choices(row("gm_botlang")).0.starts_with("auto en de "));
        assert!(table_choices(row("gm_botlang_other")).0.starts_with("en any de "));
        assert!(table_choices(row("amx_language")).0.starts_with("en ru "));
        assert_eq!(family_of("gm_ze_knockback"), Some(vec!["ze".to_string()]));
        // ZE's speeds and its classic options (the options' first choice is how it played before: off)
        for (c, n, first) in [("gm_ze_zombie_speed", 4, "250"), ("gm_ze_human_speed_bonus", 4, "0"), ("gm_ze_release", 4, "0"), ("gm_ze_late_zombie", 2, "0"), ("gm_ze_first_health", 3, "0"), ("gm_ze_knockback_duck", 3, "1")] {
            assert_eq!(family_of(c), Some(vec!["ze".to_string()]), "{c}");
            let r = row(c);
            assert_eq!((r.cat, r.scope, r.values.split(' ').count(), r.labels.split('|').count(), r.values.split(' ').next()), (CAT_MATCH, SC_MODE, n, n, Some(first)), "{c}");
        }
        // Zombie Plague 4.3's and 5.0's own cvars: only their version's modes (the zp_ family is all three)
        assert_eq!(family_of("zp_human_health"), Some(vec!["zombie".to_string()]));
        assert_eq!(family_of("zp_sniper_chance"), Some(vec!["zp5".to_string()]));
        assert_eq!(family_of("zp_starting_ammo_packs").map(|m| m.len()), Some(3));
        // (the first prefix that fits decides: 5.0's multiplier isn't 4.3's zp_zombie_first_hp, nor zp_leap_zombie 4.3's zp_leap_zombies)
        assert_eq!(family_of("zp_zombie_first_hp_multiplier"), Some(vec!["zp5".to_string()]));
        assert_eq!(family_of("zp_leap_zombies"), Some(vec!["zombie".to_string()]));
        assert_eq!(family_of("zp_leap_zombie"), Some(vec!["zp5".to_string()]));
        assert_eq!(family_of("zp_gamemode_delay"), Some(vec!["zp5".to_string(), "ze".to_string()]));
        assert_eq!(family_of("zp_remove_doors"), Some(vec!["zombie".to_string(), "zp5".to_string()]));
        assert_eq!(family_of("gm_ze_zombie_gravity"), Some(vec!["ze".to_string()]));
        // Base Builder's bot switch itself (gm_botbuild, no underscore after it) is Base Builder's
        assert_eq!(family_of("gm_botbuild"), Some(vec!["basebuilder".to_string()]));
        assert_eq!(family_of("fn_freeze_duration"), Some(vec!["deathrace".to_string()]));
        // (the game DLL's vehicle switches: Fun's rows only; Racing sets mp_ls_vehicles from Racers can fight)
        assert_eq!(family_of("mp_ls_vehicles"), Some(vec!["fun".to_string()]));
        // Battle Royale's squad-only rows, and gm_components' pieces it turns on
        assert_eq!(family_of("br_bleed"), Some(vec!["br_duo".to_string(), "br_squads".to_string()]));
        assert_eq!(family_of("br_drops").map(|m| m.len()), Some(3));
        assert_eq!(family_of("ls_ammo_scarce").map(|m| m.len()), Some(3));
        assert_eq!(family_of("ls_squad_ff"), Some(vec!["br_duo".to_string(), "br_squads".to_string()]));
        // Hide and Seek's rows are Classic's and Chase's
        assert_eq!(family_of("hns_hidetime"), Some(vec!["hns".to_string(), "hns_chase".to_string()]));
        assert_eq!((row("bb_unlocks").values.as_str(), row("bb_prep_time").values.as_str()), ("0 1 2", "20 30 40 60"));
        assert_eq!(table_choices(row("zp_human_armor_default")).0, "0 100 200");
        assert_eq!(family_of("gm_gg_order").map(|m| m.len()), Some(3));
        // GunGame's team-only and solo-only rows (teamplay ignores handicaps and the bots' grenade skip)
        assert_eq!(family_of("gg_teamplay_knife_mod"), Some(vec!["gungame_team".to_string()]));
        assert_eq!(family_of("gg_handicap_on"), Some(vec!["gungame".to_string(), "gungame_solo".to_string()]));
        assert_eq!(family_of("gg_nade_refresh").map(|m| m.len()), Some(3));
        assert_eq!(family_of("mp_roundtime"), None);
        // the game's general rules every mode has (Top speed is Surf's)
        for c in ["mp_winlimit", "mp_tkpunish", "mp_autokick", "mp_forcecamera", "sv_alltalk", "mp_flashlight"] {
            assert_eq!((family_of(c), row(c).scope), (None, SC_MODE), "{c}");
        }
        assert_eq!(family_of("sv_maxvelocity"), Some(vec!["surf".to_string()]));
        assert_eq!(row("gm_gg_order").flag, "g");
        let heal = row("ls_heal_slot");
        assert_eq!((heal.values.as_str(), heal.cat, heal.scope), ("1 0", CAT_MATCH, SC_MODE));
    }

    /// Reset brings every shared bot and fun setting back from base.cfg, so each needs its default there.
    #[test]
    fn base_cfg_has_every_shared_default() {
        let base = include_str!("../../../plugins/configs/gamemodes/base.cfg");
        let set: Vec<String> = base.lines().filter_map(|l| l.split_whitespace().next()).map(str::to_lowercase).collect();
        // (the roster isn't: a bot style picks its own, and the plugin resets it by itself)
        let missing: Vec<&str> = defs().iter().filter(|d| shared_bot_fun(d) && d.cvar != "bot_profile_db" && !set.contains(&d.cvar)).map(|d| d.cvar.as_str()).collect();
        assert!(missing.is_empty(), "base.cfg has no default for {missing:?}");
    }

    /// The plan trail (gm_trail): off by default (Quick play, hosted and dedicated servers), on in
    /// Practice (its mode cfg) and Career nights (gamemodes.sma apply_trail, when nobody saved a
    /// choice); the plugin's own default is off too, and the game's default isn't anyone's choice.
    #[test]
    fn plan_trail_on_only_in_career_and_practice() {
        let last = |text: &str| text.lines().filter_map(|l| { let mut w = l.split_whitespace(); (w.next() == Some("gm_trail")).then(|| w.next().unwrap_or("").to_string()) }).last();
        assert_eq!(last(include_str!("../../../plugins/configs/gamemodes/base.cfg")).as_deref(), Some("0"));
        assert_eq!(last(include_str!("../../../plugins/configs/gamemodes/practice.cfg")).as_deref(), Some("1"));
        for m in ["classic", "match", "csdm"] {
            let cfg = std::fs::read_to_string(format!("{}/../../plugins/configs/gamemodes/{m}.cfg", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default();
            assert_eq!(last(&cfg), None, "{m}.cfg leaves the trail to base.cfg");
        }
        // (line endings as checked out: CRLF on a Windows checkout with core.autocrlf)
        let gm = include_str!("../../../plugins/scripting/gamemodes.sma").replace("\r\n", "\n");
        let at = gm.find("apply_trail()\n{").expect("apply_trail");
        let body = &gm[at..at + 500];
        assert!(body.contains("!g_SavedHas[s] && !g_Career && ls_career_on()") && body.contains("set_cvar_string(\"gm_trail\", \"1\")"), "{body}");
        assert!(gm.contains("career_clean(quota)\n{\n\tapply_trail()"));
        let trail = include_str!("../../../plugins/scripting/gm_trail.sma");
        assert!(trail.contains("register_cvar(\"gm_trail\", \"0\")") && trail.contains("register_cvar(\"gm_trail_explicit\", \"0\")"));
    }

    #[test]
    fn reset_keeps_count_and_rules() {
        let text = "// Saved by the Game Mode Menu\nbot_quota \"9\"\ngm_botstyle \"6\"\nGM_HB_AIM \"0\"\ngm_rtv \"0\"\ngm_tracers \"2\"\ngm_mappresets \"0\"\n";
        assert_eq!(without_shared(text), "// Saved by the Game Mode Menu\nbot_quota \"9\"\ngm_rtv \"0\"\ngm_mappresets \"0\"\n");
    }

    #[test]
    fn pawn_words() {
        assert_eq!(words(r#"hook   "Grappling hook"  "a.amxx b.amxx"  "Bind a key"  """#), vec!["hook", "Grappling hook", "a.amxx b.amxx", "Bind a key", ""]);
        assert_eq!(words("csb_hook_pull \"Pull speed\" \"500 700\" \"Slow|Fast\""), vec!["csb_hook_pull", "Pull speed", "500 700", "Slow|Fast"]);
    }
}
