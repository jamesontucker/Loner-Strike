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
//!   POST /api/app/overlay   {on?: bool}: opens or closes it (no "on": the other way round)

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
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

/// The game asking for it (say /overlay, or a key bound to ls_overlay), three times a second
pub fn watch(st: Shared) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(330));
        let Some(g) = st.local_game() else { continue };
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

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/app/overlay", post(api_overlay))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overlay_is_the_app_page_marked() {
        assert_eq!(url_for("http://127.0.0.1:27500/"), "http://127.0.0.1:27500/?overlay=1");
        assert_eq!(url_for("http://127.0.0.1:27500/?t=1"), "http://127.0.0.1:27500/?t=1&overlay=1");
        assert_eq!(url_for("http://localhost:5173/#career"), "http://localhost:5173/?overlay=1#career");
    }
}
