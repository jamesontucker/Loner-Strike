//! The order model: a small model on this computer that reads what people say or type to the bots
//! when the game's own phrase matching doesn't (gm_botchat asks it; "however you word it"). It
//! doesn't need AI Conversation or voice commands; it's an optional download (the Bots page).
//!
//! ls-intent (app/intent-agent, shipped with the app) runs it, only while a game on this computer
//! is hosting a map; gm_orders_model tells the game where ("127.0.0.1:<port>"). A server on a Linux
//! machine gets its own with its voice commands (voice.rs).
//!
//! Testing: LONER_STRIKE_ORDERS_MODEL names a local .gguf, so one can be tried before it's uploaded.

use crate::app_api::{edit_settings, load_settings};
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Loner-Strike's fine-tune of Qwen3 0.6B (Apache 2.0), on its mirror
pub const FILE: &str = "loner-orders-1-Q4_K_M.gguf";
pub const URL: &str = "https://dl.lonerstrike.com/models/loner-orders-1-Q4_K_M.gguf";
pub const SHA: &str = "0000000000000000000000000000000000000000000000000000000000000000";
pub const BYTES: u64 = 400_000_000;
/// How sure it has to be of an order
pub const GATE: &str = "0.8";
/// The one before it (1.0 to 1.1): deleted
const OLD_FILE: &str = "gemma3-270m-ls-intent-1-Q4_K_M.gguf";

struct Running {
    child: Child,
    port: u16,
    ready: bool,
    started: Instant,
}

#[derive(Default)]
struct Runner {
    run: Option<Running>,
    /// it didn't work: why (tried again with the next game, or when it's switched)
    failed: Option<String>,
    /// games told where it is, and when that was last checked
    told: HashMap<String, (String, Instant)>,
    /// a download going (bytes so far), or why the last one failed
    download: Option<u64>,
    download_error: Option<String>,
}

static RUN: Mutex<Option<Runner>> = Mutex::new(None);

fn with_run<T>(f: impl FnOnce(&mut Runner) -> T) -> T {
    f(RUN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Runner::default))
}

fn download_path() -> PathBuf {
    crate::localdata::dir("voice").join(FILE)
}

fn local_file() -> Option<PathBuf> {
    std::env::var_os("LONER_STRIKE_ORDERS_MODEL").map(PathBuf::from).filter(|p| p.is_file())
}

fn model() -> Option<PathBuf> {
    local_file().or_else(|| Some(download_path()).filter(|p| std::fs::metadata(p).is_ok_and(|m| m.len() == BYTES)))
}

/// Switched on, for this computer's games (and for Linux servers' voice setups).
pub fn on() -> bool {
    load_settings().orders_model
}

fn start(model: &std::path::Path) -> Result<Running, String> {
    let gone = || crate::i18n::Msg::new("orders.programMissing", "A part of Loner-Strike is missing. Reinstalling the app should fix it.").en();
    let exe = crate::voice::program("ls-intent", "intent-agent").ok_or_else(gone)?;
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).and_then(|l| l.local_addr()).map_err(|e| e.to_string())?.port();
    let mut cmd = crate::sys::command(&exe);
    cmd.arg("--model").arg(model).args(["--port", &port.to_string(), "--threads", "2", "--gate", GATE]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let child = cmd.spawn().map_err(|_| gone())?;
    crate::sys::tie_to_app(&child);
    Ok(Running { child, port, ready: false, started: Instant::now() })
}

/// Starts, checks or stops it to match what's wanted now, and tells the games.
fn tick(st: &Shared) {
    let on = on();
    let games = if on || with_run(|r| r.run.is_some() || !r.told.is_empty()) { crate::smartchat::hosted(st) } else { Vec::new() };
    let file = model().filter(|_| on && !games.is_empty());
    let addr = with_run(|r| {
        let Some(file) = file else {
            if let Some(x) = r.run.take() {
                crate::sys::stop_child(x.child, Duration::from_secs(1));
            }
            if games.is_empty() {
                r.failed = None;
            }
            return String::new();
        };
        if let Some(x) = r.run.as_mut() {
            if !matches!(x.child.try_wait(), Ok(None)) {
                r.run = None;
                r.failed = Some(crate::i18n::Msg::new("orders.stopped", "It stopped unexpectedly.").en());
            } else if !x.ready {
                // (it listens once the model's loaded)
                x.ready = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], x.port).into(), Duration::from_millis(200)).is_ok();
                if !x.ready && x.started.elapsed() > Duration::from_secs(90) {
                    if let Some(x) = r.run.take() {
                        crate::sys::stop_child(x.child, Duration::from_secs(1));
                    }
                    r.failed = Some(crate::i18n::Msg::new("orders.slow", "It took too long to load.").en());
                }
            }
        }
        if r.run.is_none() && r.failed.is_none() {
            match start(&file) {
                Ok(x) => r.run = Some(x),
                Err(e) => r.failed = Some(e),
            }
        }
        r.run.as_ref().filter(|x| x.ready).map(|x| format!("127.0.0.1:{}", x.port)).unwrap_or_default()
    });
    // the games: asked every 10 s (a map change may reset it), told when it differs
    with_run(|r| r.told.retain(|k, _| games.iter().any(|(id, _)| id == k)));
    for (id, g) in &games {
        let known = with_run(|r| r.told.get(id).cloned());
        match &known {
            None if addr.is_empty() => continue,
            Some((a, at)) if *a == addr && at.elapsed() < Duration::from_secs(10) => continue,
            _ => {}
        }
        // (an older plugin without it is left alone)
        if crate::smartchat::read_cvar(g, "gm_orders_model").is_some_and(|now| now != addr) {
            let _ = g.rcon.send(&format!("gm_orders_model \"{addr}\""));
        }
        with_run(|r| {
            if addr.is_empty() {
                r.told.remove(id);
            } else {
                r.told.insert(id.clone(), (addr.clone(), Instant::now()));
            }
        });
    }
}

/// Every 2 seconds, from app start; nothing to do while it's off.
pub fn watch(st: Shared) {
    std::thread::spawn(move || {
        let _ = std::fs::remove_file(crate::localdata::dir("voice").join(OLD_FILE));
        loop {
            std::thread::sleep(Duration::from_secs(2));
            if on() || with_run(|r| r.run.is_some() || !r.told.is_empty()) {
                tick(&st);
            }
        }
    });
}

/// When the app quits.
pub fn shutdown(st: &Shared) {
    let (run, told) = with_run(|r| (r.run.take(), std::mem::take(&mut r.told)));
    if let Some(x) = run {
        crate::sys::stop_child(x.child, Duration::from_secs(1));
    }
    if !told.is_empty() {
        for (_, g) in crate::smartchat::hosted(st).into_iter().filter(|(id, _)| told.contains_key(id)) {
            let _ = g.rcon.send("gm_orders_model \"\"");
        }
    }
}

// ---- the Bots page -----------------------------------------------------------------------

fn status() -> Value {
    let on = on();
    with_run(|r| {
        json!({
            "enabled": on,
            "downloaded": model().is_some(),
            "local": local_file().is_some(),
            "size": BYTES,
            "percent": r.download.map(|n| (n * 100 / BYTES).min(100)),
            "download_error": r.download_error,
            "state": if !on { "off" } else if let Some(x) = &r.run { if x.ready { "ready" } else { "starting" } } else if r.failed.is_some() { "failed" } else { "waiting" },
            "reason": r.failed,
        })
    })
}

/// Downloads it in the background, and switches it on when it's done.
fn download() {
    let going = with_run(|r| {
        let going = r.download.is_some();
        r.download.get_or_insert(0);
        r.download_error = None;
        going
    });
    if going {
        return;
    }
    std::thread::spawn(|| {
        let res = crate::smartchat::runtime::download(URL, SHA, &download_path(), "the order model", &|n| with_run(|r| r.download = Some(n)));
        if res.is_ok() {
            edit_settings(|s| s.orders_model = true);
        }
        with_run(|r| {
            r.download = None;
            r.download_error = res.err();
            r.failed = None;
        });
    });
}

#[derive(Deserialize)]
struct SetReq {
    enabled: bool,
}

type Answer = (StatusCode, Json<Value>);
type Computer = Option<axum::Extension<crate::server::OnComputer>>;
type Phone = Option<axum::Extension<crate::server::OnPhone>>;

fn refused(headers: &HeaderMap, on: &Computer, phone: &Phone) -> Option<Answer> {
    (!from_panel(headers) || !crate::server::owner(on, phone)).then(|| (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))))
}

async fn api_status() -> Json<Value> {
    Json(status())
}

/// On (downloading it first when it isn't here) or off.
async fn api_set(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<SetReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    if req.enabled && model().is_none() {
        download();
    } else {
        edit_settings(|s| s.orders_model = req.enabled);
        with_run(|r| r.failed = None);
    }
    (StatusCode::OK, Json(status()))
}

async fn api_remove(headers: HeaderMap, on: Computer, phone: Phone) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    edit_settings(|s| s.orders_model = false);
    let _ = tokio::task::spawn_blocking(|| {
        // (stopped first: Windows can't delete a file in use)
        if let Some(x) = with_run(|r| r.run.take()) {
            crate::sys::stop_child(x.child, Duration::from_secs(2));
        }
        let _ = std::fs::remove_file(download_path());
    })
    .await;
    (StatusCode::OK, Json(status()))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/orders", get(api_status)).route("/api/orders/set", post(api_set)).route("/api/orders/remove", post(api_remove))
}
