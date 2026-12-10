//! The overlay (CAREER-PLAN.md 8b): Loner-Strike over the game, for players without a second
//! monitor. Never anything inside the game process: our own window, always on top, with the app's
//! compact (phone-width) layout, so everything the Play and Bots pages do and Career are there.
//!
//! - **The window**: "overlay", no frame, always on top, off the taskbar, on every desktop (a Mac:
//!   over CrossOver's window), 440 x 720 at the right edge of the screen. It's the app's own page
//!   with ?overlay=1 (App.tsx: a slim bar to drag it and close it).
//! - **Opening it**: the app's Overlay button, or from inside the game: say /overlay, or bind a key
//!   to `ls_overlay` (gm_extras writes data/gamemodes/lsoverlay/toggle.cmd; looked at three times a
//!   second here). A key on the computer isn't used: it would take the key from the game, and on a
//!   Mac it needs Input Monitoring.
//! - Over a game in true fullscreen a window can't show on Windows (the game owns the screen):
//!   play windowed or borderless, or use the phone page.
//!
//! - **What it shows** (views/overlay): a panel with the Game, Bots, Orders and Maps tabs, and a
//!   Career tab during a Career night (mode, map and bots are the league's then); the whole app is
//!   a click away in its bar.
//! - **Settings, the whole app's**: Play starts the game as a borderless window (the screen's
//!   size), and the menu setting: /overlay or the key opens the Loner-Strike menu in the game
//!   (gamemodes' lsmenu, for true fullscreen) instead of this window (lsoverlay/menu.on).
//!
//!   POST /api/app/overlay   {on?: bool}: opens or closes it (no "on": the other way round)

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::OnceLock;
use tauri::Manager;

/// The app page's address (main.rs), for the overlay's own copy of it
pub static BASE: OnceLock<String> = OnceLock::new();
pub const LABEL: &str = "overlay";
/// The game's request to open or close it (gm_extras)
pub const FILE: &str = "lsoverlay/toggle.cmd";

/// The overlay's address: the app's page with ?overlay=1 (and its section after #, kept)
pub fn url_for(base: &str) -> String {
    let (path, hash) = match base.split_once('#') {
        Some((p, h)) => (p, format!("#{h}")),
        None => (base, String::new()),
    };
    let sep = if path.contains('?') { '&' } else { '?' };
    format!("{path}{sep}overlay=1{hash}")
}

pub fn is_open(app: &tauri::AppHandle) -> bool {
    app.get_webview_window(LABEL).is_some()
}

/// Opens it (or brings it forward) or closes it
pub fn set(app: &tauri::AppHandle, on: bool) -> Result<bool, String> {
    if let Some(w) = app.get_webview_window(LABEL) {
        if on {
            let _ = w.show();
            let _ = w.set_always_on_top(true);
            return Ok(true);
        }
        w.close().map_err(|e| e.to_string())?;
        return Ok(false);
    }
    if !on {
        return Ok(false);
    }
    let base = BASE.get().cloned().ok_or("the app's page isn't up yet")?;
    let url = tauri::Url::parse(&url_for(&base)).map_err(|e| e.to_string())?;
    let (w, h) = (440.0, 720.0);
    let mut b = tauri::WebviewWindowBuilder::new(app, LABEL, tauri::WebviewUrl::External(url))
        .title("Loner-Strike overlay")
        .inner_size(w, h)
        .min_inner_size(320.0, 360.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .focused(false)
        .disable_drag_drop_handler();
    // (at the right edge of the screen, a little down from the top)
    if let Ok(Some(m)) = app.primary_monitor() {
        let size = m.size().to_logical::<f64>(m.scale_factor());
        b = b.position((size.width - w - 16.0).max(0.0), 60.0);
    }
    b.build().map_err(|e| e.to_string())?;
    Ok(true)
}

/// gm_extras looks for this one: /overlay opens the Loner-Strike menu in the game instead
pub const MENU_FILE: &str = "lsoverlay/menu.on";

/// The game's start options for a borderless window (the screen's size when known)
pub fn borderless_args(size: Option<(u32, u32)>) -> Vec<String> {
    let mut a = vec!["-window".to_string(), "-noborder".to_string()];
    if let Some((w, h)) = size.filter(|(w, h)| *w >= 640 && *h >= 480) {
        a.extend(["-w".into(), w.to_string(), "-h".into(), h.to_string()]);
    }
    a
}

/// The main screen's size in pixels
pub fn screen_size(app: &tauri::AppHandle) -> Option<(u32, u32)> {
    let m = app.primary_monitor().ok().flatten()?;
    Some((m.size().width, m.size().height))
}

/// The menu setting into the game's data folder (only when it changed)
fn sync_menu(data: &std::path::Path, on: bool) {
    let f = data.join(MENU_FILE);
    if f.exists() == on {
        return;
    }
    if on {
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&f, b"on\n");
    } else {
        let _ = std::fs::remove_file(&f);
    }
}

/// The game asking for it (say /overlay, or a key bound to ls_overlay), three times a second
pub fn watch(st: Shared) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(330));
        let Some(g) = st.local_game() else { continue };
        sync_menu(&g.data, crate::app_api::load_settings().overlay_menu);
        let file = g.data.join(FILE);
        if !file.exists() {
            continue;
        }
        let _ = std::fs::remove_file(&file);
        if let Some(app) = st.app.get() {
            let open = is_open(app);
            let _ = set(app, !open);
        }
    });
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Req {
    on: Option<bool>,
}

async fn api_overlay(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<Req>) -> (StatusCode, Json<Value>) {
    // (on this computer only: a phone has its own page)
    if !from_panel(&headers) || on.is_none() {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(app) = st.app.get().cloned() else {
        return (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("overlay.noWindow", "The overlay opens from the app's window.").en()})));
    };
    let want = req.on.unwrap_or(!is_open(&app));
    let (tx, rx) = std::sync::mpsc::channel();
    let a2 = app.clone();
    // (windows are made on the app's main thread)
    let _ = app.run_on_main_thread(move || {
        let _ = tx.send(set(&a2, want));
    });
    match rx.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(Ok(open)) => (StatusCode::OK, Json(json!({"ok": true, "open": open}))),
        Ok(Err(e)) => (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("overlay.couldntOpen", "Couldn't open the overlay ({{reason}}).").arg("reason", &e).en()}))),
        Err(_) => (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("overlay.couldntOpen", "Couldn't open the overlay ({{reason}}).").arg("reason", "timed out").en()}))),
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SettingsReq {
    borderless: Option<bool>,
    menu: Option<bool>,
}

fn settings_json(s: &crate::app_api::Settings) -> Value {
    json!({"borderless": s.overlay_borderless, "menu": s.overlay_menu})
}

/// The overlay's settings, for the whole app (the Career page's Overlay page shows them)
///   GET  /api/app/overlay/settings          {borderless, menu}
///   POST /api/app/overlay/settings          {borderless?, menu?}
async fn api_settings_get() -> Json<Value> {
    Json(settings_json(&crate::app_api::load_settings()))
}

async fn api_settings_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SettingsReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let s = crate::app_api::edit_settings(|s| {
        if let Some(v) = req.borderless {
            s.overlay_borderless = v;
        }
        if let Some(v) = req.menu {
            s.overlay_menu = v;
        }
    });
    if let Some(g) = st.local_game() {
        sync_menu(&g.data, s.overlay_menu);
    }
    (StatusCode::OK, Json(settings_json(&s)))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/app/overlay", post(api_overlay))
        .route("/api/app/overlay/settings", get(api_settings_get).post(api_settings_set))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borderless_start_options() {
        assert_eq!(borderless_args(None), vec!["-window", "-noborder"]);
        assert_eq!(borderless_args(Some((2560, 1440))), vec!["-window", "-noborder", "-w", "2560", "-h", "1440"]);
        assert_eq!(borderless_args(Some((0, 0))), vec!["-window", "-noborder"], "no size: the game's own");
    }

    #[test]
    fn the_menu_setting_is_a_file_for_the_game() {
        let d = std::env::temp_dir().join(format!("ls-ovmenu-{}", std::process::id()));
        sync_menu(&d, true);
        assert!(d.join(MENU_FILE).exists());
        sync_menu(&d, false);
        assert!(!d.join(MENU_FILE).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_overlay_is_the_app_page_marked() {
        assert_eq!(url_for("http://127.0.0.1:27500/"), "http://127.0.0.1:27500/?overlay=1");
        assert_eq!(url_for("http://127.0.0.1:27500/?t=1"), "http://127.0.0.1:27500/?t=1&overlay=1");
        assert_eq!(url_for("http://localhost:5173/#career"), "http://localhost:5173/?overlay=1#career");
    }
}
