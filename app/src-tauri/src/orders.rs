//! The order model: a small model on this computer that reads what people say or type to the bots
//! when the game's own phrase matching doesn't (gm_botchat asks it). Nothing to set up and no
//! switch of its own: it comes with bot voice commands or AI Conversation (whichever is downloaded
//! first brings it, in its size), and runs for the games that have either on. Missing or broken,
//! nothing is said: orders just go to the phrase matching.
//!
//! ls-intent (app/intent-agent, shipped with the app) runs it, only while such a game is hosting a
//! map; gm_orders_model tells the game where ("127.0.0.1:<port>"). A server on a Linux machine gets
//! its own with its voice commands (voice.rs).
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
    /// it didn't work (tried again with the next game)
    failed: bool,
    /// games told where it is, and when that was last checked
    told: HashMap<String, (String, Instant)>,
    /// a download of its own going (bytes so far)
    download: Option<u64>,
}

static RUN: Mutex<Option<Runner>> = Mutex::new(None);

fn with_run<T>(f: impl FnOnce(&mut Runner) -> T) -> T {
    f(RUN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Runner::default))
}

fn download_path() -> PathBuf {
    crate::localdata::dir("order-model").join(FILE)
}

fn local_file() -> Option<PathBuf> {
    std::env::var_os("LONER_STRIKE_ORDERS_MODEL").map(PathBuf::from).filter(|p| p.is_file())
}

fn model() -> Option<PathBuf> {
    local_file().or_else(|| Some(download_path()).filter(|p| std::fs::metadata(p).is_ok_and(|m| m.len() == BYTES)))
}

/// It's on the mirror (its checksum is known).
pub fn offered() -> bool {
    !SHA.starts_with("00000000")
}

pub fn here() -> bool {
    model().is_some()
}

/// What it adds to a download of voice commands or AI Conversation: its size, nothing once it's here.
pub fn extra_bytes() -> u64 {
    if offered() && !here() { BYTES } else { 0 }
}

/// Downloads it with voice commands or AI Conversation. Those work without it: a failure is only logged.
pub fn fetch_along(progress: &dyn Fn(u64)) {
    if extra_bytes() == 0 {
        return;
    }
    if let Err(e) = crate::smartchat::runtime::download(URL, SHA, &download_path(), "the order model", progress) {
        eprintln!("order model: {e}");
    }
}

/// Neither voice commands nor AI Conversation is downloaded any more: it goes too.
pub fn drop_if_unused() {
    if !crate::voice::installed() && !crate::smartchat::any_model() {
        remove();
    }
}

fn remove() {
    // (stopped first: Windows can't delete a file in use)
    if let Some(x) = with_run(|r| r.run.take()) {
        crate::sys::stop_child(x.child, Duration::from_secs(2));
    }
    let _ = std::fs::remove_file(download_path());
}

/// Games hosting here that have voice commands or AI Conversation on.
fn games(st: &Shared) -> Vec<(String, std::sync::Arc<crate::game::Game>)> {
    let servers = crate::servers::load();
    let play = load_settings().smart_chat || crate::playvoice::is_on();
    crate::smartchat::hosted(st)
        .into_iter()
        .filter(|(id, _)| if id == "local" { play } else { servers.iter().any(|e| e.id == *id && (e.chatty.enabled || e.voice.enabled)) })
        .collect()
}

/// Something on this computer has voice commands or AI Conversation on.
fn wanted() -> bool {
    load_settings().smart_chat || crate::playvoice::is_on() || crate::servers::load().iter().any(|e| e.remote.is_none() && (e.chatty.enabled || e.voice.enabled))
}

fn start(model: &std::path::Path) -> Option<Running> {
    let exe = crate::voice::program("ls-intent", "intent-agent")?;
    let port = std::net::TcpListener::bind(("127.0.0.1", 0)).ok()?.local_addr().ok()?.port();
    let mut cmd = crate::sys::command(&exe);
    cmd.arg("--model").arg(model).args(["--port", &port.to_string(), "--threads", "2", "--gate", GATE]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let child = cmd.spawn().ok()?;
    crate::sys::tie_to_app(&child);
    Some(Running { child, port, ready: false, started: Instant::now() })
}

/// Starts, checks or stops it to match what's wanted now, and tells the games.
fn tick(st: &Shared) {
    let hosted = crate::smartchat::hosted(st);
    let games = games(st);
    let file = model().filter(|_| !games.is_empty());
    let addr = with_run(|r| {
        let Some(file) = file else {
            if let Some(x) = r.run.take() {
                crate::sys::stop_child(x.child, Duration::from_secs(1));
            }
            if games.is_empty() {
                r.failed = false;
            }
            return String::new();
        };
        if let Some(x) = r.run.as_mut() {
            if !matches!(x.child.try_wait(), Ok(None)) {
                r.run = None;
                r.failed = true;
            } else if !x.ready {
                // (it listens once the model's loaded)
                x.ready = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], x.port).into(), Duration::from_millis(200)).is_ok();
                if !x.ready && x.started.elapsed() > Duration::from_secs(90) {
                    if let Some(x) = r.run.take() {
                        crate::sys::stop_child(x.child, Duration::from_secs(1));
                    }
                    r.failed = true;
                }
            }
        }
        if r.run.is_none() && !r.failed {
            r.run = start(&file);
            r.failed = r.run.is_none();
        }
        r.run.as_ref().filter(|x| x.ready).map(|x| format!("127.0.0.1:{}", x.port)).unwrap_or_default()
    });
    // the games: asked every 10 s (a map change may reset it), told when it differs
    with_run(|r| r.told.retain(|k, _| hosted.iter().any(|(id, _)| id == k)));
    for (id, g) in &hosted {
        // (one with both switched off is told there's nothing to ask)
        let addr = if games.iter().any(|(x, _)| x == id) { addr.clone() } else { String::new() };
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

/// Every 2 seconds, from app start; nothing to do while it isn't here or nothing wants it.
pub fn watch(st: Shared) {
    std::thread::spawn(move || {
        let _ = std::fs::remove_file(crate::localdata::dir("voice").join(OLD_FILE));
        loop {
            std::thread::sleep(Duration::from_secs(2));
            if (here() && wanted()) || with_run(|r| r.run.is_some() || !r.told.is_empty()) {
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

// ---- the AI & voice tab -------------------------------------------------------------------

/// One line in the folded model section, and the one question for someone who had voice commands
/// or AI Conversation before it came with them.
fn status() -> Value {
    let (offered, here) = (offered(), here());
    let percent = with_run(|r| r.download).map(|n| (n * 100 / BYTES).min(100));
    json!({
        "shown": here || (offered && wanted()),
        "downloaded": here,
        "local": local_file().is_some(),
        "size": BYTES,
        "percent": percent,
        // (in the voice section when that's installed, else AI Conversation's)
        "place": if crate::voice::installed() { "voice" } else { "ai" },
        "ask": offered && !here && percent.is_none() && wanted() && (crate::voice::installed() || crate::smartchat::any_model()) && !load_settings().orders_asked,
    })
}

/// Downloads it on its own, in the background.
fn download() {
    let going = with_run(|r| {
        let going = r.download.is_some();
        r.download.get_or_insert(0);
        going
    });
    if going {
        return;
    }
    std::thread::spawn(|| {
        fetch_along(&|n| with_run(|r| r.download = Some(n)));
        with_run(|r| {
            r.download = None;
            r.failed = false;
        });
    });
}

#[derive(Deserialize)]
struct GetReq {
    /// yes: download it; no: not asked again
    yes: bool,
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

async fn api_get(headers: HeaderMap, on: Computer, phone: Phone, Json(req): Json<GetReq>) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    edit_settings(|s| s.orders_asked = true);
    if req.yes && extra_bytes() > 0 {
        download();
    }
    (StatusCode::OK, Json(status()))
}

async fn api_remove(headers: HeaderMap, on: Computer, phone: Phone) -> Answer {
    if let Some(no) = refused(&headers, &on, &phone) {
        return no;
    }
    edit_settings(|s| s.orders_asked = true);
    let _ = tokio::task::spawn_blocking(remove).await;
    (StatusCode::OK, Json(status()))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/orders", get(api_status)).route("/api/orders/get", post(api_get)).route("/api/orders/remove", post(api_remove))
}
