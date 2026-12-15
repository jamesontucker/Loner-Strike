//! The Steam Deck (and other machines in Steam's Game Mode): what the app page needs to know
//! to fit it, and Steam's on-screen keyboard for text boxes.
//!
//! - GET  /api/app/deck            {deck, game_mode, keyboard}: a Valve handheld, running in
//!   Game Mode (gamescope), and whether a tapped text box opens Steam's keyboard
//! - POST /api/app/deck            {keyboard: bool}: that setting (on by default)
//! - POST /api/app/deck/keyboard   opens Steam's keyboard now (the app window only: the page
//!   asks for it when a text box is tapped; an agent has no use for it, mcp/routes.rs LEFT_OUT)
//!
//! Neither KDE (the Deck's Desktop Mode) nor Game Mode shows a keyboard for an app's own text
//! box by itself, and Steam + X is easy to miss, so the page asks Steam for it
//! (`steam -ifrunning steam://open/keyboard`, which a running Steam answers in both modes).

use crate::app_api::{edit_settings, load_settings};
use crate::i18n::Msg;
use crate::panel_api::from_panel;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

type Reply = (StatusCode, Json<Value>);

/// The board vendor and product a Steam Deck's firmware reports (LCD "Jupiter", OLED "Galileo").
pub fn is_deck_board(vendor: &str, product: &str) -> bool {
    vendor.trim() == "Valve" && matches!(product.trim(), "Jupiter" | "Galileo")
}

/// A Steam Deck: its firmware says so, or Steam does (it sets SteamDeck=1 for what it starts).
pub fn on_deck() -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    let read = |f: &str| std::fs::read_to_string(format!("/sys/devices/virtual/dmi/id/{f}")).unwrap_or_default();
    is_deck_board(&read("board_vendor"), &read("product_name")) || std::env::var("SteamDeck").is_ok_and(|v| v == "1")
}

/// Game Mode from the environment: the session's desktop is gamescope (SteamOS's Game Mode,
/// and the same session on other handhelds), or the app runs inside a gamescope.
pub fn is_game_mode(desktop: Option<&str>, gamescope_display: Option<&str>) -> bool {
    desktop.is_some_and(|d| d.split(':').any(|p| p.eq_ignore_ascii_case("gamescope"))) || gamescope_display.is_some_and(|d| !d.is_empty())
}

pub fn game_mode() -> bool {
    cfg!(target_os = "linux") && is_game_mode(std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref(), std::env::var("GAMESCOPE_WAYLAND_DISPLAY").ok().as_deref())
}

fn info() -> Value {
    let (deck, game_mode) = (on_deck(), game_mode());
    json!({"deck": deck, "game_mode": game_mode, "keyboard": !load_settings().deck_keyboard_off})
}

async fn api_deck() -> Json<Value> {
    Json(tokio::task::spawn_blocking(info).await.unwrap_or_else(|_| json!({"deck": false, "game_mode": false, "keyboard": true})))
}

#[derive(Deserialize)]
struct DeckReq {
    keyboard: bool,
}

async fn api_deck_set(headers: HeaderMap, Json(req): Json<DeckReq>) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    edit_settings(|s| s.deck_keyboard_off = !req.keyboard);
    (StatusCode::OK, Json(tokio::task::spawn_blocking(info).await.unwrap_or_default()))
}

/// Steam's on-screen keyboard, from the Steam that's running (none running: nothing starts).
#[cfg(target_os = "linux")]
fn open_keyboard() -> Result<(), String> {
    let mut cmd = std::process::Command::new("steam");
    cmd.args(["-ifrunning", "steam://open/keyboard"]);
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    cmd.spawn().map(crate::sys::reap).map_err(|e| e.to_string())
}

#[cfg(not(target_os = "linux"))]
fn open_keyboard() -> Result<(), String> {
    Err("not Linux".into())
}

async fn api_deck_keyboard(headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    match open_keyboard() {
        Ok(()) => (StatusCode::OK, Json(json!({"ok": true}))),
        Err(_) => (StatusCode::OK, Json(Msg::new("deck.couldntOpenTheKeyboard", "Couldn't open Steam's keyboard. Press Steam + X to open it.").error_json())),
    }
}

pub fn routes() -> Router<crate::server::Shared> {
    Router::new().route("/api/app/deck", get(api_deck).post(api_deck_set))
}

/// The app window only.
pub fn local_routes() -> Router<crate::server::Shared> {
    Router::new().route("/api/app/deck/keyboard", post(api_deck_keyboard))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_deck_is_told_by_its_board() {
        assert!(is_deck_board("Valve\n", "Jupiter\n"));
        assert!(is_deck_board("Valve", "Galileo"));
        // other Valve hardware, and other handhelds
        assert!(!is_deck_board("Valve", "Steam Machine"));
        assert!(!is_deck_board("LENOVO", "83E1"));
        assert!(!is_deck_board("", ""));
    }

    #[test]
    fn game_mode_is_gamescope() {
        assert!(is_game_mode(Some("gamescope"), None));
        assert!(is_game_mode(Some("KDE:gamescope"), None));
        assert!(is_game_mode(None, Some("gamescope-0")));
        // the Deck's Desktop Mode, and an ordinary desktop
        assert!(!is_game_mode(Some("KDE"), None));
        assert!(!is_game_mode(Some("ubuntu:GNOME"), Some("")));
        assert!(!is_game_mode(None, None));
    }
}
