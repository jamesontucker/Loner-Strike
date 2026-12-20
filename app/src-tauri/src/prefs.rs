//! The Settings page's app-wide settings: updates, keeping servers running, phone
//! sign-out, storage, game folders added by hand, diagnostics, and which of a game's
//! settings files a backup takes (backup.rs).

use crate::app_api::{edit_settings, load_settings};
use crate::i18n::Msg;
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

type Reply = (StatusCode, Json<Value>);

fn ok(v: Value) -> Reply {
    (StatusCode::OK, Json(v))
}
fn err(msg: impl Into<String>) -> Reply {
    (StatusCode::OK, Json(json!({"error": msg.into()})))
}
/// A message the panel can translate (i18n.rs).
fn fail(m: Msg) -> Reply {
    (StatusCode::OK, Json(m.error_json()))
}
fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

// ---- simple switches --------------------------------------------------------------

async fn api_prefs() -> Json<Value> {
    let s = load_settings();
    Json(prefs_json(&s))
}

/// Color vision modes (Settings › Accessibility; the app page's cvd.ts has the palettes)
pub const COLOR_VISION: &[&str] = &["normal", "deuteranopia", "protanopia", "tritanopia"];

fn prefs_json(s: &crate::app_api::Settings) -> Value {
    json!({"auto_update": !s.manual_updates, "keep_servers": s.keep_servers, "game_folders": s.game_folders, "notify_joins": !s.mute_joins, "notify_helpers": !s.mute_helpers, "auto_backups": !s.no_auto_backups, "auto_radar": !s.no_auto_radar, "color_vision": s.color_vision.as_deref().unwrap_or("normal")})
}

#[derive(Deserialize)]
struct PrefsReq {
    auto_update: Option<bool>,
    keep_servers: Option<bool>,
    notify_joins: Option<bool>,
    notify_helpers: Option<bool>,
    auto_backups: Option<bool>,
    /// Settings › Game: radars made for maps that have none (tools/autoradar.rs)
    auto_radar: Option<bool>,
    /// one of COLOR_VISION
    color_vision: Option<String>,
}

async fn api_prefs_set(headers: HeaderMap, Json(req): Json<PrefsReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if req.color_vision.as_deref().is_some_and(|v| !COLOR_VISION.contains(&v)) {
        return fail(Msg::new("prefs.unknownColorVision", "Unknown color vision mode: use normal, deuteranopia, protanopia or tritanopia."));
    }
    let s = edit_settings(|s| {
        if let Some(v) = req.color_vision.as_deref() {
            s.color_vision = (v != "normal").then(|| v.to_string());
        }
        if let Some(v) = req.auto_update {
            s.manual_updates = !v;
        }
        if let Some(v) = req.keep_servers {
            s.keep_servers = v;
        }
        if let Some(v) = req.notify_joins {
            s.mute_joins = !v;
        }
        if let Some(v) = req.notify_helpers {
            s.mute_helpers = !v;
        }
        if let Some(v) = req.auto_backups {
            s.no_auto_backups = !v;
        }
        if let Some(v) = req.auto_radar {
            s.no_auto_radar = !v;
        }
    });
    if let Some(v) = req.auto_radar {
        crate::tools::autoradar::set_enabled(v);
    }
    ok(prefs_json(&s))
}

// ---- the mode lists' groups ------------------------------------------------------------

/// Where each mode of the game (or the X-Target server) is listed: its modes.ini line's group
/// (extras::parse_mode_groups: its own, else the built-in modes' by id, else More modes), and this
/// computer's own "Move to…" over that.
async fn api_mode_groups(State(st): State<Shared>) -> Json<Value> {
    let g = st.game();
    let modes = tokio::task::spawn_blocking(move || {
        let text = g.and_then(|g| crate::remote::game_file(&g, "addons/amxmodx/configs/gamemodes/modes.ini").ok().flatten()).map(|b| crate::sys::game_text(&b)).unwrap_or_default();
        crate::extras::parse_mode_groups(&text).into_iter().collect::<std::collections::BTreeMap<_, _>>()
    })
    .await
    .unwrap_or_default();
    let s = load_settings();
    let mut groups: Vec<&str> = crate::extras::MODE_GROUPS.to_vec();
    groups.push(crate::extras::MORE_MODES);
    // (the built-in modes' order inside their group; the others come after them, by name)
    let rank: std::collections::BTreeMap<&String, usize> = modes.keys().filter_map(|id| crate::extras::builtin_rank(id).map(|r| (id, r))).collect();
    Json(json!({"groups": groups, "modes": modes, "rank": rank, "moved": s.mode_groups}))
}

#[derive(Deserialize)]
struct MoveReq {
    mode: String,
    /// a group (MODE_GROUPS or "more"); null puts it back in its own
    group: Option<String>,
}

/// "Move to…" on a mode's card: kept in the app's settings, so the overlay and the phone list it
/// there too.
async fn api_mode_move(headers: HeaderMap, Json(req): Json<MoveReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let id_ok = !req.mode.is_empty() && req.mode.len() <= 31 && req.mode.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    let group_ok = req.group.as_deref().map_or(true, |g| crate::extras::MODE_GROUPS.contains(&g) || g == crate::extras::MORE_MODES);
    if !id_ok || !group_ok {
        return fail(Msg::new("prefs.unknownModeGroup", "Unknown mode or group."));
    }
    let s = edit_settings(|s| match &req.group {
        Some(g) => {
            s.mode_groups.insert(req.mode.clone(), g.clone());
        }
        None => {
            s.mode_groups.remove(&req.mode);
        }
    });
    ok(json!({"ok": true, "moved": s.mode_groups}))
}

// ---- phones -----------------------------------------------------------------------

/// A new phone access key: every phone signed in until now has to scan the new code.
async fn api_phone_reset(State(st): State<Shared>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let token = crate::app_api::new_token();
    edit_settings(|s| s.token = token.clone());
    *st.token.write().unwrap() = token;
    ok(crate::app_api::phone_status(&st))
}

// ---- storage ----------------------------------------------------------------------

fn dir_size(dir: &Path) -> u64 {
    crate::archive::walk(dir).iter().filter_map(|p| std::fs::symlink_metadata(p).ok()).filter(|m| m.is_file()).map(|m| m.len()).sum()
}

/// Downloaded mods and maps (kept so reinstalls don't download again).
fn download_dirs() -> Vec<PathBuf> {
    vec![crate::setup::fetch::cache_dir(), crate::localdata::dir("cache").join("downloads")]
}

/// Map pictures: GameBanana screenshots and the converted thumbnails.
fn picture_files() -> Vec<PathBuf> {
    let cache = crate::localdata::dir("cache");
    let mut out: Vec<PathBuf> = crate::archive::walk(&cache.join("gbshots"));
    for e in std::fs::read_dir(&cache).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_file() && p.extension().is_some_and(|x| x == "png" || x == "jpg") {
            out.push(p);
        }
    }
    out
}

async fn api_storage() -> Json<Value> {
    let v = tokio::task::spawn_blocking(|| {
        let downloads: u64 = download_dirs().iter().map(|d| dir_size(d)).sum();
        let pictures: u64 = picture_files().iter().filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum();
        json!({"downloads": downloads, "pictures": pictures, "folder": crate::sys::app_dir()})
    })
    .await
    .unwrap_or(json!({}));
    Json(v)
}

#[derive(Deserialize)]
struct ClearReq {
    what: String,
}

async fn api_storage_clear(headers: HeaderMap, Json(req): Json<ClearReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if crate::setup::current().state == "running" {
        return fail(Msg::new("prefs.setupRunning", "Wait for setup to finish first."));
    }
    let what = req.what.clone();
    tokio::task::spawn_blocking(move || match what.as_str() {
        "downloads" => {
            for d in download_dirs() {
                let _ = std::fs::remove_dir_all(&d);
                let _ = std::fs::create_dir_all(&d);
            }
        }
        "pictures" => {
            for p in picture_files() {
                let _ = std::fs::remove_file(p);
            }
        }
        _ => {}
    })
    .await
    .ok();
    ok(json!({"ok": true}))
}

#[derive(Deserialize)]
struct OpenUrlReq {
    url: String,
}

/// A web address that may be handed to the system: http(s) only, one plain line.
fn openable(url: &str) -> bool {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/')) && url.len() <= 2048 && url.bytes().all(|c| c.is_ascii_graphic() && c != b'"' && c != b'\\')
}

/// Opens an outside link in the default browser: the app's window is a web view that
/// can't open new tabs, so the page sends its links here (main.tsx). The computer only.
async fn api_open_url(headers: HeaderMap, Json(req): Json<OpenUrlReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if !openable(&req.url) {
        return fail(Msg::new("prefs.badAddress", "That address can't be opened."));
    }
    // the address goes straight to the program, never through a shell
    #[cfg(target_os = "macos")]
    let r = crate::sys::host_command("open").arg(&req.url).spawn().map(crate::sys::reap);
    #[cfg(windows)]
    let r = crate::sys::command("rundll32").args(["url.dll,FileProtocolHandler", &req.url]).spawn().map(crate::sys::reap);
    #[cfg(target_os = "linux")]
    let r = crate::sys::host_command("xdg-open").arg(&req.url).spawn().map(crate::sys::reap);
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    let r: std::io::Result<()> = Err(std::io::Error::other("unsupported"));
    match r {
        Ok(_) => ok(json!({"ok": true})),
        Err(e) => fail(Msg::new("prefs.openLinkFailed", "Couldn't open the link ({{reason}}).").arg("reason", e)),
    }
}

/// Shows the app's own folder (settings, caches, records) in Finder or Explorer.
async fn api_open_folder(headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let dir = crate::sys::app_dir();
    let _ = std::fs::create_dir_all(&dir);
    #[cfg(target_os = "macos")]
    let r = crate::sys::host_command("open").arg(&dir).spawn().map(crate::sys::reap);
    #[cfg(windows)]
    let r = crate::sys::host_command("explorer").arg(&dir).spawn().map(crate::sys::reap);
    #[cfg(target_os = "linux")]
    let r = crate::sys::host_command("xdg-open").arg(&dir).spawn().map(crate::sys::reap);
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    let r: std::io::Result<()> = Err(std::io::Error::other("unsupported"));
    match r {
        Ok(_) => ok(json!({"ok": true})),
        Err(e) => fail(Msg::new("prefs.openFolderFailed", "Couldn't open the folder ({{reason}}).").arg("reason", e)),
    }
}

// ---- game folders added by hand -----------------------------------------------------

/// A Half-Life folder the scan didn't find, checked like the ones it does.
pub fn custom_install(dir: &str) -> Option<crate::steam::Install> {
    let hl = PathBuf::from(dir);
    let games: Vec<String> = ["cstrike", "czero"].iter().filter(|g| crate::steam::find_ci(&hl.join(g), "liblist.gam").is_some_and(|p| p.is_file())).map(|g| g.to_string()).collect();
    if games.is_empty() {
        return None;
    }
    if cfg!(windows) {
        return Some(crate::steam::Install { hl, kind: "windows".into(), bottle: None, games, dedicated: false });
    }
    if cfg!(target_os = "linux") {
        return Some(crate::steam::Install { hl, kind: "linux".into(), bottle: None, games, dedicated: false });
    }
    // on a Mac it has to be in a CrossOver bottle, so it can run
    let s = hl.to_string_lossy().to_string();
    let i = s.find("/CrossOver/Bottles/")?;
    let bottle = s[i + 19..].split('/').next()?.to_string();
    s.contains("/drive_c/").then(|| crate::steam::Install { hl, kind: "crossover".into(), bottle: Some(bottle), games, dedicated: false })
}

#[derive(Deserialize)]
struct FolderReq {
    dir: String,
}

async fn api_folder_add(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<FolderReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let dir = crate::sys::clean_path(&req.dir);
    if custom_install(&dir).is_none() {
        return fail(if cfg!(target_os = "macos") {
            Msg::new("prefs.notGameFolderMac", "That isn't a Half-Life folder with Counter-Strike 1.6 or Condition Zero in it (it should have a cstrike or czero folder). On a Mac it also has to be inside a CrossOver bottle.")
        } else {
            Msg::new("prefs.notGameFolder", "That isn't a Half-Life folder with Counter-Strike 1.6 or Condition Zero in it (it should have a cstrike or czero folder).")
        });
    }
    let s = edit_settings(|s| {
        if !s.game_folders.contains(&dir) {
            s.game_folders.push(dir);
        }
    });
    folders_changed(st).await;
    ok(json!({"ok": true, "game_folders": s.game_folders}))
}

async fn api_folder_remove(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<FolderReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let s = edit_settings(|s| s.game_folders.retain(|d| *d != crate::sys::clean_path(&req.dir)));
    folders_changed(st).await;
    ok(json!({"ok": true, "game_folders": s.game_folders}))
}

/// The game folders changed: the games found are looked for again, and the app's own game picked
/// now when it had none (or its folder went), with no restart (B3)
async fn folders_changed(st: Shared) {
    let _ = tokio::task::spawn_blocking(move || {
        crate::maps::forget_local_games();
        crate::servers::refresh_local(&st);
    })
    .await;
    // (a game found this way gets the bots' ready-made navs once it's set up: H3)
    crate::navpack::kick();
}

// ---- where new servers go -------------------------------------------------------------

#[derive(Deserialize)]
struct ServersDirReq {
    /// empty: back to the usual place
    #[serde(default)]
    dir: String,
}

fn servers_dir_info(st: &Shared) -> Value {
    let client = crate::servers::client(st);
    let default = client.as_ref().and_then(|c| crate::servers::default_root(c).ok());
    let chosen = crate::app_api::load_settings().servers_dir;
    json!({"dir": chosen, "default": default, "mac": client.as_ref().is_some_and(|c| c.kind == "crossover")})
}

async fn api_servers_dir(State(st): State<Shared>) -> Json<Value> {
    Json(tokio::task::spawn_blocking(move || servers_dir_info(&st)).await.unwrap_or_default())
}

/// The folder new servers go in. Servers made before stay where they are.
async fn api_servers_dir_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ServersDirReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let dir = crate::sys::clean_path(&req.dir);
        if !dir.is_empty() {
            let client = crate::servers::client(&st).ok_or_else(|| crate::i18n::Msg::new("tools.studio.settings.setGameComputerFirst", "Set up the game on this computer first.").en())?;
            crate::servers::servers_dir_ok(Path::new(&dir), &client)?;
        }
        edit_settings(|s| s.servers_dir = (!dir.is_empty()).then_some(dir));
        Ok(servers_dir_info(&st))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("browser.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again.").en().into()));
    match r {
        Ok(v) => ok(v),
        Err(e) => err(e),
    }
}

// ---- diagnostics --------------------------------------------------------------------

/// A plain-text summary for bug reports (diagnostics.rs). No passwords, tokens or keys.
async fn api_diagnostics(State(st): State<Shared>) -> Json<Value> {
    let version = st.app.get().map(|a| a.package_info().version.to_string()).unwrap_or_default();
    let text = tokio::task::spawn_blocking(move || crate::diagnostics::build(&crate::diagnostics::gather(&st, version))).await.unwrap_or_default();
    Json(json!({"text": text}))
}

// ---- a game's setup files (backup.rs packs them; old setup files are read there too) --

/// Files the Game Mode Menu keeps that are worth moving to another computer or server.
const SETUP_EXT: &[&str] = &["cfg", "ini", "json", "txt", "html"];
/// Not these: the panel's password, live status, logs, and who joined; the server's
/// history (stats, reports, matches, recent maps); and what the plugin writes for itself
/// as it runs (the mode it's in, the last map, a pending reload).
pub(crate) const SETUP_SKIP: &[&str] = &[
    "panel_rcon.txt", "panel_rcon.ini", "owner_claim.txt", "owner_claim.ini", "owner_claimed.txt", "owner_claimed.ini", "owner_passwords.ini", "answers.txt", "answers.ini", "status.json", "seen.json", "seen.log", "seen.log.reading", "friends.cfg", "navqueue.txt",
    "stats.json", "stats.json.part", "playtime.txt", "reports.json", "matches.json", "scrim_status.json", "recent.txt", "bots.txt",
    "current.txt", "premode.txt", "lastmap.txt", "session.txt", "lastpreset.txt", "crashmap.txt", "reloadnote.txt",
    "modestart.txt", "safemode.txt", "content_left_out.txt",
];

/// Separates the files machine_setup_files prints.
const FILE_MARK: &str = "\n@@LS-SETUP-FILE@@\n";

/// For a server on another machine: the data files as the machine has them (the plugin
/// saves settings there: presets, mode settings, map lists, mutes), name -> text, in one
/// command. None if the machine can't be reached.
pub(crate) fn machine_setup_files(g: &crate::game::Game) -> Option<Vec<(String, String)>> {
    let (r, dir) = g.remote.as_ref()?;
    let cmd = format!(
        "cd {}/addons/amxmodx/data/gamemodes 2>/dev/null || exit 0; find . -maxdepth 3 -type f -size -1000k \\( -name '*.cfg' -o -name '*.ini' -o -name '*.json' -o -name '*.txt' -o -name '*.html' \\) | while IFS= read -r f; do printf {}; printf '%s\\n' \"${{f#./}}\"; cat \"$f\"; done",
        crate::remote::shell_quote(dir),
        crate::remote::shell_quote(&FILE_MARK.replace('\n', "\\n"))
    );
    // (in the server's fence with reading held to its folder, SEC-H1: a file swapped for a link
    // between find and cat leads nowhere)
    let (code, out) = crate::remote::exec_quick_reading(r, dir, &cmd, 60).ok()?;
    if code != 0 {
        return None;
    }
    Some(parse_machine_files(&out))
}

/// machine_setup_files' output: (name, text) for each file.
fn parse_machine_files(out: &str) -> Vec<(String, String)> {
    out.split(FILE_MARK).skip(1).filter_map(|p| p.split_once('\n')).map(|(name, text)| (name.to_string(), text.to_string())).collect()
}

pub(crate) fn exportable(rel: &Path) -> bool {
    let name = rel.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let ext = rel.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    SETUP_EXT.contains(&ext.as_str()) && !SETUP_SKIP.contains(&name.as_str()) && !crate::gamesecrets::is_old_copy(&name) && rel.components().count() <= 3
}

/// A relative path from an imported file, if it's safe to write.
pub(crate) fn safe_rel(rel: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = rel.split('/').collect();
    if parts.is_empty() || parts.len() > 3 {
        return None;
    }
    if !parts.iter().all(|p| !p.is_empty() && *p != "." && *p != ".." && p.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))) {
        return None;
    }
    let p: PathBuf = parts.iter().collect();
    exportable(&p).then_some(p)
}

#[derive(Deserialize)]
struct AddFileReq {
    section: String,
}

/// Picks a file on this computer and installs it like a GameBanana download.
async fn api_add_file(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<AddFileReq>) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return forbidden();
    }
    let (Some(g), Some(app)) = (st.game(), st.app.get().cloned()) else { return fail(Msg::new("prefs.noGame", "No game found.")) };
    let Some(sec) = crate::content::section(&req.section) else { return fail(Msg::new("prefs.unknownSection", "Unknown section.")) };
    let r = tokio::task::spawn_blocking(move || {
        let mut exts: Vec<&str> = crate::gamebanana::local_single(sec.key).iter().map(|e| e.trim_start_matches('.')).collect();
        exts.extend(["zip", "rar", "7z"]);
        let title = if sec.key == "maps" { "Add a map".to_string() } else { format!("Add {}", sec.label.to_lowercase()) };
        let Some(path) = app.dialog().file().set_title(&title).add_filter("Maps and downloads", &exts).blocking_pick_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        g.store.start_local_install(sec.key, &path).map(|job| json!({"ok": true, "job": job})).map_err(|e| e.message())
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    match r {
        Ok(v) => ok(v),
        Err(e) => err(e),
    }
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/app/prefs", get(api_prefs).post(api_prefs_set))
        .route("/api/app/mode-groups", get(api_mode_groups).post(api_mode_move))
        .route("/api/app/storage", get(api_storage))
        .route("/api/app/diagnostics", get(api_diagnostics))
}

/// The app window only: these open dialogs or folders on this computer, or change who can connect.
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/app/phone/reset", post(api_phone_reset))
        .route("/api/app/storage/clear", post(api_storage_clear))
        .route("/api/app/open-folder", post(api_open_folder))
        .route("/api/app/open-url", post(api_open_url))
        .route("/api/app/game-folder", post(api_folder_add))
        .route("/api/app/servers-folder", get(api_servers_dir).post(api_servers_dir_set))
        .route("/api/app/game-folder/remove", post(api_folder_remove))
        .route("/api/gb/add-file", post(api_add_file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openable_links() {
        assert!(openable("https://lonerstrike.com") && openable("http://example.com/a?b=c&d=e#f") && openable("https://discord.gg/K9eBHVVwZE"));
        for bad in ["", "https://", "file:///etc/passwd", "javascript:alert(1)", "steam://connect/1.2.3.4", "https://a b", "https://a\nb", "https://x\"y", "https:///x", "ftp://x"] {
            assert!(!openable(bad), "{bad}");
        }
    }

    #[test]
    fn color_vision_in_the_prefs() {
        let mut s = crate::app_api::Settings::default();
        assert_eq!(prefs_json(&s)["color_vision"], "normal");
        s.color_vision = Some("tritanopia".into());
        assert_eq!(prefs_json(&s)["color_vision"], "tritanopia");
        assert_eq!(COLOR_VISION, ["normal", "deuteranopia", "protanopia", "tritanopia"]);
    }

    #[test]
    fn setup_files() {
        assert!(safe_rel("global.cfg").is_some() && safe_rel("presets/fun.cfg").is_some() && safe_rel("admins.json").is_some());
        assert!(safe_rel("../x.cfg").is_none() && safe_rel("a/../../x.cfg").is_none() && safe_rel("/etc/x.cfg").is_none());
        assert!(safe_rel("panel_rcon.txt").is_none() && safe_rel("evil.exe").is_none() && safe_rel("a b.cfg").is_none());
        assert!(safe_rel("a/b/c/d.cfg").is_none());
        // the server's history and what the plugin writes as it runs stay where they are
        for f in ["stats.json", "reports.json", "matches.json", "recent.txt", "current.txt", "seen.json"] {
            assert!(safe_rel(f).is_none(), "{f}");
        }
        assert!(safe_rel("gags.txt").is_some() && safe_rel("favorites.txt").is_some());
        let out = format!("{FILE_MARK}global.cfg\nbot_quota 5\n{FILE_MARK}presets/a.cfg\n");
        assert_eq!(parse_machine_files(&out), vec![("global.cfg".to_string(), "bot_quota 5\n".to_string()), ("presets/a.cfg".to_string(), String::new())]);
    }
}
