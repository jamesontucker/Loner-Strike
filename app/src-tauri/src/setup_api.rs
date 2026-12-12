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
    match tokio::task::spawn_blocking(move || setup::scan(&res)).await {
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
}

/// The app window only: installing and removing change the game's files, so a phone
/// can watch (scan, job) but not start them.
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/setup/install", post(install))
        .route("/api/setup/use-our-brain", post(use_our_brain))
        .route("/api/setup/uninstall", post(uninstall))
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

    /// A Linux server's machine part with a put-back, as it happened: `keep` Some(kept) or None (fails);
    /// the part and the final step ok or not; the put-back there ok or not
    fn machine(keep: Option<bool>, part_ok: bool, final_ok: bool, back_ok: bool) -> (Result<(), String>, Vec<&'static str>) {
        let log = std::cell::RefCell::new(Vec::new());
        let say = |w: &'static str| log.borrow_mut().push(w);
        let r = super::machine_with_put_back(&super::MachineSteps {
            begin_here: &|| {
                say("mark here");
                Ok(())
            },
            keep: &|| {
                say("keep there");
                keep.ok_or_else(|| "no space".to_string())
            },
            part: &|| {
                say("part");
                if part_ok { Ok(()) } else { Err("the connection dropped".into()) }
            },
            finalize: &|| {
                say("final");
                if final_ok { Ok(()) } else { Err("no answer".into()) }
            },
            put_back: &|| {
                say("put back there");
                if back_ok { Ok(()) } else { Err("no answer".into()) }
            },
            end_here: &|| say("end here"),
            undo_here: &|| {
                say("put back here");
                Ok(())
            },
        });
        (r, log.into_inner())
    }

    /// 2.0: a Linux server's update is whole on its machine and here, or put back on both
    #[test]
    fn a_machine_part_goes_in_whole_or_is_put_back_on_both_sides() {
        let (r, did) = machine(Some(true), true, true, true);
        assert!(r.is_ok());
        assert_eq!(did, ["mark here", "keep there", "part", "final", "end here"]);
        // the part fails: put back there, then here; offered again
        let (r, did) = machine(Some(true), false, true, true);
        assert!(r.as_ref().unwrap_err().contains("put back as it was there and here") && r.unwrap_err().contains("the connection dropped"));
        assert_eq!(did, ["mark here", "keep there", "part", "put back there", "put back here"]);
        // the final step can't be done (twice): never left to be put back at a later start alone
        let (r, did) = machine(Some(true), true, false, true);
        assert!(r.is_err());
        assert_eq!(did, ["mark here", "keep there", "part", "final", "final", "put back there", "put back here"]);
        // the machine doesn't answer for the put-back: it puts it back before its next start
        let (r, did) = machine(Some(true), false, true, false);
        assert!(r.unwrap_err().contains("before the server starts again"));
        assert_eq!(did, ["mark here", "keep there", "part", "put back there", "put back here"]);
        // no copy could be kept: nothing changed there, this copy goes back, no part
        let (r, did) = machine(None, true, true, true);
        assert_eq!(r, Err("no space".into()));
        assert_eq!(did, ["mark here", "keep there", "put back here"]);
        // a machine without the game's limits: as before 2.0
        let (r, did) = machine(Some(false), false, true, true);
        assert_eq!(r, Err("the connection dropped".into()));
        assert_eq!(did, ["mark here", "keep there", "end here", "part"]);
    }

    /// On a real machine (a bench, never someone's server): LS_BENCH_HOST, LS_BENCH_USER, LS_BENCH_KEY
    /// (LS_BENCH_PORT), and a server's folder there at loner-strike/servers/ls-putback-bench (a copy
    /// of a CS 1.6 server). Its unit is written as the app writes it. Then an update is (1) broken
    /// part way: put back there and here, the server starts as it was; (2) cut off with the app
    /// "closed": the unit puts it back at the next start, settling puts this copy back; (3) whole:
    /// it stays. Each time the machine's files and this copy's are compared.
    /// `cargo test put_back_on_a_real_machine -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn put_back_on_a_real_machine() {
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
        // its unit as the app writes it (unit 12: the put-back before any start)
        let args: Vec<String> = ["-game", "cstrike", "-port", "27993", "+ip", "127.0.0.1", "+sv_lan", "1", "+maxplayers", "8", "+map", "de_dust2"].iter().map(|s| s.to_string()).collect();
        let code = remote::exec_script(&r, &remote::service_sh(id, "cstrike", &args, ""), |_| {}).unwrap();
        assert_eq!(code, 0, "unit written");
        assert!(remote::service_current(&r, id).unwrap());
        let answers = || {
            for _ in 0..20 {
                std::thread::sleep(std::time::Duration::from_secs(3));
                let a = out("python3 -IS -c 'import socket\ns=socket.socket(socket.AF_INET,socket.SOCK_DGRAM);s.settimeout(2)\ntry:\n s.sendto(b\"\\xff\\xff\\xff\\xffTSource Engine Query\\x00\",(\"127.0.0.1\",27993));d=s.recv(4096)\n if d[4:5]==b\"A\": s.sendto(b\"\\xff\\xff\\xff\\xffTSource Engine Query\\x00\"+d[5:9],(\"127.0.0.1\",27993));d=s.recv(4096)\n print(\"UP\" if d[4:5]==b\"I\" else \"NO\")\nexcept Exception: print(\"NO\")'");
                if a == "UP" {
                    return true;
                }
            }
            false
        };
        // (one an earlier, cut-off run of this left there: put back first, as its unit would)
        remote::update_put_back(&r, id).unwrap();
        let _ = remote::systemctl(&r, id, "stop");
        // the files the update changes, as the machine has them now (this computer's copy)
        const FILES: &[&str] = &["cstrike/motd.txt", "cstrike/addons/amxmodx/configs/plugins.ini", "cstrike/server.cfg"];
        const ADDED: &str = "cstrike/addons/amxmodx/configs/ls-putback-added.ini";
        let local = std::env::temp_dir().join(format!("ls-putback-real-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&local);
        let mut old = vec![];
        for f in FILES {
            let b = remote::read_file_opt(&r, &format!("{srv}/{f}")).unwrap().unwrap_or_default();
            let p = local.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, &b).unwrap();
            old.push(b);
        }
        let machine_is = |new: bool| -> bool {
            FILES.iter().zip(&old).all(|(f, o)| {
                let now = remote::read_file_opt(&r, &format!("{srv}/{f}")).unwrap().unwrap_or_default();
                // (an upload writes text files with Linux line ends: compared without CRs)
                let lf = |b: &[u8]| b.iter().copied().filter(|c| *c != b'\r').collect::<Vec<u8>>();
                if new { lf(&now) == lf(&[o.as_slice(), b"\n// ls-putback-bench\n"].concat()) } else { now == *o }
            }) && remote::read_file_opt(&r, &format!("{srv}/{ADDED}")).unwrap().is_some() == new
        };
        let local_is = |new: bool| -> bool {
            FILES.iter().zip(&old).all(|(f, o)| {
                let now = std::fs::read(local.join(f)).unwrap();
                if new { now == [o.as_slice(), b"\n// ls-putback-bench\n"].concat() } else { now == *o }
            }) && local.join(ADDED).exists() == new
        };
        // an update prepared here (each file with a line more, one file added) and swapped in here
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
            let paths: Vec<String> = c.iter().map(|c| c.path.clone()).collect();
            super::machine_with_put_back(&super::MachineSteps {
                begin_here: &|| us::machine_begin(&local),
                keep: &|| remote::update_keep(&r, id, "cstrike", &paths, false),
                part,
                finalize: &|| remote::update_final(&r, id),
                put_back: &|| remote::update_put_back(&r, id),
                end_here: &|| us::machine_end(&local),
                undo_here: &|| us::machine_undo(&local),
            })
        };
        let _ = remote::systemctl(&r, id, "stop");
        assert!(machine_is(false));

        // 1. broken part way: the files go up, then a piece through a link out of the server's
        // folder is refused (the app's own check), so the machine's part fails
        let c = prepare();
        out(&format!("rm -rf {srv}/cstrike/ls-putback-out && ln -s /tmp {srv}/cstrike/ls-putback-out"));
        let broken = steps(&c, &|| {
            send()?;
            assert!(machine_is(true), "the new files went up before it broke");
            std::fs::create_dir_all(local.join("cstrike/ls-putback-out")).unwrap();
            std::fs::write(local.join("cstrike/ls-putback-out/x.cfg"), b"x").unwrap();
            let r2 = remote::upload_dir_with(&r, &local.join("cstrike"), &format!("{srv}/cstrike"), &|rel| rel.starts_with("ls-putback-out"), &|_, _| {}).map(|_| ());
            let _ = std::fs::remove_dir_all(local.join("cstrike/ls-putback-out"));
            r2
        });
        println!("1. broken: {broken:?}");
        assert!(broken.as_ref().is_err_and(|e| e.contains("put back as it was there and here")), "{broken:?}");
        assert!(machine_is(false), "1: the machine is as before");
        assert!(local_is(false), "1: this copy is as before");
        assert_eq!(out(&format!("ls -A {srv} | grep -c ls-update || true")), "0");
        us::finish(&local);
        remote::systemctl(&r, id, "start").unwrap();
        assert!(answers(), "1: the server comes back up");
        remote::systemctl(&r, id, "stop").unwrap();
        out(&format!("rm -f {srv}/cstrike/ls-putback-out"));

        // 2. the app "closes" in the middle of the machine's part (or the machine reboots): the
        // unit puts it back before the next start, and settling here puts this copy back
        let c = prepare();
        let paths: Vec<String> = c.iter().map(|c| c.path.clone()).collect();
        us::machine_begin(&local).unwrap();
        assert!(remote::update_keep(&r, id, "cstrike", &paths, false).unwrap());
        send().unwrap();
        assert!(machine_is(true));
        remote::systemctl(&r, id, "start").unwrap();
        assert!(answers(), "2: the server starts");
        assert!(machine_is(false), "2: put back by its unit before it started");
        assert_eq!(us::settle(&local), Ok(Some(false)));
        assert!(local_is(false), "2: this copy settled back too");
        us::finish(&local);
        remote::systemctl(&r, id, "stop").unwrap();

        // 3. whole: it stays, through a restart
        let c = prepare();
        let whole = steps(&c, &|| send());
        assert_eq!(whole, Ok(()));
        assert!(machine_is(true) && local_is(true));
        us::finish(&local);
        remote::systemctl(&r, id, "start").unwrap();
        assert!(answers(), "3: the server starts updated");
        assert!(machine_is(true), "3: nothing put back");
        remote::systemctl(&r, id, "stop").unwrap();
        // (the bench's files as they were)
        for (f, o) in FILES.iter().zip(&old) {
            remote::write_in(&r, &format!("{srv}/{f}"), o).unwrap();
        }
        remote::remove_in(&r, &[format!("{srv}/{ADDED}")]).unwrap();
        let _ = std::fs::remove_dir_all(&local);
        println!("PUT-BACK PROOF PASSED");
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
    if !crate::updateswap::pending(&e.dir) {
        return Ok(());
    }
    let _l = SETTLING.lock().unwrap_or_else(|p| p.into_inner());
    if updating(&e.id).is_some() {
        return Ok(());
    }
    crate::updateswap::settle(&e.dir)?;
    // (starting it is what's left: that's being done)
    crate::updateswap::finish(&e.dir);
    Ok(())
}

/// When the app opens, and every few minutes after (a machine that was away, a file that was in
/// use): updates that didn't finish are settled, and a server that was running runs again.
pub fn settle_at_open() {
    std::thread::spawn(settle_all);
}

fn settle_all() {
    for e in crate::servers::load().into_iter().filter(|e| e.ready) {
        let _l = SETTLING.lock().unwrap_or_else(|p| p.into_inner());
        if updating(&e.id).is_some() {
            continue;
        }
        if !crate::updateswap::pending(&e.dir) {
            crate::updateswap::clean(&e.dir);
            continue;
        }
        let r = crate::updateswap::settle(&e.dir).and_then(|run| {
            // (kept until it's started: the app could close again before)
            if run == Some(true) {
                crate::servers::start_after_update(&e.id)?;
            }
            crate::updateswap::finish(&e.dir);
            Ok(())
        });
        if let Err(why) = r {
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
        })
    };
    if e.remote.is_none() {
        swap()?;
        crate::servers::engine_update_done(e);
        return Ok(());
    }
    // a new bot brain: noted before the copy here changes, so if the machine doesn't follow, the
    // plugins for it aren't sent there and the update is offered again
    if brain { crate::servers::hold_engine_update_for(e, swap)? } else { swap()? }
    let r = e.remote.as_ref().expect("a Linux server");
    let paths: Vec<String> = changes.iter().map(|c| c.path.clone()).collect();
    machine_with_put_back(&MachineSteps {
        begin_here: &|| updateswap::machine_begin(&e.dir),
        keep: &|| crate::remote::update_keep(r, &e.id, &e.game, &paths, brain),
        part: &|| machine_part(res, e, brain),
        finalize: &|| crate::remote::update_final(r, &e.id),
        put_back: &|| crate::remote::update_put_back(r, &e.id),
        end_here: &|| updateswap::machine_end(&e.dir),
        undo_here: &|| {
            updateswap::machine_undo(&e.dir)?;
            crate::servers::forget_uploaded(e, &crate::remote::keep_paths(&e.game, &paths, brain));
            Ok(())
        },
    })
}

/// A Linux server's machine part, made whole or not at all (remote::UPDATE_KEEP): its machine keeps
/// a copy of what it changes first, and the copy here is noted as waiting for it; then the part, and
/// its machine's copy goes (the one step that makes it final). If any of it fails, the machine puts
/// its copy back (now, or at its next start if it can't be reached) and the copy here is put back
/// too, so both are as before the update and it's offered again.
struct MachineSteps<'a> {
    begin_here: &'a dyn Fn() -> Result<(), String>,
    /// Ok(false): the machine can't keep one (no limits there): the part goes as before 2.0
    keep: &'a dyn Fn() -> Result<bool, String>,
    part: &'a dyn Fn() -> Result<(), String>,
    finalize: &'a dyn Fn() -> Result<(), String>,
    put_back: &'a dyn Fn() -> Result<(), String>,
    end_here: &'a dyn Fn(),
    undo_here: &'a dyn Fn() -> Result<(), String>,
}

fn machine_with_put_back(s: &MachineSteps) -> Result<(), String> {
    (s.begin_here)()?;
    let kept = match (s.keep)() {
        Ok(k) => k,
        Err(why) => {
            // (nothing changed on the machine: the copy here goes back to it)
            return Err(match (s.undo_here)() {
                Ok(()) => why,
                Err(here) => format!("{why} {here}"),
            });
        }
    };
    if !kept {
        (s.end_here)();
        return (s.part)();
    }
    // (made final: tried twice, as an update put back for a dropped connection would be a shame)
    let done = (s.part)().and_then(|_| (s.finalize)().or_else(|_| (s.finalize)()));
    match done {
        Ok(()) => {
            (s.end_here)();
            Ok(())
        }
        Err(why) => {
            let there = (s.put_back)();
            let here = (s.undo_here)();
            let mut msg = match there {
                Ok(()) => crate::i18n::Msg::new("setupApi.updatePutBackMachine", "The update didn't go in on the server's machine, so it was put back as it was there and here. It's offered again. {{reason}}").arg("reason", &why).en(),
                Err(_) => crate::i18n::Msg::new("setupApi.updatePutBackAtStart", "The update didn't go in on the server's machine. It's put back as it was before the server starts again (the machine didn't answer now), and here already. It's offered again. {{reason}}").arg("reason", &why).en(),
            };
            if let Err(h) = here {
                msg = format!("{msg} {h}");
            }
            Err(msg)
        }
    }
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
                if crate::updateswap::pending(&e.dir) {
                    if crate::updateswap::settle(&e.dir)? == Some(true) {
                        crate::servers::start_after_update(&id)?;
                    }
                    crate::updateswap::finish(&e.dir);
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
                        // (whatever didn't go in is put back before it starts)
                        crate::updateswap::settle(&e.dir)?;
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
                        // (not while it isn't settled: the copy is the only good one)
                        if crate::updateswap::settle(&e.dir).is_ok() {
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
