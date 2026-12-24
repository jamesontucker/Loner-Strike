//! The host-friend link for co-op Career (CAREER-PLAN.md "Co-op Career", part 1).
//!
//! It lives inside shared control's TLS listener (control/mod.rs: same certificate, same port,
//! same connection limits) but is its own scope: every path under /api/coop/ goes to `guard`
//! here and never to shared control's rules, and a clanmate's key is only ever looked up here
//! (a helper's key never opens a co-op path, a clanmate's never opens anything else).
//!
//! 1. an invite (`LSC1.`): one person, one day, works once; only its hash is kept
//! 2. redeeming it gives the friend's app a 32-byte key (shown once to that app, hash kept)
//! 3. each request: the key, the same major.minor version, then the path must be one of the
//!    few a clanmate may use (deny by default), pinned to the one career they were given
//! 4. remove: the key hash goes at once (open connections end within the listener's limits)
//!
//! Kept in coop.json in the app's folder (private file), never in the career's own save (so
//! exports and backups of a career never carry anyone's key).

use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

/// The invite's prefix: what it is, and the format's version
pub const INVITE_PREFIX: &str = "LSC1.";
/// How long an invite works
pub const INVITE_HOURS: u64 = 24;
/// Unused invites a career can have at once (one per friend is the norm)
const MAX_INVITES: usize = 8;
/// People besides the host in one co-op clan
pub const MAX_FRIENDS: usize = 4;
/// The biggest request body a clanmate's app sends (a chat line, a player, a vote)
const MAX_BODY: usize = 64 * 1024;

/// A friend in one co-op career.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Mate {
    pub id: String,
    /// the career they were given
    pub career: String,
    /// their name as their app sent it (cleaned)
    pub name: String,
    /// their SteamID (from their app; "" when it couldn't tell)
    #[serde(default)]
    pub steam: String,
    /// their player in the clan ("" until they've made one)
    #[serde(default)]
    pub player: String,
    /// sha256 of their key
    key: String,
    pub added: String,
    #[serde(default)]
    pub seen: Option<u64>,
    /// stage 2: may start the ready check, set the five, answer clan events while the captain is away
    #[serde(default)]
    pub officer: bool,
    /// their app's version when last seen
    #[serde(default)]
    pub version: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Invite {
    id: String,
    /// sha256 of the invite's secret
    code: String,
    career: String,
    expires: u64,
}

#[derive(Serialize, Deserialize, Default)]
struct Store {
    #[serde(default)]
    mates: Vec<Mate>,
    #[serde(default)]
    invites: Vec<Invite>,
}

/// Set on a request a clanmate's app sent, once `guard` let it through
#[derive(Clone, Debug)]
pub struct Clanmate(pub Mate);

static STORE: Mutex<()> = Mutex::new(());

fn store_path() -> PathBuf {
    crate::sys::app_dir().join("coop.json")
}

fn read_store() -> Result<Store, String> {
    match std::fs::read_to_string(store_path()) {
        Ok(t) => {
            crate::sys::tighten(&store_path());
            serde_json::from_str(&t).map_err(|_| crate::i18n::Msg::new("coop.storeDamaged", "The co-op settings file is damaged.").en())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Store::default()),
        Err(e) => Err(crate::i18n::Msg::new("coop.storeUnreadable", "Couldn't read the co-op settings ({{reason}}).").arg("reason", &e).en()),
    }
}

fn save(s: &Store) -> Result<(), String> {
    let _ = std::fs::create_dir_all(crate::sys::app_dir());
    crate::sys::write_private(&store_path(), serde_json::to_string_pretty(s).unwrap_or_default().as_bytes()).map_err(|e| crate::i18n::Msg::new("coop.storeUnsaved", "Couldn't save the co-op settings ({{reason}}).").arg("reason", &e).en())
}

fn edit<T>(f: impl FnOnce(&mut Store) -> Result<T, String>) -> Result<T, String> {
    let _g = STORE.lock().unwrap_or_else(|e| e.into_inner());
    // never an empty store saved over one that couldn't be read
    let mut s = read_store()?;
    let out = f(&mut s)?;
    save(&s)?;
    Ok(out)
}

fn now() -> u64 {
    crate::sys::now() as u64
}

/// Whether the listener has to run for co-op: someone in a co-op clan, or an invite still open
pub fn in_use() -> bool {
    read_store().map_or(false, |s| !s.mates.is_empty() || s.invites.iter().any(|i| i.expires > now()))
}

/// The friends in a career
pub fn mates(career: &str) -> Vec<Mate> {
    read_store().map(|s| s.mates.into_iter().filter(|m| m.career == career).collect()).unwrap_or_default()
}

pub fn mate(id: &str) -> Option<Mate> {
    read_store().ok()?.mates.into_iter().find(|m| m.id == id)
}

/// Open invites for a career: (id, expires)
pub fn invites(career: &str) -> Vec<(String, u64)> {
    read_store().map(|s| s.invites.into_iter().filter(|i| i.career == career && i.expires > now()).map(|i| (i.id, i.expires)).collect()).unwrap_or_default()
}

/// Changes a friend's entry (player made, officer, seen)
pub fn update(id: &str, f: impl FnOnce(&mut Mate)) -> Result<(), String> {
    edit(|s| {
        let m = s.mates.iter_mut().find(|m| m.id == id).ok_or_else(|| crate::i18n::Msg::new("coop.notAMate", "That friend isn't in the clan any more.").en())?;
        f(m);
        Ok(())
    })
}

// ---- invites -------------------------------------------------------------------------

/// What an invite carries (base64 JSON after INVITE_PREFIX)
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct InviteText {
    /// addresses (host or host:port) to try, in order
    pub a: Vec<String>,
    /// the listener's port
    pub p: u16,
    /// sha256 of the host's certificate
    pub f: String,
    /// the invite's secret
    pub c: String,
    /// the clan's name, to show before joining
    pub n: String,
    /// the game (cstrike or czero)
    pub g: String,
    /// the host's name, to show before joining
    pub h: String,
}

pub fn encode_invite(t: &InviteText) -> String {
    format!("{INVITE_PREFIX}{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(serde_json::to_vec(t).unwrap_or_default()))
}

/// An invite as pasted: checked before anything is sent anywhere. A co-op invite always pins the
/// host's certificate (no https:// tunnel form: the host's app is the only end it may reach).
pub fn decode_invite(s: &str) -> Option<InviteText> {
    let body = s.trim().strip_prefix(INVITE_PREFIX)?;
    if body.len() > 4096 {
        return None;
    }
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(body).ok()?;
    let t: InviteText = serde_json::from_slice(&bytes).ok()?;
    let hexish = |x: &str, n: usize| x.len() == n && x.chars().all(|c| c.is_ascii_hexdigit());
    let ok = !t.a.is_empty() && t.a.len() <= 8 && t.a.iter().all(|a| a.len() <= 253 && !a.contains('/') && !a.contains('@')) && hexish(&t.f, 64) && hexish(&t.c, 32) && t.n.chars().count() <= 64 && t.h.chars().count() <= 32 && ["cstrike", "czero"].contains(&t.g.as_str()) && t.p > 0;
    ok.then_some(t)
}

/// A new invite to a career: (invite id, the text to send). `addresses`: where friends reach this
/// computer (shared with shared control's list), `host`: the host's name for the friend to see.
pub fn invite(career: &str, clan_name: &str, game: &str, host: &str) -> Result<(String, String), String> {
    let (addrs, port) = crate::control::share_addresses();
    if addrs.is_empty() {
        return Err(crate::i18n::Msg::new("coop.sayWhere", "Say where friends reach this computer first (Reach, above).").en());
    }
    let fingerprint = crate::control::tls::fingerprint()?;
    let secret = crate::control::random_hex(16);
    let id = crate::control::random_hex(4);
    edit(|s| {
        s.invites.retain(|i| i.expires > now());
        if s.mates.iter().filter(|m| m.career == career).count() + s.invites.iter().filter(|i| i.career == career).count() >= MAX_FRIENDS {
            return Err(crate::i18n::Msg::new("coop.full", "A co-op clan has at most five people: you and four friends (open invites count).").en());
        }
        if s.invites.iter().filter(|i| i.career == career).count() >= MAX_INVITES {
            return Err(crate::i18n::Msg::new("coop.tooManyInvites", "There are already enough open invites. Wait for them to be used or run out (a day).").en());
        }
        s.invites.push(Invite { id: id.clone(), code: crate::control::sha(&secret), career: career.into(), expires: now() + INVITE_HOURS * 3600 });
        Ok(())
    })?;
    let text = encode_invite(&InviteText { a: addrs, p: port, f: fingerprint, c: secret, n: clan_name.chars().take(64).collect(), g: game.into(), h: host.chars().filter(|c| !c.is_control()).take(32).collect() });
    Ok((id, text))
}

/// The host cancels an invite nobody has used yet
pub fn cancel_invite(career: &str, id: &str) -> Result<(), String> {
    edit(|s| {
        let n = s.invites.len();
        s.invites.retain(|i| !(i.career == career && i.id == id));
        if s.invites.len() == n {
            return Err(crate::i18n::Msg::new("coop.inviteGone", "That invite was already used, canceled or ran out.").en());
        }
        Ok(())
    })
}

/// A SteamID as the game writes it, or "" (anything else a friend's app sends is dropped)
pub fn clean_steam(s: &str) -> String {
    let s = s.trim().to_uppercase();
    if crate::control::common::valid_steamid(&s) {
        s
    } else {
        String::new()
    }
}

/// Turns an invite's secret into a clanmate: their key comes back (once).
pub fn redeem(secret: &str, name: &str, steam: &str, version: &str, may_join: &dyn Fn(&str) -> Result<(), String>) -> Result<(Mate, String), String> {
    let name: String = name.trim().chars().filter(|c| !c.is_control() && !matches!(c, '<' | '>' | '"' | '\\')).take(24).collect();
    let name = if name.chars().count() < 2 { "Friend".to_string() } else { name };
    let steam = clean_steam(steam);
    let key = crate::control::random_hex(32);
    let m = edit(|s| {
        let code = crate::control::sha(secret.trim());
        let i = s.invites.iter().position(|i| i.code == code && i.expires > now()).ok_or_else(|| crate::i18n::Msg::new("coop.inviteDoesntWork", "That invite doesn't work any more. Ask for a new one.").en())?;
        let career = s.invites[i].career.clone();
        may_join(&career)?;
        // (one person, one place: the same Steam account can't join a clan twice)
        if !steam.is_empty() && s.mates.iter().any(|m| m.career == career && m.steam == steam) {
            return Err(crate::i18n::Msg::new("coop.alreadyIn", "You're already in this clan.").en());
        }
        s.invites.remove(i);
        let m = Mate { id: crate::control::random_hex(6), career, name, steam: steam.clone(), player: String::new(), key: crate::control::sha(&key), added: crate::sys::stamp(), seen: Some(now()), officer: false, version: version.chars().take(16).collect() };
        s.mates.push(m.clone());
        Ok(m)
    })?;
    Ok((m, key))
}

/// A friend whose app couldn't tell their SteamID when they joined sends it later (their app
/// reads it from their own Steam): only into an empty one, never the host's (`host`), never one
/// another friend in the clan has. Without it their player can only ever be a bot on co-op nights
/// (people(): the night's server knows people by SteamID).
pub fn fill_steam(id: &str, steam: &str, host: &str) -> Result<(), String> {
    let steam = clean_steam(steam);
    if steam.is_empty() {
        return Err(crate::i18n::Msg::new("coop.badSteam", "That isn't a SteamID.").en());
    }
    if !host.is_empty() && crate::control::common::same_steamid(&steam, host) {
        return Err(crate::i18n::Msg::new("coop.steamIsHost", "That's the host's SteamID. Send it from your own computer, signed in to your own Steam.").en());
    }
    edit(|s| {
        let m = s.mates.iter().find(|m| m.id == id).ok_or_else(|| crate::i18n::Msg::new("coop.notAMate", "That friend isn't in the clan any more.").en())?;
        if !m.steam.is_empty() {
            return if crate::control::common::same_steamid(&m.steam, &steam) { Ok(()) } else { Err(crate::i18n::Msg::new("coop.steamSet", "The host's app already has a SteamID for you. To change it, leave the clan and join again with a new invite.").en()) };
        }
        let career = m.career.clone();
        if s.mates.iter().any(|x| x.id != id && x.career == career && crate::control::common::same_steamid(&x.steam, &steam)) {
            return Err(crate::i18n::Msg::new("coop.steamTaken", "Someone else in the clan already plays with that SteamID.").en());
        }
        if let Some(m) = s.mates.iter_mut().find(|m| m.id == id) {
            m.steam = steam.clone();
        }
        Ok(())
    })
}

/// Takes a friend out: their key stops working at once. The removed entry comes back.
pub fn remove(id: &str) -> Result<Mate, String> {
    let gone = edit(|s| {
        let i = s.mates.iter().position(|m| m.id == id).ok_or_else(|| crate::i18n::Msg::new("coop.notAMate", "That friend isn't in the clan any more.").en())?;
        Ok(s.mates.remove(i))
    })?;
    crate::control::quiet_if_unused();
    Ok(gone)
}

/// A career is deleted (or co-op turned off): nobody keeps access to it.
pub fn forget_career(career: &str) -> Vec<Mate> {
    let gone = edit(|s| {
        let gone: Vec<Mate> = s.mates.iter().filter(|m| m.career == career).cloned().collect();
        s.mates.retain(|m| m.career != career);
        s.invites.retain(|i| i.career != career);
        Ok(gone)
    })
    .unwrap_or_default();
    crate::control::quiet_if_unused();
    gone
}

fn mate_for(key: &str) -> Result<Option<Mate>, String> {
    if key.len() != 64 || !key.chars().all(|c| c.is_ascii_hexdigit()) {
        return Ok(None);
    }
    let h = crate::control::sha(key);
    Ok(read_store()?.mates.into_iter().find(|m| m.key == h))
}

fn seen(id: &str, version: &str) {
    // (at most once a minute, whatever the request says its version is)
    let due = read_store().map_or(false, |s| s.mates.iter().any(|m| m.id == id && m.seen.map_or(true, |t| now() > t + 60)));
    if due {
        let v: String = version.chars().take(16).collect();
        let _ = update(id, |m| {
            m.seen = Some(now());
            m.version = v;
        });
    }
}

// ---- the guard ------------------------------------------------------------------------

/// What a clanmate's app may ask for (method, path): nothing else gets through
pub const FRIEND_PATHS: &[(&str, &str)] = &[
    ("GET", "/api/coop/friend/view"),
    ("POST", "/api/coop/friend/player"),
    ("POST", "/api/coop/friend/ready"),
    ("POST", "/api/coop/friend/say"),
    ("POST", "/api/coop/friend/join"),
    ("POST", "/api/coop/friend/leave"),
    ("POST", "/api/coop/friend/available"),
    ("POST", "/api/coop/friend/crashed"),
    // stage 2
    ("POST", "/api/coop/friend/vote"),
    ("POST", "/api/coop/friend/suggest"),
    ("POST", "/api/coop/friend/offnight"),
    ("POST", "/api/coop/friend/officer"),
    // game feel: a night's scrapbook card
    ("POST", "/api/coop/friend/card"),
    // what the bots remember from what this friend said (theirs alone: career/lockermem.rs)
    ("POST", "/api/coop/friend/forget"),
    // their SteamID, when their app couldn't tell it at join (only into an empty one)
    ("POST", "/api/coop/friend/steam"),
];

/// Changes a clanmate's app may send a minute (each one loads and saves the career)
const POSTS_PER_MINUTE: usize = 20;
/// Looks a clanmate's app may take a minute (each one loads and renders the whole career: F7-04).
/// Their app looks every 5 to 20 seconds while a co-op page is open (two pages: about 20 a
/// minute), and once after each change; a loop of looks is held to one a second.
const GETS_PER_MINUTE: usize = 60;

/// Whether a clanmate's request is within their limit for its method (a minute, sliding)
fn may_send(mate: &str, method: &str) -> bool {
    static SENT: Mutex<Option<std::collections::HashMap<(String, bool), Vec<u64>>>> = Mutex::new(None);
    let post = method == "POST";
    let most = if post { POSTS_PER_MINUTE } else { GETS_PER_MINUTE };
    let t = now();
    let mut g = SENT.lock().unwrap_or_else(|e| e.into_inner());
    let v = g.get_or_insert_with(std::collections::HashMap::new).entry((mate.to_string(), post)).or_default();
    v.retain(|x| t < x + 60);
    if v.len() >= most {
        return false;
    }
    v.push(t);
    true
}

fn refuse(status: StatusCode, why: &str) -> Response {
    (status, Json(json!({"error": why}))).into_response()
}

/// Every /api/coop/ request on the sharing listener (control::guard sends them here first).
pub async fn guard(mut parts: axum::http::request::Parts, body: Body, next: Next) -> Response {
    let path = parts.uri.path().to_string();
    let peer = parts.extensions.get::<crate::control::Peer>().map(|p| p.0.ip());
    // nothing from outside names a server, a career or anything else by header
    for h in ["x-target", "cookie"] {
        parts.headers.remove(h);
    }
    if parts.method == Method::POST && path == "/api/coop/redeem" {
        if peer.is_some_and(|ip| !ip.is_loopback() && crate::control::too_many_tries(ip)) {
            return refuse(StatusCode::TOO_MANY_REQUESTS, &crate::i18n::Msg::new("coop.link.tooManyTries", "Too many tries. Wait a few minutes.").en());
        }
        parts.headers.remove("authorization");
        parts.uri = "/api/coop/redeem".parse().unwrap_or(parts.uri);
        return next.run(Request::from_parts(parts, body)).await;
    }
    let method = parts.method.as_str().to_string();
    if !FRIEND_PATHS.iter().any(|(m, p)| *m == method && *p == path) || parts.uri.query().is_some_and(|q| !q.is_empty()) {
        return refuse(StatusCode::FORBIDDEN, &crate::i18n::Msg::new("coop.link.notForMates", "That isn't something a clanmate's Loner-Strike can ask for.").en());
    }
    let key = parts.headers.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("").to_string();
    let m = match tokio::task::spawn_blocking(move || mate_for(&key)).await {
        Ok(Ok(Some(m))) => m,
        Ok(Ok(None)) => return refuse(StatusCode::UNAUTHORIZED, &crate::i18n::Msg::new("coop.link.takenOut", "The host took you out of the clan, or this never worked. Ask them for a new invite.").en()),
        _ => return refuse(StatusCode::SERVICE_UNAVAILABLE, &crate::i18n::Msg::new("coop.link.hostBusy", "The host's Loner-Strike is busy. Try again in a moment.").en()),
    };
    if !may_send(&m.id, &method) {
        return refuse(StatusCode::TOO_MANY_REQUESTS, &crate::i18n::Msg::new("coop.link.slowDown", "Slow down a little. Try again in a moment.").en());
    }
    let theirs = parts.headers.get("x-ls-version").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if !crate::control::same_series(&theirs, crate::control::VERSION) {
        return (StatusCode::UPGRADE_REQUIRED, Json(json!({"error": if theirs.is_empty() { crate::i18n::Msg::new("coop.link.hostNewerOld", "The host has {{host}}, you have an older one: update to play together.").arg("host", crate::control::VERSION).en() } else { crate::i18n::Msg::new("coop.link.hostNewer", "The host has {{host}}, you have {{yours}}: update to play together.").arg("host", crate::control::VERSION).arg("yours", &theirs).en() }, "version": crate::control::VERSION}))).into_response();
    }
    let bytes = match axum::body::to_bytes(body, MAX_BODY).await {
        Ok(b) => b,
        Err(_) => return refuse(StatusCode::PAYLOAD_TOO_LARGE, &crate::i18n::Msg::new("coop.link.tooBig", "That's too big.").en()),
    };
    if method == "POST" && !bytes.is_empty() && serde_json::from_slice::<Value>(&bytes).map_or(true, |v| !v.is_object()) {
        return refuse(StatusCode::BAD_REQUEST, &crate::i18n::Msg::new("coop.link.notOurs", "That isn't something Loner-Strike sends.").en());
    }
    parts.headers.remove("authorization");
    parts.headers.insert("x-panel", HeaderValue::from_static("1"));
    parts.headers.insert(axum::http::header::CONTENT_LENGTH, HeaderValue::from(bytes.len()));
    let (id, ver) = (m.id.clone(), theirs.clone());
    parts.extensions.insert(Clanmate(m));
    let res = next.run(Request::from_parts(parts, Body::from(Bytes::from(bytes)))).await;
    tokio::task::spawn_blocking(move || seen(&id, &ver));
    res
}

#[cfg(test)]
pub(crate) fn test_mate(id: &str, career: &str, name: &str, steam: &str) -> Mate {
    Mate { id: id.into(), career: career.into(), name: name.into(), steam: steam.into(), player: String::new(), key: String::new(), added: String::new(), seen: None, officer: false, version: String::new() }
}

#[cfg(test)]
pub(crate) fn test_add(career: &str, name: &str, steam: &str, player: &str) -> (Mate, String) {
    let key = crate::control::random_hex(32);
    let m = Mate { id: crate::control::random_hex(6), career: career.into(), name: name.into(), steam: steam.into(), player: player.into(), key: crate::control::sha(&key), added: String::new(), seen: None, officer: false, version: String::new() };
    edit(|s| {
        s.mates.push(m.clone());
        Ok(())
    })
    .unwrap();
    (m, key)
}

#[cfg(test)]
pub(crate) fn test_invite(career: &str) -> String {
    let secret = crate::control::random_hex(16);
    edit(|s| {
        s.invites.push(Invite { id: crate::control::random_hex(4), code: crate::control::sha(&secret), career: career.into(), expires: now() + 3600 });
        Ok(())
    })
    .unwrap();
    secret
}

#[cfg(test)]
pub(crate) fn test_mate_for(key: &str) -> Option<Mate> {
    mate_for(key).ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F7-04: a clanmate's looks are limited as their changes are, each on its own count
    #[test]
    fn looks_and_changes_each_have_a_limit() {
        let mate = format!("m-{}", crate::control::random_hex(6));
        for i in 0..GETS_PER_MINUTE {
            assert!(may_send(&mate, "GET"), "look {i}");
        }
        assert!(!may_send(&mate, "GET"), "a loop of looks stops");
        for i in 0..POSTS_PER_MINUTE {
            assert!(may_send(&mate, "POST"), "change {i}");
        }
        assert!(!may_send(&mate, "POST"));
        // (someone else's count is their own)
        assert!(may_send(&format!("{mate}x"), "GET"));
    }

    fn text() -> InviteText {
        InviteText { a: vec!["203.0.113.40".into(), "host.example.com:27031".into()], p: 27030, f: "a".repeat(64), c: "b".repeat(32), n: "Basement Heroes".into(), g: "cstrike".into(), h: "Gizmo".into() }
    }

    #[test]
    fn invite_round_trip_and_checks() {
        let t = text();
        let s = encode_invite(&t);
        assert!(s.starts_with("LSC1."));
        assert_eq!(decode_invite(&format!(" {s}\n")), Some(t.clone()));
        // a shared-control invite is not a co-op one
        assert!(decode_invite(&s.replacen("LSC1.", "LS1.", 1)).is_none());
        for bad in [
            InviteText { f: String::new(), ..text() },                       // no pinned certificate
            InviteText { a: vec!["https://x.example.com".into()], ..text() }, // no tunnel form
            InviteText { a: vec!["user@203.0.113.4".into()], ..text() },
            InviteText { g: "valve".into(), ..text() },
            InviteText { c: "zz".repeat(16), ..text() },
            InviteText { a: vec![], ..text() },
        ] {
            assert!(decode_invite(&encode_invite(&bad)).is_none(), "{bad:?}");
        }
        assert!(decode_invite("LSC1.nonsense").is_none());
    }

    #[test]
    fn redeem_once_one_career_and_keys_are_hashed() {
        let secret = test_invite("c-link-1");
        let ok = |_: &str| Ok(());
        let (m, key) = redeem(&secret, "Kev<script>", "steam_0:1:4242", "2.0.0", &ok).unwrap();
        assert_eq!((m.career.as_str(), m.name.as_str(), m.steam.as_str()), ("c-link-1", "Kevscript", "STEAM_0:1:4242"));
        assert_eq!(key.len(), 64);
        // the key is not kept, its hash is
        let raw = serde_json::to_string(&read_store().unwrap().mates).unwrap();
        assert!(!raw.contains(&key) && raw.contains(&crate::control::sha(&key)));
        assert_eq!(test_mate_for(&key).map(|m| m.id), Some(m.id.clone()));
        // works once
        assert!(redeem(&secret, "Again", "", "2.0.0", &ok).is_err());
        // wrong keys
        assert!(test_mate_for(&"0".repeat(64)).is_none() && test_mate_for("short").is_none());
        // removing ends the key
        remove(&m.id).unwrap();
        assert!(test_mate_for(&key).is_none());
    }

    #[test]
    fn at_most_four_friends_and_the_career_may_refuse() {
        for n in 0..4 {
            test_add("c-link-2", &format!("F{n}"), "", "");
        }
        crate::control::test_share_addresses(vec!["203.0.113.40".into()]);
        assert!(invite("c-link-2", "bH", "cstrike", "Gizmo").is_err(), "five people at most");
        let secret = test_invite("c-link-3");
        let no = |_: &str| Err("co-op is off".to_string());
        assert!(redeem(&secret, "Kev", "", "2.0.0", &no).is_err());
        // a refused try doesn't use the invite up
        assert!(redeem(&secret, "Kev", "", "2.0.0", &|_| Ok(())).is_ok());
    }

    #[test]
    fn steam_ids_are_checked() {
        assert_eq!(clean_steam("STEAM_0:1:5"), "STEAM_0:1:5");
        assert_eq!(clean_steam("STEAM_0:1:5; quit"), "");
        assert_eq!(clean_steam("BOT"), "");
        assert_eq!(clean_steam("VALVE_0:1:5"), "");
    }

    #[test]
    fn only_listed_paths() {
        assert!(FRIEND_PATHS.iter().all(|(_, p)| p.starts_with("/api/coop/friend/")));
        assert!(!FRIEND_PATHS.iter().any(|(_, p)| p.contains("career") || p.contains("servers")));
    }
}
