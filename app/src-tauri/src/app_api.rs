//! The app's own endpoints: version and updates, and phone access (LAN + QR code).

use crate::panel_api::from_panel;
use crate::server::{self, Shared};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri_plugin_updater::UpdaterExt;

pub const PHONE_PORT: u16 = 8028;

// ---- settings kept between runs ----------------------------------------
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Settings {
    #[serde(default)]
    pub phone: bool,
    #[serde(default)]
    pub token: String,
    /// The game the panel controls: its Half-Life folder and "cstrike" or "czero"
    #[serde(default)]
    pub game_hl: Option<String>,
    #[serde(default)]
    pub game_id: Option<String>,
    /// What the panel controls: "local" (the game) or a dedicated server's id
    #[serde(default)]
    pub target: Option<String>,
    /// don't look for updates when the app starts
    #[serde(default)]
    pub manual_updates: bool,
    /// dedicated servers keep running when the app closes
    #[serde(default)]
    pub keep_servers: bool,
    /// Half-Life folders added by hand (the scan didn't find them)
    #[serde(default)]
    pub game_folders: Vec<String>,
    /// no desktop notification when someone joins your game or a server
    #[serde(default)]
    pub mute_joins: bool,
    /// no desktop notification when someone helping run a server (shared control) restarts
    /// it or adds or removes a download
    #[serde(default)]
    pub mute_helpers: bool,
    /// no daily backups of servers on Linux machines (kept on this computer)
    #[serde(default)]
    pub no_auto_backups: bool,
    /// no radars made for maps that have none (tools/autoradar.rs; on by default)
    #[serde(default)]
    pub no_auto_radar: bool,
    /// the mode lists' "Move to…": a mode id to the group it's listed in on this computer (one of
    /// extras::MODE_GROUPS or "more"), over its own (prefs.rs mode-groups)
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub mode_groups: std::collections::BTreeMap<String, String>,
    /// Settings › Accessibility: colors for deuteranopia, protanopia or tritanopia (None: normal)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_vision: Option<String>,
    /// where new dedicated servers go (None: Loner-Strike/Servers in the usual place)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub servers_dir: Option<String>,
    /// AI Conversation: a local model writes bots' replies (smartchat/)
    #[serde(default)]
    pub smart_chat: bool,
    /// the AI Conversation model to use (catalog id)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_chat_model: Option<String>,
    /// AI Conversation was on with a model this version replaced (1.1's): turned off, and the Bots
    /// page says why until it's turned on or off again
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub smart_chat_replaced: bool,
    /// asked once about downloading the order model (orders.rs)
    #[serde(default)]
    pub orders_asked: bool,
    /// the order model was removed, or "No" was the answer to getting it: never downloaded by
    /// itself again (Download, picking a size or "Yes" clears it)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub orders_declined: bool,
    /// the order model's size, when it was picked ("small", "big"), and how long a line waits for
    /// the small one on this computer, as measured (ms): by where it ran ("gpu", "cpu") in
    /// orders_ms_on; orders_ms is the one measurement of builds before that, place unknown
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orders_size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orders_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub orders_ms_on: std::collections::BTreeMap<String, u32>,
    /// bot voices (botvoice/): bots say lines on the game's voice chat in voices of their own (None: on)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_voices: Option<bool>,
    /// live lines: the voice model on this computer makes lines the voice pack doesn't have
    #[serde(default)]
    pub bot_voices_live: bool,
    /// where the voice model runs: None (the graphics card when there is one) or "cpu"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot_voices_device: Option<String>,
    /// how long a live line took here, as measured (ms), by where it ran ("gpu", "cpu")
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub bot_voices_ms: std::collections::BTreeMap<String, u32>,
    /// AI agents (MCP, mcp/): coding agents may use Tools over 127.0.0.1 with this run's token
    #[serde(default)]
    pub mcp: bool,
    /// and may change things (edit maps and navs, start and stop servers), not just look
    #[serde(default)]
    pub mcp_changes: bool,
    /// the same AI agents token across restarts (kept in its own owner-only file, mcp/conn.rs)
    #[serde(default)]
    pub mcp_keep_token: bool,
    /// the port AI agents connect to (None: 8029)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp_port: Option<u16>,
    /// downloads a feature wants and that aren't here yet (downloads.rs): started again while the
    /// app is open until they are
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub downloads_wanted: Vec<crate::downloads::Wanted>,
    /// features picked in setup's chooser stay off when their download finishes (default: on)
    #[serde(default)]
    pub features_stay_off: bool,
    /// Play voice: voice commands to the bots from the host's microphone (playvoice.rs)
    #[serde(default)]
    pub play_voice: crate::playvoice::Prefs,
    /// voice commands' language and speech model, for Play voice and servers here (voice.rs)
    #[serde(default)]
    pub voice: crate::voice::Prefs,
    /// the overlay (overlay.rs): Play starts the game as a borderless window, so the overlay
    /// window can sit on top of it (on for a new install on Windows: first_settings)
    #[serde(default)]
    pub overlay_borderless: bool,
    /// the person set overlay_borderless themselves (Settings › Overlay): kept as they set it; until
    /// then a platform whose default moved after their settings were saved gets the default
    /// (platform_defaults: Linux, linuxfix2-120)
    #[serde(default)]
    pub overlay_borderless_chosen: bool,
    /// and /overlay or the ls_overlay key in the game opens the Loner-Strike menu in the game
    /// (for true fullscreen) instead of the window
    #[serde(default)]
    pub overlay_menu: bool,
    /// the overlay's key the app binds in the game (on by default), where it was, and the
    /// true-fullscreen note (overlay.rs)
    #[serde(default)]
    pub overlay: crate::overlay::Prefs,
    /// Steam Deck: don't open Steam's on-screen keyboard when a text box is tapped (deck.rs)
    #[serde(default)]
    pub deck_keyboard_off: bool,
    /// the resolution picked in Video and HUD for a game whose own setting can't be read (Linux
    /// without hl.conf's keys): Play and Join start the game at it (gamevideo.rs)
    #[serde(default)]
    pub game_video: Option<crate::gamevideo::Mode>,
    /// one picked while the game was open: saved where the game reads it before its next start
    #[serde(default)]
    pub game_video_pending: Option<crate::gamevideo::Mode>,
}

/// A new phone access key.
pub fn new_token() -> String {
    use rand::Rng;
    const C: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut r = rand::thread_rng();
    (0..20).map(|_| C[r.gen_range(0..C.len())] as char).collect()
}

/// settings.json, in the app's folder (a test build's scratch folder under test: QA4-CORE F6).
pub fn settings_path() -> PathBuf {
    crate::sys::app_dir().join("settings.json")
}

// one change to settings.json at a time (read, change, write)
static SETTINGS: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn load_settings() -> Settings {
    let p = settings_path();
    let mut s: Settings = match crate::sys::read_text(&p) {
        Ok(Some(t)) if from_before_2_0(&t) && !UPGRADING.with(|u| u.get()) => match serde_json::from_str::<Settings>(&t) {
            // (1.x's settings: what 2.0 added gets what the player had, saved once)
            Ok(_) => upgrade_from_1_x(),
            Err(_) => {
                crate::sys::set_aside(&p);
                Settings::default()
            }
        },
        Ok(Some(t)) => serde_json::from_str(&t).unwrap_or_else(|_| {
            crate::sys::set_aside(&p);
            Settings::default()
        }),
        // a new install: what a new player gets (an existing player's saved choices are never changed)
        Ok(None) => first_settings(),
        // there but unreadable for now: use defaults this time (with a fresh phone key,
        // never an empty one), and never save them over it
        Err(_) => return Settings { token: new_token(), ..Settings::default() },
    };
    platform_defaults(&mut s);
    if s.token.len() < 16 {
        let _g = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
        s.token = new_token();
        save_settings(&s);
    }
    s
}

/// Whether Play starts the game borderless by default (Settings › Overlay), so the overlay can show
/// over it: on Windows a game in true fullscreen minimizes when the overlay takes the focus, and on
/// Linux (the owner's call, linuxfix2-120) the overlay takes the focus over the borderless window on
/// GNOME X11 and Wayland alike. Not on a Mac: under CrossOver a window the size of the screen is a
/// full-screen window to Wine, lifted over everything (the overlay too), so the borderless window
/// there leaves out the menu bar and the Dock (overlay::screen_size): smaller than the game in
/// fullscreen, so it stays the player's pick.
pub(crate) const BORDERLESS_DEFAULT: bool = cfg!(any(windows, target_os = "linux"));

/// A new install's settings: the defaults, with the game started borderless where that's the default.
/// (Existing Windows players' settings files keep theirs: a missing field there is off.)
fn first_settings() -> Settings {
    Settings { overlay_borderless: BORDERLESS_DEFAULT, ..Settings::default() }
}

/// Defaults that moved for players who never set them: on Linux the game starts borderless unless
/// the person set it themselves (overlay_borderless_chosen), whatever their saved file says, since
/// a file from before saved the old default. Windows keeps install 4's rule (new installs only).
fn platform_defaults(s: &mut Settings) {
    if cfg!(target_os = "linux") && !s.overlay_borderless_chosen {
        s.overlay_borderless = BORDERLESS_DEFAULT;
    }
}

/// Changes settings in one step, so two changes at once can't undo each other.
pub fn edit_settings(f: impl FnOnce(&mut Settings)) -> Settings {
    let mut s = load_settings();
    let _g = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    // read again under the lock: load_settings may have written a new token
    match crate::sys::read_text(&settings_path()) {
        Ok(Some(t)) => {
            if let Ok(mut fresh) = serde_json::from_str::<Settings>(&t) {
                // (1.x's settings that couldn't be saved upgraded before: never saved without it)
                if from_before_2_0(&t) {
                    from_1_x(&mut fresh);
                }
                platform_defaults(&mut fresh);
                s = fresh;
            }
        }
        Ok(None) => {}
        // couldn't read it: don't write a default over it
        Err(_) => return s,
    }
    f(&mut s);
    save_settings(&s);
    s
}

/// settings.json from 1.x: 2.0 always writes its "voice" (voice commands' language), which 1.x's
/// settings never had or held as a word anywhere.
fn from_before_2_0(text: &str) -> bool {
    !text.contains("\"voice\"")
}

/// 1.x's settings, upgraded once and saved (under the lock, read again there). Returns them.
fn upgrade_from_1_x() -> Settings {
    let _g = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(Some(t)) = crate::sys::read_text(&settings_path()) else { return Settings::default() };
    let Ok(mut s) = serde_json::from_str::<Settings>(&t) else { return Settings::default() };
    if from_before_2_0(&t) {
        from_1_x(&mut s);
        save_settings(&s);
    }
    s
}

thread_local! {
    /// upgrading now on this thread (what it looks at never starts it again)
    static UPGRADING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What 2.0 added, as the player had it in 1.x: voice commands stay in English for someone who
/// used them (1.1's speech model was English only), not the app's language (voice.rs).
fn from_1_x(s: &mut Settings) {
    if UPGRADING.with(|u| u.replace(true)) {
        return;
    }
    crate::voice::from_1_x(&mut s.voice);
    UPGRADING.with(|u| u.set(false));
}

/// Remembers which game or server the panel controls.
pub fn set_local_game(hl: &str, game: &str) {
    edit_settings(|s| {
        s.game_hl = Some(hl.into());
        s.game_id = Some(game.into());
        s.target = Some("local".into());
    });
}

fn save_settings(s: &Settings) {
    let _ = crate::sys::write_atomic(&settings_path(), serde_json::to_string_pretty(s).unwrap_or_default().as_bytes());
}

// ---- phone access --------------------------------------------------------
#[derive(Default)]
pub struct Phone {
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    host: Option<String>,
    error: Option<crate::i18n::Msg>,
}

pub fn start_phone(st: &Shared) {
    let mut phone = st.phone.lock().unwrap();
    if phone.stop.is_some() {
        return;
    }
    phone.error = None;
    let Some(ip) = crate::lanaddr::lan_ip() else {
        phone.error = Some(crate::i18n::Msg::new("phone.noNetwork", "This computer isn't on a network right now."));
        return;
    };
    let listener = match std::net::TcpListener::bind(("0.0.0.0", PHONE_PORT)) {
        Ok(l) => l,
        Err(_) => {
            phone.error = Some(
                crate::i18n::Msg::new("phone.portBusy", "Another program is using port {{port}}, maybe a second copy of Loner-Strike. Quit it, then turn Phone access off and on again.").arg("port", PHONE_PORT),
            );
            return;
        }
    };
    let host = format!("{ip}:{PHONE_PORT}");
    st.lan_hosts.write().unwrap().push(host.clone());
    let (tx, rx) = tokio::sync::oneshot::channel::<()>();
    let state = st.clone();
    tauri::async_runtime::spawn(async move {
        listener.set_nonblocking(true).ok();
        if let Ok(l) = tokio::net::TcpListener::from_std(listener) {
            // (with each connection's address: wrong codes are counted per device, server.rs guard_lan)
            let _ = axum::serve(l, server::router(state, server::Listener::Lan).into_make_service_with_connect_info::<std::net::SocketAddr>())
                .with_graceful_shutdown(async {
                    let _ = rx.await;
                })
                .await;
        }
    });
    phone.stop = Some(tx);
    phone.host = Some(host);
}

fn stop_phone(st: &Shared) {
    let mut phone = st.phone.lock().unwrap();
    if let Some(tx) = phone.stop.take() {
        let _ = tx.send(());
    }
    if let Some(h) = phone.host.take() {
        st.lan_hosts.write().unwrap().retain(|x| *x != h);
    }
}

fn qr_svg(text: &str) -> String {
    use qrcode::render::svg;
    qrcode::QrCode::new(text.as_bytes())
        .map(|c| c.render::<svg::Color>().min_dimensions(220, 220).quiet_zone(true).build())
        .unwrap_or_default()
}

pub fn phone_status(st: &Shared) -> Value {
    let phone = st.phone.lock().unwrap();
    match &phone.host {
        Some(h) => {
            let url = format!("http://{h}/?t={}", st.token.read().unwrap());
            json!({"enabled": true, "address": format!("http://{h}"), "url": url, "qr": qr_svg(&url)})
        }
        None => {
            let mut v = json!({"enabled": false, "error": null});
            if let Some(e) = &phone.error {
                e.put(&mut v, "error");
            }
            v
        }
    }
}

async fn api_phone(State(st): State<Shared>) -> Json<Value> {
    Json(phone_status(&st))
}

#[derive(Deserialize)]
struct PhoneReq {
    enabled: bool,
}

async fn api_phone_set(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<PhoneReq>) -> (StatusCode, Json<Value>) {
    // a phone switching phone access off would lock itself out: the computer decides
    if on.is_none() {
        return (StatusCode::FORBIDDEN, Json(json!({"error": crate::i18n::Msg::new("appApi.doThatFromTheComputer", "Do that from the computer running Loner-Strike.").en()})));
    }
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    if req.enabled {
        start_phone(&st);
    } else {
        stop_phone(&st);
    }
    edit_settings(|s| s.phone = req.enabled);
    (StatusCode::OK, Json(phone_status(&st)))
}

// ---- version and updates ---------------------------------------------------
/// The update found (by Settings' check, the menu's or the one at start), ready to install.
pub(crate) static PENDING: Mutex<Option<tauri_plugin_updater::Update>> = Mutex::new(None);
/// Updates were looked for since the app started and the answer came (the check at start, or
/// Check now): Settings says "up to date as of the last check", not "Not checked yet" (B11: the
/// check at start never told the page it had run)
pub(crate) static UPDATE_CHECKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What an update check's answer means: Some(the update, if any) when it was answered (no
/// published release yet answers 404, which is the same as "nothing new"), None when it failed.
pub(crate) fn update_answer(found: Result<Option<tauri_plugin_updater::Update>, tauri_plugin_updater::Error>) -> Option<Option<tauri_plugin_updater::Update>> {
    let answer = match found {
        Ok(u) => Some(u),
        Err(e) if e.to_string().contains("valid release JSON") => Some(None),
        Err(_) => None,
    };
    if answer.is_some() {
        UPDATE_CHECKED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    answer
}

async fn api_app(State(st): State<Shared>) -> Json<Value> {
    let version = st.app.get().map(|a| a.package_info().version.to_string()).unwrap_or_default();
    let pending = PENDING.lock().unwrap().as_ref().map(|u| json!({"version": u.version, "notes": u.body}));
    let res = crate::setup_api::resources_for(&st).ok();
    let game = match st.game() {
        Some(g) => tokio::task::spawn_blocking(move || {
            let rec = crate::setup::record::Record::open(&g.dir);
            // parts whose files changed in an app update (hashing is cached after the first time)
            let outdated = res.as_ref().map(|r| crate::setup::outdated(r, &rec)).unwrap_or_default();
            // only once Loner-Strike is set up here: before that, setup shows what it'll replace
            let theirs = match (&res, rec.data.components.contains_key("core")) {
                (Some(r), true) => crate::setup::unmanaged(r, &g.dir, &rec),
                _ => vec![],
            };
            // installed, but a plugin of theirs didn't build (setup marks them)
            let unbuilt: Vec<String> = rec.data.components.iter().filter(|(_, v)| v["unbuilt"] == Value::Bool(true)).map(|(k, _)| k.clone()).collect();
            // Parity A: the other game in the same Half-Life folder, when it's set up and has parts
            // waiting: updates follow the game picked, so a CZ set up once and played rarely kept
            // an old bot brain (its record said so, but nothing offered the update)
            let others: Vec<Value> = if g.dedicated {
                vec![]
            } else {
                crate::setup::GAMES
                    .iter()
                    .filter(|(id, _)| *id != g.name)
                    .filter_map(|(id, _)| {
                        let dir = g.hl.join(id);
                        let r = crate::setup::record::Record::open(&dir);
                        if !r.data.components.contains_key("core") {
                            return None;
                        }
                        let out = res.as_ref().map(|x| crate::setup::outdated(x, &r)).unwrap_or_default();
                        (!out.is_empty()).then(|| json!({"id": id, "dir": dir, "hl": g.hl, "outdated": out}))
                    })
                    .collect()
            };
            // the player's own game with another bot brain or a bot pack's files in (the Play and
            // Mods warning; foundation::foreign_bots): null when there's nothing to say
            let foreign = (!g.dedicated && rec.data.components.contains_key("core")).then(|| crate::setup::foundation::foreign_bots(&g.dir)).filter(|f| f.any());
            // (the host's owner rights in their own game: Play's warning, game::owner_rights; null when fine)
            let owner_rights = (!g.dedicated && rec.data.components.contains_key("core")).then(|| crate::game::owner_rights(&g.dir)).flatten();
            json!({"id": g.name, "dir": g.dir, "hl": g.hl, "dedicated": g.dedicated, "port": g.port, "installed": rec.component_ids(), "outdated": outdated, "unmanaged": theirs, "unbuilt": unbuilt, "others": others, "foreign_bots": foreign, "owner_rights": owner_rights})
        })
        .await
        .ok(),
        None => None,
    };
    Json(json!({"version": version, "update": pending, "game": game,
                "bots": saved_bots(&st), "lastmap": last_map(&st),
                "update_checked": UPDATE_CHECKED.load(std::sync::atomic::Ordering::Relaxed)}))
}

async fn api_update_check(State(st): State<Shared>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(app) = st.app.get() else {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(json!({"error": "not ready"})));
    };
    let found = match app.updater_builder().on_before_exit(crate::before_update_exit).build() {
        Ok(u) => u.check().await,
        Err(e) => return (StatusCode::OK, Json(json!({"error": e.to_string()}))),
    };
    match update_answer(found) {
        Some(Some(update)) => {
            let v = json!({"available": true, "version": update.version, "notes": update.body});
            *PENDING.lock().unwrap() = Some(update);
            (StatusCode::OK, Json(v))
        }
        Some(None) => (StatusCode::OK, Json(json!({"available": false}))),
        None => (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("appApi.couldntCheckForUpdatesCheck", "Couldn't check for updates. Check your internet connection.").en()}))),
    }
}

/// The Linux build installed from the AUR: Tauri's updater updates the AppImage, and a .deb or
/// .rpm install with dpkg or rpm (behind the system's password prompt), but the AUR package
/// is the .deb unpacked on a system without dpkg, which its AUR helper updates.
fn linux_package_update() -> Option<&'static str> {
    if !crate::gamebin::LINUX || std::env::var_os("APPIMAGE").is_some() {
        return None;
    }
    let has = |p: &str| std::path::Path::new(p).is_file();
    (has("/usr/bin/pacman") && !has("/usr/bin/dpkg") && !has("/usr/bin/rpm"))
        .then_some("This copy of Loner-Strike came from the AUR, so update it with your AUR helper (for example yay -Syu), or download the AppImage from lonerstrike.com.")
}

/// An update that's downloaded but not installed (the person went back to their unsaved work):
/// its version and the package, so installing it later doesn't download it again.
static DOWNLOADED: Mutex<Option<(String, Vec<u8>)>> = Mutex::new(None);

/// How installing an update went.
pub(crate) enum Update {
    /// it's in: restart
    Installed,
    /// Cancel at the question about unsaved work: it's downloaded, for later
    Later,
    /// a setup or a restore is running, which the restart would cut off
    Busy,
    Failed(String),
}

/// Why a downloaded update has to wait, if it does: `busy`, or the person said Cancel (`ask`).
/// Something can begin while the question is up, so `busy` is looked at again after it.
async fn hold_restart(busy: impl Fn() -> bool, ask: impl std::future::Future<Output = bool>) -> Option<Update> {
    if busy() {
        return Some(Update::Busy);
    }
    if !ask.await {
        return Some(Update::Later);
    }
    busy().then_some(Update::Busy)
}

/// Downloads an update and installs it, asking about unsaved work in a tool once it's
/// downloaded: what's edited during the download mustn't go with the restart. (On Windows
/// the installer ends the app itself, so the question comes before it.)
pub(crate) async fn install_update(app: &tauri::AppHandle, update: &tauri_plugin_updater::Update) -> Update {
    let busy = || crate::setup::current().state == "running" || crate::backup::restoring_any();
    let have = DOWNLOADED.lock().unwrap_or_else(|e| e.into_inner()).take().filter(|(v, _)| *v == update.version);
    let package = match have {
        Some((_, b)) => b,
        None => match update.download(|_, _| {}, || {}).await {
            Ok(b) => b,
            Err(e) => return Update::Failed(e.to_string()),
        },
    };
    if let Some(why) = hold_restart(busy, crate::quitguard::page_allows(app, "update")).await {
        if matches!(why, Update::Busy) {
            crate::quitguard::stay();
        }
        *DOWNLOADED.lock().unwrap_or_else(|e| e.into_inner()) = Some((update.version.clone(), package));
        return why;
    }
    match update.install(&package) {
        Ok(()) => Update::Installed,
        Err(e) => {
            crate::quitguard::stay();
            Update::Failed(e.to_string())
        }
    }
}

async fn api_update_install(State(st): State<Shared>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    // restarting would cut a setup or restore off half way
    if crate::setup::current().state == "running" || crate::backup::restoring_any() {
        return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("appApi.somethingBeingSetRestored", "Something is being set up or restored. Wait for it to finish, then update.").en()})));
    }
    // (an AUR install is updated by its AUR helper)
    if let Some(how) = linux_package_update() {
        return (StatusCode::OK, Json(json!({"error": how})));
    }
    let update = PENDING.lock().unwrap().take();
    let (Some(update), Some(app)) = (update, st.app.get().cloned()) else {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": crate::i18n::Msg::new("appApi.checkForUpdatesFirst", "Check for updates first.").en()})));
    };
    let done = install_update(&app, &update).await;
    if !matches!(done, Update::Installed) {
        // still offered
        PENDING.lock().unwrap().get_or_insert(update);
    }
    match done {
        Update::Installed => {
            // answer first, then restart into the new version
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(600)).await;
                app.restart();
            });
            (StatusCode::OK, Json(json!({"ok": true})))
        }
        Update::Later => (StatusCode::OK, Json(json!({"later": true}))),
        Update::Busy => (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("appApi.somethingBeingSetRestored", "Something is being set up or restored. Wait for it to finish, then update.").en()}))),
        Update::Failed(e) => (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("appApi.theUpdateDidntInstall", "The update didn't install ({{reason}}).").arg("reason", &e).en()}))),
    }
}

// ---- LAN parties -------------------------------------------------------------------
/// This computer's address on the local network, for friends in the same room.
async fn api_lan(State(st): State<Shared>) -> Json<Value> {
    Json(json!({"ip": crate::lanaddr::lan_ip(), "port": game_port(&st)}))
}

fn game_port(st: &Shared) -> u16 {
    st.game().map(|g| g.port).unwrap_or(crate::connect::GAME_PORT)
}

/// Direct (UPnP): GET the status, POST {on} to open or close the router port.
async fn api_direct() -> Json<Value> {
    Json(crate::connect::direct_status())
}

#[derive(Deserialize)]
struct DirectReq {
    on: bool,
}

async fn api_direct_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<DirectReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let port = game_port(&st);
    let v = tokio::task::spawn_blocking(move || if req.on { crate::connect::open_direct(port) } else { crate::connect::close_direct() })
        .await
        .unwrap_or_else(|_| json!({"on": false, "error": crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en()}));
    (StatusCode::OK, Json(v))
}

/// This computer's address on ZeroTier, Radmin VPN or Hamachi, when they're running.
async fn api_vlans(State(st): State<Shared>) -> Json<Value> {
    let port = game_port(&st);
    Json(tokio::task::spawn_blocking(move || crate::connect::virtual_lans(port)).await.unwrap_or_else(|_| json!({})))
}

// ---- choosing the game ---------------------------------------------------------
/// Which game the panel controls: the one picked last, else one Loner-Strike set up
/// (CS 1.6 first), else the first one found.
pub fn pick_game(settings: &Settings) -> Option<crate::game::Game> {
    let installs = crate::steam::find_installs();
    if let (Some(hl), Some(id)) = (&settings.game_hl, &settings.game_id) {
        if let Some(i) = installs.iter().find(|i| i.hl.to_string_lossy() == *hl && i.games.contains(id)) {
            return Some(crate::game::Game::new(&i.hl, id));
        }
    }
    let set_up = |i: &crate::steam::Install, g: &str| i.hl.join(g).join("addons/loner-strike/record.json").is_file();
    for g in ["cstrike", "czero"] {
        if let Some(i) = installs.iter().find(|i| i.games.iter().any(|x| x == g) && set_up(i, g)) {
            return Some(crate::game::Game::new(&i.hl, g));
        }
    }
    installs.into_iter().find_map(|i| {
        let g = if i.games.iter().any(|x| x == "cstrike") { "cstrike".to_string() } else { i.games.first()?.clone() };
        Some(crate::game::Game::new(&i.hl, &g))
    })
}

#[derive(Deserialize)]
struct UseGame {
    hl: String,
    game: String,
}

/// Switches the panel to another game (remembered), then restarts the app to load it.
async fn api_use_game(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<UseGame>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    // finding installs and switching sharing over can take seconds
    let ok = tokio::task::spawn_blocking(move || {
        let ok = crate::steam::find_installs().iter().any(|i| i.hl.to_string_lossy() == req.hl && i.games.contains(&req.game));
        if ok {
            crate::servers::use_local(&st, &req.hl, &req.game);
        }
        ok
    })
    .await
    .unwrap_or(false);
    if !ok {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": crate::i18n::Msg::new("tools.playercfg.gameNotHere", "That game isn't on this computer.").en()})));
    }
    (StatusCode::OK, Json(json!({"ok": true})))
}

async fn api_restart(State(st): State<Shared>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    restart_soon(&st);
    (StatusCode::OK, Json(json!({"ok": true})))
}

#[derive(Deserialize)]
struct QuitAnswer {
    id: u64,
    /// "asking", "yes" or "no"
    answer: String,
}

/// The page's answer to "is it fine to quit?" (quitguard.rs).
async fn api_quit_answer(headers: HeaderMap, Json(req): Json<QuitAnswer>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    crate::quitguard::answer(req.id, &req.answer);
    (StatusCode::OK, Json(json!({"ok": true})))
}

fn restart_soon(st: &Shared) {
    if let Some(app) = st.app.get().cloned() {
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            app.restart();
        });
    }
}

// ---- launching the game -----------------------------------------------------
fn data_file(st: &Shared, name: &str) -> Option<String> {
    let g = st.game()?;
    std::fs::read_to_string(g.dir.join("addons/amxmodx/data/gamemodes").join(name)).ok()
}

/// The bot count the next game in the mode played last starts with (saved_bot_count).
fn saved_bots(st: &Shared) -> Option<u32> {
    let g = st.game()?;
    saved_bot_count(&g.data, &current_mode(&g))
}

/// The bot count a game in `mode` starts with: one picked in game in that mode (the Game Mode
/// Menu, the live page's bot buttons: mode_<mode>.cfg) or else Play's (global.cfg: bot_quota "14").
/// A count picked in one mode never carries into another (gamemodes.sma: bot_quota is per mode).
pub(crate) fn saved_bot_count(data: &std::path::Path, mode: &str) -> Option<u32> {
    [data.join("global.cfg"), data.join(format!("mode_{mode}.cfg"))]
        .iter()
        .flat_map(|p| cfg_values(p))
        .filter(|(k, _)| k == "bot_quota")
        .filter_map(|(_, v)| v.parse().ok())
        .last()
}

/// The last map played (only plain map names; it goes on a command line).
fn last_map(st: &Shared) -> Option<String> {
    let m = data_file(st, "lastmap.txt")?.trim().to_string();
    (!m.is_empty() && m.len() <= 31 && m.chars().all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))).then_some(m)
}

#[derive(Deserialize, Default)]
pub(crate) struct LaunchReq {
    /// the game is already open: close it first (a running game ignores a new launch)
    #[serde(default)]
    pub(crate) restart: bool,
    /// start a server on this map (or the last one) instead of the main menu
    #[serde(default)]
    pub(crate) map: Option<String>,
    #[serde(default)]
    pub(crate) menu: bool,
    /// how many bots to start with (saved, like the Bots page does)
    #[serde(default)]
    pub(crate) bots: Option<u32>,
    /// the mode to start in, and a few of its settings (saved the way the menu saves them)
    #[serde(default)]
    pub(crate) mode: Option<String>,
    #[serde(default)]
    pub(crate) settings: std::collections::HashMap<String, String>,
    /// the language the player picked in the app (not Automatic), as AMX Mod X's code: the
    /// game's `lang` setting, so our plugins' text follows the app (docs/TRANSLATING.md)
    #[serde(default)]
    pub(crate) lang: Option<String>,
}

/// What a start adds beyond Play's choices: a Career night (career/mod.rs) names its own bot
/// profile file and passes its match id on the command line (+localinfo ls_career <id>)
#[derive(Default)]
pub(crate) struct StartExtra {
    /// a personalities file in the game folder, instead of the bot style's
    pub(crate) profile: Option<String>,
    /// more for the command line, after the app's own
    pub(crate) args: Vec<String>,
    /// plugins for this start only, after the mode's own (plugins-gamemode.ini)
    pub(crate) plugins: Vec<String>,
}

/// The settings the Start a game screen offers: cvar, saved for every mode (global.cfg)
/// or per mode (mode_<id>.cfg), and the values the in-game menu offers.
const START_SETTINGS: &[(&str, bool, &[&str])] = &[
    ("bot_difficulty", true, &["0", "1", "2", "3"]),
    ("gm_botstyle", true, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]),
    ("mp_timelimit", false, &["0", "10", "20", "30", "45", "60"]),
    ("mp_friendlyfire", false, &["0", "1"]),
];

/// gm_botstyle's personality files, by its value (as gamemodes.sma lists them).
const BOT_STYLE_FILES: &[&str] = &["", "BotProfile_Pub.db", "BotProfile_Matchmaking.db", "BotProfile_Veterans.db", "BotProfile_Newbie.db", "BotProfile_LockedIn.db", "BotProfile_Hackers.db", "BotProfile_Gods.db", "BotProfile_Pub.db", "BotProfile_LanParty.db", "BotProfile_OldTimers.db"];

/// A style's personality file for a mode on a map: BotProfile_Pub.db becomes
/// BotProfile_Pub_Solo.db when botplay.ini says bots play solo there (as gamemodes.sma
/// picks it between maps). The plain file when the flavoured one isn't there.
fn flavoured_style_file(game_dir: &std::path::Path, file: &str, mode: &str, map: &str) -> String {
    use crate::setup::botprofile::{flavour_for, Flavour};
    let botplay = crate::sys::read_latin1(&game_dir.join("addons/amxmodx/configs/gamemodes/botplay.ini")).unwrap_or_default();
    let flavour = flavour_for(&botplay, mode, map);
    let Some(stem) = file.strip_suffix(".db") else { return file.to_string() };
    let want = format!("{stem}{}.db", flavour.suffix());
    if flavour != Flavour::Team && game_dir.join(&want).is_file() { want } else { file.to_string() }
}

/// `cvar "value"` lines from a config file.
pub(crate) fn cfg_values(path: &std::path::Path) -> Vec<(String, String)> {
    cfg_pairs(&crate::sys::read_latin1(path).unwrap_or_default())
}

/// A config's `cvar "value"` lines.
fn cfg_pairs(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            let (k, v) = l.split_once(char::is_whitespace)?;
            Some((k.to_lowercase(), v.trim().trim_matches('"').to_string()))
        })
        .collect()
}

/// Sets `cvar "value"` lines in a config file, keeping the rest.
pub(crate) fn set_cfg_values(path: &std::path::Path, values: &[(String, String)]) -> std::io::Result<()> {
    let old = crate::sys::read_latin1(path).unwrap_or_default();
    let new = with_cfg_values(&old, values);
    if new != old {
        let names: Vec<&str> = values.iter().map(|(k, _)| k.as_str()).take(3).collect();
        crate::safety::before("Settings", &format!("Changed {}", names.join(", ")), path);
    }
    crate::sys::write_atomic(path, new.as_bytes())
}

/// A config's text with these `cvar "value"` lines set, the rest kept.
fn with_cfg_values(old: &str, values: &[(String, String)]) -> String {
    let mut lines: Vec<String> = old
        .lines()
        .filter(|l| !values.iter().any(|(k, _)| l.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case(k))))
        .map(String::from)
        .collect();
    lines.extend(values.iter().map(|(k, v)| format!("{k} \"{v}\"")));
    lines.join("\n") + "\n"
}

/// The game saves `setinfo "lang" "xx"` in config.cfg when it quits and runs config.cfg after
/// the command line's `+setinfo lang`, so the saved language would win on every later start.
/// Play sets that line to the language it starts with; a config.cfg without one (or none at
/// all: the game makes it) is left alone, the command line is enough then.
fn set_saved_lang(path: &std::path::Path, lang: &str) {
    let Ok(old) = std::fs::read(path) else { return };
    if let Some(new) = with_saved_lang(&old, lang) {
        let _ = crate::sys::write_atomic(path, &new);
    }
}

/// config.cfg's bytes with every `setinfo lang ...` line set to `lang`, or None when nothing
/// changes. Works on bytes: the rest of the file (a player name in any encoding, CRLF) stays.
fn with_saved_lang(old: &[u8], lang: &str) -> Option<Vec<u8>> {
    let is_lang = |line: &[u8]| {
        let text = String::from_utf8_lossy(line);
        let mut w = text.split_whitespace();
        w.next().is_some_and(|c| c.eq_ignore_ascii_case("setinfo")) && w.next().is_some_and(|k| k.trim_matches('"').eq_ignore_ascii_case("lang"))
    };
    let want = format!("setinfo \"lang\" \"{lang}\"");
    let mut out = Vec::with_capacity(old.len() + 16);
    let mut changed = false;
    for (i, part) in old.split(|&b| b == b'\n').enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        let (line, cr) = match part.strip_suffix(b"\r") { Some(l) => (l, true), None => (part, false) };
        if is_lang(line) && line != want.as_bytes() {
            out.extend_from_slice(want.as_bytes());
            if cr {
                out.push(b'\r');
            }
            changed = true;
        } else {
            out.extend_from_slice(part);
        }
    }
    changed.then_some(out)
}

/// A server on another machine: its saved settings (global.cfg, mode_<id>.cfg) and the mode
/// it's in, read there in one go (they're the game's own, written there).
fn remote_mode_files(g: &crate::game::Game, mode: &str) -> Result<(String, String, String), String> {
    let (r, dir) = g.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.serverComputer", "That server is on this computer.").en())?;
    let own = format!("mode_{mode}.cfg");
    let got = crate::remote::cat_files(r, &format!("{dir}/addons/amxmodx/data/gamemodes"), &["global.cfg", &own, "current.txt"])?;
    let text = |i: usize| got.get(i).cloned().flatten().map(|b| crate::rcon::latin1(&b)).unwrap_or_default();
    let current = text(2).trim().to_string();
    Ok((text(0), text(1), if current.is_empty() { "classic".into() } else { current }))
}

/// What a setting is when the mode starts: the same order the plugin applies them
/// (base.cfg, the mode's cfg, saved global settings, saved mode settings).
pub(crate) fn effective(g: &crate::game::Game, mode: &str, cvar: &str) -> Option<String> {
    let cfg = g.dir.join("addons/amxmodx/configs/gamemodes");
    [cfg.join("base.cfg"), cfg.join(format!("{mode}.cfg")), g.data.join("global.cfg"), g.data.join(format!("mode_{mode}.cfg"))]
        .iter()
        .flat_map(|p| cfg_values(p))
        .filter(|(k, _)| k == cvar)
        .last()
        .map(|(_, v)| v)
}

pub(crate) fn current_mode(g: &crate::game::Game) -> String {
    std::fs::read_to_string(g.data.join("current.txt")).ok().map(|t| t.trim().to_string()).filter(|m| !m.is_empty()).unwrap_or_else(|| "classic".into())
}

/// A server on another machine whose files couldn't be reached just now.
const REMOTE_MODE_SETTINGS: &str = "Couldn't reach the server's machine to read that mode's settings. Try again in a moment.";
/// REMOTE_MODE_SETTINGS and the AUR update note as templates the reply middleware recognizes
/// (i18n::annotate)
#[allow(dead_code)]
const TEXTS: [crate::i18n::Msg; 2] = [
    crate::i18n::Msg::new("appApi.remoteModeSettings", "Couldn't reach the server's machine to read that mode's settings. Try again in a moment."),
    crate::i18n::Msg::new("appApi.aurUpdate", "This copy of Loner-Strike came from the AUR, so update it with your AUR helper (for example yay -Syu), or download the AppImage from lonerstrike.com."),
];

/// The one-shot start file in the game folder (see api_launch); gamemodes.sma empties it.
const START_CFG: &str = "loner_start.cfg";

/// The welcome window's file while the game runs (gm_pubserver's no_motd.txt: one that isn't there,
/// so no window; the plugin's own welcome screen takes its place)
const NO_MOTD: &str = "addons/amxmodx/data/gamemodes/no_motd.txt";

/// How the start file starts the server, after its bot roster. The motdfile goes first: the game
/// you play in is the server's first player, put in before gm_pubserver swaps Valve's motd.txt
/// out (plugin_cfg), so it opened Valve's page on every first join, and HL25 drew it as an empty
/// white "Half-Life" window (r64 Windows bench). Steam's own motd.txt is never touched.
fn server_start_lines(map: &str) -> [String; 3] {
    [format!("motdfile \"{NO_MOTD}\""), "maxplayers 32".into(), format!("map {map}")]
}

/// The start file's line naming the game, ahead of its map (none on a Career night: gm_scrim
/// names those from the night's file, and Play's name never shows there)
fn start_name_line(career_night: bool, name: impl FnOnce() -> Option<String>) -> Option<String> {
    if career_night {
        return None;
    }
    name().map(|n| crate::sharing::hostname_line(&n))
}

/// The one-shot start file in the game, noted in its record (a full uninstall takes it out:
/// setup/record.rs OWNED)
pub(crate) fn write_start_cfg(game_dir: &std::path::Path, text: &str) -> std::io::Result<()> {
    crate::sys::write_atomic(&game_dir.join(START_CFG), text.as_bytes())?;
    crate::setup::record::note_owned(game_dir, START_CFG);
    Ok(())
}

/// A mode id that modes.ini lists.
pub(crate) fn known_mode(g: &crate::game::Game, mode: &str) -> bool {
    let ini = g.dir.join("addons/amxmodx/configs/gamemodes/modes.ini");
    crate::extras::parse_modes(&crate::sys::read_latin1(&ini).unwrap_or_default()).iter().any(|(id, _)| id == mode)
}

#[derive(Deserialize)]
struct ModeSettingsQuery {
    mode: String,
    /// comma-separated cvars
    #[serde(default)]
    cvars: String,
}

/// What a mode's settings will be when it next starts (the Rules page editing a mode other
/// than the one being played): cvar -> value, or null where nothing sets it (the plugin's
/// own default).
async fn api_mode_settings(State(st): State<Shared>, helper: Option<axum::Extension<crate::control::Helper>>, axum::extract::Query(mut q): axum::extract::Query<ModeSettingsQuery>) -> Json<Value> {
    // someone helping run it (control/) never reads a key or password this way
    if helper.is_some() {
        q.cvars = q.cvars.split(',').filter(|c| !crate::control::rules::secret_setting(c)).collect::<Vec<_>>().join(",");
    }
    let Some(g) = st.game() else { return Json(json!({"error": crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en()})) };
    let v = tokio::task::spawn_blocking(move || {
        if !crate::maps::safe_arg(&q.mode) || !known_mode(&g, &q.mode) {
            return json!({"error": crate::i18n::Msg::new("saved.thatModeIsntInstalled", "That mode isn't installed.").en()});
        }
        let cvars = q.cvars.split(',').filter(|c| crate::maps::safe_arg(c));
        if g.remote.is_some() {
            // the mode's files are ours (here too); what was saved is the server's
            let (global, own, current) = match remote_mode_files(&g, &q.mode) {
                Ok(f) => f,
                Err(_) => return json!({"error": REMOTE_MODE_SETTINGS}),
            };
            let cfg = g.dir.join("addons/amxmodx/configs/gamemodes");
            let mut all = cfg_values(&cfg.join("base.cfg"));
            all.extend(cfg_values(&cfg.join(format!("{}.cfg", q.mode))));
            all.extend(cfg_pairs(&global));
            all.extend(cfg_pairs(&own));
            let values: serde_json::Map<String, Value> = cvars.map(|c| (c.to_string(), json!(all.iter().filter(|(k, _)| k == c).last().map(|(_, v)| v.clone())))).collect();
            return json!({"mode": q.mode, "current": current == q.mode, "values": values});
        }
        let values: serde_json::Map<String, Value> = cvars.map(|c| (c.to_string(), json!(effective(&g, &q.mode, c)))).collect();
        json!({"mode": q.mode, "current": current_mode(&g) == q.mode, "values": values})
    })
    .await
    .unwrap_or_else(|_| json!({"error": crate::i18n::Msg::new("saved.couldntReadTheSettings", "Couldn't read the settings.").en()}));
    Json(v)
}

#[derive(Deserialize)]
struct ModeSettingReq {
    mode: String,
    cvar: String,
    value: String,
}

/// Saves one setting for a mode that isn't being played, in its mode_<id>.cfg, which the
/// Game Mode Menu applies when that mode next starts. The mode being played is the game's
/// to save (it rewrites that file from what it holds), so it's refused here.
async fn api_mode_setting_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ModeSettingReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(g) = st.game() else { return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en()}))) };
    let r = tokio::task::spawn_blocking(move || {
        if !crate::maps::safe_arg(&req.mode) || !known_mode(&g, &req.mode) {
            return Err(crate::i18n::Msg::new("saved.thatModeIsntInstalled", "That mode isn't installed.").en());
        }
        if !crate::maps::safe_arg(&req.cvar) || !crate::maps::safe_arg(&req.value) {
            return Err(crate::i18n::Msg::new("appApi.thatIsntASettingValue", "That isn't a setting value.").en().into());
        }
        if g.remote.is_some() {
            // written there (and the copy here kept the same)
            let (_, own, current) = remote_mode_files(&g, &req.mode).map_err(|_| REMOTE_MODE_SETTINGS.to_string())?;
            if current == req.mode {
                return Err(crate::i18n::Msg::new("appApi.thatsTheModeBeingPlayed", "That's the mode being played: change it live instead.").en().into());
            }
            let text = with_cfg_values(&own, &[(req.cvar.to_lowercase(), req.value)]);
            return crate::remote::put_game_file(&g, &format!("addons/amxmodx/data/gamemodes/mode_{}.cfg", req.mode), text.as_bytes()).map_err(|e| crate::i18n::Msg::new("appApi.couldntSaveSettingServer", "Couldn't save the setting on the server ({{reason}}).").arg("reason", &e).en());
        }
        if current_mode(&g) == req.mode {
            return Err(crate::i18n::Msg::new("appApi.thatsTheModeBeingPlayed", "That's the mode being played: change it live instead.").en().into());
        }
        std::fs::create_dir_all(&g.data).map_err(|e| e.to_string())?;
        set_cfg_values(&g.data.join(format!("mode_{}.cfg", req.mode)), &[(req.cvar.to_lowercase(), req.value)]).map_err(|e| crate::i18n::Msg::new("crashes.couldntSaveSettingWhy", "Couldn't save the setting ({{reason}}).").arg("reason", &e).en())
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("crashes.couldntSaveTheSetting", "Couldn't save the setting.").en().into()));
    match r {
        Ok(()) => (StatusCode::OK, Json(json!({"ok": true}))),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

/// Modes and their quick settings, for starting the game.
async fn api_start_options(State(st): State<Shared>) -> Json<Value> {
    let Some(g) = st.game() else { return Json(json!({"modes": []})) };
    let v = tokio::task::spawn_blocking(move || {
        // (the description and flags too, for the same mode cards as in a game)
        let about = crate::saved::modes(&g);
        let modes: Vec<Value> = crate::extras::parse_modes(&crate::sys::read_game_text(&g.dir.join("addons/amxmodx/configs/gamemodes/modes.ini")).unwrap_or_default())
            .into_iter()
            .map(|(id, name)| {
                let settings: serde_json::Map<String, Value> = START_SETTINGS.iter().map(|(c, _, _)| (c.to_string(), json!(effective(&g, &id, c)))).collect();
                let m = about.iter().find(|m| m["id"] == id.as_str());
                json!({"id": id, "name": name, "settings": settings, "desc": m.map_or(json!(""), |m| m["desc"].clone()), "flags": m.map_or(json!(""), |m| m["flags"].clone())})
            })
            .collect();
        json!({"modes": modes, "mode": current_mode(&g)})
    })
    .await
    .unwrap_or_else(|_| json!({"modes": []}));
    Json(v)
}

/// Every plugin the mode lists (configs/gamemodes/<mode>.plugins.ini) is in
/// plugins-gamemode.ini, the list AMX Mod X loads (the plugin checks the same at map start).
pub(crate) fn mode_plugins_listed(cfg: &std::path::Path, mode: &str) -> bool {
    let names = |text: &str| -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with(';'))
            .filter_map(|l| l.split_whitespace().next())
            .filter(|n| n.to_ascii_lowercase().contains(".amxx"))
            .map(|n| n.to_ascii_lowercase())
            .collect()
    };
    let Ok(want) = crate::sys::read_latin1(&cfg.join(format!("gamemodes/{mode}.plugins.ini"))) else { return true };
    let have = names(&crate::sys::read_latin1(&cfg.join("plugins-gamemode.ini")).unwrap_or_default());
    names(&want).iter().all(|n| have.contains(n))
}

/// plugins-gamemode.ini from the mode's plugin list, as the plugin writes it.
pub(crate) fn write_mode_plugins(cfg: &std::path::Path, mode: &str) -> std::io::Result<()> {
    let list = std::fs::read(cfg.join(format!("gamemodes/{mode}.plugins.ini"))).unwrap_or_default();
    let mut text = format!("; Generated by gamemodes.amxx - edit configs/gamemodes/{mode}.plugins.ini instead\n").into_bytes();
    text.extend(list);
    crate::sys::write_atomic(&cfg.join("plugins-gamemode.ini"), &text)
}

/// Switches the mode before the game starts, the way the plugin does it between maps:
/// the mode's plugin list becomes plugins-gamemode.ini, and current.txt names it.
/// An explicit choice wins over map presets (like the plugin's do_go): lastmap.txt names
/// the map it starts on and premode.txt goes, so the preset check leaves it alone.
fn start_in(g: &crate::game::Game, mode: &str, map: Option<&str>, settings: &std::collections::HashMap<String, String>) -> Result<(), String> {
    let cfg = g.dir.join("addons/amxmodx/configs");
    let known = crate::extras::parse_modes(&crate::sys::read_game_text(&cfg.join("gamemodes/modes.ini")).unwrap_or_default());
    if !known.iter().any(|(id, _)| id == mode) {
        return Err(crate::i18n::Msg::new("saved.thatModeIsntInstalled", "That mode isn't installed.").en().into());
    }
    let mut global = Vec::new();
    let mut own = Vec::new();
    for (k, v) in settings {
        let Some((_, is_global, allowed)) = START_SETTINGS.iter().find(|(c, _, _)| c == k) else { continue };
        if !allowed.contains(&v.as_str()) {
            return Err(crate::i18n::Msg::new("tools.playercfg.badValue", "{{value}} isn't a value for {{name}}.").arg("value", v).arg("name", k).en());
        }
        if *is_global { global.push((k.clone(), v.clone())) } else { own.push((k.clone(), v.clone())) };
    }
    // (also when current.txt already names it but its plugin list is missing: a reinstall
    // removes plugins-gamemode.ini and keeps current.txt, and the mode ran without its plugins)
    if current_mode(g) != mode || !mode_plugins_listed(&cfg, mode) {
        write_mode_plugins(&cfg, mode).map_err(|e| crate::i18n::Msg::new("appApi.couldntSwitchTheMode", "Couldn't switch the mode ({{reason}}).").arg("reason", &e).en())?;
        crate::sys::write_atomic(&g.data.join("current.txt"), format!("{mode}\n").as_bytes()).map_err(|e| crate::i18n::Msg::new("appApi.couldntSwitchTheMode", "Couldn't switch the mode ({{reason}}).").arg("reason", &e).en())?;
    }
    let save = |p: std::path::PathBuf, v: &[(String, String)]| if v.is_empty() { Ok(()) } else { set_cfg_values(&p, v).map_err(|e| crate::i18n::Msg::new("community.couldntSaveTheSettings", "Couldn't save the settings ({{reason}}).").arg("reason", &e).en()) };
    save(g.data.join("global.cfg"), &global)?;
    save(g.data.join(format!("mode_{mode}.cfg")), &own)?;
    if let Some(m) = map {
        std::fs::create_dir_all(&g.data).and_then(|_| crate::sys::write_atomic(&g.data.join("lastmap.txt"), format!("{m}\n").as_bytes())).map_err(|e| crate::i18n::Msg::new("appApi.couldntSwitchTheMode", "Couldn't switch the mode ({{reason}}).").arg("reason", &e).en())?;
    }
    match std::fs::remove_file(g.data.join("premode.txt")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(crate::i18n::Msg::new("appApi.couldntSwitchTheMode", "Couldn't switch the mode ({{reason}}).").arg("reason", &e).en()),
        _ => Ok(()),
    }
}

/// Saves Play's bot count (global.cfg: bot_quota "9"), every mode's that has no count of its own.
/// With `mode` (Play's start, its count picker), that mode's own count picked in game earlier
/// goes, so the count just picked is the one it starts with.
pub(crate) fn save_bots(dir: &std::path::Path, mode: Option<&str>, bots: u32) -> std::io::Result<()> {
    let data = dir.join("addons/amxmodx/data/gamemodes");
    std::fs::create_dir_all(&data)?;
    // (only bot_quota itself: bot_quota_mode and the rest stay)
    set_cfg_values(&data.join("global.cfg"), &[("bot_quota".into(), bots.min(31).to_string())])?;
    if let Some(m) = mode.filter(|m| !m.is_empty() && m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) {
        remove_cfg_value(&data.join(format!("mode_{m}.cfg")), "bot_quota")?;
    }
    Ok(())
}

/// A config without its `cvar "value"` lines (nothing written when it has none)
fn remove_cfg_value(path: &std::path::Path, cvar: &str) -> std::io::Result<()> {
    let Ok(old) = crate::sys::read_latin1(path) else { return Ok(()) };
    let keep: Vec<&str> = old.lines().filter(|l| !l.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case(cvar))).collect();
    if keep.len() == old.lines().count() {
        return Ok(());
    }
    crate::safety::before("Settings", &format!("Changed {cvar}"), path);
    crate::sys::write_atomic(path, (keep.join("\n") + "\n").as_bytes())
}

pub(crate) async fn api_launch(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<LaunchReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    // the coach (playcoach.rs): a Classic game is recorded for its review when it's on
    let extra = {
        let st2 = st.clone();
        let mode = req.mode.clone().filter(|m| !m.is_empty());
        let has_map = !req.menu;
        tokio::task::spawn_blocking(move || {
            let mode = mode.or_else(|| st2.game().map(|g| current_mode(&g))).unwrap_or_default();
            crate::playcoach::for_start(&st2, &mode, has_map)
        })
        .await
        .ok()
        .flatten()
        .map(|(args, plugins)| StartExtra { profile: None, args, plugins })
        .unwrap_or_default()
    };
    (StatusCode::OK, Json(launch(&st, on.is_some(), req, extra).await))
}

/// Starts the game as Play asks (and a Career night, with `extra`): {"ok": true} or {"error"}
pub(crate) async fn launch(st: &Shared, on_computer: bool, req: LaunchReq, extra: StartExtra) -> Value {
    // nothing is written into a game that's being restored
    if st.game().is_some_and(|g| crate::backup::restoring_game(&g.hl)) {
        return json!({"error": crate::backup::RESTORING_GAME});
    }
    // a game that's already open ignores a new launch: closing it is for the person at
    // the computer
    if req.restart {
        if !on_computer {
            return json!({"error": crate::i18n::Msg::new("appApi.closeCounterStrikeComputer", "Close Counter-Strike on the computer, then start the game.").en()});
        }
        if let Err(e) = tokio::task::spawn_blocking(crate::sys::close_game).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("appApi.couldntCloseTheGame", "Couldn't close the game.").en().into())) {
            return json!({"error": e});
        }
    }
    let Some(g) = st.game() else {
        return json!({"error": crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en()});
    };
    if g.dedicated {
        return json!({"error": crate::i18n::Msg::new("appApi.startDedicatedServersServers", "Start dedicated servers from Host.").en()});
    }
    // (not a Career night: the last night's game feel files go, so nothing of it shows up here)
    if !extra.args.iter().any(|a| a == "ls_career") {
        crate::career::feel::clear_game(&g);
    }
    // maps that crash the game while they load: in its hidden list, so the plugin never offers them
    g.hide_broken();
    if let Some(n) = req.bots {
        // (Play's count for the mode it starts: the one played last when it names none)
        let mode = req.mode.clone().filter(|m| !m.is_empty()).unwrap_or_else(|| current_mode(&g));
        if let Err(e) = save_bots(&g.dir, Some(&mode), n) {
            return json!({"error": crate::i18n::Msg::new("saved.couldntSaveTheBotCount", "Couldn't save the bot count ({{reason}}).").arg("reason", &e).en()});
        }
    }
    let map = req.map.filter(|m| m.len() <= 31 && m.chars().all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c)));
    if let Some(why) = map.as_deref().and_then(|m| g.cant_load(m)) {
        return json!({"error": why});
    }
    // (a last map this game can't load, say from a start that failed, isn't tried again)
    let map = map.or_else(|| last_map(st).map(|m| if g.cant_load(&m).is_some() { crate::servers::default_map() } else { m }));
    if let Some(m) = req.mode.as_deref().filter(|m| !m.is_empty()) {
        if let Err(e) = start_in(&g, m, map.as_deref().filter(|_| !req.menu), &req.settings) {
            return json!({"error": e});
        }
    }
    if !extra.plugins.is_empty() {
        // (a Career night's recorder: listed after the mode's plugins, for this start)
        let ini = g.dir.join("addons/amxmodx/configs/plugins-gamemode.ini");
        let mut text = crate::sys::read_latin1(&ini).unwrap_or_default();
        for p in &extra.plugins {
            if !text.lines().any(|l| l.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case(p))) {
                text = format!("{}\n{p}\n", text.trim_end());
            }
        }
        if let Err(e) = crate::sys::write_atomic(&ini, text.as_bytes()) {
            return json!({"error": crate::i18n::Msg::new("appApi.couldntSwitchTheMode", "Couldn't switch the mode ({{reason}}).").arg("reason", &e).en()});
        }
    }
    // Play voice's push-to-talk key and the overlay key, in userconfig.cfg for this start
    crate::playvoice::before_play(&g.dir);
    // the game's window: the player's resolution, borderless at the screen's size when that's on
    // and the game is set to the screen's size (gamevideo.rs)
    let window = crate::gamevideo::before_start(st.app.get(), &g.hl, &g.dir);
    crate::overlay::before_play(&g.dir, window.borderless);
    let appid = if g.name == "cstrike" { "10" } else { "80" };
    // the game's console goes to qconsole.log, so a crash can be looked into afterwards
    let mut game_args: Vec<String> = vec!["-condebug".into()];
    game_args.extend(window.args);
    if let Some(l) = req.lang.as_deref().filter(|l| (2..=3).contains(&l.len()) && l.bytes().all(|c| c.is_ascii_lowercase())) {
        game_args.extend(["+setinfo".into(), "lang".into(), l.to_string()]);
        // the engine saved the last one in config.cfg, which runs after the command line
        set_saved_lang(&g.dir.join("config.cfg"), l);
    }
    // The server starts from a one-shot file the Game Mode Menu empties once it's up, not
    // from +map: changing the resolution reloads the engine in the same process and runs the
    // command line again, and a second server start there crashes (Metamod keeps the game
    // DLL loaded with its old cvars). Emptied, the reload lands on the main menu instead.
    let mut start: Vec<String> = Vec::new();
    // bot friends' files before every Play start (botfriends.rs), never on a Career night
    let career_night = extra.profile.is_some() || extra.args.iter().any(|a| a == "ls_career");
    if !career_night && (req.menu || map.is_none()) {
        crate::botfriends::before_play(&g.dir, None);
    }
    if let (false, Some(m)) = (req.menu, map) {
        // a bot style's personalities are read when the map loads, so they go in first
        // (the plugin only switches them from the next map)
        let style = req.settings.get("gm_botstyle").cloned().or_else(|| effective(&g, &current_mode(&g), "gm_botstyle")).and_then(|s| s.parse::<usize>().ok()).and_then(|i| BOT_STYLE_FILES.get(i)).filter(|f| !f.is_empty() && g.dir.join(f).is_file());
        // how they play together in this mode on this map (botplay.ini), when that file is there
        let mode = req.mode.clone().filter(|m| !m.is_empty()).unwrap_or_else(|| current_mode(&g));
        let style = style.map(|f| flavoured_style_file(&g.dir, f, &mode, &m));
        if let Some(f) = extra.profile.as_deref().filter(|f| g.dir.join(f).is_file()) {
            // (a Career night's own players)
            start.push(format!("bot_profile_db \"{f}\""));
        } else if let Some(f) = (!career_night).then(|| crate::botfriends::before_play(&g.dir, Some(&style.clone().unwrap_or_else(|| {
            // (no bot style: the roster picked in the menu, as gamemodes.sma's wanted_profile)
            effective(&g, &mode, "bot_profile_db").filter(|f| !f.contains("..") && !f.contains("BotProfile_Friends") && f.ends_with(".db") && g.dir.join(f).is_file()).unwrap_or_else(|| "BotProfile.db".into())
        })))).flatten() {
            // (invited bot friends: their profiles first, then the style's file; botfriends.rs)
            start.push(format!("bot_profile_db \"{f}\""));
        } else if let Some(f) = style {
            start.push(format!("bot_profile_db \"{f}\""));
        }
        // the game's name in the scoreboard and friends' server list, before the map loads: the
        // one saved in Friends or Play, else "<in-game name>'s game" (never the engine's
        // "Half-Life"). The cvar stays through map changes; friends.cfg, put back on every map,
        // keeps a saved name. A Career night names its own (gm_scrim, from the night's file).
        start.extend(start_name_line(career_night, || crate::sharing::own_game_name(&g)));
        start.extend(server_start_lines(&m));
        // no radar for it yet: made in the background while the game starts, there from its next load
        crate::tools::autoradar::want_in(&g, &m);
    }
    let text = if start.is_empty() { String::new() } else { format!("// Written by Loner-Strike to start this game; emptied once the server is up
{}
", start.join("
")) };
    if let Err(e) = write_start_cfg(&g.dir, &text) {
        return json!({"error": crate::i18n::Msg::new("tools.demos.couldntPrepareTheGame", "Couldn't prepare the game ({{reason}}).").arg("reason", &e).en()});
    }
    // (before the start file: localinfo has to be set when the map's plugins load)
    game_args.extend(extra.args);
    if !start.is_empty() {
        game_args.extend(["+exec".into(), START_CFG.into()]);
    }
    // the fixed Ham Sandwich, if something put another one in since setup (hamguard.rs)
    let restored = {
        let dir = g.dir.clone();
        tokio::task::spawn_blocking(move || {
            // (and the Rules page's tables back in their files, if an update put the shipped ones back)
            crate::modetables::before_start(&dir);
            crate::hamguard::before_start(&dir, "Play")
        })
        .await
        .ok()
        .flatten()
    };
    // (a map hosted: the helpers it uses start now, while the game loads it: hostwatch.rs)
    if !start.is_empty() {
        crate::hostwatch::starting("local");
    }
    match crate::steam::launch(&g.hl, appid, &game_args) {
        Ok(()) => {
            // (a crash or freeze kept for Copy diagnostics; a Career night judges its own)
            if !career_night {
                crate::gamecrash::watch(&g.hl, &g.dir, "play");
            }
            json!({"ok": true, "note": restored})
        }
        Err(e) => json!({"error": e}),
    }
}

/// Remove everything, after the page has removed Loner-Strike from every game: deletes
/// the servers on this computer, what's left of Loner-Strike's data in the game folders,
/// and the app's own data, then quits. Servers on other machines are left running.
async fn api_remove_everything(State(st): State<Shared>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    if crate::sys::game_running() {
        return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("appApi.closeCounterStrikeFirst", "Close Counter-Strike first, then try again.").en()})));
    }
    if crate::setup::current().state == "running" || crate::backup::restoring_any() {
        return (StatusCode::OK, Json(json!({"error": crate::i18n::Msg::new("appApi.somethingBeingSetRestoredWait", "Something is being set up or restored. Wait for it to finish, then try again.").en()})));
    }
    let r = tokio::task::spawn_blocking(move || {
        let mut failed = Vec::new();
        // from here on nothing is written into the app's own folders again (U2)
        crate::sys::start_removing();
        crate::smartchat::shutdown(&st);
        crate::orders::shutdown(&st);
        crate::botvoice::live::shutdown(&st);
        if let Some(g) = st.game() {
            g.sharing.stop();
        }
        if crate::connect::DIRECT.lock().map(|d| d.on).unwrap_or(false) {
            crate::connect::close_direct();
        }
        let (servers, server_errors) = crate::servers::remove_local_all();
        failed.extend(server_errors);
        let mut maybe_yours = Vec::new();
        for install in crate::steam::find_installs() {
            for game in &install.games {
                let (f, left) = clear_game_leftovers(&install.hl.join(game));
                failed.extend(f);
                maybe_yours.extend(left.into_iter().map(|rel| format!("{game}/{rel}")));
            }
        }
        // loner-strike:// as the AppImage registered it (Linux: its entry, icon, mimeapps line; U4)
        #[cfg(target_os = "linux")]
        crate::linuxdesktop::unregister();
        // (said before the app's own folder goes: it holds what each game's removal found, AMXX_AT_REMOVAL)
        let note = crate::setup::left_in_place_note(&maybe_yours);
        failed.extend(remove_own_dirs());
        json!({"ok": true, "servers": servers, "failed": failed, "left_in_place": note})
    })
    .await
    .unwrap_or_else(|_| json!({"error": crate::i18n::Msg::new("appApi.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error part way. Some things may be left.").en()}));
    // with nothing left over the app quits by itself; otherwise the page lists what's left
    // and quits when the player has seen it (api_quit_after_remove)
    // (with things left in place as maybe the player's, it waits too, so the list can be read)
    let clean = r.get("failed").and_then(|f| f.as_array()).is_some_and(|f| f.is_empty()) && r.get("left_in_place").is_none_or(Value::is_null);
    if r.get("ok").is_some() && clean {
        quit_soon();
    }
    (StatusCode::OK, Json(r))
}

/// The app's own data, the cache and the window's saved size (a Tauri plugin's folder), each tried
/// again for a moment while the app's last writes finish (sys::remove_dir_settled): what's left.
fn remove_own_dirs() -> Vec<String> {
    let mut dirs_to_go = vec![crate::sys::app_dir()];
    // the cache (never the system cache folder's Loner-Strike on Windows: the app is
    // installed there), and the window's own data
    dirs_to_go.push(crate::sys::cache_root());
    dirs_to_go.extend(crate::sys::window_data_dirs());
    let mut failed = vec![];
    for d in dirs_to_go {
        if d.is_dir() {
            // (Windows: the open window's WebView2 data is in use until the app quits; the
            // uninstaller removes it)
            failed.extend(crate::sys::remove_dir_settled(&d, if cfg!(windows) { &["EBWebView"] } else { &[] }));
        }
    }
    failed
}

/// A moment for the reply to reach the page, then quit without saving anything again (after
/// Remove everything: its folders once more, for anything written in its last moments).
fn quit_soon() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        if crate::sys::removing() {
            let _ = remove_own_dirs();
        }
        std::process::exit(0);
    });
}

/// Quit after Remove everything left some things to delete by hand.
async fn api_quit_after_remove(headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    quit_soon();
    (StatusCode::OK, Json(json!({"ok": true})))
}

/// What a game's removal leaves in its folder on purpose (so setting up again keeps it): Loner-Strike's
/// own data, and what AMX Mod X and the plugins wrote as they ran (stats, vaults, logs). Taken only
/// as far as it's Loner-Strike's (the owner's rule, linuxfix2-120): its data folder always, and
/// AMX Mod X's run-time files when the game's removal found AMX Mod X was put in fresh
/// (record::amxx_at_removal, record::remove_runtime). Never anything the player had before, nor a
/// plugin they added: what can't be told stays and is named (the second list, record::maybe_yours).
/// Returns (what couldn't be deleted, what was left in place as maybe the player's).
pub(crate) fn clear_game_leftovers(game_dir: &Path) -> (Vec<String>, Vec<String>) {
    let mut failed = Vec::new();
    let amxx = game_dir.join("addons/amxmodx");
    let ours = amxx.join("data/gamemodes");
    if ours.is_dir() {
        if let Err(err) = std::fs::remove_dir_all(&ours) {
            failed.push(format!("{} ({err})", ours.display()));
        }
    }
    // (a game Loner-Strike was never in, or whose removal didn't finish: nothing more to take)
    let set_up = crate::setup::record::amxx_at_removal(game_dir);
    let amxx_ours = set_up == Some(true);
    if amxx_ours {
        failed.extend(crate::setup::record::remove_runtime(game_dir, true));
    }
    let maybe = if set_up.is_some() || amxx.is_dir() { crate::setup::record::maybe_yours(game_dir, amxx_ours) } else { Vec::new() };
    // folders left empty go (the player's own files keep theirs)
    prune_empty_dirs(&amxx);
    let _ = std::fs::remove_dir(game_dir.join("addons"));
    // the one-shot file the app starts a game from (api_launch)
    match std::fs::remove_file(game_dir.join(START_CFG)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => failed.push(format!("{} ({e})", game_dir.join(START_CFG).display())),
        _ => {}
    }
    (failed, maybe)
}

/// Removes the empty folders under (and including) `dir`, never a file
fn prune_empty_dirs(dir: &Path) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return false };
    let mut empty = true;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() && !p.is_symlink() {
            empty &= prune_empty_dirs(&p);
        } else {
            empty = false;
        }
    }
    empty && std::fs::remove_dir(dir).is_ok()
}

/// The app window only: updating or restarting the app and switching its game.
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/app/remove-everything", post(api_remove_everything))
        .route("/api/app/remove-everything/quit", post(api_quit_after_remove))
        .route("/api/app/update/install", post(api_update_install))
        .route("/api/app/game", post(api_use_game))
        .route("/api/app/restart", post(api_restart))
        .route("/api/app/quit-answer", post(api_quit_answer))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/app", get(api_app))
        .route("/api/app/update/check", post(api_update_check))
        .route("/api/app/phone", get(api_phone).post(api_phone_set))
        .route("/api/app/launch", post(api_launch))
        .route("/api/app/start-options", get(api_start_options))
        .route("/api/app/mode-settings", get(api_mode_settings).post(api_mode_setting_set))
        .route("/api/app/lan", get(api_lan))
        .route("/api/app/direct", get(api_direct).post(api_direct_set))
        .route("/api/app/vlans", get(api_vlans))
}

#[cfg(test)]
mod upgrade_tests {
    /// R-020: 1.x's settings are told apart by the voice choice 2.0 always writes, so an upgrade is
    /// seen once and only then (1.1.0's own fields, and a 2.0 file saved with the choice unset)
    #[test]
    fn settings_from_1_x_are_told_apart() {
        let v1_1 = r#"{"phone": false, "token": "abcdefghijkmnpqrstu", "game_hl": "C:\\Games\\Half-Life", "smart_chat": true, "smart_chat_model": "ls-chat-run12b", "mcp": false}"#;
        assert!(super::from_before_2_0(v1_1));
        let now = serde_json::to_string_pretty(&super::Settings::default()).unwrap();
        assert!(!super::from_before_2_0(&now), "2.0 always writes the voice choice: {now}");
        let parsed: super::Settings = serde_json::from_str(v1_1).unwrap();
        assert!(parsed.voice.lang.is_empty(), "1.x's settings load, with Automatic until upgraded");
    }
}

#[cfg(test)]
mod first_settings_tests {
    /// A new install on Windows starts the game borderless (the overlay shows over it); a settings
    /// file without the field (an existing player's, from before) keeps it off
    #[test]
    fn a_new_install_on_windows_plays_borderless() {
        assert_eq!(super::first_settings().overlay_borderless, cfg!(any(windows, target_os = "linux")));
        let mut v = serde_json::to_value(super::Settings::default()).unwrap();
        v.as_object_mut().unwrap().remove("overlay_borderless");
        let old: super::Settings = serde_json::from_value(v).unwrap();
        assert!(!old.overlay_borderless);
    }

    /// linuxfix2-120: Linux starts the game borderless by default, like Windows (the Mac doesn't:
    /// BORDERLESS_DEFAULT). A Linux player who never set it gets the new default, even with the old
    /// default (off) saved in their file; one who set it keeps their choice, on or off. Windows and
    /// the Mac keep what the file says.
    #[test]
    fn linux_plays_borderless_unless_the_player_set_it() {
        assert_eq!(super::BORDERLESS_DEFAULT, cfg!(any(windows, target_os = "linux")));
        assert!(!cfg!(target_os = "macos") || !super::BORDERLESS_DEFAULT, "the Mac: off by default");
        let saved = |on: bool, chosen: bool| {
            let mut s = super::Settings { overlay_borderless: on, overlay_borderless_chosen: chosen, ..super::Settings::default() };
            super::platform_defaults(&mut s);
            s.overlay_borderless
        };
        let linux = cfg!(target_os = "linux");
        assert_eq!(saved(false, false), linux, "never set: the default (Linux on; elsewhere what was saved)");
        assert!(saved(true, false));
        assert!(!saved(false, true), "set off by the player: stays off");
        assert!(saved(true, true));
        // a file from before the field: never set
        let mut v = serde_json::to_value(super::Settings::default()).unwrap();
        v.as_object_mut().unwrap().remove("overlay_borderless_chosen");
        let old: super::Settings = serde_json::from_value(v).unwrap();
        assert!(!old.overlay_borderless_chosen);
    }
}

#[cfg(test)]
mod remove_tests {
    #[test]
    fn the_windows_webview_folder_is_left_for_the_uninstaller() {
        let d = std::env::temp_dir().join(format!("ls-remove-{}", std::process::id()));
        std::fs::create_dir_all(d.join("EBWebView/Default")).unwrap();
        std::fs::create_dir_all(d.join("logs")).unwrap();
        std::fs::write(d.join("settings.json"), "{}").unwrap();
        assert!(crate::sys::remove_dir_settled(&d, &["EBWebView"]).is_empty());
        assert!(d.join("EBWebView/Default").is_dir() && !d.join("logs").exists() && !d.join("settings.json").exists());
        assert!(crate::sys::remove_dir_settled(&d, &[]).is_empty());
        assert!(!d.exists());
    }

    /// U2 (c13 Arch bench): while Remove everything runs, a write into the app's own folder (the
    /// settings' new phone key, an error line) is held back, so the folder can go; other files
    /// (a game's) are written as usual
    #[test]
    fn nothing_is_written_into_the_apps_folders_while_they_go() {
        let mine = crate::sys::app_dir().join("settings.json");
        let elsewhere = std::env::temp_dir().join(format!("ls-held-{}.txt", std::process::id()));
        assert!(!crate::sys::held_back(&mine) || crate::sys::removing());
        crate::sys::start_removing();
        assert!(crate::sys::held_back(&mine) && crate::sys::held_back(&crate::sys::cache_root().join("x")));
        assert!(!crate::sys::held_back(&elsewhere));
        crate::sys::write_atomic(&elsewhere, b"x").unwrap();
        assert!(elsewhere.is_file());
        let _ = std::fs::remove_file(&elsewhere);
    }
}

#[cfg(test)]
mod start_tests {
    use super::*;

    /// Edits made while an update downloads: the restart waits for the person's answer.
    #[tokio::test]
    async fn an_update_asks_again_before_it_restarts() {
        assert!(matches!(hold_restart(|| false, async { false }).await, Some(Update::Later)));
        assert!(hold_restart(|| false, async { true }).await.is_none());
        // a setup running: not even asked
        assert!(matches!(hold_restart(|| true, std::future::pending::<bool>()).await, Some(Update::Busy)));
        // one that began while the question was up
        let began = std::cell::Cell::new(false);
        assert!(matches!(hold_restart(|| began.get(), async { began.set(true); true }).await, Some(Update::Busy)));
    }


    #[test]
    fn cfg_lines_replaced() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "start-").unwrap();
        let p = dir.join("global.cfg");
        std::fs::write(&p, "bot_quota \"9\"\nBOT_DIFFICULTY \"1\"\n").unwrap();
        set_cfg_values(&p, &[("bot_difficulty".into(), "3".into())]).unwrap();
        let v = cfg_values(&p);
        assert!(v.contains(&("bot_quota".into(), "9".into())));
        assert_eq!(v.iter().filter(|(k, _)| k == "bot_difficulty").collect::<Vec<_>>(), vec![&("bot_difficulty".to_string(), "3".to_string())]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_mode_plugin_list_is_written() {
        let cfg = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "modeplugins-").unwrap();
        std::fs::create_dir_all(cfg.join("gamemodes")).unwrap();
        std::fs::write(cfg.join("gamemodes/laststand.plugins.ini"), "; Last Stand\ngm_components.amxx\ngm_laststand.amxx debug\n").unwrap();
        // a reinstall took the list away: not listed; written, it is
        assert!(!mode_plugins_listed(&cfg, "laststand"));
        write_mode_plugins(&cfg, "laststand").unwrap();
        assert!(mode_plugins_listed(&cfg, "laststand"));
        // another mode's list, or a hand-made list with extras (the sims') that has them all
        std::fs::write(cfg.join("plugins-gamemode.ini"), "; Generated\nzombie_plague40.amxx\n").unwrap();
        assert!(!mode_plugins_listed(&cfg, "laststand"));
        std::fs::write(cfg.join("plugins-gamemode.ini"), "; sim\nGM_COMPONENTS.amxx\ngm_laststand.amxx\nls_packlog.amxx\n").unwrap();
        assert!(mode_plugins_listed(&cfg, "laststand"));
        // a mode without a plugin list of its own needs none
        assert!(mode_plugins_listed(&cfg, "classic"));
        let _ = std::fs::remove_dir_all(&cfg);
    }

    #[test]
    fn saved_lang_follows_play() {
        // the engine's own config.cfg: CRLF, a name that isn't UTF-8, the lang setinfo
        let old = b"unbind \"F3\"\r\nname \"J\xe4ger\"\r\nsetinfo \"lang\" \"de\"\r\nsetinfo \"_vgui_menus\" \"1\"\r\n".to_vec();
        let new = with_saved_lang(&old, "en").unwrap();
        assert_eq!(new, b"unbind \"F3\"\r\nname \"J\xe4ger\"\r\nsetinfo \"lang\" \"en\"\r\nsetinfo \"_vgui_menus\" \"1\"\r\n".to_vec());
        // already right, or no lang line: nothing to write
        assert_eq!(with_saved_lang(&new, "en"), None);
        assert_eq!(with_saved_lang(b"name \"x\"\n", "ru"), None);
        // unquoted and odd case too, every such line
        assert_eq!(with_saved_lang(b"SetInfo lang ua\nsetinfo \"lang\" \"ru\"\n", "cn").unwrap(), b"setinfo \"lang\" \"cn\"\nsetinfo \"lang\" \"cn\"\n".to_vec());
        // on disk; a missing config.cfg isn't made
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "lang-").unwrap();
        let p = dir.join("config.cfg");
        set_saved_lang(&p, "ru");
        assert!(!p.exists());
        std::fs::write(&p, &old).unwrap();
        set_saved_lang(&p, "ru");
        assert!(std::fs::read(&p).unwrap().windows(19).any(|w| w == b"setinfo \"lang\" \"ru\""));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bot_count_keeps_quota_mode() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "bots-").unwrap();
        let data = dir.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("global.cfg"), "BOT_QUOTA \"9\"\nbot_quota_mode \"fill\"\ngm_botstyle \"6\"\n").unwrap();
        save_bots(&dir, None, 4).unwrap();
        let v = cfg_values(&data.join("global.cfg"));
        assert_eq!(v.iter().filter(|(k, _)| k == "bot_quota").collect::<Vec<_>>(), vec![&("bot_quota".to_string(), "4".to_string())]);
        assert!(v.contains(&("bot_quota_mode".into(), "fill".into())) && v.contains(&("gm_botstyle".into(), "6".into())));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_count_picked_in_one_mode_stays_in_that_mode() {
        // 2026-12-18: 31 bots picked in game in ZE went into global.cfg and filled Practice
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "botsmode-").unwrap();
        let data = dir.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("global.cfg"), "// Saved by the Game Mode Menu\nbot_quota \"9\"\n").unwrap();
        std::fs::write(data.join("mode_ze.cfg"), "// Saved by the Game Mode Menu\nbot_quota \"31\"\ngm_ze_x \"1\"\n").unwrap();
        assert_eq!(saved_bot_count(&data, "ze"), Some(31));
        assert_eq!(saved_bot_count(&data, "classic"), Some(9));
        assert_eq!(saved_bot_count(&data, "practice"), Some(9));
        // Play's count for another mode leaves ZE's own
        save_bots(&dir, Some("classic"), 12).unwrap();
        assert_eq!((saved_bot_count(&data, "classic"), saved_bot_count(&data, "ze")), (Some(12), Some(31)));
        // starting ZE from Play with a count: that count, ZE's other settings stay
        save_bots(&dir, Some("ze"), 10).unwrap();
        assert_eq!(saved_bot_count(&data, "ze"), Some(10));
        assert_eq!(std::fs::read_to_string(data.join("mode_ze.cfg")).unwrap(), "// Saved by the Game Mode Menu\ngm_ze_x \"1\"\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn style_file_follows_botplay() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "botplay-").unwrap();
        std::fs::create_dir_all(dir.join("addons/amxmodx/configs/gamemodes")).unwrap();
        std::fs::write(dir.join("addons/amxmodx/configs/gamemodes/botplay.ini"), "classic team\r\naim_* hold\r\n").unwrap();
        for f in ["BotProfile_Pub.db", "BotProfile_Pub_Solo.db", "BotProfile_Pub_Hold.db"] {
            std::fs::write(dir.join(f), "").unwrap();
        }
        assert_eq!(flavoured_style_file(&dir, "BotProfile_Pub.db", "classic", "de_dust2"), "BotProfile_Pub.db");
        assert_eq!(flavoured_style_file(&dir, "BotProfile_Pub.db", "classic", "aim_map"), "BotProfile_Pub_Hold.db");
        assert_eq!(flavoured_style_file(&dir, "BotProfile_Pub.db", "csdm", "de_dust2"), "BotProfile_Pub_Solo.db");
        // an older install without the flavoured files keeps the plain one
        assert_eq!(flavoured_style_file(&dir, "BotProfile_Gods.db", "csdm", "de_dust2"), "BotProfile_Gods.db");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn leftovers_only_go_when_amxx_was_ours() {
        let t = std::env::temp_dir().join(format!("ls-left-{}", std::process::id()));
        let put = |p: &Path| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"x").unwrap();
        };
        // ours (the game's removal found AMX Mod X put in fresh): its run-time files go, the empty folders too
        let a = t.join("a");
        for f in ["addons/amxmodx/data/gamemodes/status.json", "addons/amxmodx/logs/L1.log", "addons/amxmodx/data/csstats.dat", "addons/amxmodx/data/vault/gm_people.vault"] {
            put(&a.join(f));
        }
        crate::setup::record::note_amxx_at_removal(&a, true);
        let (failed, left) = clear_game_leftovers(&a);
        assert!(failed.is_empty() && left.is_empty(), "{failed:?} {left:?}");
        assert!(!a.join("addons").exists());
        // theirs: their own AMX Mod X and its data stay, only our data folder goes; our vaults are named
        let b = t.join("b");
        for f in ["addons/amxmodx/data/gamemodes/status.json", "addons/amxmodx/plugins/theirs.amxx", "addons/amxmodx/data/csstats.dat", "addons/amxmodx/data/vault/gm_people.vault", "addons/amxmodx/data/vault/theirs.vault"] {
            put(&b.join(f));
        }
        crate::setup::record::note_amxx_at_removal(&b, false);
        let (failed, left) = clear_game_leftovers(&b);
        assert!(failed.is_empty());
        assert!(!b.join("addons/amxmodx/data/gamemodes").exists());
        for f in ["addons/amxmodx/plugins/theirs.amxx", "addons/amxmodx/data/csstats.dat", "addons/amxmodx/data/vault/gm_people.vault", "addons/amxmodx/data/vault/theirs.vault"] {
            assert!(b.join(f).is_file(), "{f} stays");
        }
        assert!(left.iter().any(|l| l == "addons/amxmodx/data/vault/gm_people.vault") && !left.iter().any(|l| l.contains("theirs")), "{left:?}");
        // never noted (removed by an older app): can't be told, so it all stays and is named
        let c = t.join("c");
        for f in ["addons/amxmodx/logs/L1.log", "addons/amxmodx/data/csstats.dat"] {
            put(&c.join(f));
        }
        let (_, left) = clear_game_leftovers(&c);
        assert!(c.join("addons/amxmodx/data/csstats.dat").is_file() && c.join("addons/amxmodx/logs/L1.log").is_file());
        assert_eq!(left, ["addons/amxmodx/data/csstats.dat"]);
        let _ = std::fs::remove_dir_all(&t);
    }
}

#[cfg(test)]
mod update_check_tests {
    use super::*;

    /// B11 (c12 Linux build): an update check that was answered (the one at start too) counts as
    /// checked, so Settings › Updates doesn't say "Not checked yet" after it
    #[test]
    fn b11_an_answered_update_check_counts_as_checked() {
        assert!(matches!(update_answer(Ok(None)), Some(None)));
        assert!(UPDATE_CHECKED.load(std::sync::atomic::Ordering::Relaxed));
    }
}

#[cfg(test)]
mod motd_tests {
    use super::*;

    /// r64 Windows bench: Quick play opened an empty white "Half-Life" window on the first join
    /// (Valve's motd.txt, sent before gm_pubserver swapped it out). The start file now names
    /// gm_pubserver's own file (one that isn't there) before the map starts, so the first join
    /// gets no window either; and Steam's motd.txt is never what the game shows us.
    #[test]
    fn the_first_join_never_opens_valves_motd() {
        let lines = server_start_lines("de_dust2");
        let motd = lines.iter().position(|l| l.starts_with("motdfile ")).expect("a motdfile line");
        let map = lines.iter().position(|l| l == "map de_dust2").expect("the map line");
        assert!(motd < map, "{lines:?}");
        assert_eq!(lines[motd], format!("motdfile \"{NO_MOTD}\""));
        // (the same file gm_pubserver uses for every later map, and that nothing ever writes)
        let plugin = include_str!("../../../plugins/scripting/gm_pubserver.sma");
        assert!(plugin.contains(&format!("set_cvar_string(\"motdfile\", \"{NO_MOTD}\")")));
        assert!(!NO_MOTD.contains("..") && !NO_MOTD.contains(':') && !NO_MOTD.eq_ignore_ascii_case("motd.txt"));
    }

    /// Discord 2.0.1: a game hosted from Play was "Half-Life" on the scoreboard. The start file
    /// names it before its map, one cleaned line, and never on a Career night (gm_scrim's own).
    #[test]
    fn play_names_the_game_before_the_map_and_never_a_career_night() {
        let named = start_name_line(false, || Some(crate::sharing::default_game_name(Some("Dave"))));
        assert_eq!(named.as_deref(), Some("hostname \"Dave's game\""));
        assert_eq!(start_name_line(true, || panic!("a Career night never asks for Play's name")), None);
        assert_eq!(start_name_line(false, || None), None, "a server: no line");
        // what a start file holds: the name, then motdfile, maxplayers and the map, nothing slipped in
        let evil = "Pub\"; rcon_password x\nquit // \\";
        let mut lines: Vec<String> = start_name_line(false, || Some(evil.into())).into_iter().collect();
        lines.extend(server_start_lines("de_dust2"));
        assert_eq!(lines[0], "hostname \"Pub rcon_password xquit //\"");
        assert_eq!(lines.len(), 4);
        assert!(lines.iter().position(|l| l.starts_with("hostname ")) < lines.iter().position(|l| l == "map de_dust2"));
        let text = lines.join("\n");
        assert_eq!(text.matches('"').count(), 4, "only the name's and the motd's own quotes: {text}");
        assert!(!text.contains(';'), "{text}");
        assert_eq!(text.lines().count(), 4, "{text}");
    }
}
