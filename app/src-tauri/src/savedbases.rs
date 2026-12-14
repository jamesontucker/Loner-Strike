//! Base Builder bases saved in Play, on your own hosted servers (2.0, "Bring my saved bases").
//!
//! In Play you save a base (/savebase, /bases): gm_botbuild writes it to your game's
//! `data/gamemodes/bases/<map>.txt` and the bots rebuild it. Players expect that base on their own
//! server too, so each hosted server gets a copy of those files in its
//! `data/gamemodes/bases_play/<map>.txt`, which gm_botbuild loads after the server's own saved
//! bases (and before the ones Loner-Strike ships) and never writes: they're changed in Play.
//! The copy is a mirror: a base deleted in Play goes from the server too. The server's own
//! `bases/` (what its players saved there) is never touched, nor anything else in its data folder
//! (Base Builder's accounts in data/sqlite3, their hashed passwords included, stay as they are).
//!
//! When: a server on this computer before each start (and when the choice is turned on); one on
//! another machine in its copy here before every sync (so it goes up with the next upload, and the
//! files that go are removed there), at creation, and after an update (which syncs). On by default;
//! the server's Base Builder settings have the switch ("Bring my saved bases"), kept as a file in
//! the server's folder beside the game (never uploaded).
//!
//! Routes: `GET /api/basebuilder/play-bases?server=<id>` (`{ok, on, count, maps: [{map, bases}]}`),
//! `POST /api/basebuilder/play-bases` `{server, on}` (MCP: a change).

use crate::server::Shared;
use crate::servers::Entry;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Where gm_botbuild keeps a game's own saved bases (in the game folder)
pub const BASES: &str = "addons/amxmodx/data/gamemodes/bases";
/// Where a hosted server keeps the copy from Play (in its game folder)
pub const PLAY_BASES: &str = "addons/amxmodx/data/gamemodes/bases_play";
/// In the server's folder (beside the game): the host turned "Bring my saved bases" off
const OFF_FILE: &str = ".no-play-bases";
/// A saved bases file is small text (64 blocks a base, 16 bases a map); anything bigger isn't one
const MAX_FILE: u64 = 1 << 20;

static LOCK: Mutex<()> = Mutex::new(());

/// The names of the bases in a saved bases file (`lsbase 1`, then `base <name>` ... `end`); None
/// when it isn't one gm_botbuild reads
pub fn base_names(text: &str) -> Option<Vec<String>> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//"));
    if lines.next()? != "lsbase 1" {
        return None;
    }
    Some(lines.filter_map(|l| l.strip_prefix("base").filter(|r| r.is_empty() || r.starts_with(' ')).map(|r| r.trim().to_string())).collect())
}

/// A map's file name as gm_botbuild writes it: `<map>.txt`, a plain map name
fn map_file(name: &str) -> Option<&str> {
    let map = name.strip_suffix(".txt")?;
    (!map.is_empty() && map.len() <= 63 && map.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c)) && !map.starts_with('.')).then_some(map)
}

/// The saved bases files in a folder: map -> text (files that aren't one are left out)
fn read_dir(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for f in rd.flatten() {
        let name = f.file_name().to_string_lossy().to_string();
        let Some(map) = map_file(&name) else { continue };
        if f.metadata().map(|m| !m.is_file() || m.len() > MAX_FILE).unwrap_or(true) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(f.path()) else { continue };
        if base_names(&text).is_some_and(|n| !n.is_empty()) {
            out.insert(map.to_lowercase(), text);
        }
    }
    out
}

/// Makes `to` (a server's bases_play) hold exactly Play's saved bases from `from` (a game's
/// bases): new and changed files written, files no longer in Play removed. (written, removed)
pub fn mirror(from: &Path, to: &Path) -> Result<(usize, usize), String> {
    mirror_files(&read_dir(from), to)
}

/// Takes every copy out of a server's bases_play (the choice turned off): how many went
pub fn unmirror(to: &Path) -> Result<usize, String> {
    mirror_files(&BTreeMap::new(), to).map(|(_, removed)| removed)
}

fn mirror_files(play: &BTreeMap<String, String>, to: &Path) -> Result<(usize, usize), String> {
    let mut written = 0;
    if !play.is_empty() {
        std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    }
    for (map, text) in play {
        let p = to.join(format!("{map}.txt"));
        if std::fs::read_to_string(&p).ok().as_deref() == Some(text.as_str()) {
            continue;
        }
        crate::sys::write_atomic(&p, text.as_bytes()).map_err(|e| e.to_string())?;
        written += 1;
    }
    let mut removed = 0;
    if let Ok(rd) = std::fs::read_dir(to) {
        for f in rd.flatten() {
            let name = f.file_name().to_string_lossy().to_string();
            // (only map files this mirror could have written: anything else there stays)
            let Some(map) = map_file(&name) else { continue };
            if !play.contains_key(&map.to_lowercase()) && f.path().is_file() {
                std::fs::remove_file(f.path()).map_err(|e| e.to_string())?;
                removed += 1;
            }
        }
    }
    Ok((written, removed))
}

/// Whether a server brings your saved bases (on unless the host turned it off)
pub fn is_on(e: &Entry) -> bool {
    !e.dir.join(OFF_FILE).exists()
}

/// Your own game folder for the server's game (cstrike or czero), where Play saves bases. The game
/// the app was set up with (never a search of the drives: this runs with every sync)
fn play_game(game: &str) -> Option<PathBuf> {
    crate::app_api::load_settings().game_hl.map(PathBuf::from).map(|hl| hl.join(game)).filter(|d| d.is_dir())
}

/// The server's game folder here (for one on another machine, the copy that's uploaded)
fn server_game(e: &Entry) -> PathBuf {
    e.dir.join(&e.game)
}

/// Brings Play's saved bases to the server (its folder here) when it's on: (written, removed).
/// Off: nothing (what's there was taken out when it was turned off).
pub fn carry(e: &Entry) -> Result<(usize, usize), String> {
    if !is_on(e) {
        return Ok((0, 0));
    }
    let Some(play) = play_game(&e.game) else { return Ok((0, 0)) };
    let to = server_game(e);
    // (never the player's own game: a server is a folder of its own)
    if to == play || !to.is_dir() {
        return Ok((0, 0));
    }
    let _l = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    mirror(&play.join(BASES), &to.join(PLAY_BASES))
}

/// carry, with a problem only noted (a start or a sync never fails over it)
pub fn carry_quietly(e: &Entry) {
    if let Err(why) = carry(e) {
        crate::diagnostics::log_error(&format!("saved bases for {}", e.name), &why);
    }
}

/// Turns "Bring my saved bases" on (and brings them now) or off (and takes the copies out)
pub fn set_on(e: &Entry, on: bool) -> Result<(), String> {
    let off = e.dir.join(OFF_FILE);
    if on {
        if off.exists() {
            std::fs::remove_file(&off).map_err(|x| x.to_string())?;
        }
        carry(e)?;
    } else {
        std::fs::write(&off, "Base Builder: the bases saved in Play aren't brought to this server (the server's Base Builder settings)\n").map_err(|x| x.to_string())?;
        let _l = LOCK.lock().unwrap_or_else(|p| p.into_inner());
        unmirror(&server_game(e).join(PLAY_BASES))?;
    }
    // (on another machine: up now, and the files that went are removed there)
    if e.remote.is_some() {
        crate::servers::sync_settings(&e.id);
    }
    Ok(())
}

/// Maps and base names in a folder, for the page
fn listing(dir: &Path) -> (usize, Vec<Value>) {
    let files = read_dir(dir);
    let maps: Vec<Value> = files.iter().map(|(m, t)| json!({"map": m, "bases": base_names(t).unwrap_or_default()})).collect();
    let count = files.values().map(|t| base_names(t).map(|n| n.len()).unwrap_or(0)).sum();
    (count, maps)
}

#[derive(Deserialize)]
struct Which {
    server: String,
}

type Reply = (StatusCode, Json<Value>);

fn no_server() -> Reply {
    (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("savedbases.noServer", "That server isn't there anymore.").en()})))
}

async fn api_get(Query(q): Query<Which>) -> Reply {
    let Some(e) = crate::servers::get(&q.server).filter(|e| e.ready) else { return no_server() };
    let v = tokio::task::spawn_blocking(move || {
        let (count, maps) = play_game(&e.game).map(|g| listing(&g.join(BASES))).unwrap_or_default();
        let (there, _) = listing(&server_game(&e).join(PLAY_BASES));
        json!({"ok": true, "on": is_on(&e), "count": count, "maps": maps, "onServer": there})
    })
    .await
    .unwrap_or_else(|_| json!({"ok": false, "error": "failed"}));
    (StatusCode::OK, Json(v))
}

#[derive(Deserialize)]
struct SetReq {
    /// the hosted server's id
    server: String,
    /// bring the bases you saved in Play to it (and keep them in step), or not
    on: bool,
}

async fn api_set(State(_st): State<Shared>, headers: HeaderMap, Json(req): Json<SetReq>) -> Reply {
    if !crate::panel_api::from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(e) = crate::servers::get(&req.server).filter(|e| e.ready) else { return no_server() };
    let v = tokio::task::spawn_blocking(move || match set_on(&e, req.on) {
        Ok(()) => {
            let (there, _) = listing(&server_game(&e).join(PLAY_BASES));
            json!({"ok": true, "on": req.on, "onServer": there})
        }
        Err(why) => json!({"ok": false, "error": crate::i18n::Msg::new("savedbases.couldntWhy", "Couldn't change it ({{reason}}).").arg("reason", &why).en()}),
    })
    .await
    .unwrap_or_else(|_| json!({"ok": false, "error": "failed"}));
    (StatusCode::OK, Json(v))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/basebuilder/play-bases", get(api_get).post(api_set))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUST: &str = "lsbase 1\nbase Corner\nin 1 2 3\nblock 5 5 0 0 0 10 10 10\nend\nbase Tunnel\nin 4 5 6\nend\n";

    #[test]
    fn reads_the_base_names() {
        assert_eq!(base_names(DUST).unwrap(), ["Corner", "Tunnel"]);
        assert!(base_names("base x\nend\n").is_none(), "no header");
        assert_eq!(base_names("lsbase 1\n// a note\nbase\nend\n").unwrap(), [""]);
        assert_eq!(map_file("bb_dust.txt"), Some("bb_dust"));
        for bad in ["old.txt.bak", ".txt", "../x.txt", "a b.txt", "x.part", ".hidden.txt"] {
            assert!(map_file(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn mirrors_play_and_leaves_the_rest() {
        let root = std::env::temp_dir().join(format!("ls-savedbases-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (play, srv) = (root.join("play"), root.join("srv"));
        std::fs::create_dir_all(&play).unwrap();
        std::fs::write(play.join("bb_dust.txt"), DUST).unwrap();
        std::fs::write(play.join("bb_castle.txt"), "lsbase 1\nbase Keep\nend\n").unwrap();
        // (not a bases file, a half-written one, an empty one: never copied)
        std::fs::write(play.join("notes.txt"), "hello").unwrap();
        std::fs::write(play.join("bb_dust.part"), DUST).unwrap();
        std::fs::write(play.join("bb_empty.txt"), "lsbase 1\n").unwrap();
        assert_eq!(mirror(&play, &srv).unwrap(), (2, 0));
        assert_eq!(std::fs::read_to_string(srv.join("bb_dust.txt")).unwrap(), DUST);
        assert!(!srv.join("notes.txt").exists() && !srv.join("bb_empty.txt").exists());
        // the same again: nothing written
        assert_eq!(mirror(&play, &srv).unwrap(), (0, 0));
        // a base changed in Play, a map's bases deleted there: the copy follows; a file of the
        // server's own kind left there by hand that isn't a map file stays
        std::fs::write(play.join("bb_dust.txt"), "lsbase 1\nbase Corner\nend\n").unwrap();
        std::fs::remove_file(play.join("bb_castle.txt")).unwrap();
        std::fs::write(srv.join("readme"), "x").unwrap();
        assert_eq!(mirror(&play, &srv).unwrap(), (1, 1));
        assert!(!srv.join("bb_castle.txt").exists() && srv.join("readme").exists());
        // turned off: the copies go
        assert_eq!(unmirror(&srv).unwrap(), 1);
        assert!(!srv.join("bb_dust.txt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
