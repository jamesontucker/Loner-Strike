//! Tactics: plans a person makes for a map, that the bots carry out. One file per map in the game's
//! own maps folder, `maps/<map>.lsp` (tactics/format.rs; the brain's cs_bot_ls_plans.cpp reads it at
//! every round's start). No file: the bots play as they always did. The game writes to it too
//! (/savethrow), so a save reads it again first and keeps the throws that are there.

pub mod era;
pub mod format;

use super::{blocking, find_map, json_answer, Done, Fail};
use crate::server::Shared;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use format::{Book, Plan, Tactics};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

/// Where the game itself reads and writes it (its own maps folder comes first).
fn tactics_path(game: &crate::game::Game, name: &str) -> PathBuf {
    game.dir.join("maps").join(format!("{name}.lsp"))
}

/// The file to read: that one, else one that came with the map (next to its .bsp).
pub(crate) fn read_path(game: &crate::game::Game, name: &str) -> PathBuf {
    let own = tactics_path(game, name);
    if own.is_file() {
        return own;
    }
    super::mapinfo::locate(game, name).and_then(|m| m.sibling("lsp")).unwrap_or(own)
}

fn read_file(p: &std::path::Path) -> Done<(Tactics, Vec<String>, bool)> {
    match std::fs::metadata(p) {
        Err(_) => Ok((Tactics::default(), vec![], false)),
        Ok(md) if md.len() > format::MAX_FILE as u64 => Err(Fail::new(StatusCode::OK, "That map's tactics file is too big to read.")),
        Ok(_) => {
            let b = std::fs::read(p).map_err(|e| Fail::new(StatusCode::OK, format!("Couldn't read the tactics file ({e}).")))?;
            let (t, s) = format::parse(&String::from_utf8_lossy(&b)).map_err(|e| Fail::new(StatusCode::OK, e))?;
            Ok((t, s, true))
        }
    }
}

fn answer(p: &std::path::Path, t: &Tactics, skipped: Vec<String>, exists: bool) -> Value {
    json!({
        "file": p.to_string_lossy(), "exists": exists, "version": format::VERSION,
        "plans": t.plans, "books": t.books, "throws": t.throws, "skipped": skipped,
        "limits": { "plans": format::MAX_PLANS, "groups": format::MAX_GROUPS, "stops": format::MAX_STOPS, "finish": format::MAX_FINISH, "name": format::MAX_NAME },
        "templates": serde_json::from_str::<Value>(include_str!("tactics/templates.json")).unwrap_or_default(),
    })
}

/// What the page sends: the plans and playbooks as they should be, and saved throws to delete or
/// rename (by id).
#[derive(Deserialize)]
pub struct SaveBody {
    plans: Vec<Plan>,
    #[serde(default)]
    books: Vec<Book>,
    #[serde(default)]
    delete_throws: Vec<String>,
    #[serde(default)]
    rename_throws: std::collections::BTreeMap<String, String>,
}

/// Saves the page's plans over the file's, keeping the throws the game saved meanwhile.
pub fn save_to(read: &std::path::Path, to: &std::path::Path, b: SaveBody) -> Result<Tactics, String> {
    // (one that can't be read is never saved over)
    let (mut t, _, _) = read_file(read).map_err(|f| format!("The map's tactics file couldn't be read, so nothing was saved over it ({}).", f.msg))?;
    t.plans = b.plans;
    t.books = b.books;
    format::edit_throws(&mut t, &b.delete_throws, &b.rename_throws)?;
    if let Some(why) = format::problem(&t) {
        return Err(why);
    }
    let text = format::write(&t);
    if text.len() > format::MAX_FILE {
        return Err("That's more than a map's tactics file can hold.".into());
    }
    if t == Tactics::default() {
        if to.is_file() {
            std::fs::remove_file(to).map_err(|e| format!("Couldn't remove the tactics file ({e})."))?;
        }
        return Ok(t);
    }
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't make the maps folder ({e})."))?;
    }
    crate::sys::write_atomic(to, text.as_bytes()).map_err(|e| format!("Couldn't save the tactics ({e})."))?;
    Ok(t)
}

async fn api_open(State(st): State<Shared>, Path(name): Path<String>) -> Response {
    let r = match find_map(&st, &name) {
        Err(f) => Err(f),
        Ok((game, name)) => {
            blocking(move || {
                let p = read_path(&game, &name);
                let (t, s, exists) = read_file(&p)?;
                Ok(answer(&p, &t, s, exists))
            })
            .await
        }
    };
    json_answer(r)
}

async fn api_save(State(st): State<Shared>, Path(name): Path<String>, h: HeaderMap, body: axum::body::Bytes) -> Response {
    let r = match find_map(&st, &name) {
        _ if !crate::panel_api::from_panel(&h) => Err(Fail::new(StatusCode::FORBIDDEN, "Only Loner-Strike's own pages can change tactics.")),
        Err(f) => Err(f),
        Ok((game, name)) => {
            blocking(move || {
                let b: SaveBody = serde_json::from_slice(&body).map_err(|_| Fail::new(StatusCode::BAD_REQUEST, "Those plans couldn't be read."))?;
                let to = tactics_path(&game, &name);
                let t = save_to(&read_path(&game, &name), &to, b).map_err(|e| Fail::new(StatusCode::OK, e))?;
                let mut v = answer(&to, &t, vec![], to.is_file());
                v["saved"] = json!(true);
                Ok(v)
            })
            .await
        }
    };
    json_answer(r)
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/tools/tactics/:name", get(api_open)).route("/api/tools/tactics/:name/save", post(api_save))
}
