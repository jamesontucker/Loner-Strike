//! Tactics: plans a person makes for a map, that the bots carry out. One file per map in the game's
//! own maps folder, `maps/<map>.lsp` (tactics/format.rs; the brain's cs_bot_ls_plans.cpp reads it at
//! every round's start). No file: the bots play as they always did. The game writes to it too
//! (/savethrow), so a save reads it again first and keeps the throws that are there.

pub mod era;
pub mod format;
pub mod modebooks;

use super::{blocking, find_map, json_answer, Done, Fail};
use crate::server::Shared;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use format::{Book, Plan, Tactics};
use crate::i18n::Msg;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

pub(crate) const ONLY_PAGES: &str = "Only Loner-Strike's own pages can change tactics.";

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
    maps_own(game, name).unwrap_or(own)
}

/// A tactics file that came with the map (next to its .bsp, another folder than the game's own
/// maps folder): the bots read it when there's none of one's own.
fn maps_own(game: &crate::game::Game, name: &str) -> Option<PathBuf> {
    let own = tactics_path(game, name);
    super::mapinfo::locate(game, name).and_then(|m| m.sibling("lsp")).filter(|p| *p != own && p.is_file())
}

/// What a map's tactics file holds: its plans, the lines that were skipped, whether it's there, and
/// the version it was written as (a newer app's: kept when it's saved).
pub(super) struct Read {
    pub(super) t: Tactics,
    pub(super) skipped: Vec<String>,
    pub(super) exists: bool,
    pub(super) version: u32,
}

pub(super) fn read_file(p: &std::path::Path) -> Done<Read> {
    match std::fs::metadata(p) {
        Err(_) => Ok(Read { t: Tactics::default(), skipped: vec![], exists: false, version: format::VERSION }),
        Ok(md) if md.len() > format::MAX_FILE as u64 => Err(Fail::new(StatusCode::OK, Msg::new("tools.tactics.tooBigToRead", "That map's tactics file is too big to read.").en())),
        Ok(_) => {
            let b = std::fs::read(p).map_err(|e| Fail::new(StatusCode::OK, Msg::new("tools.tactics.couldntRead", "Couldn't read the tactics file ({{reason}}).").arg("reason", e).en()))?;
            let text = String::from_utf8_lossy(&b);
            let (t, skipped) = format::parse(&text).map_err(|e| Fail::new(StatusCode::OK, e))?;
            Ok(Read { t, skipped, exists: true, version: format::version_of(&text) })
        }
    }
}

fn answer(p: &std::path::Path, r: &Read) -> Value {
    let t = &r.t;
    json!({
        "file": p.to_string_lossy(), "exists": r.exists, "version": r.version.max(format::VERSION),
        // (made by a newer Loner-Strike: what this one doesn't know is kept, not shown)
        "newer": r.version > format::VERSION,
        "plans": t.plans, "books": t.books, "throws": t.throws, "skipped": r.skipped,
        "limits": { "plans": format::MAX_PLANS, "groups": format::MAX_GROUPS, "stops": format::MAX_STOPS, "finish": format::MAX_FINISH, "book": format::MAX_BOOK, "name": format::MAX_NAME },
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
/// `under`: a file the bots would read in its place if `to` were gone (the map's own).
pub fn save_to(read: &std::path::Path, to: &std::path::Path, under: bool, b: SaveBody) -> Result<Tactics, String> {
    // (one that can't be read is never saved over)
    let Read { mut t, version, .. } = read_file(read).map_err(|f| Msg::new("tools.tactics.unreadableNotSaved", "The map's tactics file couldn't be read, so nothing was saved over it ({{reason}}).").arg("reason", f.msg).en())?;
    t.plans = b.plans;
    t.books = b.books;
    format::edit_throws(&mut t, &b.delete_throws, &b.rename_throws)?;
    if let Some(why) = format::problem(&t) {
        return Err(why);
    }
    let text = format::write_as(&t, version);
    if text.len() > format::MAX_FILE {
        return Err(Msg::new("tools.tactics.tooBig", "That's more than a map's tactics file can hold.").en());
    }
    // the safety net (safety.rs): the plans as they were, to put back from Settings
    if to.is_file() {
        let name = to.file_name().unwrap_or_default().to_string_lossy();
        crate::safety::before("Tactics", &format!("Saved {name}"), to);
    }
    // (none left: no file, unless one that came with the map would be read in its place; then an empty one)
    if t == Tactics::default() && !under {
        if to.is_file() {
            if cfg!(windows) {
                crate::sys::make_writable(to);
            }
            std::fs::remove_file(to).map_err(|e| Msg::new("tools.tactics.couldntRemove", "Couldn't remove the tactics file ({{reason}}).").arg("reason", e).en())?;
        }
        return Ok(t);
    }
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Msg::new("tools.tactics.couldntMakeFolder", "Couldn't make the maps folder ({{reason}}).").arg("reason", e).en())?;
    }
    // (Windows: through rename_over, which waits out a moment's lock and a read-only file)
    crate::sys::write_atomic(to, text.as_bytes()).map_err(|e| Msg::new("tools.tactics.couldntSave", "Couldn't save the tactics ({{reason}}).").arg("reason", e).en())?;
    Ok(t)
}

async fn api_open(State(st): State<Shared>, Path(name): Path<String>) -> Response {
    let r = match find_map(&st, &name) {
        Err(f) => Err(f),
        Ok((game, name)) => {
            blocking(move || {
                let p = read_path(&game, &name);
                Ok(answer(&p, &read_file(&p)?))
            })
            .await
        }
    };
    json_answer(r)
}

async fn api_save(State(st): State<Shared>, Path(name): Path<String>, h: HeaderMap, body: axum::body::Bytes) -> Response {
    let r = match find_map(&st, &name) {
        _ if !crate::panel_api::from_panel(&h) => Err(Fail::new(StatusCode::FORBIDDEN, ONLY_PAGES)),
        Err(f) => Err(f),
        Ok((game, name)) => {
            blocking(move || {
                let b: SaveBody = serde_json::from_slice(&body).map_err(|_| Fail::new(StatusCode::BAD_REQUEST, Msg::new("tools.tactics.badBody", "Those plans couldn't be read.").en()))?;
                let to = tactics_path(&game, &name);
                save_to(&read_path(&game, &name), &to, maps_own(&game, &name).is_some(), b).map_err(|e| Fail::new(StatusCode::OK, e))?;
                // (as the file is now: what the bots read)
                let mut v = answer(&to, &read_file(&to)?);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn body(plans: Vec<Plan>) -> SaveBody {
        SaveBody { plans, books: vec![], delete_throws: vec![], rename_throws: Default::default() }
    }

    #[test]
    fn tactics_saves_read_back_and_keep_a_newer_files_version() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir(), "ls-tactics-save-").unwrap();
        let own = dir.join("maps").join("de_x.lsp");
        std::fs::create_dir_all(own.parent().unwrap()).unwrap();
        // a newer app's file, with a throw the game saved and lines this app doesn't know
        std::fs::write(&own, "lsp 2\nthrow id=4 kind=smoke at=1,2,3 land=4,5,6 name=Mid\nplan t sparkle=yes name=Old\nmood calm\ngroup 2\nstop 1 2 3\n").unwrap();
        let r = read_file(&own).unwrap();
        assert_eq!((r.version, r.exists, r.t.plans[0].lines.len()), (2, true, 1));
        let mut plans = r.t.plans.clone();
        plans[0].name = "Long split".into();
        save_to(&own, &own, false, body(plans.clone())).unwrap();
        let text = std::fs::read_to_string(&own).unwrap();
        assert!(text.starts_with("lsp 2\n") && text.contains("sparkle=yes") && text.contains("\nmood calm\n") && text.contains("name=Mid"), "{text}");
        let back = read_file(&own).unwrap();
        assert_eq!((back.t.plans, back.t.throws.len(), back.skipped.len()), (plans, 1, 0));
        // a file that can't be read is never saved over
        std::fs::write(&own, "not a tactics file\n").unwrap();
        assert!(save_to(&own, &own, false, body(vec![])).is_err());
        assert_eq!(std::fs::read_to_string(&own).unwrap(), "not a tactics file\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tactics_none_left_removes_the_file_unless_the_maps_own_would_be_read() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir(), "ls-tactics-empty-").unwrap();
        let own = dir.join("maps").join("de_x.lsp");
        let theirs = dir.join("downloads").join("de_x.lsp");
        for p in [&own, &theirs] {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "lsp 1\nplan t name=A\ngroup 1\nstop 1 2 3\n").unwrap();
        }
        // read from the map's own copy, saved with no plans: an empty file of one's own, so the bots read none
        std::fs::remove_file(&own).unwrap();
        save_to(&theirs, &own, true, body(vec![])).unwrap();
        assert!(own.is_file() && read_file(&own).unwrap().t.plans.is_empty());
        // and again, now from that empty one: it stays
        save_to(&own, &own, true, body(vec![])).unwrap();
        assert!(own.is_file());
        // one's own only: it goes
        std::fs::remove_file(&theirs).unwrap();
        save_to(&own, &own, false, body(vec![])).unwrap();
        assert!(!own.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
