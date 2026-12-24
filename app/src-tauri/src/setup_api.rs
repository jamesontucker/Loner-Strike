//! The setup wizard's API: find games, install Loner-Strike and its modes, undo it.
//!
//!   GET  /api/setup/scan       installs found, what's on them, the catalog
//!   POST /api/setup/install    { hl, games, components, repair? } -> { job }
//!   POST /api/setup/uninstall  { hl, games, components? }         -> { job }
//!   GET  /api/setup/job        the current (or last) job's progress
//!
//! POSTs need the X-Panel: 1 header, like the rest of the panel API.

use crate::gamebanana::MapStore;
use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::setup;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn reply(code: StatusCode, v: Value) -> Response {
    (code, [(header::CACHE_CONTROL, "no-store")], Json(v)).into_response()
}

fn bad(msg: impl Into<String>) -> Response {
    reply(StatusCode::BAD_REQUEST, json!({"ok": false, "error": msg.into()}))
}

/// Loner-Strike's mod files: the app's bundled resources, or the repo in dev.
pub fn resources_for(st: &Shared) -> Result<PathBuf, String> {
    resources(st)
}

fn resources(st: &Shared) -> Result<PathBuf, String> {
    use tauri::path::BaseDirectory;
    use tauri::Manager;
    let bundled = st
        .app
        .get()
        .and_then(|app| app.path().resolve("catalog", BaseDirectory::Resource).ok())
        .and_then(|p| p.parent().map(Path::to_path_buf));
    setup::resource_root(bundled)
}

/// The map store for an install: the panel's own when it's the same game folder,
/// so its map list refreshes too.
/// `target` is read before spawn_blocking: the request's X-Target isn't visible there.
/// A dedicated server's folder gets the server store: its own record and its own game folder,
/// never the player's game record (an update that removes a map must not touch the game's).
fn store_for(target: Option<Arc<crate::game::Game>>, hl: &Path, game: &str, dedicated: bool) -> Arc<MapStore> {
    if let Some(g) = target.filter(|g| g.hl == hl) {
        return g.store.clone();
    }
    if dedicated {
        return Arc::new(MapStore::new_server(hl, &hl.join(game), &crate::sys::app_dir(), Arc::new(Mutex::new(None))));
    }
    Arc::new(MapStore::new(hl, &hl.join(game), &crate::sys::app_dir(), Arc::new(Mutex::new(None))))
}

fn body(body: &Bytes) -> Result<Value, Response> {
    if body.len() > 64 * 1024 {
        return Err(bad("request too big"));
    }
    match serde_json::from_slice::<Value>(body) {
        Ok(v @ Value::Object(_)) => Ok(v),
        _ => Err(bad("expected a JSON object")),
    }
}

fn list(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect()
}

/// Only installs we found ourselves can be changed (never an arbitrary folder).
fn find_install(hl: &str) -> Result<crate::steam::Install, String> {
    crate::steam::find_installs()
        .into_iter()
        .find(|i| i.hl == Path::new(hl))
        .or_else(|| crate::servers::find_install(Path::new(hl)))
        .ok_or_else(|| crate::i18n::Msg::new("setupApi.thatGameFolderWasntFound", "That game folder wasn't found any more. Scan again.").en().into())
}

async fn scan(State(st): State<Shared>) -> Response {
    let res = match resources(&st) {
        Ok(r) => r,
        Err(e) => return reply(StatusCode::INTERNAL_SERVER_ERROR, json!({"ok": false, "error": e})),
    };
    match tokio::task::spawn_blocking(move || {
        // (the app started with no game, and one's here now: Look again on "No game found", or
        // a game installed since: it's the app's game from now on, with no restart: B3)
        if st.local_game().is_none() {
            crate::servers::refresh_local(&st);
        }
        setup::scan(&res)
    })
    .await
    {
        Ok(v) => reply(StatusCode::OK, v),
        Err(_) => reply(StatusCode::INTERNAL_SERVER_ERROR, json!({"ok": false, "error": crate::i18n::Msg::new("setupApi.couldntLookForTheGame", "Couldn't look for the game.").en()})),
    }
}

/// Whether the game is open (setup asks people to close it first).
async fn running() -> Response {
    let r = tokio::task::spawn_blocking(crate::sys::game_running).await.unwrap_or(false);
    reply(StatusCode::OK, json!({"running": r}))
}

const CLOSE_GAME: &str = "Counter-Strike is open. Close it, then try again: setup can't change the game's files while it's running.";
/// CLOSE_GAME as templates the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const CLOSE_GAME_TEXTS: [crate::i18n::Msg; 1] = [
    crate::i18n::Msg::new("setupApi.closeGame", "Counter-Strike is open. Close it, then try again: setup can't change the game's files while it's running."),
];

async fn job() -> Response {
    reply(StatusCode::OK, serde_json::to_value(setup::current()).unwrap_or(Value::Null))
}

async fn install(State(st): State<Shared>, headers: HeaderMap, raw: Bytes) -> Response {
    if !from_panel(&headers) {
        return reply(StatusCode::FORBIDDEN, json!({"error": "forbidden"}));
    }
    let req = match body(&raw) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let st2 = st.clone();
    let target = st.game();
    let r = tokio::task::spawn_blocking(move || -> Result<String, String> {
        let res = resources(&st2)?;
        let install = find_install(req["hl"].as_str().unwrap_or(""))?;
        if !install.dedicated && crate::sys::game_running() {
            return Err(CLOSE_GAME.into());
        }
        // a server on this computer that's running has its files open (Windows won't
        // let them be replaced, and a server shouldn't change under its players anyway)
        if install.dedicated && crate::servers::running_at(&install.hl) {
            return Err(crate::i18n::Msg::new("setupApi.stopServerFirstTry", "Stop the server first, then try again.").en().into());
        }
        // an update of this server that didn't finish is settled first; one going now is waited for
        if let Some(e) = crate::servers::load().into_iter().find(|e| install.dedicated && crate::steam::same_dir(&e.dir, &install.hl)) {
            if updating(&e.id).is_some() {
                return Err(crate::servers::UPDATING_BUSY.en());
            }
            settle(&e)?;
            crate::updateswap::finish(&e.dir);
        }
        let plan = setup::plan_install(install, &list(&req["games"]), &list(&req["components"]), &res, req["repair"].as_bool() == Some(true))?;
        // the room it needs where the game is, before anything changes (2.0 onboarding)
        crate::features::setup_space(&plan.install.hl, plan.need_bytes())?;
        let held = held_server(&plan, &res);
        let store = store_for(target, &plan.install.hl, &plan.games[0], plan.install.dedicated);
        match held {
            Some(e) => crate::servers::hold_engine_update_for(&e, || setup::start_install(plan, res, Some(store))),
            None => setup::start_install(plan, res, Some(store)),
        }
    })
    .await;
    started(r)
}

/// The setup done screen's "Use Loner-Strike's" (QA4-CORE F4): {hl, game}.
async fn use_our_brain(State(st): State<Shared>, headers: HeaderMap, raw: Bytes) -> Response {
    if !from_panel(&headers) {
        return reply(StatusCode::FORBIDDEN, json!({"error": "forbidden"}));
    }
    let req = match body(&raw) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let r = tokio::task::spawn_blocking(move || -> Result<String, String> {
        let res = resources(&st)?;
        let install = find_install(req["hl"].as_str().unwrap_or(""))?;
        if !install.dedicated && crate::sys::game_running() {
            return Err(CLOSE_GAME.into());
        }
        if install.dedicated && crate::servers::running_at(&install.hl) {
            return Err(crate::i18n::Msg::new("setupApi.stopServerFirstTry", "Stop the server first, then try again.").en().into());
        }
        setup::use_our_brain(&install, &res, req["game"].as_str().unwrap_or(""))
    })
    .await;
    match r {
        Ok(Ok(msg)) => reply(StatusCode::OK, json!({"ok": true, "message": msg})),
        Ok(Err(e)) => reply(StatusCode::OK, json!({"ok": false, "error": e})),
        Err(_) => reply(StatusCode::OK, json!({"ok": false, "error": crate::i18n::Msg::new("setupApi.somethingWentWrongTryAgain", "Something went wrong. Try again.").en()})),
    }
}

/// CS 1.6's bot files back to Loner-Strike's own in place of a bot pack's (the Play and Mods
/// warning's button; setup::use_our_bot_files). The player's game only: a server keeps its own.
async fn use_our_bot_files(State(st): State<Shared>, headers: HeaderMap, raw: Bytes) -> Response {
    if !from_panel(&headers) {
        return reply(StatusCode::FORBIDDEN, json!({"error": "forbidden"}));
    }
    let req = match body(&raw) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let r = tokio::task::spawn_blocking(move || -> Result<String, String> {
        let res = resources(&st)?;
        let install = find_install(req["hl"].as_str().unwrap_or(""))?;
        if install.dedicated {
            return Err(crate::i18n::Msg::new("setupApi.botFilesOwnGameOnly", "That's for the game on this computer, not a server.").en());
        }
        if crate::sys::game_running() {
            return Err(CLOSE_GAME.into());
        }
        setup::use_our_bot_files(&install, &res, req["game"].as_str().unwrap_or(""))
    })
    .await;
    match r {
        Ok(Ok(msg)) => reply(StatusCode::OK, json!({"ok": true, "message": msg})),
        Ok(Err(e)) => reply(StatusCode::OK, json!({"ok": false, "error": e})),
        Err(_) => reply(StatusCode::OK, json!({"ok": false, "error": crate::i18n::Msg::new("setupApi.somethingWentWrongTryAgain", "Something went wrong. Try again.").en()})),
    }
}

/// The host's owner rights put back in the player's own game (game::put_back_owner): the app
/// window only (this is a local route; helpers and the phone never reach it), and never from a GET.
async fn owner_rights(State(_st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, raw: Bytes) -> Response {
    if !from_panel(&headers) || on.is_none() {
        return reply(StatusCode::FORBIDDEN, json!({"error": "forbidden"}));
    }
    let req = match body(&raw) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let r = tokio::task::spawn_blocking(move || -> Result<String, String> {
        let install = find_install(req["hl"].as_str().unwrap_or(""))?;
        if install.dedicated {
            return Err(crate::i18n::Msg::new("setupApi.botFilesOwnGameOnly", "That's for the game on this computer, not a server.").en());
        }
        let game = req["game"].as_str().unwrap_or("");
        if !["cstrike", "czero"].contains(&game) || !install.hl.join(game).join("addons/amxmodx/configs").is_dir() {
            return Err(crate::i18n::Msg::new("setup.botFilesNotSetUp", "Loner-Strike isn't set up in this game yet.").en());
        }
        let fixed = crate::game::put_back_owner(&install.hl.join(game))?;
        Ok(if fixed.is_empty() { crate::i18n::Msg::new("game.ownerFine", "Nothing was missing: users.ini has its owner line and plugins.ini loads the admin plugin.").en() } else { fixed.join(" ") })
    })
    .await;
    match r {
        Ok(Ok(msg)) => reply(StatusCode::OK, json!({"ok": true, "message": msg})),
        Ok(Err(e)) => reply(StatusCode::OK, json!({"ok": false, "error": e})),
        Err(_) => reply(StatusCode::OK, json!({"ok": false, "error": crate::i18n::Msg::new("setupApi.somethingWentWrongTryAgain", "Something went wrong. Try again.").en()})),
    }
}

/// A server's copy here getting a new bot brain from setup itself (the Files bar's update):
/// its engine side (on a Linux machine, the machine) only follows with the server's own update
/// (update_server), so it's marked as waiting for that (servers::hold_engine_update_for): the
/// server to mark, if there's one.
fn held_server(plan: &setup::InstallPlan, res: &Path) -> Option<crate::servers::Entry> {
    if !plan.install.dedicated {
        return None;
    }
    let e = crate::servers::load().into_iter().find(|e| e.ready && e.dir == plan.install.hl && plan.games.contains(&e.game))?;
    let rec = setup::record::Record::open(&e.dir.join(&e.game));
    (rec.installed("foundation") && setup::outdated(res, &rec).iter().any(|c| c == "foundation")).then_some(e)
}

async fn uninstall(State(st): State<Shared>, headers: HeaderMap, raw: Bytes) -> Response {
    if !from_panel(&headers) {
        return reply(StatusCode::FORBIDDEN, json!({"error": "forbidden"}));
    }
    let req = match body(&raw) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let st2 = st.clone();
    let target = st.game();
    let r = tokio::task::spawn_blocking(move || -> Result<String, String> {
        let res = resources(&st2)?;
        let install = find_install(req["hl"].as_str().unwrap_or(""))?;
        if !install.dedicated && crate::sys::game_running() {
            return Err(CLOSE_GAME.into());
        }
        // a server on this computer that's running has its files open (Windows won't
        // let them be replaced, and a server shouldn't change under its players anyway)
        if install.dedicated && crate::servers::running_at(&install.hl) {
            return Err(crate::i18n::Msg::new("setupApi.stopServerFirstTry", "Stop the server first, then try again.").en().into());
        }
        let comps = req.get("components").filter(|c| c.is_array()).map(list);
        let plan = setup::plan_uninstall(install, &list(&req["games"]), comps, &res)?;
        let store = store_for(target, &plan.install.hl, &plan.games[0], plan.install.dedicated);
        setup::start_uninstall(plan, res, Some(store))
    })
    .await;
    started(r)
}

fn started(r: Result<Result<String, String>, tokio::task::JoinError>) -> Response {
    match r {
        Ok(Ok(id)) => reply(StatusCode::OK, json!({"ok": true, "job": id})),
        Ok(Err(e)) if e.starts_with("Setup is already") => reply(StatusCode::CONFLICT, json!({"ok": false, "error": e})),
        Ok(Err(e)) => bad(e),
        Err(_) => reply(StatusCode::INTERNAL_SERVER_ERROR, json!({"ok": false, "error": crate::i18n::Msg::new("setupApi.setupCouldntStart", "Setup couldn't start.").en()})),
    }
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/setup/scan", get(scan))
        .route("/api/setup/job", get(job))
        .route("/api/setup/running", get(running))
        .route("/api/setup/unfinished", get(unfinished))
}

/// A setup of the player's game that didn't finish last time (setup::unfinished): {unfinished:
/// {hl, games, components, started} | null}.
async fn unfinished() -> Response {
    let v = tokio::task::spawn_blocking(setup::unfinished).await.ok().flatten();
    reply(StatusCode::OK, json!({"unfinished": v}))
}

/// Not now: the note goes, and isn't said again (Mods' Repair is there any time).
async fn unfinished_dismiss(headers: HeaderMap) -> Response {
    if !from_panel(&headers) {
        return reply(StatusCode::FORBIDDEN, json!({"error": "forbidden"}));
    }
    let _ = tokio::task::spawn_blocking(setup::clear_unfinished).await;
    reply(StatusCode::OK, json!({"ok": true}))
}

/// The app window only: installing and removing change the game's files, so a phone
/// can watch (scan, job) but not start them.
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/setup/install", post(install))
        .route("/api/setup/use-our-brain", post(use_our_brain))
        .route("/api/setup/use-our-bot-files", post(use_our_bot_files))
        .route("/api/setup/owner-rights", post(owner_rights))
        .route("/api/setup/uninstall", post(uninstall))
        .route("/api/setup/unfinished/dismiss", post(unfinished_dismiss))
}

#[cfg(test)]
mod tests {
    use crate::server::{self, AppState, Listener};
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use serde_json::{json, Value};
    use std::sync::{Arc, Mutex, OnceLock, RwLock};
    use tower::ServiceExt;

    const HOST: &str = "127.0.0.1:8027";

    fn state() -> server::Shared {
        Arc::new(AppState {
            current: RwLock::new(None),
            hosts: RwLock::new(vec![HOST.into()]),
            lan_hosts: RwLock::new(vec![]),
            token: RwLock::new("testtoken0123456789".into()),
            app: OnceLock::new(),
            phone: Mutex::new(crate::app_api::Phone::default()),
        })
    }

    async fn call(st: &server::Shared, method: &str, uri: &str, body: Option<Value>, panel: bool) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(uri).header("host", HOST);
        if panel {
            req = req.header("x-panel", "1");
        }
        if body.is_some() {
            req = req.header("content-type", "application/json");
        }
        let req = req.body(body.map(|b| Body::from(b.to_string())).unwrap_or_else(Body::empty)).unwrap();
        let res = server::router(st.clone(), Listener::Local).oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), 1 << 24).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    /// Every per-server route reaches its handler (not the page fallback).
    #[tokio::test]
    async fn server_routes_match() {
        let st = state();
        let (_, v) = call(&st, "POST", "/api/servers/no-such-server/bogus", Some(json!({})), true).await;
        assert_eq!(v["error"], "Unknown action.");
        let (_, v) = call(&st, "GET", "/api/servers/no-such-server/console", None, false).await;
        assert!(v["lines"].is_array());
        let (_, v) = call(&st, "POST", "/api/servers/no-such-server", Some(json!({})), true).await;
        assert!(v["error"].is_string());
        let (_, v) = call(&st, "POST", "/api/servers/no-such-server/console/send", Some(json!({"command": "status"})), true).await;
        assert!(v["error"].is_string());
        let (_, v) = call(&st, "GET", "/api/welcome", None, false).await;
        assert!(v.is_object());
        // a request for a server that doesn't exist never falls back to your game
        let req = axum::http::Request::builder().uri("/api/state").header("host", HOST).header("x-target", "no-such-server").body(Body::empty()).unwrap();
        let res = server::router(st.clone(), Listener::Local).oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
        let req = axum::http::Request::builder().uri("/api/state").header("host", HOST).header("x-target", "../etc").body(Body::empty()).unwrap();
        let res = server::router(st.clone(), Listener::Local).oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn scan_job_and_guards() {
        // (not while a test holds setup's one job slot: the job looked at below is idle)
        let _turn = crate::setup::SLOT_TEST.lock().unwrap_or_else(|e| e.into_inner());
        let st = state();
        let (code, v) = call(&st, "GET", "/api/setup/scan", None, false).await;
        assert_eq!(code, StatusCode::OK);
        assert!(v["installs"].is_array() && v["native_mac"].is_boolean());
        for i in v["installs"].as_array().unwrap() {
            let ids: Vec<&str> = i["games"].as_array().unwrap().iter().filter_map(|g| g["id"].as_str()).collect();
            assert!(ids != ["czero", "cstrike"], "CS 1.6 comes first");
            for g in i["games"].as_array().unwrap() {
                assert!(g["installed"].is_boolean() && g["foreign"].is_boolean() && g["components"].is_array());
            }
        }
        let pb = v["catalog"].as_array().unwrap().iter().find(|c| c["id"] == "mode-paintball").unwrap();
        assert_eq!(pb["kind"], "mode");
        assert_eq!(pb["games"], json!(["cstrike", "czero"]));
        assert_eq!(pb["modes"], json!(["paintball"]));

        let (code, v) = call(&st, "GET", "/api/setup/job", None, false).await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(v["state"], "idle");
        assert!(v["steps"].is_array() && v["failed_compiles"].is_array());

        let body = json!({"hl": "/nowhere/Half-Life", "games": ["czero"], "components": []});
        let (code, _) = call(&st, "POST", "/api/setup/install", Some(body.clone()), false).await;
        assert_eq!(code, StatusCode::FORBIDDEN);
        let (code, v) = call(&st, "POST", "/api/setup/install", Some(body.clone()), true).await;
        assert_eq!(code, StatusCode::BAD_REQUEST);
        assert!(v["error"].as_str().unwrap().contains("wasn't found"));
        let (code, _) = call(&st, "POST", "/api/setup/uninstall", Some(body.clone()), false).await;
        assert_eq!(code, StatusCode::FORBIDDEN);
        let (code, _) = call(&st, "POST", "/api/setup/uninstall", Some(body), true).await;
        assert_eq!(code, StatusCode::BAD_REQUEST);
        let (code, _) = call(&st, "POST", "/api/setup/install", Some(json!([1])), true).await;
        assert_eq!(code, StatusCode::BAD_REQUEST);
    }

    /// One update's steps, as they happened. `wishes`: what's pressed while it goes in
    fn steps(running: bool, wishes: &[bool], held: bool, fails: bool) -> (Result<(), String>, Vec<&'static str>) {
        steps_starting(running, wishes, held, fails, true)
    }

    fn steps_starting(running: bool, wishes: &[bool], held: bool, fails: bool, starts: bool) -> (Result<(), String>, Vec<&'static str>) {
        let log = std::cell::RefCell::new(Vec::new());
        let run = std::cell::Cell::new(running);
        let say = |w: &'static str| log.borrow_mut().push(w);
        let ok = |w: &'static str| -> Result<(), String> {
            say(w);
            Ok(())
        };
        let r = super::update_steps(
            running,
            &|| run.get(),
            &super::UpdateSteps {
                note: &|| ok("note"),
                stop: &|| ok("stop"),
                free: &|| if held { Err("metamod.dll is in use".into()) } else { ok("free") },
                put_in: &|| {
                    wishes.iter().for_each(|w| run.set(*w));
                    if fails { Err("couldn't change metamod.dll".into()) } else { ok("put in") }
                },
                start: &|| if starts { ok("start") } else { Err("its port is in use".into()) },
                done: &|| say("done"),
            },
        );
        (r, log.into_inner())
    }

    /// A Linux server's machine part, as it happened: the mark there ok or not, the part ok or not,
    /// the final step ok or not, and the send-back Some(whole) or None (the machine doesn't answer)
    fn machine(hold_ok: bool, part_ok: bool, final_ok: bool, back: Option<bool>) -> (Result<(), String>, Vec<&'static str>) {
        let log = std::cell::RefCell::new(Vec::new());
        let say = |w: &'static str| log.borrow_mut().push(w);
        let r = super::machine_with_send_back(&super::MachineSteps {
            begin_here: &|| {
                say("note here");
                Ok(())
            },
            hold: &|| {
                say("mark there");
                if hold_ok { Ok(()) } else { Err("no answer".into()) }
            },
            part: &|| {
                say("part");
                if part_ok { Ok(()) } else { Err("the connection dropped".into()) }
            },
            finalize: &|| {
                say("final");
                if final_ok { Ok(()) } else { Err("no answer".into()) }
            },
            end_here: &|| say("end here"),
            undo_here: &|| {
                say("put back here");
                Ok(())
            },
            send_back: &|| {
                say("send back");
                back.ok_or_else(|| "no answer".to_string())
            },
        });
        (r, log.into_inner())
    }

    /// 2.0: a Linux server's update is whole on its machine and here, or this copy is put back and
    /// the last good version sent to the machine again (never anything kept there)
    #[test]
    fn a_machine_part_goes_in_whole_or_the_last_good_version_is_sent_again() {
        let (r, did) = machine(true, true, true, Some(true));
        assert!(r.is_ok());
        assert_eq!(did, ["note here", "mark there", "part", "final", "end here"]);
        // the part fails: put back here, then sent again; offered again
        let (r, did) = machine(true, false, true, Some(true));
        assert!(r.as_ref().unwrap_err().contains("the version it had before was sent to it again") && r.unwrap_err().contains("the connection dropped"));
        assert_eq!(did, ["note here", "mark there", "part", "put back here", "send back"]);
        // the final step can't be done (twice): sent back, never left half made
        let (r, did) = machine(true, true, false, Some(true));
        assert!(r.is_err());
        assert_eq!(did, ["note here", "mark there", "part", "final", "final", "put back here", "send back"]);
        // the machine doesn't answer for the send-back: it's sent when it does, stopped till then
        let (r, did) = machine(true, false, true, None);
        assert!(r.unwrap_err().contains("stays stopped until then"));
        assert_eq!(did, ["note here", "mark there", "part", "put back here", "send back"]);
        // the mark couldn't be made: no part; this copy back, and what may have been marked cleared
        let (r, did) = machine(false, true, true, Some(true));
        assert!(r.is_err());
        assert_eq!(did, ["note here", "mark there", "put back here", "send back"]);
        // a bot brain this app doesn't have: the files go back, and it says the brain didn't
        let (r, _) = machine(true, false, true, Some(false));
        assert!(r.unwrap_err().contains("but not its bot brain"));
    }

    /// What a send-back may run on a machine: only the app's own text, in the game's sandbox, with
    /// nothing from the machine in it. The mark and its removal are fixed names in the server's
    /// folder; the foundation again is SETUP_SH's own server part with the app's pinned downloads;
    /// none of it asks for root or writes a unit (a hacked game can't make it do either).
    #[test]
    fn a_send_back_runs_only_the_apps_own_text_as_the_game() {
        use crate::remote;
        let f = crate::setup::foundation::linux_foundation("11eee90904fb257b").unwrap();
        let again = remote::setup_foundation_sh("x", "cstrike", &f.env());
        for sh in [again.as_str()] {
            for bad in ["sudo", "systemctl", "/etc/", "tee ", "chown", "chmod u+s", "readlink -f"] {
                assert!(!sh.contains(bad), "{bad} in {sh}");
            }
        }
        // the pins it puts in are that foundation's, after this version's (the later one counts)
        let (at_now, at_old) = (again.find(&format!("RG_SHA={}", remote::shell_quote(crate::setup::foundation::REGAMEDLL.sha256))).unwrap(), again.find(&format!("RG_SHA={}", remote::shell_quote(f.rg.sha256))).unwrap());
        assert!(at_now < at_old && again.contains("\nstep foundation\n") && !again.contains("\nstep server\n") && !again.contains("steamcmd.sh"));
        assert!(again.contains("step reunion") && again.trim_end().ends_with("step ready"));
        // (and nothing it was given that isn't a foundation pin)
        assert!(!remote::setup_foundation_sh("x", "cstrike", &[("LIMITS", "x"), ("SRVDIR", "/etc")]).contains("SRVDIR='/etc'"));
    }

    /// Settling a Linux server that's owed the last good version: never "settled" (so never started)
    /// until it's been sent; a local server never owes one
    #[test]
    fn an_owed_send_back_holds_the_start() {
        let dir = std::env::temp_dir().join(format!("ls-owed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cstrike")).unwrap();
        let mut e: crate::servers::Entry = serde_json::from_value(serde_json::json!({"id": "x", "name": "x", "game": "cstrike", "dir": dir, "port": 27015, "kind": "linux"})).unwrap();
        let o = super::Owed { brain: false, known: true, paths: vec!["cstrike/motd.txt".into()], all: false, why: String::new() };
        super::owe(&e, &o).unwrap();
        assert_eq!(super::owed(&e), Some(o));
        // a local one: nothing to send, paid
        assert_eq!(super::settle_parts(&e), Ok(Some(false)));
        assert!(super::owed(&e).is_none());
        // a Linux one whose machine doesn't answer: not settled
        super::owe(&e, &super::Owed { brain: true, known: true, paths: vec![], all: false, why: String::new() }).unwrap();
        e.remote = Some(crate::remote::RemoteInfo { host: "127.0.0.1".into(), user: "nobody".into(), key: dir.join("no-key"), ssh_port: 9, host_key: None });
        assert!(super::settle_parts(&e).is_err());
        assert!(super::owed(&e).is_some(), "still owed");
        // one that can't be read is owed whole
        std::fs::write(dir.join(super::OWED), b"{not json").unwrap();
        assert_eq!(super::owed(&e), Some(super::Owed { brain: true, known: false, paths: vec![], all: true, why: String::new() }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// On a real machine (a bench, never someone's server): LS_BENCH_HOST, LS_BENCH_USER, LS_BENCH_KEY
    /// (LS_BENCH_PORT), and a server's folder there at loner-strike/servers/ls-putback-bench (a copy
    /// of a CS 1.6 server; hlds -nomaster +sv_lan 1 on 127.0.0.1). Its unit is written as the app
    /// writes it. Then an update is (1) broken part way: this copy put back and the last good version
    /// sent again, the server starts as it was; (2) cut off with the app "closed": the server won't
    /// start (its mark) until settling sends the last good version; (3) whole: it stays. Before (1)
    /// the game plants what a hacked one would (links out of its folder, a fake mark, a fake kept
    /// copy, a hostile file name): none of it is followed or read, and the guarded places are as
    /// before. `cargo test send_back_on_a_real_machine -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn send_back_on_a_real_machine() {
        use crate::remote::{self, RemoteInfo};
        use crate::updateswap as us;
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let mut r = RemoteInfo { host: env("LS_BENCH_HOST"), user: env("LS_BENCH_USER"), key: env("LS_BENCH_KEY").into(), ssh_port: env("LS_BENCH_PORT").parse().unwrap_or(22), host_key: None };
        let (fingerprint, _, _) = remote::probe(&r).unwrap();
        r.host_key = Some(fingerprint);
        let id = "ls-putback-bench";
        let srv = remote::server_dir(id);
        let out = |cmd: &str| remote::exec(&r, cmd).unwrap().1.trim().to_string();
        assert_eq!(out(&format!("[ -x {srv}/hlds_linux ] && echo yes")), "yes", "the bench's server folder");
        assert!(crate::gamelimits::of(&r).unwrap().is_some(), "this machine runs the app's work with the game's limits");
        let local = std::env::temp_dir().join(format!("ls-sendback-real-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&local);
        std::fs::create_dir_all(local.join("cstrike")).unwrap();
        let e: crate::servers::Entry = serde_json::from_value(serde_json::json!({"id": id, "name": id, "game": "cstrike", "dir": local, "port": 27993, "kind": "linux", "remote": r})).unwrap();
        // its unit as the app writes it (unit 15: the mark keeps it stopped, every program fenced in)
        let map = Some(env("LS_BENCH_MAP")).filter(|m| !m.is_empty()).unwrap_or_else(|| "de_dust2".into());
        let args: Vec<String> = ["-game", "cstrike", "-port", "27993", "+ip", "127.0.0.1", "-nomaster", "+sv_lan", "1", "+maxplayers", "8", "+map", &map].iter().map(|s| s.to_string()).collect();
        let code = remote::exec_script(&r, id, &remote::service_sh(id, "cstrike", &args, ""), |_| {}).unwrap();
        assert_eq!(code, 0, "unit written");
        assert!(remote::service_current(&r, id).unwrap());
        // (-nomaster: Steam's part never answers A2S, the engine's ping does)
        let answers = |want: bool| {
            for _ in 0..20 {
                std::thread::sleep(std::time::Duration::from_secs(3));
                let a = out("python3 -IS -c 'import socket\ns=socket.socket(socket.AF_INET,socket.SOCK_DGRAM);s.settimeout(2)\ntry:\n s.sendto(b\"\\xff\\xff\\xff\\xffi\",(\"127.0.0.1\",27993));d=s.recv(4096)\n print(\"UP\" if d[4:5]==b\"j\" else \"NO\")\nexcept Exception: print(\"NO\")'");
                if (a == "UP") == want {
                    return true;
                }
            }
            false
        };
        // (hlds now and then takes systemd's whole 90 s to end: waited for, not failed)
        let stop = || {
            let _ = remote::systemctl(&r, id, "stop");
            for _ in 0..40 {
                if out(&format!("systemctl is-active {} || true", remote::unit(id))) != "active" {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
            panic!("it didn't stop");
        };
        stop();
        // (a connection that drops while systemd starts it: asked again how it is)
        let start = || {
            if let Err(why) = remote::systemctl(&r, id, "start") {
                std::thread::sleep(std::time::Duration::from_secs(3));
                assert_eq!(out(&format!("systemctl is-active {} || true", remote::unit(id))), "active", "{why}");
            }
        };
        remote::update_final(&r, id).unwrap();
        const FILES: &[&str] = &["cstrike/motd.txt", "cstrike/addons/amxmodx/configs/plugins.ini", "cstrike/server.cfg"];
        const ADDED: &str = "cstrike/addons/amxmodx/configs/ls-putback-added.ini";
        let mut old = vec![];
        for f in FILES {
            let b = remote::read_file_opt(&r, &format!("{srv}/{f}")).unwrap().unwrap_or_default();
            let p = local.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, &b).unwrap();
            old.push(b);
        }
        // (the record of what went up, as a synced server has it)
        crate::servers::forget_uploaded(&e, &[]);
        let lf = |b: &[u8]| b.iter().copied().filter(|c| *c != b'\r').collect::<Vec<u8>>();
        let machine_is = |new: bool| -> bool {
            FILES.iter().zip(&old).all(|(f, o)| {
                let now = remote::read_file_opt(&r, &format!("{srv}/{f}")).unwrap().unwrap_or_default();
                if new { lf(&now) == lf(&[o.as_slice(), b"\n// ls-putback-bench\n"].concat()) } else { lf(&now) == lf(o) }
            }) && remote::read_file_opt(&r, &format!("{srv}/{ADDED}")).unwrap().is_some() == new
        };
        let local_is = |new: bool| -> bool {
            FILES.iter().zip(&old).all(|(f, o)| {
                let now = std::fs::read(local.join(f)).unwrap();
                if new { now == [o.as_slice(), b"\n// ls-putback-bench\n"].concat() } else { now == *o }
            }) && local.join(ADDED).exists() == new
        };
        let prepare = || -> Vec<us::Change> {
            let before = us::stage(&local, "cstrike").unwrap();
            for (f, o) in FILES.iter().zip(&old) {
                std::fs::write(local.join(us::STAGE).join(f), [o.as_slice(), b"\n// ls-putback-bench\n"].concat()).unwrap();
            }
            std::fs::write(local.join(us::STAGE).join(ADDED), b"added\n").unwrap();
            let c = us::changes(&local, &before).unwrap();
            us::begin(&local, false).unwrap();
            us::swap(&local, &c).unwrap();
            assert!(local_is(true));
            c
        };
        let send = || remote::upload_dir_with(&r, &local, &srv, &|rel| FILES.contains(&rel.to_string_lossy().replace('\\', "/").as_str()) || rel.to_string_lossy().replace('\\', "/") == ADDED, &|_, _| {}).map(|_| ());
        let steps = |c: &[us::Change], part: &dyn Fn() -> Result<(), String>| {
            let owed = super::Owed { brain: false, known: true, paths: c.iter().map(|c| c.path.clone()).collect(), all: false, why: String::new() };
            super::machine_with_send_back(&super::MachineSteps {
                begin_here: &|| {
                    us::machine_begin(&local)?;
                    super::owe(&e, &owed)
                },
                hold: &|| remote::update_hold(&r, id),
                part,
                finalize: &|| remote::update_final(&r, id),
                end_here: &|| {
                    us::machine_end(&local);
                    super::paid(&e);
                },
                undo_here: &|| us::machine_undo(&local),
                send_back: &|| super::send_back_owed(&e),
            })
        };
        assert!(machine_is(false));
        // what a hacked game leaves in its folder before the update: links out (to the account's
        // keys, its login file, /etc, through /proc to a program outside the sandbox), a fake kept
        // copy that would put its own files back, a mark of its own, a hostile name
        let guarded = ".ssh .bashrc .profile .bash_profile .pam_environment .config loner-strike/bin";
        let state = || out(&format!("cd ~ && find {guarded} -xdev 2>/dev/null | sort | while read f; do stat -c '%n %a %s %Y %U' \"$f\"; done | sha256sum; ls -la --time-style=full-iso /etc/systemd/system /etc/sudoers.d /usr/local/bin /usr/local/sbin 2>&1 | sha256sum"));
        // (planted from outside the sandbox: they're the game's own files either way; the /proc one
        // leads to a program of the same user that runs outside it, for the length of the test)
        let evil = out("nohup sleep 900 >/dev/null 2>&1 </dev/null & echo $!");
        let plant = format!("cd ~/{srv} && ln -sfn \"$HOME/.ssh\" cstrike/ls-evil-keys && ln -sfn \"$HOME/.bashrc\" cstrike/ls-evil-rc.cfg && ln -sfn /etc cstrike/ls-evil-etc && ln -sfn \"/proc/{evil}/root$HOME\" cstrike/ls-evil-proc && mkdir -p .ls-update && printf evil > .ls-update/keep.tar && : > \"cstrike/ls-evil-$(printf 'a\\nLS-KEPT\\n@@FAIL x')\" && echo planted");
        assert_eq!(out(&plant), "planted");
        let before = state();

        // 1. broken part way: the files go up, then a piece through a link out of the server's folder
        // is refused (the app's own check), so the machine's part fails
        let c = prepare();
        let broken = steps(&c, &|| {
            send()?;
            assert!(machine_is(true), "the new files went up before it broke");
            assert_eq!(out(&format!("[ -d {srv}/{} ] && echo marked", remote::UPDATE_MARK)), "marked");
            assert!(remote::systemctl(&r, id, "start").is_err() || answers(false), "1: marked: it doesn't start");
            std::fs::create_dir_all(local.join("cstrike/ls-evil-etc")).unwrap();
            std::fs::write(local.join("cstrike/ls-evil-etc/x.cfg"), b"x").unwrap();
            let r2 = remote::upload_dir_with(&r, &local.join("cstrike"), &format!("{srv}/cstrike"), &|rel| rel.starts_with("ls-evil-etc"), &|_, _| {}).map(|_| ());
            let _ = std::fs::remove_dir_all(local.join("cstrike/ls-evil-etc"));
            r2
        });
        println!("1. broken: {broken:?}");
        assert!(broken.as_ref().is_err_and(|e| e.contains("the version it had before was sent to it again")), "{broken:?}");
        assert!(machine_is(false), "1: the machine is as before");
        assert!(local_is(false), "1: this copy is as before");
        assert!(super::owed(&e).is_none());
        assert_eq!(out(&format!("ls -A {srv} | grep -c ls-update || true")), "0", "the mark and the fake kept copy gone, nothing read");
        us::finish(&local);
        start();
        assert!(answers(true), "1: the server comes back up");
        stop();

        // 2. the app "closes" in the middle of the machine's part (or the machine reboots): the
        // server doesn't start (its mark), and settling puts this copy back and sends it again
        let c = prepare();
        us::machine_begin(&local).unwrap();
        super::owe(&e, &super::Owed { brain: false, known: true, paths: c.iter().map(|c| c.path.clone()).collect(), all: false, why: String::new() }).unwrap();
        remote::update_hold(&r, id).unwrap();
        send().unwrap();
        assert!(machine_is(true));
        let _ = remote::systemctl(&r, id, "start");
        assert!(answers(false), "2: it doesn't start while it's marked");
        assert_eq!(super::settle_parts(&e), Ok(Some(false)));
        assert!(local_is(false) && machine_is(false), "2: both sides as before after settling");
        us::finish(&local);
        start();
        assert!(answers(true), "2: then it starts");
        stop();

        // 3. whole: it stays, through a restart
        let c = prepare();
        let whole = steps(&c, &|| send());
        assert_eq!(whole, Ok(()));
        assert!(machine_is(true) && local_is(true) && super::owed(&e).is_none());
        us::finish(&local);
        start();
        assert!(answers(true), "3: the server starts updated");
        assert!(machine_is(true), "3: nothing put back");
        stop();
        assert_eq!(state(), before, "the guarded places, units, sudoers and programs as before");
        // 4. the mark the game swaps for a link out of its folder (to another server's folder and a
        // file there, which the sandbox alone would let it reach), holds a link out, or is swapped
        // back and forth while the mark is taken off: nothing outside is ever changed
        let victim = "loner-strike/servers/ls-proof-victim";
        let modes = || out(&format!("stat -c '%a' ~/{victim} ~/{victim}/f"));
        out(&format!("rm -rf ~/{victim}; mkdir -p ~/{victim} && touch ~/{victim}/f && chmod 400 ~/{victim}/f && chmod 500 ~/{victim}"));
        let was = modes();
        let mark = format!("~/{srv}/{}", remote::UPDATE_MARK);
        out(&format!("rm -rf {mark}; ln -s \"$HOME/{victim}\" {mark}"));
        remote::update_final(&r, id).unwrap();
        assert_eq!(modes(), was, "4: a mark that's a link: not followed");
        assert_eq!(out(&format!("[ -e {mark} ] || [ -L {mark} ] && echo left || echo gone")), "gone");
        out(&format!("mkdir -p {mark} && ln -s \"$HOME/{victim}\" {mark}/in && ln -s \"$HOME/{victim}/f\" {mark}/f && chmod 000 {mark}"));
        remote::update_final(&r, id).unwrap();
        assert_eq!(modes(), was, "4: links inside the mark: not followed");
        assert_eq!(out(&format!("[ -e {mark} ] || [ -L {mark} ] && echo left || echo gone")), "gone", "an unreadable mark is still taken off");
        let swapper = out(&format!("nohup timeout 90 sh -c 'while :; do rm -rf {mark}; mkdir {mark} 2>/dev/null; mkdir {mark}/d 2>/dev/null; rm -rf {mark}; ln -s \"$HOME/{victim}\" {mark} 2>/dev/null; done' >/dev/null 2>&1 </dev/null & echo $!"));
        for _ in 0..30 {
            let _ = remote::update_final(&r, id);
        }
        out(&format!("kill {swapper} 2>/dev/null; sleep 1; rm -rf {mark}"));
        assert_eq!(modes(), was, "4: swapped while it's taken off: never followed");
        out(&format!("chmod 700 ~/{victim} && rm -rf ~/{victim}"));
        // (the bench's files as they were)
        for (f, o) in FILES.iter().zip(&old) {
            remote::write_in(&r, &format!("{srv}/{f}"), o).unwrap();
        }
        remote::remove_in(&r, &[format!("{srv}/{ADDED}")]).unwrap();
        let _ = remote::exec(&r, &format!("cd ~/{srv} && rm -f cstrike/ls-evil-*; kill {evil} 2>/dev/null; true"));
        let _ = std::fs::remove_dir_all(&local);
        println!("SEND-BACK PROOF PASSED");
    }

    /// A server that was running runs again after, whether its update went in or not; one that was
    /// stopped stays stopped; and the last Start or Stop pressed meanwhile counts
    #[test]
    fn an_update_leaves_the_server_as_it_was_asked() {
        let (r, did) = steps(true, &[], false, false);
        assert!(r.is_ok());
        assert_eq!(did, ["note", "stop", "free", "put in", "start", "done"]);
        // a file that's never freed, or one that couldn't be changed: started again
        let (r, did) = steps(true, &[], true, false);
        assert!(r.unwrap_err().contains("metamod.dll"));
        assert_eq!(did, ["note", "stop", "start", "done"]);
        assert_eq!(steps(true, &[], false, true).1, ["note", "stop", "free", "start", "done"]);
        // stopped to begin with
        assert_eq!(steps(false, &[], false, false).1, ["note", "free", "put in", "done"]);
        assert_eq!(steps(false, &[], false, true).1, ["note", "free", "done"]);
        // it can't start yet: what's written down stays, so that's tried again
        let (r, did) = steps_starting(true, &[], false, false, false);
        assert!(r.unwrap_err().contains("port"));
        assert_eq!(did, ["note", "stop", "free", "put in"]);
        // Stop, Start, or both, while it goes in
        assert!(!steps(true, &[false], false, false).1.contains(&"start"));
        assert!(steps(false, &[true], false, false).1.contains(&"start"));
        assert!(!steps(true, &[true, false], false, true).1.contains(&"start"));
        assert!(steps(true, &[false, true], false, true).1.contains(&"start"));
    }

    /// Saves wait while files are swapped, and go on as soon as that's done
    #[tokio::test]
    async fn saves_wait_for_a_swap() {
        use std::time::Duration;
        super::updates(|u| u.swapping = true);
        assert!(!super::swapped(Duration::from_millis(150)).await, "still going: refused");
        let t = std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(300));
            super::updates(|u| u.swapping = false);
        });
        assert!(super::swapped(Duration::from_secs(10)).await);
        t.join().unwrap();
    }

    /// Start and Stop do what they say until it's stopped for its update, then wait for it
    #[test]
    fn start_and_stop_wait_for_a_swap() {
        let id = "wish-test-server";
        super::updates(|u| {
            u.now = Some((id.into(), true));
            u.held = false;
        });
        assert!(!super::wish(id, false), "being prepared: it's stopped now");
        super::updates(|u| u.held = true);
        assert!(super::wish(id, false) && super::updating(id) == Some(false));
        assert!(super::wish(id, true) && super::updating(id) == Some(true));
        assert!(!super::wish("another", false));
        super::updates(|u| {
            u.now = None;
            u.held = false;
        });
        assert!(!super::wish(id, true));
    }

    /// A server whose updates keep failing isn't stopped every hour: 6 hours, a day, then only
    /// Update now; another app version's failures don't count.
    #[test]
    fn failed_updates_back_off() {
        use super::{parse_failures, retry_due};
        let v = env!("CARGO_PKG_VERSION");
        assert_eq!(parse_failures(&format!("2 1000 {v}\n")), Some((2, 1000)));
        assert_eq!(parse_failures("2 1000 0.0.0-old\n"), None);
        assert_eq!(parse_failures("nonsense"), None);
        let h = 3600;
        assert!(retry_due(None, 0));
        assert!(!retry_due(Some((1, 1000)), 1000 + h));
        assert!(retry_due(Some((1, 1000)), 1000 + 6 * h));
        assert!(!retry_due(Some((2, 1000)), 1000 + 6 * h));
        assert!(retry_due(Some((2, 1000)), 1000 + 24 * h));
        assert!(!retry_due(Some((3, 1000)), 1000 + 1000 * h));
        // (a clock put back doesn't make it due)
        assert!(!retry_due(Some((1, 1000)), 10));
    }
}

// ---- servers' updates -----------------------------------------------------------------
//
// After an app update, each server's Loner-Strike parts (its plugins, the bot brain, mods
// with our fixes) are older than the app's. They go in by themselves once nobody is playing
// (bots and HLTV don't count): a stopped server's files at once, a running one stopped,
// updated and started again while it's empty. Or now, from the servers list, asking first if
// people are on. (The plumbing, its service and shared control, goes in at its next start.)

/// The updater's state: the server being updated (one at a time, and whether it was running),
/// servers asked for meanwhile (in order, and whether the person said to go ahead with people
/// on), and when each failed last (tried again an hour later at the soonest; one that failed
/// after it was stopped or while its updates went in waits longer, see retry_due)
#[derive(Default)]
struct Updates {
    now: Option<(String, bool)>,
    /// what the one going now is doing ("stopping", "installing", "uploading", "starting"), and
    /// the setup job it started (the progress shown is that job's, never another's)
    phase: String,
    job: String,
    queued: Vec<(String, bool)>,
    failed_at: std::collections::HashMap<String, std::time::Instant>,
    /// why each one's last try didn't work
    errors: std::collections::HashMap<String, String>,
    /// the one going now is being stopped, swapped in or started again: Start and Stop wait for
    /// that, and the last one pressed counts (now's flag)
    held: bool,
    wished: Option<bool>,
    /// its files are going in this moment: saves wait
    swapping: bool,
}
static UPDATES: Mutex<Option<Updates>> = Mutex::new(None);

fn updates<T>(f: impl FnOnce(&mut Updates) -> T) -> T {
    f(UPDATES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default))
}

/// Whether this server's updates are going in now, and whether it'll be started again after.
pub fn updating(id: &str) -> Option<bool> {
    updates(|u| u.now.as_ref().filter(|(n, _)| n == id).map(|(_, w)| *w))
}

/// Why a server's last update didn't go in (until one does)
pub fn update_error(id: &str) -> Option<String> {
    updates(|u| u.errors.get(id).cloned())
}

/// Waits while a server's files are being swapped for its update's. False: still after `limit`.
pub async fn swapped(limit: std::time::Duration) -> bool {
    let until = std::time::Instant::now() + limit;
    while updates(|u| u.swapping) {
        if std::time::Instant::now() > until {
            return false;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    true
}

/// Start (`run`) or Stop pressed while a server is stopped for its update: true, and that's how it
/// is after (the last one counts). False: it isn't, so do it now.
pub fn wish(id: &str, run: bool) -> bool {
    let held = updates(|u| match u.now.as_mut() {
        Some((n, again)) if n == id && u.held => {
            *again = run;
            u.wished = Some(run);
            true
        }
        _ => false,
    });
    if held {
        if let Some(e) = crate::servers::get(id).filter(|e| crate::updateswap::pending(&e.dir)) {
            let _ = crate::updateswap::want(&e.dir, run);
        }
    }
    held
}

/// One at a time settles an update that didn't finish
static SETTLING: Mutex<()> = Mutex::new(());

/// An update of this server that didn't finish (the app closed, the power went, a file was in
/// use) is put back. Err: it can't be yet, so the server mustn't start.
pub fn settle(e: &crate::servers::Entry) -> Result<(), String> {
    if !crate::updateswap::pending(&e.dir) && !e.dir.join(OWED).exists() {
        return Ok(());
    }
    let _l = SETTLING.lock().unwrap_or_else(|p| p.into_inner());
    if updating(&e.id).is_some() {
        return Ok(());
    }
    if settle_parts(e)?.is_some() {
        // (starting it is what's left: that's being done)
        crate::updateswap::finish(&e.dir);
    }
    Ok(())
}

/// What every settling does: this copy put back (updateswap::settle), then for a Linux server the
/// last good version sent to its machine again if that's owed (send_back_owed). Some(run): settled,
/// and whether the server is to run; None: nothing to settle. An Err: not yet (it mustn't start).
fn settle_parts(e: &crate::servers::Entry) -> Result<Option<bool>, String> {
    if reinstalling(&e.id) {
        return Err(crate::servers::UPDATING_BUSY.en());
    }
    let pending = crate::updateswap::pending(&e.dir);
    let owes = e.dir.join(OWED).exists();
    if !pending && !owes {
        return Ok(None);
    }
    let run = if pending { crate::updateswap::settle(&e.dir)? } else { None };
    if owes {
        send_back_owed(e)?;
    }
    Ok(Some(run.unwrap_or(false)))
}

/// Whether a Linux server's machine is still owed its last good version (an update that didn't go
/// in there, not sent back yet): the server stays stopped until it is (put_back_now, or reinstall)
pub fn owes(e: &crate::servers::Entry) -> bool {
    e.remote.is_some() && e.dir.join(OWED).exists()
}

/// "Put this server back to its last good version" (the person, or an agent they allow): the send-
/// back now, as the app tries it by itself (settle), and the server started again if it was running.
/// Ok(false): there was nothing to put back.
pub fn put_back_now(e: &crate::servers::Entry) -> Result<bool, String> {
    let _l = SETTLING.lock().unwrap_or_else(|p| p.into_inner());
    if updating(&e.id).is_some() || reinstalling(&e.id) {
        return Err(crate::servers::UPDATING_BUSY.en());
    }
    let run = match settle_parts(e) {
        Ok(Some(run)) => run,
        Ok(None) => return Ok(false),
        Err(why) => {
            note_why(e, &why);
            return Err(why);
        }
    };
    updates(|u| {
        u.errors.remove(&e.id);
    });
    if run {
        crate::servers::start_after_update(&e.id)?;
    }
    crate::updateswap::finish(&e.dir);
    Ok(true)
}

/// "Reinstall this server's files": the way out when its last good version can't be sent (an old
/// download gone, a file that won't go up). This copy is put back here, then the machine gets
/// everything again as "Update server files" does it (Valve's server checked, this version's
/// foundation, every Loner-Strike file of this copy); when that's whole, nothing is owed any more
/// and the mark goes (forgive). Its bot brain is then this version's while this copy's record names
/// the old one, so the update is offered again.
pub fn reinstall(e: &crate::servers::Entry, res: Option<PathBuf>) -> Result<String, String> {
    let _l = SETTLING.lock().unwrap_or_else(|p| p.into_inner());
    if updating(&e.id).is_some() || reinstalling(&e.id) {
        return Err(crate::servers::UPDATING_BUSY.en());
    }
    // (this copy whole first: it's what's sent; not while it can't be)
    if crate::updateswap::pending(&e.dir) {
        crate::updateswap::settle(&e.dir)?;
        crate::updateswap::finish(&e.dir);
    }
    let job = crate::servers::update_files(e.clone(), res)?;
    REINSTALLING.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(std::collections::HashMap::new).insert(e.id.clone(), job.clone());
    Ok(job)
}

/// A server's files being reinstalled (its update_files job still going): nothing else sends to it
/// or settles it meanwhile, not the send-back, the periodic settle or an update
static REINSTALLING: Mutex<Option<std::collections::HashMap<String, String>>> = Mutex::new(None);

pub fn reinstalling(id: &str) -> bool {
    let job = REINSTALLING.lock().unwrap_or_else(|p| p.into_inner()).as_ref().and_then(|m| m.get(id).cloned());
    job.is_some_and(|j| {
        let now = setup::current();
        now.id == j && now.state == "running"
    })
}

/// update_files went in whole on a Linux machine: whatever was owed is paid, and its mark goes
/// (only while this copy is whole: what was sent is the version it has)
pub fn forgive(e: &crate::servers::Entry) {
    if let Some(r) = e.remote.as_ref().filter(|_| e.dir.join(OWED).exists() && !crate::updateswap::pending(&e.dir)) {
        if crate::remote::update_final(r, &e.id).is_ok() {
            paid(e);
            updates(|u| {
                u.errors.remove(&e.id);
            });
        }
    }
}

/// Before a Linux server starts: a mark on its machine that nothing here owes (left by a copy of the
/// app that's gone, or put there by the game itself) is taken off, so it never keeps the server
/// stopped for a send-back that won't come. Not while an update is going (its own mark).
pub fn clear_stale_mark(e: &crate::servers::Entry) {
    if let Some(r) = e.remote.as_ref() {
        if updating(&e.id).is_none() && !e.dir.join(OWED).exists() && !crate::updateswap::pending(&e.dir) {
            let _ = crate::remote::update_final(r, &e.id);
        }
    }
}

/// When the app opens, and every few minutes after (a machine that was away, a file that was in
/// use): updates that didn't finish are settled, and a server that was running runs again.
pub fn settle_at_open() {
    std::thread::spawn(settle_all);
}

fn settle_all() {
    for e in crate::servers::load().into_iter().filter(|e| e.ready) {
        let _l = SETTLING.lock().unwrap_or_else(|p| p.into_inner());
        if updating(&e.id).is_some() || reinstalling(&e.id) {
            continue;
        }
        let r = settle_parts(&e).and_then(|run| {
            let Some(run) = run else {
                crate::updateswap::clean(&e.dir);
                return Ok(());
            };
            // (kept until it's started: the app could close again before)
            if run {
                crate::servers::start_after_update(&e.id)?;
            }
            crate::updateswap::finish(&e.dir);
            Ok(())
        });
        if let Err(why) = r {
            if owes(&e) {
                note_why(&e, &why);
            }
            crate::diagnostics::log_error("server update", &format!("{}: {why}", e.name));
            updates(|u| u.errors.insert(e.id.clone(), why));
        }
    }
}

/// What an update does to a server, apart from who does it (the tests do their own)
struct UpdateSteps<'a> {
    /// writes down that it begins, and whether the server was running
    note: &'a dyn Fn() -> Result<(), String>,
    /// asks it to stop, and waits until it has
    stop: &'a dyn Fn() -> Result<(), String>,
    /// waits until its program has ended and nothing holds its files
    free: &'a dyn Fn() -> Result<(), String>,
    /// all of it goes in, or it's put back
    put_in: &'a dyn Fn() -> Result<(), String>,
    start: &'a dyn Fn() -> Result<(), String>,
    /// nothing's left to do: what was written down goes
    done: &'a dyn Fn(),
}

/// A prepared update goes in: all of it, or the server is as it was before (and says why). After
/// that it runs if `wanted` says so: it was running, or the last Start or Stop pressed meanwhile.
fn update_steps(running: bool, wanted: &dyn Fn() -> bool, s: &UpdateSteps) -> Result<(), String> {
    let r = (s.note)().and_then(|_| if running { (s.stop)() } else { Ok(()) }).and_then(|_| (s.free)()).and_then(|_| (s.put_in)());
    let started = if wanted() { (s.start)() } else { Ok(()) };
    match (started, r) {
        (Ok(()), r) => {
            (s.done)();
            r
        }
        // (what was written down stays: starting it is tried again, settled first if it isn't)
        (Err(e), Ok(())) => Err(e),
        (Err(e), Err(why)) => Err(format!("{why} {e}")),
    }
}

/// What the server updating now is doing, and the setup job it's in.
pub fn update_phase(id: &str) -> Option<(String, String)> {
    updates(|u| u.now.as_ref().filter(|(n, _)| n == id).map(|_| (u.phase.clone(), u.job.clone())))
}

fn set_phase(phase: &str, job: Option<&str>) {
    updates(|u| {
        u.phase = phase.to_string();
        if let Some(j) = job {
            u.job = j.to_string();
        }
    })
}

/// Whether this server is waiting its turn for its updates.
pub fn queued(id: &str) -> bool {
    updates(|u| u.queued.iter().any(|(q, _)| q == id))
}

/// A server whose updates failed once tried for real (it was stopped, or they went in and
/// didn't work): how many times in a row, when last (Unix seconds) and the app version that
/// tried, in its folder beside the game (never uploaded), so an app restart doesn't try again at
/// once. Cleared when its updates go in.
fn failed_path(e: &crate::servers::Entry) -> PathBuf {
    e.dir.join(".update-failed")
}

fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// (failures, when) from the file; nothing from another app version's (a newer app may have
/// fixed what went wrong: its own tries start again)
fn parse_failures(text: &str) -> Option<(u32, u64)> {
    let mut w = text.split_whitespace();
    let n = w.next()?.parse().ok()?;
    let at = w.next()?.parse().ok()?;
    (w.next() == Some(env!("CARGO_PKG_VERSION"))).then_some((n, at))
}

fn update_failures(e: &crate::servers::Entry) -> Option<(u32, u64)> {
    parse_failures(&std::fs::read_to_string(failed_path(e)).ok()?)
}

fn note_update_failed(e: &crate::servers::Entry) {
    let n = update_failures(e).map_or(0, |(n, _)| n).saturating_add(1);
    let _ = crate::sys::write_atomic(&failed_path(e), format!("{n} {} {}\n", unix_now(), env!("CARGO_PKG_VERSION")).as_bytes());
}

/// Whether the updater may try a server again by itself (Update now always can): 6 hours after
/// its first failure, a day after its second, and after the third not by itself any more (each
/// try can stop a server with bots on and keep it down while the update runs).
fn retry_due(failures: Option<(u32, u64)>, now: u64) -> bool {
    let wait = match failures {
        None | Some((0, _)) => return true,
        Some((1, _)) => 6 * 3600,
        Some((2, _)) => 24 * 3600,
        Some(_) => return false,
    };
    failures.is_some_and(|(_, at)| now.saturating_sub(at) >= wait)
}

/// Whether the updater stopped trying this server by itself (it failed too often).
pub fn auto_update_stopped(e: &crate::servers::Entry) -> bool {
    update_failures(e).is_some_and(|(n, _)| n >= 3)
}

/// A server's Loner-Strike parts older than this app's (none for one Loner-Strike didn't set
/// up). The record is read again only when it changed (the list asks every few seconds).
pub fn server_outdated(res: &Path, e: &crate::servers::Entry) -> Vec<String> {
    let mut v = record_outdated(res, e);
    // its copy here has the new bot brain but the engine side didn't follow (an update that
    // stopped part way, or one put in from the Files bar): offered again until it does
    if !v.iter().any(|c| c == "foundation") && e.ready && crate::servers::engine_update_pending(e) {
        v.push("foundation".into());
    }
    v
}

/// server_outdated from its install record alone.
fn record_outdated(res: &Path, e: &crate::servers::Entry) -> Vec<String> {
    static CACHE: Mutex<Option<std::collections::HashMap<PathBuf, ((std::time::SystemTime, u64), Vec<String>)>>> = Mutex::new(None);
    if !e.ready {
        return vec![];
    }
    let gdir = e.dir.join(&e.game);
    // (its time and size; one written in the last two seconds isn't kept, as a coarse clock
    // could give the next save the same time)
    let stamp = std::fs::metadata(setup::record::Record::path_in(&gdir))
        .ok()
        .and_then(|m| Some((m.modified().ok()?, m.len())))
        .filter(|(t, _)| t.elapsed().is_ok_and(|e| e > std::time::Duration::from_secs(2)));
    if let Some(t) = stamp {
        if let Some((at, v)) = CACHE.lock().unwrap().as_ref().and_then(|c| c.get(&gdir).cloned()) {
            if at == t {
                return v;
            }
        }
    }
    let rec = setup::record::Record::open(&gdir);
    let v = if rec.data.components.contains_key("core") { setup::outdated(res, &rec) } else { vec![] };
    if let Some(t) = stamp {
        CACHE.lock().unwrap().get_or_insert_with(Default::default).insert(gdir, (t, v.clone()));
    }
    v
}

/// People (not bots, not HLTV) on a running server now; None when it doesn't answer. From
/// the game's own list (status: a person has a Steam or Valve ID, bots BOT, HLTV HLTV); if
/// RCON doesn't answer, the server browser's count (players less bots: HLTV counted as a person).
fn people_on(e: &crate::servers::Entry) -> Option<u32> {
    if let Some(status) = e.rcon().and_then(|rc| rc.send("status").ok()) {
        let ids: Vec<&str> = status
            .lines()
            .filter(|l| l.trim_start().starts_with('#'))
            .filter_map(|l| l.rsplit_once('"').and_then(|(_, rest)| rest.split_whitespace().nth(1)))
            .collect();
        if status.contains("players :") || !ids.is_empty() {
            return Some(ids.iter().filter(|id| !matches!(**id, "BOT" | "HLTV")).count() as u32);
        }
    }
    let (info, _) = crate::browser::info(&e.join_address())?;
    Some(u32::from(info.players.saturating_sub(info.bots)))
}

/// Waits for a setup job to end (up to 45 minutes): its error, if it had one.
fn wait_job(job: &str) -> Result<(), String> {
    for _ in 0..(45 * 60 * 2) {
        let now = setup::current();
        if now.id != job {
            // (another job took its place before this one was seen to end: not known to have worked,
            // so it's put back and tried again)
            return Err("Something else was set up before the update was seen to finish.".into());
        }
        match now.state.as_str() {
            "running" => std::thread::sleep(std::time::Duration::from_millis(500)),
            "error" => return Err(now.error.unwrap_or_else(|| "The update didn't finish.".into())),
            _ => return Ok(()),
        }
    }
    Err("The update was still going after 45 minutes.".into())
}

/// Prepares a server's updates in a copy of it (updateswap.rs): its parts again (setup's own
/// install, repair), and with a new bot brain the engine files (a Linux server's are its machine's:
/// machine_part). The server isn't touched, so it can be running.
/// Ok: the changes, and the plugins that didn't build in it (each keeps its last build: reported, never quiet)
fn prepare(res: &Path, e: &crate::servers::Entry, outdated: &[String]) -> Result<(Vec<crate::updateswap::Change>, Vec<String>), String> {
    let mut install = find_install(&e.dir.to_string_lossy())?;
    set_phase("preparing", None);
    let before = crate::updateswap::stage(&e.dir, &e.game)?;
    install.hl = e.dir.join(crate::updateswap::STAGE);
    let stage = install.hl.clone();
    let comps: Vec<String> = outdated.iter().filter(|c| *c != "core" && *c != "foundation").cloned().collect();
    let plan = setup::plan_install(install, &[e.game.clone()], &comps, res, true)?;
    // (no map store: maps come after, in the server itself)
    let job = setup::start_install(plan, res.to_path_buf(), None)?;
    set_phase("installing", Some(&job));
    wait_job(&job)?;
    let unbuilt = unbuilt_after(&job);
    if e.remote.is_none() && outdated.iter().any(|c| c == "foundation") {
        let job = crate::servers::engine_job(e.clone(), stage)?;
        set_phase("engine", Some(&job));
        wait_job(&job)?;
    }
    Ok((crate::updateswap::changes(&e.dir, &before)?, unbuilt))
}

/// The plugins a finished setup job couldn't build (its view still being the current one)
fn unbuilt_after(job: &str) -> Vec<String> {
    let now = setup::current();
    if now.id == job { now.failed_compiles } else { vec![] }
}

/// What an update that went in says when some of its plugins didn't build: an update error, shown
/// with the server, until an update builds them (they stay outdated, so the next one tries again)
pub fn unbuilt_error(unbuilt: &[String]) -> Option<String> {
    if unbuilt.is_empty() {
        return None;
    }
    Some(format!("The update went in, but these didn't build and kept their old version: {}. Update again to retry; if it keeps failing, Copy diagnostics in Settings has the compiler's reason.", unbuilt.join(", ")))
}

/// A prepared update goes in, the server stopped. An Err: it's as it was.
fn put_in(res: &Path, e: &crate::servers::Entry, outdated: &[String], changes: &[crate::updateswap::Change]) -> Result<(), String> {
    use crate::updateswap::{self, Why};
    let brain = outdated.iter().any(|c| c == "foundation");
    set_phase("installing", None);
    let swap = || {
        struct Swapping;
        impl Drop for Swapping {
            fn drop(&mut self) {
                updates(|u| u.swapping = false);
            }
        }
        updates(|u| u.swapping = true);
        let _s = Swapping;
        // (settings files it replaces are kept under Settings, Backups & defaults, as by any setup)
        for c in changes.iter().filter(|c| c.path.contains("/configs/")) {
            crate::safety::before("Setup", "Updated by Loner-Strike's setup", &e.dir.join(&c.path));
        }
        updateswap::swap(&e.dir, changes).map_err(|why| match why {
            Why::Failed(why) => crate::i18n::Msg::new("setupApi.updatePutBack", "The update didn't go in, so the server was put back as it was. {{reason}}").arg("reason", &why).en(),
            Why::Edited(file) => edited(&file),
        })?;
        // the Rules page's tables: the host's changes back in the files the update laid in, before
        // any of them goes to a Linux server's machine (modetables.rs, STAB M2)
        crate::modetables::before_start(&e.dir.join(&e.game));
        Ok::<(), String>(())
    };
    if e.remote.is_none() {
        swap()?;
        crate::servers::engine_update_done(e);
        return Ok(());
    }
    // a new bot brain: noted before the copy here changes, so if the machine doesn't follow, the
    // plugins for it aren't sent there and the update is offered again. (One noted already, by an
    // update that didn't finish before 2.0, means the machine's bot brain isn't known)
    let known = !crate::servers::engine_update_pending(e);
    if brain { crate::servers::hold_engine_update_for(e, swap)? } else { swap()? }
    let r = e.remote.as_ref().expect("a Linux server");
    let owed = Owed { brain, known, paths: changes.iter().map(|c| c.path.clone()).collect(), all: false, why: String::new() };
    let done = machine_with_send_back(&MachineSteps {
        begin_here: &|| {
            updateswap::machine_begin(&e.dir)?;
            owe(e, &owed)
        },
        hold: &|| {
            // (its unit as this version writes it first: the one that keeps it stopped meanwhile)
            if !crate::remote::service_current(r, &e.id)? {
                crate::servers::write_service(e)?;
            }
            crate::remote::update_hold(r, &e.id)
        },
        part: &|| machine_part(res, e, brain),
        finalize: &|| crate::remote::update_final(r, &e.id),
        end_here: &|| {
            updateswap::machine_end(&e.dir);
            paid(e);
        },
        undo_here: &|| updateswap::machine_undo(&e.dir),
        send_back: &|| send_back_owed(e),
    });
    if let Err(why) = &done {
        if owes(e) {
            note_why(e, why);
        }
    }
    done
}

/// A Linux server's machine part, made whole or put back (remote::UPDATE_MARK): noted here first
/// (what it changes, OWED), then the machine marked (its unit won't start the server meanwhile),
/// then the part, then the mark taken off (the one step that makes it final). If any of it fails,
/// this copy is put back (updateswap) and the last good version is sent to the machine again the
/// way an update goes (send_back), now, or once the machine answers (settle): until then the
/// server doesn't start. Both sides end as before the update, and it's offered again.
struct MachineSteps<'a> {
    begin_here: &'a dyn Fn() -> Result<(), String>,
    hold: &'a dyn Fn() -> Result<(), String>,
    part: &'a dyn Fn() -> Result<(), String>,
    finalize: &'a dyn Fn() -> Result<(), String>,
    end_here: &'a dyn Fn(),
    undo_here: &'a dyn Fn() -> Result<(), String>,
    /// Ok(false): sent again, but for the bot brain, which this app doesn't have (see send_back)
    send_back: &'a dyn Fn() -> Result<bool, String>,
}

fn machine_with_send_back(s: &MachineSteps) -> Result<(), String> {
    // (made final: tried twice, as an update put back for a dropped connection would be a shame)
    let done = (s.begin_here)().and_then(|_| (s.hold)()).and_then(|_| (s.part)()).and_then(|_| (s.finalize)().or_else(|_| (s.finalize)()));
    let why = match done {
        Ok(()) => {
            (s.end_here)();
            return Ok(());
        }
        Err(why) => why,
    };
    // (this copy first: it's what's sent)
    let back = (s.undo_here)().and_then(|_| (s.send_back)());
    Err(match back {
        Ok(true) => crate::i18n::Msg::new("setupApi.updateSentBack", "The update didn't go in on the server's machine, so the version it had before was sent to it again, and this copy is as it was too. It's offered again. {{reason}}").arg("reason", &why).en(),
        Ok(false) => crate::i18n::Msg::new("setupApi.updateSentBackNoBrain", "The update didn't go in on the server's machine. Its files were sent to it again as they were, but not its bot brain: this version of the app doesn't have the one it had, so the server may run with parts of the new one until the update goes in. It's offered again. {{reason}}").arg("reason", &why).en(),
        Err(back) => crate::i18n::Msg::new("setupApi.updateSendBackLater", "The update didn't go in on the server's machine. The version it had before is sent to it again as soon as it answers, and the server stays stopped until then. It's offered again. {{reason}} ({{back}})").arg("reason", &why).arg("back", &back).en(),
    })
}

/// A Linux server whose machine may not have the last good version (its machine's part of an update
/// began and wasn't made final): what to send it again. Kept here, beside the server's game folder
/// (never uploaded), so it outlasts the app; the app's own, never read from the machine.
const OWED: &str = ".update-send-back.json";

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
struct Owed {
    /// a new bot brain: the machine's own part of setup ran too
    brain: bool,
    /// the machine's bot brain was the one this copy's record names (false: an older update left it unknown)
    known: bool,
    /// what the update changed, relative to the server's folder
    paths: Vec<String>,
    /// not known what: every file sent again (a record that couldn't be read)
    #[serde(default)]
    all: bool,
    /// why it couldn't be sent yet, as last tried (shown with the server, also after the app restarts)
    #[serde(default, skip_serializing_if = "String::is_empty")]
    why: String,
}

/// The reason a send-back didn't go yet, kept with what's owed
fn note_why(e: &crate::servers::Entry, why: &str) {
    // (never a record brought back that was just paid)
    let _l = OWED_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(mut o) = owed(e) {
        o.why = why.chars().take(600).collect();
        let _ = crate::sys::write_atomic(&e.dir.join(OWED), serde_json::to_string(&o).unwrap_or_default().as_bytes());
    }
}

/// Why its last good version isn't back on its machine yet ("" when nothing's owed or no reason kept)
pub fn owed_why(e: &crate::servers::Entry) -> String {
    owed(e).map(|o| o.why).unwrap_or_default()
}

/// One change at a time to a server's owed record (noted, its reason kept, paid)
static OWED_LOCK: Mutex<()> = Mutex::new(());

fn owe(e: &crate::servers::Entry, o: &Owed) -> Result<(), String> {
    let _l = OWED_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    // (one still owed from before is kept in it: an update that goes in over it sends its own)
    let mut o = o.clone();
    if let Some(was) = owed(e) {
        o.brain |= was.brain;
        o.known &= was.known;
        o.all |= was.all;
        o.paths.extend(was.paths);
        if o.why.is_empty() {
            o.why = was.why;
        }
        o.paths.sort();
        o.paths.dedup();
    }
    crate::sys::write_atomic(&e.dir.join(OWED), serde_json::to_string(&o).unwrap_or_default().as_bytes()).map_err(|err| crate::i18n::Msg::new("servers.couldntNoteUpdateServers", "Couldn't note the update in the server's folder ({{reason}}).").arg("reason", &err).en())
}

fn owed(e: &crate::servers::Entry) -> Option<Owed> {
    // (one that can't be read is owed whole: everything sent again)
    let text = std::fs::read(e.dir.join(OWED)).ok()?;
    Some(serde_json::from_slice(&text).unwrap_or(Owed { brain: true, known: false, paths: vec![], all: true, why: String::new() }))
}

fn paid(e: &crate::servers::Entry) {
    let _l = OWED_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let _ = std::fs::remove_file(e.dir.join(OWED));
}

/// Sends a Linux server's machine the last good version again (OWED), after this copy was put back
/// as it was (updateswap): with a new bot brain, the server's part of setup again from its
/// foundation on with the pinned downloads it had (setup::foundation::LINUX_FOUNDATIONS, by this
/// copy's record) and every file over it, as an update sends them; the files the update changed,
/// as they are here now, and the ones it added removed there; then the machine's mark goes. All of
/// it as the game, in its sandbox, through the same uploads and setup any update uses: nothing runs
/// as root or outside the sandbox, and nothing read from the machine decides what's sent.
/// Ok(false): done, but for the bot brain, which this app doesn't have (an unknown version).
fn send_back_owed(e: &crate::servers::Entry) -> Result<bool, String> {
    let Some(o) = owed(e) else { return Ok(true) };
    let Some(r) = e.remote.as_ref() else {
        paid(e);
        return Ok(true);
    };
    let mut whole = true;
    if o.brain {
        let rec = setup::record::Record::open(&e.dir.join(&e.game));
        let had = rec.data.components.get("foundation").and_then(|i| i.get("version")).and_then(|v| v.as_str()).map(str::to_string);
        match had.as_deref().filter(|_| o.known).and_then(setup::foundation::linux_foundation) {
            Some(f) => crate::servers::foundation_again(e, f)?,
            None => whole = false,
        }
    }
    if o.all {
        crate::servers::send_all_again(e)?;
    }
    crate::servers::send_again(e, &o.paths)?;
    crate::remote::update_final(r, &e.id)?;
    if o.brain && whole {
        // (both sides have the bot brain they had: the update is offered again by its record)
        crate::servers::engine_update_done(e);
    }
    paid(e);
    Ok(whole)
}

/// A Linux server's update on its machine, as in 1.1: with a new bot brain the machine's own setup
/// again and every file sent, else what changed sent. One that fails isn't done: a new bot brain is
/// offered again (hold_engine_update_for), and files that weren't sent go up in the background.
/// (1.2.1: uploads in the sandbox.)
fn machine_part(res: &Path, e: &crate::servers::Entry, brain: bool) -> Result<(), String> {
    let r = if brain {
        crate::servers::update_files(e.clone(), Some(res.to_path_buf())).and_then(|job| {
            set_phase("machine", Some(&job));
            wait_job(&job)
        })
    } else {
        set_phase("uploading", None);
        crate::servers::sync(e, false).map(|_| ())
    };
    r.map_err(|why| crate::remote::problem(&why).unwrap_or(why))
}

fn edited(file: &str) -> String {
    crate::i18n::Msg::new("setupApi.updateEdited", "{{file}} was changed while the update was being prepared, so it didn't go in and nothing else was changed. It's tried again by itself, or press Update now.").arg("file", &file).en()
}

/// The updater for one server, on its own thread: checks it can go ahead, stops it if it's
/// running, puts the updates in, starts it again if it was running. False: another server's
/// update is going (asked again later).
fn run_update(res: PathBuf, id: String, force: bool, asked: bool) -> bool {
    let Some(e) = crate::servers::get(&id) else { return true };
    let state = crate::servers::view(&e)["state"].as_str().unwrap_or("").to_string();
    // (a machine not heard from yet: whether it's running isn't known, so not now)
    if state != "running" && state != "stopped" && state != "crashed" {
        return false;
    }
    let was_running = is_up(&e);
    // (claimed under the one lock: never two at once)
    if !updates(|u| {
        if u.now.is_some() {
            return false;
        }
        u.now = Some((id.clone(), was_running));
        u.phase = "preparing".into();
        u.wished = None;
        u.job.clear();
        u.queued.retain(|(q, _)| *q != id);
        true
    }) {
        return false;
    }
    std::thread::spawn(move || {
        // whatever happens (even a panic), the server isn't left marked as updating, and the
        // next one asked for goes
        struct Done(PathBuf);
        impl Drop for Done {
            fn drop(&mut self) {
                updates(|u| {
                    u.now = None;
                    u.held = false;
                    u.swapping = false;
                });
                drain_queue(&self.0);
            }
        }
        let _done = Done(res.clone());
        // (past the checks: its updates were prepared, or it was stopped for them)
        let mut tried = false;
        // (someone joined since it was looked at: it waits until it's empty again)
        let mut waits = false;
        let outcome = (|| -> Result<(), String> {
            let outdated = server_outdated(&res, &e);
            if outdated.is_empty() {
                return Ok(());
            }
            if crate::servers::unreachable(&id).is_some() {
                return Err("its machine isn't answering".into());
            }
            if setup::current().state == "running" {
                return Err("other setup was running".into());
            }
            // (one that didn't finish comes first: what it kept is the only good copy)
            // (started again first if it was running, so this one finds it as it should be)
            {
                let _l = SETTLING.lock().unwrap_or_else(|p| p.into_inner());
                match settle_parts(&e) {
                    Ok(Some(run)) => {
                        if run {
                            crate::servers::start_after_update(&id)?;
                        }
                        crate::updateswap::finish(&e.dir);
                    }
                    Ok(None) => {}
                    // its last good version couldn't be sent again (an old pinned download gone, a
                    // file that won't go up): this update goes in over it instead, sending what it
                    // changes, so the server isn't stuck; what's owed stays owed if it fails too
                    Err(why) if e.dir.join(OWED).exists() => {
                        let run = crate::updateswap::settle(&e.dir)?;
                        crate::diagnostics::log_error("server update", &format!("{}: going in over a send-back that didn't go: {why}", e.name));
                        // (it was running before: it runs again after this one, though it's stopped now)
                        if run == Some(true) {
                            updates(|u| u.wished = Some(true));
                        }
                        crate::updateswap::finish(&e.dir);
                    }
                    Err(why) => return Err(why),
                }
            }
            tried = true;
            // (a copy that's prepared and doesn't go in goes)
            struct Clean(PathBuf);
            impl Drop for Clean {
                fn drop(&mut self) {
                    crate::updateswap::clean(&self.0);
                }
            }
            let _clean = Clean(e.dir.clone());
            let (mut changes, mut unbuilt) = prepare(&res, &e, &outdated)?;
            // it's empty before it's stopped (looked at for ten minutes, then later again)
            let empty = || force || !is_up(&e) || people_on(&e) == Some(0);
            let until = std::time::Instant::now() + std::time::Duration::from_secs(600);
            while !empty() {
                if std::time::Instant::now() > until {
                    waits = true;
                    return Ok(());
                }
                set_phase("waiting", None);
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
            // (something it changes was changed meanwhile: prepared again from that, once)
            if crate::updateswap::edited(&e.dir, &changes).is_some() {
                (changes, unbuilt) = prepare(&res, &e, &outdated)?;
                if let Some(f) = crate::updateswap::edited(&e.dir, &changes) {
                    return Err(edited(&f));
                }
                if !empty() {
                    waits = true;
                    return Ok(());
                }
            }
            // from here Start and Stop wait for it. A start that's going already is let finish
            // (none begins after), so whether it's running is known for sure
            updates(|u| u.held = true);
            drop(crate::servers::STARTING.lock().unwrap_or_else(|p| p.into_inner()));
            let was_running = is_up(&e);
            updates(|u| {
                let run = u.wished.unwrap_or(was_running);
                if let Some(n) = u.now.as_mut() {
                    n.1 = run;
                }
            });
            let up = std::cell::Cell::new(false);
            set_phase(if was_running { "stopping" } else { "installing" }, None);
            let went = update_steps(
                was_running,
                &|| updating(&id) == Some(true),
                &UpdateSteps {
                    note: &|| crate::updateswap::begin(&e.dir, updating(&id) == Some(true)),
                    stop: &|| {
                        crate::servers::stop_now(&id);
                        for _ in 0..60 {
                            if crate::servers::view(&e)["state"] != "running" {
                                return Ok(());
                            }
                            std::thread::sleep(std::time::Duration::from_secs(1));
                        }
                        Err(crate::i18n::Msg::new("servers.updateStillRunning", "The server's program didn't end, so the update didn't go in and nothing was changed. Stop the server, then press Update now.").en())
                    },
                    free: &|| crate::servers::wait_files_free(&e, &changes, std::time::Duration::from_secs(30)),
                    put_in: &|| put_in(&res, &e, &outdated, &changes),
                    start: &|| {
                        up.set(true);
                        updates(|u| {
                            u.phase = "starting".into();
                            u.job.clear();
                        });
                        // (whatever didn't go in is put back before it starts, here and on its
                        // machine: one whose last good version couldn't be sent again yet stays stopped)
                        crate::updateswap::settle(&e.dir)?;
                        if e.dir.join(OWED).exists() {
                            send_back_owed(&e)?;
                        }
                        // (its port can take a moment to be free)
                        let mut r = crate::servers::start_after_update(&id);
                        for _ in 0..2 {
                            if r.is_err() {
                                std::thread::sleep(std::time::Duration::from_secs(3));
                                r = crate::servers::start_after_update(&id);
                            }
                        }
                        r
                    },
                    done: &|| {
                        // (not while it isn't settled: the copy is the only good one; nor while its
                        // machine is owed the last good version, so whether it was running is kept)
                        if crate::updateswap::settle(&e.dir).is_ok() && !e.dir.join(OWED).exists() {
                            crate::updateswap::finish(&e.dir);
                        }
                    },
                },
            );
            // Start or Stop pressed since it was decided: that one, until nothing new is (then they
            // do what they say at once again)
            loop {
                let want = updates(|u| {
                    let want = u.now.as_ref().is_some_and(|n| n.1);
                    if want == up.get() {
                        u.held = false;
                    }
                    want
                });
                if want == up.get() {
                    break;
                }
                up.set(want);
                if want {
                    let _ = crate::updateswap::settle(&e.dir).and_then(|_| crate::servers::start_after_update(&id));
                } else {
                    crate::servers::stop_now(&id);
                }
            }
            went?;
            after_update(&res, &e, &outdated);
            // (a plugin that didn't build kept its old version: said as this update's error, never quietly)
            if let Some(why) = unbuilt_error(&unbuilt) {
                return Err(why);
            }
            // (still the same versions after a run that said it worked: counted as failed, so
            // it isn't tried every few minutes)
            if server_outdated(&res, &e) == outdated {
                return Err("its parts were still the old versions afterwards".into());
            }
            Ok(())
        })();
        match outcome {
            Ok(()) if waits => {
                // (asked for: it keeps its place. By itself: the next round looks again)
                if asked {
                    updates(|u| u.queued.push((id.clone(), false)));
                }
            }
            Ok(()) => {
                updates(|u| u.errors.remove(&id));
                let _ = std::fs::remove_file(failed_path(&e));
            }
            Err(why) => {
                crate::diagnostics::log_error("server update", &format!("{}: {why}", e.name));
                updates(|u| u.failed_at.insert(id.clone(), std::time::Instant::now()));
                // (a check that said not now isn't counted: nothing was stopped or changed)
                if tried {
                    updates(|u| u.errors.insert(id.clone(), why));
                    note_update_failed(&e);
                }
            }
        }
    });
    true
}

/// What's left once a server's updates are in: the admins' list in users.ini as after any setup,
/// and the maps its parts come with (while it plays on)
fn after_update(res: &Path, e: &crate::servers::Entry, outdated: &[String]) {
    crate::admins::sync_users_file(&e.dir.join(&e.game));
    let Ok(install) = find_install(&e.dir.to_string_lossy()) else { return };
    let store = store_for(crate::servers::game_for(&e.id, || None), &install.hl, &e.game, true);
    setup::component_maps(&install, res, &e.game, outdated, store);
}

/// Whether a server is up: it says so, or (on this computer) its program runs without answering,
/// as one hung, changing maps, or with another console password does
fn is_up(e: &crate::servers::Entry) -> bool {
    crate::servers::view(e)["state"] == "running" || crate::servers::process_alive(e)
}

/// The next server asked for, if nothing is updating and no setup is running. One that wasn't
/// said to go ahead with people on is asked about again (someone may have joined): it waits.
fn drain_queue(res: &Path) {
    if setup::current().state == "running" {
        return;
    }
    if updates(|u| u.now.is_some()) {
        return;
    }
    // (the first that can go: one with people on that wasn't forced waits, the rest don't)
    let queue = updates(|u| u.queued.clone());
    for (id, force) in queue {
        let Some(e) = crate::servers::get(&id) else {
            updates(|u| u.queued.retain(|(q, _)| *q != id));
            continue;
        };
        if !force && is_up(&e) && people_on(&e) != Some(0) {
            continue;
        }
        if run_update(res.to_path_buf(), id, force, true) {
            return;
        }
    }
}

/// The servers list's "Update now": at once if nobody's on (or the person said so), queued if
/// another update or setup is going, else the number of people playing for the app to ask about
/// ("people": null when the server didn't say).
pub fn apply_updates(st: &Shared, id: &str, force: bool) -> Result<Value, String> {
    let res = resources(st)?;
    let e = crate::servers::get(id).ok_or("That server isn't there any more.")?;
    if updating(id).is_some() {
        return Ok(json!({"ok": true}));
    }
    // (asked again with the go-ahead: the queued one gets it)
    if queued(id) {
        if force {
            updates(|u| u.queued.iter_mut().filter(|(q, _)| q == id).for_each(|(_, f)| *f = true));
        }
        return Ok(json!({"ok": true, "queued": true}));
    }
    let state = crate::servers::view(&e)["state"].as_str().unwrap_or("").to_string();
    if state != "running" && state != "stopped" && state != "crashed" {
        return Err(format!("{} isn't ready for that yet. Try again in a moment.", e.name));
    }
    if server_outdated(&res, &e).is_empty() {
        return Err("It's up to date.".into());
    }
    if crate::servers::unreachable(id).is_some() {
        return Err(format!("{} isn't answering, so its updates wait until it is.", e.name));
    }
    if !force && is_up(&e) {
        match people_on(&e) {
            Some(0) => {}
            people => return Ok(json!({"ok": false, "people": people})),
        }
    }
    let busy = setup::current().state == "running" || !run_update(res, id.to_string(), force, true);
    if busy {
        updates(|u| u.queued.push((id.to_string(), force)));
        return Ok(json!({"ok": true, "queued": true}));
    }
    Ok(json!({"ok": true}))
}

/// Every few minutes: the queue first, then one server with updates waiting, its updates on,
/// reachable, and nobody playing (stopped, or only bots) gets them. Never while setup runs.
pub fn auto_update_loop(st: Shared) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(5 * 60));
            let Ok(res) = resources(&st) else { continue };
            settle_all();
            if setup::current().state == "running" || updates(|u| u.now.is_some()) {
                continue;
            }
            drain_queue(&res);
            if updates(|u| u.now.is_some()) {
                continue;
            }
            for e in crate::servers::load() {
                if e.auto_update == Some(false) || server_outdated(&res, &e).is_empty() || crate::servers::unreachable(&e.id).is_some() {
                    continue;
                }
                let failed = updates(|u| u.failed_at.get(&e.id).copied());
                if failed.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(3600)) {
                    continue;
                }
                // (failed after it was stopped: much later, then not by itself; see retry_due)
                if !retry_due(update_failures(&e), unix_now()) {
                    continue;
                }
                let state = crate::servers::view(&e)["state"].as_str().unwrap_or("").to_string();
                // (setting up, failed or checking: not now)
                if state != "running" && state != "stopped" {
                    continue;
                }
                if is_up(&e) && people_on(&e) != Some(0) {
                    continue;
                }
                if run_update(res.clone(), e.id.clone(), false, false) {
                    break;
                }
            }
        });
    });
}
