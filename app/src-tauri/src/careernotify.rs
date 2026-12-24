//! Career's desktop notifications (career/alerts.rs decides which and how): this watches the
//! careers, shows the notifications, opens the right page when one is clicked, and keeps the
//! settings (Settings › Notifications; career-notify.json beside the app's settings).
//!
//! - **Watching**: every 15 seconds each career whose file changed is read (all of them every 10
//!   minutes, for own pace's nudge); a moment not seen before is held in one queue, and what
//!   the career has when it's first seen is never announced (a new or imported career). The
//!   seen ids live beside each career (notify-seen.json), never in its file.
//! - **Clicking**: the notification carries its page (`open`, deeplink.rs's career form).
//!   Windows: our own toast (`wintoast`) launches the page's loner-strike:// link, so a click
//!   works on screen and later from the notification center (single-instance hands the link to
//!   the running app; with the app closed, the link starts it on that page). macOS and Linux: the
//!   plugin reports the click (`on_action`) while the app runs: the banner or Notification Center
//!   on a Mac; on Linux where the notification server offers a default action (GNOME, KDE, most
//!   others), from the banner or its list while the app's connection lasts. Elsewhere the click
//!   does nothing; the phone page's Reminders card has the same moments.
//! - **Phone**: the same moments (`recent`) and the next nights, for the phone page.
//!
//! Routes (MCP: reading is plain, changing is a change):
//!   GET  /api/app/notifications             the settings, each kind's switch for the career's
//!                                            preset, the OS permission, recent moments, next nights
//!   POST /api/app/notifications             {on?, kinds?: {kind: bool|null}, quietOn?, quietFrom?,
//!                                            quietTo?, backgroundOnly?, batch?, idleNudge?, tray?}
//!   POST /api/app/notifications/permission  asks the system (macOS) for permission to notify
//!   POST /api/app/notifications/test        shows a sample notification now (it opens Career)
//!   POST /api/app/notifications/system-settings  the system's notification settings (the person's only)

use crate::career::alerts::{self, Moment, Notice, Queue, Settings};
use crate::career::save;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// What notified lately (or was held, or was seen in the app), newest first: the phone page's list
const RECENT: usize = 30;
/// Seen ids kept per career (more than any career has at once)
const SEEN_MAX: usize = 800;

static QUEUE: Mutex<Queue> = Mutex::new(Queue { held: Vec::new() });
static FEED: Mutex<Vec<Value>> = Mutex::new(Vec::new());
static SETTINGS_LOCK: Mutex<()> = Mutex::new(());

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn settings_path() -> PathBuf {
    crate::sys::app_dir().join("career-notify.json")
}

pub fn load() -> Settings {
    crate::sys::read_text(&settings_path()).ok().flatten().and_then(|t| serde_json::from_str::<Settings>(&t).ok()).unwrap_or_default().clean()
}

fn save_settings(s: &Settings) -> Result<(), String> {
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&settings_path(), text.as_bytes()).map_err(|e| e.to_string())
}

/// The local minute of the day
fn local_minute(t: u64) -> u32 {
    let local = t as i64 + crate::career::pace::offset(t as i64);
    (local.rem_euclid(86_400) / 60) as u32
}

/// The preset of the career played last (the page shows the switches as they stand for it)
fn current_preset() -> &'static str {
    save::list_in(&save::root()).first().map(|c| crate::career::events::preset(c)).unwrap_or("standard")
}

/// The phone page's list, kept beside the settings (it survives a restart)
fn feed_path() -> PathBuf {
    crate::sys::app_dir().join("career-notify-recent.json")
}

fn keep_feed(f: &[Value]) {
    let _ = crate::sys::write_atomic(&feed_path(), Value::Array(f.to_vec()).to_string().as_bytes());
}

/// A moment for the phone page's list (and what became of it)
fn record(m: &Moment, what: &str) {
    let mut f = FEED.lock().unwrap_or_else(|e| e.into_inner());
    f.retain(|x| x["id"] != json!(m.id));
    f.insert(0, json!({"id": m.id, "kind": m.kind, "career": m.career, "title": m.title, "body": m.body, "open": m.open, "at": now(), "state": what}));
    f.truncate(RECENT);
    keep_feed(&f);
}

fn mark(ids: &[String], what: &str) {
    if ids.is_empty() {
        return;
    }
    let mut f = FEED.lock().unwrap_or_else(|e| e.into_inner());
    for x in f.iter_mut().filter(|x| x["id"].as_str().is_some_and(|i| ids.iter().any(|id| id == i))) {
        x["state"] = json!(what);
    }
    keep_feed(&f);
}

/// A moment from elsewhere (Real time's reminders, career/mod.rs): held like any other, if its
/// kind notifies for that career
pub fn push(m: Moment, preset: &str) {
    if !alerts::wanted(&load(), preset, &m.kind) {
        return;
    }
    record(&m, "held");
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).push(m, now());
}

// ---- seen ids, beside each career -------------------------------------------------------

fn seen_path(id: &str) -> PathBuf {
    save::dir(id).join("notify-seen.json")
}

/// The ids seen before, or None for a career never looked at
fn seen(id: &str) -> Option<Vec<String>> {
    let t = std::fs::read_to_string(seen_path(id)).ok()?;
    serde_json::from_str::<Value>(&t).ok()?["ids"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
}

fn keep_seen(id: &str, mut ids: Vec<String>) {
    if ids.len() > SEEN_MAX {
        ids.drain(..ids.len() - SEEN_MAX);
    }
    let _ = crate::sys::write_atomic(&seen_path(id), json!({"ids": ids}).to_string().as_bytes());
}

/// One look at a career: its new moments, held when their kind notifies
fn look(c: &save::Career, s: &Settings, at: u64) {
    let mut ms = alerts::moments(c, at);
    if s.idle_nudge {
        ms.extend(alerts::idle(c, at));
    }
    let open = crate::career::consequences::check_open(c).is_ok();
    let Some(mut known) = seen(&c.id) else {
        // first look: what's there already isn't news
        keep_seen(&c.id, ms.into_iter().map(|m| m.id).collect());
        return;
    };
    let fresh: Vec<Moment> = ms.into_iter().filter(|m| !known.contains(&m.id)).collect();
    if fresh.is_empty() {
        return;
    }
    let preset = crate::career::events::preset(c);
    let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    for m in fresh {
        known.push(m.id.clone());
        // (a career that moved away or ended doesn't notify; a kind switched off is seen, so
        // switching it on later doesn't bring back old news)
        if open && alerts::wanted(s, preset, &m.kind) {
            record(&m, "held");
            q.push(m, at);
        }
    }
    drop(q);
    keep_seen(&c.id, known);
}

fn modified(id: &str) -> Option<SystemTime> {
    std::fs::metadata(save::dir(id).join("career.json")).and_then(|m| m.modified()).ok()
}

// ---- showing and clicking ----------------------------------------------------------------

static NEXT_ID: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(7000);

// ---- the notifications' words in the app's language ----------------------------------------
//
// The system shows a notification, not the page, so its words can't be translated there. The
// app window sends the notification messages in its language (POST /api/app/notifications/words,
// NotifySettings.tsx useNotifyWords: each key's text, a plural key's forms, and which form each
// count 0-199 takes); a notification's English title and body are its key and values again
// (i18n::key_of), put into those words. Kept on disk too, for notifications before the window
// has loaded. No words (or a key they don't have): the English.

/// The words the window sent: {"lang", "cats": [form of 0, of 1, ...], "texts": {key: text},
/// "plurals": {key: {form: text}}}
static WORDS: Mutex<Option<Value>> = Mutex::new(None);

fn words_path() -> PathBuf {
    crate::sys::app_dir().join("career-notify-words.json")
}

fn words() -> Option<Value> {
    let mut w = WORDS.lock().unwrap_or_else(|e| e.into_inner());
    if w.is_none() {
        *w = std::fs::read(words_path()).ok().and_then(|b| serde_json::from_slice(&b).ok());
    }
    w.clone()
}

/// `text` (one of the notification messages, in English) in the window's language
fn in_app_language(text: &str, w: &Value) -> String {
    let Some((key, args)) = crate::i18n::key_of(text) else { return text.to_string() };
    let template = match args.get("count").and_then(Value::as_i64) {
        Some(n) => {
            let forms = &w["plurals"][key];
            let cat = w["cats"].get(n.max(0) as usize).and_then(Value::as_str).unwrap_or("other");
            let zero = if n == 0 { forms["zero"].as_str() } else { None };
            zero.or_else(|| forms[cat].as_str()).or_else(|| forms["other"].as_str()).or_else(|| w["texts"][key].as_str())
        }
        None => w["texts"][key].as_str(),
    };
    let Some(mut out) = template.map(str::to_string) else { return text.to_string() };
    if let Some(o) = args.as_object() {
        for (k, v) in o {
            if k.ends_with("_key") || k.ends_with("_args") {
                continue;
            }
            // (a value that's a message itself, {{what}}: its words too)
            let value = match o.get(&format!("{k}_key")).and_then(Value::as_str) {
                Some(wk) => w["texts"][wk].as_str().map(str::to_string),
                None => None,
            }
            .unwrap_or_else(|| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()));
            out = out.replace(&format!("{{{{{k}}}}}"), &value);
        }
    }
    out
}

/// A notification in the window's language (as it is when there are no words)
fn translated(n: &Notice) -> Notice {
    match words() {
        Some(w) => Notice { title: in_app_language(&n.title, &w), body: in_app_language(&n.body, &w), open: n.open.clone(), ids: n.ids.clone() },
        None => n.clone(),
    }
}

/// POST /api/app/notifications/words: the window's language and its notification words
async fn api_words(headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(mut v): Json<Value>) -> (StatusCode, Json<Value>) {
    // (this computer's own window only: a phone in another language doesn't change them)
    if !crate::panel_api::from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    if !v.is_object() || v.to_string().len() > 256 * 1024 {
        return (StatusCode::BAD_REQUEST, Json(json!({"error": "bad words"})));
    }
    if let Some(c) = v.get_mut("cats").and_then(Value::as_array_mut) {
        c.truncate(200);
    }
    let _ = crate::sys::write_atomic(&words_path(), v.to_string().as_bytes());
    *WORDS.lock().unwrap_or_else(|e| e.into_inner()) = Some(v);
    (StatusCode::OK, Json(json!({"ok": true})))
}

fn show(app: &tauri::AppHandle, n: &Notice) {
    let n = &translated(n);
    // Windows: our own toast, launching the page's loner-strike:// link when clicked, from the
    // banner or later from the notification center (the plugin only hears clicks on screen)
    #[cfg(windows)]
    if let Some(link) = crate::deeplink::career_link(&n.open, &wintoast::scheme()) {
        match wintoast::show(&n.title, &n.body, &link) {
            Ok(()) => return,
            Err(e) => crate::diagnostics::log_error("career notification", &e),
        }
    }
    use tauri_plugin_notification::NotificationExt;
    let id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let _ = app.notification().builder().id(id).title(&n.title).body(&n.body).extra("open", &n.open).show();
}

/// Windows' toasts for Career (careernotify::show): a protocol launch, so a click works from the
/// notification center too, after the toast left the screen: Windows opens the link, the app's
/// registered handler starts, and single-instance hands the link to the running app
/// (main.rs deep_links). Whose toast it is (the AUMID): the installed app's own identity, the
/// plugin's rule (a build run from a target folder is PowerShell's). A test build never uses the
/// installed app's identity or link: its own AUMID and scheme (LS_TOAST_AUMID, LS_TOAST_SCHEME
/// override both), so a click can never start the installed app.
#[cfg(windows)]
pub mod wintoast {
    use windows::core::HSTRING;
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};

    pub const POWERSHELL: &str = "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe";
    #[cfg(test)]
    pub const TEST_AUMID: &str = "LonerStrike.NotifyTest";
    #[cfg(test)]
    pub const TEST_SCHEME: &str = "loner-strike-notifytest";

    pub fn aumid() -> String {
        if let Ok(a) = std::env::var("LS_TOAST_AUMID") {
            return a;
        }
        #[cfg(test)]
        return TEST_AUMID.into();
        #[allow(unreachable_code)]
        {
            let dir = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_string_lossy().to_ascii_lowercase())).unwrap_or_default();
            if dir.ends_with("\\target\\debug") || dir.ends_with("\\target\\release") || dir.contains("\\target\\") {
                return POWERSHELL.into();
            }
            "gg.lonerstrike.app".into()
        }
    }

    pub fn scheme() -> String {
        if let Ok(s) = std::env::var("LS_TOAST_SCHEME") {
            return s;
        }
        #[cfg(test)]
        return TEST_SCHEME.into();
        #[allow(unreachable_code)]
        crate::deeplink::SCHEME.into()
    }

    fn esc(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
    }

    /// The toast's XML: title, body, and the link it launches
    pub fn xml(title: &str, body: &str, link: &str) -> String {
        format!(r#"<toast launch="{}" activationType="protocol" duration="short"><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual></toast>"#, esc(link), esc(title), esc(body))
    }

    pub fn show(title: &str, body: &str, link: &str) -> Result<(), String> {
        let go = || -> windows::core::Result<()> {
            let doc = XmlDocument::new()?;
            doc.LoadXml(&HSTRING::from(xml(title, body, link)))?;
            let toast = ToastNotification::CreateToastNotification(&doc)?;
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid()))?.Show(&toast)
        };
        go().map_err(|e| e.to_string())
    }
}

/// A notification was clicked: its page opens (the window comes back if it was hidden)
fn clicked(app: &tauri::AppHandle, open: Option<&str>) {
    if let Some(address) = open.filter(|a| crate::deeplink::notice_address(a)) {
        crate::deeplink::hand(address);
    }
    crate::tray::show_main(app);
    use tauri::Manager;
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.eval("window.dispatchEvent(new CustomEvent('ls-open'))");
    }
}

/// Whether Loner-Strike's window is the one in front (hidden to the tray or minimized: not)
fn focused(app: &tauri::AppHandle) -> bool {
    use tauri::Manager;
    app.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false) && w.is_focused().unwrap_or(false))
}

/// Starts watching (once, with the app)
pub fn watch(app: tauri::AppHandle) {
    if let Some(Value::Array(a)) = std::fs::read_to_string(feed_path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        *FEED.lock().unwrap_or_else(|e| e.into_inner()) = a.into_iter().take(RECENT).collect();
    }
    {
        use tauri_plugin_notification::NotificationExt;
        let h = app.clone();
        // (any click on any of the app's notifications: a join or a report just brings the app forward)
        let _ = app.notification().on_action(move |a| {
            let open = a.notification().and_then(|n| n.extra().get("open").and_then(|v| v.as_str()).map(String::from));
            clicked(&h, open.as_deref());
        });
    }
    std::thread::spawn(move || {
        let mut stamps: HashMap<String, SystemTime> = HashMap::new();
        let mut last_full = 0u64;
        loop {
            std::thread::sleep(Duration::from_secs(15));
            tick(&app, &mut stamps, &mut last_full);
        }
    });
}

fn tick(app: &tauri::AppHandle, stamps: &mut HashMap<String, SystemTime>, last_full: &mut u64) {
    let s = load();
    let at = now();
    let full = at >= *last_full + 600;
    if full {
        *last_full = at;
    }
    for e in std::fs::read_dir(save::root()).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
        let id = e.file_name().to_string_lossy().to_string();
        if !save::valid_id(&id) {
            continue;
        }
        let Some(m) = modified(&id) else { continue };
        if !full && stamps.get(&id) == Some(&m) {
            continue;
        }
        stamps.insert(id.clone(), m);
        if let Some((c, _)) = save::load_from(&save::dir(&id)) {
            look(&c, &s, at);
        }
    }
    let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if q.held.is_empty() {
        return;
    }
    // (the game's check runs a process lister: only with something waiting)
    let ctx = alerts::Now { at, minute: local_minute(at), in_game: crate::sys::game_running(), focused: focused(app) };
    let step = q.step(&s, ctx);
    drop(q);
    mark(&step.seen_in_app, "inApp");
    mark(&step.expired, "dropped");
    for n in &step.shown {
        mark(&n.ids, "shown");
        show(app, n);
    }
}

// ---- next nights (the phone page, the tray) ----------------------------------------------

/// Each open career's next night: Real time ones (with their time) first, soonest first
pub fn next_nights() -> Vec<Value> {
    let mut out: Vec<(u64, Value)> = save::list_in(&save::root())
        .into_iter()
        .filter(|c| crate::career::consequences::check_open(c).is_ok())
        .filter_map(|c| {
            let realtime = crate::career::pace::realtime(&c);
            let n = if realtime { c.nights.iter().find(|n| n.state == "next" && crate::career::pace::scheduled_kind(n)).or(c.next_night()) } else { c.next_night() }?;
            let at = crate::career::pace::at(n);
            let v = json!({"career": c.id, "clan": c.clan.name, "night": n.id, "kind": n.kind, "vs": c.clan_name(&n.vs), "map": n.map, "at": at, "realtime": realtime, "open": alerts::open(&c.id, "night", &n.id)});
            Some((if realtime { at.unwrap_or(u64::MAX - 1) } else { u64::MAX }, v))
        })
        .collect();
    out.sort_by_key(|(k, _)| *k);
    out.into_iter().map(|(_, v)| v).collect()
}

/// Whether any open career is on Real time (the tray only then)
pub fn realtime_active() -> bool {
    save::list_in(&save::root()).iter().any(|c| crate::career::pace::realtime(c) && crate::career::consequences::check_open(c).is_ok())
}

// ---- routes --------------------------------------------------------------------------------

fn view() -> Value {
    let s = load();
    let mut v = alerts::view(&s, current_preset());
    v["permission"] = json!(crate::notifyperm::state());
    // (a moment's body is one of alerts.rs's messages: its key beside it, so the panel shows it
    // translated; the notification itself was shown in English)
    let mut recent = FEED.lock().unwrap_or_else(|e| e.into_inner()).clone();
    for x in recent.iter_mut() {
        if let Some((k, a)) = x["body"].as_str().and_then(crate::i18n::key_of) {
            x["body_key"] = json!(k);
            x["body_args"] = a;
        }
    }
    v["recent"] = json!(recent);
    v["next"] = json!(next_nights());
    v["realtime"] = json!(realtime_active());
    v["trayAvailable"] = json!(crate::tray::available());
    v["platform"] = json!(std::env::consts::OS);
    v
}

async fn api_get() -> Json<Value> {
    Json(tokio::task::spawn_blocking(view).await.unwrap_or_else(|_| json!({})))
}

#[derive(serde::Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct SetReq {
    on: Option<bool>,
    /// a kind to true or false, or null to follow the preset again
    kinds: Option<serde_json::Map<String, Value>>,
    /// every kind back to the preset
    reset_kinds: bool,
    quiet_on: Option<bool>,
    quiet_from: Option<u32>,
    quiet_to: Option<u32>,
    background_only: Option<bool>,
    batch: Option<bool>,
    idle_nudge: Option<bool>,
    tray: Option<bool>,
}

fn forbidden() -> (StatusCode, Json<Value>) {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

async fn api_set(State(_st): State<Shared>, headers: HeaderMap, Json(req): Json<SetReq>) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || {
        let _l = SETTINGS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut s = load();
        let was_on = s.on;
        let mut turned_on = false;
        if let Some(v) = req.on {
            turned_on |= v && !was_on;
            s.on = v;
        }
        if req.reset_kinds {
            s.kinds.clear();
        }
        for (k, v) in req.kinds.unwrap_or_default() {
            if !alerts::KINDS.contains(&k.as_str()) {
                return Err(crate::i18n::Msg::new("notify.badKind", "That isn't one of Career's notifications.").en());
            }
            match v.as_bool() {
                Some(b) => {
                    turned_on |= b;
                    s.kinds.insert(k, b);
                }
                None => {
                    s.kinds.remove(&k);
                }
            }
        }
        for m in [req.quiet_from, req.quiet_to].into_iter().flatten() {
            if m >= 1440 {
                return Err(crate::i18n::Msg::new("notify.badTime", "Quiet hours are a time of day.").en());
            }
        }
        if let Some(v) = req.quiet_on {
            s.quiet_on = v;
        }
        if let Some(v) = req.quiet_from {
            s.quiet_from = v;
        }
        if let Some(v) = req.quiet_to {
            s.quiet_to = v;
        }
        if let Some(v) = req.background_only {
            s.background_only = v;
        }
        if let Some(v) = req.batch {
            s.batch = v;
        }
        if let Some(v) = req.idle_nudge {
            turned_on |= v;
            s.idle_nudge = v;
        }
        if let Some(v) = req.tray {
            turned_on |= v;
            s.tray = v;
        }
        save_settings(&s.clean())?;
        // (switching something on is the moment to ask the system, once: macOS)
        if turned_on && crate::notifyperm::state() == "notAsked" {
            crate::notifyperm::request();
        }
        Ok(())
    })
    .await
    .unwrap_or_else(|_| Err("couldn't save".into()));
    if let Err(e) = r {
        return (StatusCode::OK, Json(json!({"ok": false, "error": e})));
    }
    crate::tray::sync_soon();
    let mut v = tokio::task::spawn_blocking(view).await.unwrap_or_else(|_| json!({}));
    v["ok"] = json!(true);
    (StatusCode::OK, Json(v))
}

/// The system's own permission question (macOS shows it on the computer's screen): the app
/// window only, never the phone (F7-02)
async fn api_permission(headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    let state = tokio::task::spawn_blocking(crate::notifyperm::request).await.unwrap_or("unknown");
    (StatusCode::OK, Json(json!({"ok": true, "permission": state})))
}

async fn api_test(State(st): State<Shared>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else {
        return (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("notify.noWindow", "Notifications come from the app on this computer.").en()})));
    };
    let target = save::list_in(&save::root()).into_iter().next();
    let (open, title) = match &target {
        Some(c) => (alerts::open(&c.id, "week", ""), crate::i18n::Msg::new("career.notify.title", "{{clan}}: Career").arg("clan", &c.clan.name).en()),
        None => ("career:".to_string(), crate::i18n::Msg::new("career.notify.titleAll", "Loner-Strike Career").en()),
    };
    let body = crate::i18n::Msg::new("career.notify.test", "This is how Career's notifications look. Click it to open Career.").en();
    show(&app, &Notice { title, body, open, ids: vec![] });
    (StatusCode::OK, Json(json!({"ok": true, "permission": crate::notifyperm::state()})))
}

/// The system's notification settings, opened for the person (the permission hint's button;
/// never for agents: mcp/routes.rs LEFT_OUT). It opens on the computer's screen, so only the app
/// window asks for it, like every other dialog: a signed-in phone can't (F7-02).
async fn api_system_settings(headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    #[cfg(target_os = "macos")]
    let r = crate::sys::host_command("open").arg("x-apple.systempreferences:com.apple.Notifications-Settings.extension").spawn().map(crate::sys::reap);
    #[cfg(windows)]
    let r = crate::sys::command("explorer").arg("ms-settings:notifications").spawn().map(crate::sys::reap);
    #[cfg(not(any(target_os = "macos", windows)))]
    let r: std::io::Result<()> = Err(std::io::Error::other("no settings page"));
    match r {
        Ok(_) => (StatusCode::OK, Json(json!({"ok": true}))),
        Err(e) => (StatusCode::OK, Json(json!({"ok": false, "error": crate::i18n::Msg::new("notify.noSettings", "Couldn't open the system's notification settings ({{reason}}).").arg("reason", e).en()}))),
    }
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/app/notifications", get(api_get).post(api_set))
        .route("/api/app/notifications/permission", post(api_permission))
        .route("/api/app/notifications/test", post(api_test))
        .route("/api/app/notifications/words", post(api_words))
        .route("/api/app/notifications/system-settings", post(api_system_settings))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A career looked at for the first time announces nothing; what comes after does, once
    #[test]
    fn first_look_is_quiet_then_each_moment_once() {
        let mut c = crate::career::new_career("notify-seen-1", "cstrike", 1);
        c.events.clear();
        let _ = std::fs::remove_dir_all(save::dir(&c.id));
        save::save_to(&save::dir(&c.id), &c).unwrap();
        QUEUE.lock().unwrap().held.clear();
        let s = Settings::default();
        c.events.push(save::Event { id: "afterWin".into(), who: "leek".into(), chan: "#clan".into(), ..Default::default() });
        look(&c, &s, 100);
        assert!(QUEUE.lock().unwrap().held.is_empty(), "what's there at the first look isn't news");
        c.events.push(save::Event { id: "afterLoss".into(), who: "leek".into(), chan: "#clan".into(), night: "w2".into(), ..Default::default() });
        look(&c, &s, 200);
        look(&c, &s, 300);
        assert_eq!(QUEUE.lock().unwrap().held.len(), 1, "new, once");
        // a kind that's off is seen, not held
        let off = Settings { kinds: [("message".to_string(), false)].into_iter().collect(), ..Default::default() };
        c.events.push(save::Event { id: "afterWin".into(), who: "nap".into(), chan: "#clan".into(), night: "w3".into(), ..Default::default() });
        look(&c, &off, 400);
        look(&c, &s, 500);
        assert_eq!(QUEUE.lock().unwrap().held.len(), 1);
        QUEUE.lock().unwrap().held.clear();
        let _ = std::fs::remove_dir_all(save::dir(&c.id));
    }

    /// Development only, for a real check on a desktop (a person or a script clicks): a window
    /// with the app's page over a test app folder, a career, and after a few seconds the window
    /// minimized and a Locker room question for it: the notification shows, and a click on it
    /// opens Career's Locker room on #clan. Logs to LS_APP_DIR/notify-dev.log.
    /// `LS_APP_DIR=<folder> [LS_DEV_PORT=8041] [LS_DEV_SECS=240] cargo test career_notify_click_dev -- --ignored --nocapture`
    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    #[ignore]
    fn career_notify_click_dev() {
        use crate::server::{AppState, Listener};
        use std::io::Write;
        use std::sync::{Arc, OnceLock, RwLock};
        use tauri::Manager;
        let Some(dir) = std::env::var_os("LS_APP_DIR").map(PathBuf::from) else {
            eprintln!("Set LS_APP_DIR (a folder of its own).");
            return;
        };
        let port: u16 = std::env::var("LS_DEV_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8041);
        let secs: u64 = std::env::var("LS_DEV_SECS").ok().and_then(|p| p.parse().ok()).unwrap_or(240);
        let logf = dir.join("notify-dev.log");
        let log = move |line: String| {
            println!("{line}");
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&logf) {
                let _ = writeln!(f, "{} {line}", now());
            }
        };
        let id = "notify-dev";
        let mut c = crate::career::new_career(id, "cstrike", now());
        c.events.clear();
        let _ = std::fs::remove_dir_all(save::dir(id));
        save::save_to(&save::dir(id), &c).unwrap();
        save_settings(&Settings::default()).unwrap();
        let host = format!("127.0.0.1:{port}");
        let st: Shared = Arc::new(AppState {
            current: RwLock::new(None),
            hosts: RwLock::new(vec![host.clone(), format!("localhost:{port}")]),
            lan_hosts: RwLock::new(vec![]),
            token: RwLock::new(crate::app_api::load_settings().token.clone()),
            app: OnceLock::new(),
            phone: std::sync::Mutex::new(crate::app_api::Phone::default()),
        });
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        let api = crate::server::router(st.clone(), Listener::Local);
        let l = rt.block_on(tokio::net::TcpListener::bind(&host)).unwrap_or_else(|e| panic!("can't listen on {host}: {e} (set LS_DEV_PORT)"));
        rt.spawn(async move { axum::serve(l, api).await.unwrap() });
        log(format!("START api http://{host} app folder {}", dir.display()));
        let log2 = log.clone();
        let app = tauri::Builder::default()
            .any_thread()
            .plugin(tauri_plugin_notification::init())
            .setup(move |app| {
                let _ = st.app.set(app.handle().clone());
                let url: tauri::Url = format!("http://{host}/").parse().unwrap();
                // (its own browser data: never the installed app's)
                tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(url))
                    .title("Loner-Strike notification test")
                    .inner_size(1200.0, 820.0)
                    .data_directory(dir.join("webview"))
                    .initialization_script("try{localStorage.setItem('ls.setupLater','1');localStorage.setItem('ls.section','career');localStorage.setItem('ls.career','notify-dev');localStorage.setItem('ls.career.inside','1');localStorage.setItem('ls.career.tab','week')}catch(e){}")
                    .build()?;
                {
                    use tauri_plugin_notification::NotificationExt;
                    let l = log2.clone();
                    let _ = app.notification().on_action(move |a| {
                        let open = a.notification().and_then(|n| n.extra().get("open").cloned());
                        l(format!("CLICK action={} open={open:?}", a.action_id()));
                    });
                }
                watch(app.handle().clone());
                // Windows: the test toasts' own AUMID and link scheme, registered for this run
                // only (never the installed app's): a click from the notification center opens
                // the link, whose handler writes it down here, and this hands it on the way
                // single-instance does in the app (main.rs deep_links)
                #[cfg(windows)]
                {
                    let clicked = dir.join("clicked.txt");
                    let handler = dir.join("clicked.cmd");
                    let _ = std::fs::write(&handler, format!("@echo %1>> \"{}\"\r\n", clicked.display()));
                    let reg = |args: &[&str]| crate::sys::command("reg").args(args).output();
                    let aumid_key = format!("HKCU\\Software\\Classes\\AppUserModelId\\{}", wintoast::TEST_AUMID);
                    let _ = reg(&["add", &aumid_key, "/v", "DisplayName", "/d", "Loner-Strike notification test", "/f"]);
                    let scheme_key = format!("HKCU\\Software\\Classes\\{}", wintoast::TEST_SCHEME);
                    let _ = reg(&["add", &scheme_key, "/ve", "/d", "URL:Loner-Strike notification test", "/f"]);
                    let _ = reg(&["add", &scheme_key, "/v", "URL Protocol", "/d", "", "/f"]);
                    let _ = reg(&["add", &format!("{scheme_key}\\shell\\open\\command"), "/ve", "/d", &format!("\"{}\" \"%1\"", handler.display()), "/f"]);
                    log2(format!("REGISTERED {} and {}://", wintoast::TEST_AUMID, wintoast::TEST_SCHEME));
                    let h = app.handle().clone();
                    let l = log2.clone();
                    std::thread::spawn(move || {
                        let mut seen = 0usize;
                        let mut handed: Option<String> = None;
                        loop {
                            std::thread::sleep(Duration::from_millis(500));
                            let text = std::fs::read_to_string(&clicked).unwrap_or_default();
                            for line in text.lines().skip(seen).map(|x| x.trim().trim_matches('"').to_string()).filter(|x| !x.is_empty()) {
                                let link = line.replacen(wintoast::TEST_SCHEME, crate::deeplink::SCHEME, 1);
                                let ok = crate::deeplink::open(std::slice::from_ref(&link));
                                l(format!("LINK {line} -> {ok}"));
                                if ok {
                                    handed = crate::deeplink::waiting();
                                    crate::tray::show_main(&h);
                                    if let Some(w) = h.get_webview_window("main") {
                                        let _ = w.eval("window.dispatchEvent(new CustomEvent('ls-open'))");
                                    }
                                }
                            }
                            seen = text.lines().count();
                            if handed.is_some() && crate::deeplink::waiting().is_none() {
                                l(format!("PAGE TOOK {}", handed.take().unwrap_or_default()));
                            }
                        }
                    });
                }
                let h = app.handle().clone();
                let l = log2.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(20));
                    if let Some(w) = h.get_webview_window("main") {
                        let _ = w.minimize();
                    }
                    let (mut c, _) = save::load_from(&save::dir("notify-dev")).unwrap();
                    c.events.push(save::Event { id: "afterWin".into(), who: "leek".into(), chan: "#clan".into(), night: "dev".into(), ..Default::default() });
                    save::save_to(&save::dir("notify-dev"), &c).unwrap();
                    l("ASKED a Locker room question; window minimized".into());
                    let mut last = String::new();
                    for _ in 0..secs {
                        std::thread::sleep(Duration::from_secs(1));
                        let states: Vec<String> = FEED.lock().unwrap().iter().map(|x| format!("{}={}", x["id"].as_str().unwrap_or(""), x["state"].as_str().unwrap_or(""))).collect();
                        let now_states = states.join(",");
                        if now_states != last {
                            l(format!("FEED {now_states}"));
                            last = now_states;
                        }
                        let focused = h.get_webview_window("main").map(|w| (w.is_visible().unwrap_or(false), w.is_minimized().unwrap_or(false), w.is_focused().unwrap_or(false)));
                        if let Some((v, m, f)) = focused {
                            if v && !m && f && last.contains("=shown") {
                                l("WINDOW back in front".into());
                            }
                        }
                    }
                    #[cfg(windows)]
                    {
                        let reg = |args: &[&str]| crate::sys::command("reg").args(args).output();
                        let _ = reg(&["delete", &format!("HKCU\\Software\\Classes\\AppUserModelId\\{}", wintoast::TEST_AUMID), "/f"]);
                        let _ = reg(&["delete", &format!("HKCU\\Software\\Classes\\{}", wintoast::TEST_SCHEME), "/f"]);
                        l("UNREGISTERED the test AUMID and scheme".into());
                    }
                    l("END".into());
                    h.exit(0);
                });
                Ok(())
            })
            .build(crate::context())
            .expect("the test window");
        // (a page asking for its link: deeplink.rs's take shows in the log as the app's own)
        app.run(|_, _| {});
    }

    /// Windows' toast: escaped, launching the page's link; a test build's own AUMID and scheme
    #[cfg(windows)]
    #[test]
    fn windows_toasts_launch_the_page_and_never_the_installed_app_in_tests() {
        let x = wintoast::xml("A & B: Career", "<Vex> in #clan wants an answer.", "loner-strike-notifytest://career/c-1/locker/~clan");
        assert!(x.contains(r#"launch="loner-strike-notifytest://career/c-1/locker/~clan""#) && x.contains(r#"activationType="protocol""#));
        assert!(x.contains("A &amp; B") && x.contains("&lt;Vex&gt;"));
        assert_eq!(wintoast::aumid(), std::env::var("LS_TOAST_AUMID").unwrap_or_else(|_| wintoast::TEST_AUMID.into()));
        assert_ne!(wintoast::aumid(), "gg.lonerstrike.app");
        assert_ne!(wintoast::scheme(), crate::deeplink::SCHEME);
    }

    #[test]
    fn local_minutes_stay_in_a_day() {
        assert!(local_minute(0) < 1440 && local_minute(1_765_000_000) < 1440);
    }
}
