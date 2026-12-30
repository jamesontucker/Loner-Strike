//! Backups of a server, or of this computer's own game, in one .lsbackup file (a zip),
//! and putting them back: after a reinstall, on another computer, or on a Linux machine.
//!
//! Inside: manifest.json (what it is, the server's own choices, the mods and GameBanana
//! downloads it had, and every packed file with the part it belongs to), files/ (settings
//! files, by their path in the game folder) and custom/ (everything else that's packed).
//! "Export all" puts several in one file, each under sources/<n>/, with backups.json at
//! the top saying how many.
//!
//! Two kinds, both restorable anywhere:
//! - Light: settings, lists and the player's own files (maps they added by hand, their
//!   plugins, round music). Mods and GameBanana downloads are only listed, and installed
//!   and downloaded again on restore, so the file stays small.
//! - Everything included: also every file setup installed (with its record, so Update,
//!   Repair and Remove still work after) and every downloaded map and model, so a restore
//!   downloads nothing but Valve's own server files for a brand-new server (never packed).
//!
//! Passwords and webhooks are only in a backup when the player picks a password: they're
//! then sealed with a key stretched from it (Argon2id, then ChaCha20-Poly1305), and a
//! restore without the right password can go on without them.
//!
//! Nothing in a backup is trusted: every path is checked (no absolute paths, no "..",
//! plain names only), program files only come with an Everything included backup's mods,
//! and everything is written inside the target's own game folder.

use crate::game::Game;
use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::servers::{self, Entry};
use crate::setup::{self, Job, Progress};
use crate::steam::Install;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const FORMAT: &str = "loner-strike-server-backup";
/// backups.json at the top of an "Export all" file
const MANY: &str = "loner-strike-server-backups";
const VERSION: u32 = 1;
pub const EXT: &str = "lsbackup";
/// The setup files Settings exported before backups (data folder files, no passwords)
const LEGACY: &str = "loner-strike-setup";
const DATA: &str = "addons/amxmodx/data/gamemodes/";
/// Settings files bigger than this aren't settings (a log someone renamed)
const MAX_CONFIG: u64 = 2_000_000;
/// No single file in a backup is written out past this (a damaged or hostile zip)
const MAX_FILE: u64 = 2_000_000_000;
/// Nor more than this in all
const MAX_TOTAL: u64 = 100_000_000_000;
/// The game's own few settings files a backup packs (besides the data folder and the map cycle)
const CONFIG_FILES: &[&str] = &["server.cfg", "banned.cfg", "listip.cfg", "addons/amxmodx/configs/users.ini", "addons/amxmodx/configs/plugins-gmaddons.ini"];
const RECORD: &str = "addons/loner-strike/record.json";
/// Settings lines with a password in them (any case, quoted or not)
const PASSWORD_CVARS: &[&str] = &["rcon_password", "sv_password", "adminpassword"];
/// What a line with a password becomes in a backup
const LEFT_OUT: &str = "was here: it was left out of the backup, and comes back with the backup's password)";
const NOT_BACKUP: &str = "That isn't a Loner-Strike backup.";
const DAMAGED: &str = "The backup is damaged, so it can't be used.";
pub const WRONG_PASSWORD: &str = "That password isn't right. Try again, or restore without the passwords and webhooks.";
/// The messages above and RESTORING_* below as templates the reply middleware recognizes
/// (i18n::annotate), so the panel shows them translated; and the parts' names and "Your game"
/// for the panel to look up by id (backup.partName.<id>, backup.yourGame)
#[allow(dead_code)]
const TEXTS: [crate::i18n::Msg; 15] = [
    crate::i18n::Msg::new("backup.notBackup", "That isn't a Loner-Strike backup."),
    crate::i18n::Msg::new("backup.damaged", "The backup is damaged, so it can't be used."),
    crate::i18n::Msg::new("backup.wrongPassword", "That password isn't right. Try again, or restore without the passwords and webhooks."),
    crate::i18n::Msg::new("backup.restoringServer", "This server is being restored from a backup. Start it when that's finished."),
    crate::i18n::Msg::new("backup.restoringServerBusy", "This server is being restored from a backup. Wait for that to finish first."),
    crate::i18n::Msg::new("backup.restoringGame", "The game is being restored from a backup. Play when that's finished."),
    crate::i18n::Msg::new("backup.partName.settings", "Settings"),
    crate::i18n::Msg::new("backup.partName.admins", "Admins & VIPs"),
    crate::i18n::Msg::new("backup.partName.bans", "Bans"),
    crate::i18n::Msg::new("backup.partName.rotation", "Map rotation"),
    crate::i18n::Msg::new("backup.partName.plugins", "Your own plugins"),
    crate::i18n::Msg::new("backup.partName.creations", "Custom weapons, classes, creatures and skins"),
    crate::i18n::Msg::new("backup.partName.content", "Custom content and maps"),
    crate::i18n::Msg::new("backup.partName.mods", "Mods"),
    crate::i18n::Msg::new("backup.yourGame", "Your game ({{game}})"),
];
const INTERNAL: &str = "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.";

/// The parts a backup is made of, which can each be left out of a backup or a restore:
/// (id, what the page calls it).
pub const PARTS: &[(&str, &str)] = &[
    ("settings", "Settings"),
    ("admins", "Admins & VIPs"),
    ("bans", "Bans"),
    ("rotation", "Map rotation"),
    ("plugins", "Your own plugins"),
    (crate::creations::PART, "Custom weapons, classes, creatures and skins"),
    ("content", "Custom content and maps"),
    ("mods", "Mods"),
];

/// The app's own preferences that make sense on another computer or after a reinstall
/// (app-preferences.json at the top of the file). Never phone access or its token, which
/// game is picked, or folders: those belong to this computer.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct AppPrefs {
    pub manual_updates: bool,
    pub keep_servers: bool,
    pub mute_joins: bool,
    /// (None: a backup from before this setting, which leaves it as it is)
    pub mute_helpers: Option<bool>,
    pub smart_chat: bool,
}

const PREFS_FILE: &str = "app-preferences.json";

impl AppPrefs {
    fn now() -> AppPrefs {
        let s = crate::app_api::load_settings();
        AppPrefs { manual_updates: s.manual_updates, keep_servers: s.keep_servers, mute_joins: s.mute_joins, mute_helpers: Some(s.mute_helpers), smart_chat: s.smart_chat }
    }

    /// Puts them back; says what's left to do.
    fn apply(&self) -> Vec<String> {
        crate::app_api::edit_settings(|s| {
            s.manual_updates = self.manual_updates;
            s.keep_servers = self.keep_servers;
            s.mute_joins = self.mute_joins;
            if let Some(m) = self.mute_helpers {
                s.mute_helpers = m;
            }
            s.smart_chat = self.smart_chat;
        });
        // (no note for AI Conversation's missing model: it's hidden this release)
        Vec::new()
    }
}

// ---- the format ------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Manifest {
    pub format: String,
    pub version: u32,
    pub app_version: String,
    /// "YYYYmmdd-HHMMSS" (UTC)
    pub created: String,
    /// "server" (a dedicated server) or "game" (this computer's own game)
    pub source: String,
    /// "light" or "full" (Everything included)
    pub content: String,
    /// "cstrike" or "czero"
    pub game: String,
    pub name: String,
    /// The server's id when it was backed up ("local:<game>" for the game): shared lists name it
    pub old_id: String,
    /// What's in it (PARTS ids)
    pub parts: Vec<String>,
    /// A server's own choices (none for the game)
    pub server: Option<Saved>,
    /// Modes and add-ons installed (catalog ids, without the foundation and core)
    pub components: Vec<String>,
    /// Light: GameBanana downloads to download again
    pub maps: Vec<MapItem>,
    pub files: Vec<Item>,
    /// The shared lists (lists.rs) it was in
    pub shared_lists: Vec<String>,
    /// Everything included: the server's record of downloaded maps (.installed_maps.json)
    /// and of other downloads (content/record.json), so Remove still works on them
    pub map_record: Option<Value>,
    pub content_records: Option<Value>,
    /// Bytes of the files in it
    pub bytes: u64,
    pub secrets: Option<Sealed>,
    /// Which install of the app made it (`this_computer`): shared lists are only rejoined
    /// on the computer they're shared on
    pub computer: String,
}

/// A file in a backup: its path in the game folder, the part it belongs to, and what it
/// is: "config" (a settings file, in files/), "custom" (the player's own or a download, in
/// custom/), "pack" (what came with the player's plugins, in custom/), "studio" (made in the
/// studios, in custom/: creations.rs) or "mod" (installed by setup, in custom/, Everything
/// included only).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Item {
    pub path: String,
    pub part: String,
    pub kind: String,
    pub size: u64,
}

/// A GameBanana download to get again: maps, skins, sounds... (`section` as in content.rs)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MapItem {
    pub section: String,
    #[serde(rename = "mod")]
    pub mod_id: i64,
    #[serde(default)]
    pub name: String,
    /// the download's file name, to pick the same one again
    #[serde(default)]
    pub file: String,
}

/// What the player chose for a server. Never its id, folder, machine or ports (those
/// belong to where it runs), and never a password (those are secrets).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Saved {
    pub name: String,
    pub visibility: String,
    pub map: String,
    pub maxplayers: u32,
    pub hltv: crate::hltv::Settings,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart: Option<servers::DailyRestart>,
    pub extra_args: String,
    /// the tick rate (backups from before it: the default)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_rate: Option<u32>,
    pub bots_when_empty: Option<bool>,
    /// this app's own switches for it (backups from before them: the app-wide settings)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_running: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_joins: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_helpers: Option<bool>,
    pub ls_listed: bool,
    pub public_address: Option<String>,
    pub web_status: crate::webstatus::Settings,
}

impl Saved {
    fn of(e: &Entry) -> Saved {
        let mut hltv = e.hltv.clone();
        hltv.port = None;
        hltv.password.clear();
        let mut web_status = e.web_status.clone();
        web_status.port = None;
        Saved {
            name: e.name.clone(),
            visibility: e.visibility.clone(),
            map: e.map.clone(),
            maxplayers: e.maxplayers,
            hltv,
            restart: e.restart.clone(),
            extra_args: e.extra_args.clone(),
            tick_rate: e.tick_rate,
            bots_when_empty: e.bots_when_empty,
            keep_running: e.keep_running,
            notify_joins: e.notify_joins,
            notify_helpers: e.notify_helpers,
            ls_listed: e.ls_listed,
            public_address: e.public_address.clone(),
            web_status,
        }
    }

    /// Puts the backed-up choices on a server. Its id, folder, machine, ports and
    /// passwords stay its own; anything that doesn't check out stays as it was.
    fn apply(&self, e: &mut Entry, notes: &mut Vec<String>) {
        let name = clean_server_name(&self.name);
        if !name.is_empty() {
            e.name = name;
        }
        if ["lan", "unlisted", "listed"].contains(&self.visibility.as_str()) {
            e.visibility = self.visibility.clone();
        }
        if servers::safe_start_map(&self.map) {
            e.map = self.map.clone();
        }
        if self.maxplayers > 0 {
            e.maxplayers = self.maxplayers.clamp(2, 32);
        }
        match servers::extra_args(&self.extra_args) {
            Ok(_) => e.extra_args = self.extra_args.split_whitespace().collect::<Vec<_>>().join(" "),
            Err(why) => notes.push(crate::i18n::Msg::new("backup.extraOptionsNotUsed", "The extra start options weren't used: {{text}}").arg("text", &why).en()),
        }
        e.tick_rate = self.tick_rate.filter(|t| servers::TICK_RATES.contains(t) && *t != 300);
        e.bots_when_empty = self.bots_when_empty;
        e.keep_running = self.keep_running;
        e.notify_joins = self.notify_joins;
        e.notify_helpers = self.notify_helpers;
        e.ls_listed = self.ls_listed;
        e.public_address = self.public_address.as_deref().and_then(|a| servers::clean_public_address(a).ok().flatten());
        e.restart = self.restart.clone();
        let (port, password) = (e.hltv.port, e.hltv.password.clone());
        e.hltv = self.hltv.clone();
        e.hltv.port = port;
        e.hltv.password = password;
        if e.remote.is_some() {
            let port = e.web_status.port;
            e.web_status = self.web_status.clone();
            e.web_status.port = port;
        } else if self.web_status.enabled {
            notes.push(crate::i18n::Msg::new("backup.webStatusLinuxOnly", "Website, downloads & Discord is for servers on a Linux machine, so it's off here.").en());
        }
    }
}

fn clean_server_name(name: &str) -> String {
    crate::sharing::clean_name(name)
}

// ---- passwords and webhooks --------------------------------------------------------------

/// Everything secret about a server or game. Only ever in a backup sealed (Sealed).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Secrets {
    /// Discord webhook links by kind (webstatus::HOOKS)
    pub discord: BTreeMap<String, String>,
    /// The Cloudflare Tunnel token (website status)
    pub tunnel_token: String,
    /// The console (RCON) password the panel and plugin share
    pub rcon: String,
    pub join_password: String,
    /// HLTV's spectator password
    pub hltv_password: String,
    /// Lines taken out of packed settings files because they hold a password (rcon_password
    /// in server.cfg, an admin's password in users.ini): path -> (line number, the line)
    pub lines: BTreeMap<String, Vec<(usize, String)>>,
}

impl Secrets {
    fn is_empty(&self) -> bool {
        *self == Secrets::default()
    }
}

/// Secrets locked with the player's password: the key is stretched from it with Argon2id
/// (a random salt per backup), and the secrets sealed with ChaCha20-Poly1305 (a random
/// nonce), which also tells a wrong password from the right one. Bytes are hex.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Sealed {
    pub kdf: String,
    pub m_cost: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    pub salt: String,
    pub cipher: String,
    pub nonce: String,
    pub data: String,
}

/// Ties the sealed secrets to this format, so they can't be passed off as something else
const AAD: &[u8] = b"loner-strike-server-backup secrets v1";
/// Argon2id as OWASP suggests: 19 MiB, 2 passes, 1 lane
const KDF_COST: (u32, u32, u32) = (19_456, 2, 1);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn key_from(password: &str, salt: &[u8], (m, t, p): (u32, u32, u32)) -> Result<[u8; 32], String> {
    let params = argon2::Params::new(m, t, p, Some(32)).map_err(|_| DAMAGED.to_string())?;
    let mut key = [0u8; 32];
    argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|_| DAMAGED.to_string())?;
    Ok(key)
}

pub fn seal(secrets: &Secrets, password: &str) -> Result<Sealed, String> {
    use chacha20poly1305::aead::{Aead, KeyInit, Payload};
    use rand::RngCore;
    let mut salt = [0u8; 16];
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce);
    let key = key_from(password, &salt, KDF_COST)?;
    let cipher = chacha20poly1305::ChaCha20Poly1305::new(chacha20poly1305::Key::from_slice(&key));
    let plain = serde_json::to_vec(secrets).map_err(|e| e.to_string())?;
    let data = cipher.encrypt(chacha20poly1305::Nonce::from_slice(&nonce), Payload { msg: &plain, aad: AAD }).map_err(|_| crate::i18n::Msg::new("backup.couldntLockThePasswords", "Couldn't lock the passwords.").en())?;
    let (m_cost, t_cost, p_cost) = KDF_COST;
    Ok(Sealed { kdf: "argon2id".into(), m_cost, t_cost, p_cost, salt: hex(&salt), cipher: "chacha20poly1305".into(), nonce: hex(&nonce), data: hex(&data) })
}

pub fn unseal(sealed: &Sealed, password: &str) -> Result<Secrets, String> {
    use chacha20poly1305::aead::{Aead, KeyInit, Payload};
    if sealed.kdf != "argon2id" || sealed.cipher != "chacha20poly1305" {
        return Err(crate::i18n::Msg::new("backup.thePasswordsInThisBackup", "The passwords in this backup were locked by a newer Loner-Strike. Update the app, or restore without them.").en().into());
    }
    // a backup file can't make this computer spend minutes or gigabytes on its lock
    if sealed.m_cost > 262_144 || sealed.t_cost > 10 || sealed.p_cost > 8 {
        return Err(DAMAGED.into());
    }
    let salt = unhex(&sealed.salt).filter(|s| s.len() >= 8).ok_or(DAMAGED)?;
    let nonce = unhex(&sealed.nonce).filter(|n| n.len() == 12).ok_or(DAMAGED)?;
    let data = unhex(&sealed.data).ok_or(DAMAGED)?;
    let key = key_from(password, &salt, (sealed.m_cost, sealed.t_cost, sealed.p_cost))?;
    let cipher = chacha20poly1305::ChaCha20Poly1305::new(chacha20poly1305::Key::from_slice(&key));
    let plain = cipher.decrypt(chacha20poly1305::Nonce::from_slice(&nonce), Payload { msg: &data, aad: AAD }).map_err(|_| WRONG_PASSWORD.to_string())?;
    serde_json::from_slice(&plain).map_err(|_| DAMAGED.to_string())
}

// ---- which files ---------------------------------------------------------------------

/// The part a file in the game folder belongs to. `ours`: setup installed it.
pub fn part_of(rel: &str, ours: bool) -> &'static str {
    let l = rel.replace('\\', "/").to_ascii_lowercase();
    if ours || l.starts_with("addons/loner-strike/") {
        return "mods";
    }
    if let Some(d) = l.strip_prefix(DATA) {
        return match d {
            "admins.json" | "vip.cfg" | "regulars.ini" => "admins",
            "gags.txt" => "bans",
            "favorites.txt" | "hidden_maps.txt" => "rotation",
            "my_plugins.json" | crate::pluginpack::LIST => "plugins",
            "content.json" | "content.ini" => "content",
            _ if d.starts_with("rotation_") && d.ends_with(".txt") => "rotation",
            _ => "settings",
        };
    }
    match l.as_str() {
        "addons/amxmodx/configs/users.ini" => "admins",
        "banned.cfg" | "listip.cfg" => "bans",
        "server.cfg" | "addons/amxmodx/configs/plugins-gmaddons.ini" => "settings",
        _ if l.starts_with("addons/amxmodx/plugins/") || l.starts_with("addons/amxmodx/scripting/") => "plugins",
        // the map cycle (the only .txt picked from the top of the game folder)
        _ if !l.contains('/') && l.ends_with(".txt") => "rotation",
        _ => "content",
    }
}

/// What the server or the app writes as it runs, which belongs to where it ran: live
/// status, stats and history, logs, half-written files, the bots' learned maps.
pub fn runtime(rel: &str) -> bool {
    const MORE: &[&str] = &["content_status.json", "content_left_out.txt", "lsrcon.cfg", "loner-strike-hltv.cfg", ".uploaded.json", ".installed_maps.json", ".loner-strike-server", ".engine-update-pending", ".update-failed"];
    let l = rel.replace('\\', "/").to_ascii_lowercase();
    let name = l.rsplit('/').next().unwrap_or("");
    l.starts_with("addons/amxmodx/logs/")
        || [".log", ".reading", ".taking", ".nav", ".lsv", ".part", ".lsrestore"].iter().any(|x| name.ends_with(x))
        || MORE.contains(&name)
        || (l.starts_with(DATA) && (crate::prefs::SETUP_SKIP.contains(&name) || crate::gamesecrets::is_old_copy(name)))
}

/// The server's name and join password (friends.ini; friends.json in a backup from before 1.2).
fn is_join_file(rel: &str) -> bool {
    let low = rel.to_ascii_lowercase();
    low.strip_prefix(DATA).is_some_and(|n| n == crate::gamesecrets::FRIENDS || crate::gamesecrets::RENAMED.iter().any(|(old, new, _)| *new == crate::gamesecrets::FRIENDS && n == *old))
}

/// A path from a backup, if it's safe to write inside a game folder: relative, "/"
/// separated, plain names (no "..", no drive letters), and no scripts or programs that
/// could be run. Program libraries are checked separately (`library`).
pub fn safe_rel(rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.len() > 240 {
        return None;
    }
    let parts: Vec<&str> = rel.split('/').collect();
    if parts.len() > 12 || !parts.iter().all(|p| crate::content::safe_part(p) && !reserved_name(p)) {
        return None;
    }
    let name = parts.last()?.to_ascii_lowercase();
    if [".exe", ".bat", ".cmd", ".com", ".scr", ".ps1", ".sh", ".vbs", ".lnk", ".app"].iter().any(|x| name.ends_with(x)) {
        return None;
    }
    Some(parts.iter().collect())
}

/// Names Windows keeps for devices (CON, NUL, COM1...), whatever follows the first dot.
fn reserved_name(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit() && stem.as_bytes()[3] != b'0')
}

/// Program code: what the game or the computer could load or run (metamod, AMX Mod X and
/// its modules and plugins, ReGameDLL...). Never written from a backup, which anyone could
/// have made: setup installs its own, checked copies. The one exception is the player's own
/// compiled plugins, when they choose to restore them.
fn code(rel: &str) -> bool {
    let l = rel.to_ascii_lowercase();
    let name = l.rsplit('/').next().unwrap_or("");
    [".dll", ".so", ".dylib", ".exe", ".asi", ".amxx", ".amx", ".com", ".scr", ".sys", ".drv", ".ocx", ".cpl", ".msi", ".bat", ".cmd", ".ps1", ".sh", ".vbs", ".jar"].iter().any(|x| name.ends_with(x))
        || name.contains(".so.")
}

/// Never taken from a backup's files: they decide what the game loads (liblist.gam,
/// metamod's plugin list) or what setup thinks it installed (its record, merged instead).
fn never_restored(rel: &str) -> bool {
    let l = rel.to_ascii_lowercase();
    l.ends_with(".gam") || l == "addons/metamod/plugins.ini" || l.starts_with("addons/loner-strike/")
}

/// A compiled plugin of the player's own, or its source: straight in AMX Mod X's folders.
fn own_plugin_path(low: &str) -> bool {
    let one = |dir: &str, ext: &str| low.strip_prefix(dir).and_then(|n| n.strip_suffix(ext)).is_some_and(|n| !n.is_empty() && !n.contains('/'));
    one("addons/amxmodx/plugins/", ".amxx") || one("addons/amxmodx/scripting/", ".sma")
}

/// One of the player's own plugins from a backup (compiled or source) may be restored: its
/// name is in the backup's my_plugins.json (`mine`, lowercase), it isn't one of
/// Loner-Strike's own plugins, and setup didn't install that file here (`setups`).
fn own_plugin_ok(path: &str, mine: &HashSet<String>, setups: &HashSet<String>) -> bool {
    let low = path.to_ascii_lowercase();
    let name = low.rsplit('/').next().and_then(|n| n.rsplit_once('.')).map(|(n, _)| n).unwrap_or("");
    let ours = setup::core::OUR_PLUGINS.iter().chain(setup::core::ALWAYS_ON).any(|p| p.eq_ignore_ascii_case(name));
    own_plugin_path(&low) && !name.is_empty() && mine.contains(name) && !ours && !setups.contains(&low)
}

/// The plugins a restored my_plugins.json may say are the player's own (removing one deletes its
/// files): ones that were on the list here (`had`), or whose files the restore brought (`brought`,
/// small-letter paths). Source alone isn't enough when a compiled plugin of that name is `here`:
/// that one is something else.
fn trusted_plugins(names: &[String], had: &[String], brought: &HashSet<String>, here: &dyn Fn(&str) -> bool) -> Vec<String> {
    let came = |n: &str, dir: &str, ext: &str| brought.contains(&format!("addons/amxmodx/{dir}/{}{ext}", n.to_ascii_lowercase()));
    names.iter().filter(|n| had.iter().any(|h| h.eq_ignore_ascii_case(n)) || came(n, "plugins", ".amxx") || (came(n, "scripting", ".sma") && !here(n))).cloned().collect()
}

/// Where a mod file from a backup may go: setup's files under addons/ and the maps, models
/// and sounds components bring, but never a settings file (those only come back through
/// their own parts, with the passwords handled) or anything else at the top.
fn mod_path_ok(rel: &str) -> bool {
    let low = rel.to_ascii_lowercase();
    let settings = low.ends_with(".cfg") || low.ends_with(".ini") || low.starts_with(DATA) || low.starts_with("addons/amxmodx/configs/") || CONFIG_FILES.contains(&low.as_str());
    !settings && (low.starts_with("addons/") || servers::content_filter(Path::new(rel)))
}

/// The part a file from a backup may be restored as, worked out again from its path and
/// never taken on the backup's word; None when it can't be restored at all. Mod files must
/// also be listed in the backup's install record (checked where they're restored), and the
/// player's own compiled plugins (`code`) only go back when the player chose that.
fn checked(it: &Item) -> Option<&'static str> {
    let low = it.path.to_ascii_lowercase();
    if safe_rel(&it.path).is_none() || runtime(&it.path) || never_restored(&it.path) {
        return None;
    }
    let part = match it.kind.as_str() {
        "mod" if !code(&low) && mod_path_ok(&it.path) => "mods",
        "config" if !code(&low) => {
            let known = it.path.get(DATA.len()..).filter(|_| low.starts_with(DATA)).is_some_and(|r| crate::prefs::exportable(Path::new(r)))
                || CONFIG_FILES.contains(&low.as_str())
                || (!low.contains('/') && low.ends_with(".txt"));
            if !known {
                return None;
            }
            part_of(&it.path, false)
        }
        // what came with the player's plugins (pluginpack.rs): the same files and folders a pack
        // may have, checked again
        "pack" if !code(&low) && crate::pluginpack::dest_ok(&it.path).is_ok() => "plugins",
        // made in the studios (creations.rs): their own files, checked again as they're restored
        crate::creations::KIND if !code(&low) && crate::creations::what(&it.path).is_some() => crate::creations::PART,
        "custom" => match part_of(&it.path, false) {
            "plugins" if own_plugin_path(&low) => "plugins",
            "content" if !code(&low) && servers::content_filter(Path::new(&it.path)) => "content",
            _ => return None,
        },
        _ => return None,
    };
    (part == it.part).then_some(part)
}

/// Takes plain passwords out of a settings file before it goes in a backup: a .cfg's lines
/// setting rcon_password, sv_password or adminpassword, and users.ini's admins with a
/// password (Loner-Strike's own block too). Each such line is swapped for a comment, so
/// the line numbers stay (a .cfg line's other commands stay in front of it); returns the new
/// text and the lines as they were, or None when there were none.
pub fn strip_passwords(rel: &str, text: &str) -> Option<(String, Vec<(usize, String)>)> {
    let users = is_users_ini(rel);
    if !users && !rel.to_ascii_lowercase().ends_with(".cfg") {
        return None;
    }
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    let mut taken = Vec::new();
    for (i, line) in lines.iter_mut().enumerate() {
        let t = line.trim();
        if let Some(key) = secret_key(users, t) {
            let end = if line.ends_with('\r') { "\r" } else { "" };
            let mark = if users {
                format!("; (admin \"{key}\" {LEFT_OUT}")
            } else {
                // `sv_password x; mp_timelimit 20` keeps mp_timelimit, unless anything kept still
                // names a password (`alias pw "rcon_password x"`) or isn't plain: then the whole
                // line goes, as it always did
                let others: Vec<&str> = commands(line.trim_end_matches('\r')).into_iter().map(str::trim).filter(|c| !c.is_empty() && secret_key(false, c).is_none()).collect();
                let plain = |c: &str| {
                    let low = c.to_ascii_lowercase();
                    !PASSWORD_CVARS.iter().any(|v| low.contains(&v.to_ascii_lowercase())) && plain_prefix(c)
                };
                let before = if others.is_empty() || !others.iter().all(|c| plain(c)) { String::new() } else { format!("{}; ", others.join("; ")) };
                format!("{before}// ({key} {LEFT_OUT}")
            };
            taken.push((i, std::mem::replace(line, format!("{mark}{end}"))));
        }
    }
    (!taken.is_empty()).then(|| (lines.join("\n"), taken))
}

fn is_users_ini(rel: &str) -> bool {
    rel.to_ascii_lowercase().ends_with("users.ini")
}

/// What a line holding a password sets: the cvar (lowercase) in a .cfg, the admin's name in
/// users.ini ("name" "password" "flags" "account flags"); None for any other line.
fn secret_key(users: bool, line: &str) -> Option<String> {
    let t = line.trim();
    if users {
        let f = words(t);
        let ok = !t.starts_with(';') && !t.starts_with("//") && f.get(1).is_some_and(|pw| !pw.is_empty());
        return ok.then(|| f[0].chars().filter(|c| !c.is_control()).take(64).collect());
    }
    t.split(';')
        .find_map(|cmd| {
            let c = cmd.trim().trim_start_matches('"');
            PASSWORD_CVARS.iter().find(|v| {
                c.get(..v.len()).is_some_and(|h| h.eq_ignore_ascii_case(v))
                    && c[v.len()..].chars().next().is_none_or(|ch| ch.is_whitespace() || ch == '"')
                    && !c[v.len()..].trim().trim_matches('"').trim().is_empty()
            })
        })
        .map(|v| v.to_string())
}

/// A users.ini line's words as AMX Mod X reads them: in quotes, or up to a space.
fn words(line: &str) -> Vec<&str> {
    let space = |c: char| c.is_ascii_whitespace();
    let (mut out, mut rest) = (Vec::new(), line.trim_start_matches(space));
    while !rest.is_empty() {
        match rest.strip_prefix('"') {
            Some(r) => {
                let end = r.find('"').unwrap_or(r.len());
                out.push(&r[..end]);
                rest = r.get(end + 1..).unwrap_or("");
            }
            None => {
                let end = rest.find(|c: char| space(c) || c == '"').unwrap_or(rest.len());
                out.push(&rest[..end]);
                rest = &rest[end..];
            }
        }
        rest = rest.trim_start_matches(space);
    }
    out
}

/// A .cfg line's commands: split at each `;` outside quotes, as the game does (a quoted
/// password or name can hold one).
fn commands(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut quoted) = (0, false);
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                out.push(&line[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&line[start..]);
    out
}

/// Commands that a password line can safely follow: quotes closed and no comment, so a
/// password put after them is its own command (not inside a string or a comment).
fn plain_prefix(t: &str) -> bool {
    t.matches('"').count() % 2 == 0 && !t.contains("//")
}

/// The key of a comment `strip_passwords` left, if the line has one, and the commands kept
/// in front of it ("" when there were none).
fn placeholder(line: &str) -> Option<(String, String)> {
    let t = line.trim();
    if let Some(inner) = t.strip_prefix("; (admin \"") {
        let inner = inner.strip_suffix(LEFT_OUT)?.trim_end();
        return Some((inner.strip_suffix('"').unwrap_or(inner).to_string(), String::new()));
    }
    // (the last one: a command kept in front can have a comment of its own)
    let at = t.rfind("// (")?;
    let before = &t[..at];
    // (a backup's line can't make this computer's password part of a string or a comment)
    if !before.is_empty() && (!before.ends_with("; ") || !plain_prefix(before)) {
        return None;
    }
    let inner = t[at + 4..].strip_suffix(LEFT_OUT)?.trim_end();
    Some((inner.to_string(), before.to_string()))
}

/// Puts the lines `strip_passwords` took out back (where the comment it left still is).
fn put_back_passwords(text: &str, taken: &[(usize, String)]) -> String {
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    for (i, line) in taken {
        if let Some(l) = lines.get_mut(*i) {
            if placeholder(l).is_some() && !line.contains('\n') {
                *l = line.clone();
            }
        }
    }
    lines.join("\n")
}

/// A file restored without the backup's passwords: the comments `strip_passwords` left are
/// filled with this computer's own lines for the same setting or admin (`mine`, from the
/// file as it was here before), and its other password lines are kept at the end, so a
/// restore never loses the passwords that were here. Loner-Strike's own block of users.ini is
/// left as it came: it's written again from the Admins page's list once the restore is done
/// (`mine` has none of its lines: write_settings).
fn keep_own_passwords(rel: &str, text: &str, mine: &[(usize, String)]) -> String {
    let users = is_users_ini(rel);
    let mut left: Vec<(String, String)> = mine.iter().filter_map(|(_, l)| Some((secret_key(users, l)?, l.trim_end_matches('\r').to_string()))).collect();
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    let mut ours = false;
    for l in lines.iter_mut() {
        if users {
            if l.trim().starts_with(crate::admins::BEGIN) {
                ours = true;
            } else if l.trim().starts_with(crate::admins::END) {
                ours = false;
            }
            if ours {
                continue;
            }
        }
        let Some((key, before)) = placeholder(l) else { continue };
        if let Some(pos) = left.iter().position(|(k, _)| k.eq_ignore_ascii_case(&key)) {
            let cr = if l.ends_with('\r') { "\r" } else { "" };
            *l = format!("{before}{}{cr}", left.remove(pos).1.trim_start());
        }
    }
    if !left.is_empty() {
        let cr = if text.contains("\r\n") { "\r" } else { "" };
        if lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        lines.extend(left.into_iter().map(|(_, l)| format!("{l}{cr}")));
        lines.push(String::new());
    }
    lines.join("\n")
}

/// The player's own plugin (listed in my_plugins.json), compiled or as source.
fn own_plugin(low: &str, mine: &HashSet<String>) -> bool {
    let named = |dir: &str, ext: &str| low.strip_prefix(dir).and_then(|n| n.strip_suffix(ext)).is_some_and(|n| mine.contains(n));
    named("addons/amxmodx/plugins/", ".amxx") || named("addons/amxmodx/scripting/", ".sma")
}

/// What a backup of a game folder looks at.
pub struct Pick<'a> {
    pub game_dir: &'a Path,
    /// Everything included
    pub full: bool,
    pub parts: &'a [String],
    /// Valve's own copies of the game folder (the servers' base download): never packed
    pub stock: &'a [PathBuf],
    /// Files GameBanana downloads put there (lowercase): listed, not packed, in Light
    pub known: &'a HashSet<String>,
    /// This computer's own game: only maps are told apart from the game's own files
    pub own_game: bool,
}

pub struct Picked {
    pub items: Vec<Item>,
    /// files left out because of unusual names
    pub odd_names: usize,
}

/// The files a backup packs.
pub fn pick(p: &Pick) -> Picked {
    let g = p.game_dir;
    let rec = setup::record::Record::open(g);
    let ours: HashSet<String> = rec.data.files.keys().map(|k| k.replace('\\', "/").to_ascii_lowercase()).collect();
    let mine: HashSet<String> = std::fs::read_to_string(g.join(DATA).join("my_plugins.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|n| n.to_ascii_lowercase())
        .collect();
    let packs = crate::pluginpack::files_here(&g.join(DATA));
    let wanted = |part: &str| p.parts.iter().any(|x| x == part);
    let mut items = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut odd = 0;

    // settings files: the Game Mode Menu's data folder, then the game's own few
    let data = g.join(DATA);
    let mut config: Vec<String> = crate::archive::walk(&data)
        .iter()
        .filter_map(|f| f.strip_prefix(&data).ok().map(|r| r.to_string_lossy().replace('\\', "/")))
        .filter(|r| crate::prefs::exportable(Path::new(r)))
        .map(|r| format!("{DATA}{r}"))
        .collect();
    let cycle = crate::extras::cycle_name(g);
    for f in CONFIG_FILES.iter().copied().chain([cycle.as_str()]) {
        if g.join(f).is_file() {
            config.push(f.to_string());
        }
    }
    config.sort();
    for rel in config {
        if runtime(&rel) || !seen.insert(rel.to_ascii_lowercase()) {
            continue;
        }
        let size = std::fs::metadata(g.join(&rel)).map(|m| m.len()).unwrap_or(0);
        if size > MAX_CONFIG {
            continue;
        }
        if safe_rel(&rel).is_none() {
            odd += 1;
            continue;
        }
        let part = part_of(&rel, false);
        if wanted(part) {
            items.push(Item { path: rel, part: part.into(), kind: "config".into(), size });
        }
    }

    // what was made in the studios: its settings, and below, the models and sounds it uses
    let mut made: HashSet<String> = HashSet::new();
    if wanted(crate::creations::PART) {
        for rel in crate::creations::settings_files(g) {
            let size = std::fs::metadata(g.join(&rel)).map(|m| m.len()).unwrap_or(0);
            if size <= MAX_CONFIG && seen.insert(rel.to_ascii_lowercase()) {
                items.push(Item { path: rel, part: crate::creations::PART.into(), kind: crate::creations::KIND.into(), size });
            }
        }
        made = crate::creations::assets(g, &crate::creations::studio_files(g, p.own_game, &crate::creations::Dirs::here()));
    }

    // everything else: setup's files (Everything included), the player's own plugins,
    // and maps and content that aren't Valve's
    let mut rest = crate::archive::walk(g);
    rest.sort();
    for f in rest {
        let Ok(r) = f.strip_prefix(g) else { continue };
        let rel = r.to_string_lossy().replace('\\', "/");
        let low = rel.to_ascii_lowercase();
        if runtime(&rel) || seen.contains(&low) {
            continue;
        }
        let first = low.split('/').next().unwrap_or("");
        let maps_or_wad = first == "maps" || (!low.contains('/') && low.ends_with(".wad"));
        let (kind, part) = if ours.contains(&low) || low.starts_with("addons/loner-strike/") {
            // program files, and what decides what the game loads, never come back from a
            // backup (setup installs them again), so they aren't packed; setup's record is
            if !p.full || (low != RECORD && (code(&low) || never_restored(&low) || !mod_path_ok(&low))) {
                continue;
            }
            ("mod", "mods")
        } else if own_plugin(&low, &mine) {
            ("custom", "plugins")
        } else if packs.contains(&low) && !code(&low) {
            // what came with the player's own plugins: models, sounds, settings
            ("pack", "plugins")
        } else if made.contains(&low) {
            if p.stock.iter().any(|s| s.join(r).is_file()) {
                continue;
            }
            (crate::creations::KIND, crate::creations::PART)
        } else if servers::content_filter(r) && (!p.own_game || maps_or_wad || p.known.contains(&low)) {
            if low.ends_with(".lsh") || low.ends_with(".lsp") {
                // map hints and tactics are people's own work, on Valve's maps and downloaded ones too
            } else if p.known.contains(&low) {
                // a download: listed and downloaded again, unless everything is included
                if !p.full {
                    continue;
                }
            } else if p.stock.iter().any(|s| s.join(r).is_file()) || (p.own_game && p.stock.is_empty() && valve_own_guess(p.game_dir, &low)) {
                // Valve's own (or, for the game without a server's copy of Valve's files to
                // compare with, what's known or possibly Valve's own)
                continue;
            }
            ("custom", "content")
        } else {
            continue;
        };
        if !wanted(part) {
            continue;
        }
        if safe_rel(&rel).is_none() {
            odd += 1;
            continue;
        }
        let size = std::fs::metadata(&f).map(|m| m.len()).unwrap_or(0);
        seen.insert(low);
        items.push(Item { path: rel, part: part.into(), kind: kind.into(), size });
    }
    Picked { items, odd_names: odd }
}

// ---- what to back up -----------------------------------------------------------------

/// A server, or this computer's own game ("local:<game>").
pub struct Source {
    pub id: String,
    pub name: String,
    pub game: String,
    pub game_dir: PathBuf,
    pub entry: Option<Entry>,
}

fn game_title(g: &str) -> &'static str {
    if g == "czero" {
        "Condition Zero"
    } else {
        "CS 1.6"
    }
}

/// This computer's install with `game`: the panel's own game first.
fn own_install(st: &Shared, game: &str) -> Option<Install> {
    let cur = st.local_game().map(|g| g.hl.clone());
    let all = crate::steam::find_installs();
    let has = |i: &&Install| !i.dedicated && i.games.iter().any(|g| g == game);
    all.iter().filter(has).find(|i| Some(&i.hl) == cur.as_ref()).or_else(|| all.iter().find(has)).cloned()
}

fn source(st: &Shared, id: &str) -> Result<Source, String> {
    if let Some(game) = id.strip_prefix("local:") {
        let i = own_install(st, game).ok_or_else(|| crate::i18n::Msg::new("backup.gameIsntInstalledComputer", "That game isn't installed on this computer.").en())?;
        return Ok(Source { id: id.into(), name: format!("Your game ({})", game_title(game)), game: game.into(), game_dir: i.hl.join(game), entry: None });
    }
    let e = servers::get(id).filter(|e| e.ready).ok_or_else(|| crate::i18n::Msg::new("server.serverIsntMoreIsnt", "That server isn't there any more, or isn't set up yet.").en())?;
    Ok(Source { id: id.into(), name: e.name.clone(), game: e.game.clone(), game_dir: e.dir.join(&e.game), entry: Some(e) })
}

/// The player's own game with no copy of Valve's server files to compare with: CS 1.6's
/// stock maps and wads are known by name, so its other maps are the player's and get packed.
/// Condition Zero's aren't listed anywhere, so every map there no download brought is
/// treated as Valve's own (left out).
fn valve_own_guess(game_dir: &Path, low: &str) -> bool {
    let cstrike = game_dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("cstrike"));
    !cstrike || crate::maps::is_stock_file(low) || crate::extras::STOCK_WADS.contains(&low)
}

/// Valve's own files to leave out: the servers' base download, next to the server or
/// where new servers go.
fn stock_dirs(st: &Shared, src: &Source) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(p) = src.entry.as_ref().and_then(|e| e.dir.parent()) {
        v.push(p.join(".base").join(&src.game));
    }
    if let Some(root) = servers::client(st).and_then(|c| servers::root_for(&c).ok()) {
        v.push(root.join(".base").join(&src.game));
    }
    v.retain(|d| d.is_dir());
    v.dedup();
    v
}

#[derive(Default)]
struct Downloads {
    maps: Vec<MapItem>,
    known: HashSet<String>,
    map_record: Option<Value>,
    content_records: Option<Value>,
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

/// What came from GameBanana: the maps (the server's own record, or the app's for the
/// game, whose maps always go in CS 1.6's folder), other downloads (content/record.json)
/// and a server's skins and player models (servercontent.rs).
fn downloads(src: &Source) -> Downloads {
    let app = crate::sys::app_dir();
    let mut d = Downloads::default();
    let record = match &src.entry {
        Some(e) => Some(e.dir.join(".installed_maps.json")),
        None if src.game == "cstrike" => Some(app.join("installed_maps.json")),
        None => None,
    };
    if let Some(path) = record.filter(|p| p.is_file()) {
        let rec = crate::sys::read_json_map(&path);
        for (k, r) in &rec {
            let id = k.parse::<i64>().unwrap_or(0);
            if id <= 0 {
                continue;
            }
            d.known.extend(r["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str()).map(|f| f.replace('\\', "/").to_ascii_lowercase()));
            d.maps.push(MapItem { section: "maps".into(), mod_id: id, name: text(&r["name"]), file: text(&r["file"]) });
        }
        if !rec.is_empty() {
            d.map_record = Some(Value::Object(rec));
        }
    }
    let content = crate::content::Records::new(&app).for_game(&src.game_dir);
    for (k, r) in &content {
        let id = crate::content::key_id(k);
        if id <= 0 {
            continue;
        }
        d.known.extend(r["files"].as_array().into_iter().flatten().filter_map(|f| f["path"].as_str()).map(|f| f.replace('\\', "/").to_ascii_lowercase()));
        d.maps.push(MapItem { section: text(&r["section"]), mod_id: id, name: text(&r["name"]), file: text(&r["file"]) });
    }
    if !content.is_empty() {
        d.content_records = Some(Value::Object(content));
    }
    if src.entry.is_some() {
        for it in crate::servercontent::load(&src.game_dir) {
            let id = it["mod"].as_i64().unwrap_or(0);
            if id <= 0 {
                continue;
            }
            d.known.extend(it["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str()).map(|f| f.replace('\\', "/").to_ascii_lowercase()));
            d.maps.push(MapItem { section: text(&it["section"]), mod_id: id, name: text(&it["name"]), file: String::new() });
        }
    }
    d
}

/// Everything secret about a source, as it is on this computer.
fn gather_secrets(src: &Source) -> Secrets {
    let data = src.game_dir.join(DATA);
    let mut s = Secrets {
        rcon: crate::gamesecrets::read(&data, crate::gamesecrets::PANEL_RCON).unwrap_or_default(),
        join_password: crate::servers::friends(&data)
            .map(|v| text(&v["password"]))
            .unwrap_or_default(),
        ..Default::default()
    };
    if let Some(e) = &src.entry {
        for k in crate::webstatus::HOOKS {
            if let Some(url) = crate::webstatus::read_hook(k, &e.id) {
                s.discord.insert(k.to_string(), url);
            }
        }
        s.tunnel_token = crate::webstatus::read_token(&e.id).unwrap_or_default();
        s.hltv_password = e.hltv.password.clone();
    }
    s
}

/// A random id for this install of the app, made once.
fn this_computer() -> String {
    let path = crate::sys::app_dir().join("backup-computer-id.txt");
    if let Some(id) = std::fs::read_to_string(&path).ok().map(|t| t.trim().to_string()).filter(|t| t.len() == 32) {
        return id;
    }
    let id = hex(&rand::random::<[u8; 16]>());
    let _ = crate::sys::write_atomic(&path, id.as_bytes());
    id
}

/// Only known parts, in order; none given means all of them.
fn clean_parts(parts: &[String]) -> Vec<String> {
    PARTS.iter().map(|(id, _)| id.to_string()).filter(|id| parts.is_empty() || parts.contains(id)).collect()
}

/// One source, ready to be written.
struct Planned {
    manifest: Manifest,
    /// files whose bytes differ from the copy here: read from the machine, or with the
    /// passwords taken out
    config: HashMap<String, Vec<u8>>,
    game_dir: PathBuf,
    odd_names: usize,
    /// the lines with passwords taken out of the packed settings files (`strip_passwords`)
    stripped: BTreeMap<String, Vec<(usize, String)>>,
}

fn latin1_bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect()
}

/// What a backup of `src` holds. `read_machine`: for a server on another machine, its
/// settings as the machine has them (the plugin saves settings there that this
/// computer's copy doesn't have); left out for a size estimate.
fn plan(st: &Shared, src: &Source, full: bool, parts: &[String], read_machine: bool) -> Result<Planned, String> {
    let dl = downloads(src);
    let stock = stock_dirs(st, src);
    let picked = pick(&Pick { game_dir: &src.game_dir, full, parts, stock: &stock, known: &dl.known, own_game: src.entry.is_none() });
    let mut items = picked.items;
    let mut config: HashMap<String, Vec<u8>> = HashMap::new();
    let wanted = |part: &str| parts.iter().any(|p| p == part);
    let put = |items: &mut Vec<Item>, config: &mut HashMap<String, Vec<u8>>, rel: String, bytes: Vec<u8>| {
        let part = part_of(&rel, false);
        if !wanted(part) || runtime(&rel) || safe_rel(&rel).is_none() {
            return;
        }
        match items.iter_mut().find(|i| i.path == rel) {
            Some(i) => i.size = bytes.len() as u64,
            None => items.push(Item { path: rel.clone(), part: part.into(), kind: "config".into(), size: bytes.len() as u64 }),
        }
        config.insert(rel, bytes);
    };
    if let Some(e) = src.entry.as_ref().filter(|e| read_machine && e.remote.is_some()) {
        let r = e.remote.as_ref().unwrap();
        let g = servers::game_for(&e.id, || None).ok_or_else(|| crate::i18n::Msg::new("lists.serverIsntSetUp", "That server isn't set up yet.").en())?;
        let there = crate::prefs::machine_setup_files(&g).ok_or_else(|| crate::i18n::Msg::new("backup.couldntReachToReadS", "Couldn't reach {{host}} to read {{name}}'s settings. Try again when it's back.").arg("host", &r.host).arg("name", &e.name).en())?;
        for (name, body) in there {
            if crate::prefs::exportable(Path::new(&name)) {
                put(&mut items, &mut config, format!("{DATA}{name}"), latin1_bytes(&body));
            }
        }
        // the ban lists and admins live on the machine too
        let keys = ["banned.cfg", "listip.cfg", "addons/amxmodx/configs/users.ini"];
        let got = crate::remote::cat_files(r, &format!("{}/{}", crate::remote::server_dir(&e.id), e.game), &keys)?;
        for (k, bytes) in keys.iter().zip(got) {
            if let Some(b) = bytes {
                put(&mut items, &mut config, k.to_string(), b);
            }
        }
    }
    // the name travels without the password; Light leaves the downloaded skins out of the
    // server's list (they're downloaded again, and add themselves back)
    for it in items.iter_mut().filter(|i| i.kind == "config") {
        let low = it.path.to_ascii_lowercase();
        let changed = if low == format!("{DATA}friends.json") || low == format!("{DATA}{}", crate::gamesecrets::FRIENDS) {
            let raw = config.get(&it.path).cloned().or_else(|| std::fs::read(src.game_dir.join(&it.path)).ok()).unwrap_or_default();
            let name = serde_json::from_slice::<Value>(&raw).ok().map(|v| text(&v["name"])).unwrap_or_default();
            Some(json!({"name": name}).to_string().into_bytes())
        } else if low == format!("{DATA}content.json") && !full {
            let raw = config.get(&it.path).cloned().or_else(|| std::fs::read(src.game_dir.join(&it.path)).ok()).unwrap_or_default();
            let list: Vec<Value> = serde_json::from_slice(&raw).unwrap_or_default();
            let own: Vec<Value> = list.into_iter().filter(|i| i["mod"].as_i64().unwrap_or(0) < 0).collect();
            Some(serde_json::to_vec_pretty(&own).unwrap_or_default())
        } else {
            None
        };
        if let Some(b) = changed {
            it.size = b.len() as u64;
            config.insert(it.path.clone(), b);
        }
    }
    // no plain passwords in a backup: those lines only travel sealed, with the secrets
    let mut stripped = BTreeMap::new();
    for it in items.iter_mut().filter(|i| i.size <= MAX_CONFIG && !code(&i.path)) {
        let low = it.path.to_ascii_lowercase();
        if !low.ends_with(".cfg") && !low.ends_with("users.ini") {
            continue;
        }
        let Some(raw) = config.get(&it.path).cloned().or_else(|| std::fs::read(src.game_dir.join(&it.path)).ok()) else { continue };
        if let Some((text, taken)) = strip_passwords(&it.path, &crate::rcon::latin1(&raw)) {
            let b = latin1_bytes(&text);
            it.size = b.len() as u64;
            config.insert(it.path.clone(), b);
            stripped.insert(it.path.clone(), taken);
        }
    }
    // Game Mode Studio's graphs (they're in the app's folder), and which weapons have logic made
    // in it. Logic is built again from its graph; with the graph gone, only its plugin is left.
    if wanted(crate::creations::PART) {
        use crate::creations::{self, KIND, LOGIC, PART};
        let studio = creations::studio_files(&src.game_dir, src.entry.is_none(), &creations::Dirs::here());
        for (path, bytes) in studio.files {
            items.push(Item { path: path.clone(), part: PART.into(), kind: KIND.into(), size: bytes.len() as u64 });
            config.insert(path, bytes);
        }
        // a host's values for those modes' settings: a server's are on its machine
        if let Some((e, r)) = src.entry.as_ref().filter(|_| read_machine).and_then(|e| Some((e, e.remote.as_ref()?))) {
            let rels = crate::tools::studio::settings::values_files(&src.game_dir);
            let names: Vec<&str> = rels.iter().map(String::as_str).collect();
            let got = if names.is_empty() { vec![] } else { crate::remote::cat_files(r, &format!("{}/{}", crate::remote::server_dir(&e.id), e.game), &names)? };
            for (rel, bytes) in rels.into_iter().zip(got) {
                let Some(b) = bytes.filter(|b| b.len() as u64 <= MAX_CONFIG) else { continue };
                match items.iter_mut().find(|i| i.path == rel) {
                    Some(i) => i.size = b.len() as u64,
                    None => items.push(Item { path: rel.clone(), part: PART.into(), kind: KIND.into(), size: b.len() as u64 }),
                }
                config.insert(rel, b);
            }
        }
        let size = |rel: &str| std::fs::metadata(src.game_dir.join(rel)).ok().filter(|m| m.is_file()).map(|m| m.len());
        if let Some(size) = size(LOGIC).filter(|n| *n <= MAX_CONFIG) {
            items.push(Item { path: LOGIC.into(), part: PART.into(), kind: KIND.into(), size });
        }
        for plugin in studio.compiled.iter().filter(|_| wanted("plugins")) {
            let path = format!("addons/amxmodx/plugins/{plugin}.amxx");
            if let Some(size) = size(&path) {
                items.push(Item { path, part: "plugins".into(), kind: "custom".into(), size });
            }
        }
    }
    let member = match &src.entry {
        Some(e) => e.id.clone(),
        None => src.id.clone(),
    };
    let components = if wanted("mods") {
        setup::record::Record::open(&src.game_dir).component_ids().into_iter().filter(|c| c != "foundation" && c != "core").collect()
    } else {
        vec![]
    };
    let content = wanted("content");
    let manifest = Manifest {
        format: FORMAT.into(),
        version: VERSION,
        app_version: env!("CARGO_PKG_VERSION").into(),
        created: crate::sys::stamp(),
        source: if src.entry.is_some() { "server" } else { "game" }.into(),
        content: if full { "full" } else { "light" }.into(),
        game: src.game.clone(),
        name: src.name.clone(),
        old_id: member.clone(),
        parts: parts.to_vec(),
        server: src.entry.as_ref().filter(|_| wanted("settings")).map(Saved::of),
        components,
        maps: if content && !full { dl.maps } else { vec![] },
        bytes: items.iter().map(|i| i.size).sum(),
        files: items,
        shared_lists: crate::lists::memberships(&member),
        computer: this_computer(),
        map_record: dl.map_record.filter(|_| content && full),
        content_records: dl.content_records.filter(|_| content && full),
        secrets: None,
    };
    Ok(Planned { manifest, config, game_dir: src.game_dir.clone(), odd_names: picked.odd_names, stripped })
}

fn folder(kind: &str) -> &'static str {
    if kind == "config" {
        "files/"
    } else {
        "custom/"
    }
}

fn zip_name(prefix: &str, it: &Item) -> String {
    format!("{prefix}{}{}", folder(&it.kind), it.path)
}

/// Files that are already compressed are stored as they are.
fn zip_options(path: &str, size: u64) -> zip::write::SimpleFileOptions {
    let l = path.to_ascii_lowercase();
    let packed = [".mp3", ".png", ".jpg", ".jpeg", ".zip", ".rar", ".7z", ".gz", ".bz2", ".xz"].iter().any(|x| l.ends_with(x));
    let method = if packed { zip::CompressionMethod::Stored } else { zip::CompressionMethod::Deflated };
    zip::write::SimpleFileOptions::default().compression_method(method).large_file(size >= 0xF000_0000)
}

/// Writes the backup file: next to it first, then put in place, so a backup that stops
/// half way never leaves a broken file under the name picked. Big files stream through.
/// Each file's size in the manifest is what was actually packed (files change between
/// planning and saving); a file that's gone by then is left out and named in a note.
/// Returns the file's size and the notes.
fn write_backup(path: &Path, planned: &mut [Planned], prefs: Option<&AppPrefs>) -> Result<(u64, Vec<String>), String> {
    let mut notes = Vec::new();
    let zerr = |e: zip::result::ZipError| crate::i18n::Msg::new("backup.couldntWriteBackup", "Couldn't write the backup ({{reason}}).").arg("reason", &e).en();
    let ioerr = |e: std::io::Error| crate::i18n::Msg::new("backup.couldntWriteBackup", "Couldn't write the backup ({{reason}}).").arg("reason", &e).en();
    let tmp = path.with_extension(format!("{EXT}.part"));
    let file = std::fs::File::create(&tmp).map_err(ioerr)?;
    let r = (|| -> Result<(), String> {
        let mut z = zip::ZipWriter::new(std::io::BufWriter::new(file));
        let many = planned.len() > 1;
        if many {
            z.start_file("backups.json", zip_options("backups.json", 0)).map_err(zerr)?;
            let top = json!({"format": MANY, "version": VERSION, "count": planned.len(), "created": crate::sys::stamp()});
            z.write_all(serde_json::to_string_pretty(&top).unwrap_or_default().as_bytes()).map_err(ioerr)?;
        }
        if let Some(prefs) = prefs {
            z.start_file(PREFS_FILE, zip_options(PREFS_FILE, 0)).map_err(zerr)?;
            z.write_all(serde_json::to_string_pretty(prefs).unwrap_or_default().as_bytes()).map_err(ioerr)?;
        }
        for (i, p) in planned.iter_mut().enumerate() {
            let prefix = if many { format!("sources/{i}/") } else { String::new() };
            let mut kept = Vec::with_capacity(p.manifest.files.len());
            for mut it in std::mem::take(&mut p.manifest.files) {
                let n = match p.config.get(&it.path) {
                    Some(b) => {
                        z.start_file(zip_name(&prefix, &it), zip_options(&it.path, b.len() as u64)).map_err(zerr)?;
                        z.write_all(b).map_err(ioerr)?;
                        b.len() as u64
                    }
                    None => {
                        let full = p.game_dir.join(&it.path);
                        let Ok(mut f) = std::fs::File::open(&full) else {
                            notes.push(crate::i18n::Msg::new("backup.goneBeforeSaved", "{{name}}: {{path}} was gone by the time it was saved, so it was left out.").arg("name", &p.manifest.name).arg("path", &it.path).en());
                            continue;
                        };
                        let now = f.metadata().map(|m| m.len()).unwrap_or(it.size);
                        z.start_file(zip_name(&prefix, &it), zip_options(&it.path, now.max(it.size))).map_err(zerr)?;
                        let mut limited = Read::take(&mut f, MAX_FILE);
                        std::io::copy(&mut limited, &mut z).map_err(|e| crate::i18n::Msg::new("backup.couldntPack", "Couldn't pack {{it}} ({{reason}}).").arg("it", &it.path).arg("reason", &e).en())?
                    }
                };
                it.size = n;
                kept.push(it);
            }
            p.manifest.bytes = kept.iter().map(|i| i.size).sum();
            p.manifest.files = kept;
            z.start_file(format!("{prefix}manifest.json"), zip_options("manifest.json", 0)).map_err(zerr)?;
            z.write_all(serde_json::to_string_pretty(&p.manifest).unwrap_or_default().as_bytes()).map_err(ioerr)?;
        }
        let mut out = z.finish().map_err(zerr)?;
        out.flush().map_err(ioerr)
    })();
    if let Err(e) = r {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        crate::i18n::Msg::new("backup.couldntSaveBackup", "Couldn't save the backup ({{reason}}).").arg("reason", &e).en()
    })?;
    Ok((std::fs::metadata(path).map(|m| m.len()).unwrap_or(0), notes))
}

/// A settings file from a backup, written in one go: its password lines are put back in
/// memory first (the backup's own, when they could be unlocked; otherwise this computer's,
/// from the file as it is here now), so it's never left without them or half written.
fn write_settings(rel: &str, dest: &Path, packed: &[u8], theirs: Option<&[(usize, String)]>) -> Result<(), String> {
    let text = crate::rcon::latin1(packed);
    let new = match theirs {
        Some(t) => put_back_passwords(&text, t),
        // (a line of the app's own block kept at the end would outlive its place on the Admins page)
        None => match crate::sys::read_latin1(dest).ok().map(|t| if is_users_ini(rel) { crate::admins::strip_users(&t) } else { t }).and_then(|t| strip_passwords(rel, &t)) {
            Some((_, own)) => keep_own_passwords(rel, &text, &own),
            None => text,
        },
    };
    // (users.ini holds people's access, and can hold passwords: gamesecrets.rs)
    let write = if is_users_ini(rel) { crate::sys::write_secret } else { crate::sys::write_atomic };
    write(dest, &latin1_bytes(&new)).map_err(|e| crate::i18n::Msg::new("backup.couldntWrite", "Couldn't write {{path}} ({{reason}}).").arg("path", &rel).arg("reason", &e).en())
}

/// After a restore: the newest 5 copies kept before restores of the same server or game as
/// `made` stay, and so does anything in `keep` (the one restored from); half-written ones
/// left by a backup that stopped are cleared.
fn prune_kept(made: &Path, keep: &[PathBuf]) {
    const MARK: &str = "-before-restore-";
    let Some(dir) = made.parent() else { return };
    let name = made.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let Some(i) = name.find(MARK) else { return };
    let stem = &name[..i + MARK.len()];
    let ext = format!(".{EXT}");
    let all: Vec<PathBuf> = std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    let named = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut old: Vec<&PathBuf> = all.iter().filter(|p| named(p).starts_with(stem) && named(p).ends_with(&ext)).collect();
    old.sort();
    let keep: Vec<PathBuf> = keep.iter().filter_map(|p| p.canonicalize().ok()).collect();
    for p in old.iter().take(old.len().saturating_sub(5)) {
        if p.canonicalize().is_ok_and(|c| keep.contains(&c)) {
            continue;
        }
        let _ = std::fs::remove_file(p);
        let _ = std::fs::remove_file(key_path(p));
    }
    for p in all.iter().filter(|p| named(p).ends_with(&format!("{ext}.part"))) {
        let stale = std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age.as_secs() > 3600);
        if stale {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// New servers whose restore hasn't finished (kept across restarts): Try again would only
/// set up an empty server, so it's refused for them.
fn unfinished(id: Option<&str>, add: bool) {
    static LOCK: Mutex<()> = Mutex::new(());
    let Some(id) = id else { return };
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = crate::sys::app_dir().join("unfinished-restores.json");
    let mut ids: Vec<String> = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    ids.retain(|x| x != id);
    if add {
        ids.push(id.to_string());
    }
    let _ = crate::sys::write_atomic(&path, serde_json::to_string(&ids).unwrap_or_default().as_bytes());
}

/// Whether a server was made by a restore that didn't finish.
pub fn restore_unfinished(id: &str) -> bool {
    std::fs::read_to_string(crate::sys::app_dir().join("unfinished-restores.json")).ok().and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok()).is_some_and(|ids| ids.iter().any(|x| x == id))
}

/// A server is gone: it's no longer an unfinished restore.
pub fn forget_server(id: &str) {
    if restore_unfinished(id) {
        unfinished(Some(id), false);
    }
}

/// Whether anything is being restored right now.
pub fn restoring_any() -> bool {
    RESTORING.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|s| !s.is_empty())
}

/// Where the key of a copy kept on this computer is: next to it.
fn key_path(backup: &Path) -> PathBuf {
    let mut s = backup.as_os_str().to_os_string();
    s.push(".key");
    PathBuf::from(s)
}

/// A copy kept on this computer before a restore (it never leaves it): its passwords and
/// the password lines taken out of its settings files are sealed with a random key saved
/// next to it (readable by this user only), which opening it there uses by itself, so
/// rolling back brings the passwords back too.
fn write_kept(path: &Path, mut p: Planned, mut secrets: Secrets) -> Result<(), String> {
    secrets.lines = std::mem::take(&mut p.stripped);
    let key = if secrets.is_empty() {
        None
    } else {
        let key = hex(&rand::random::<[u8; 32]>());
        p.manifest.secrets = Some(seal(&secrets, &key)?);
        Some(key)
    };
    write_backup(path, std::slice::from_mut(&mut p), None)?;
    if let Some(key) = key {
        let kp = key_path(path);
        // a copy whose key couldn't be saved can't bring its passwords back: none is kept
        if let Err(e) = crate::sys::write_atomic(&kp, key.as_bytes()) {
            let _ = std::fs::remove_file(path);
            return Err(e.to_string());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&kp, std::fs::Permissions::from_mode(0o600));
        }
    }
    Ok(())
}

// ---- reading a backup -------------------------------------------------------------------

enum Backing {
    Zip(PathBuf),
    /// an old setup file from Settings: zip names -> bytes
    Legacy(HashMap<String, Vec<u8>>),
}

pub struct Opened {
    backing: Backing,
    /// the key saved next to a copy kept on this computer (`write_kept`)
    key: Option<String>,
    /// (where it is in the file, what it is)
    sources: Vec<(String, Manifest)>,
    /// the app's own preferences, when Export all took them
    prefs: Option<AppPrefs>,
}

/// Backups opened in the Import window, by token (the page never sends a file path).
static OPENED: Mutex<Option<HashMap<String, (u64, Arc<Opened>)>>> = Mutex::new(None);

fn manifest_from(v: Value) -> Result<Manifest, String> {
    if v["format"] != FORMAT {
        return Err(NOT_BACKUP.into());
    }
    if v["version"].as_u64().unwrap_or(0) > VERSION as u64 {
        return Err(crate::i18n::Msg::new("backup.backupMadeNewerLoner", "That backup was made by a newer Loner-Strike. Update the app to restore it.").en().into());
    }
    let m: Manifest = serde_json::from_value(v).map_err(|_| DAMAGED.to_string())?;
    if !["cstrike", "czero"].contains(&m.game.as_str()) || m.files.len() > 500_000 {
        return Err(DAMAGED.into());
    }
    Ok(m)
}

fn read_json(z: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<Value> {
    let f = z.by_name(name).ok()?;
    if f.size() > 50_000_000 {
        return None;
    }
    let mut s = String::new();
    f.take(50_000_000).read_to_string(&mut s).ok()?;
    serde_json::from_str(&s).ok()
}

/// An old setup file (Settings' Export before backups): the game's data folder files and
/// its mods, as a Light backup of the game without passwords.
fn open_legacy(v: &Value) -> Result<Opened, String> {
    let files = v["files"].as_object().ok_or(NOT_BACKUP)?;
    let mut items = Vec::new();
    let mut bytes = HashMap::new();
    for (k, body) in files.iter().take(500) {
        let (Some(rel), Some(body)) = (crate::prefs::safe_rel(k), body.as_str()) else { continue };
        let path = format!("{DATA}{}", rel.to_string_lossy().replace('\\', "/"));
        if safe_rel(&path).is_none() || body.len() as u64 > MAX_CONFIG {
            continue;
        }
        let b = latin1_bytes(body);
        items.push(Item { path: path.clone(), part: part_of(&path, false).into(), kind: "config".into(), size: b.len() as u64 });
        bytes.insert(format!("files/{path}"), b);
    }
    let game = if v["game"] == "czero" { "czero" } else { "cstrike" };
    let m = Manifest {
        format: FORMAT.into(),
        version: VERSION,
        source: "game".into(),
        content: "light".into(),
        game: game.into(),
        name: format!("Your game ({})", game_title(game)),
        old_id: format!("local:{game}"),
        parts: clean_parts(&[]),
        components: v["components"].as_array().into_iter().flatten().filter_map(|c| c.as_str().map(String::from)).collect(),
        bytes: items.iter().map(|i| i.size).sum(),
        files: items,
        ..Default::default()
    };
    Ok(Opened { backing: Backing::Legacy(bytes), key: None, sources: vec![(String::new(), m)], prefs: None })
}

pub fn open_backup(path: &Path) -> Result<Opened, String> {
    let mut head = [0u8; 2];
    let mut f = std::fs::File::open(path).map_err(|e| crate::i18n::Msg::new("backup.couldntOpenWhy", "Couldn't open it ({{reason}}).").arg("reason", &e).en())?;
    let _ = f.read(&mut head);
    if head != *b"PK" {
        if f.metadata().map(|m| m.len() > 20_000_000).unwrap_or(true) {
            return Err(NOT_BACKUP.into());
        }
        let v: Value = serde_json::from_str(&std::fs::read_to_string(path).map_err(|_| NOT_BACKUP.to_string())?).map_err(|_| NOT_BACKUP.to_string())?;
        if v["format"] == LEGACY {
            return open_legacy(&v);
        }
        return Err(NOT_BACKUP.into());
    }
    let mut z = zip::ZipArchive::new(std::fs::File::open(path).map_err(|e| e.to_string())?).map_err(|_| NOT_BACKUP.to_string())?;
    let mut sources = Vec::new();
    if let Some(v) = read_json(&mut z, "manifest.json") {
        sources.push((String::new(), manifest_from(v)?));
    } else if let Some(top) = read_json(&mut z, "backups.json").filter(|t| t["format"] == MANY) {
        if top["version"].as_u64().unwrap_or(0) > VERSION as u64 {
            return Err(crate::i18n::Msg::new("backup.backupMadeNewerLoner", "That backup was made by a newer Loner-Strike. Update the app to restore it.").en().into());
        }
        for i in 0..top["count"].as_u64().unwrap_or(0).min(200) {
            let prefix = format!("sources/{i}/");
            if let Some(v) = read_json(&mut z, &format!("{prefix}manifest.json")) {
                sources.push((prefix, manifest_from(v)?));
            }
        }
    }
    if sources.is_empty() {
        return Err(NOT_BACKUP.into());
    }
    // only a key that's no more than a key
    let key = std::fs::read_to_string(key_path(path)).ok().map(|k| k.trim().to_string()).filter(|k| k.len() == 64 && k.chars().all(|c| c.is_ascii_hexdigit()));
    let prefs = read_json(&mut z, PREFS_FILE).and_then(|v| serde_json::from_value(v).ok());
    Ok(Opened { backing: Backing::Zip(path.to_path_buf()), key, sources, prefs })
}

/// Reads files out of an opened backup (the zip opened once for a whole restore).
enum Reader<'a> {
    Zip(zip::ZipArchive<std::fs::File>),
    Legacy(&'a HashMap<String, Vec<u8>>),
}

impl Opened {
    /// The backup file, unless it's an old setup file read into memory.
    fn path(&self) -> Option<&Path> {
        match &self.backing {
            Backing::Zip(p) => Some(p),
            Backing::Legacy(_) => None,
        }
    }

    fn reader(&self) -> Result<Reader<'_>, String> {
        Ok(match &self.backing {
            Backing::Zip(p) => Reader::Zip(zip::ZipArchive::new(std::fs::File::open(p).map_err(|e| crate::i18n::Msg::new("backup.couldntOpenBackupStill", "Couldn't open the backup ({{reason}}). Is it still there?").arg("reason", &e).en())?).map_err(|_| DAMAGED.to_string())?),
            Backing::Legacy(m) => Reader::Legacy(m),
        })
    }
}

/// Writes what `src` gives to `dest`, next to it first, then in place. It must be exactly
/// `size` bytes (what the backup's list says), or nothing is written.
fn write_stream(src: &mut dyn Read, dest: &Path, size: u64) -> Result<u64, String> {
    let name = dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if size > MAX_FILE {
        return Err(DAMAGED.into());
    }
    if let Some(d) = dest.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("backup.couldntMake", "Couldn't make {{path}} ({{reason}}).").arg("path", &d.display()).arg("reason", &e).en())?;
    }
    let tmp = dest.with_file_name(format!("{name}.lsrestore"));
    // one byte more than it should be tells a longer file from the right one
    let mut limited = Read::take(src, size + 1);
    let n = std::fs::File::create(&tmp)
        .and_then(|mut out| {
            let n = std::io::copy(&mut limited, &mut out)?;
            out.flush()?;
            Ok(n)
        })
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("Couldn't write {name} ({e}).")
        })?;
    if n != size {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{name} in the backup isn't the size the backup says it is. {DAMAGED}"));
    }
    crate::sys::rename_over(&tmp, dest).map_err(|e| crate::i18n::Msg::new("backup.couldntWriteIfTheServer", "Couldn't write {{name}} ({{reason}}). If the server or game is running, stop it and try again.").arg("name", &name).arg("reason", &e).en())?;
    Ok(n)
}

impl Reader<'_> {
    fn copy(&mut self, name: &str, dest: &Path, size: u64) -> Result<u64, String> {
        match self {
            Reader::Zip(z) => {
                let mut f = z.by_name(name).map_err(|_| crate::i18n::Msg::new("backup.theBackupIsMissing", "The backup is missing {{name}}.").arg("name", &name).en())?;
                write_stream(&mut f, dest, size)
            }
            Reader::Legacy(m) => write_stream(&mut m.get(name).ok_or_else(|| crate::i18n::Msg::new("backup.theBackupIsMissing", "The backup is missing {{name}}.").arg("name", &name).en())?.as_slice(), dest, size),
        }
    }

    fn bytes(&mut self, name: &str) -> Option<Vec<u8>> {
        self.bytes_up_to(name, MAX_CONFIG)
    }

    fn bytes_up_to(&mut self, name: &str, max: u64) -> Option<Vec<u8>> {
        match self {
            Reader::Zip(z) => {
                let f = z.by_name(name).ok()?;
                let mut out = Vec::new();
                f.take(max).read_to_end(&mut out).ok()?;
                Some(out)
            }
            Reader::Legacy(m) => m.get(name).cloned(),
        }
    }
}

// ---- restoring ---------------------------------------------------------------------------

enum Target {
    /// a new server on this computer
    NewLocal(Entry),
    /// a new server on a Linux machine the app already uses
    NewRemote(Entry),
    /// over a server that's there (its settings, mods and files replaced)
    Server(Entry),
    /// this computer's own game
    Game(Install),
}

struct Restore {
    st: Shared,
    /// restore the player's own compiled plugins (code) too
    plugin_code: bool,
    /// bring mods from an older version in an Everything included backup up to this one
    update_mods: bool,
    opened: Arc<Opened>,
    prefix: String,
    m: Manifest,
    parts: Vec<String>,
    secrets: Option<Secrets>,
    target: Target,
    res: PathBuf,
    /// worth knowing before it started (shown with the rest at the end)
    notes: Vec<String>,
    /// the panel's own game, for a restore onto it
    local: Option<Arc<Game>>,
}

/// The machines servers are on: ("user@host:port", how to reach it).
fn machines() -> Vec<(String, crate::remote::RemoteInfo)> {
    let mut out: Vec<(String, crate::remote::RemoteInfo)> = Vec::new();
    for r in servers::load().into_iter().filter_map(|e| e.remote) {
        let label = format!("{}@{}:{}", r.user, r.host, r.ssh_port);
        if !out.iter().any(|(l, _)| *l == label) {
            out.push((label, r));
        }
    }
    out
}

/// HLTV and the website status, checked again where the server now is (ports, another
/// server's address); what doesn't fit is turned off and said why.
fn check_extras(e: &mut Entry, all: &[Entry], notes: &mut Vec<String>) {
    if e.hltv.enabled {
        match crate::hltv::validate(e.hltv.clone(), e, all) {
            Ok(s) => e.hltv = s,
            Err(why) => {
                e.hltv.enabled = false;
                notes.push(crate::i18n::Msg::new("backup.hltvTurnedOff", "HLTV was turned off: {{text}}").arg("text", &why).en());
            }
        }
    }
    if e.remote.is_none() {
        e.web_status = Default::default();
    } else if !e.web_status.is_unset() {
        match crate::webstatus::validate(e.web_status.clone(), e, all) {
            Ok(s) => e.web_status = s,
            Err(why) => {
                e.web_status.enabled = false;
                notes.push(crate::i18n::Msg::new("backup.webStatusTurnedOff", "Website, downloads & Discord was turned off: {{text}}").arg("text", &why).en());
            }
        }
    }
}

/// A new server for a restore: fresh id, folder and port, with the backup's choices.
fn new_entry(st: &Shared, m: &Manifest, saved: Option<&Saved>, name: &str, remote: Option<crate::remote::RemoteInfo>, notes: &mut Vec<String>) -> Result<Entry, String> {
    let client = servers::client(st).ok_or_else(|| crate::i18n::Msg::new("backup.setUpGameComputer", "Set up the game on this computer first: servers are made from it, and their plugins are built with it.").en())?;
    if client.kind == "crossover" && !Path::new(servers::CROSSOVER_WINE).is_file() {
        return Err(crate::i18n::Msg::new("backup.crossoverIsntInstalledInApplications", "CrossOver isn't installed in Applications. It's needed to run and build servers on a Mac.").en().into());
    }
    let root = servers::root_for(&client)?;
    let list = servers::load();
    let id = servers::slug_in(name, &list, &root);
    let port = match &remote {
        Some(r) => servers::REMOTE_PORTS
            .clone()
            .find(|p| !list.iter().any(|o| o.remote.as_ref().is_some_and(|x| x.host == r.host) && o.port == *p))
            .ok_or_else(|| crate::i18n::Msg::new("backup.machinePortsFull", "{{host}} already has a server on every port it can use (27015 to 27019). Delete one there first.").arg("host", &r.host).en())?,
        None => servers::free_port(&list),
    };
    let mut e = Entry {
        id: id.clone(),
        name: name.to_string(),
        game: m.game.clone(),
        port,
        dir: root.join(&id),
        kind: client.kind.clone(),
        bottle: client.bottle.clone(),
        visibility: servers::default_visibility(),
        map: servers::default_map(),
        maxplayers: servers::default_slots(),
        ready: false,
        imported: false,
        hltv: Default::default(),
        // (voice stays off: the add-on may not be installed on this computer)
        voice: Default::default(),
        // (and the chat model: it downloads on the machine when it's turned on)
        chatty: Default::default(), botvoice: Default::default(),
        restart: None,
        remote: remote.clone(),
        setup_with: None,
        listen_ip: String::new(),
        extra_args: String::new(), tick_rate: None,
        bots_when_empty: None,
        ls_listed: false,
        public_address: None,
        web_status: Default::default(),
        pending_restart: Default::default(),
        service_stale: false,
        keep_running: None,
        notify_joins: None,
        notify_helpers: None, auto_update: None, own_copies: false, extra_folders: vec![], extra_folders_checked: false, suggested_folders: vec![], blocked_links: vec![], service_problem: String::new(),
    };
    if let Some(s) = saved {
        s.apply(&mut e, notes);
        e.name = name.to_string();
    }
    // so Try again and Rebuild from scratch know what to put on it
    if remote.is_some() {
        e.setup_with = Some(servers::SetupWith { template: "fresh".into(), components: m.components.clone(), password: String::new() });
    }
    check_extras(&mut e, &list, notes);
    Ok(e)
}

/// "1.2 GB"
fn gb(n: u64) -> String {
    if n >= 1_000_000_000 {
        format!("{:.1} GB", n as f64 / 1e9)
    } else {
        format!("{} MB", (n / 1_000_000).max(1))
    }
}

/// "a, b and c"
fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        _ => format!("{} and {}", items[..items.len() - 1].join(", "), items[items.len() - 1]),
    }
}

fn part_name(id: &str) -> &'static str {
    PARTS.iter().find(|(p, _)| *p == id).map(|(_, n)| *n).unwrap_or("Other")
}

impl Restore {
    fn game(&self) -> &str {
        &self.m.game
    }

    fn entry(&self) -> Option<&Entry> {
        match &self.target {
            Target::NewLocal(e) | Target::NewRemote(e) | Target::Server(e) => Some(e),
            Target::Game(_) => None,
        }
    }

    /// The server as the list has it now (settings may have changed since the start).
    fn entry_now(&self) -> Option<Entry> {
        self.entry().map(|e| servers::get(&e.id).unwrap_or_else(|| e.clone()))
    }

    fn is_new(&self) -> bool {
        matches!(self.target, Target::NewLocal(_) | Target::NewRemote(_))
    }

    fn wants(&self, part: &str) -> bool {
        self.parts.iter().any(|p| p == part)
    }

    fn full(&self) -> bool {
        self.m.content == "full"
    }

    fn install(&self) -> Install {
        match &self.target {
            Target::NewLocal(e) | Target::NewRemote(e) | Target::Server(e) => e.install(),
            Target::Game(i) => i.clone(),
        }
    }

    fn game_dir(&self) -> PathBuf {
        self.install().hl.join(self.game())
    }

    fn own_game(&self) -> Option<Arc<Game>> {
        let Target::Game(i) = &self.target else { return None };
        self.local.clone().filter(|g| g.hl == i.hl && g.name == self.m.game).or_else(|| Some(Arc::new(Game::new(&i.hl, &self.m.game))))
    }

    fn store(&self) -> Arc<crate::gamebanana::MapStore> {
        match (&self.target, self.own_game()) {
            (_, Some(g)) => g.store.clone(),
            _ => {
                let hl = self.install().hl;
                Arc::new(crate::gamebanana::MapStore::new_server(&hl, &hl.join(self.game()), &crate::sys::app_dir(), Arc::new(Mutex::new(None))))
            }
        }
    }

    fn steps(&self) -> (&'static str, Vec<setup::Step>) {
        let g = self.game().to_string();
        let s = |id: &str, label: String, w: f64| setup::server_step(&g, id, label, w);
        let mut v = Vec::new();
        match &self.target {
            Target::NewLocal(_) => {
                v.push(s("srv-steamcmd", crate::i18n::Msg::new("backup.step.steamcmd", "Getting SteamCMD (Valve's server downloader)").en(), 1.0));
                v.push(s("srv-download", crate::i18n::Msg::new("backup.step.download", "Downloading the server from Valve").en(), 8.0));
                v.push(s("srv-copy", crate::i18n::Msg::new("backup.step.folder", "Making the server's folder").en(), 1.0));
            }
            Target::NewRemote(e) => {
                let host = e.remote.as_ref().map(|r| r.host.clone()).unwrap_or_default();
                v.push(s("srv-machine", crate::i18n::Msg::new("backup.step.machine", "Setting up {{host}}: libraries, firewall, Valve's server").arg("host", &host).en(), 10.0));
            }
            _ => v.push(s("rs-safety", crate::i18n::Msg::new("backup.step.safety", "Saving a copy of its settings and your files, so you can undo").en(), 0.5)),
        }
        if self.full() && self.wants("mods") {
            v.push(s("rs-mods", crate::i18n::Msg::new("backup.step.mods", "Putting the mods back from the backup").en(), 2.0));
        } else {
            v.push(s("rs-mods", crate::i18n::Msg::new("backup.step.whichMods", "Working out which mods to put back").en(), 0.1));
        }
        v.push(s("rs-files", crate::i18n::Msg::new("backup.step.files", "Restoring settings and files").en(), 1.0));
        if self.entry().is_some_and(|e| e.remote.is_some()) {
            v.push(s("srv-upload", crate::i18n::Msg::new("backup.step.upload", "Uploading to the server (this can take a few minutes)").en(), 1.5));
        }
        if matches!(self.target, Target::NewRemote(_)) {
            v.push(s("srv-service", crate::i18n::Msg::new("backup.step.service", "Starting it as a service").en(), 0.3));
        }
        v.push(s("rs-done", crate::i18n::Msg::new("backup.step.done", "Finishing up").en(), 0.3));
        (if self.is_new() { "server" } else { "restore" }, v)
    }

    fn run(self, job: &Job) -> Result<(), String> {
        let g = self.game().to_string();
        let step = |id: &str| format!("{g}/{id}");
        for n in &self.notes {
            job.note(n);
        }
        // the backup is opened once, before anything is downloaded or changed, and kept open
        // to the end: one that's gone or damaged stops it here, and a copy being restored
        // can't be pruned away part way
        let mut reader = self.opened.reader()?;
        let mut kept = None;
        match &self.target {
            Target::NewLocal(e) => {
                let base = e.dir.parent().ok_or_else(|| crate::i18n::Msg::new("servers.isntServerFolderLoner", "That isn't a server folder Loner-Strike can use.").en())?.join(".base");
                job.run(&step("srv-steamcmd"), || servers::ensure_steamcmd(job))?;
                job.run(&step("srv-download"), || servers::download_hlds(job, &base, &g))?;
                job.run(&step("srv-copy"), || {
                    // the engine and this game's folder (Condition Zero uses CS 1.6's too)
                    let other = if g == "cstrike" { "czero" } else { "cstrike" };
                    let keep_other = g == "czero";
                    servers::copy_tree(&base, &e.dir, false, &|rel: &Path| {
                        let first = rel.components().next().map(|c| c.as_os_str().to_string_lossy().to_string()).unwrap_or_default();
                        first != "steamapps" && (keep_other || first != other)
                    })
                    .map(|_| ())
                })?;
            }
            Target::NewRemote(e) => {
                let r = e.remote.clone().ok_or(INTERNAL)?;
                job.run(&step("srv-machine"), || servers::machine_setup(job, &r, &e.id, &g))?;
                // this computer's copy starts with the game's own liblist.gam from the machine
                let gdir = e.dir.join(&g);
                std::fs::create_dir_all(&gdir).map_err(|err| err.to_string())?;
                let liblist = crate::remote::read_file(&r, &format!("{}/{g}/liblist.gam", crate::remote::server_dir(&e.id)))?;
                std::fs::write(gdir.join("liblist.gam"), liblist).map_err(|err| err.to_string())?;
            }
            _ => {
                let (saved, local_only) = job.run(&step("rs-safety"), || self.save_first())?;
                job.note(&crate::i18n::Msg::new("backup.copyBeforeUndoRestore", "A copy of what was there before is in {{saved}}. To undo, restore that file (Settings, Backup & restore; its passwords come back too).").arg("saved", &saved.display()).en());
                if local_only {
                    job.note(&crate::i18n::Msg::new("backup.safetyCopyLocal", "The server's machine couldn't be reached, so that copy has this computer's copy of its settings, which may be a little behind the machine's.").en());
                }
                kept = Some(saved);
            }
        }
        let gdir = self.game_dir();
        let plan = job.run(&step("rs-mods"), || self.mods(job, &gdir, &mut reader))?;
        if let Some(plan) = plan {
            job.insert_before(&step("rs-files"), plan.step_list());
            setup::install_into(job, &plan, &self.res, Some(self.store()))?;
        }
        let owned = job.run(&step("rs-files"), || self.files(job, &gdir, &mut reader))?;
        if let Some(e) = self.entry_now().filter(|e| e.remote.is_some()) {
            let r = e.remote.clone().ok_or(INTERNAL)?;
            job.run(&step("srv-upload"), || {
                let n = if self.is_new() { servers::upload(&e)? } else { servers::sync(&e, false)?.0 as u64 };
                // (put back: the soundboard the machine had may not be what it has now, STAB L4)
                crate::botvoice::micspam::forget_sent(&e.id);
                // what the machine keeps itself (bans, admins, mutes) goes straight there:
                // the background sync never sends those
                for key in &owned {
                    let bytes = std::fs::read(gdir.join(key)).map_err(|err| crate::i18n::Msg::new("backup.couldntRead", "Couldn't read {{key}} ({{reason}}).").arg("key", &key).arg("reason", &err).en())?;
                    crate::remote::write_in(&r, &format!("{}/{}/{key}", crate::remote::server_dir(&e.id), e.game), &bytes)?;
                }
                job.detail(&format!("{} files uploaded", n + owned.len() as u64));
                Ok(())
            })?;
            if matches!(self.target, Target::NewRemote(_)) {
                job.run(&step("srv-service"), || {
                    let mut failed = String::new();
                    let code = crate::remote::exec_script(&r, &e.id, &crate::remote::service_sh(&e.id, &e.game, &servers::launch_args(&e), &e.connect()), |line| {
                        if !line.starts_with("@@") && !line.trim().is_empty() {
                            failed = line.trim().to_string();
                        }
                    })?;
                    if code != 0 {
                        return Err(crate::i18n::Msg::new("backup.couldntSetUpTheService", "Couldn't set up the service ({{reason}}).").arg("reason", &failed).en());
                    }
                    if let Some(now) = servers::get(&e.id) {
                        servers::check_own_copies(&now)?;
                    }
                    crate::remote::systemctl(&r, &e.id, "start")
                })?;
            }
        }
        job.run(&step("rs-done"), || self.finish(job))?;
        // the older copies go once it's all done: never the one just made, nor the one
        // that was restored
        if let Some(kept) = kept {
            let mut keep = vec![kept.clone()];
            keep.extend(self.opened.path().map(Path::to_path_buf));
            prune_kept(&kept, &keep);
        }
        unfinished(self.entry().map(|e| e.id.as_str()).filter(|_| self.is_new()), false);
        Ok(())
    }

    /// Before anything changes on a server or game that's there: a Light backup of it in
    /// the app's folder (its passwords sealed with a key kept next to it). Returns where it
    /// is, and whether a server's machine couldn't be reached (this computer's copy used).
    fn save_first(&self) -> Result<(PathBuf, bool), String> {
        let g = self.game().to_string();
        let src = match &self.target {
            Target::Server(e) => Source { id: e.id.clone(), name: e.name.clone(), game: g.clone(), game_dir: e.dir.join(&g), entry: Some(servers::get(&e.id).unwrap_or_else(|| e.clone())) },
            Target::Game(i) => Source { id: format!("local:{g}"), name: format!("Your game ({})", game_title(&g)), game: g.clone(), game_dir: i.hl.join(&g), entry: None },
            _ => return Err(INTERNAL.into()),
        };
        let parts = clean_parts(&[]);
        let r = (|| -> Result<(PathBuf, bool), String> {
            // a machine that can't be reached: what this computer has of it
            let (p, local_only) = match plan(&self.st, &src, false, &parts, true) {
                Ok(p) => (p, false),
                Err(_) => (plan(&self.st, &src, false, &parts, false)?, src.entry.as_ref().is_some_and(|e| e.remote.is_some())),
            };
            let dir = crate::localdata::dir("backups");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let stem = format!("{}-before-restore-", src.id.replace(':', "-"));
            let path = dir.join(format!("{stem}{}.{EXT}", crate::sys::stamp()));
            let secrets = gather_secrets(&src);
            write_kept(&path, p, secrets)?;
            Ok((path, local_only))
        })();
        r.map_err(|why| crate::i18n::Msg::new("backup.couldntSaveCopyWhats", "Couldn't save a copy of what's there first, so nothing was changed: {{reason}}").arg("reason", &why).en())
    }

    /// The mods: Everything included puts back the files setup lists in the backup's
    /// install record (never program files: setup installs those from its own checked
    /// downloads) and merges that record into this one; Light, or a backup without them,
    /// installs the ones it lists that aren't there (a new server always gets Loner-Strike
    /// itself). Returns the install to run, if one is needed.
    fn mods(&self, job: &Job, gdir: &Path, reader: &mut Reader) -> Result<Option<setup::InstallPlan>, String> {
        let g = self.game().to_string();
        let catalog = setup::components::load_catalog(&self.res)?;
        let can = |id: &str| catalog.iter().any(|c| c["id"] == id && setup::components::installable(c) && setup::components::games_of(c).contains(&g));
        let want = self.wants("mods");
        if !want && !self.is_new() {
            job.detail("Left out");
            job.note(&crate::i18n::Msg::new("backup.modsLeftOut", "Mods were left out as you chose, so none were installed or changed.").en());
            return Ok(None);
        }
        if want {
            let unknown: Vec<String> = self.m.components.iter().filter(|c| !can(c)).cloned().collect();
            if !unknown.is_empty() {
                job.note(&crate::i18n::Msg::new("backup.notPutBackVersion", "Not put back, as this version of Loner-Strike can't install them: {{names}}.").arg("names", &unknown.join(", ")).en());
            }
        }
        let theirs = if want && self.full() { self.backup_record(reader)? } else { None };
        if let Some(theirs) = theirs {
            let mut rec = setup::record::Record::open(gdir);
            if rec.broken {
                return Err(crate::i18n::Msg::new("backup.lonerStrikesInstallRecordHere", "Loner-Strike's install record here is damaged, so the mods couldn't be put back.").en().into());
            }
            let Merged { missing, base, written: n, refused, failed } = self.merge_mods(job, &mut rec, &theirs, reader)?;
            if !failed.is_empty() {
                job.note(&crate::i18n::Msg::plural("backup.modFilesCouldntPut", "{{count}} mod file couldn't be put back, so setup installs its mod again: {{files}}.", "{{count}} mod files couldn't be put back, so setup installs their mods again: {{files}}.").count(failed.len()).arg("files", &failed.iter().take(5).cloned().collect::<Vec<_>>().join("; ")).en());
            }
            job.note(&crate::i18n::Msg::plural("backup.modFilesPutBack", "Put back {{count}} mod file from the backup, without downloading.", "Put back {{count}} mod files from the backup, without downloading.").count(n).en());
            if refused > 0 {
                job.note(&crate::i18n::Msg::plural("backup.modFilesBackupWerent", "{{count}} mod file in the backup wasn't used: program files, and anything setup's record doesn't list, only ever come from setup.", "{{count}} mod files in the backup weren't used: program files, and anything setup's record doesn't list, only ever come from setup.").count(refused).en());
            }
            let (mut redo, cant): (Vec<String>, Vec<String>) = missing.into_iter().partition(|c| can(c));
            if !cant.is_empty() {
                job.note(&crate::i18n::Msg::new("backup.notPutBackVersion", "Not put back, as this version of Loner-Strike can't install them: {{names}}.").arg("names", &cant.join(", ")).en());
            }
            // mods from an older version of Loner-Strike: this one's fixes and patches
            let older = setup::outdated(&self.res, &setup::record::Record::open(gdir));
            let mut base = base;
            if !older.is_empty() {
                let names: Vec<String> = older.iter().map(|c| if c == "core" { "Loner-Strike's own plugins".to_string() } else if c == "foundation" { "the bot brain (ReGameDLL)".to_string() } else { c.clone() }).collect();
                if self.update_mods {
                    job.note(&crate::i18n::Msg::new("backup.updatedVersionBackupOlder", "Updated to this version, as the backup had older ones: {{names}}.").arg("names", &(and_list(&names))).en());
                    // setup's own parts come with any install it runs
                    base |= older.iter().any(|c| c == "core" || c == "foundation");
                    for c in older.into_iter().filter(|c| c != "core" && c != "foundation" && can(c)) {
                        if !redo.contains(&c) {
                            redo.push(c);
                        }
                    }
                } else {
                    job.note(&crate::i18n::Msg::new("backup.olderVersionLonerStrike", "From an older version of Loner-Strike, left as they were: {{names}}. Update all on its page brings them up to date.").arg("names", &(and_list(&names))).en());
                }
            }
            if redo.is_empty() && !base {
                return Ok(None);
            }
            job.note(&if redo.is_empty() {
                crate::i18n::Msg::new("backup.setupInstallsLs", "Setup installs Loner-Strike from its own checked downloads (the program files a backup never brings).").en()
            } else {
                crate::i18n::Msg::new("backup.setupInstallsParts", "Setup installs {{names}} from its own checked downloads (the program files a backup never brings).").arg("names", &and_list(&redo)).en()
            });
            return setup::plan_install(self.install(), &[g.clone()], &redo, &self.res, true).map(Some);
        }
        let have = setup::record::Record::open(gdir).component_ids();
        let todo: Vec<String> = if want { self.m.components.iter().filter(|c| can(c) && !have.contains(c)).cloned().collect() } else { vec![] };
        if !self.is_new() && todo.is_empty() && have.iter().any(|c| c == "core") {
            job.detail(&crate::i18n::Msg::new("backup.everyModThere", "Every mod is already there").en());
            return Ok(None);
        }
        setup::plan_install(self.install(), &[g.clone()], &todo, &self.res, false).map(Some)
    }

    /// Setup's install record from an Everything included backup, if it has one.
    fn backup_record(&self, reader: &mut Reader) -> Result<Option<setup::record::Data>, String> {
        let Some(it) = self.m.files.iter().find(|i| i.kind == "mod" && i.path.eq_ignore_ascii_case(RECORD)) else { return Ok(None) };
        let bytes = reader.bytes_up_to(&zip_name(&self.prefix, it), 100_000_000).ok_or_else(|| crate::i18n::Msg::new("backup.backupMissing", "The backup is missing {{file}}.").arg("file", &RECORD).en())?;
        serde_json::from_slice(&bytes).map(Some).map_err(|_| crate::i18n::Msg::new("backup.installRecordBackupDamaged", "The install record in the backup is damaged, so the mods couldn't be put back.").en())
    }

    /// See `merge_mods`: the backup's mod files that may be restored, written through this
    /// game's record.
    fn merge_mods(&self, job: &Job, rec: &mut setup::record::Record, theirs: &setup::record::Data, reader: &mut Reader) -> Result<Merged, String> {
        let mods: Vec<&Item> = self.m.files.iter().filter(|i| i.kind == "mod").collect();
        let total = mods.len().max(1);
        let mut done = 0;
        merge_mods(rec, theirs, &mods, &mut |it, dest| {
            done += 1;
            job.fraction(done as f64 / total as f64);
            reader.copy(&zip_name(&self.prefix, it), dest, it.size).map(|_| ())
        })
    }

    /// Settings and files, the name and passwords, and what's written from them. Returns
    /// the files a server's machine keeps itself, to be sent straight there.
    fn files(&self, job: &Job, gdir: &Path, reader: &mut Reader) -> Result<Vec<String>, String> {
        let mut notes = Vec::new();
        let remote = self.entry().is_some_and(|e| e.remote.is_some());
        let items: Vec<&Item> = self.m.files.iter().filter(|i| i.kind != "mod" && self.wants(&i.part)).collect();
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let (mut odd, mut owned, mut compiled) = (0, Vec::new(), 0);
        let lines = self.secrets.as_ref().map(|s| &s.lines);
        // the player's own plugins: only names the backup lists as theirs, never one of
        // Loner-Strike's or a file setup installed here
        let mut mine: HashSet<String> = self
            .m
            .files
            .iter()
            .find(|i| i.path.eq_ignore_ascii_case(&format!("{DATA}my_plugins.json")))
            .and_then(|i| reader.bytes(&zip_name(&self.prefix, i)))
            .and_then(|b| serde_json::from_slice::<Vec<String>>(&b).ok())
            .unwrap_or_default()
            .into_iter()
            .map(|n| n.to_ascii_lowercase())
            .collect();
        // and their custom weapons' logic plugins, whose graphs were gone (creations.rs)
        let logic = self.m.files.iter().find(|i| i.kind == crate::creations::KIND && i.path == crate::creations::LOGIC && self.wants(crate::creations::PART));
        if let Some(b) = logic.and_then(|i| reader.bytes(&zip_name(&self.prefix, i))) {
            mine.extend(crate::creations::logic_lines(&crate::rcon::latin1(&b)).into_iter().map(|(plugin, _, _)| plugin));
        }
        // the files their plugin packs brought: only ones the backup's own list of packs has, and
        // which files packs had put here before (trusted afterwards, see pluginpack::trust_only)
        let packed = self
            .m
            .files
            .iter()
            .find(|i| i.path.eq_ignore_ascii_case(&format!("{DATA}{}", crate::pluginpack::LIST)))
            .and_then(|i| reader.bytes(&zip_name(&self.prefix, i)))
            .map(|b| crate::pluginpack::files_listed(&String::from_utf8_lossy(&b)))
            .unwrap_or_default();
        let list_path = gdir.join(DATA).join("my_plugins.json");
        let listed = |p: &Path| std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok());
        let had = listed(&list_path).unwrap_or_default();
        let mut brought: HashSet<String> = HashSet::new();
        let mut pack_files = crate::pluginpack::files_here(&gdir.join(DATA));
        let setups: HashSet<String> = setup::record::Record::open(gdir).data.files.keys().map(|k| k.replace('\\', "/").to_ascii_lowercase()).collect();
        let (mut failed, mut not_theirs) = (Vec::new(), 0);
        let (mut made, mut let_in): (Vec<&Item>, HashSet<String>) = (Vec::new(), HashSet::new());
        for (i, it) in items.iter().enumerate() {
            job.fraction(i as f64 / items.len().max(1) as f64);
            // the part worked out again from the path: what the backup claims doesn't count
            let Some((rel, part)) = checked(it).and_then(|p| Some((safe_rel(&it.path)?, p))) else {
                odd += 1;
                continue;
            };
            // the name and join password are written below: the backup's file has no password, and
            // would take the live one away
            if is_join_file(&it.path) {
                continue;
            }
            if own_plugin_path(&it.path.to_ascii_lowercase()) && !own_plugin_ok(&it.path, &mine, &setups) {
                not_theirs += 1;
                continue;
            }
            let low = it.path.to_ascii_lowercase();
            // made in the studios: together, below
            if it.kind == crate::creations::KIND {
                made.push(it);
                continue;
            }
            if it.kind == "pack" && (!packed.contains(&low) || setups.contains(&low)) {
                not_theirs += 1;
                continue;
            }
            // the player's own compiled plugins are code: only when they chose to
            if code(&it.path) && !self.plugin_code {
                compiled += 1;
                continue;
            }
            let dest = gdir.join(rel);
            let name = zip_name(&self.prefix, it);
            // map hints: only a file the bots' brain would read as ones
            if low.ends_with(".lsh") && !reader.bytes(&name).is_some_and(|b| crate::tools::hints::is_hints(&b)) {
                failed.push(format!("{} (it isn't a map hints file)", it.path));
                continue;
            }
            if low.ends_with(".lsp") && !reader.bytes(&name).is_some_and(|b| crate::tools::tactics::format::is_tactics(&b)) {
                failed.push(format!("{} (it isn't a tactics file)", it.path));
                continue;
            }
            let settings_file = (is_users_ini(&it.path) || it.path.to_ascii_lowercase().ends_with(".cfg")) && it.size <= MAX_CONFIG;
            let r = if !settings_file {
                reader.copy(&name, &dest, it.size).map(|_| ())
            } else {
                // a settings file: its passwords are put in in memory and it's written once
                let theirs = lines.and_then(|l| l.iter().find(|(k, _)| k.eq_ignore_ascii_case(&it.path))).map(|(_, v)| v.as_slice());
                match reader.bytes_up_to(&name, MAX_CONFIG + 1).filter(|b| b.len() as u64 == it.size) {
                    None => Err(format!("{} in the backup is missing, or isn't the size the backup says it is", it.path)),
                    Some(packed) => write_settings(&it.path, &dest, &packed, theirs),
                }
            };
            if let Err(why) = r {
                // one file that can't be restored doesn't stop the rest
                failed.push(format!("{} ({why})", it.path));
                continue;
            }
            if let Some(p) = low.strip_prefix("addons/amxmodx/plugins/").and_then(|p| p.strip_suffix(".amxx")) {
                let_in.insert(p.to_string());
            }
            if it.kind == "pack" || own_plugin_path(&low) {
                if own_plugin_path(&low) {
                    brought.insert(low.clone());
                }
                pack_files.insert(low);
            }
            if remote && servers::server_owned(&it.path) {
                owned.push(it.path.clone());
            }
            *counts.entry(part.to_string()).or_default() += 1;
        }
        if !made.is_empty() {
            let install = crate::tools::studio::compiler_install(&self.st, gdir).unwrap_or_else(|| self.install());
            let to = crate::creations::Place {
                gdir,
                dirs: &crate::creations::Dirs::here(),
                own_game: matches!(self.target, Target::Game(_)),
                builds_here: matches!(&self.target, Target::Game(i) if self.local.as_ref().is_some_and(|g| g.hl == i.hl && g.name == self.m.game && !g.dedicated)),
                setups: &setups,
                plugins: &let_in,
                build: &|g| {
                    job.detail(&crate::i18n::Msg::new("backup.buildingLogic", "Building {{weapon}}'s logic").arg("weapon", &g.mode.weapon).en());
                    crate::tools::studio::build_weapon_logic(&install, gdir, g)
                },
            };
            let d = restore_made(&to, &self.prefix, &made, reader);
            if d.restored > 0 {
                *counts.entry(crate::creations::PART.to_string()).or_default() += d.restored;
            }
            odd += d.refused;
            failed.extend(d.failed);
            notes.extend(d.notes);
            job.to_build(d.to_build);
        }
        if !failed.is_empty() {
            let shown: Vec<String> = failed.iter().take(5).cloned().collect();
            notes.push(if failed.len() > 5 {
                crate::i18n::Msg::plural("backup.filesNotRestoredMore", "{{count}} file couldn't be restored: {{files}}; and more.", "{{count}} files couldn't be restored: {{files}}; and more.").count(failed.len()).arg("files", &shown.join("; ")).en()
            } else {
                crate::i18n::Msg::plural("backup.filesNotRestored", "{{count}} file couldn't be restored: {{files}}.", "{{count}} files couldn't be restored: {{files}}.").count(failed.len()).arg("files", &shown.join("; ")).en()
            });
        }
        if not_theirs > 0 {
            notes.push(crate::i18n::Msg::plural("backup.pluginFilesBackupWerent", "{{count}} plugin file in the backup wasn't restored: the backup doesn't list it as your own, or it's Loner-Strike's.", "{{count}} plugin files in the backup weren't restored: the backup doesn't list them as your own, or they're Loner-Strike's.").count(not_theirs).en());
        }
        if compiled > 0 {
            notes.push(crate::i18n::Msg::plural("backup.compiledPluginsBackupWerent", "{{count}} compiled plugin from the backup wasn't restored, as you chose. Their source (.sma) is back if it was in the backup: build them again on the Mods page.", "{{count}} compiled plugins from the backup weren't restored, as you chose. Their source (.sma) is back if it was in the backup: build them again on the Mods page.").count(compiled).en());
        }
        // the files are in: a server that's there takes the backup's choices (applied to it
        // as it is now, so an edit made meanwhile stays)
        if let (Target::Server(e), Some(s)) = (&self.target, self.m.server.as_ref().filter(|_| self.wants("settings"))) {
            servers::edit(|l| {
                let all = l.clone();
                if let Some(x) = l.iter_mut().find(|x| x.id == e.id) {
                    s.apply(x, &mut notes);
                    check_extras(x, &all, &mut notes);
                }
            })?;
        } else if self.wants("settings") && self.m.server.is_none() && self.entry().is_some() {
            notes.push(crate::i18n::Msg::new("backup.gameBackupToServer", "The backup is of a game, so the server keeps its own name, slots and start options.").en());
        } else if self.wants("settings") && self.m.server.is_some() && self.entry().is_none() {
            notes.push(crate::i18n::Msg::new("backup.serverBackupToGame", "The server's own settings (name, slots, start options, HLTV, website status) don't apply to your game, so they were left out.").en());
        }
        let entry = self.entry_now();
        let backup_name = self
            .m
            .files
            .iter()
            .find(|i| is_join_file(&i.path) && self.wants(&i.part))
            .and_then(|i| reader.bytes(&zip_name(&self.prefix, i)))
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .map(|v| text(&v["name"]))
            .filter(|n| !n.trim().is_empty());
        let secrets = self.secrets.as_ref();
        let join_pw = secrets.map(|s| s.join_password.clone()).filter(|p| !p.is_empty() && crate::sharing::password_ok(p));
        let data = gdir.join(DATA);
        std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
        match &entry {
            Some(e) => {
                // the name and join password (friends.ini and friends.cfg, as Server settings writes them):
                // the one here stays unless the backup's passwords are being restored
                let pw = join_pw.clone().unwrap_or_else(|| servers::join_password(e));
                servers::write_join(&data, &e.name, &pw, servers::bots_when_empty(e), e.ls_listed)?;
                for f in ["banned.cfg", "listip.cfg"] {
                    if !gdir.join(f).exists() {
                        let _ = std::fs::write(gdir.join(f), "");
                    }
                }
                if let Some(s) = secrets {
                    if !s.rcon.is_empty() && s.rcon.len() <= 64 && s.rcon.chars().all(|c| c.is_ascii_graphic() && c != '"') {
                        crate::sys::write_secret(&data.join(crate::gamesecrets::PANEL_RCON), format!("{}\n", s.rcon).as_bytes()).map_err(|err| err.to_string())?;
                        let _ = std::fs::remove_file(data.join("panel_rcon.txt"));
                    }
                    for (kind, url) in &s.discord {
                        if let (true, Ok(url)) = (crate::webstatus::HOOKS.contains(&kind.as_str()), crate::webstatus::clean_hook(url)) {
                            crate::webstatus::save_hook(kind, &e.id, Some(&url))?;
                        }
                    }
                    if let Ok(t) = crate::webstatus::clean_token(&s.tunnel_token) {
                        crate::webstatus::save_token(&e.id, &t)?;
                    }
                    if !s.hltv_password.is_empty() && s.hltv_password.len() <= 32 && s.hltv_password.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) {
                        servers::edit(|l| l.iter_mut().filter(|x| x.id == e.id).for_each(|x| x.hltv.password = s.hltv_password.clone()))?;
                    }
                }
                // the panel's console password, which the plugin reads on the machine
                if remote {
                    crate::gamesecrets::ensure_panel_password(&data)?;
                }
            }
            None => {
                if let Some(g) = self.own_game().filter(|_| backup_name.is_some() || join_pw.is_some()) {
                    let now: Value = crate::servers::friends(&data).unwrap_or(Value::Null);
                    let name = backup_name.clone().unwrap_or_else(|| text(&now["name"]));
                    // (no join password in the backup: the game keeps its own, never "" from a file that couldn't be read)
                    if let Err(why) = g.sharing.set_server(&g.rcon, &g.data, &name, join_pw.as_deref()) {
                        notes.push(crate::i18n::Msg::new("backup.nameJoinPasswordNotSet", "The name and join password weren't set: {{text}}").arg("text", &why).en());
                    }
                }
                if let Some(s) = secrets {
                    if !s.rcon.is_empty() {
                        notes.push(crate::i18n::Msg::new("backup.gameKeepsRcon", "Your game keeps its own console password (the app and the game share it).").en());
                    }
                    if !s.discord.is_empty() || !s.tunnel_token.is_empty() || !s.hltv_password.is_empty() {
                        notes.push(crate::i18n::Msg::new("backup.serverSecretsLeftOut", "Discord webhooks, the tunnel token and the HLTV password are for servers, so they were left out.").en());
                    }
                }
            }
        }
        if counts.contains_key("plugins") {
            crate::pluginpack::trust_only(&data, &pack_files)?;
            // and the backup's list of the player's own plugins, whose Remove deletes them
            if let Some(names) = listed(&list_path) {
                let here = |n: &str| gdir.join("addons/amxmodx/plugins").join(format!("{n}.amxx")).is_file();
                let own = trusted_plugins(&names, &had, &brought, &here);
                if own != names {
                    crate::sys::write_atomic(&list_path, &serde_json::to_vec(&own).unwrap_or_default()).map_err(|e| e.to_string())?;
                }
            }
        }
        // your own plugins load in every mode again (their block in plugins.ini)
        if counts.contains_key("plugins") {
            // only plain names whose compiled plugin is here (it may have been left out)
            let names: Vec<String> = std::fs::read_to_string(data.join("my_plugins.json"))
                .ok()
                .and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok())
                .unwrap_or_default()
                .into_iter()
                .filter(|n| !n.is_empty() && n.len() <= 64 && n.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c)) && !n.starts_with('.'))
                .filter(|n| gdir.join("addons/amxmodx/plugins").join(format!("{n}.amxx")).is_file())
                .collect();
            let ini = gdir.join("addons/amxmodx/configs/plugins.ini");
            if ini.parent().is_some_and(|d| d.is_dir()) {
                let old = crate::sys::read_latin1(&ini).unwrap_or_default();
                crate::sys::write_atomic(&ini, &latin1_bytes(&crate::plugins::rewrite_ini(&old, &names))).map_err(|e| crate::i18n::Msg::new("backup.couldntUpdatePluginsIni", "Couldn't update plugins.ini ({{reason}}).").arg("reason", &e).en())?;
            }
        }
        // the server's skins and player models: the plugin's list written again
        if entry.is_some() && data.join("content.json").is_file() {
            let items = crate::servercontent::load(gdir);
            let _ = crate::servercontent::save(gdir, &items);
        }
        if self.full() && self.wants("content") {
            self.restore_records(gdir, entry.as_ref());
        }
        let done: Vec<String> = counts.iter().map(|(p, n)| crate::i18n::Msg::plural("backup.files", "{{part}} ({{count}} file)", "{{part}} ({{count}} files)").count(*n).arg("part", &part_name(p)).en()).collect();
        if !done.is_empty() {
            job.note(&crate::i18n::Msg::new("backup.restored", "Restored: {{done}}.").arg("done", &(and_list(&done))).en());
        }
        if odd > 0 {
            job.note(&crate::i18n::Msg::plural("backup.filesBackupCouldntUsed", "{{count}} file in the backup couldn't be used safely, so it was left out.", "{{count}} files in the backup couldn't be used safely, so they were left out.").count(odd).en());
        }
        let skipped: Vec<String> = PARTS.iter().filter(|(p, _)| self.m.parts.iter().any(|x| x == p) && !self.wants(p)).map(|(_, n)| n.to_string()).collect();
        if !skipped.is_empty() {
            job.note(&crate::i18n::Msg::new("backup.leftOutAsYouChose", "Left out as you chose: {{skipped}}.").arg("skipped", &(and_list(&skipped))).en());
        }
        for n in notes {
            job.note(&n);
        }
        Ok(owned)
    }

    /// Everything included: the records of what was downloaded, so the Maps and Get more
    /// pages list them and Remove still takes them away. Each file a record names is
    /// checked like any path from a backup; records naming anything else are dropped.
    fn restore_records(&self, gdir: &Path, entry: Option<&Entry>) {
        let app = crate::sys::app_dir();
        // only downloads' own kinds of files: a record can't claim server.cfg or a plugin
        // (Remove on it would delete that later)
        let path_ok = |p: &str| safe_rel(p).is_some() && !code(p) && !never_restored(p) && servers::content_filter(Path::new(p));
        let paths_ok = |files: &Value, key: Option<&str>| files.as_array().into_iter().flatten().all(|f| path_ok(key.map_or(f.as_str(), |k| f[k].as_str()).unwrap_or("")));
        if let Some(Value::Object(rec)) = &self.m.map_record {
            let path = match entry {
                Some(e) => Some(e.dir.join(".installed_maps.json")),
                None if self.game() == "cstrike" => Some(app.join("installed_maps.json")),
                None => None,
            };
            if let Some(path) = path {
                let mut now = crate::sys::read_json_map(&path);
                for (k, r) in rec.iter().filter(|(_, r)| paths_ok(&r["files"], None)) {
                    now.insert(k.clone(), r.clone());
                }
                let _ = crate::sys::write_atomic(&path, serde_json::to_string_pretty(&now).unwrap_or_default().as_bytes());
            }
        }
        if let Some(Value::Object(recs)) = &self.m.content_records {
            let store = crate::content::Records::new(&app);
            let mut all = store.load();
            let tag = crate::sounds::folder_tag(gdir);
            let mut seq = all.values().filter_map(|r| r["seq"].as_i64()).max().unwrap_or(0);
            for (k, r) in recs.iter().filter(|(_, r)| paths_ok(&r["files"], Some("path"))) {
                let id = crate::content::key_id(k);
                let kind = k.split(':').next().unwrap_or("");
                if id == 0 || !["Mod", "Sound", "Spray"].contains(&kind) {
                    continue;
                }
                let mut r = r.clone();
                seq += 1;
                r["game"] = json!(gdir.to_string_lossy());
                r["seq"] = json!(seq);
                // what they replaced here wasn't kept by this computer: Remove just takes them away
                if let Some(files) = r["files"].as_array_mut() {
                    for f in files {
                        f["backup"] = Value::Null;
                    }
                }
                all.insert(format!("{kind}:{id}:{tag}"), r);
            }
            let _ = store.save(&all);
        }
        if let Some(g) = self.own_game() {
            *g.maps_cache.lock().unwrap() = None;
        }
    }

    /// The server is ready: admins written out, shared lists, what runs on its machine,
    /// and the downloads queued.
    fn finish(&self, job: &Job) -> Result<(), String> {
        if let Some(e) = self.entry().filter(|_| self.is_new()) {
            servers::edit(|l| l.iter_mut().filter(|x| x.id == e.id).for_each(|x| x.ready = true))?;
        }
        let game = match self.entry() {
            Some(e) => {
                // its cached connection has the old console password
                servers::forget(&e.id);
                servers::game_for(&e.id, || None)
            }
            None => self.own_game(),
        };
        // admins and VIP perks take effect (users.ini and vip.cfg are written from admins.json)
        if let Some(g) = &game {
            crate::admins::sync(g);
        }
        if !self.m.shared_lists.is_empty() && (self.m.computer.is_empty() || self.m.computer != this_computer()) {
            job.note(&crate::i18n::Msg::new("backup.sharedListsOtherComputer", "It shared some lists (admins, bans...) with other servers on the computer it was backed up on. Set up sharing again in Admins if you want.").en());
        } else if !self.m.shared_lists.is_empty() {
            let member = self.entry().map(|e| e.id.clone()).unwrap_or_else(|| format!("local:{}", self.game()));
            let r = crate::lists::rejoin(&self.m.old_id, &member, &self.m.shared_lists);
            if r.not_current {
                job.note(&crate::i18n::Msg::new("backup.itSharedSomeListsAdmins", "It shared some lists (admins, bans...) with other servers. {{game}} isn't the game the app is using now, so it wasn't added back: switch to it and set that up again in Admins if you want.").arg("game", &(setup::game_name(self.game()))).en());
            } else if !r.skipped.is_empty() {
                job.note(&crate::i18n::Msg::new("backup.sharedListsNotHere", "It shared some lists (admins, bans...) with other servers, but not with any here, so it keeps its own. Set up sharing again in Admins if you want.").en());
            }
        }
        if let Some(e) = self.entry_now().filter(|e| e.remote.is_some()) {
            if !self.is_new() {
                if let Err(why) = servers::write_service(&e) {
                    job.note(&why);
                }
            }
            let mut e = e;
            if e.web_status.enabled && e.web_status.own_tunnel && e.web_status.mode == "tunnel" && crate::webstatus::read_token(&e.id).is_none() {
                e.web_status.enabled = false;
                servers::edit(|l| l.iter_mut().filter(|x| x.id == e.id).for_each(|x| x.web_status.enabled = false))?;
                job.note(&crate::i18n::Msg::new("backup.webStatusNoToken", "Website, downloads & Discord was turned off: its tunnel token wasn't restored. Paste it in Website, downloads & Discord to turn it on again.").en());
            }
            if e.hltv.enabled {
                if let Err(why) = crate::hltv::remote_apply(&e, true) {
                    job.note(&crate::i18n::Msg::new("backup.hltvIsntSetMachine", "HLTV isn't set up on the machine yet: {{reason}}").arg("reason", &why).en());
                }
            }
            if e.web_status.enabled {
                if let Err(why) = crate::webstatus::apply(&e, true) {
                    job.note(&crate::i18n::Msg::new("backup.websiteDownloadsDiscordIsntSet", "Website, downloads & Discord isn't set up on the machine yet: {{reason}}").arg("reason", &why).en());
                }
            }
        }
        if self.wants("content") && !self.m.maps.is_empty() {
            match &game {
                Some(g) => queue_downloads(job, g, &self.m.maps),
                None => job.note(&crate::i18n::Msg::new("backup.mapsNotQueued", "The maps and downloads couldn't be queued. Get them again in Maps and Get maps & more.").en()),
            }
        }
        Ok(())
    }
}

/// Restores what was made in the studios (creations.rs), from the backup open in `reader`.
fn restore_made(to: &crate::creations::Place, prefix: &str, items: &[&Item], reader: &mut Reader) -> crate::creations::Done {
    let paths: Vec<&str> = items.iter().map(|i| i.path.as_str()).collect();
    crate::creations::restore(to, &paths, &mut |path, dest| {
        let it = items.iter().find(|i| i.path == path).ok_or(DAMAGED)?;
        let name = zip_name(prefix, it);
        match dest {
            Some(dest) => reader.copy(&name, dest, it.size).map(|_| Vec::new()),
            None => reader.bytes_up_to(&name, crate::creations::MAX_BYTES + 1).filter(|b| b.len() as u64 == it.size).ok_or_else(|| DAMAGED.to_string()),
        }
    })
}

/// An Everything included restore's mod files: those that may be restored (`checked`, and
/// listed in the backup's own install record `theirs`) are written (`write`) through this
/// game's record `rec`, which backs up a file that's here and isn't setup's before it's
/// replaced, as setup does. The backup's record is merged in, never copied over: components
/// whose files are now all here are added, everything already here stays, and the rest are
/// returned for setup to install. Returns (components to install, whether Loner-Strike
/// itself is incomplete, files written, files refused).
fn merge_mods(rec: &mut setup::record::Record, theirs: &setup::record::Data, mods: &[&Item], write: &mut dyn FnMut(&Item, &Path) -> Result<(), String>) -> Result<Merged, String> {
    let gdir = rec.game.clone();
    let listed: HashMap<String, (&String, &setup::record::FileInfo)> = theirs.files.iter().map(|(k, v)| (k.replace('\\', "/").to_ascii_lowercase(), (k, v))).collect();
    // a file this record already has keeps its spelling here (no second entry for it)
    let ours: HashMap<String, String> = rec.data.files.keys().map(|k| (k.replace('\\', "/").to_ascii_lowercase(), k.clone())).collect();
    let (mut n, mut refused, mut failed) = (0, 0, Vec::new());
    for it in mods.iter().filter(|i| !i.path.eq_ignore_ascii_case(RECORD)) {
        let found = listed.get(&it.path.to_ascii_lowercase()).filter(|(k, _)| safe_rel(k).is_some());
        let (Some("mods"), Some((key, info))) = (checked(it), found) else {
            refused += 1;
            continue;
        };
        let key: &String = ours.get(&key.replace('\\', "/").to_ascii_lowercase()).unwrap_or(key);
        let had = rec.data.files.get(key.as_str()).cloned();
        let mut dest = Ok(None);
        for o in info.owners().iter().filter(|o| !o.is_empty()) {
            rec.begin(o);
            dest = rec.prepare(key).map(Some);
            if dest.is_err() {
                break;
            }
        }
        // one file that can't be written doesn't stop the rest: its component is left for
        // setup to install, and the record says what it did before
        match dest.and_then(|d| d.ok_or_else(|| "no owner".to_string()).and_then(|d| write(it, &d))) {
            Ok(()) => n += 1,
            Err(why) if why == "no owner" => refused += 1,
            Err(why) => {
                match had {
                    Some(info) => rec.data.files.insert(key.to_string(), info),
                    None => rec.data.files.remove(key.as_str()),
                };
                failed.push(format!("{} ({why})", it.path));
            }
        }
    }
    // what the backup's record lists that isn't setup's here now is setup's to install
    let (mut missing, mut base) = (Vec::new(), false);
    let now: HashSet<String> = rec.data.files.keys().map(|k| k.replace('\\', "/").to_ascii_lowercase()).collect();
    for (rel, info) in &theirs.files {
        let here = now.contains(&rel.replace('\\', "/").to_ascii_lowercase()) && setup::record::inside(&gdir, rel).is_some_and(|p| p.exists());
        if here {
            continue;
        }
        for o in info.owners() {
            if o == "foundation" || o == "core" {
                base = true;
            } else if !o.is_empty() && !missing.contains(&o) {
                missing.push(o);
            }
        }
    }
    for (c, v) in &theirs.components {
        let incomplete = missing.contains(c) || (base && (c == "foundation" || c == "core"));
        if incomplete || rec.data.components.contains_key(c) || !c.chars().all(|ch| ch.is_ascii_alphanumeric() || "-_.".contains(ch)) {
            continue;
        }
        rec.data.components.insert(c.clone(), v.clone());
        if let Some(m) = theirs.maps.get(c) {
            rec.data.maps.insert(c.clone(), m.clone());
        }
    }
    rec.save()?;
    Ok(Merged { missing, base, written: n, refused, failed })
}

/// What `merge_mods` did.
struct Merged {
    /// components for setup to install
    missing: Vec<String>,
    /// Loner-Strike itself is incomplete
    base: bool,
    written: usize,
    refused: usize,
    /// files that couldn't be written, and why
    failed: Vec<String>,
}

/// Downloads a Light backup's GameBanana items again: the same file when it's still
/// there, else the newest one the app can open. They download in the background.
fn queue_downloads(job: &Job, g: &Game, maps: &[MapItem]) {
    let mut queued = 0;
    let mut failed = Vec::new();
    for (i, it) in maps.iter().enumerate() {
        job.fraction(i as f64 / maps.len() as f64);
        job.detail(&crate::i18n::Msg::new("backup.lookingUpOnGamebanana", "Looking up {{name}} on GameBanana").arg("name", &it.name).en());
        let r = (|| -> Result<(), String> {
            crate::content::section(&it.section).ok_or("not a kind of download the app knows")?;
            let info = g.store.details(&it.section, it.mod_id).map_err(|e| e.message())?;
            let files = info["files"].as_array().cloned().unwrap_or_default();
            let usable = |f: &&Value| f["supported"] == json!(true);
            let f = files.iter().filter(usable).find(|f| !it.file.is_empty() && f["file"].as_str() == Some(it.file.as_str())).or_else(|| files.iter().find(usable)).ok_or("it has no download the app can use any more")?;
            g.store.start_section_install(&it.section, it.mod_id, f["id"].as_i64().unwrap_or(0)).map(|_| ()).map_err(|e| e.message())
        })();
        match r {
            Ok(()) => queued += 1,
            Err(why) => failed.push(format!("{} ({why})", if it.name.is_empty() { it.mod_id.to_string() } else { it.name.clone() })),
        }
    }
    if queued > 0 {
        job.note(&crate::i18n::Msg::plural("backup.mapsDownloadsGamebananaDownloadingAgain", "{{count}} map and download from GameBanana are downloading again in the background (Maps and Get maps & more show them).", "{{count}} maps and downloads from GameBanana are downloading again in the background (Maps and Get maps & more show them).").count(queued).en());
    }
    if !failed.is_empty() {
        job.note(&crate::i18n::Msg::new("backup.couldntDownloadAgain", "Couldn't download again: {{names}}.").arg("names", &(and_list(&failed))).en());
    }
}

// ---- API ------------------------------------------------------------------------------

type Reply = (StatusCode, Json<Value>);

fn answer(r: Result<Value, String>) -> Reply {
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

/// What can be backed up (this computer's games and every server that's set up), the
/// machines a new server can go on, and the parts.
// A read: only lists what can be backed up (no X-Panel check, like the app's other GETs,
// which the page's getJson sends without it; the POSTs that act keep theirs).
async fn api_info(State(st): State<Shared>) -> Reply {
    let v = tokio::task::spawn_blocking(move || {
        let mut sources: Vec<Value> = Vec::new();
        if let Some(c) = servers::client(&st) {
            for g in c.games.iter().filter(|g| ["cstrike", "czero"].contains(&g.as_str())) {
                sources.push(json!({"id": format!("local:{g}"), "name": format!("Your game ({})", game_title(g)), "game": g, "kind": "game"}));
            }
        }
        for e in servers::load().into_iter().filter(|e| e.ready) {
            sources.push(json!({"id": e.id, "name": e.name, "game": e.game, "kind": "server", "host": e.remote.as_ref().map(|r| r.host.clone())}));
        }
        let machines: Vec<Value> = machines().into_iter().map(|(id, r)| json!({"id": id, "host": r.host, "user": r.user})).collect();
        let parts: Vec<Value> = PARTS.iter().map(|(id, name)| json!({"id": id, "name": name})).collect();
        json!({"sources": sources, "machines": machines, "parts": parts, "kept_dir": crate::localdata::dir("backups").to_string_lossy(), "app_version": env!("CARGO_PKG_VERSION")})
    })
    .await
    .unwrap_or_default();
    (StatusCode::OK, Json(v))
}

#[derive(Deserialize, Default)]
struct ExportReq {
    #[serde(default)]
    sources: Vec<String>,
    /// "light" or "full"
    #[serde(default)]
    content: String,
    #[serde(default)]
    parts: Vec<String>,
    /// locks the passwords and webhooks in (empty: none are included)
    #[serde(default)]
    password: String,
    /// the app's own preferences too (AppPrefs)
    #[serde(default)]
    app_prefs: bool,
}

fn sources_of(st: &Shared, ids: &[String]) -> Result<Vec<Source>, String> {
    if ids.is_empty() {
        return Err(crate::i18n::Msg::new("backup.pickBack", "Pick what to back up.").en().into());
    }
    let mut out: Vec<Source> = Vec::new();
    for id in ids {
        if !out.iter().any(|s| s.id == *id) {
            out.push(source(st, id)?);
        }
    }
    Ok(out)
}

/// How big a backup would be (Everything included can be large).
async fn api_estimate(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ExportReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let parts = clean_parts(&req.parts);
        let mut total = 0;
        let mut each = Vec::new();
        for src in sources_of(&st, &req.sources)? {
            let p = plan(&st, &src, req.content == "full", &parts, false)?;
            total += p.manifest.bytes;
            each.push(json!({"id": src.id, "bytes": p.manifest.bytes, "files": p.manifest.files.len(), "maps": p.manifest.maps.len(), "components": p.manifest.components.len()}));
        }
        Ok(json!({"bytes": total, "sources": each}))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

async fn api_export(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<ExportReq>) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return answer(Err(crate::i18n::Msg::new("backup.notAvailable", "Not available.").en().into())) };
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let parts = clean_parts(&req.parts);
        if parts.is_empty() {
            return Err(crate::i18n::Msg::new("backup.pickAtLeastOnePart", "Pick at least one part to back up.").en().into());
        }
        // used exactly as typed (spaces too), as restoring does
        let password = req.password.clone();
        if !password.is_empty() && password.chars().count() < 6 {
            return Err(crate::i18n::Msg::new("backup.pickPasswordLeastCharacters", "Pick a password of at least 6 characters for the passwords and webhooks.").en().into());
        }
        let sources = sources_of(&st, &req.sources)?;
        let mut planned = Vec::new();
        let mut skipped: Vec<String> = Vec::new();
        for src in &sources {
            // Export all goes on without a machine that can't be reached
            let mut p = match plan(&st, src, req.content == "full", &parts, true) {
                Ok(p) => p,
                Err(why) if sources.len() > 1 => {
                    skipped.push(crate::i18n::Msg::new("backup.sourceLeftOut", "{{name}} was left out: {{text}}").arg("name", &src.name).arg("text", &why).en());
                    continue;
                }
                Err(why) => return Err(why),
            };
            if !password.is_empty() {
                let mut secrets = gather_secrets(src);
                secrets.lines = std::mem::take(&mut p.stripped);
                if !secrets.is_empty() {
                    p.manifest.secrets = Some(seal(&secrets, &password)?);
                }
            }
            planned.push(p);
        }
        if planned.is_empty() {
            return Err(skipped.join(" "));
        }
        let name = match planned.as_slice() {
            [one] => format!("{}-{}.{EXT}", one.manifest.old_id.replace(':', "-"), crate::sys::stamp()),
            _ => format!("loner-strike-backup-{}.{EXT}", crate::sys::stamp()),
        };
        let Some(path) = app.dialog().file().set_title("Save the backup").set_file_name(&name).add_filter("Loner-Strike backup", &[EXT]).blocking_save_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        let prefs = req.app_prefs.then(AppPrefs::now);
        let (bytes, gone) = write_backup(&path, &mut planned, prefs.as_ref())?;
        skipped.extend(gone);
        let each: Vec<Value> = planned
            .iter()
            .map(|p| json!({"name": p.manifest.name, "source": p.manifest.source, "game": p.manifest.game, "files": p.manifest.files.len(), "maps": p.manifest.maps.len(), "components": p.manifest.components.len(), "secrets": p.manifest.secrets.is_some(), "odd_names": p.odd_names, "passwords_left_out": p.stripped.len()}))
            .collect();
        // what was left out, with each message's key (skipped_keys / skipped_args) for the panel
        let mut left = json!({"notes": skipped});
        crate::i18n::annotate(&mut left);
        Ok(json!({"ok": true, "bytes": bytes, "path": path.to_string_lossy(), "sources": each, "skipped": left["notes"], "skipped_keys": left["notes_keys"], "skipped_args": left["notes_args"], "app_prefs": prefs.is_some()}))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

/// Picks a backup (or an old setup file) and says what's in it.
async fn api_open(State(st): State<Shared>, headers: HeaderMap) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return answer(Err(crate::i18n::Msg::new("backup.notAvailable", "Not available.").en().into())) };
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let Some(path) = app.dialog().file().set_title("Open a Loner-Strike backup").add_filter("Loner-Strike backup", &[EXT, "json"]).blocking_pick_file() else {
            return Ok(json!({"cancelled": true}));
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        let opened = open_backup(&path)?;
        let sources: Vec<Value> = opened
            .sources
            .iter()
            .enumerate()
            .map(|(i, (_, m))| {
                json!({"index": i, "source": m.source, "name": m.name, "game": m.game, "content": m.content, "secrets": m.secrets.is_some(), "secrets_kept": m.secrets.is_some() && opened.key.is_some(),
                       "bytes": m.bytes, "app_version": m.app_version, "created": m.created, "parts": m.parts,
                       "components": m.components.len(), "maps": m.maps.len(), "files": m.files.len(),
                       "plugin_code": m.files.iter().filter(|i| i.part == "plugins" && code(&i.path) && checked(i).is_some()).count()})
            })
            .collect();
        let prefs = opened.prefs.clone();
        let token = format!("{:x}", rand::random::<u64>());
        let mut all = OPENED.lock().unwrap_or_else(|e| e.into_inner());
        let all = all.get_or_insert_with(HashMap::new);
        // only the last few stay open: the oldest goes
        while all.len() >= 8 {
            let Some(oldest) = all.iter().min_by_key(|(_, (n, _))| *n).map(|(k, _)| k.clone()) else { break };
            all.remove(&oldest);
        }
        let n = all.values().map(|(n, _)| *n).max().unwrap_or(0) + 1;
        all.insert(token.clone(), (n, Arc::new(opened)));
        let machines: Vec<Value> = machines().into_iter().map(|(id, r)| json!({"id": id, "host": r.host, "user": r.user})).collect();
        Ok(json!({"ok": true, "file": token, "name": path.file_name().map(|n| n.to_string_lossy().to_string()), "sources": sources, "machines": machines, "app_prefs": prefs}))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

#[derive(Deserialize)]
struct RestoreReq {
    file: String,
    #[serde(default)]
    index: usize,
    /// "new-local", "new-remote", "server" (over one that's there) or "game"
    target: String,
    /// new-remote: the machine ("user@host:port", from machines)
    #[serde(default)]
    machine: String,
    /// server: which one
    #[serde(default)]
    server: String,
    /// a new server's name (empty: the backup's)
    #[serde(default)]
    name: String,
    #[serde(default)]
    parts: Vec<String>,
    #[serde(default)]
    password: String,
    /// go on without the passwords and webhooks
    #[serde(default)]
    skip_secrets: bool,
    /// restore the player's own compiled plugins (code from the backup) too
    #[serde(default)]
    plugin_code: bool,
    /// update mods an Everything included backup has from an older version (on by default)
    #[serde(default = "yes")]
    update_mods: bool,
}

fn yes() -> bool {
    true
}

/// Servers ("<id>") and games ("game:<folder>") being restored: they can't be started.
static RESTORING: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// Marks a server or game as being restored until it's dropped (the end of the job).
struct Restoring(String);

impl Restoring {
    fn new(key: String) -> Result<Restoring, String> {
        let mut all = RESTORING.lock().unwrap_or_else(|e| e.into_inner());
        if !all.get_or_insert_with(HashSet::new).insert(key.clone()) {
            return Err(crate::i18n::Msg::new("backup.thatsBeingRestoredAlready", "That's being restored already.").en().into());
        }
        Ok(Restoring(key))
    }
}

impl Drop for Restoring {
    fn drop(&mut self) {
        if let Some(all) = RESTORING.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            all.remove(&self.0);
        }
    }
}

fn game_key(hl: &Path) -> String {
    format!("game:{}", hl.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_lowercase())
}

/// Whether a server (by id) is being restored, so Start can say why it won't.
pub fn restoring_server(id: &str) -> bool {
    RESTORING.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|s| s.contains(id))
}

/// Whether the game in this Half-Life folder is being restored, so Play can say why it won't.
pub fn restoring_game(hl: &Path) -> bool {
    RESTORING.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|s| s.contains(&game_key(hl)))
}

pub const RESTORING_SERVER: &str = "This server is being restored from a backup. Start it when that's finished.";
pub const RESTORING_SERVER_BUSY: &str = "This server is being restored from a backup. Wait for that to finish first.";
pub const RESTORING_GAME: &str = "The game is being restored from a backup. Play when that's finished.";

/// Bytes free where `path` is (or its nearest folder that's there).
pub(crate) fn free_space(path: &Path) -> Option<u64> {
    let p = path.ancestors().find(|p| p.is_dir())?;
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut free = 0u64;
        // SAFETY: a nul-terminated path, and out-pointers that live through the call
        let ok = unsafe { windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
        (ok != 0).then_some(free)
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(p.as_os_str().as_bytes()).ok()?;
        // SAFETY: a nul-terminated path and a statvfs that lives through the call
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
            return None;
        }
        Some(s.f_bavail as u64 * s.f_frsize as u64)
    }
}

/// The bytes a restore of `parts` writes from the backup, if the list adds up.
fn restore_bytes(m: &Manifest, parts: &[String]) -> Result<u64, String> {
    let mut total: u64 = 0;
    for it in m.files.iter().filter(|i| parts.contains(&i.part)) {
        if it.size > MAX_FILE {
            return Err(DAMAGED.into());
        }
        total = total.saturating_add(it.size);
    }
    if total > MAX_TOTAL {
        return Err(DAMAGED.into());
    }
    Ok(total)
}

fn start_restore(st: &Shared, req: RestoreReq) -> Result<Value, String> {
    let opened = OPENED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&req.file).map(|(_, o)| o.clone())).ok_or_else(|| crate::i18n::Msg::new("backup.openBackupAgainLoner", "Open the backup again: Loner-Strike lost track of it.").en())?;
    let (prefix, m) = opened.sources.get(req.index).cloned().ok_or_else(|| crate::i18n::Msg::new("backup.isntBackup", "That isn't in the backup.").en())?;
    let parts: Vec<String> = clean_parts(&req.parts).into_iter().filter(|p| m.parts.contains(p)).collect();
    if parts.is_empty() {
        return Err(crate::i18n::Msg::new("backup.pickLeastOnePart", "Pick at least one part to restore.").en().into());
    }
    let mut notes = Vec::new();
    let secrets = match (&m.secrets, req.skip_secrets) {
        (Some(sealed), false) => {
            // a copy kept on this computer opens with the key saved next to it
            let password = if req.password.is_empty() { opened.key.clone().unwrap_or_default() } else { req.password.clone() };
            if password.is_empty() {
                return Ok(json!({"error": crate::i18n::Msg::new("backup.backupPasswordsWebhooksLocked", "This backup has passwords and webhooks locked with a password. Type it, or restore without them.").en(), "need_password": true}));
            }
            match unseal(sealed, &password) {
                Ok(s) => Some(s),
                Err(e) if e == WRONG_PASSWORD => return Ok(json!({"error": e, "wrong_password": true})),
                Err(e) => return Err(e),
            }
        }
        (Some(_), true) => {
            notes.push(crate::i18n::Msg::new("backup.secretsLeftOut", "Passwords and webhooks were left out, as you chose.").en());
            None
        }
        (None, _) => None,
    };
    if setup::current().state == "running" {
        return Err(crate::i18n::Msg::new("backup.somethingElseIsBeingSet", "Something else is being set up. Wait for it to finish, then restore.").en().into());
    }
    let res = crate::setup_api::resources_for(st)?;
    let saved = m.server.as_ref().filter(|_| parts.iter().any(|p| p == "settings"));
    let name = [req.name.as_str(), saved.map(|s| s.name.as_str()).unwrap_or(""), m.name.as_str()].iter().map(|n| clean_server_name(n)).find(|n| !n.is_empty() && !n.starts_with("Your game")).unwrap_or_else(|| format!("{} server", game_title(&m.game)));
    let target = match req.target.as_str() {
        "new-local" => Target::NewLocal(new_entry(st, &m, saved, &name, None, &mut notes)?),
        "new-remote" => {
            let (_, r) = machines().into_iter().find(|(id, _)| *id == req.machine).ok_or_else(|| crate::i18n::Msg::new("backup.pickOneYourLinux", "Pick one of your Linux machines.").en())?;
            Target::NewRemote(new_entry(st, &m, saved, &name, Some(r), &mut notes)?)
        }
        "server" => {
            let e = servers::get(&req.server).filter(|e| e.ready).ok_or_else(|| crate::i18n::Msg::new("server.serverIsntMoreIsnt", "That server isn't there any more, or isn't set up yet.").en())?;
            if e.game != m.game {
                return Err(crate::i18n::Msg::new("backup.backupRunsPickServer", "That backup is for {{game}} and {{name}} runs {{game2}}. Pick a server for the same game.").arg("game", &(setup::game_name(&m.game))).arg("name", &e.name).arg("game2", &(setup::game_name(&e.game))).en());
            }
            if e.remote.is_none() && servers::running(&e.id) {
                return Err(crate::i18n::Msg::new("backup.stopFirstThenRestore", "Stop {{name}} first, then restore.").arg("name", &e.name).en());
            }
            Target::Server(e)
        }
        "game" => {
            if crate::sys::game_running() {
                return Err(crate::i18n::Msg::new("backup.counterStrikeIsOpenClose", "Counter-Strike is open. Close it, then try again: the game's files can't change while it's running.").en().into());
            }
            Target::Game(own_install(st, &m.game).ok_or_else(|| crate::i18n::Msg::new("backup.gameNotInstalled", "{{game}} isn't installed on this computer.").arg("game", setup::game_name(&m.game)).en())?)
        }
        _ => return Err(crate::i18n::Msg::new("backup.pickWhereRestore", "Pick where to restore it.").en().into()),
    };
    // room for it: what it writes, a copy of what's there, and Valve's server for a new one
    let need = restore_bytes(&m, &parts)?;
    let (dir, extra) = match &target {
        Target::NewLocal(e) => (e.dir.clone(), 1_500_000_000),
        Target::NewRemote(e) | Target::Server(e) => (e.dir.clone(), 0),
        Target::Game(i) => (i.hl.clone(), 0),
    };
    let want = need + need / 10 + extra + 200_000_000;
    if let Some(free) = free_space(&dir).filter(|f| *f < want) {
        return Err(crate::i18n::Msg::new("backup.thereIsntEnoughFreeSpace", "There isn't enough free space for this restore: it needs about {{want}} and the drive has {{free}} free. Make some room, then try again.").arg("want", &(gb(want))).arg("free", &(gb(free))).en());
    }
    let busy = {
        // marked with starts held: a local start either finished before (so it's running,
        // checked below) or refuses after, and a remote one still going is refused here
        let _starts = servers::STARTING.lock().unwrap_or_else(|e| e.into_inner());
        if let Target::Server(e) = &target {
            if servers::remote_starting(&e.id) {
                return Err(crate::i18n::Msg::new("backup.serverStarting", "{{name}} is starting. Stop it first, then restore.").arg("name", &e.name).en());
            }
        }
        Restoring::new(match &target {
            Target::Game(i) => game_key(&i.hl),
            Target::NewLocal(e) | Target::NewRemote(e) | Target::Server(e) => e.id.clone(),
        })?
    };
    // the slow checks (RCON, the process list) without holding up starts
    match &target {
        Target::Server(e) if e.remote.is_none() && servers::running(&e.id) => return Err(crate::i18n::Msg::new("backup.stopFirstThenRestore", "Stop {{name}} first, then restore.").arg("name", &e.name).en()),
        Target::Game(_) if crate::sys::game_running() => return Err(crate::i18n::Msg::new("backup.counterStrikeIsOpenClose", "Counter-Strike is open. Close it, then try again: the game's files can't change while it's running.").en().into()),
        _ => {}
    }
    // a server on another machine: asked there, now that it can't be started from here
    // (and without holding up local starts while the machine answers)
    if let Target::Server(e) = &target {
        if let Some(r) = &e.remote {
            match crate::remote::active(r, &e.id) {
                Err(why) => return Err(crate::i18n::Msg::new("backup.couldntReachCheckServer", "Couldn't reach {{host}} to check the server is stopped ({{reason}}). Try again when it's back.").arg("host", &r.host).arg("reason", &why).en()),
                Ok((true, _)) => return Err(crate::i18n::Msg::new("backup.stopFirstThenRestore", "Stop {{name}} first, then restore.").arg("name", &e.name).en()),
                Ok(_) => {}
            }
        }
    }
    let r = Restore { st: st.clone(), plugin_code: req.plugin_code, update_mods: req.update_mods, opened, prefix, m, parts, secrets, target, res, notes, local: st.local_game() };
    let (kind, steps) = r.steps();
    let id = r.entry().map(|e| e.id.clone());
    let new = r.is_new();
    // a new server joins the list first, so its card shows the setup (like New server)
    let made = r.entry().filter(|_| new).map(|e| e.dir.clone());
    // a new server that didn't get going leaves nothing behind
    let undo = |listed: bool| {
        if let Some(id) = id.as_ref().filter(|_| listed) {
            let _ = servers::edit(|l| l.retain(|e| e.id != *id));
            unfinished(Some(id), false);
        }
        if let Some(d) = &made {
            let _ = std::fs::remove_dir_all(d);
        }
    };
    if let Some(e) = r.entry().filter(|_| new) {
        if let Err(why) = servers::make_server_dir(e) {
            undo(false);
            return Err(why);
        }
        let e = e.clone();
        unfinished(Some(&e.id), true);
        if let Err(why) = servers::edit(|l| l.push(e)) {
            undo(true);
            return Err(why);
        }
    }
    // (a new server shows this job as its own setting up; no other server does)
    let for_server = r.entry().filter(|_| new).map(|e| e.id.clone());
    let job = setup::start_job_for(kind, for_server.as_deref(), steps, move |job| {
        let _busy = busy;
        r.run(job)
    })
    .inspect_err(|_| undo(true))?;
    Ok(json!({"ok": true, "job": job, "id": id}))
}

async fn api_restore(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<RestoreReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || start_restore(&st, req)).await.unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

#[derive(Deserialize)]
struct PrefsReq {
    file: String,
}

/// Puts back the app preferences from an opened backup.
async fn api_restore_prefs(headers: HeaderMap, Json(req): Json<PrefsReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let opened = OPENED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&req.file).map(|(_, o)| o.clone())).ok_or_else(|| crate::i18n::Msg::new("backup.openBackupAgainLoner", "Open the backup again: Loner-Strike lost track of it.").en())?;
        let prefs = opened.prefs.clone().ok_or_else(|| crate::i18n::Msg::new("backup.backupHasNoApp", "That backup has no app preferences.").en())?;
        Ok(json!({"ok": true, "notes": prefs.apply()}))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

/// The app window only: these open file dialogs, read every server's secrets, and reach
/// machines over SSH.
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/backup/info", get(api_info))
        .route("/api/backup/auto", get(api_auto))
        .route("/api/backup/estimate", post(api_estimate))
        .route("/api/backup/export", post(api_export))
        .route("/api/backup/open", post(api_open))
        .route("/api/backup/restore", post(api_restore))
        .route("/api/backup/app-prefs", post(api_restore_prefs))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }

    fn all_parts() -> Vec<String> {
        clean_parts(&[])
    }

    #[test]
    fn manifest_round_trip() {
        let m = Manifest {
            format: FORMAT.into(),
            version: VERSION,
            source: "server".into(),
            content: "light".into(),
            game: "cstrike".into(),
            name: "Friday".into(),
            old_id: "friday".into(),
            parts: all_parts(),
            server: Some(Saved { name: "Friday".into(), visibility: "listed".into(), maxplayers: 16, ..Default::default() }),
            components: vec!["mode-zp5".into()],
            maps: vec![MapItem { section: "maps".into(), mod_id: 123, name: "de_x".into(), file: "de_x.zip".into() }],
            files: vec![Item { path: format!("{DATA}global.cfg"), part: "settings".into(), kind: "config".into(), size: 3 }],
            secrets: Some(seal(&Secrets { rcon: "abc".into(), ..Default::default() }, "hunter22").unwrap()),
            ..Default::default()
        };
        let text = serde_json::to_string(&m).unwrap();
        assert!(text.contains("\"mod\":123"));
        let back = manifest_from(serde_json::from_str(&text).unwrap()).unwrap();
        assert_eq!(back, m);
        // not ours, newer, damaged
        assert!(manifest_from(json!({"format": "something-else"})).is_err());
        assert!(manifest_from(json!({"format": FORMAT, "version": 99, "game": "cstrike"})).unwrap_err().contains("newer"));
        assert!(manifest_from(json!({"format": FORMAT, "version": 1, "game": "../x"})).is_err());
    }

    #[test]
    fn paths_from_a_backup() {
        assert!(safe_rel("maps/de_dust2_2x2.bsp").is_some() && safe_rel("sound/music/My Song (1).wav").is_some());
        assert!(safe_rel(&format!("{DATA}global.cfg")).is_some());
        for bad in ["", "/etc/passwd", "../x.cfg", "maps/../../x", "C:/Windows/x.dll", "a\\b.cfg", "maps/./x.bsp", ".hidden", "maps//x.bsp", "hlds.exe", "x/run.sh", "x/y.bat"] {
            assert!(safe_rel(bad).is_none(), "{bad}");
        }
        assert!(safe_rel(&"a/".repeat(13).trim_end_matches('/').to_string()).is_none());
        assert!(code("dlls/mp.dll") && code("addons/metamod/dlls/metamod_i386.so") && code("addons/amxmodx/plugins/x.AMXX") && code("x.asi") && code("libsteam_api.so.1") && !code("maps/x.bsp"));
        // Windows' device names, whatever the case and extension
        for bad in ["maps/CON.bsp", "nul", "sound/aux.wav.wav", "maps/com1.bsp", "LPT9.txt", "models/Con .mdl"] {
            assert!(safe_rel(bad).is_none(), "{bad}");
        }
        for good in ["maps/console.bsp", "maps/com0.bsp", "maps/com10.bsp", "sound/lpt.wav", "maps/nul_arena.bsp"] {
            assert!(safe_rel(good).is_some(), "{good}");
        }
    }

    fn item(path: &str, part: &str, kind: &str) -> Item {
        Item { path: path.into(), part: part.into(), kind: kind.into(), size: 1 }
    }

    /// What a backup claims about a file doesn't count: its part is worked out again, and
    /// code, or what decides what the game loads, is never restored.
    #[test]
    fn untrusted_items_are_checked() {
        assert_eq!(checked(&item("maps/x.bsp", "content", "custom")), Some("content"));
        assert_eq!(checked(&item("server.cfg", "settings", "config")), Some("settings"));
        assert_eq!(checked(&item(&format!("{DATA}admins.json"), "admins", "config")), Some("admins"));
        assert_eq!(checked(&item("addons/amxmodx/plugins/mine.amxx", "plugins", "custom")), Some("plugins"));
        assert_eq!(checked(&item("addons/amxmodx/configs/mine.ini", "plugins", "pack")), Some("plugins"));
        assert_eq!(checked(&item("models/mine/x.mdl", "plugins", "pack")), Some("plugins"));
        assert_eq!(checked(&item(&format!("{DATA}plugin_packs.json"), "plugins", "config")), Some("plugins"));
        assert_eq!(checked(&item("addons/amxmodx/scripting/mine.sma", "plugins", "custom")), Some("plugins"));
        assert_eq!(checked(&item("addons/amxmodx/data/lang/gm.txt", "mods", "mod")), Some("mods"));
        assert_eq!(checked(&item("sound/zp/x.wav", "mods", "mod")), Some("mods"));
        for bad in [
            // claims a part it isn't
            item("server.cfg", "content", "config"),
            item("maps/x.bsp", "settings", "custom"),
            item("addons/amxmodx/configs/users.ini", "settings", "config"),
            // binaries, wherever they claim to be
            item("dlls/mp.dll", "mods", "mod"),
            item("addons/metamod/dlls/metamod.so", "mods", "mod"),
            item("addons/amxmodx/plugins/gm_core.amxx", "mods", "mod"),
            item("maps/evil.dll", "content", "custom"),
            // passed off as a plugin pack's
            item("addons/amxmodx/plugins/mine.amxx", "plugins", "pack"),
            item("addons/amxmodx/configs/users.ini", "plugins", "pack"),
            item("addons/amxmodx/configs/plugins-x.ini", "plugins", "pack"),
            item(&format!("{DATA}panel_rcon.txt"), "plugins", "pack"),
            item("models/x.mdl", "content", "pack"),
            item("server.cfg", "plugins", "pack"),
            item("sound/x.asi", "content", "custom"),
            item("addons/amxmodx/plugins/sub/x.amxx", "plugins", "custom"),
            item("addons/amxmodx/modules/x.dll", "content", "custom"),
            // settings files passed off as mod files
            item("addons/amxmodx/configs/maps/x.cfg", "mods", "mod"),
            item("server.cfg", "mods", "mod"),
            item("addons/amxmodx/configs/users.ini", "mods", "mod"),
            item(&format!("{DATA}global.cfg"), "mods", "mod"),
            item(&format!("{DATA}admins.json"), "mods", "mod"),
            item("addons/amxmodx/configs/modes.txt", "mods", "mod"),
            item("addons/metamod/config.ini", "mods", "mod"),
            item("mapcycle.txt", "mods", "mod"),
            // what the game loads, or what setup thinks it installed
            item("liblist.gam", "mods", "mod"),
            item("liblist.gam", "content", "custom"),
            item("addons/metamod/plugins.ini", "mods", "mod"),
            item(RECORD, "mods", "mod"),
            item("addons/amxmodx/configs/plugins.ini", "content", "custom"),
            // not a settings file a backup packs
            item("addons/amxmodx/configs/amxx.cfg", "content", "config"),
            item("autoexec.cfg", "content", "config"),
            item("x.cfg", "settings", "custom"),
            item("maps/x.bsp", "content", "other"),
            // passed off as made in a studio
            item("addons/amxmodx/plugins/studio_lsw_x.amxx", "creations", "studio"),
            item("addons/amxmodx/configs/plugins-x.ini", "creations", "studio"),
            item("addons/amxmodx/configs/users.ini", "creations", "studio"),
            item("maps/x.bsp", "creations", "studio"),
            item("models/x.mdl", "content", "studio"),
            item(crate::creations::LOGIC, "settings", "config"),
            item(crate::creations::LOGIC, "plugins", "pack"),
        ] {
            assert_eq!(checked(&bad), None, "{bad:?}");
        }
    }

    /// A password on a line with other commands: only it is taken out, and it comes back
    /// beside them (the backup's own, or this computer's).
    #[test]
    fn other_commands_on_a_password_line_stay() {
        let cfg = "mp_timelimit 20; sv_password \"x\"; sv_gravity 800\r\nhostname a\r\n";
        let (text, taken) = strip_passwords("server.cfg", cfg).unwrap();
        assert!(text.starts_with(&format!("mp_timelimit 20; sv_gravity 800; // (sv_password {LEFT_OUT}\r\n")), "{text}");
        assert_eq!(put_back_passwords(&text, &taken), cfg);
        let (_, mine) = strip_passwords("server.cfg", "sv_password \"mine\"\r\n").unwrap();
        let out = keep_own_passwords("server.cfg", &text, &mine);
        assert!(out.starts_with("mp_timelimit 20; sv_gravity 800; sv_password \"mine\"\r\nhostname a\r\n"), "{out}");
        // a ; inside quotes is part of the command: nothing of the password is kept
        let (text3, _) = strip_passwords("server.cfg", "hostname \"a;b\"; sv_password \"p;q\"\n").unwrap();
        assert!(text3.starts_with("hostname \"a;b\"; // (sv_password") && !text3.contains("q\""), "{text3}");
        // a command with a comment of its own, or another password inside it: the whole line goes
        for line in ["echo // (hi); sv_password x\n", "sv_password a; alias pw \"rcon_password b\"\n"] {
            let (text2, taken2) = strip_passwords("server.cfg", line).unwrap();
            assert!(text2.starts_with("// (sv_password"), "{text2}");
            assert_eq!(put_back_passwords(&text2, &taken2), line);
        }
        // a crafted backup line with an open quote in front: this computer's password goes on
        // a line of its own at the end, never inside the string
        let crafted = format!("echo \"; // (sv_password {LEFT_OUT}\n");
        let out = keep_own_passwords("server.cfg", &crafted, &mine);
        assert!(out.ends_with("\nsv_password \"mine\"\n") && out.starts_with(&crafted), "{out}");
        // with nothing of this computer's to put there, the other commands are still there
        assert!(keep_own_passwords("server.cfg", &text, &[]).contains("mp_timelimit 20; sv_gravity 800; // (sv_password"));
    }

    #[test]
    fn passwords_stay_out_of_settings_files() {
        let cfg = "hostname \"Friday\"\r\nRCON_PASSWORD \"hunter2\"\r\n\"sv_password\" abc\r\nsv_password \"\"\r\nsv_passwordx 1\r\nexec x.cfg; adminpassword secret // hi\r\nsv_gravity 800\r\n";
        let (text, taken) = strip_passwords("server.cfg", cfg).unwrap();
        assert!(!text.contains("hunter2") && !text.contains("abc") && !text.contains("secret"), "{text}");
        assert!(text.contains("hostname \"Friday\"\r\n") && text.contains("sv_gravity 800\r\n") && text.contains("sv_passwordx 1") && text.contains("sv_password \"\""));
        assert_eq!(taken.iter().map(|(i, _)| *i).collect::<Vec<_>>(), vec![1, 2, 5]);
        assert_eq!(text.lines().count(), cfg.lines().count());
        assert_eq!(put_back_passwords(&text, &taken), cfg);
        // users.ini: admins with a password, in Loner-Strike's block too
        let ini = format!("; comment \"a\" \"b\"\n\"Boss\" \"pw123\" \"abcdefghijklmnopqrstu\" \"a\"\n\"STEAM_0:1:2\" \"\" \"abc\" \"ce\"\n{}\n\"VALVE_1:0:42\" \"blockpw1\" \"b\" \"c\"\n{}\n", crate::admins::BEGIN, crate::admins::END);
        let (text, taken) = strip_passwords("addons/amxmodx/configs/users.ini", &ini).unwrap();
        assert!(!text.contains("pw123") && text.contains("STEAM_0:1:2") && !text.contains("blockpw1"));
        assert!(text.contains(crate::admins::BEGIN) && text.contains(crate::admins::END));
        assert_eq!(taken.len(), 2);
        assert_eq!(put_back_passwords(&text, &taken), ini);
        assert!(strip_passwords("server.cfg", "hostname x\n").is_none());
        assert!(strip_passwords("maps/x.bsp", "rcon_password x").is_none());
        // a backup made of a folder with them: none in the packed file, all in the secrets
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backuppw-").unwrap();
        let g = root.join("cstrike");
        put(&g, "server.cfg", cfg);
        put(&g, "addons/amxmodx/configs/users.ini", &ini);
        let mut items = pick(&Pick { game_dir: &g, full: false, parts: &all_parts(), stock: &[], known: &HashSet::new(), own_game: false }).items;
        let mut config = HashMap::new();
        let mut stripped = BTreeMap::new();
        for it in items.iter_mut() {
            let raw = std::fs::read(g.join(&it.path)).unwrap();
            if let Some((text, taken)) = strip_passwords(&it.path, &crate::rcon::latin1(&raw)) {
                config.insert(it.path.clone(), latin1_bytes(&text));
                stripped.insert(it.path.clone(), taken);
            }
        }
        assert_eq!(stripped.len(), 2);
        assert!(config.values().all(|b| !String::from_utf8_lossy(b).contains("hunter2") && !String::from_utf8_lossy(b).contains("pw123")));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Files change between planning a backup and saving it: the manifest says what was
    /// packed, and a file that's gone is left out instead of stopping the backup.
    #[test]
    fn saved_sizes_are_what_was_packed() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupgrow-").unwrap();
        let g = root.join("cstrike");
        put(&g, "maps/grows.bsp", "abc");
        put(&g, "maps/goes.bsp", "x");
        put(&g, "maps/stays.bsp", "same");
        let items = pick(&Pick { game_dir: &g, full: false, parts: &all_parts(), stock: &[], known: &HashSet::new(), own_game: false }).items;
        assert_eq!(items.len(), 3);
        put(&g, "maps/grows.bsp", "abcdefgh");
        std::fs::remove_file(g.join("maps/goes.bsp")).unwrap();
        let m = Manifest { format: FORMAT.into(), version: VERSION, game: "cstrike".into(), name: "Friday".into(), content: "light".into(), parts: all_parts(), files: items, ..Default::default() };
        let mut p = [Planned { manifest: m, config: HashMap::new(), game_dir: g.clone(), odd_names: 0, stripped: BTreeMap::new() }];
        let file = root.join(format!("x.{EXT}"));
        let (_, notes) = write_backup(&file, &mut p, None).unwrap();
        assert!(notes.len() == 1 && notes[0].contains("maps/goes.bsp"), "{notes:?}");
        let opened = open_backup(&file).unwrap();
        let (prefix, m) = &opened.sources[0];
        assert_eq!(m.files.len(), 2);
        assert_eq!(m.bytes, 12);
        let mut r = opened.reader().unwrap();
        for it in &m.files {
            r.copy(&zip_name(prefix, it), &root.join("out").join(&it.path), it.size).unwrap();
        }
        assert_eq!(std::fs::read_to_string(root.join("out/maps/grows.bsp")).unwrap(), "abcdefgh");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Restoring without the backup's passwords keeps the ones that were here; a copy kept
    /// before a restore brings its own back by itself.
    #[test]
    fn own_passwords_survive_a_restore() {
        let backed_up = "hostname a\r\nrcon_password \"theirs\"\r\nsv_password x\r\n";
        let (text, _) = strip_passwords("server.cfg", backed_up).unwrap();
        let here = "rcon_password \"mine\"\r\nadminpassword \"adm\"\r\nhostname b\r\n";
        let (_, mine) = strip_passwords("server.cfg", here).unwrap();
        let out = keep_own_passwords("server.cfg", &text, &mine);
        assert!(out.contains("hostname a\r\nrcon_password \"mine\"\r\n"), "{out}");
        assert!(out.ends_with("adminpassword \"adm\"\r\n") && !out.contains("theirs"), "{out}");
        // sv_password wasn't set here: its comment stays, with no password
        assert!(out.contains(&format!("// (sv_password {LEFT_OUT}")));
        let ini = "\"Boss\" \"pw\" \"abc\" \"a\"\n\"Other\" \"o\" \"z\" \"a\"\n";
        let (text, _) = strip_passwords("users.ini", ini).unwrap();
        let (_, mine) = strip_passwords("users.ini", "\"Boss\" \"local\" \"abc\" \"a\"\n").unwrap();
        let out = keep_own_passwords("users.ini", &text, &mine);
        assert!(out.starts_with("\"Boss\" \"local\" \"abc\" \"a\"\n") && !out.contains("\"o\""), "{out}");
        assert_eq!(placeholder(out.lines().nth(1).unwrap()).map(|(k, _)| k).as_deref(), Some("Other"));

        // Loner-Strike's own block: no password in the backup, and none of the lines in the one
        // here end up outside it (the block is written again from the Admins page's list)
        let block = |pw: &str| format!("\"Boss\" \"{pw}out\" \"abc\" \"a\"\n{}\n\"VALVE_1:0:42\" \"{pw}in\" \"abc\" \"c\"\n{}\n", crate::admins::BEGIN, crate::admins::END);
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupblock-").unwrap();
        let dest = dir.join("users.ini");
        let (packed, taken) = strip_passwords("users.ini", &block("theirs")).unwrap();
        assert!(!packed.contains("theirs"), "{packed}");
        std::fs::write(&dest, block("mine")).unwrap();
        write_settings("users.ini", &dest, packed.as_bytes(), None).unwrap();
        let out = std::fs::read_to_string(&dest).unwrap();
        assert!(out.starts_with("\"Boss\" \"mineout\"") && !out.contains("minein") && !out.contains("theirs"), "{out}");
        assert!(out.trim_end().ends_with(crate::admins::END), "{out}");
        // the backup's passwords, unlocked: as it was
        write_settings("users.ini", &dest, packed.as_bytes(), Some(&taken)).unwrap();
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), block("theirs"));
        let _ = std::fs::remove_dir_all(&dir);

        // the copy kept before a restore: sealed with a key saved next to it
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupkept-").unwrap();
        let g = root.join("cstrike");
        put(&g, "server.cfg", here);
        let mut items = pick(&Pick { game_dir: &g, full: false, parts: &all_parts(), stock: &[], known: &HashSet::new(), own_game: false }).items;
        let (text, taken) = strip_passwords("server.cfg", here).unwrap();
        items[0].size = text.len() as u64;
        let m = Manifest { format: FORMAT.into(), version: VERSION, game: "cstrike".into(), content: "light".into(), parts: all_parts(), files: items, ..Default::default() };
        let p = Planned { manifest: m, config: [("server.cfg".to_string(), latin1_bytes(&text))].into_iter().collect(), game_dir: g.clone(), odd_names: 0, stripped: [("server.cfg".to_string(), taken)].into_iter().collect() };
        let file = root.join(format!("game-before-restore-1.{EXT}"));
        write_kept(&file, p, Secrets { rcon: "r".into(), ..Default::default() }).unwrap();
        assert!(key_path(&file).is_file());
        let opened = open_backup(&file).unwrap();
        let (prefix, m) = &opened.sources[0];
        let secrets = unseal(m.secrets.as_ref().unwrap(), opened.key.as_ref().unwrap()).unwrap();
        assert_eq!(secrets.rcon, "r");
        let packed = String::from_utf8(opened.reader().unwrap().bytes(&zip_name(prefix, &m.files[0])).unwrap()).unwrap();
        assert!(!packed.contains("mine"));
        assert_eq!(put_back_passwords(&packed, &secrets.lines["server.cfg"]), here);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The player's own plugins: only names the backup lists, never Loner-Strike's own or
    /// a file setup installed here.
    #[test]
    fn passwords_without_quotes() {
        let ini = "; Boss pw abc a\nBoss secret1 abc a\r\n\"Two\" secret2 \"abc\" \"a\"\nThree \"secret3\" abc a\n\"Four words\"\tsecret4 abc a\nSTEAM_0:1:2 \"\" abc ce\n\"VALVE_1:0:3\" \"\" \"abc\" \"ce\"\nalone\n";
        let (text, taken) = strip_passwords("users.ini", ini).unwrap();
        assert!(!text.contains("secret") && text.contains("STEAM_0:1:2 \"\" abc ce") && text.contains("VALVE_1:0:3") && text.contains("\nalone\n"), "{text}");
        assert_eq!(taken.len(), 4);
        assert!(text.contains("(admin \"Four words\""), "{text}");
        assert_eq!(put_back_passwords(&text, &taken), ini);
        // restored without the backup's passwords: the one here stays, quoted or not
        let (_, mine) = strip_passwords("users.ini", "\"Boss\" \"mine\" \"abc\" \"a\"\n").unwrap();
        let out = keep_own_passwords("users.ini", &text, &mine);
        assert!(out.contains("\"Boss\" \"mine\"") && out.matches("mine").count() == 1, "{out}");
    }

    #[test]
    fn a_restored_list_only_owns_its_plugins() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<String>>();
        let brought: HashSet<String> = ["addons/amxmodx/plugins/mine.amxx", "addons/amxmodx/scripting/source.sma", "addons/amxmodx/scripting/admin.sma"].map(String::from).into();
        let here = |n: &str| ["admin", "mine", "old", "other"].contains(&n);
        assert_eq!(trusted_plugins(&s(&["Mine", "source", "admin", "old", "other", "gone"]), &s(&["old"]), &brought, &here), s(&["Mine", "source", "old"]));
    }

    #[test]
    fn own_plugins_only() {
        let mine: HashSet<String> = ["mine".to_string(), "gamemodes".to_string(), "setups".to_string()].into_iter().collect();
        let setups: HashSet<String> = ["addons/amxmodx/plugins/setups.amxx".to_string()].into_iter().collect();
        assert!(own_plugin_ok("addons/amxmodx/plugins/Mine.amxx", &mine, &setups));
        assert!(own_plugin_ok("addons/amxmodx/scripting/mine.sma", &mine, &setups));
        for bad in ["addons/amxmodx/plugins/other.amxx", "addons/amxmodx/plugins/gamemodes.amxx", "addons/amxmodx/scripting/gamemodes.sma", "addons/amxmodx/plugins/setups.amxx", "addons/amxmodx/plugins/x/mine.amxx", "maps/mine.amxx"] {
            assert!(!own_plugin_ok(bad, &mine, &setups), "{bad}");
        }
    }

    /// The copies kept before restores: the newest 5 stay, and so does the one being
    /// restored from, however old; half-written ones go.
    #[test]
    fn the_copy_restored_from_is_kept() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupprune-").unwrap();
        let name = |i: u32| root.join(format!("srv-before-restore-2026010{i}-000000.{EXT}"));
        for i in 1..=7 {
            std::fs::write(name(i), "zip").unwrap();
            std::fs::write(key_path(&name(i)), "key").unwrap();
        }
        std::fs::write(root.join(format!("other-before-restore-20250101-000000.{EXT}")), "zip").unwrap();
        let part = root.join(format!("x.{EXT}.part"));
        std::fs::write(&part, "half").unwrap();
        prune_kept(&name(7), &[name(7), name(1)]);
        assert!(name(1).is_file() && key_path(&name(1)).is_file(), "the one restored from");
        assert!(!name(2).exists() && !key_path(&name(2)).exists());
        for i in 3..=7 {
            assert!(name(i).is_file(), "{i}");
        }
        assert!(root.join(format!("other-before-restore-20250101-000000.{EXT}")).is_file());
        // a fresh .part may belong to a backup being written right now
        assert!(part.is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A settings file is written once, with its passwords already in.
    #[test]
    fn settings_files_are_written_whole() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupfill-").unwrap();
        let dest = root.join("cstrike").join("server.cfg");
        let original = "hostname a\nrcon_password \"theirs\"\n";
        let (packed, taken) = strip_passwords("server.cfg", original).unwrap();
        // the backup's own, unlocked
        write_settings("server.cfg", &dest, packed.as_bytes(), Some(&taken)).unwrap();
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), original);
        // without them: this computer's own stay
        std::fs::write(&dest, "rcon_password \"mine\"\n").unwrap();
        write_settings("server.cfg", &dest, packed.as_bytes(), None).unwrap();
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "hostname a\nrcon_password \"mine\"\n");
        // nothing half-written is left beside it
        let left: Vec<String> = std::fs::read_dir(dest.parent().unwrap()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        assert_eq!(left, vec!["server.cfg".to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sizes_must_match() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupsize-").unwrap();
        let out = root.join("a").join("x.bsp");
        assert!(write_stream(&mut &b"12345"[..], &out, 4).unwrap_err().contains("isn't the size"));
        assert!(!out.exists() && !root.join("a").join("x.bsp.lsrestore").exists());
        assert!(write_stream(&mut &b"123"[..], &out, 4).is_err());
        assert_eq!(write_stream(&mut &b"1234"[..], &out, 4).unwrap(), 4);
        assert!(write_stream(&mut &b""[..], &out, MAX_FILE + 1).is_err());
        let m = Manifest { files: vec![Item { size: MAX_FILE + 1, ..item("maps/x.bsp", "content", "custom") }], ..Default::default() };
        assert!(restore_bytes(&m, &all_parts()).is_err());
        assert_eq!(restore_bytes(&m, &["settings".to_string()]).unwrap(), 0);
        assert!(free_space(&root.join("not-there-yet")).is_some_and(|f| f > 0));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Everything included over a game that's there: setup's record is merged, program
    /// files are left to setup, and files that aren't setup's here are backed up first.
    #[test]
    fn mods_merge_into_the_record() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupmods-").unwrap();
        let g = root.join("cstrike");
        put(&g, "liblist.gam", "valve");
        put(&g, "addons/amxmodx/data/lang/zp.txt", "the player's own");
        put(&g, "addons/amxmodx/configs/zp.cfg", "here");
        put(&g, RECORD, r#"{"files": {"addons/amxmodx/configs/mine.cfg": {"components": ["mode-x"]}}, "components": {"foundation": {}, "core": {}, "mode-x": {}}}"#);
        put(&g, "addons/amxmodx/configs/mine.cfg", "here");
        let theirs: setup::record::Data = serde_json::from_value(json!({
            "files": {
                "liblist.gam": {"components": ["foundation"]},
                "dlls/mp.dll": {"components": ["regamedll"]},
                "addons/amxmodx/configs/zp.cfg": {"components": ["mode-cfgx"]},
                "addons/amxmodx/data/lang/zp.txt": {"components": ["mode-zp5"]},
                "sound/zp/extra.wav": {"components": ["mode-zp5"]}
            },
            "components": {"foundation": {}, "core": {}, "mode-zp5": {"version": 1}, "regamedll": {}, "mode-cfgx": {}}
        }))
        .unwrap();
        let items = vec![
            item("addons/amxmodx/data/lang/zp.txt", "mods", "mod"),
            item("sound/zp/extra.wav", "mods", "mod"),
            item("addons/amxmodx/configs/zp.cfg", "mods", "mod"),
            item("dlls/mp.dll", "mods", "mod"),
            item("liblist.gam", "mods", "mod"),
            item("addons/x/unlisted.txt", "mods", "mod"),
            item(RECORD, "mods", "mod"),
        ];
        let refs: Vec<&Item> = items.iter().collect();
        let mut rec = setup::record::Record::open(&g);
        let mut written = Vec::new();
        let Merged { missing, base, written: n, refused, failed } = merge_mods(&mut rec, &theirs, &refs, &mut |it, dest| {
            written.push(it.path.clone());
            std::fs::write(dest, "from the backup").map_err(|e| e.to_string())
        })
        .unwrap();
        assert!(failed.is_empty());
        assert_eq!(written, vec!["addons/amxmodx/data/lang/zp.txt", "sound/zp/extra.wav"]);
        assert_eq!((n, refused), (2, 4));
        // a settings file passed off as a mod file, and the dll, come from setup; liblist.gam
        // isn't setup's here, so Loner-Strike is repaired
        assert_eq!(missing, vec!["mode-cfgx".to_string(), "regamedll".to_string()]);
        assert!(base);
        assert_eq!(std::fs::read_to_string(g.join("addons/amxmodx/configs/zp.cfg")).unwrap(), "here");
        let rec = setup::record::Record::open(&g);
        // the target's own component and file stay; mode-zp5 is complete, the others aren't
        assert!(rec.installed("mode-x") && rec.ours("addons/amxmodx/configs/mine.cfg"));
        assert!(rec.installed("mode-zp5") && !rec.installed("regamedll") && !rec.installed("mode-cfgx"));
        // the player's own file was kept, to be put back if it's ever removed
        let info = &rec.data.files["addons/amxmodx/data/lang/zp.txt"];
        assert_eq!(std::fs::read_to_string(rec.dir.join(info.backup.as_ref().unwrap())).unwrap(), "the player's own");
        assert!(rec.data.files["sound/zp/extra.wav"].backup.is_none());
        assert_eq!(std::fs::read_to_string(g.join("liblist.gam")).unwrap(), "valve");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// No secret file here, under its old name or its new one, is ever replaced by a backup's:
    /// each is left out altogether, or is the join file, which `files` writes itself.
    #[test]
    fn live_secrets_arent_replaced() {
        use crate::gamesecrets::{FRIENDS, OWNER_PASSWORDS, RENAMED};
        let names = RENAMED.iter().flat_map(|(old, new, _)| [*old, *new]).chain([OWNER_PASSWORDS, "friends.old.ini", "panel_rcon.old2.ini", "friends.cfg"]);
        for n in names {
            let path = format!("{DATA}{n}");
            for p in [path.clone(), path.to_uppercase().replace(&DATA.to_uppercase(), DATA)] {
                assert!(runtime(&p) || is_join_file(&p), "{p}");
                assert!(checked(&item(&p, part_of(&p, false), "config")).is_none() || is_join_file(&p), "{p}");
                for kind in ["custom", "pack", "mod", "studio"] {
                    assert!(PARTS.iter().all(|(part, _)| checked(&item(&p, part, kind)).is_none()), "{p} as {kind}");
                }
            }
        }
        for n in [FRIENDS, "friends.json"] {
            assert!(is_join_file(&format!("{DATA}{n}")));
        }
        assert!(!is_join_file("friends.ini") && !is_join_file(&format!("{DATA}x/friends.ini")));
    }

    #[test]
    fn runtime_files_stay_behind() {
        for f in ["addons/amxmodx/logs/L0101.log", "maps/de_x.nav", "maps/de_x.lsv", "stats.json.part", "addons/amxmodx/data/gamemodes/status.json", "addons/amxmodx/data/gamemodes/stats.json", "addons/amxmodx/data/gamemodes/panel_rcon.txt", "addons/amxmodx/data/gamemodes/panel_rcon.ini", "addons/amxmodx/data/gamemodes/owner_passwords.ini", "addons/amxmodx/data/gamemodes/friends.cfg", "addons/amxmodx/data/gamemodes/seen.log.reading", "addons/amxmodx/data/gamemodes/content_status.json", "qconsole.log"] {
            assert!(runtime(f), "{f}");
        }
        for f in ["addons/amxmodx/data/gamemodes/global.cfg", "addons/amxmodx/data/gamemodes/admins.json", "addons/amxmodx/data/gamemodes/friends.json", "maps/de_x.bsp", "server.cfg"] {
            assert!(!runtime(f), "{f}");
        }
        assert_eq!(part_of("addons/amxmodx/configs/users.ini", false), "admins");
        assert_eq!(part_of("banned.cfg", false), "bans");
        assert_eq!(part_of("mapcycle.txt", false), "rotation");
        assert_eq!(part_of(&format!("{DATA}rotation_zp5.txt"), false), "rotation");
        assert_eq!(part_of(&format!("{DATA}global.cfg"), false), "settings");
        assert_eq!(part_of("addons/amxmodx/plugins/mine.amxx", false), "plugins");
        assert_eq!(part_of("addons/amxmodx/plugins/gm_core.amxx", true), "mods");
        assert_eq!(part_of("maps/de_x.bsp", false), "content");
    }

    #[test]
    fn secrets_lock_and_unlock() {
        let s = Secrets {
            discord: [("live".to_string(), "https://discord.com/api/webhooks/1/abc".to_string())].into_iter().collect(),
            tunnel_token: "token".into(),
            rcon: "rcon-pw".into(),
            join_password: "join".into(),
            hltv_password: "tv".into(),
            lines: [("server.cfg".to_string(), vec![(3, "rcon_password x".to_string())])].into_iter().collect(),
        };
        let sealed = seal(&s, "correct horse").unwrap();
        // nothing readable in the file
        let text = serde_json::to_string(&sealed).unwrap();
        assert!(!text.contains("rcon-pw") && !text.contains("discord"));
        assert_eq!(unseal(&sealed, "correct horse").unwrap(), s);
        assert_eq!(unseal(&sealed, "wrong horse").unwrap_err(), WRONG_PASSWORD);
        // two seals of the same secrets differ (fresh salt and nonce)
        let again = seal(&s, "correct horse").unwrap();
        assert!(again.salt != sealed.salt && again.nonce != sealed.nonce);
        // tampered with, or asking for an absurd amount of work
        let mut bad = sealed.clone();
        bad.data.replace_range(0..2, if &bad.data[0..2] == "00" { "01" } else { "00" });
        assert!(unseal(&bad, "correct horse").is_err());
        let mut greedy = sealed.clone();
        greedy.m_cost = 4_000_000;
        assert_eq!(unseal(&greedy, "correct horse").unwrap_err(), DAMAGED);
    }

    /// A small server folder: what Light and Everything included pack.
    #[test]
    fn light_and_full_pick_different_files() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backup-").unwrap();
        let g = root.join("srv").join("cstrike");
        let stock = root.join(".base").join("cstrike");
        put(&g, &format!("{DATA}global.cfg"), "bot_quota 5");
        put(&g, &format!("{DATA}stats.json"), "{}");
        put(&g, &format!("{DATA}my_plugins.json"), "[\"mine\"]");
        put(&g, "server.cfg", "hostname x");
        put(&g, "maps/custom.bsp", "bsp");
        put(&g, "maps/custom.nav", "nav");
        // what a plugin pack brought goes along, whatever its list claims besides
        put(&g, &format!("{DATA}plugin_packs.json"), r#"[{"id": "0", "name": "p", "plugins": ["mine"], "files": {"addons/amxmodx/configs/mine.ini": "0", "addons/amxmodx/configs/core.ini": "0"}}]"#);
        put(&g, "addons/amxmodx/configs/mine.ini", "x");
        put(&g, "addons/amxmodx/configs/core.ini", "x");
        put(&g, "maps/de_dust2.bsp", "valve");
        put(&stock, "maps/de_dust2.bsp", "valve");
        put(&g, "maps/fromgb.bsp", "gb");
        put(&g, "addons/amxmodx/plugins/mine.amxx", "amxx");
        put(&g, "addons/amxmodx/plugins/gm_core.amxx", "ours");
        put(&g, "addons/amxmodx/logs/L1.log", "log");
        put(&g, "dlls/mp.dll", "regamedll");
        put(&g, "liblist.gam", "ours");
        put(&g, "addons/amxmodx/configs/gm.cfg", "ours");
        put(&g, "addons/amxmodx/data/lang/gm.txt", "ours");
        put(&g, "addons/loner-strike/backup/liblist.gam", "valve");
        put(&g, "addons/loner-strike/record.json", r#"{"files": {"addons/amxmodx/plugins/gm_core.amxx": {}, "dlls/mp.dll": {}, "liblist.gam": {}, "addons/amxmodx/configs/gm.cfg": {}, "addons/amxmodx/data/lang/gm.txt": {}}, "components": {"foundation": 1, "core": 1}}"#);
        let known: HashSet<String> = ["maps/fromgb.bsp".to_string()].into_iter().collect();
        let parts = all_parts();
        let stock_dirs = vec![stock];
        let paths = |full: bool, parts: &[String]| -> Vec<(String, String, String)> {
            let mut v: Vec<_> = pick(&Pick { game_dir: &g, full, parts, stock: &stock_dirs, known: &known, own_game: false }).items.into_iter().map(|i| (i.path, i.part, i.kind)).collect();
            v.sort();
            v
        };
        let light = paths(false, &parts);
        let names: Vec<&str> = light.iter().map(|(p, _, _)| p.as_str()).collect();
        let (global, mine, packs) = (format!("{DATA}global.cfg"), format!("{DATA}my_plugins.json"), format!("{DATA}plugin_packs.json"));
        assert_eq!(names, vec!["addons/amxmodx/configs/mine.ini", global.as_str(), mine.as_str(), packs.as_str(), "addons/amxmodx/plugins/mine.amxx", "maps/custom.bsp", "server.cfg"]);
        assert!(light.iter().any(|(p, part, kind)| p == "addons/amxmodx/configs/mine.ini" && part == "plugins" && kind == "pack"));
        let full = paths(true, &parts);
        let names: Vec<&str> = full.iter().map(|(p, _, _)| p.as_str()).collect();
        for want in ["addons/loner-strike/record.json", "addons/amxmodx/data/lang/gm.txt", "maps/fromgb.bsp", "maps/custom.bsp"] {
            assert!(names.contains(&want), "{want}");
        }
        // program files and liblist.gam come from setup when restoring, so they aren't packed
        for never in ["maps/de_dust2.bsp", "maps/custom.nav", "addons/amxmodx/logs/L1.log", &format!("{DATA}stats.json") as &str, "dlls/mp.dll", "addons/amxmodx/plugins/gm_core.amxx", "liblist.gam", "addons/loner-strike/backup/liblist.gam", "addons/amxmodx/configs/gm.cfg"] {
            assert!(!names.contains(&never), "{never}");
        }
        assert!(full.iter().any(|(p, part, kind)| p == "addons/amxmodx/data/lang/gm.txt" && part == "mods" && kind == "mod"));
        // parts left out stay out
        let only: Vec<String> = vec!["settings".into()];
        assert!(paths(true, &only).iter().all(|(_, part, _)| part == "settings"));
        // the game itself, without Valve's files to compare with: CS 1.6's stock maps and wads
        // are known by name, so its own maps and wads are packed and Valve's aren't
        put(&g, "maps/de_dust2.txt", "valve");
        put(&g, "cstrike.wad", "valve");
        put(&g, "mine.wad", "wad");
        let own = pick(&Pick { game_dir: &g, full: true, parts: &parts, stock: &[], known: &known, own_game: true }).items;
        let has = |p: &str| own.iter().any(|i| i.path == p);
        assert!(has("maps/fromgb.bsp") && has("maps/custom.bsp") && has("mine.wad"));
        assert!(!has("maps/de_dust2.bsp") && !has("maps/de_dust2.txt") && !has("cstrike.wad"));
        // Condition Zero's aren't listed: only what came from downloads
        let cz = root.join("srv").join("czero");
        put(&cz, "maps/custom.bsp", "bsp");
        put(&cz, "maps/fromgb.bsp", "gb");
        let own = pick(&Pick { game_dir: &cz, full: true, parts: &parts, stock: &[], known: &known, own_game: true }).items;
        assert!(own.iter().any(|i| i.path == "maps/fromgb.bsp") && !own.iter().any(|i| i.path == "maps/custom.bsp"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Everything made in the studios, backed up and restored to an empty server: the same files.
    #[test]
    fn creations_round_trip() {
        use crate::creations::{Dirs, Place, KIND, PART};
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupmade-").unwrap();
        let (from, to) = (root.join("a").join("cstrike"), root.join("b").join("cstrike"));
        let gm = "addons/amxmodx/configs/gamemodes";
        let files: Vec<(String, &str)> = vec![
            (format!("{gm}/weapons.ini"), "; mine\n[plasma]\nname = Плазма\nmodel_v = models/my/v_plasma.mdl\nsnd_fire = my/plasma.wav\nhud = sprites/my/plasma.spr\n; >>> from mod-7 (shared weapons: Loner-Strike adds and removes this block)\n; types: gb7_laser\n; files: models/lsw/gb7/v.mdl\n; wrote: models/lsw/gb7/v.mdl\n[gb7_laser]\nname = Laser\nmodel_v = models/lsw/gb7/v.mdl\n; <<< end mod-7\n"),
            (format!("{gm}/classes.ini"), "[scout]\nname = 侦察兵\nmodel = myscout\nweapons = lsw:plasma\nsnd_pick = my/pick.wav\n"),
            (format!("{gm}/creatures.ini"), "[crawler]\nbase = zombie\nname = Żmija\nmodel = models/my/crawler.mdl\nsnd_idle = my/hiss.wav\n"),
            (format!("{gm}/waves.ini"), "[laststand]\nwave 1 = crawler 10\n"),
            (format!("{gm}/mymode.weapons.ini"), "plasma 3000 any buy\n"),
            (format!("{gm}/mymode.classes.ini"), "pick = menu\nscout any\n"),
            ("models/my/v_plasma.mdl".into(), "v"),
            ("models/my/crawler.mdl".into(), "c"),
            ("models/my/crawlert.mdl".into(), "textures"),
            ("models/lsw/gb7/v.mdl".into(), "l"),
            ("models/player/myscout/myscout.mdl".into(), "p"),
            ("models/player/myscout/myscoutT.mdl".into(), "pt"),
            ("sound/my/plasma.wav".into(), "s"),
            ("sound/my/pick.wav".into(), "k"),
            ("sound/my/hiss.wav".into(), "h"),
            ("sprites/my/plasma.spr".into(), "spr"),
            ("sprites/weapon_lsw_plasma.txt".into(), "hud"),
            // hints on one of Valve's own maps, and on one that's downloaded again
            ("maps/de_dust2.lsh".into(), "lsh 1\ncamp 1 2 3\n"),
            ("maps/fromgb.lsh".into(), "lsh 1\ncamp 4 5 6\n"),
        ];
        for (rel, body) in &files {
            put(&from, rel, body);
        }
        put(&from, "models/unused.mdl", "x");
        put(&from, "maps/de_dust2.bsp", "valve");
        let known: HashSet<String> = ["maps/fromgb.lsh".to_string(), "models/my/crawler.mdl".to_string()].into();
        // (the game's own folder, where nothing else tells people's models from Valve's, and a server's)
        for own_game in [true, false] {
            let _ = std::fs::remove_dir_all(&to);
            let items = pick(&Pick { game_dir: &from, full: false, parts: &all_parts(), stock: &[], known: &known, own_game }).items;
            assert_eq!(items.iter().any(|i| i.path == "models/unused.mdl"), !own_game);
            let m = Manifest { format: FORMAT.into(), version: VERSION, game: "cstrike".into(), content: "light".into(), parts: all_parts(), files: items, ..Default::default() };
            let file = root.join(format!("x.{EXT}"));
            write_backup(&file, &mut [Planned { manifest: m, config: HashMap::new(), game_dir: from.clone(), odd_names: 0, stripped: BTreeMap::new() }], None).unwrap();
            let opened = open_backup(&file).unwrap();
            let (prefix, m) = &opened.sources[0];
            let mut r = opened.reader().unwrap();
            let mut made = Vec::new();
            for it in &m.files {
                assert_eq!(checked(it), Some(it.part.as_str()), "{it:?}");
                if it.kind == KIND {
                    made.push(it);
                } else {
                    r.copy(&zip_name(prefix, it), &to.join(&it.path), it.size).unwrap();
                }
            }
            assert!(made.iter().all(|i| i.part == PART));
            let app = root.join("app");
            let dirs = Dirs { graphs: app.join("g"), snippets: app.join("s"), library: app.join("l"), community: app.join("c"), plugins: app.join("p"), skins: app.join("k") };
            let none = HashSet::new();
            let d = restore_made(&Place { gdir: &to, dirs: &dirs, own_game, builds_here: false, setups: &none, plugins: &none, build: &|_| Ok(()) }, prefix, &made, &mut r);
            assert!(d.failed.is_empty() && d.notes.is_empty() && d.refused == 0, "{d:?}");
            for (rel, body) in &files {
                assert_eq!(std::fs::read_to_string(to.join(rel)).ok().as_deref(), Some(*body), "{rel} (own game: {own_game})");
            }
            // left out of the restore, or of the backup: none of it
            let some: Vec<String> = vec!["settings".into()];
            let items = pick(&Pick { game_dir: &from, full: true, parts: &some, stock: &[], known: &known, own_game }).items;
            assert!(!items.iter().any(|i| i.kind == KIND));
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A real backup and restore of one local server onto another, through the app's own plan, file
    /// and restore job, comparing every file. Everything's under LS_BR (with LS_APP_DIR in it): `src`
    /// and `dst-<content>` are two copies of a server folder, and what people make is added to
    /// `src` here. LS_BR=<folder> LS_APP_DIR=<folder>/app LS_BR_CONTENT=light|full|game|nosecrets
    /// (game: as a backup of the player's own game, onto another folder as theirs)
    /// cargo test real_backup_and_restore -- --ignored --nocapture
    #[test]
    #[ignore]
    fn real_backup_and_restore() {
        use crate::tools::{studio, weapons};
        let Some(root) = std::env::var_os("LS_BR").map(PathBuf::from) else { return };
        let own = std::env::var("LS_BR_CONTENT").is_ok_and(|c| c == "game");
        let content = std::env::var("LS_BR_CONTENT").unwrap_or_else(|_| "light".into());
        let app = crate::sys::app_dir();
        assert!(app.starts_with(&root), "{} isn't under {}", app.display(), root.display());
        let dst = root.join(format!("dst-{content}"));
        let (from, to) = (root.join("src/cstrike"), dst.join("cstrike"));
        assert!(from.join("liblist.gam").is_file() && to.join("liblist.gam").is_file());
        let entry = |id: &str, dir: &Path, port: u16| -> Entry { serde_json::from_value(json!({"id": id, "name": id, "game": "cstrike", "port": port, "dir": dir, "kind": if cfg!(windows) { "windows" } else { "linux" }, "bottle": null, "ready": true})).unwrap() };
        servers::edit(|l| {
            l.clear();
            l.push(entry("brsrc", &root.join("src"), 27091));
            l.push(entry("brdst", &dst, 27092));
        })
        .unwrap();
        // what someone made: a weapon (with logic), a class, a creature, waves, hints, a Studio mode
        let gm = "addons/amxmodx/configs/gamemodes";
        let logic = studio::graph::parse(&weapons::template_logic("shock_rifle", "my_shock").unwrap().to_string()).unwrap();
        let mut mode = studio::graph::parse(include_str!("../../ui/src/views/tools/studio/templates/team-dm.graph.json")).unwrap();
        mode.mode.id = "br_mode".into();
        mode.mode.name = "Мой режим".into();
        // (the same one every run: it is built over itself)
        mode.mode.uid = "5c0f5f4e-6a53-4c1b-9d0e-3f6f0f4b7a11".into();
        let made: Vec<(String, &str)> = vec![
            (format!("{gm}/weapons.ini"), "; mine\n[my_shock]\nname = Плазма\nclass = rifle\nbase = ak47\nmodel_v = models/my/v_shock.mdl\nsnd_fire = my/shock.wav\n"),
            (format!("{gm}/classes.ini"), "[scout]\nname = 侦察兵\nmodel = myscout\nweapons = lsw:my_shock\nsnd_pick = my/pick.wav\n"),
            (format!("{gm}/creatures.ini"), "[crawler]\nbase = zombie\nname = Żmija\nmodel = models/my/crawler.mdl\n"),
            (format!("{gm}/waves.ini"), "[laststand]\nwave 1 = crawler 10\n"),
            (format!("{gm}/br_mode.weapons.ini"), "my_shock 3000 any buy\n"),
            (format!("{gm}/br_mode.classes.ini"), "pick = menu\nscout any\n"),
            ("models/my/v_shock.mdl".into(), "v"),
            ("models/my/crawler.mdl".into(), "c"),
            ("models/player/myscout/myscout.mdl".into(), "p"),
            ("sound/my/shock.wav".into(), "s"),
            ("sound/my/pick.wav".into(), "k"),
            ("maps/de_dust2.lsh".into(), "lsh 1\ncamp 1 2 3 yaw=90\nbase 64 64 0 yaw=90 w=192 l=256\n"),
            ("maps/bb_aztec.lsh".into(), "lsh 1\nbase 1 2 3\n"),
        ];
        // (a setting of the mode's a host changed)
        let values = "addons/amxmodx/data/studio_settings/br_mode.cfg".to_string();
        let changed = studio::settings::clean_values("lsm_br_mode_kills \"7\"\n");
        for (rel, body) in &made {
            put(&from, rel, body);
        }
        put(&from, &values, &changed);
        // Plugin Studio's source: the player's, in the app's folder
        let source_file = app.join("plugin-studio/my-plugins/br_tool.sma");
        std::fs::create_dir_all(source_file.parent().unwrap()).unwrap();
        std::fs::write(&source_file, "#include <amxmodx>\n// Привет\npublic plugin_init() register_plugin(\"br\", \"1\", \"me\")\n").unwrap();
        std::fs::create_dir_all(studio::graphs_dir()).unwrap();
        for g in [&logic, &mode] {
            std::fs::write(studio::graphs_dir().join(format!("{}.graph.json", g.mode.id)), serde_json::to_vec_pretty(g).unwrap()).unwrap();
        }
        studio::build_weapon_logic(&entry("brsrc", &root.join("src"), 27091).install(), &from, &logic).unwrap();
        let plugin = studio::gen::plugin_name("br_mode");
        studio::register_mode(&from.join("addons/amxmodx/configs"), &mode, &plugin).unwrap();
        std::fs::copy(from.join(format!("addons/amxmodx/plugins/{}.amxx", studio::gen::plugin_name(&logic.mode.id))), from.join(format!("addons/amxmodx/plugins/{plugin}.amxx"))).unwrap();

        // both have a join password of their own
        let nosecrets = content == "nosecrets";
        for (dir, pw) in [(&from, "SrcJoin12"), (&to, "DstJoin34")] {
            servers::write_join(&dir.join(DATA), "br", pw, false, false).unwrap();
        }

        // the backup, as Back up makes it
        let st: Shared = Arc::new(crate::server::AppState {
            current: std::sync::RwLock::new(None),
            hosts: Default::default(),
            lan_hosts: Default::default(),
            token: Default::default(),
            app: std::sync::OnceLock::new(),
            phone: Mutex::new(crate::app_api::Phone::default()),
        });
        let mut src = source(&st, "brsrc").unwrap();
        if own {
            src = Source { id: "local:cstrike".into(), name: "Your game (CS 1.6)".into(), game: "cstrike".into(), game_dir: from.clone(), entry: None };
        }
        let mut p = plan(&st, &src, content == "full", &all_parts(), true).unwrap();
        println!("backup: {} files, {} bytes, components {:?}, odd names {}", p.manifest.files.len(), p.manifest.bytes, p.manifest.components, p.odd_names);
        let mut secrets = gather_secrets(&src);
        secrets.lines = std::mem::take(&mut p.stripped);
        if !secrets.is_empty() {
            p.manifest.secrets = Some(seal(&secrets, "br-password").unwrap());
        }
        let file = root.join(format!("br-{content}.{EXT}"));
        let (bytes, gone) = write_backup(&file, &mut [p], None).unwrap();
        // no password in it as plain text
        let mut z = zip::ZipArchive::new(std::fs::File::open(&file).unwrap()).unwrap();
        for i in 0..z.len() {
            let mut f = z.by_index(i).unwrap();
            let mut b = Vec::new();
            if f.size() < 1 << 20 && f.read_to_end(&mut b).is_ok() {
                for pw in ["SrcJoin12", "pw-test"] {
                    assert!(!b.windows(pw.len()).any(|w| w == pw.as_bytes()), "{:?} has {pw}", f.name());
                }
            }
        }
        println!("wrote {bytes} bytes, left out {gone:?}");
        // another computer: no graphs or plugin sources there
        let mut graphs = Vec::new();
        let source_text = std::fs::read(&source_file).unwrap();
        std::fs::remove_file(&source_file).unwrap();
        for g in [&logic, &mode] {
            let p = studio::graphs_dir().join(format!("{}.graph.json", g.mode.id));
            graphs.push((p.clone(), std::fs::read(&p).unwrap()));
            std::fs::remove_file(&p).unwrap();
        }
        let hashes = |dir: &Path| -> BTreeMap<String, String> {
            let mut v = BTreeMap::new();
            let mut dirs = vec![dir.to_path_buf()];
            while let Some(d) = dirs.pop() {
                for e in std::fs::read_dir(&d).unwrap().flatten() {
                    if e.path().is_dir() {
                        dirs.push(e.path());
                    } else {
                        v.insert(e.path().strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/"), setup::fetch::sha256(&e.path()).unwrap_or_default());
                    }
                }
            }
            v
        };
        let before = hashes(&to);

        // the restore, as Restore does it
        let opened = open_backup(&file).unwrap();
        let m = opened.sources[0].1.clone();
        OPENED.lock().unwrap().get_or_insert_with(HashMap::new).insert("br".into(), (1, Arc::new(opened)));
        if own {
            // (as start_restore does for "game", with this folder instead of the one Steam has)
            let opened = OPENED.lock().unwrap().as_ref().unwrap()["br"].1.clone();
            let install = Install { dedicated: false, ..entry("brdst", &dst, 27092).install() };
            let secrets = m.secrets.as_ref().map(|x| unseal(x, "br-password").unwrap());
            let local = Arc::new(Game::with_app_dir(&dst, "cstrike", &app));
            let r = Restore { st: st.clone(), plugin_code: true, update_mods: false, prefix: opened.sources[0].0.clone(), opened, m: m.clone(), parts: all_parts(), secrets, target: Target::Game(install), res: crate::setup_api::resources_for(&st).unwrap(), notes: vec![], local: Some(local) };
            let (kind, steps) = r.steps();
            setup::start_job_for(kind, None, steps, move |job| r.run(job)).unwrap();
        } else {
            let req: RestoreReq = serde_json::from_value(json!({"file": "br", "target": "server", "server": "brdst", "parts": all_parts(), "password": if nosecrets { "" } else { "br-password" }, "skip_secrets": nosecrets, "plugin_code": true, "update_mods": false})).unwrap();
            let r = start_restore(&st, req).unwrap();
            assert!(r["error"].is_null(), "{r}");
        }
        while setup::current().state == "running" {
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        let job = setup::current();
        println!("restore: {} {:?}", job.state, job.error);
        for n in &job.notes {
            println!("  note: {n}");
        }
        println!("modes to build again: {:?}", job.to_build);
        let (a, b) = (hashes(&from), hashes(&to));
        let listed: HashSet<String> = m.files.iter().map(|i| i.path.clone()).collect();
        let (mut same, mut differ, mut missing) = (0, vec![], vec![]);
        for i in m.files.iter().filter(|i| !i.path.starts_with("studio/")) {
            match (a.get(&i.path), b.get(&i.path)) {
                (Some(x), Some(y)) if x == y => same += 1,
                (_, None) => missing.push(format!("{} ({}, {})", i.path, i.part, i.kind)),
                _ => differ.push(format!("{} ({}, {})", i.path, i.part, i.kind)),
            }
        }
        println!("in the backup: {same} the same, {} differ, {} missing", differ.len(), missing.len());
        for x in differ.iter().take(40) {
            println!("  differs: {x}");
        }
        for x in missing.iter().take(40) {
            println!("  missing: {x}");
        }
        for (k, v) in &b {
            if !listed.contains(k) && before.get(k) != Some(v) {
                println!("  also written: {k}");
            }
        }
        for k in before.keys().filter(|k| !b.contains_key(*k)) {
            println!("  gone: {k}");
        }
        for (k, v) in &a {
            if !listed.contains(k) && b.get(k) != Some(v) && before.get(k) != Some(v) {
                println!("  not in the backup, differs: {k}");
            }
        }
        assert_eq!(job.state, "done");
        // the join password: the backup's with its passwords, else the one that was there
        let e = servers::get("brdst").unwrap();
        let cfg = std::fs::read_to_string(to.join(DATA).join("friends.cfg")).unwrap();
        let (is, isnt) = if nosecrets { ("DstJoin34", "SrcJoin12") } else { ("SrcJoin12", "DstJoin34") };
        assert!(own || servers::join_password(&e) == is, "{}", servers::join_password(&e));
        assert!(own || cfg.contains(&format!("sv_password \"{is}\"")) && !cfg.contains(isnt), "{cfg}");
        println!("the join password is right");
        for (rel, _) in &made {
            assert!(a.contains_key(rel) && a.get(rel) == b.get(rel), "{rel}");
        }
        for (p, bytes) in &graphs {
            let v = |b: &[u8]| serde_json::from_slice::<Value>(b).unwrap();
            assert_eq!(std::fs::read(p).ok().map(|b| v(&b)), Some(v(bytes)), "{}", p.display());
        }
        let ini = |d: &Path| std::fs::read_to_string(d.join(crate::creations::LOGIC)).unwrap_or_default();
        assert!(ini(&from).contains("my_shock") && ini(&from) == ini(&to), "{} / {}", ini(&from), ini(&to));
        assert!(to.join(format!("addons/amxmodx/plugins/{}.amxx", studio::gen::plugin_name(&logic.mode.id))).is_file(), "the weapon's logic is built");
        assert_eq!(std::fs::read_to_string(to.join(&values)).ok(), Some(changed), "the mode's changed setting");
        // a server's backup has no plugin sources: they're the player's
        assert_eq!(std::fs::read(&source_file).ok(), own.then_some(source_text), "Plugin Studio's source");
        // the mode itself is code, so it's built again here: said so, with how
        assert!(!studio::installed(&to, "br_mode"));
        let want = crate::creations::ToBuild { id: "br_mode".into(), name: mode.mode.name.clone(), how: if own { "build" } else { "studio" } };
        assert_eq!(job.to_build, vec![want]);
        // the copy kept of what was there is never touched
        assert!(app.join("servers.json").is_file());
    }

    #[test]
    fn backup_file_round_trip() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "backupzip-").unwrap();
        let g = root.join("cstrike");
        put(&g, &format!("{DATA}global.cfg"), "bot_quota 5");
        put(&g, "maps/custom.bsp", "bsp");
        let items = pick(&Pick { game_dir: &g, full: false, parts: &all_parts(), stock: &[], known: &HashSet::new(), own_game: false }).items;
        let m = Manifest { format: FORMAT.into(), version: VERSION, game: "cstrike".into(), content: "light".into(), parts: all_parts(), files: items, ..Default::default() };
        let one = Planned { manifest: m.clone(), config: HashMap::new(), game_dir: g.clone(), odd_names: 0, stripped: BTreeMap::new() };
        let two = Planned { manifest: m, config: HashMap::new(), game_dir: g.clone(), odd_names: 0, stripped: BTreeMap::new() };
        let file = root.join(format!("x.{EXT}"));
        let prefs = AppPrefs { mute_joins: true, smart_chat: true, ..Default::default() };
        write_backup(&file, &mut [one, two], Some(&prefs)).unwrap();
        let opened = open_backup(&file).unwrap();
        assert_eq!(opened.sources.len(), 2);
        assert_eq!(opened.prefs, Some(prefs), "the app preferences come back as they went in");
        let (prefix, m) = &opened.sources[1];
        assert_eq!(prefix, "sources/1/");
        let it = m.files.iter().find(|i| i.path == "maps/custom.bsp").unwrap();
        let mut r = opened.reader().unwrap();
        let out = root.join("out").join("custom.bsp");
        r.copy(&zip_name(prefix, it), &out, it.size).unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "bsp");
        // an old setup file opens as a backup of the game
        let legacy = root.join("old.json");
        std::fs::write(&legacy, json!({"format": LEGACY, "version": 1, "game": "czero", "components": ["mode-zp5"], "files": {"global.cfg": "x", "../evil.cfg": "y"}}).to_string()).unwrap();
        let old = open_backup(&legacy).unwrap();
        let (_, m) = &old.sources[0];
        assert_eq!((m.game.as_str(), m.source.as_str(), m.files.len()), ("czero", "game", 1));
        assert!(open_backup(&root.join("out").join("custom.bsp")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}

use std::time::Duration;

// ---- daily backups of servers on Linux machines ------------------------------------------
//
// A server on a VPS keeps its bans, admins and settings on the VPS: if the machine is lost,
// so are they. Once a day, while the app is open, each one gets a light backup (no passwords
// or webhooks: those need a password to be packed) in the app's folder, backups/auto/<id>/,
// the newest seven kept. A day missed while the app was closed is caught up when it opens.

/// How many daily backups are kept for each server
const AUTO_KEEP: usize = 7;

pub fn auto_dir() -> PathBuf {
    crate::localdata::dir("backups").join("auto")
}

/// A server's daily backups, newest first: (path, when, bytes).
fn auto_backups_of(id: &str) -> Vec<(PathBuf, std::time::SystemTime, u64)> {
    let mut v: Vec<(PathBuf, std::time::SystemTime, u64)> = std::fs::read_dir(auto_dir().join(id))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == EXT))
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            Some((e.path(), m.modified().ok()?, m.len()))
        })
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v
}

/// One server's daily backup now; older ones past AUTO_KEEP removed.
fn auto_backup(st: &Shared, id: &str) -> Result<PathBuf, String> {
    let src = source(st, id)?;
    let mut planned = vec![plan(st, &src, false, &clean_parts(&[]), true)?];
    let dir = auto_dir().join(id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Couldn't make the backups folder ({e})."))?;
    let path = dir.join(format!("{}-{}.{EXT}", id, crate::sys::stamp()));
    write_backup(&path, &mut planned, None)?;
    for (old, _, _) in auto_backups_of(id).into_iter().skip(AUTO_KEEP) {
        let _ = std::fs::remove_file(old);
    }
    Ok(path)
}

/// Every hour: each Linux server whose newest daily backup is a day old (or missing), and
/// whose machine answers, backed up. Off in Settings: nothing.
pub fn auto_backup_loop(st: Shared) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(move || loop {
            // (a while after opening first: setup checks and syncs come first)
            std::thread::sleep(Duration::from_secs(10 * 60));
            if !crate::app_api::load_settings().no_auto_backups {
                for e in servers::load().into_iter().filter(|e| e.ready && e.remote.is_some()) {
                    let due = auto_backups_of(&e.id).first().map_or(true, |(_, at, _)| at.elapsed().map_or(true, |d| d > Duration::from_secs(23 * 3600)));
                    if !due || restoring_server(&e.id) || crate::setup::current().state == "running" {
                        continue;
                    }
                    if let Err(why) = auto_backup(&st, &e.id) {
                        crate::diagnostics::log_error("daily backup", &format!("{}: {why}", e.name));
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(50 * 60));
        });
    });
}

/// What the daily backups have: the folder, and each Linux server's newest one.
async fn api_auto() -> Reply {
    let each: Vec<Value> = servers::load()
        .into_iter()
        .filter(|e| e.ready && e.remote.is_some())
        .map(|e| {
            let all = auto_backups_of(&e.id);
            let newest = all.first().and_then(|(_, at, bytes)| Some(json!({"at": at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs(), "bytes": bytes})));
            json!({"id": e.id, "name": e.name, "newest": newest, "count": all.len()})
        })
        .collect();
    answer(Ok(json!({"ok": true, "on": !crate::app_api::load_settings().no_auto_backups, "dir": auto_dir().to_string_lossy(), "servers": each})))
}
