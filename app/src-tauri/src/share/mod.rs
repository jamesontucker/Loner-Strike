//! Share cards: pictures of what the player has been doing (a match, a play, a Career moment, a
//! creation, their squad, a page) for social media and Discord. Always the player's own click:
//! nothing is ever posted by itself.
//!
//! - `GET  /api/cards`                 the templates, the in-game name (for the "show my name"
//!                                     switch), and whether a Discord webhook is set
//! - `POST /api/cards/render`          a card -> `{png (base64), width, height, hidden}` (no
//!                                     `hidden` for an agent: from_agent); the preview every
//!                                     share starts with
//! - `POST /api/cards/save`            the card saved where the player picks (the system's dialog)
//! - `POST /api/cards/copy`            the card on the clipboard as a picture
//! - `POST /api/cards/os-share`        the system's share sheet with the card (macOS, Windows)
//! - `POST /api/cards/discord/hook`    the player's Discord webhook (`{url}`, "" removes it)
//! - `POST /api/cards/discord/post`    the card posted to that webhook, with a message; the page
//!                                     asks the player first (and agents are asked, mcp/routes.rs)
//!
//! Every action renders the card again from its data (rendering is deterministic, so it's the
//! picture the preview showed), each time through the privacy filter (privacy.rs): what leaves
//! the app is always filtered, whatever the page sent. All routes are the app window's own
//! (X-Panel; never the phone, LAN or shared-control listeners).
//!
//! The webhook is kept in <app dir>/share/discord-hook.txt: not in the app's settings, so it
//! isn't in backups or exports, and agents never read it.

pub mod card;
mod native;
pub mod privacy;
pub mod text;
#[cfg(test)]
mod tests;

use crate::server::Shared;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use card::CardReq;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;

type Reply = (StatusCode, Json<Value>);

/// Cards carry pictures (a whole clan website is a tall PNG): base64 of up to 40 MB of them.
const BODY_LIMIT: usize = 56 << 20;

fn ok(v: Value) -> Reply {
    (StatusCode::OK, Json(v))
}

fn err(e: impl Into<String>) -> Reply {
    (StatusCode::OK, Json(json!({"error": e.into()})))
}

fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Reply {
    match tokio::task::spawn_blocking(f).await {
        Ok(Ok(v)) => ok(v),
        Ok(Err(e)) => err(e),
        Err(_) => err("Loner-Strike hit an internal error. Try again."),
    }
}

// ---- privacy here -----------------------------------------------------------------------------

/// What this computer keeps private: the Steam account's sign-in names, every server's join,
/// console and HLTV passwords and website-status secrets (servers on another machine too: their
/// files are kept here), the share and website-status Discord webhooks, a remote machine's
/// address, the computer's user name, and the player's names (in-game and Steam). Read only to
/// hide them: never logged.
pub fn private_here(show_name: bool) -> privacy::Private {
    let mut words = crate::steam::account_names();
    for e in crate::servers::load().iter() {
        let g = e.dir.join(&e.game);
        for f in [g.join("server.cfg"), g.join("listenserver.cfg")] {
            if let Ok(t) = std::fs::read_to_string(&f) {
                words.extend(cfg_passwords(&t));
            }
        }
        // the panel's RCON password, Owners' passwords and the join password (the files
        // diagnostics leaves out)
        words.extend(crate::diagnostics::folder_secrets(&g));
        words.push(e.hltv.password.clone());
        words.extend(crate::hltv::admin_password(e));
        words.extend(crate::webstatus::saved_token(&e.id));
        for h in crate::webstatus::saved_hooks(&e.id) {
            words.extend(hook_words(&h));
        }
        if let Some(r) = &e.remote {
            words.push(r.host.clone());
        }
    }
    if let Some(h) = hook() {
        words.extend(hook_words(&h));
    }
    words.extend(user_names());
    words.iter_mut().for_each(|w| *w = w.trim().to_string());
    words.retain(|w| w.chars().count() >= 3);
    words.sort();
    words.dedup();
    let mut names: Vec<String> = [crate::steam::player_name(), crate::steam::persona_name()].into_iter().flatten().collect();
    names.dedup();
    privacy::Private { words, names, show_name }
}

/// A Discord webhook link and its token (the last part) on its own.
pub fn hook_words(url: &str) -> Vec<String> {
    let url = url.trim();
    let mut out = vec![url.to_string()];
    if let Some(token) = url.trim_end_matches('/').rsplit('/').next().filter(|t| t.len() >= 16) {
        out.push(token.to_string());
    }
    out
}

/// The computer's user name (its home folder's name, and what the system says), but not a
/// common word one ("admin" on a card is someone's rank, not this computer).
fn user_names() -> Vec<String> {
    let mut out: Vec<String> = ["USER", "USERNAME", "LOGNAME"].iter().filter_map(|k| std::env::var(k).ok()).collect();
    out.extend(dirs::home_dir().and_then(|h| h.file_name().map(|n| n.to_string_lossy().to_string())));
    out.retain(|n| plain_user_name(n));
    out
}

/// Whether a user name is worth hiding everywhere (not a word every card could have).
pub fn plain_user_name(n: &str) -> bool {
    const COMMON: &[&str] = &["user", "admin", "administrator", "root", "owner", "guest", "player", "ubuntu", "steam", "public", "default", "home", "users"];
    let n = n.trim();
    n.chars().count() >= 3 && !COMMON.iter().any(|c| n.eq_ignore_ascii_case(c))
}

/// The values of `sv_password` and `rcon_password` lines in a .cfg.
pub fn cfg_passwords(t: &str) -> Vec<String> {
    t.lines()
        .filter_map(|l| {
            let l = l.split("//").next().unwrap_or("").trim();
            let (k, v) = l.split_once(char::is_whitespace)?;
            ["sv_password", "rcon_password"].contains(&k.to_ascii_lowercase().as_str()).then(|| v.trim().trim_matches('"').to_string())
        })
        .filter(|v| !v.is_empty())
        .collect()
}

/// The card cleaned for sharing; how many things were hidden.
pub fn cleaned(mut req: CardReq, p: &privacy::Private) -> (CardReq, usize) {
    let mut hidden = privacy::clean(&mut req.data, p);
    let (cap, n) = privacy::clean_text(&req.caption, p);
    req.caption = cap.chars().take(280).collect();
    hidden += n;
    (req, hidden)
}

/// A card made for sharing: cleaned, rendered, and its file name (from the cleaned card).
struct Made {
    png: Vec<u8>,
    w: u32,
    h: u32,
    hidden: usize,
    file: String,
}

/// Cleans and renders a card; everything about it that leaves the app comes from the cleaned card.
fn make(req: CardReq) -> Result<Made, String> {
    let p = private_here(req.show_name.unwrap_or(true));
    let (req, hidden) = cleaned(req, &p);
    let (png, w, h) = card::render(&req)?;
    Ok(Made { png, w, h, hidden, file: clean_file_name(&req, &p) })
}

/// The file name of a cleaned card, cleaned again (a name goes with the picture to Discord or a
/// share sheet).
pub fn clean_file_name(req: &CardReq, p: &privacy::Private) -> String {
    let (name, _) = privacy::clean_text(&file_name(req), p);
    let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')).collect();
    if name.len() < 6 || !name.ends_with(".png") { format!("loner-strike-{}.png", req.template.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>()) } else { name }
}

/// A file name for a card: loner-strike-<template>-<what>.png, plain characters only.
fn file_name(req: &CardReq) -> String {
    let what = ["name", "map", "title", "player", "event", "cup"].iter().map(|k| card::s(&req.data, k)).find(|s| !s.is_empty()).unwrap_or_default();
    let mut base = format!("loner-strike-{}-{}", req.template, what);
    base = base.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' }).collect();
    while base.contains("--") {
        base = base.replace("--", "-");
    }
    format!("{}.png", base.trim_matches('-').chars().take(80).collect::<String>())
}

// ---- the webhook ------------------------------------------------------------------------------

fn hook_file() -> PathBuf {
    crate::sys::app_dir().join("share").join("discord-hook.txt")
}

fn hook() -> Option<String> {
    std::fs::read_to_string(hook_file()).ok().and_then(|t| crate::webstatus::clean_hook(&t).ok())
}

/// A multipart body for Discord: the message as payload_json, then the picture.
pub fn discord_body(message: &str, png: &[u8], file: &str, boundary: &str) -> Vec<u8> {
    // no pings from a shared card: @everyone and friends stay plain text
    let payload = json!({"content": message, "allowed_mentions": {"parse": []}, "attachments": [{"id": 0, "filename": file}]});
    let mut b = Vec::with_capacity(png.len() + 1024);
    b.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"payload_json\"\r\nContent-Type: application/json\r\n\r\n{payload}\r\n").as_bytes());
    b.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"files[0]\"; filename=\"{file}\"\r\nContent-Type: image/png\r\n\r\n").as_bytes());
    b.extend_from_slice(png);
    b.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    b
}

// ---- routes -----------------------------------------------------------------------------------

async fn api_get(h: HeaderMap) -> Reply {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(|| {
        let templates: Vec<Value> = card::TEMPLATES.iter().map(|(id, what)| json!({"id": id, "what": what})).collect();
        Ok(json!({"templates": templates, "name": crate::steam::player_name(), "discord": hook().is_some(), "share_sheet": native::available()}))
    })
    .await
}

/// Set on every request an agent makes through the connector (mcp/catalog.rs call); the app's
/// own pages never send it.
pub const AGENT_HEADER: &str = "x-ls-agent";

pub fn from_agent(h: &HeaderMap) -> bool {
    h.contains_key(AGENT_HEADER)
}

/// What render answers. The picture, its file name and how many things were hidden are for the
/// person's own page only: an agent could try words one by one and learn from the count, or from
/// "[hidden]" in the picture, which are private here. An agent gets only that it worked, the
/// template and the size; to share it goes through the Ask flow, where the person sees the card.
pub fn render_answer(png: &[u8], w: u32, h: u32, hidden: usize, file: &str, template: &str, agent: bool) -> Value {
    if agent {
        return json!({"ok": true, "template": template, "width": w, "height": h});
    }
    json!({"png": base64::engine::general_purpose::STANDARD.encode(png), "width": w, "height": h, "file": file, "hidden": hidden})
}

async fn api_render(h: HeaderMap, Json(req): Json<CardReq>) -> Reply {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let agent = from_agent(&h);
    blocking(move || {
        let template = req.template.clone();
        let m = make(req)?;
        Ok(render_answer(&m.png, m.w, m.h, m.hidden, &m.file, &template, agent))
    })
    .await
}

async fn api_save(State(st): State<Shared>, h: HeaderMap, Json(req): Json<CardReq>) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return err(crate::i18n::Msg::new("share.saveNeedsWindow", "Saving pictures needs the Loner-Strike window.").en()) };
    blocking(move || {
        let Made { png, file: name, .. } = make(req)?;
        let Some(dest) = app.dialog().file().set_title("Save the card").set_file_name(&name).add_filter("PNG picture", &["png"]).blocking_save_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let dest = dest.into_path().map_err(|e| e.to_string())?;
        std::fs::write(&dest, png).map_err(|e| crate::i18n::Msg::new("tools.assets.couldntSaveWhy", "Couldn't save it: {{reason}}").arg("reason", e).en())?;
        Ok(json!({"ok": true, "message": crate::i18n::Msg::new("tools.assets.saved", "Saved {{file}}.").arg("file", dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).en()}))
    })
    .await
}

async fn api_copy(h: HeaderMap, Json(req): Json<CardReq>) -> Reply {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || {
        let png = make(req)?.png;
        native::copy_png(&png)?;
        Ok(json!({"ok": true, "message": crate::i18n::Msg::new("share.copied", "Copied the picture. Paste it into a post or a chat.").en()}))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct OsShareReq {
    card: CardReq,
    /// where the share button is in the window (CSS pixels), for the sheet to point at
    x: f64,
    y: f64,
}

async fn api_os_share(State(st): State<Shared>, h: HeaderMap, Json(req): Json<OsShareReq>) -> Reply {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return err(crate::i18n::Msg::new("share.sheetNeedsWindow", "Sharing needs the Loner-Strike window.").en()) };
    blocking(move || {
        let Made { png, file: name, .. } = make(req.card)?;
        // the file the sheet hands on: in a folder of its own, replaced each time
        let dir = crate::sys::app_dir().join("share").join("outbox");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(&name);
        std::fs::write(&path, png).map_err(|e| e.to_string())?;
        native::share_sheet(&app, &path, req.x, req.y)?;
        Ok(json!({"ok": true}))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct HookReq {
    url: String,
}

async fn api_hook(h: HeaderMap, Json(req): Json<HookReq>) -> Reply {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || {
        let file = hook_file();
        if req.url.trim().is_empty() {
            let _ = std::fs::remove_file(&file);
            return Ok(json!({"ok": true, "discord": false, "message": crate::i18n::Msg::new("share.hookRemoved", "Removed the Discord webhook.").en()}));
        }
        let url = crate::webstatus::clean_hook(&req.url)?;
        if let Some(d) = file.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        crate::sys::write_private(&file, url.as_bytes()).map_err(|e| e.to_string())?;
        Ok(json!({"ok": true, "discord": true, "message": crate::i18n::Msg::new("share.hookSaved", "Saved. Cards go to that channel when you press Post to Discord.").en()}))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PostReq {
    card: CardReq,
    message: String,
}

async fn api_post(h: HeaderMap, Json(req): Json<PostReq>) -> Reply {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || {
        let Some(url) = hook() else { return Err(crate::i18n::Msg::new("share.noHook", "Set your Discord webhook first (Share settings, Discord).").en()) };
        let p = private_here(req.card.show_name.unwrap_or(true));
        let (card, _) = cleaned(req.card, &p);
        let name = clean_file_name(&card, &p);
        let (message, _) = privacy::clean_text(&req.message, &p);
        let message: String = message.chars().take(1900).collect();
        let (png, ..) = card::render(&card)?;
        let boundary = format!("lonerstrike{:016x}", rand::random::<u64>());
        let body = discord_body(&message, &png, &name, &boundary);
        let r = crate::sys::http()
            .post(format!("{url}?wait=true"))
            .header("Content-Type", format!("multipart/form-data; boundary={boundary}"))
            .timeout(std::time::Duration::from_secs(60))
            .body(body)
            .send()
            .map_err(|_| crate::i18n::Msg::new("share.discordUnreachable", "Couldn't reach Discord. Check your connection and try again.").en())?;
        match r.status().as_u16() {
            200..=299 => Ok(json!({"ok": true, "message": crate::i18n::Msg::new("share.posted", "Posted to Discord.").en()})),
            401 | 403 | 404 => Err(crate::i18n::Msg::new("share.hookGone", "Discord didn't take it: the webhook was deleted or its link is wrong. Set it again in Share settings.").en()),
            413 => Err(crate::i18n::Msg::new("share.tooBig", "Discord says the picture is too big.").en()),
            429 => Err(crate::i18n::Msg::new("share.slowDown", "Discord asks to slow down. Try again in a minute.").en()),
            s => Err(crate::i18n::Msg::new("share.discordRefused", "Discord didn't take it (error {{status}}).").arg("status", s).en()),
        }
    })
    .await
}

/// The app window's routes (local only).
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/cards", get(api_get))
        .route("/api/cards/render", post(api_render).layer(DefaultBodyLimit::max(BODY_LIMIT)))
        .route("/api/cards/save", post(api_save).layer(DefaultBodyLimit::max(BODY_LIMIT)))
        .route("/api/cards/copy", post(api_copy).layer(DefaultBodyLimit::max(BODY_LIMIT)))
        .route("/api/cards/os-share", post(api_os_share).layer(DefaultBodyLimit::max(BODY_LIMIT)))
        .route("/api/cards/discord/hook", post(api_hook))
        .route("/api/cards/discord/post", post(api_post).layer(DefaultBodyLimit::max(BODY_LIMIT)))
}
