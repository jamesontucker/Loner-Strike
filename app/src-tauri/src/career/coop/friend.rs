//! The friend's side of co-op Career, in the friend's own app: the clans they joined, each with the
//! host's addresses, the host's certificate fingerprint (every call is pinned to it) and their key.
//! Kept in coop-joined.json in the app's folder (private file).
//!
//! - Joining: an LSC1. invite is checked here before anything is sent, then redeemed at the host's
//!   app (link.rs), which answers with this friend's key, once.
//! - The view comes from the host's app each time it's opened (and every 20 s in the background
//!   while the app runs, for the ready check). With the host's app closed nothing works: the page
//!   says "host offline" with when the host was last reached [user]. Kept here meanwhile [user]:
//!   only the next night's time (so reminders still fire) and the friend's own player card, "as of".
//! - The ready check and reminders are desktop notifications from this app (and the phone page).

use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::Duration;

use crate::panel_api::from_panel;
use crate::server::Shared;

pub const PREFIX: &str = "cj-";
/// The most a host's app may send back
const MAX_REPLY: usize = 4 * 1024 * 1024;
/// The biggest Hall of Fame entry kept from a host's app
const HALL_ENTRY_MAX: usize = 64 * 1024;
/// Scrapbook cards kept per clan joined (the oldest go)
const CARDS_KEPT: usize = 60;

/// What's kept between visits (the host's app closed): the next night's time and their own card
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Cache {
    /// {id, kind, vs, map, at}
    pub next: Value,
    /// their own player card
    pub card: Value,
    /// when the host's app last answered (unix seconds)
    pub as_of: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Joined {
    pub id: String,
    pub clan: String,
    pub tag: String,
    pub game: String,
    pub host: String,
    /// host:port to try, in order (the one that worked first)
    pub addresses: Vec<String>,
    pub fingerprint: String,
    key: String,
    pub mate: String,
    pub added: String,
    pub cache: Cache,
    /// notifications already shown: "ready:<night>:<since>", "remind30:<night>:<at>", "remind0:<night>:<at>"
    pub shown: Vec<String>,
}

static FILE: Mutex<()> = Mutex::new(());

fn path() -> std::path::PathBuf {
    crate::sys::app_dir().join("coop-joined.json")
}

fn read_all() -> Result<Vec<Joined>, String> {
    match std::fs::read_to_string(path()) {
        Ok(t) => {
            crate::sys::tighten(&path());
            serde_json::from_str(&t).map_err(|_| crate::i18n::Msg::new("coop.joinedDamaged", "The list of co-op clans you're in is damaged.").en())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(crate::i18n::Msg::new("coop.joinedUnreadable", "Couldn't read the co-op clans you're in ({{reason}}).").arg("reason", &e).en()),
    }
}

fn save_all(all: &[Joined]) -> Result<(), String> {
    let _ = std::fs::create_dir_all(crate::sys::app_dir());
    crate::sys::write_private(&path(), serde_json::to_string_pretty(all).unwrap_or_default().as_bytes()).map_err(|e| crate::i18n::Msg::new("coop.joinedUnsaved", "Couldn't save the co-op clans you're in ({{reason}}).").arg("reason", &e).en())
}

fn edit<T>(f: impl FnOnce(&mut Vec<Joined>) -> Result<T, String>) -> Result<T, String> {
    let _g = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = read_all()?;
    let out = f(&mut all)?;
    save_all(&all)?;
    Ok(out)
}

pub fn get_joined(id: &str) -> Option<Joined> {
    read_all().ok()?.into_iter().find(|j| j.id == id)
}

fn now() -> u64 {
    crate::sys::now() as u64
}

/// Whether the host's app answers at an address (for the host's "Reachable" check): something with
/// the pinned certificate answered, whatever it said
pub fn reachable(address: &str, port: u16, fingerprint: &str) -> bool {
    let Ok((base, c)) = crate::control::client::endpoint(address, port, fingerprint) else { return false };
    c.get(format!("{base}/api/coop/friend/view")).timeout(Duration::from_secs(6)).send().is_ok()
}

// ---- joining ---------------------------------------------------------------------------------

/// What a pasted invite says, for the page to show before joining (nothing is sent)
pub fn peek(invite: &str) -> Result<Value, String> {
    let t = super::link::decode_invite(invite).ok_or_else(|| crate::i18n::Msg::new("coop.notInvite", "That isn't a co-op Career invite. Copy the whole thing the host sent (it starts with LSC1.).").en())?;
    Ok(json!({"clan": t.n, "host": t.h, "game": t.g}))
}

/// Joins with an invite: tries the host's addresses in order, keeps the clan
pub fn accept(invite: &str, name: &str, steam: &str) -> Result<Joined, String> {
    let t = super::link::decode_invite(invite).ok_or_else(|| crate::i18n::Msg::new("coop.notInvite", "That isn't a co-op Career invite. Copy the whole thing the host sent (it starts with LSC1.).").en())?;
    // (the list it goes into can be read and saved before the invite, which works once, is used)
    read_all()?;
    let mut last = crate::i18n::Msg::new("coop.cantReachHost", "Couldn't reach the host's Loner-Strike. It has to be open, and reachable from here.").en();
    for a in &t.a {
        let Ok((base, c)) = crate::control::client::endpoint(a, t.p, &t.f) else { continue };
        let r = c.post(format!("{base}/api/coop/redeem")).json(&json!({"invite": t.c, "name": name, "steam": steam, "version": crate::control::VERSION})).send();
        let v: Value = match r {
            Ok(r) => crate::caps::read_up_to(r, "answer", 1 << 20).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or_else(|| crate::i18n::Msg::new("coop.strange", "The host's Loner-Strike answered strangely. Try again.").en())?,
            Err(e) if crate::control::client::not_owner(&e) => {
                last = crate::i18n::Msg::new("coop.notTheHost", "Something answered at {{address}}, but it isn't the Loner-Strike that made this invite. Ask the host for a new invite.").arg("address", a).en();
                continue;
            }
            // only an address never reached is tried again: an invite works once
            Err(e) if e.is_connect() => continue,
            Err(_) => return Err(crate::i18n::Msg::new("coop.hostSlow", "The host's Loner-Strike at {{address}} didn't answer in time. Ask whether you're in their clan; if not, ask for a new invite.").arg("address", a).en()),
        };
        if let Some(e) = v["error"].as_str() {
            return Err(e.chars().take(300).collect());
        }
        let key = v["key"].as_str().filter(|k| k.len() == 64 && k.chars().all(|c| c.is_ascii_hexdigit())).ok_or_else(|| crate::i18n::Msg::new("coop.strange", "The host's Loner-Strike answered strangely. Try again.").en())?;
        let clean = |s: &str, n: usize| s.chars().filter(|c| !c.is_control()).take(n).collect::<String>();
        let j = Joined {
            id: format!("{PREFIX}{}", crate::control::random_hex(4)),
            clan: clean(v["career"]["clan"].as_str().unwrap_or(&t.n), 64),
            tag: clean(v["career"]["tag"].as_str().unwrap_or(""), 12),
            game: t.g.clone(),
            host: clean(v["career"]["host"].as_str().unwrap_or(&t.h), 32),
            addresses: std::iter::once(a.clone()).chain(t.a.iter().filter(|x| *x != a).cloned()).map(|x| if x.contains(':') { x } else { format!("{x}:{}", t.p) }).collect(),
            fingerprint: t.f.clone(),
            key: key.to_string(),
            mate: clean(v["mate"].as_str().unwrap_or(""), 16),
            added: crate::sys::stamp(),
            cache: Cache { as_of: now(), ..Default::default() },
            shown: vec![],
        };
        edit(|all| {
            all.push(j.clone());
            Ok(())
        })?;
        return Ok(j);
    }
    Err(last)
}

// ---- talking to the host's app -----------------------------------------------------------------

/// Why a call to the host's app didn't get an answer
#[derive(Debug, Clone, PartialEq)]
pub struct CallErr {
    /// not reached at any address
    pub offline: bool,
    /// this friend is out for good: the host took them out (401) or the host's app has a new
    /// certificate (an invite from before can never reach it again)
    pub gone: bool,
    /// the host's app's HTTP status when it answered (0: no answer)
    pub status: u16,
    pub why: String,
}

impl CallErr {
    fn offline(why: String) -> Self {
        CallErr { offline: true, gone: false, status: 0, why }
    }
}

/// The host's app's answer: Ok(json) when it answered (an "error" in it is passed on as is),
/// Err when it couldn't be reached (offline), refused (a status: a newer app's unknown path, a
/// busy moment), or this friend is out (gone)
pub fn call(j: &Joined, method: &str, path: &str, body: Option<&Value>) -> Result<Value, CallErr> {
    let last = crate::i18n::Msg::new("coop.hostOffline", "Host offline: {{host}}'s Loner-Strike isn't reachable right now.").arg("host", &j.host).en();
    for a in &j.addresses {
        let Ok((base, c)) = crate::control::client::endpoint(a, crate::control::DEFAULT_PORT, &j.fingerprint) else { continue };
        let url = format!("{base}{path}");
        let rb = match method {
            "POST" => c.post(url).json(body.unwrap_or(&json!({}))),
            _ => c.get(url),
        };
        match rb.header("authorization", format!("Bearer {}", j.key)).header("x-ls-version", crate::control::VERSION).send() {
            Ok(r) => {
                let status = r.status().as_u16();
                let v: Value = crate::caps::read_up_to(r, "answer", MAX_REPLY as u64).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({}));
                if status == 401 {
                    let why = v["error"].as_str().map(|e| e.chars().take(300).collect()).unwrap_or_else(|| crate::i18n::Msg::new("coop.takenOut", "The host took you out of the clan.").en());
                    return Err(CallErr { offline: false, gone: true, status, why });
                }
                if status != 200 {
                    let why = v["error"].as_str().map(|e| e.chars().take(300).collect()).unwrap_or_else(|| crate::i18n::Msg::new("coop.refused", "The host's Loner-Strike refused.").en());
                    return Err(CallErr { offline: false, gone: false, status, why });
                }
                return Ok(v);
            }
            Err(e) if crate::control::client::not_owner(&e) => {
                let why = crate::i18n::Msg::new("coop.newCertificate", "{{host}}'s Loner-Strike has a new security certificate since you joined (it was set up again, or the address is someone else's now). Ask them for a new invite.").arg("host", &j.host).en();
                return Err(CallErr { offline: false, gone: true, status: 0, why });
            }
            Err(e) if e.is_connect() || e.is_timeout() => continue,
            Err(_) => continue,
        }
    }
    Err(CallErr::offline(last))
}

/// The view of a joined clan: live from the host's app, else the cache with "host offline"
pub fn view(id: &str) -> Result<Value, String> {
    let j = get_joined(id).ok_or_else(|| crate::i18n::Msg::new("coop.notJoined", "That co-op clan isn't in your list any more.").en())?;
    match call(&j, "GET", "/api/coop/friend/view", None) {
        Ok(v) if v.get("error").is_none() => {
            if v["hall"].is_object() {
                keep_hall(&j, &v["hall"]);
            }
            let cache = Cache { next: v["next"].clone(), card: v["me"]["player"].clone(), as_of: now() };
            if cache != j.cache {
                let _ = edit(|all| {
                    if let Some(x) = all.iter_mut().find(|x| x.id == j.id) {
                        x.cache = cache;
                    }
                    Ok(())
                });
            }
            Ok(json!({"online": true, "joined": public(&j), "view": v}))
        }
        Ok(v) => Ok(json!({"online": true, "joined": public(&j), "error": v["error"]})),
        Err(e) => Ok(json!({"online": false, "offline": e.offline, "why": e.why, "joined": public(&j), "cache": j.cache})),
    }
}

/// A joined clan as the page may see it (never the key)
fn public(j: &Joined) -> Value {
    json!({"id": j.id, "clan": j.clan, "tag": j.tag, "game": j.game, "host": j.host, "added": j.added, "cache": j.cache})
}

pub fn list() -> Vec<Value> {
    read_all().unwrap_or_default().iter().map(public).collect()
}

/// What a friend's app does in the clan: passed to the host's app, which decides
pub fn act(id: &str, what: &str, body: &Value) -> Result<Value, String> {
    const MAY: &[&str] = &["player", "ready", "say", "available", "crashed", "vote", "suggest", "offnight", "officer", "forget", "steam"];
    if !MAY.contains(&what) {
        return Err(crate::i18n::Msg::new("coop.badDo", "That isn't something the Co-op panel does.").en());
    }
    let j = get_joined(id).ok_or_else(|| crate::i18n::Msg::new("coop.notJoined", "That co-op clan isn't in your list any more.").en())?;
    let v = call(&j, "POST", &format!("/api/coop/friend/{what}"), Some(body)).map_err(|e| e.why)?;
    if let Some(e) = v["error"].as_str() {
        return Err(e.chars().take(300).collect());
    }
    Ok(v)
}

/// A co-op night's scrapbook card from the host's app (the PNG), kept here once fetched, so it stays
/// with the friend (and shows while the host is offline)
pub fn card(id: &str, night: &str) -> Result<Vec<u8>, String> {
    use base64::Engine;
    let ok_night = !night.is_empty() && night.len() <= 40 && night.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let j = get_joined(id).filter(|_| ok_night).ok_or_else(|| crate::i18n::Msg::new("coop.notJoined", "That co-op clan isn't in your list any more.").en())?;
    let dir = crate::localdata::dir("coop-cards").join(&j.id);
    let file = dir.join(format!("{night}.png"));
    if let Ok(b) = std::fs::read(&file) {
        return Ok(b);
    }
    let v = call(&j, "POST", "/api/coop/friend/card", Some(&json!({"night": night}))).map_err(|e| e.why)?;
    if let Some(e) = v["error"].as_str() {
        return Err(e.chars().take(300).collect());
    }
    let png = base64::engine::general_purpose::STANDARD.decode(v["png"].as_str().unwrap_or("")).map_err(|_| crate::i18n::Msg::new("coop.strange", "The host's Loner-Strike answered strangely. Try again.").en())?;
    // (only a PNG is kept and shown)
    if !png.starts_with(b"\x89PNG\r\n\x1a\n") || png.len() > 3 << 20 {
        return Err(crate::i18n::Msg::new("coop.strange", "The host's Loner-Strike answered strangely. Try again.").en());
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(&file, &png);
    trim_cards(&dir, CARDS_KEPT);
    Ok(png)
}

/// At most `keep` cards in a clan's folder, the newest (a host's app names the nights: never a
/// folder that only grows)
fn trim_cards(dir: &std::path::Path, keep: usize) {
    let mut cards: Vec<(std::time::SystemTime, std::path::PathBuf)> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "png")).filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    if cards.len() <= keep {
        return;
    }
    cards.sort();
    for (_, p) in &cards[..cards.len() - keep] {
        let _ = std::fs::remove_file(p);
    }
}

/// Tonight's co-op night: where and with what password, then the game joins (the password never
/// shows anywhere)
pub fn play(st: &Shared, id: &str, restart: bool) -> Result<Value, String> {
    let j = get_joined(id).ok_or_else(|| crate::i18n::Msg::new("coop.notJoined", "That co-op clan isn't in your list any more.").en())?;
    let v = call(&j, "POST", "/api/coop/friend/join", None).map_err(|e| e.why)?;
    if let Some(e) = v["error"].as_str() {
        return Err(e.chars().take(300).collect());
    }
    let port = v["port"].as_u64().filter(|p| *p > 0 && *p < 65536).unwrap_or(27015);
    // the host's game address when set, else the host this app reaches the host's app at, with the night's port
    let reached = j.addresses.first().map(|a| a.split(':').next().unwrap_or(a).to_string()).unwrap_or_default();
    let address = v["address"].as_str().filter(|a| !a.is_empty() && a.len() < 120).map(String::from).unwrap_or_else(|| format!("{reached}:{port}"));
    if address.starts_with('-') || !address.chars().all(|c| c.is_ascii_alphanumeric() || ".:-".contains(c)) {
        return Err(crate::i18n::Msg::new("coop.badAddress", "The host's Loner-Strike sent an address that isn't one.").en());
    }
    let pw = v["password"].as_str().unwrap_or("");
    if pw.is_empty() || pw.len() > 64 || !pw.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(crate::i18n::Msg::new("coop.badPassword", "The host's Loner-Strike sent a password the game can't use.").en());
    }
    let game = if j.game == "czero" { "czero" } else { "cstrike" };
    crate::servers::launch_join(st, game, &address, Some(pw.to_string()), false, restart, true, Vec::new())
}

/// Leaving the clan: the host's app takes this friend out and sends back their player file and the
/// Hall of Fame copy ("played in"), kept here
pub fn leave(id: &str) -> Result<Value, String> {
    let j = get_joined(id).ok_or_else(|| crate::i18n::Msg::new("coop.notJoined", "That co-op clan isn't in your list any more.").en())?;
    let answer = call(&j, "POST", "/api/coop/friend/leave", None);
    let kept = match &answer {
        Ok(v) if v.get("error").is_none() => keep_after(&j, v),
        Ok(v) => return Err(v["error"].as_str().unwrap_or("").chars().take(300).collect()),
        Err(e) => match leaving(e) {
            Some(kept) => kept,
            None => return Err(e.why.clone()),
        },
    };
    edit(|all| {
        all.retain(|x| x.id != j.id);
        Ok(())
    })?;
    Ok(json!({"ok": true, "kept": kept}))
}

/// A leave the host's app didn't take: whether the clan goes from this friend's list anyway
/// (Some: they're out for good, taken out or the host's app set up again) or stays (None: offline,
/// or a refusal like a busy moment or an app that doesn't know the path; the host still counts
/// them, so the list keeps the clan and Leave can be tried again)
fn leaving(e: &CallErr) -> Option<Value> {
    e.gone.then(|| json!({}))
}

fn hall_path() -> std::path::PathBuf {
    crate::sys::app_dir().join("coop-hall.json")
}

/// The co-op clans this person played in (copies the hosts' apps sent): their Hall of Fame tab
pub fn hall() -> Vec<Value> {
    std::fs::read_to_string(hall_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Their player as a .lsplayer (in their app's Career players folder) and the Hall of Fame copy
fn keep_after(j: &Joined, v: &Value) -> Value {
    let mut kept = json!({});
    if let Ok(f) = serde_json::from_value::<crate::career::rosters::PlayerFile>(v["player"].clone()) {
        if let Ok(p) = crate::career::rosters::player_from(&f, "x", "") {
            let dir = crate::localdata::dir("career/players");
            let _ = std::fs::create_dir_all(&dir);
            let name: String = p.name.chars().filter(|c| c.is_ascii_alphanumeric()).take(24).collect();
            let file = dir.join(format!("{}-{}.lsplayer", if name.is_empty() { "player" } else { &name }, j.id));
            if std::fs::write(&file, serde_json::to_string_pretty(&crate::career::rosters::player_file(&p)).unwrap_or_default()).is_ok() {
                kept["player"] = json!(file.to_string_lossy());
            }
        }
    }
    if v["hall"].is_object() {
        keep_hall(j, &v["hall"]);
        kept["hall"] = json!(true);
    }
    kept
}

/// The host's Hall of Fame entry for this clan, kept here as "played in" (a newer one replaces it)
fn keep_hall(j: &Joined, entry: &Value) {
    static HALL: Mutex<()> = Mutex::new(());
    let _g = HALL.lock().unwrap_or_else(|e| e.into_inner());
    let mut h = hall();
    let mut copy = entry.clone();
    copy["played_in"] = json!(true);
    copy["host_name"] = json!(j.host);
    copy["joined"] = json!(j.id);
    // (a host's app sends one entry, a few KB: anything far bigger isn't kept, 2.0 security review)
    if serde_json::to_vec(&copy).map_or(true, |b| b.len() > HALL_ENTRY_MAX) {
        return;
    }
    if h.iter().any(|x| *x == copy) {
        return;
    }
    // one entry per clan joined, whatever career id its host's app says
    h.retain(|x| x["joined"] != copy["joined"] && (x["career"] != copy["career"] || x["host_name"] != copy["host_name"]));
    h.push(copy);
    // (the oldest go first)
    let extra = h.len().saturating_sub(200);
    h.drain(..extra);
    let _ = crate::sys::write_private(&hall_path(), serde_json::to_string(&h).unwrap_or_default().as_bytes());
}

// ---- the background check: ready checks and reminders ----------------------------------------

/// What to tell this friend now, from the view (or the cache when the host's offline): a ready check
/// they haven't answered, and Real time reminders 30 minutes before and at the time. Each once:
/// (key, text, until: dropped when still held after it, careernotify.rs)
pub fn due_notes(j: &Joined, view: Option<&Value>, t: u64) -> Vec<(String, String, u64)> {
    let mut out = vec![];
    if let Some(v) = view {
        if let Some(r) = v.get("ready").filter(|r| r.is_object()) {
            // (the night and when its check opened: a night id comes round again next season)
            let night = r["night"].as_str().unwrap_or("");
            let since = r["since"].as_u64().or_else(|| v["next"]["at"].as_u64()).unwrap_or(0);
            let key = format!("ready:{night}:{since}");
            if r["mine"].is_null() && v["next"]["in_five"].as_bool().unwrap_or(false) && !j.shown.contains(&key) {
                let until = v["next"]["at"].as_u64().map_or(t, |at| at.max(t)) + 15 * 60;
                out.push((key, crate::i18n::Msg::new("coop.note.ready", "{{clan}}: ready check for tonight vs {{vs}}. Open Loner-Strike to answer.").arg("clan", &j.clan).arg("vs", v["next"]["vs"].as_str().unwrap_or("")).en(), until));
            }
        }
    }
    let next = view.map(|v| v["next"].clone()).unwrap_or_else(|| j.cache.next.clone());
    // (the night's uid from a host's app that sends it, else its id; with its time either way: a
    // night id comes round again next season)
    if let (Some(at), Some(night)) = (next["at"].as_u64(), next["key"].as_str().or_else(|| next["id"].as_str())) {
        for (mins, k) in [(30u64, "remind30"), (0, "remind0")] {
            let key = format!("{k}:{night}:{at}");
            let when = at.saturating_sub(mins * 60);
            let until = if mins > 0 { at } else { at + 15 * 60 };
            if t >= when && t < until && !j.shown.contains(&key) {
                let text = if mins > 0 {
                    crate::i18n::Msg::new("coop.note.soon", "{{clan}} plays {{vs}} in 30 minutes.").arg("clan", &j.clan).arg("vs", next["vs"].as_str().unwrap_or("")).en()
                } else {
                    crate::i18n::Msg::new("coop.note.now", "{{clan}} plays {{vs}} now.").arg("clan", &j.clan).arg("vs", next["vs"].as_str().unwrap_or("")).en()
                };
                out.push((key, text, until));
            }
        }
    }
    out
}

/// A due note as a Career notification moment (careernotify.rs): id coop:<joined clan>:<key> (two
/// clans' notes about their own "w3" are two notes), opens the clan
pub fn note_moment(j: &Joined, key: &str, text: &str, until: u64) -> crate::career::alerts::Moment {
    crate::career::alerts::Moment {
        id: format!("coop:{}:{key}", j.id),
        kind: "night".into(),
        career: j.id.clone(),
        group: format!("coop:{}", j.id),
        label: j.clan.clone(),
        title: j.clan.clone(),
        body: text.to_string(),
        open: format!("coop:{}", j.id),
        until,
    }
}

static POLLING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Every 20 s while the app runs: each joined clan's view (ready checks), reminders from the cache
pub fn start_poller(st: &Shared) {
    if POLLING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let st = st.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(20));
        let all = read_all().unwrap_or_default();
        for j in all {
            let live = view(&j.id).ok();
            let v = live.as_ref().filter(|x| x["online"] == true).map(|x| x["view"].clone());
            let j = get_joined(&j.id).unwrap_or(j);
            let notes = due_notes(&j, v.as_ref(), now());
            if notes.is_empty() {
                continue;
            }
            // (through Settings › Notifications like the career's own: kind "night", the Standard
            // preset; held in the game and in quiet hours; a click opens this clan, coop:<id>)
            if st.app.get().is_some() {
                for (key, text, until) in &notes {
                    crate::careernotify::push(note_moment(&j, key, text, *until), "standard");
                }
            }
            let keys: Vec<String> = notes.into_iter().map(|(k, _, _)| k).collect();
            let _ = edit(|all| {
                if let Some(x) = all.iter_mut().find(|x| x.id == j.id) {
                    x.shown.extend(keys);
                    let n = x.shown.len();
                    if n > 40 {
                        x.shown.drain(..n - 40);
                    }
                }
                Ok(())
            });
        }
    });
}

// ---- routes (the friend's app window; the phone may read and answer the ready check) ------------

type Reply = (StatusCode, Json<Value>);

fn ok(v: Value) -> Reply {
    (StatusCode::OK, Json(v))
}
fn err(e: impl Into<String>) -> Reply {
    (StatusCode::OK, Json(json!({"ok": false, "error": e.into()})))
}
fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.expect("coop task")
}

type On = Option<Extension<crate::server::OnComputer>>;
type Phone = Option<Extension<crate::server::OnPhone>>;

async fn api_list(on: On, phone: Phone) -> Reply {
    if !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    ok(json!({"joined": blocking(list).await, "hall": blocking(hall).await}))
}

#[derive(Deserialize)]
struct AcceptReq {
    invite: String,
    #[serde(default)]
    name: String,
    /// true: only say what the invite is (nothing is sent)
    #[serde(default)]
    peek: bool,
}

async fn api_accept(State(st): State<Shared>, headers: HeaderMap, on: On, Json(r): Json<AcceptReq>) -> Reply {
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    blocking(move || {
        if r.peek {
            return peek(&r.invite).map_or_else(err, ok);
        }
        let steam = crate::servers::client(&st).and_then(|c| crate::steam::own_steamid(Some(c.hl.as_path()))).or_else(|| crate::steam::own_steamid(None)).unwrap_or_default();
        let name = if r.name.trim().is_empty() { crate::steam::player_name().unwrap_or_default() } else { r.name.clone() };
        match accept(&r.invite, &name, &steam) {
            Ok(j) => ok(json!({"ok": true, "joined": public(&j)})),
            Err(e) => err(e),
        }
    })
    .await
}

async fn api_view(UrlPath(id): UrlPath<String>, on: On, phone: Phone) -> Reply {
    if !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    blocking(move || view(&id).map_or_else(err, ok)).await
}

async fn api_act(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: On, phone: Phone, Json(b): Json<Value>) -> Reply {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    let what = b["do"].as_str().unwrap_or("").to_string();
    // (the phone answers the ready check and reads; the rest is the computer's)
    if on.is_none() && what != "ready" {
        return forbidden();
    }
    blocking(move || {
        let mut body = b.clone();
        if let Some(o) = body.as_object_mut() {
            o.remove("do");
        }
        // (their SteamID is the one this computer's Steam says, never one typed in)
        if what == "steam" {
            let steam = crate::servers::client(&st).and_then(|c| crate::steam::own_steamid(Some(c.hl.as_path()))).or_else(|| crate::steam::own_steamid(None)).unwrap_or_default();
            if steam.is_empty() {
                return err(crate::i18n::Msg::new("coop.noOwnSteam", "Steam didn't say your SteamID. Start Steam and sign in, then try again.").en());
            }
            body = json!({"steam": steam});
        }
        act(&id, &what, &body).map_or_else(err, ok)
    })
    .await
}

#[derive(Deserialize, Default)]
struct PlayReq {
    #[serde(default)]
    restart: bool,
}

async fn api_play(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: On, r: Option<Json<PlayReq>>) -> Reply {
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    let restart = r.map(|Json(r)| r.restart).unwrap_or(false);
    blocking(move || play(&st, &id, restart).map_or_else(err, ok)).await
}

async fn api_card(UrlPath((id, night)): UrlPath<(String, String)>, on: On, phone: Phone) -> axum::response::Response {
    use axum::response::IntoResponse;
    if !crate::server::owner(&on, &phone) {
        return forbidden().into_response();
    }
    match blocking(move || card(&id, &night)).await {
        Ok(png) => ([(axum::http::header::CONTENT_TYPE, "image/png"), (axum::http::header::CACHE_CONTROL, "private, max-age=86400")], png).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_leave(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: On) -> Reply {
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    blocking(move || leave(&id).map_or_else(err, ok)).await
}

pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/coop/joined", get(api_list))
        .route("/api/coop/joined/accept", post(api_accept))
        .route("/api/coop/joined/:id", get(api_view))
        .route("/api/coop/joined/:id/act", post(api_act))
        .route("/api/coop/joined/:id/play", post(api_play))
        .route("/api/coop/joined/:id/leave", post(api_leave))
        .route("/api/coop/joined/:id/card/:night", get(api_card))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined() -> Joined {
        Joined { id: "cj-1".into(), clan: "Basement Heroes".into(), host: "Gizmo".into(), ..Default::default() }
    }

    /// 2.0 security review: a host's app can't grow the friend's files without end
    #[test]
    fn a_hosts_app_cant_fill_the_friends_disk() {
        let j = Joined { id: "cj-hall1".into(), host: "Gizmo".into(), ..Default::default() };
        // many careers from one host: one entry for the clan
        for n in 0..30 {
            keep_hall(&j, &json!({"career": format!("c-hall-{n}"), "clan": "x"}));
        }
        let mine: Vec<Value> = hall().into_iter().filter(|x| x["joined"] == "cj-hall1").collect();
        assert_eq!(mine.len(), 1);
        assert_eq!(mine[0]["career"], "c-hall-29");
        // a huge entry isn't kept
        keep_hall(&j, &json!({"career": "c-big", "clan": "x".repeat(HALL_ENTRY_MAX)}));
        assert!(!hall().iter().any(|x| x["career"] == "c-big"));
        // cards: the newest few only
        let d = std::env::temp_dir().join(format!("ls-coop-cards-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for n in 0..8 {
            std::fs::write(d.join(format!("w{n}.png")), b"x").unwrap();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        trim_cards(&d, 5);
        let mut left: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        left.sort();
        assert_eq!(left, ["w3.png", "w4.png", "w5.png", "w6.png", "w7.png"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn ready_check_note_once_and_only_in_the_five() {
        let v = json!({"ready": {"night": "w3", "since": 900, "mine": null}, "next": {"id": "w3", "vs": "Night Shift", "in_five": true}});
        let mut j = joined();
        let n = due_notes(&j, Some(&v), 1000);
        assert_eq!(n.len(), 1);
        assert!(n[0].1.contains("Night Shift") && n[0].0 == "ready:w3:900");
        j.shown.push("ready:w3:900".into());
        assert!(due_notes(&j, Some(&v), 1000).is_empty(), "once");
        // R-009: next season's week 3 has a ready check of its own
        let again = json!({"ready": {"night": "w3", "since": 9_000_000, "mine": null}, "next": {"id": "w3", "key": "w3_c2", "vs": "Night Shift", "in_five": true}});
        assert_eq!(due_notes(&j, Some(&again), 9_000_100).iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["ready:w3:9000000"]);
        let answered = json!({"ready": {"night": "w3", "mine": "ready"}, "next": {"id": "w3", "in_five": true}});
        assert!(due_notes(&joined(), Some(&answered), 1000).is_empty());
        let bench = json!({"ready": {"night": "w3", "mine": null}, "next": {"id": "w3", "in_five": false}});
        assert!(due_notes(&joined(), Some(&bench), 1000).is_empty());
    }

    #[test]
    fn a_note_is_a_night_moment_that_opens_the_clan() {
        let j = joined();
        let m = note_moment(&j, "remind30:w4:10000", "Basement Heroes plays x in 30 minutes.", 10_000);
        assert_eq!((m.id.as_str(), m.kind.as_str(), m.career.as_str(), m.open.as_str(), m.until), ("coop:cj-1:remind30:w4:10000", "night", "cj-1", "coop:cj-1", 10_000));
        // R-009: another clan's note with the same key is a note of its own
        let other = Joined { id: "cj-2".into(), ..joined() };
        assert_ne!(note_moment(&other, "remind30:w4:10000", "", 10_000).id, m.id);
        assert!(crate::deeplink::notice_address(&m.open));
        // (the Standard preset notifies for match nights)
        assert!(crate::career::alerts::wanted(&crate::career::alerts::Settings::default(), "standard", &m.kind));
    }

    #[test]
    fn reminders_from_the_cache_when_the_host_is_offline() {
        let mut j = joined();
        j.cache.next = json!({"id": "w4", "vs": "Sauna Rush", "at": 10_000});
        assert!(due_notes(&j, None, 10_000 - 31 * 60).is_empty());
        let n = due_notes(&j, None, 10_000 - 29 * 60);
        assert_eq!(n.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["remind30:w4:10000"]);
        j.shown.push("remind30:w4:10000".into());
        assert_eq!(due_notes(&j, None, 10_000).iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["remind0:w4:10000"]);
        assert!(due_notes(&j, None, 10_000 + 20 * 60).is_empty(), "not long after");
        // R-009: next season's week 4 (another time, the night's uid from the host) reminds again
        j.shown.push("remind0:w4:10000".into());
        j.cache.next = json!({"id": "w4", "key": "w4_c2", "vs": "Sauna Rush", "at": 5_000_000});
        assert_eq!(due_notes(&j, None, 5_000_000 - 29 * 60).iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["remind30:w4_c2:5000000"]);
    }

    /// R-036: Leave drops the clan from the list only when this friend is out for good
    #[test]
    fn leave_keeps_the_clan_unless_the_friend_is_really_out() {
        let e = |offline: bool, gone: bool, status: u16| CallErr { offline, gone, status, why: "x".into() };
        assert!(leaving(&e(false, true, 401)).is_some(), "taken out");
        assert!(leaving(&e(false, true, 0)).is_some(), "the host's app set up again (new certificate)");
        assert!(leaving(&e(false, false, 404)).is_none(), "a host's app without the path");
        assert!(leaving(&e(false, false, 503)).is_none(), "busy");
        assert!(leaving(&e(true, false, 0)).is_none(), "offline");
    }
}
