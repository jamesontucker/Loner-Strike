//! The local web server behind the app window, and behind a phone on the same Wi-Fi.
//!
//! - 127.0.0.1:<port> serves the app window: no password, but only requests addressed
//!   to our own host name get in (a web page can point its domain at 127.0.0.1).
//! - With phone access on, a second listener on the LAN needs the access token
//!   (from the QR code), after which a cookie keeps the phone signed in.
//!
//! Routes: panel_api (the game: state, commands, maps...) and app_api (updates, phone).

use crate::game::Game;
use axum::extract::{Request, State};
use axum::http::{header, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::Router;
use rust_embed::RustEmbed;
use std::sync::{Arc, Mutex, OnceLock, RwLock};

/// The built React UI (app/ui/dist), compiled into the app.
#[derive(RustEmbed)]
#[folder = "../ui/dist/"]
struct Ui;

tokio::task_local! {
    /// The dedicated server a request is about (X-Target header or ?target=), if any.
    static TARGET: Option<Arc<Game>>;
}

pub struct AppState {
    /// The player's own game (CS 1.6 or Condition Zero). Requests for a dedicated
    /// server name it with X-Target instead (see with_target).
    pub current: RwLock<Option<Arc<Game>>>,
    /// Host names the app window's listener answers to (127.0.0.1 / localhost).
    pub hosts: RwLock<Vec<String>>,
    /// Host names the phone listener answers to (this computer's LAN address).
    pub lan_hosts: RwLock<Vec<String>>,
    /// Phone access token, kept between runs so a saved QR keeps working.
    pub token: RwLock<String>,
    pub app: OnceLock<tauri::AppHandle>,
    pub phone: Mutex<crate::app_api::Phone>,
}

pub type Shared = Arc<AppState>;

impl AppState {
    /// The game this request is about: the server it names, else the player's own game.
    /// (Read it before spawn_blocking: the request's target doesn't follow into other threads.)
    pub fn game(&self) -> Option<Arc<Game>> {
        TARGET.try_with(|t| t.clone()).ok().flatten().or_else(|| self.local_game())
    }

    /// The player's own game, whatever the request is about.
    pub fn local_game(&self) -> Option<Arc<Game>> {
        self.current.read().unwrap().clone()
    }

    /// Switches the player's own game (CS 1.6 / Condition Zero).
    pub fn set_game(&self, g: Option<Arc<Game>>) {
        if let Some(g) = &g {
            g.sharing.retarget(&g.data, g.port);
            // admins/VIPs whose time ran out leave users.ini
            crate::admins::sync(g);
            // its secret files under names the game never serves
            crate::gamesecrets::ready_game(&g.dir);
            // backups: this game's folder may be kept and written (safety.rs)
            crate::safety::use_game(g);
            // the pickers' imports: what an agent's question about one works out against
            if g.remote.is_none() {
                crate::tools::assetimport::note_game(&g.hl, &g.name);
            }
            // a plugin pack change the app was closed in the middle of: put back (pluginpack.rs)
            crate::pluginpack::recover_now(g);
        }
        *self.current.write().unwrap() = g;
    }
}

/// The app window's key for this run (2.0 security review). The Host check stops web pages, but any
/// program on this computer, another account's included, can reach 127.0.0.1. The window opens
/// SIGNIN with the key, which keeps it as a cookie (HttpOnly, SameSite=Strict, as the phone's), and
/// every /api/ request on this listener needs it, but for the game's own (POST /api/botchat/reply,
/// JSON only) and the app's own requests made in-process (MCP: InProcess). Not set (tests, or the
/// window on a dev server, LONER_UI_URL): not asked.
static LOCAL_KEY: OnceLock<String> = OnceLock::new();

/// Where the window starts: `SIGNIN?k=<key>` keeps the key and goes on to the app's page
pub const SIGNIN: &str = "/ls-signin";
const LOCAL_COOKIE: &str = "ls_local";

pub fn set_local_key(key: String) {
    let _ = LOCAL_KEY.set(key);
}

/// Set on a request the app makes to its own routes in-process (never by anything from outside)
#[derive(Clone, Copy)]
pub struct InProcess;

fn same_secret(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// Whether a request on the local listener may go on, by the run's key (None: it may)
fn local_key_refusal(req: &Request, key: &str) -> Option<Response> {
    let path = req.uri().path();
    if path == SIGNIN {
        let given = req.uri().query().unwrap_or("").split('&').find_map(|p| p.strip_prefix("k=")).unwrap_or("");
        if !same_secret(given, key) {
            return Some((StatusCode::FORBIDDEN, "forbidden").into_response());
        }
        let cookie = format!("{LOCAL_COOKIE}={key}; Path=/; HttpOnly; SameSite=Strict");
        return Some((StatusCode::SEE_OTHER, [(header::LOCATION, "/".to_string()), (header::SET_COOKIE, cookie), (header::CACHE_CONTROL, "no-store".to_string())]).into_response());
    }
    // (SEC-L4) every route but the UI's own files: the API, and the map pictures (/thumb/, which
    // look a map up on GameBanana); the one exception, the match report the game's MOTD window
    // opens (it can't send the key), only as a GET of a report token's shape (career::feel)
    let api = path.starts_with("/api/") && !(path == "/api/botchat/reply" && req.method() == axum::http::Method::POST);
    let motd = req.method() == axum::http::Method::GET && path.strip_prefix("/career-report/").is_some_and(|t| t.len() == 32 && t.bytes().all(|b| b.is_ascii_alphanumeric()));
    let needs = api || path.starts_with("/thumb/") || (path.starts_with("/career-report") && !motd);
    if !needs || req.extensions().get::<InProcess>().is_some() {
        return None;
    }
    let has = req.headers().get_all(header::COOKIE).iter().filter_map(|c| c.to_str().ok()).flat_map(|c| c.split(';')).filter_map(|p| p.trim().strip_prefix(LOCAL_COOKIE).and_then(|r| r.strip_prefix('='))).any(|v| same_secret(v, key));
    (!has).then(|| (StatusCode::FORBIDDEN, axum::Json(serde_json::json!({"error": "forbidden"}))).into_response())
}

/// The app window's listener (127.0.0.1): only requests addressed to our own local
/// host names get in (a web page can point its own domain at 127.0.0.1), and with this run's
/// key (LOCAL_KEY).
async fn guard_local(State(st): State<Shared>, mut req: Request, next: Next) -> Response {
    let host = host_of(&req);
    if !st.hosts.read().unwrap().contains(&host) {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    if let Some(key) = LOCAL_KEY.get().filter(|k| !k.is_empty()) {
        if let Some(no) = local_key_refusal(&req, key) {
            return no;
        }
    }
    // handlers shared with the phone listener can tell the app window apart
    req.extensions_mut().insert(OnComputer);
    next.run(req).await
}

/// Set on requests from the app window (the local listener), never on the phone's.
#[derive(Clone, Copy)]
pub struct OnComputer;

/// Set on requests from the owner's signed-in phone (the LAN listener), only once its token
/// checked out. Never set by the app window's guard or the sharing listener's (helpers).
#[derive(Clone, Copy)]
pub struct OnPhone;

/// Whether a request is the owner's: the app window, or their signed-in phone. A helper
/// (shared control) is neither. For what the phone may do as well as the computer; the
/// handler still refuses the phone what stays on the computer (deleting, making servers...).
pub fn owner(on: &Option<axum::Extension<OnComputer>>, phone: &Option<axum::Extension<OnPhone>>) -> bool {
    on.is_some() || phone.is_some()
}

/// How long a phone stays signed in without using the page (renewed on every request it makes)
const PHONE_COOKIE_DAYS: u64 = 30;
/// Different wrong codes an address may try in PHONE_TRIES_WINDOW before it has to wait
const PHONE_TRIES_MAX: usize = 10;
const PHONE_TRIES_WINDOW: u64 = 600;
/// Addresses whose wrong codes are remembered at once
const PHONE_TRIES_KEEP: usize = 4096;
/// The first wait (doubling with each one after, up to PHONE_WAIT_MAX); forgotten after a quiet hour
const PHONE_WAIT_FIRST: u64 = 60;
const PHONE_WAIT_MAX: u64 = 3600;

/// Wrong codes from one address: the different ones it tried lately (hashed), when it may try
/// again, and how many waits it had in a row
#[derive(Default)]
struct PhoneTries {
    wrong: Vec<(u64, u64)>,
    /// its last wrong code (the oldest go first when the table is full)
    last: u64,
    wait_until: u64,
    waits: u32,
    last_wait: u64,
}

type PhoneTable = std::collections::HashMap<std::net::IpAddr, PhoneTries>;
static PHONE_TRIES: Mutex<Option<PhoneTable>> = Mutex::new(None);

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Seconds an address has to wait before its next code is even looked at (0: none)
fn phone_wait(ip: std::net::IpAddr, now: u64) -> u64 {
    let g = PHONE_TRIES.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().map_or(0, |m| phone_wait_in(m, ip, now))
}

fn phone_wait_in(m: &PhoneTable, ip: std::net::IpAddr, now: u64) -> u64 {
    m.get(&ip).map_or(0, |t| t.wait_until.saturating_sub(now))
}

/// A wrong code from an address. Only different codes count: a phone left with an old cookie
/// (after "Sign out all phones") sends the same one again and again and is never shut out of
/// scanning the new code. Too many different ones and the address waits, longer each time.
fn phone_wrong(ip: std::net::IpAddr, given: &[&str], now: u64) {
    let mut g = PHONE_TRIES.lock().unwrap_or_else(|e| e.into_inner());
    phone_wrong_in(g.get_or_insert_with(PhoneTable::new), ip, given, now);
}

fn phone_wrong_in(m: &mut PhoneTable, ip: std::net::IpAddr, given: &[&str], now: u64) {
    use std::hash::{Hash, Hasher};
    m.retain(|_, t| now < t.wait_until || t.wrong.iter().any(|(_, at)| now < at + PHONE_TRIES_WINDOW) || now < t.last_wait + PHONE_WAIT_MAX);
    // (full: make room by the address that tried last longest ago, never one that's waiting while
    // another isn't, and never by forgetting everyone: filling the table resets nobody's wait)
    while !m.contains_key(&ip) && m.len() >= PHONE_TRIES_KEEP {
        let Some(old) = m.iter().min_by_key(|(_, t)| (now < t.wait_until, t.wait_until, t.last)).map(|(k, _)| *k) else { break };
        m.remove(&old);
    }
    let t = m.entry(ip).or_default();
    t.last = now;
    t.wrong.retain(|(_, at)| now < at + PHONE_TRIES_WINDOW);
    if t.waits > 0 && now >= t.last_wait + PHONE_WAIT_MAX {
        t.waits = 0;
    }
    for code in given {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        code.hash(&mut h);
        let h = h.finish();
        if !t.wrong.iter().any(|(x, _)| *x == h) {
            t.wrong.push((h, now));
        }
    }
    if t.wrong.len() >= PHONE_TRIES_MAX {
        t.wait_until = now + (PHONE_WAIT_FIRST << t.waits.min(6)).min(PHONE_WAIT_MAX);
        t.waits += 1;
        t.last_wait = now;
        t.wrong.clear();
    }
}

/// The phone listener (LAN): always needs the token, whatever the request says
/// about itself, and only answers to the phone address.
async fn guard_lan(State(st): State<Shared>, mut req: Request, next: Next) -> Response {
    let host = host_of(&req);
    if !st.lan_hosts.read().unwrap().contains(&host) {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    // never open without a real key (an empty one would match "ls_token=")
    let token = st.token.read().unwrap().clone();
    if token.len() < 16 {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    // (the listener is served with each connection's address; without one, all share one count)
    let ip = req.extensions().get::<axum::extract::ConnectInfo<std::net::SocketAddr>>().map_or(std::net::IpAddr::from([0, 0, 0, 0]), |c| c.0.ip());
    let now = now_secs();
    let wait = phone_wait(ip, now);
    if wait > 0 {
        // (not even looked at while it waits: guessing gets nothing)
        let mins = wait.div_ceil(60);
        return (StatusCode::TOO_MANY_REQUESTS, [(header::RETRY_AFTER, wait.to_string())], format!("Too many wrong codes from this device. Wait {mins} minute{} and scan the QR code in Loner-Strike's Settings again.", if mins == 1 { "" } else { "s" })).into_response();
    }
    // One code a request: the address's (?t=, from the QR code), else the cookie's. A phone that
    // scans a new code still has the old cookie, so the address wins and the cookie isn't looked
    // at. Two different codes in one place is a guesser's request: refused and each one counted,
    // never compared (each compare would be a free guess).
    let distinct = |vals: Vec<&str>| {
        let mut v: Vec<String> = vals.into_iter().map(String::from).collect();
        v.sort();
        v.dedup();
        v
    };
    let cookies = distinct(req.headers().get_all(header::COOKIE).iter().filter_map(|c| c.to_str().ok()).flat_map(|c| c.split(';')).filter_map(|p| p.trim().strip_prefix("ls_token=")).collect());
    let queries = distinct(req.uri().query().map(|q| q.split('&').filter_map(|p| p.strip_prefix("t=")).collect()).unwrap_or_default());
    let candidate = match (queries.as_slice(), cookies.as_slice()) {
        ([q], _) => Some(q.as_str()),
        ([], [c]) => Some(c.as_str()),
        ([], []) => None,
        _ => {
            let all: Vec<&str> = queries.iter().chain(cookies.iter()).map(String::as_str).collect();
            // (each different code counts as a wrong try: a long list is a wait at once)
            phone_wrong(ip, &all, now);
            return (StatusCode::FORBIDDEN, "One code at a time. Scan the QR code in Loner-Strike's Settings to connect.").into_response();
        }
    };
    // (compared in constant time, as the window's key and the MCP token are)
    let ok = candidate.is_some_and(|v| same_secret(v, &token));
    if !ok {
        if let Some(v) = candidate.filter(|v| !v.is_empty()) {
            phone_wrong(ip, &[v], now);
        }
        // a phone opening the page: a readable page instead of one bare line
        let page = req.method() == axum::http::Method::GET && matches!(req.uri().path(), "/" | "/index.html");
        if page {
            return (StatusCode::FORBIDDEN, axum::response::Html(SIGNED_OUT_PAGE)).into_response();
        }
        return (StatusCode::FORBIDDEN, "Scan the QR code in Loner-Strike's Settings to connect.").into_response();
    }
    // signed in: the owner's phone (handlers that allow it check owner())
    req.extensions_mut().insert(OnPhone);
    let mut res = next.run(req).await;
    // (HttpOnly: the page's own scripts never need it, so nothing on the page can read it. It lasts
    // PHONE_COOKIE_DAYS from the phone's last request: a phone in use stays signed in, a lost one
    // that's never used again is signed out on its own.)
    let c = format!("ls_token={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}", PHONE_COOKIE_DAYS * 86400);
    if let Ok(v) = c.parse() {
        res.headers_mut().insert(header::SET_COOKIE, v);
    }
    res
}

/// What a phone sees when it isn't signed in (a new code, or never scanned).
const SIGNED_OUT_PAGE: &str = r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>Loner-Strike</title>
<style>html,body{height:100%;margin:0}body{display:grid;place-items:center;padding:24px;box-sizing:border-box;background:#3e4637;color:#d8ded3;font:500 17px/1.45 "Barlow Semi Condensed","Avenir Next Condensed","Arial Narrow",system-ui,sans-serif;text-align:center}
main{max-width:420px;background:#4c5844;padding:22px 24px;border-radius:3px;box-shadow:inset 1px 1px 0 rgba(136,145,128,.55),inset -1px -1px 0 #292c21}h1{margin:0 0 10px;font-size:22px;color:#c4b550}p{margin:0;color:#c2c9b7}</style></head>
<body><main><h1>Not signed in</h1><p>This phone isn't signed in any more. Scan the QR code in Settings on the computer.</p></main></body></html>"#;

fn host_of(req: &Request) -> String {
    req.headers().get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("").to_lowercase()
}

/// Whether a change request (POST) may write the server's files, so a server on another
/// machine needs a sync after it. Requests that only talk to the game over RCON (a game
/// command, a kick, a match button) or touch nothing of the server's (AI Conversation runs on
/// this computer) don't.
pub(crate) fn writes_files(path: &str) -> bool {
    !matches!(path, "/api/cmd" | "/api/admins/kick" | "/api/scrim/action") && !path.starts_with("/api/smartchat") && !path.starts_with("/api/botchat") && !path.starts_with("/api/backup/")
}

/// A request naming a dedicated server (X-Target: <id>, or ?target=<id> for images)
/// runs with that server as its game.
async fn with_target(req: Request, next: Next) -> Response {
    // a save waits while a server's update is swapped in (seconds), whoever's it is (the app's
    // pages, a studio, an AI agent, a helper): many write a server's files without naming it here
    let waits = req.method() == axum::http::Method::POST && {
        let p = req.uri().path();
        writes_files(p) && !["/start", "/stop", "/restart"].iter().any(|x| p.ends_with(x))
    };
    if waits && !crate::setup_api::swapped(std::time::Duration::from_secs(60)).await {
        return (StatusCode::OK, axum::Json(serde_json::json!({"error": crate::servers::UPDATING_BUSY.en()}))).into_response();
    }
    let header = req.headers().get("x-target").and_then(|v| v.to_str().ok()).map(String::from);
    let query = req.uri().query().and_then(|q| q.split('&').find_map(|p| p.strip_prefix("target=").map(String::from)));
    // a server a friend shared with you (control::client): the app window's requests for it
    // go to the owner's app, which decides what you may do there
    if req.extensions().get::<OnComputer>().is_some() {
        let p = req.uri().path();
        // a path that names a server decides by itself (one of yours stays here even with a
        // shared server open); only a path naming none goes by the open server
        let path_id = p.strip_prefix("/api/servers/").and_then(|r| r.split('/').next()).filter(|id| !id.is_empty());
        let named = match path_id {
            Some(id) => crate::control::client::is_shared(id).then(|| id.to_string()),
            None => header.clone().or(query.clone()).filter(|t| crate::control::client::is_shared(t)),
        };
        if let Some(id) = named {
            // this app's own business (its info, setup, the list): answered here, for your game
            if !crate::control::client::about_the_server(p) {
                return next.run(req).await;
            }
            // (a change goes to the owner's app as yours only from the app's own pages: a web page
            // can send a plain POST here, but never the X-Panel header, 2.0 security review)
            if req.method() != axum::http::Method::GET && !crate::panel_api::from_panel(req.headers()) {
                return (StatusCode::FORBIDDEN, axum::Json(serde_json::json!({"error": "forbidden"}))).into_response();
            }
            let (parts, body) = req.into_parts();
            let pq = parts.uri.path_and_query().map(|x| x.as_str().to_string()).unwrap_or_default();
            return crate::control::client::forward(id, parts.method, pq, parts.headers, body).await;
        }
    }
    // the server list and per-server routes name their server in the path: they never
    // depend on (or fail because of) the one that's open
    let path = req.uri().path();
    let by_path = path == "/api/servers" || path.starts_with("/api/servers/") || path.starts_with("/api/backup/");
    let post = req.method() == axum::http::Method::POST;
    // a request that edits a list shared between servers passes the edit on
    // (a helper's change stays on the server they were given: it isn't passed to the owner's
    // other servers or game)
    let helper = req.extensions().get::<crate::control::Helper>().is_some();
    let list = if post && !helper { crate::lists::list_for(path) } else { None };
    let Some(id) = header.or(query).filter(|t| !t.is_empty() && t != "local" && !by_path) else {
        let res = next.run(req).await;
        // the player's own game: a list it shares with servers goes to them
        if let Some(list) = list.filter(|_| res.status().is_success()) {
            tokio::task::spawn_blocking(move || crate::lists::after_change("local", list));
        }
        return res;
    };
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') || id.len() > 48 {
        return (StatusCode::BAD_REQUEST, axum::Json(serde_json::json!({"error": crate::i18n::Msg::new("fastdl.unknownServer", "Unknown server.").en()}))).into_response();
    }
    // nothing changes on a server while a backup is put back on it
    if post && writes_files(path) && crate::backup::restoring_server(&id) {
        return (StatusCode::OK, axum::Json(serde_json::json!({"error": crate::backup::RESTORING_SERVER_BUSY}))).into_response();
    }
    let id2 = id.clone();
    let writes_files = writes_files(path);
    let (game, being_made) = tokio::task::spawn_blocking(move || {
        let g = crate::servers::game_for(&id, || None);
        // (there, but not ready yet: a new server being set up, or one being made again)
        let made = g.is_none() && crate::servers::get(&id).is_some_and(|e| !e.ready);
        (g, made)
    })
    .await
    .unwrap_or((None, false));
    if being_made {
        return setting_up_reply(path);
    }
    match game {
        Some(g) => {
            let remote = g.remote.is_some();
            let res = TARGET.scope(Some(g), next.run(req)).await;
            // a server on another machine: a change made here goes up to it
            if post && res.status().is_success() {
                tokio::task::spawn_blocking(move || {
                    // a list it shares goes to the others first, then a server on another
                    // machine gets the change uploaded
                    if let Some(list) = list {
                        crate::lists::after_change(&id2, list);
                    }
                    // (plain game commands only talk to the game: nothing to send)
                    if remote && writes_files {
                        crate::servers::sync_settings(&id2);
                        crate::hltv::refresh_remote(&id2);
                    }
                });
            }
            res
        }
        None => (StatusCode::NOT_FOUND, axum::Json(serde_json::json!({"online": false, "error": crate::i18n::Msg::new("server.serverIsntMoreIsnt", "That server isn't there any more, or isn't set up yet.").en(), "reason": crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en()}))).into_response(),
    }
}

/// The answer for a server that's being set up (H2, c13 Arch bench: its page said "Lost contact
/// with Loner-Strike, restart the app" while its setup ran, because the live check got a 404). The
/// live check gets a plain "not running, setting up"; anything else about the server says it's
/// being set up and to wait.
pub(crate) fn setting_up_reply(path: &str) -> Response {
    let why = crate::i18n::Msg::new("server.beingSetUp", "This server is being set up. It can start once setup finishes.").en();
    if path == "/api/state" {
        return (StatusCode::OK, axum::Json(serde_json::json!({"online": false, "setting_up": true, "reason": why}))).into_response();
    }
    (StatusCode::CONFLICT, axum::Json(serde_json::json!({"online": false, "setting_up": true, "error": why, "reason": why}))).into_response()
}

/// Serves the UI files; unknown paths get index.html (the app routes on the client).
/// Text files go gzipped to a browser that takes it (a phone on Wi-Fi gets the bundle
/// at a fraction of its size).
async fn ui(uri: Uri, headers: axum::http::HeaderMap) -> Response {
    let mut res = ui_file(uri, headers).await;
    // (the app's page is never shown inside another page: a web page can't put it in a frame and
    // have the person click its buttons, 2.0 security review)
    res.headers_mut().insert(header::X_FRAME_OPTIONS, axum::http::HeaderValue::from_static("DENY"));
    res.headers_mut().insert(header::CONTENT_SECURITY_POLICY, axum::http::HeaderValue::from_static("frame-ancestors 'none'; object-src 'none'; base-uri 'self'"));
    res
}

async fn ui_file(uri: Uri, headers: axum::http::HeaderMap) -> Response {
    let path = uri.path().trim_start_matches('/');
    let file = if path.is_empty() { "index.html" } else { path };
    let (file, f) = match Ui::get(file) {
        Some(f) => (file, f),
        // an old build's file (a page left open across an update): say so, so the page
        // can reload, instead of answering with the HTML page
        None if file.starts_with("assets/") => return (StatusCode::NOT_FOUND, "not found").into_response(),
        // an API path this listener doesn't serve (computer-only, asked from a phone):
        // say so, so the page can explain, instead of answering with the HTML page
        None if file.starts_with("api/") => return (StatusCode::FORBIDDEN, axum::Json(serde_json::json!({"error": "forbidden"}))).into_response(),
        None => match Ui::get("index.html") {
            Some(f) => ("index.html", f),
            None => return (StatusCode::NOT_FOUND, "The app's pages are missing. Rebuild the UI (npm run build in app/ui).").into_response(),
        },
    };
    let mime = f.metadata.mimetype().to_string();
    // only Vite's hashed build files never change; everything else (logo, icons) may
    let cache = if file.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
    let gzip_ok = headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.split(',').any(|e| e.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case("gzip")));
    let vary = (header::VARY, "accept-encoding".to_string());
    if gzip_ok && compressible(&mime) {
        match gzipped(file, &f.data) {
            Some(gz) => ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, cache.to_string()), (header::CONTENT_ENCODING, "gzip".to_string()), vary], gz).into_response(),
            None => ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, cache.to_string()), vary], f.data).into_response(),
        }
    } else {
        ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, cache.to_string()), vary], f.data).into_response()
    }
}

/// Text worth compressing (pictures and fonts already are).
fn compressible(mime: &str) -> bool {
    mime.starts_with("text/") || mime.contains("javascript") || mime.contains("json") || mime.contains("svg") || mime.contains("xml")
}

/// An embedded file gzipped, made once on first ask and kept with a fingerprint of what it
/// was made from: a release's files never change, but a dev build reads them from disk and
/// a rebuilt page must not be answered with the old one. None if it doesn't get smaller.
fn gzipped(file: &str, data: &[u8]) -> Option<axum::body::Bytes> {
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    use std::io::Write;
    static GZ: Mutex<Option<HashMap<String, (u64, Option<axum::body::Bytes>)>>> = Mutex::new(None);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut h);
    let print = h.finish();
    if let Some((p, v)) = GZ.lock().unwrap().as_ref().and_then(|m| m.get(file)) {
        if *p == print {
            return v.clone();
        }
    }
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    let gz = enc.write_all(data).and_then(|_| enc.finish()).ok().filter(|g| g.len() + 64 < data.len()).map(axum::body::Bytes::from);
    GZ.lock().unwrap().get_or_insert_with(HashMap::new).insert(file.to_string(), (print, gz.clone()));
    gz
}

/// Which listener a router is for decides its guard (never the request's own headers).
#[derive(Clone, Copy, PartialEq)]
pub enum Listener {
    Local,
    Lan,
    /// friends' Loner-Strike helping run a shared server (control/): TLS, their key, their role
    Share,
}

pub fn router(state: Shared, listener: Listener) -> Router {
    crate::lists::init(&state);
    crate::career::talk::init(&state);
    let routes = Router::new()
        .merge(crate::practice::routes())
        .merge(crate::playcoach::routes())
        .merge(crate::panel_api::routes())
        .merge(crate::app_api::routes())
        .merge(crate::lists::routes())
        .merge(crate::admins::routes())
        .merge(crate::setup_api::routes())
        .merge(crate::servers::routes())
        .merge(crate::crashes::routes()) // MCP: crash tracking
        .merge(crate::hltv::routes())
        .merge(crate::voice::routes())
        .merge(crate::features::routes()) // 2.0 onboarding: the chooser, Downloads & features, the download icon
        .merge(crate::smartchat::linux::routes())
            .merge(crate::botvoice::linux::routes())
        .merge(crate::webstatus::routes())
        .merge(crate::servercontent::routes())
        .merge(crate::botsprays::routes())
        .merge(crate::welcome::routes())
        .merge(crate::extras::routes())
        .merge(crate::modevote::routes())
        .merge(crate::chatwords::routes())
        .merge(crate::scrim::routes())
        .merge(crate::career::routes())
        .merge(crate::botfriends::routes())
        .merge(crate::botmemory::routes())
        .merge(crate::savedbases::routes())
        .merge(crate::modetables::routes())
        .merge(crate::overlay::routes())
        .merge(crate::careernotify::routes()) // Career's notifications: settings, recent, next nights
        .merge(crate::community::routes())
        .merge(crate::deeplink::routes()) // P5: loner-strike:// links
        .merge(crate::prefs::routes())
        .merge(crate::deck::routes())
        .merge(crate::plugins::routes())
        .merge(crate::sounds::routes())
        .merge(crate::saved::routes())
        .merge(crate::roles::routes()) // MCP: community roles (owner, or a shared-control Admin for applications)
        .fallback(ui);
    // X-Target is applied after the computer-only routes are merged (a layer only covers
    // routes already there), and the listener's guard stays outermost
    let routes = match listener {
        Listener::Local => owner_routes(routes)
            .merge(crate::setup_api::local_routes())
            .merge(crate::app_api::local_routes())
            .merge(crate::servers::local_routes())
            .merge(crate::mapcopy::local_routes())
            .merge(crate::tools::local_routes())
            .merge(crate::hltv::local_routes())
            .merge(crate::prefs::local_routes())
            .merge(crate::deck::local_routes())
            .merge(crate::backup::local_routes())
            .merge(crate::plugins::local_routes())
            .merge(crate::sounds::local_routes())
            .merge(crate::botvoice::micspam::local_routes())
            .merge(crate::extras::local_routes())
            .merge(crate::fastdl::local_routes())
            .merge(crate::browser::routes())
            .merge(crate::smartchat::local_routes())
            .merge(crate::playvoice::routes())
            .merge(crate::control::local_routes())
            .merge(crate::mcp::local_routes())
            .merge(crate::share::local_routes())
            .merge(crate::safety::routes())
            .merge(crate::career::local_routes())
            // a POST that kept a backup says so (X-LS-Undo), for the page's "Undo"
            .layer(middleware::from_fn(crate::safety::mark_saves))
            .layer(middleware::from_fn(crate::diagnostics::log_errors))
            .layer(middleware::from_fn(with_target))
            .layer(middleware::from_fn_with_state(state.clone(), guard_local)),
        Listener::Lan => owner_routes(routes)
            .layer(middleware::from_fn(crate::diagnostics::log_errors))
            .layer(middleware::from_fn(with_target))
            .layer(middleware::from_fn_with_state(state.clone(), guard_lan)),
        // only the shared routes (never the computer's), and the guard decides each request
        Listener::Share => routes
            .merge(crate::control::share_routes())
            .layer(middleware::from_fn(crate::diagnostics::log_errors))
            .layer(middleware::from_fn(with_target))
            .layer(middleware::from_fn_with_state(state.clone(), crate::control::guard)),
    };
    routes.with_state(state)
}

/// Routes for the owner on the app window and on their signed-in phone, never the sharing
/// listener (helpers): each handler checks owner() as well.
fn owner_routes(routes: Router<Shared>) -> Router<Shared> {
    routes
        .merge(crate::servers::owner_routes())
        .merge(crate::navs::owner_routes())
        .merge(crate::smartchat::owner_routes())
            .merge(crate::orders::routes())
            .merge(crate::botvoice::live::routes())
            .merge(crate::botvoice::micspam::routes())
}

pub async fn serve(state: Shared, listener: std::net::TcpListener) {
    listener.set_nonblocking(true).ok();
    let listener = tokio::net::TcpListener::from_std(listener).expect("listener");
    axum::serve(listener, router(state, Listener::Local)).await.ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// H2 (c13 Arch bench): a server being set up answers the live check as "setting up" (200, not
    /// online), so its page shows its setup instead of "Lost contact with Loner-Strike"
    #[tokio::test]
    async fn a_server_being_set_up_says_so() {
        let body = |r: Response| async move { serde_json::from_slice::<serde_json::Value>(&axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap()).unwrap() };
        let r = setting_up_reply("/api/state");
        assert_eq!(r.status(), StatusCode::OK);
        let v = body(r).await;
        assert_eq!(v["online"], false);
        assert_eq!(v["setting_up"], true);
        assert!(v["reason"].as_str().is_some_and(|w| w.contains("being set up")));
        let r = setting_up_reply("/api/maps");
        assert_eq!(r.status(), StatusCode::CONFLICT);
        assert!(body(r).await["error"].as_str().is_some_and(|w| w.contains("being set up")));
    }

    #[test]
    fn gzip_once() {
        let text = "const x = 1;\n".repeat(500);
        let gz = gzipped("test/x.js", text.as_bytes()).unwrap();
        let mut back = String::new();
        std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&gz[..]), &mut back).unwrap();
        assert_eq!(back, text);
        assert_eq!(gzipped("test/x.js", text.as_bytes()).unwrap(), gz, "made once for the same file");
        let changed = "const y = 2;\n".repeat(500);
        let gz2 = gzipped("test/x.js", changed.as_bytes()).unwrap();
        let mut back2 = String::new();
        std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&gz2[..]), &mut back2).unwrap();
        assert_eq!(back2, changed, "a rebuilt file isn't answered with the old copy");
        assert!(gzipped("test/tiny.js", b"x").is_none(), "not worth it");
        assert!(compressible("application/javascript") && compressible("text/css") && !compressible("image/png"));
    }

    const LAN: &str = "192.168.1.5:8028";
    const TOKEN: &str = "testtoken0123456789";

    fn state() -> Shared {
        Arc::new(AppState {
            current: RwLock::new(None),
            hosts: RwLock::new(vec!["127.0.0.1:8027".into()]),
            lan_hosts: RwLock::new(vec![LAN.into()]),
            token: RwLock::new(TOKEN.into()),
            app: OnceLock::new(),
            phone: Mutex::new(crate::app_api::Phone::default()),
        })
    }

    /// Says which of the owner's markers a request got past the listener's guard.
    async fn probe(on: Option<axum::Extension<OnComputer>>, phone: Option<axum::Extension<OnPhone>>) -> String {
        format!("computer={} phone={} owner={}", on.is_some(), phone.is_some(), owner(&on, &phone))
    }

    async fn status_and_text(app: Router, req: Request) -> (StatusCode, String) {
        use tower::ServiceExt;
        let res = app.oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).to_string())
    }

    fn get(host: &str, uri: &str) -> Request {
        Request::builder().uri(uri).header("host", host).body(axum::body::Body::empty()).unwrap()
    }

    /// For a browser check of the window's key (app/ui/tests/local-key.spec.ts): the app's local
    /// listener, its pages and routes, with LS_KEY as this run's key on 127.0.0.1:LS_KEY_PORT (8047).
    /// `LS_KEY=<32 hex> cargo test serve_with_local_key -- --ignored --nocapture`
    #[tokio::test(flavor = "multi_thread")]
    #[ignore]
    async fn serve_with_local_key() {
        let key = std::env::var("LS_KEY").expect("LS_KEY");
        let port: u16 = std::env::var("LS_KEY_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8047);
        set_local_key(key);
        let st = state();
        *st.hosts.write().unwrap() = vec![format!("127.0.0.1:{port}"), format!("localhost:{port}")];
        let l = tokio::net::TcpListener::bind(("127.0.0.1", port)).await.unwrap();
        println!("local listener with a key on http://127.0.0.1:{port}");
        axum::serve(l, router(st, Listener::Local)).await.unwrap();
    }

    /// 2.0 security review: the app's page can't be put in another page's frame (clickjacking)
    #[tokio::test]
    async fn the_page_is_never_framed() {
        use tower::ServiceExt;
        let req = Request::builder().uri("/").header("host", "127.0.0.1:8027").body(axum::body::Body::empty()).unwrap();
        let res = router(state(), Listener::Local).oneshot(req).await.unwrap();
        assert_eq!(res.headers().get(header::X_FRAME_OPTIONS).unwrap(), "DENY");
        assert!(res.headers().get(header::CONTENT_SECURITY_POLICY).unwrap().to_str().unwrap().contains("frame-ancestors 'none'"));
    }

    /// 2.0 security review: another program or account on this computer reaches 127.0.0.1 too; the
    /// window's key for the run (a cookie the sign-in address sets) is needed for every /api/
    #[test]
    fn the_local_api_needs_this_runs_key() {
        let key = "0123456789abcdef0123456789abcdef";
        let req = |m: &str, path: &str, cookie: Option<&str>| {
            let mut b = Request::builder().method(m).uri(path).header("host", "127.0.0.1:8027").header("x-panel", "1");
            if let Some(c) = cookie {
                b = b.header("cookie", c);
            }
            b.body(axum::body::Body::empty()).unwrap()
        };
        let refused = |r: &Request| local_key_refusal(r, key).map(|res| res.status());
        // without it, or with a wrong one: no API
        for c in [None, Some("ls_local=wrong"), Some("ls_local=0123456789abcdef0123456789abcdeX"), Some("ls_token=0123456789abcdef0123456789abcdef"), Some("x_ls_local=0123456789abcdef0123456789abcdef")] {
            assert_eq!(refused(&req("GET", "/api/mcp", c)), Some(StatusCode::FORBIDDEN), "{c:?}");
            assert_eq!(refused(&req("POST", "/api/cmd", c)), Some(StatusCode::FORBIDDEN), "{c:?}");
        }
        // with it
        assert_eq!(refused(&req("GET", "/api/mcp", Some(&format!("a=b; ls_local={key}")))), None);
        assert_eq!(refused(&req("POST", "/api/cmd", Some(&format!("ls_local={key}")))), None);
        // the page itself and the game's own reply route need none
        assert_eq!(refused(&req("GET", "/", None)), None);
        assert_eq!(refused(&req("GET", "/assets/index.js", None)), None);
        assert_eq!(refused(&req("POST", "/api/botchat/reply", None)), None);
        assert_eq!(refused(&req("GET", "/api/botchat/reply", None)), Some(StatusCode::FORBIDDEN));
        // (SEC-L4) the map pictures too; the game's match report only as its MOTD window opens it
        assert_eq!(refused(&req("GET", "/thumb/de_dust2.png?now=1", None)), Some(StatusCode::FORBIDDEN));
        assert_eq!(refused(&req("GET", "/thumb/de_dust2.png", Some(&format!("ls_local={key}")))), None);
        assert_eq!(refused(&req("GET", "/career-report/abcdefghijkmnpqrstuvwxyz23456789", None)), None);
        for bad in [("POST", "/career-report/abcdefghijkmnpqrstuvwxyz23456789"), ("GET", "/career-report/short"), ("GET", "/career-report/abcdefghijkmnpqrstuvwxyz2345678/x"), ("GET", "/career-report/")] {
            assert_eq!(refused(&req(bad.0, bad.1, None)), Some(StatusCode::FORBIDDEN), "{bad:?}");
        }
        // the app's own in-process requests (MCP)
        let mut inproc = req("POST", "/api/cmd", None);
        inproc.extensions_mut().insert(InProcess);
        assert_eq!(refused(&inproc), None);
        // signing in: the right key sets the cookie and goes to the page; a wrong one gets nothing
        let ok = local_key_refusal(&req("GET", &format!("{SIGNIN}?k={key}&retry=1"), None), key).unwrap();
        assert_eq!(ok.status(), StatusCode::SEE_OTHER);
        let set = ok.headers().get(header::SET_COOKIE).unwrap().to_str().unwrap();
        assert!(set.starts_with(&format!("ls_local={key};")) && set.contains("HttpOnly") && set.contains("SameSite=Strict"), "{set}");
        assert_eq!(ok.headers().get(header::LOCATION).unwrap(), "/");
        for bad in [format!("{SIGNIN}?k=nope"), SIGNIN.to_string(), format!("{SIGNIN}?k={key}x")] {
            let r = local_key_refusal(&req("GET", &bad, None), key).unwrap();
            assert_eq!(r.status(), StatusCode::FORBIDDEN, "{bad}");
            assert!(r.headers().get(header::SET_COOKIE).is_none());
        }
    }

    #[test]
    fn owner_is_the_computer_or_the_phone() {
        assert!(owner(&Some(axum::Extension(OnComputer)), &None));
        assert!(owner(&None, &Some(axum::Extension(OnPhone))));
        // a helper (shared control) carries neither
        assert!(!owner(&None, &None));
    }

    #[tokio::test]
    async fn only_a_signed_in_phone_is_marked() {
        let st = state();
        let lan = || Router::new().route("/probe", axum::routing::get(probe)).layer(middleware::from_fn_with_state(st.clone(), guard_lan));
        let local = || Router::new().route("/probe", axum::routing::get(probe)).layer(middleware::from_fn_with_state(st.clone(), guard_local));
        // signed in: the phone, not the computer
        let (s, t) = status_and_text(lan(), get(LAN, &format!("/probe?t={TOKEN}"))).await;
        assert_eq!((s, t.as_str()), (StatusCode::OK, "computer=false phone=true owner=true"));
        let mut req = get(LAN, "/probe");
        req.headers_mut().insert(header::COOKIE, format!("ls_token={TOKEN}").parse().unwrap());
        assert_eq!(status_and_text(lan(), req).await.1, "computer=false phone=true owner=true");
        // no token, a wrong one, or the wrong host: never reaches the handler
        for req in [get(LAN, "/probe"), get(LAN, "/probe?t=wrongtoken0123456789"), get("evil.example:8028", &format!("/probe?t={TOKEN}"))] {
            assert_eq!(status_and_text(lan(), req).await.0, StatusCode::FORBIDDEN);
        }
        // the cookie it's given: out of the page's scripts' reach
        let res = tower::ServiceExt::oneshot(lan(), get(LAN, &format!("/probe?t={TOKEN}"))).await.unwrap();
        let cookie = res.headers().get(header::SET_COOKIE).unwrap().to_str().unwrap().to_string();
        assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"), "{cookie}");
        // the app window: the computer, never the phone
        assert_eq!(status_and_text(local(), get("127.0.0.1:8027", "/probe")).await.1, "computer=true phone=false owner=true");
    }

    fn from_ip(mut req: Request, ip: [u8; 4]) -> Request {
        req.extensions_mut().insert(axum::extract::ConnectInfo(std::net::SocketAddr::from((ip, 50000))));
        req
    }

    /// F7-05: wrong codes are limited per device (different ones only: a phone with an old cookie
    /// isn't shut out of scanning the new code), a waiting device's codes aren't even looked at,
    /// and the cookie lasts 30 days from the phone's last request
    #[tokio::test]
    async fn the_phones_code_is_limited_and_renewed() {
        let st = state();
        let lan = || Router::new().route("/probe", axum::routing::get(probe)).layer(middleware::from_fn_with_state(st.clone(), guard_lan));
        let a = [203, 0, 113, 7];
        for i in 0..PHONE_TRIES_MAX {
            let (s, _) = status_and_text(lan(), from_ip(get(LAN, &format!("/probe?t=wrongtoken{i:09}")), a)).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "try {i}");
        }
        // waiting now: even the right code is turned away, and says how long
        let res = tower::ServiceExt::oneshot(lan(), from_ip(get(LAN, &format!("/probe?t={TOKEN}")), a)).await.unwrap();
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
        let after: u64 = res.headers().get(header::RETRY_AFTER).unwrap().to_str().unwrap().parse().unwrap();
        assert!((59..=60).contains(&after), "{after}");
        // (another device isn't held up)
        let b = [203, 0, 113, 8];
        assert_eq!(status_and_text(lan(), from_ip(get(LAN, &format!("/probe?t={TOKEN}")), b)).await.0, StatusCode::OK);
        // an old cookie sent again and again counts once: the new code still works
        let c = [203, 0, 113, 9];
        for _ in 0..3 * PHONE_TRIES_MAX {
            let mut req = from_ip(get(LAN, "/probe"), c);
            req.headers_mut().insert(header::COOKIE, "ls_token=oldtoken0123456789xx".parse().unwrap());
            assert_eq!(status_and_text(lan(), req).await.0, StatusCode::FORBIDDEN);
        }
        let mut req = from_ip(get(LAN, &format!("/probe?t={TOKEN}")), c);
        req.headers_mut().insert(header::COOKIE, "ls_token=oldtoken0123456789xx".parse().unwrap());
        assert_eq!(status_and_text(lan(), req).await.0, StatusCode::OK);
        // no code at all isn't a guess
        let d = [203, 0, 113, 10];
        for _ in 0..3 * PHONE_TRIES_MAX {
            assert_eq!(status_and_text(lan(), from_ip(get(LAN, "/probe"), d)).await.0, StatusCode::FORBIDDEN);
        }
        assert_eq!(status_and_text(lan(), from_ip(get(LAN, &format!("/probe?t={TOKEN}")), d)).await.0, StatusCode::OK);
        // the cookie: 30 days, set again on a request signed in by the cookie alone
        let mut req = from_ip(get(LAN, "/probe"), d);
        req.headers_mut().insert(header::COOKIE, format!("other=1; ls_token={TOKEN}").parse().unwrap());
        let res = tower::ServiceExt::oneshot(lan(), req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let cookie = res.headers().get(header::SET_COOKIE).unwrap().to_str().unwrap().to_string();
        assert!(cookie.contains("Max-Age=2592000") && cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"), "{cookie}");
        // a code that's the right one but longer or shorter is wrong
        for t in [format!("{TOKEN}x"), TOKEN[..TOKEN.len() - 1].to_string()] {
            assert_eq!(status_and_text(lan(), from_ip(get(LAN, &format!("/probe?t={t}")), d)).await.0, StatusCode::FORBIDDEN, "{t}");
        }
    }

    /// The waits grow with each round of wrong codes and are forgotten after a quiet hour
    #[test]
    fn phone_waits_grow_then_are_forgotten() {
        let ip: std::net::IpAddr = [198, 51, 100, 77].into();
        let m = std::cell::RefCell::new(PhoneTable::new());
        let phone_wait = |ip: std::net::IpAddr, at: u64| phone_wait_in(&m.borrow(), ip, at);
        let round = |at: u64, tag: &str| {
            let codes: Vec<String> = (0..PHONE_TRIES_MAX).map(|i| format!("{tag}{i}")).collect();
            for c in &codes {
                phone_wrong_in(&mut m.borrow_mut(), ip, &[c.as_str()], at);
            }
        };
        let t0 = 1_000_000;
        round(t0, "a");
        assert_eq!(phone_wait(ip, t0), 60);
        round(t0 + 60, "b");
        assert_eq!(phone_wait(ip, t0 + 60), 120);
        round(t0 + 180, "c");
        assert_eq!(phone_wait(ip, t0 + 180), 240);
        // (at most an hour)
        for k in 0..6 {
            round(t0 + 1000 + k * 100, &format!("d{k}"));
        }
        assert_eq!(phone_wait(ip, t0 + 1500), PHONE_WAIT_MAX);
        // a quiet hour after the last wait: back to the first one
        let later = t0 + 200_000;
        round(later, "e");
        assert_eq!(phone_wait(ip, later), 60);
    }

    /// Review: one code a request. Several different ones are refused without a compare (the right
    /// one among them too) and each counts as a wrong try; the address's code wins over an old cookie
    #[tokio::test]
    async fn one_phone_code_a_request() {
        let st = state();
        let lan = || Router::new().route("/probe", axum::routing::get(probe)).layer(middleware::from_fn_with_state(st.clone(), guard_lan));
        let a = [203, 0, 113, 20];
        let (s, _) = status_and_text(lan(), from_ip(get(LAN, &format!("/probe?t=guess0123456789abcd&t={TOKEN}")), a)).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "the right code among others isn't let in");
        let mut req = from_ip(get(LAN, "/probe"), a);
        req.headers_mut().insert(header::COOKIE, format!("ls_token=guess0123456789abcd; ls_token={TOKEN}").parse().unwrap());
        assert_eq!(status_and_text(lan(), req).await.0, StatusCode::FORBIDDEN, "two cookies");
        // (the same code twice is one code)
        assert_eq!(status_and_text(lan(), from_ip(get(LAN, &format!("/probe?t={TOKEN}&t={TOKEN}")), a)).await.0, StatusCode::OK);
        // a list of guesses in one request: each counted, so the device waits at once
        let b = [203, 0, 113, 21];
        let many: Vec<String> = (0..PHONE_TRIES_MAX).map(|i| format!("t=guess{i:014}")).collect();
        assert_eq!(status_and_text(lan(), from_ip(get(LAN, &format!("/probe?{}", many.join("&"))), b)).await.0, StatusCode::FORBIDDEN);
        assert_eq!(status_and_text(lan(), from_ip(get(LAN, &format!("/probe?t={TOKEN}")), b)).await.0, StatusCode::TOO_MANY_REQUESTS);
        // the QR's code with an old cookie: the code
        let mut req = from_ip(get(LAN, &format!("/probe?t={TOKEN}")), [203, 0, 113, 22]);
        req.headers_mut().insert(header::COOKIE, "ls_token=oldtoken0123456789xx; ls_token=older0123456789xxxx".parse().unwrap());
        assert_eq!(status_and_text(lan(), req).await.0, StatusCode::OK);
    }

    /// Review: a full table makes room by the quiet addresses, oldest first; a waiting one stays
    /// waiting however many addresses come after it
    #[test]
    fn a_full_table_never_forgets_a_waiting_device() {
        let mut m = PhoneTable::new();
        let now = 5_000_000;
        let waiting: std::net::IpAddr = [10, 9, 9, 9].into();
        let codes: Vec<String> = (0..PHONE_TRIES_MAX).map(|i| format!("w{i}")).collect();
        phone_wrong_in(&mut m, waiting, &codes.iter().map(String::as_str).collect::<Vec<_>>(), now);
        assert_eq!(phone_wait_in(&m, waiting, now), PHONE_WAIT_FIRST);
        let first: std::net::IpAddr = [10, 0, 0, 1].into();
        phone_wrong_in(&mut m, first, &["x"], now + 1);
        for i in 0..(PHONE_TRIES_KEEP as u32 + 500) {
            let ip = std::net::IpAddr::from((0x0b00_0000u32 + i).to_be_bytes());
            phone_wrong_in(&mut m, ip, &["x"], now + 2);
        }
        assert!(m.len() <= PHONE_TRIES_KEEP, "{}", m.len());
        assert_eq!(phone_wait_in(&m, waiting, now + 2), PHONE_WAIT_FIRST - 2, "still waiting");
        assert!(!m.contains_key(&first), "the oldest quiet one made room first");
    }

    /// F7-02: what opens on the computer's screen is the app window's to ask for, never the phone's
    #[tokio::test]
    async fn the_phone_cant_open_things_on_the_computers_screen() {
        let st = state();
        for uri in ["/api/app/notifications/system-settings", "/api/app/notifications/permission"] {
            let (s, t) = status_and_text(router(st.clone(), Listener::Lan), phone_post(uri, "{}")).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "{uri}: {t}");
        }
    }

    fn phone_post(uri: &str, body: &str) -> Request {
        let sep = if uri.contains('?') { '&' } else { '?' };
        Request::builder()
            .method("POST")
            .uri(format!("{uri}{sep}t={TOKEN}"))
            .header("host", LAN)
            .header("x-panel", "1")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.to_string()))
            .unwrap()
    }

    const HLTV_BODY: &str = r#"{"enabled": false, "port": 27021, "delay": 30, "max_spectators": 4, "record": false}"#;
    const GONE: &str = "That server isn't there any more.";

    #[tokio::test]
    async fn the_phone_reaches_what_was_opened_to_it() {
        let st = state();
        // each answered by its handler (here: about a server that isn't there, or a request it
        // turns down on its merits), never refused as the phone
        crate::voice::pretend_installing(true);
        let rows: &[(&str, &str, &str, &[&str])] = &[
            ("POST", "/api/servers/nosuchserver", r#"{"name": "New name", "map": "de_dust2", "maxplayers": 12, "auto_update": false}"#, &[GONE]),
            ("POST", "/api/servers/nosuchserver/rcon-password", "{}", &[GONE]),
            ("GET", "/api/servers/nosuchserver/security", "", &[GONE]),
            ("POST", "/api/servers/nosuchserver/security/fix", r#"{"item": "logs"}"#, &[GONE]),
            ("POST", "/api/servers/nosuchserver/console/send", r#"{"command": "status"}"#, &[GONE]),
            ("POST", "/api/servers/nosuchserver/console/hints", "{}", &[GONE]),
            ("POST", "/api/servers/nosuchserver/hltv", HLTV_BODY, &[GONE]),
            ("POST", "/api/servers/nosuchserver/webstatus", r#"{"enabled": false}"#, &[GONE]),
            ("POST", "/api/servers/nosuchserver/voice", r#"{"enabled": false}"#, &[GONE]),
            ("POST", "/api/servers/nosuchserver/update", "{}", &[GONE]),
            ("POST", "/api/voice/install", "{}", &["It's being installed already.", "too old for voice"]),
            ("POST", "/api/sounds/pack", r#"{"id": 999999999, "action": "install"}"#, &["Unknown pack."]),
            ("POST", "/api/lists", r#"{"list": "nosuchlist", "members": [], "from": ""}"#, &["Unknown list."]),
            ("POST", "/api/navs/learn", r#"{"maps": ["de_dust2"]}"#, &["Set up the game on this computer first."]),
            ("POST", "/api/navs/learn/stop", "{}", &["Bots aren't learning maps right now."]),
        ];
        for (method, uri, body, expect) in rows {
            let req = if *method == "GET" { get(LAN, &format!("{uri}?t={TOKEN}")) } else { phone_post(uri, body) };
            let (s, t) = status_and_text(router(st.clone(), Listener::Lan), req).await;
            assert_ne!(s, StatusCode::FORBIDDEN, "{uri}: {t}");
            assert!(!t.contains("forbidden") && !t.contains("Do that from the computer"), "{uri}: {t}");
            assert!(expect.iter().any(|e| t.contains(e)), "{uri}: {s} {t}");
        }
        crate::voice::pretend_installing(false);
        let (s, t) = status_and_text(router(st.clone(), Listener::Lan), get(LAN, &format!("/api/smartchat?t={TOKEN}"))).await;
        assert_eq!(s, StatusCode::OK);
        assert!(t.contains("\"models\""), "{t}");
    }

    #[tokio::test]
    async fn the_phone_doesnt_get_secrets_or_the_whole_console() {
        let st = state();
        // showing the console password and the website status secrets: refused
        for (uri, body) in [("/api/servers/nosuchserver/rcon-password/show", "{}"), ("/api/servers/nosuchserver/webstatus/secret", r#"{"kind": "token"}"#)] {
            let (s, t) = status_and_text(router(st.clone(), Listener::Lan), phone_post(uri, body)).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "{uri}: {t}");
        }
        // a console password of its own choosing: refused (a random one is made instead)
        let (_, t) = status_and_text(router(st.clone(), Listener::Lan), phone_post("/api/servers/nosuchserver/rcon-password", r#"{"password": "known-password-1"}"#)).await;
        assert!(t.contains("Type your own console password on the computer"), "{t}");
        // console lines: refused before the server is looked up; a plain one goes on
        for (line, why) in [
            ("exec x.cfg", "only be sent from the computer"),
            ("amxx unload x", "only be sent from the computer"),
            ("sv_downloadurl http://example.com", "only be sent from the computer"),
            ("status;quit", "One command at a time"),
            ("RCON_PASSWORD x", "can't be sent"),
        ] {
            let body = serde_json::json!({ "command": line }).to_string();
            let (_, t) = status_and_text(router(st.clone(), Listener::Lan), phone_post("/api/servers/nosuchserver/console/send", &body)).await;
            assert!(t.contains(why), "{line}: {t}");
        }
        let (_, t) = status_and_text(router(st.clone(), Listener::Lan), phone_post("/api/servers/nosuchserver/console/send", r#"{"command": "status"}"#)).await;
        assert!(t.contains(GONE), "{t}");
    }

    #[tokio::test]
    async fn the_phone_still_cant_delete_or_make_servers() {
        let st = state();
        // deleting, rebuilding and setting up again: refused before anything is looked up
        for action in ["delete", "rebuild", "retry"] {
            let (s, t) = status_and_text(router(st.clone(), Listener::Lan), phone_post(&format!("/api/servers/nosuchserver/{action}"), "{}")).await;
            assert_eq!(s, StatusCode::OK, "{action}");
            assert!(t.contains("Do that from the computer"), "{action}: {t}");
        }
        // removing what's installed: refused
        for (uri, body) in [
            ("/api/voice/uninstall", "{}"),
            ("/api/sounds/pack", r#"{"id": 1, "action": "remove"}"#),
            ("/api/gb/uninstall", r#"{"mod": 1, "section": "maps"}"#),
            ("/api/servers/nosuchserver/hltv/delete-demo", r#"{"name": "x.dem"}"#),
        ] {
            assert_eq!(status_and_text(router(st.clone(), Listener::Lan), phone_post(uri, body)).await.0, StatusCode::FORBIDDEN, "{uri}");
        }
        // computer-only paths under a server's own: on the phone listener they fall to a
        // server's settings (for a server of that name: none) or its actions (refused), never
        // to importing, picking or making a server
        let body = r#"{"dir": "/tmp", "host": "203.0.113.1"}"#;
        for (uri, expect) in [
            ("/api/servers/remote", GONE),
            ("/api/servers/import", GONE),
            ("/api/servers/pick-folder", GONE),
            ("/api/servers/pick-key", GONE),
            ("/api/servers/remote/probe", "Do that from the computer running Loner-Strike."),
            ("/api/servers/nosuchserver/hltv-folder", "Do that from the computer running Loner-Strike."),
        ] {
            let (_, t) = status_and_text(router(st.clone(), Listener::Lan), phone_post(uri, body)).await;
            // (the reply also has the message's key, error_key/error_args: i18n.rs)
            let v: serde_json::Value = serde_json::from_str(&t).unwrap_or_default();
            assert_eq!(v["error"], expect, "{uri}: {t}");
        }
        // computer-only routes the phone listener doesn't serve at all
        for uri in [
            "/api/smartchat/remove",
            "/api/backup/restore",
            "/api/backup/export",
            "/api/control/server/nosuchserver/invite",
            "/api/app/remove-everything",
            "/api/setup/uninstall",
            "/api/mods/plugins/remove",
            "/api/mods/plugins/pick",
            "/api/mods/plugins/install",
            "/api/mods/plugins/cancel",
        ] {
            let (s, t) = status_and_text(router(st.clone(), Listener::Lan), phone_post(uri, "{}")).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
            assert!(t.contains("forbidden"), "{uri}: {t}");
        }
    }

    /// The routes the owner's phone was given, behind a layer that marks every request as a
    /// helper's (what control::guard does once a helper's key and role check out).
    fn as_helper(st: Shared) -> Router {
        let m = crate::control::test_member(crate::control::Role::Admin, "nosuchserver");
        Router::new()
            .merge(crate::servers::routes())
            .merge(crate::servers::owner_routes())
            .merge(crate::hltv::routes())
            .merge(crate::webstatus::routes())
            .merge(crate::voice::routes())
        .merge(crate::features::routes()) // 2.0 onboarding: the chooser, Downloads & features, the download icon
            .merge(crate::smartchat::linux::routes())
            .merge(crate::botvoice::linux::routes())
            .merge(crate::sounds::routes())
            .merge(crate::lists::routes())
            .merge(crate::navs::owner_routes())
            .merge(crate::smartchat::owner_routes())
            .merge(crate::orders::routes())
            .merge(crate::botvoice::live::routes())
            .layer(axum::Extension(crate::control::Helper(m)))
            .with_state(st)
    }

    fn helper_req(method: &str, uri: &str, body: &str) -> Request {
        Request::builder().method(method).uri(uri).header("x-panel", "1").header("content-type", "application/json").body(axum::body::Body::from(body.to_string())).unwrap()
    }

    #[tokio::test]
    async fn helpers_get_none_of_the_phones_powers() {
        let st = state();
        for (method, uri, body) in [
            ("GET", "/api/servers/nosuchserver/security", ""),
            ("POST", "/api/servers/nosuchserver/security/fix", r#"{"item": "logs"}"#),
            ("POST", "/api/servers/nosuchserver/rcon-password/show", "{}"),
            ("POST", "/api/servers/nosuchserver/rcon-password", "{}"),
            ("POST", "/api/servers/nosuchserver/console/send", r#"{"command": "status"}"#),
            ("POST", "/api/servers/nosuchserver/console/hints", "{}"),
            ("POST", "/api/servers/nosuchserver/hltv", HLTV_BODY),
            ("POST", "/api/servers/nosuchserver/webstatus", r#"{"enabled": false}"#),
            ("POST", "/api/servers/nosuchserver/webstatus/secret", r#"{"kind": "token"}"#),
            ("POST", "/api/servers/nosuchserver/voice", r#"{"enabled": false}"#),
            ("POST", "/api/voice/install", "{}"),
            ("POST", "/api/sounds/pack", r#"{"id": 1, "action": "install"}"#),
            ("POST", "/api/lists", r#"{"list": "bans", "members": [], "from": ""}"#),
            ("POST", "/api/navs/learn", r#"{"maps": []}"#),
            ("POST", "/api/navs/learn/stop", "{}"),
            ("POST", "/api/navs/send", r#"{"map": "de_dust2"}"#),
            ("POST", "/api/smartchat/set", "{}"),
            ("POST", "/api/smartchat/download", r#"{"id": "x"}"#),
        ] {
            let (s, t) = status_and_text(as_helper(st.clone()), helper_req(method, uri, body)).await;
            assert_eq!(s, StatusCode::FORBIDDEN, "{uri}: {t}");
        }
        // updates and deleting stay out of a helper's reach, as before
        for action in ["update", "apply-updates", "delete"] {
            let (_, t) = status_and_text(as_helper(st.clone()), helper_req("POST", &format!("/api/servers/nosuchserver/{action}"), "{}")).await;
            assert!(t.contains("Do that from the computer"), "{action}: {t}");
        }
        // an Admin helper still changes the server's basics (answered by the handler)
        let (s, t) = status_and_text(as_helper(st.clone()), helper_req("POST", "/api/servers/nosuchserver", r#"{"name": "New name"}"#)).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&t).unwrap_or_default()["error"], GONE, "{t}");
    }

    #[test]
    fn rcon_only_requests_dont_sync() {
        for p in ["/api/cmd", "/api/admins/kick", "/api/scrim/action", "/api/smartchat/set", "/api/smartchat/try/start", "/api/botchat/reply"] {
            assert!(!writes_files(p), "{p}");
        }
        for p in ["/api/admins/ban", "/api/scrim/settings", "/api/community/gag", "/api/mapflag"] {
            assert!(writes_files(p), "{p}");
        }
    }
}
