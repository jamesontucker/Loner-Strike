//! Dedicated servers: Valve's Half-Life Dedicated Server (HLDS), downloaded with
//! SteamCMD and set up like the player's own game, each with its own modes,
//! settings, maps, admins and port. The panel switches between "My game" and
//! any server (AppState::set_game).
//!
//! On a Mac the server is the Windows HLDS, run through CrossOver like the game
//! (Valve makes no Mac server); its folder sits in the game's bottle, under
//! C:\Loner-Strike Servers. SteamCMD itself runs natively (Valve's Mac build).

use crate::game::Game;
use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::setup::{self, Job};
use crate::steam::Install;
use crate::sys;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get as route_get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) const CROSSOVER_WINE: &str = "/Applications/CrossOver.app/Contents/SharedSupport/CrossOver/bin/wine";

/// The dedicated server program in a server folder: Valve's Linux server on Linux (servers on
/// this computer, the hidden ones behind map learning, the map simulator and Studio's test runs),
/// the Windows one elsewhere (through CrossOver on a Mac).
pub(crate) fn hlds_in(dir: &Path) -> PathBuf {
    dir.join(HLDS)
}

/// Its file name (hlds_linux, hlds.exe)
pub(crate) const HLDS: &str = if crate::gamebin::LINUX { "hlds_linux" } else { "hlds.exe" };

/// A command that starts the dedicated server in `dir` (its arguments, folder and output are
/// the caller's): CrossOver's wine with the bottle for the Mac's Windows server, the program
/// itself on Windows and Linux. On Linux it finds its own libraries in its folder
/// (LD_LIBRARY_PATH, as hlds_run sets it) and Steam's steamclient.so in ~/.steam/sdk32.
pub(crate) fn hlds_command(kind: &str, bottle: Option<&str>, dir: &Path, game: &str, quiet_wine: bool) -> Result<std::process::Command, String> {
    let hlds = hlds_in(dir);
    steam_appid_file(dir, game);
    // (Windows: its windowless copy, with no console window of its own: windowless_hlds)
    #[cfg(windows)]
    if kind != "crossover" {
        return Ok(sys::command(windowless_hlds(dir)));
    }
    if kind == "crossover" {
        let mut c = sys::command(CROSSOVER_WINE);
        let win = windows_path(&hlds).ok_or_else(|| crate::i18n::Msg::new("servers.serverHasInsideGames", "The server has to be inside the game's CrossOver bottle.").en())?;
        c.arg("--bottle").arg(bottle.unwrap_or("Steam")).arg(win);
        if quiet_wine {
            c.env("WINEDEBUG", "-all");
        }
        return Ok(c);
    }
    #[cfg(target_os = "linux")]
    {
        return Ok(linux_program(&hlds, dir));
    }
    #[allow(unreachable_code)]
    Ok(sys::command(&hlds))
}

/// The windowless copy of a server folder's hlds.exe that Windows starts (windowless_hlds).
pub(crate) const HLDS_WINDOWLESS: &str = "hlds-windowless.exe";

/// The programs a server's process can be: its hlds (hlds_linux) and, on Windows, the windowless
/// copy it's started as (a server started by an older version ran hlds.exe itself).
pub(crate) fn hlds_programs(dir: &Path) -> Vec<PathBuf> {
    if cfg!(windows) {
        vec![dir.join(HLDS_WINDOWLESS), hlds_in(dir)]
    } else {
        vec![hlds_in(dir)]
    }
}

/// hlds.exe (Valve's, and ReHLDS's from its source) is a windowed program that makes its own
/// console window: its text console calls AllocConsole and then brings that window to the top
/// (SetWindowPos with SWP_SHOWWINDOW). So CREATE_NO_WINDOW, which only applies to console
/// programs, doesn't keep it off the desktop, and a hidden start (SW_HIDE) is undone a moment later.
/// That window was the black "Console" over the app for Career's hidden server and every hosted
/// one, which a player closes, ending the match (r62 Windows bench, finding 2).
///
/// The same program marked as a console program (the PE header's subsystem, 2 to 3; nothing else
/// changes) and started with CREATE_NO_WINDOW gets a console with no window before its first
/// line runs: its AllocConsole fails as it already has one (which its code allows), the window it
/// looks for to bring up isn't there, typed input is never read (Loner-Strike's ReHLDS and Valve's
/// hlds both take no console as nothing typed) and its console writes go to the output it's given,
/// the server's log (WriteFile to its standard output). The app talks to its servers over RCON and
/// shows their console from qconsole.log and that log (Host › the server's Console).
///
/// The copy sits next to hlds.exe (its DLLs are found the same way) and is made again whenever
/// hlds.exe changes (an engine update). Any problem making it (a read-only folder, the copy in use
/// by a server that's still running with an older one): hlds.exe itself, with its window.
#[cfg(windows)]
pub(crate) fn windowless_hlds(dir: &Path) -> PathBuf {
    let hlds = hlds_in(dir);
    let copy = dir.join(HLDS_WINDOWLESS);
    let Ok(bytes) = std::fs::read(&hlds) else { return hlds };
    let Some(want) = console_subsystem(&bytes) else { return hlds };
    if std::fs::read(&copy).is_ok_and(|b| b == want) {
        return copy;
    }
    let tmp = dir.join(format!("{HLDS_WINDOWLESS}.part"));
    if std::fs::write(&tmp, &want).is_ok() && std::fs::rename(&tmp, &copy).is_ok() {
        return copy;
    }
    let _ = std::fs::remove_file(&tmp);
    hlds
}

/// A Windows program's bytes marked as a console program (IMAGE_SUBSYSTEM_WINDOWS_CUI), from a
/// windowed one (IMAGE_SUBSYSTEM_WINDOWS_GUI) or one that's a console program already. None when
/// it isn't a PE file, or is neither.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn console_subsystem(bytes: &[u8]) -> Option<Vec<u8>> {
    let u16_at = |i: usize| bytes.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let pe = bytes.get(0x3c..0x40).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)?;
    if bytes.get(..2) != Some(&b"MZ"[..]) || bytes.get(pe..pe + 4) != Some(&b"PE\0\0"[..]) {
        return None;
    }
    // the optional header (after the 4-byte signature and the 20-byte file header), PE32 or PE32+;
    // Subsystem is at the same offset in both
    let opt = pe + 24;
    if !matches!(u16_at(opt)?, 0x10b | 0x20b) {
        return None;
    }
    let at = opt + 68;
    match u16_at(at)? {
        2 | 3 => {
            let mut out = bytes.to_vec();
            out[at..at + 2].copy_from_slice(&3u16.to_le_bytes());
            Some(out)
        }
        _ => None,
    }
}

/// One of Valve's Linux server programs in a server folder (hlds_linux, hltv): runnable, finding
/// its own libraries in its folder (LD_LIBRARY_PATH, as hlds_run sets it) and Steam's
/// steamclient.so in ~/.steam/sdk32.
#[cfg(target_os = "linux")]
pub(crate) fn linux_program(program: &Path, dir: &Path) -> std::process::Command {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = std::fs::metadata(program) {
        if m.permissions().mode() & 0o111 == 0 {
            let _ = std::fs::set_permissions(program, std::fs::Permissions::from_mode(m.permissions().mode() | 0o755));
        }
    }
    linux_steamclient();
    let mut c = sys::command(program);
    let mut libs = vec![dir.to_path_buf()];
    // (the person's own, never the AppImage's: sys::host_var)
    if let Some(old) = sys::host_var("LD_LIBRARY_PATH") {
        libs.extend(std::env::split_paths(&old));
    }
    if let Ok(joined) = std::env::join_paths(libs) {
        c.env("LD_LIBRARY_PATH", joined);
    }
    c
}

/// The game's Steam app id in steam_appid.txt next to the server, before it starts. The engine
/// writes it itself, but only once Steam has already been asked: without one there the first
/// start of every new server folder ends "Unable to initialize Steam." and the next start works.
/// On Linux it crashes (Ubuntu 22.04 and SteamOS 3.9, 2026-11-24); Windows' hlds.exe (and the
/// Mac's, under CrossOver) shows a "Fatal error - Dedicated server" box and sits behind it until
/// it's ended, which the freeze watcher only did two minutes later (Windows 10, 2026-12-03).
fn steam_appid_file(dir: &Path, game: &str) {
    let id = if game == "czero" { "80" } else { "10" };
    let p = dir.join("steam_appid.txt");
    if std::fs::read_to_string(&p).map(|t| t.trim() != id).unwrap_or(true) {
        let _ = std::fs::write(&p, format!("{id}\n"));
    }
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
/// The -game of a server's start options (cstrike when it has none)
pub(crate) fn game_in_args(args: &[String]) -> &str {
    args.iter().position(|a| a == "-game").and_then(|i| args.get(i + 1)).map(String::as_str).unwrap_or("cstrike")
}

/// The Linux server loads Steam's 32-bit steamclient.so from ~/.steam/sdk32 (the Steam client
/// keeps one there; else SteamCMD's own copy is linked in, as on a VPS).
#[cfg(target_os = "linux")]
fn linux_steamclient() {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else { return };
    let sdk = home.join(".steam/sdk32");
    if sdk.join("steamclient.so").exists() {
        return;
    }
    let ours = steamcmd_dir().join("linux32/steamclient.so");
    if ours.is_file() && std::fs::create_dir_all(&sdk).is_ok() {
        let _ = std::os::unix::fs::symlink(&ours, sdk.join("steamclient.so"));
    }
}
/// Where servers went before they moved into Loner-Strike/Servers (still recognised)
const FOLDER: &str = "Loner-Strike Servers";
/// The player's own game hosts on 27015, so servers start above it and never clash
const FIRST_PORT: u16 = 27016;
/// Restarts after a crash before giving up (within CRASH_WINDOW)
const MAX_RESTARTS: usize = 3;
const CRASH_WINDOW: Duration = Duration::from_secs(600);

// ---- the list of servers ---------------------------------------------------------

fn is_default_botvoice(b: &crate::botvoice::linux::Settings) -> bool {
    *b == crate::botvoice::linux::Settings::default()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub id: String,
    pub name: String,
    /// "cstrike" or "czero"
    pub game: String,
    pub port: u16,
    /// The server's folder (hlds.exe and the game folder inside)
    pub dir: PathBuf,
    /// "crossover" (Mac), "windows" or "linux", like the game it was made from
    pub kind: String,
    pub bottle: Option<String>,
    /// "lan": this network only; "unlisted": anyone with the address; "listed": in Steam's server browser
    #[serde(default = "default_visibility")]
    pub visibility: String,
    #[serde(default = "default_map")]
    pub map: String,
    #[serde(default = "default_slots")]
    pub maxplayers: u32,
    /// false until setup has finished
    #[serde(default)]
    pub ready: bool,
    /// a server folder the player already had: never deleted, only forgotten
    #[serde(default)]
    pub imported: bool,
    /// HLTV spectator relay (hltv.rs)
    #[serde(default)]
    pub hltv: crate::hltv::Settings,
    /// Advanced Bot Interaction: the bots hear what people say on voice (voice.rs)
    #[serde(default)]
    pub voice: crate::voice::Settings,
    /// The trained chatty model runs on a Linux server's machine for its bots (smartchat/linux.rs)
    #[serde(default)]
    pub chatty: crate::smartchat::linux::Settings,
    /// Bot voices on a Linux server's machine: the voice pack and live lines (botvoice/linux.rs)
    #[serde(default, skip_serializing_if = "is_default_botvoice")]
    pub botvoice: crate::botvoice::linux::Settings,
    /// a daily restart at a set time (the Schedule tab of Server extras)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restart: Option<DailyRestart>,
    /// On another machine (a Linux VPS) over SSH; `dir` is then this computer's copy of
    /// its Loner-Strike files (where plugins are compiled), uploaded after changes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<crate::remote::RemoteInfo>,
    /// A Linux server: folders on its machine its game may read besides its own (the owner's maps or
    /// content kept elsewhere), whole paths, given to its fence as read-only (remote::GAME_JAIL). The
    /// owner's choice, never read from the server's folder (a link the game makes there widens nothing)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_folders: Vec<String>,
    /// the server's folder looked at once (2.0) for links to folders elsewhere, which the fence used to
    /// follow: offered as suggested_folders, never allowed by themselves
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub extra_folders_checked: bool,
    /// folders found linked from the server's folder at that look: shown in its settings ("allow
    /// them?"); they become extra_folders only when the owner says so (a hacked game could have made them)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggested_folders: Vec<String>,
    /// links found at that look the game can't follow any more and that can't be allowed (into the
    /// home folder, a system folder, another server's...): said in its settings, so a map that no
    /// longer opens has a reason (2.0 review R-016). Each "<link> -> <where it leads>"
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked_links: Vec<String>,
    /// why its service couldn't be written on its machine when that's for the owner to put right (a
    /// folder of theirs linked where the fence won't follow: 2.0 review R-014); cleared once written
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub service_problem: String,
    /// How it was set up (template and mods), so a setup that stopped can run again
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setup_with: Option<SetupWith>,
    /// The address it listens on (empty: every address the machine has)
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub listen_ip: String,
    /// More start options the player added (checked by `extra_args`)
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub extra_args: String,
    /// The server's frame rate, sys_ticrate (None: the default, 300). One of TICK_RATES;
    /// a sys_ticrate in the extra start options or server.cfg still wins
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_rate: Option<u32>,
    /// Bots keep playing with nobody on (bot_join_after_player 0). None: what the
    /// visibility suggests (on for "listed"), until the host picks (see bots_when_empty)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bots_when_empty: Option<bool>,
    /// On the Loner-Strike server list (ls_list 1 in friends.cfg; see browser.rs)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ls_listed: bool,
    /// A domain name (or IP) pointing at the server, with an optional :port, shown and
    /// shared in place of its IP (display only: the server itself doesn't use it)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_address: Option<String>,
    /// The website status page on a Linux machine (webstatus.rs)
    #[serde(default, skip_serializing_if = "crate::webstatus::Settings::is_unset")]
    pub web_status: crate::webstatus::Settings,
    /// Something only a restart (or a map change) brings in is waiting for one: new start
    /// options, HLTV settings, plugins or maps sent to the machine. Kept here, so the page
    /// still says so after a reload; cleared when it starts or stops.
    #[serde(default, deserialize_with = "pending_from", skip_serializing_if = "PendingRestart::is_clear")]
    pub pending_restart: PendingRestart,
    /// On another machine: its service still has the old start options (writing it there
    /// failed). Written again before the next start, and by the background sync.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub service_stale: bool,
    /// on this computer: keeps running after the app closes (None: the app-wide setting
    /// from before this was per server)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_running: Option<bool>,
    /// a notification when someone joins (None: the app-wide setting from before this was
    /// per server)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_joins: Option<bool>,
    /// a notification when someone helping run it (shared control) makes a big change
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_helpers: Option<bool>,
    /// Loner-Strike's updates (plugins, the bot brain) put in by themselves once nobody is
    /// playing (None: on)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_update: Option<bool>,
    /// "Allow players with their own copy of the game": Reunion on this server (reunion.rs).
    /// Off unless the owner turns it on (servers made before it, too).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_copies: bool,
}

/// What's waiting for the server to restart (or, for sounds, the map to change).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct PendingRestart {
    /// plugins, modules, models or maps sent to the machine
    pub files: bool,
    /// start options (Server settings)
    pub options: bool,
    /// HLTV's settings
    pub hltv: bool,
    /// round-end music and sounds: the next map takes them
    pub sounds: bool,
    /// the map being played when `sounds` was set (another one means it changed)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sounds_map: String,
}

impl PendingRestart {
    pub fn is_clear(&self) -> bool {
        !(self.files || self.options || self.hltv || self.sounds)
    }

    /// What the page gets: {files, options, hltv, sounds}.
    fn view(&self) -> Value {
        json!({"files": self.files, "options": self.options, "hltv": self.hltv, "sounds": self.sounds})
    }
}

/// Which change waits for a restart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pending {
    Files,
    Options,
    Hltv,
    Sounds,
}

/// A pending restart as saved (an older `true` counts as files).
fn pending_from<'de, D: serde::Deserializer<'de>>(d: D) -> Result<PendingRestart, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Old(bool),
        Now(PendingRestart),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Old(b) => PendingRestart { files: b, ..Default::default() },
        Saved::Now(p) => p,
    })
}

const PUBLIC_ADDRESS_HELP: &str = "Enter an address like play.example.com or play.example.com:27016.";
/// PUBLIC_ADDRESS_HELP as templates the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const PUBLIC_ADDRESS_TEXTS: [crate::i18n::Msg; 1] = [
    crate::i18n::Msg::new("servers.publicAddressHelp", "Enter an address like play.example.com or play.example.com:27016."),
];

/// Checks a public address the host typed: a host name or IPv4 address, optionally with
/// :port. Host names come back lowercase; empty clears it (None).
pub(crate) fn clean_public_address(text: &str) -> Result<Option<String>, String> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let bad = || PUBLIC_ADDRESS_HELP.to_string();
    if t.len() > 253 || !t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':')) {
        return Err(bad());
    }
    let (host, port) = match t.split_once(':') {
        Some((h, p)) => {
            // digits only (no sign), 1 to 65535
            if p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()) {
                return Err(bad());
            }
            let n = p.parse::<u16>().ok().filter(|n| *n > 0).ok_or_else(bad)?;
            (h, Some(n))
        }
        None => (t, None),
    };
    let host = host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase();
    let ip = host.parse::<std::net::Ipv4Addr>().is_ok();
    let label_ok = |l: &str| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-');
    let labels: Vec<&str> = host.split('.').collect();
    // the last label of a name is never all digits (that's a broken IP address like 1.2.3.999)
    let name = labels.iter().all(|l| label_ok(l)) && !labels.last().unwrap().chars().all(|c| c.is_ascii_digit());
    if host.is_empty() || !(ip || name) {
        return Err(bad());
    }
    Ok(Some(match port {
        Some(p) => format!("{host}:{p}"),
        None => host,
    }))
}

/// The host part of a public address (without any :port).
pub(crate) fn public_host(a: &str) -> &str {
    a.split_once(':').map_or(a, |(h, _)| h)
}

pub(crate) fn default_visibility() -> String {
    "unlisted".into()
}
pub(crate) fn default_map() -> String {
    "de_dust2".into()
}
pub(crate) fn default_slots() -> u32 {
    20
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SetupWith {
    pub template: String,
    #[serde(default)]
    pub components: Vec<String>,
    /// the join password picked in the New server form
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub password: String,
}

impl Entry {
    pub fn install(&self) -> Install {
        Install { hl: self.dir.clone(), kind: self.kind.clone(), bottle: self.bottle.clone(), games: vec![self.game.clone()], dedicated: true }
    }

    fn hlds(&self) -> PathBuf {
        hlds_in(&self.dir)
    }

    /// The panel's RCON password, shared with the plugin (game.rs writes it).
    pub(crate) fn rcon(&self) -> Option<crate::rcon::Rcon> {
        let pw = crate::gamesecrets::read(&self.dir.join(&self.game).join("addons/amxmodx/data/gamemodes"), crate::gamesecrets::PANEL_RCON)?;
        if let Some(r) = &self.remote {
            migrate_remote_secrets(r, &self.id, &self.game, false);
        }
        Some(match &self.remote {
            Some(r) => crate::rcon::Rcon::over_ssh(
                r.clone(),
                format!("{}/{}/addons/amxmodx/data/gamemodes/{}", crate::remote::server_dir(&self.id), self.game, crate::gamesecrets::PANEL_RCON),
                pw.trim().to_string(),
                self.port,
            ),
            None => crate::rcon::Rcon::at(pw.trim().to_string(), &self.local_host(), self.port),
        })
    }

    /// Where on this computer the server answers: its listen address, or 127.0.0.1.
    pub(crate) fn local_host(&self) -> String {
        match self.bind_ip() {
            Some(ip) if ip != "0.0.0.0" => ip,
            _ => "127.0.0.1".into(),
        }
    }

    /// The address the server is started on (+ip): the one set in its settings, else, for a
    /// Windows server on this computer that needs Steam (not "This network"), the network
    /// adapter the internet goes through. Left to itself hlds can take a virtual adapter
    /// (WSL, Hyper-V, VirtualBox), can't reach Steam from there, and then answers no one.
    pub(crate) fn bind_ip(&self) -> Option<String> {
        if !self.listen_ip.is_empty() {
            return Some(self.listen_ip.clone());
        }
        if !cfg!(windows) || self.remote.is_some() || self.visibility == "lan" {
            return None;
        }
        // the one it was started on, so RCON and Join still find it if the network changes
        let pinned = PINNED.lock().unwrap().as_ref().and_then(|m| m.get(&self.id).cloned());
        pinned.or_else(route_ip)
    }

    /// Fixes the automatic address for a start of this server (see bind_ip).
    fn pin_address(&self) {
        if !cfg!(windows) || self.remote.is_some() {
            return;
        }
        let now = route_ip();
        let before = {
            let mut m = PINNED.lock().unwrap();
            let m = m.get_or_insert_with(HashMap::new);
            match &now {
                Some(ip) => m.insert(self.id.clone(), ip.clone()),
                None => m.remove(&self.id),
            }
        };
        // a new address (the router handed out another): the kept Game's RCON points at the old one
        if before != now {
            forget(&self.id);
        }
    }

    /// The address players connect to.
    pub fn address(&self) -> String {
        match &self.remote {
            Some(r) => format!("{}:{}", r.host, self.port),
            None => format!("{}:{}", self.local_host(), self.port),
        }
    }

    /// Where friends on this network join a server on this computer: the address it listens
    /// on when one is set, else this computer's LAN address (lanaddr.rs). None for a server on
    /// another machine, and when this computer's LAN address can't be told (no network, only
    /// tunnels): 127.0.0.1 is never shown for friends to join (linuxfix2-120).
    pub(crate) fn lan_address(&self) -> Option<String> {
        if self.remote.is_some() {
            return None;
        }
        let ip = match self.bind_ip() {
            Some(ip) if ip != "0.0.0.0" && !ip.starts_with("127.") => ip,
            _ => crate::lanaddr::lan_ip()?,
        };
        Some(format!("{ip}:{}", self.port))
    }

    /// The address shown and shared: the public address when one is set (with the port
    /// added unless it names one or the port is the game's usual 27015), else the server's on
    /// another machine, else this computer's on the LAN (lan_address; `address` only when that
    /// can't be told, and the servers list says so with lan_unknown).
    pub fn connect(&self) -> String {
        match &self.public_address {
            Some(a) if a.contains(':') || self.port == 27015 => a.clone(),
            Some(a) => format!("{a}:{}", self.port),
            None => self.lan_address().unwrap_or_else(|| self.address()),
        }
    }

    /// The public address's host name with another port (HLTV's), if one is set.
    pub fn public_at(&self, port: u16) -> Option<String> {
        self.public_address.as_deref().map(|a| format!("{}:{port}", public_host(a)))
    }

    /// What Join on this computer connects to: the shared address for a server on another
    /// machine; a server on this computer is joined directly (a router may not loop its
    /// own internet address back)
    pub(crate) fn join_address(&self) -> String {
        if self.remote.is_some() { self.connect() } else { self.address() }
    }
}

/// The automatic address each server on this computer was last started on (bind_ip)
static PINNED: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// This computer's address on the network its internet traffic leaves through (nothing is
/// sent: a UDP socket only picks its route on connect).
fn route_ip() -> Option<String> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("1.1.1.1:53").ok()?;
    let ip = s.local_addr().ok()?.ip();
    if !ip.is_ipv4() || ip.is_loopback() || ip.is_unspecified() {
        return None;
    }
    // a VPN carrying all traffic: not an address players or the router reach, so left to
    // the server as before (it answers on every address then)
    let vpn = if_addrs::get_if_addrs().unwrap_or_default().into_iter().find(|i| i.ip() == ip).is_some_and(|i| {
        let n = i.name.to_lowercase();
        ["vpn", "tap", "tun", "wireguard", "wg", "tailscale", "zerotier", "nord", "proton", "mullvad", "express", "surfshark", "openvpn", "cisco", "fortinet"].iter().any(|w| n.contains(w))
    });
    let cgnat = matches!(ip, std::net::IpAddr::V4(v) if v.octets()[0] == 100 && (64..128).contains(&v.octets()[1]));
    (!vpn && !cgnat).then(|| ip.to_string())
}

/// Ports a server on another machine can use: setup opens 27015-27020 there, and 27020
/// is HLTV's
pub(crate) const REMOTE_PORTS: std::ops::RangeInclusive<u16> = 27015..=27019;

/// The other saved servers on the same Linux machine as `r` (by address or SSH identity:
/// one machine can be saved as its IP and as a host name).
pub(crate) fn on_machine<'a>(r: &'a crate::remote::RemoteInfo, all: &'a [Entry], except: &'a str) -> impl Iterator<Item = &'a Entry> + 'a {
    all.iter().filter(move |o| o.id != except && o.remote.as_ref().is_some_and(|x| crate::remote::same_machine(x, r)))
}

/// The game and HLTV ports the app's servers use on that machine: (port, the server's name,
/// whether it's that server's HLTV).
pub(crate) fn machine_ports(r: &crate::remote::RemoteInfo, all: &[Entry], except: &str) -> Vec<(u16, String, bool)> {
    let mut out = Vec::new();
    for o in on_machine(r, all, except) {
        out.push((o.port, o.name.clone(), false));
        if o.hltv.enabled {
            out.push((crate::hltv::port_of(o), o.name.clone(), true));
        }
    }
    out.sort();
    out
}

/// The first game port no saved server on that machine uses (27015 on a machine of its own).
pub(crate) fn suggest_remote_port(r: &crate::remote::RemoteInfo, all: &[Entry], except: &str) -> Option<u16> {
    let used = machine_ports(r, all, except);
    REMOTE_PORTS.clone().find(|p| !used.iter().any(|(u, _, _)| u == p))
}

/// A game port is free for a server on that machine: in the range, not one the app's other
/// servers there use, and nothing listening on it there now (another program, or a server
/// the app doesn't know). The check over SSH is skipped only when `live` is None.
pub(crate) fn remote_port_free(p: u16, r: &crate::remote::RemoteInfo, all: &[Entry], except: &str, live: Option<&std::collections::BTreeSet<u16>>) -> Result<(), String> {
    if !REMOTE_PORTS.contains(&p) {
        return Err(crate::i18n::Msg::new("servers.pickPortHltv", "Pick a port from 27015 to 27019 (27020 is for HLTV).").en().into());
    }
    if let Some((_, server, hltv)) = machine_ports(r, all, except).into_iter().find(|(u, _, _)| *u == p) {
        let msg = if hltv {
            crate::i18n::Msg::new("servers.portUsedByHltv", "Port {{port}} is already used on this machine by HLTV on “{{server}}”. Pick another.")
        } else {
            crate::i18n::Msg::new("servers.portUsedByServer", "Port {{port}} is already used on this machine by “{{server}}”. Pick another.")
        };
        return Err(msg.arg("port", &p).arg("server", &server).en());
    }
    if live.is_some_and(|l| l.contains(&p)) {
        return Err(crate::i18n::Msg::new("hltv.portAlreadyUsedMachine", "Port {{port}} is already used on this machine by another program. Pick another.").arg("port", &p).en());
    }
    Ok(())
}

/// Start options the app sets itself, so they can't be added again by hand
const OWN_ARGS: &[&str] = &[
    "-game", "-port", "+port", "-ip", "+ip", "+hostport", "+clientport", "-console", "-condebug", "-nomaster", "+map", "+maxplayers", "-maxplayers", "+sv_lan", "+rcon_password", "+sv_password", "+exec",
    "+bot_join_after_player",
];

/// The player's extra start options, split up, or why they can't be used.
pub fn extra_args(text: &str) -> Result<Vec<String>, String> {
    let words: Vec<String> = text.split_whitespace().map(String::from).collect();
    if text.len() > 300 || words.len() > 30 {
        return Err(crate::i18n::Msg::new("servers.thatsTooManyStartOptions", "That's too many start options.").en().into());
    }
    for w in &words {
        if !w.chars().all(|c| c.is_ascii_alphanumeric() || "+-_.:/".contains(c)) {
            return Err(format!("\"{w}\" can't be used: start options are letters, numbers and + - _ . : /"));
        }
        if OWN_ARGS.contains(&w.to_ascii_lowercase().as_str()) {
            return Err(crate::i18n::Msg::new("servers.optionSetByApp", "{{option}} is set by the app. Change it with the settings above.").arg("option", w).en());
        }
    }
    if words.first().is_some_and(|w| !w.starts_with(['-', '+'])) {
        return Err(crate::i18n::Msg::new("servers.startOptionsBeginLike", "Start options begin with - or +, like -pingboost 2. Game settings (gravity, round time) belong in the Game Mode Menu: the server sets them again on every map.").en().into());
    }
    Ok(words)
}

/// The server's name and join password as Server settings keeps them in a data folder
/// (friends.ini; friends.json before 1.2).
pub(crate) fn friends(data: &Path) -> Option<Value> {
    std::fs::read_to_string(crate::gamesecrets::path(data, crate::gamesecrets::FRIENDS)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok())
}

/// A Linux server's secret files moved to their .ini names on its machine (gamesecrets.rs),
/// once a session: at a start (`force`: whenever it was last tried), when the app talks to it, or
/// in the background (sync_loop). A machine that couldn't be reached is tried again after two
/// minutes.
pub(crate) fn migrate_remote_secrets(r: &crate::remote::RemoteInfo, id: &str, game: &str, force: bool) {
    static DONE: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);
    static TRIED: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);
    if DONE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).contains(id) {
        return;
    }
    // (a machine that can't be reached isn't asked on every status read)
    {
        let mut tried = TRIED.lock().unwrap_or_else(|e| e.into_inner());
        let tried = tried.get_or_insert_with(Default::default);
        if !secrets_retry_due(tried.get(id).map(|t| t.elapsed()), force) {
            return;
        }
        tried.insert(id.to_string(), Instant::now());
    }
    let data = format!("\"$HOME\"/{}", crate::remote::shell_quote(&format!("{}/{game}/addons/amxmodx/data/gamemodes", crate::remote::server_dir(id))));
    // (and a voice service written before 1.2, which names the RCON password file: its new name)
    let voice = format!(
        "f=/etc/systemd/system/{}.service; if [ -f \"$f\" ] && grep -q panel_rcon.txt \"$f\"; then sudo -n sed -i 's/panel_rcon[.]txt/panel_rcon.ini/g' \"$f\" && sudo -n systemctl daemon-reload; fi; true",
        crate::voice::unit(id)
    );
    let _ = crate::remote::exec_quick(r, &voice);
    // (whom its service runs as: asked outside the sandbox the rest runs in, 2.0 review R-046)
    let owned = crate::remote::runs_as_signed_in(r, id);
    match crate::remote::exec_quick_in(r, &(crate::gamesecrets::migrate_sh(&data) + "; " + &crate::gamesecrets::tighten_sh(owned)), 15) {
        Ok((0, out)) if !out.contains(crate::gamesecrets::NOT_MOVED) => {
            DONE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(id.to_string());
        }
        Ok((_, out)) => crate::diagnostics::log_error("secret files", out.trim()),
        Err(why) => crate::diagnostics::log_error("secret files", &why),
    }
}

/// Whether a machine's secret files are tried now: never before, two minutes since, or `force`
fn secrets_retry_due(since: Option<Duration>, force: bool) -> bool {
    force || since.is_none_or(|t| t >= Duration::from_secs(120))
}

/// A server's secret files on this computer moved to their .ini names (gamesecrets.rs).
/// (A Linux server's copy here too: what goes up to its machine.)
pub(crate) fn migrate_local_secrets(e: &Entry) {
    let g = e.dir.join(&e.game);
    if g.join("addons/amxmodx/plugins/gamemodes.amxx").is_file() {
        crate::gamesecrets::ready_game(&g);
    } else {
        crate::gamesecrets::migrate(&g.join("addons/amxmodx/data/gamemodes"));
        crate::gamesecrets::tighten(&g);
    }
}

/// The join password, as the Friends tab keeps it (empty: none).
pub(crate) fn join_password(e: &Entry) -> String {
    friends(&e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes"))
        .and_then(|v| v["password"].as_str().map(String::from))
        .filter(|p| crate::sharing::password_ok(p))
        .unwrap_or_default()
}

/// The name and join password in friends.ini and friends.cfg (which the plugin runs
/// after every map change), the same files the Friends tab writes. friends.cfg also says
/// whether bots play with nobody on: ReGameDLL's game.cfg sets bot_join_after_player back
/// to 1 on every map, and this runs after it.
pub(crate) fn write_join(data: &Path, name: &str, password: &str, bots_empty: bool, listed: bool) -> Result<(), String> {
    if !crate::sharing::password_ok(password) {
        return Err(crate::i18n::Msg::new("browser.passwordsCanUseLettersNumbers", "Passwords can use letters, numbers, - and _ (up to 24).").en().into());
    }
    let name = crate::sharing::clean_name(name);
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    sys::write_secret(&data.join(crate::gamesecrets::FRIENDS), json!({"name": name, "password": password}).to_string().as_bytes()).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(data.join("friends.json"));
    let cfg = format!("// Written by Loner-Strike\nhostname \"{name}\"\nsv_password \"{password}\"\nbot_join_after_player {}\namx_password_field \"{PASSWORD_FIELD}\"\n", if bots_empty { 0 } else { 1 });
    std::fs::write(data.join("friends.cfg"), with_list_line(&cfg, listed)).map_err(|e| e.to_string())
}

/// friends.cfg with its ls_list line set: 1 while the server is on the Loner-Strike server
/// list, 0 once it was (a file that never had the line stays as it is). The list only shows
/// servers whose ls_list is 1, so only someone who runs a server can list it.
pub(crate) fn with_list_line(text: &str, listed: bool) -> String {
    let had = text.lines().any(|l| l.trim_start().starts_with("ls_list"));
    if !listed && !had {
        return text.to_string();
    }
    let mut lines: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with("ls_list")).collect();
    if lines.is_empty() {
        lines.push("// Written by Loner-Strike");
    }
    format!("{}\nls_list {}\n", lines.join("\n"), if listed { 1 } else { 0 })
}

/// friends.cfg with its bot_join_after_player line set to match `bots_empty`, the rest
/// kept as it is (an imported server's file may have nothing else: its own server.cfg
/// keeps the name and password).
pub(crate) fn with_bots_line(text: &str, bots_empty: bool) -> String {
    let mut lines: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with("bot_join_after_player")).collect();
    if lines.is_empty() {
        lines.push("// Written by Loner-Strike");
    }
    let line = format!("bot_join_after_player {}", if bots_empty { 0 } else { 1 });
    format!("{}\n{line}\n", lines.join("\n"))
}

/// How many creatures may be alive at once on this host (the game DLL's ls_creature_max; Last
/// Stand's own cap scales with the team up to 96 and never goes over it). Measured (docs/notes/Y.md):
/// a native server (Linux, Windows) holds 220+ fps with 32 bots and 100+ creatures; a Mac's
/// server runs under CrossOver about 100x slower per bot, so it gets a small cap. The adaptive
/// cap (ls_creature_adaptive 1) lowers it further while the server's fps is under 85, everywhere.
pub(crate) const CREATURES_NATIVE: u32 = 128;
pub(crate) const CREATURES_CROSSOVER: u32 = 24;

pub(crate) fn creature_cap(e: &Entry) -> u32 {
    if e.remote.is_none() && e.kind == "crossover" {
        CREATURES_CROSSOVER
    } else {
        CREATURES_NATIVE
    }
}

/// friends.cfg with its creature lines set (ls_creature_max for the host, the adaptive cap on),
/// the rest kept as it is.
pub(crate) fn with_creature_lines(text: &str, max: u32) -> String {
    let mut lines: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with("ls_creature_max") && !l.trim_start().starts_with("ls_creature_adaptive")).collect();
    if lines.is_empty() {
        lines.push("// Written by Loner-Strike");
    }
    format!("{}\nls_creature_max {max}\nls_creature_adaptive 1\n", lines.join("\n"))
}

/// The userinfo key admins' passwords travel in. Always "_pw": a key starting with "_" stays
/// between the client and the server, any other is sent to every player there.
pub(crate) const PASSWORD_FIELD: &str = "_pw";

/// friends.cfg with its amx_password_field line: "_pw", whatever amxx.cfg says (friends.cfg runs
/// after it on every map, and is written again before every start)
pub(crate) fn with_password_field_line(text: &str) -> String {
    let mut lines: Vec<&str> = text.lines().filter(|l| !l.trim_start().to_ascii_lowercase().starts_with("amx_password_field")).collect();
    if lines.is_empty() {
        lines.push("// Written by Loner-Strike");
    }
    format!("{}\namx_password_field \"{PASSWORD_FIELD}\"\n", lines.join("\n"))
}

/// Brings friends.cfg's bots line in step with the server's setting (start options can't
/// carry it: ReGameDLL's game.cfg sets it back to 1 on every map, and friends.cfg runs
/// after it). Whether the file changed.
fn write_bots_line(e: &Entry) -> Result<bool, String> {
    let data = e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes");
    let path = data.join("friends.cfg");
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let new = with_password_field_line(&with_creature_lines(&with_list_line(&with_bots_line(&old, bots_when_empty(e)), e.ls_listed), creature_cap(e)));
    if new == old {
        return Ok(false);
    }
    std::fs::create_dir_all(&data).map_err(|err| err.to_string())?;
    std::fs::write(&path, new).map_err(|err| crate::i18n::Msg::new("servers.couldntWriteFriendsCfg", "Couldn't write friends.cfg ({{reason}}).").arg("reason", &err).en())?;
    Ok(true)
}

fn list_file() -> PathBuf {
    sys::app_dir().join("servers.json")
}

pub fn load() -> Vec<Entry> {
    load_checked().unwrap_or_default()
}

/// The list, or an error if the file is there but couldn't be read (another program
/// holding it for a moment): a change must not save an empty list over it then.
fn load_checked() -> Result<Vec<Entry>, String> {
    let file = list_file();
    let mut list: Vec<Entry> = match sys::read_text(&file) {
        Ok(Some(t)) => serde_json::from_str(&t).unwrap_or_else(|_| {
            sys::set_aside(&file);
            Vec::new()
        }),
        Ok(None) => Vec::new(),
        Err(e) => return Err(crate::i18n::Msg::new("servers.couldntReadTheServerList", "Couldn't read the server list ({{reason}}). Try again in a moment.").arg("reason", &e).en()),
    };
    // servers made before they started at 27016 shared the game's port: move them
    // (saved with the next change)
    // (not servers on another machine: they use 27015 to 27019 there, one each)
    for e in list.iter_mut().filter(|e| e.remote.is_some() && !REMOTE_PORTS.contains(&e.port)) {
        e.port = 27015;
    }
    for i in 0..list.len() {
        if !list[i].imported && list[i].remote.is_none() && list[i].port < FIRST_PORT {
            list[i].port = free_port(&list);
        }
    }
    Ok(list)
}

/// A running server on `port`, by name (the game's own port is 27015).
/// Whether the server in this folder (on this computer) is running.
pub fn running_at(dir: &Path) -> bool {
    load().into_iter().any(|e| e.remote.is_none() && crate::steam::same_dir(&e.dir, dir) && (running(&e.id) || process_alive(&e)))
}

pub fn running_on(port: u16) -> Option<String> {
    // (servers on other machines use their machine's ports, not this computer's)
    load().into_iter().find(|e| e.remote.is_none() && e.port == port && running(&e.id)).map(|e| e.name)
}

fn save(list: &[Entry]) -> Result<(), String> {
    sys::write_atomic(&list_file(), serde_json::to_string_pretty(list).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())
}

static LIST_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn edit(f: impl FnOnce(&mut Vec<Entry>)) -> Result<(), String> {
    let _g = LIST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut list = load_checked()?;
    f(&mut list);
    save(&list)
}

pub fn get(id: &str) -> Option<Entry> {
    load().into_iter().find(|e| e.id == id)
}

/// Servers count as installs for setup (adding modes later, repairing).
pub fn find_install(hl: &Path) -> Option<Install> {
    load().into_iter().find(|e| e.dir == hl && e.ready).map(|e| e.install())
}

/// Where servers live: inside the game's CrossOver bottle on a Mac (so wine sees
/// them as C:\Loner-Strike Servers), the app's local data folder on Windows.
pub(crate) fn root_for(client: &Install) -> Result<PathBuf, String> {
    // (testing: LS_SERVERS_DIR puts servers and the hidden ones somewhere of their own)
    if let Some(dir) = std::env::var_os("LS_SERVERS_DIR").map(PathBuf::from) {
        servers_dir_ok(&dir, client)?;
        return Ok(dir);
    }
    // the folder picked in Settings, if it suits this game (on a Mac: in its bottle)
    if let Some(dir) = crate::app_api::load_settings().servers_dir.map(PathBuf::from) {
        if servers_dir_ok(&dir, client).is_ok() {
            return Ok(dir);
        }
    }
    default_root(client)
}

/// Loner-Strike/Servers: in the game's CrossOver bottle on a Mac (the servers run
/// there), in the app's data folder on Windows.
pub fn default_root(client: &Install) -> Result<PathBuf, String> {
    // a test build never makes servers in the player's bottle (LS_SERVERS_DIR picks a folder)
    #[cfg(test)]
    {
        let _ = client;
        return Ok(crate::sys::test_root().join("Servers"));
    }
    #[allow(unreachable_code)]
    if client.kind == "crossover" {
        Ok(drive_c(client)?.join("Loner-Strike").join("Servers"))
    } else {
        let local = dirs::data_local_dir().ok_or_else(|| crate::i18n::Msg::new("servers.couldntFindAppData", "Couldn't find the app data folder.").en())?;
        // the game server can't open paths with letters outside ASCII (a user name like
        // José), so those computers keep servers at the top of the system drive instead
        let base = if local.to_string_lossy().is_ascii() { local } else { PathBuf::from(std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()) + "\\") };
        Ok(base.join("Loner-Strike").join("Servers"))
    }
}

/// The C: drive of the bottle the game is in.
fn drive_c(client: &Install) -> Result<PathBuf, String> {
    let s = client.hl.to_string_lossy().to_string();
    let i = s.find("/drive_c/").ok_or_else(|| crate::i18n::Msg::new("servers.gameIsntCrossOverBottle", "The game isn't in a CrossOver bottle.").en())?;
    Ok(PathBuf::from(&s[..i + 8]))
}

/// Whether new servers can go in `dir` for this game: an absolute folder, and on a Mac
/// inside the same CrossOver bottle as the game (servers run through it).
pub fn servers_dir_ok(dir: &Path, client: &Install) -> Result<(), String> {
    if !dir.is_absolute() {
        return Err(crate::i18n::Msg::new("servers.pickFolderNotRelative", "Pick a folder, not a relative path.").en().into());
    }
    if client.kind == "crossover" && !dir.starts_with(drive_c(client)?) {
        return Err(crate::i18n::Msg::new("servers.macServersHaveInside", "On a Mac the servers have to be inside the same CrossOver bottle as the game (its drive_c folder).").en().into());
    }
    if dir.exists() && !dir.is_dir() {
        return Err(crate::i18n::Msg::new("servers.thatsFileNotFolder", "That's a file, not a folder.").en().into());
    }
    // what the server sees: on a Mac only the part inside the bottle's C: drive
    let seen = if client.kind == "crossover" { dir.strip_prefix(drive_c(client)?).unwrap_or(dir) } else { dir };
    if !seen.to_string_lossy().is_ascii() {
        return Err(crate::i18n::Msg::new("servers.gameServerCantUse", "The game server can't use a folder whose path has accents or other special letters in it. Pick one with plain letters, like C:\\Loner-Strike.").en().into());
    }
    Ok(())
}

/// A folder Loner-Strike made for a server (only those are ever deleted): named after
/// it, in one of the servers folders it uses.
fn made_here(e: &Entry) -> bool {
    let named = e.dir.file_name().map(|n| n.to_string_lossy() == e.id).unwrap_or(false);
    // marked when it was made; servers from before the marker are only in the servers
    // folders Loner-Strike used then
    let marked = std::fs::read_to_string(e.dir.join(MARKER)).is_ok_and(|t| t.trim() == e.id);
    let legacy = e.dir.parent().and_then(|p| p.file_name()).map(|n| n == FOLDER || n == "Servers").unwrap_or(false);
    !e.imported && named && (marked || legacy)
}

/// "Friday Night Frags" -> "friday-night-frags" (unique among the servers).
fn slug(name: &str, taken: &[Entry]) -> String {
    let mut base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    // never ending in "-" where it was cut: on a Linux machine the id names its systemd units,
    // and systemd reads "lonerstrike-<id>-.service.wants" as a prefix for every unit starting
    // with it, so the server's watchdog (and with it the game) was pulled in by its shared
    // control units, and Stop couldn't stop it
    let cut = |b: &mut String| {
        b.truncate(32);
        let t = b.trim_end_matches('-').len();
        b.truncate(t);
    };
    cut(&mut base);
    if base.is_empty() {
        base = "server".into();
    }
    // "sh-" starts the ids of servers friends share with you (shared control)
    if base.starts_with("sh-") {
        base.insert_str(0, "my-");
        cut(&mut base);
    }
    let mut id = base.clone();
    let mut n = 2;
    while taken.iter().any(|e| e.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// A new server's id, also free on disk: its folder is always a new one, never a folder
/// that's already there (a game, someone's files), which Delete would then remove.
pub(crate) fn slug_in(name: &str, taken: &[Entry], root: &Path) -> String {
    let base = slug(name, taken);
    let mut id = base.clone();
    let mut n = 2;
    while root.join(&id).exists() || taken.iter().any(|e| e.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Written into every server folder Loner-Strike makes; only folders with it (or in
/// the servers folders of earlier versions) are ever deleted.
const MARKER: &str = ".loner-strike-server";

/// Makes a new server's folder and marks it as ours.
pub(crate) fn make_server_dir(e: &Entry) -> Result<(), String> {
    std::fs::create_dir_all(&e.dir).map_err(|err| crate::i18n::Msg::new("servers.couldntMakeServersFolder", "Couldn't make the server's folder ({{reason}}).").arg("reason", &err).en())?;
    std::fs::write(e.dir.join(MARKER), &e.id).map_err(|err| crate::i18n::Msg::new("servers.couldntMakeServersFolder", "Couldn't make the server's folder ({{reason}}).").arg("reason", &err).en())
}

pub(crate) fn free_port(taken: &[Entry]) -> u16 {
    (FIRST_PORT..FIRST_PORT + 100).find(|p| !taken.iter().any(|e| e.port == *p && e.port >= FIRST_PORT)).unwrap_or(FIRST_PORT)
}

/// A map name the app may copy, list or send knowledge for ('$' included, for maps like $2000$).
pub(crate) fn safe_map(m: &str) -> bool {
    !m.is_empty() && m.len() <= 31 && m.chars().all(|c| c.is_ascii_alphanumeric() || "_.-$".contains(c))
}

/// A server's start map: no '$', since it goes on the launch line, which a Linux server's
/// systemd unit (and the shell writing it) would expand.
pub(crate) fn safe_start_map(m: &str) -> bool {
    safe_map(m) && !m.contains('$')
}

// ---- SteamCMD ----------------------------------------------------------------------

fn steamcmd_dir() -> PathBuf {
    crate::localdata::dir("steamcmd")
}

fn steamcmd_exe() -> PathBuf {
    if cfg!(windows) {
        steamcmd_dir().join("steamcmd.exe")
    } else {
        steamcmd_dir().join("steamcmd.sh")
    }
}

/// Valve's SteamCMD: the Mac build on a Mac (it downloads the Windows server
/// fine), the Windows one on Windows. Valve doesn't publish checksums; it's
/// fetched over HTTPS from Valve's CDN and updates itself on first run.
pub(crate) fn ensure_steamcmd(job: &Job) -> Result<(), String> {
    if steamcmd_exe().is_file() {
        steamcmd_runnable();
        return Ok(());
    }
    let url = if cfg!(windows) {
        "https://steamcdn-a.akamaihd.net/client/installer/steamcmd.zip"
    } else if cfg!(target_os = "macos") {
        "https://steamcdn-a.akamaihd.net/client/installer/steamcmd_osx.tar.gz"
    } else {
        "https://steamcdn-a.akamaihd.net/client/installer/steamcmd_linux.tar.gz"
    };
    let archive = setup::fetch::download(url, None, "SteamCMD", job)?;
    setup::fetch::unpack(&archive, &steamcmd_dir())?;
    steamcmd_runnable();
    if steamcmd_exe().is_file() {
        Ok(())
    } else {
        Err(crate::i18n::Msg::new("servers.steamcmdDidntUnpackProperly", "SteamCMD didn't unpack properly. Try again.").en().into())
    }
}

/// SteamCMD's programs marked runnable (the unpack doesn't keep the archive's permissions): its
/// script, and the program it starts (steamcmd on a Mac, linux32/steamcmd on Linux).
fn steamcmd_runnable() {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for f in ["steamcmd.sh", "steamcmd", "linux32/steamcmd"] {
            let p = steamcmd_dir().join(f);
            if p.is_file() {
                let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o755));
            }
        }
    }
}

/// "Update state (0x61) downloading, progress: 59.91 (542930389 / 906205254)" -> (0.5991, "542.9 of 906.2 MB")
fn parse_progress(line: &str) -> Option<(f64, String)> {
    let i = line.find("progress: ")?;
    let rest = &line[i + 10..];
    let pct: f64 = rest.split_whitespace().next()?.parse().ok()?;
    let (a, b) = rest.split_once('(')?.1.split_once(')')?.0.split_once('/')?;
    let (got, total): (f64, f64) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    let what = if line.contains("downloading") { "Downloading" } else if line.contains("verifying") { "Checking" } else { "Preparing" };
    Some((pct / 100.0, format!("{what} the server ({:.0} of {:.0} MB)", got / 1e6, total / 1e6)))
}

/// Downloads (or updates) HLDS for `game` into `dir`. SteamCMD often needs more
/// than one go for app 90, so it retries until the game folder is there.
pub(crate) fn download_hlds(job: &Job, dir: &Path, game: &str) -> Result<(), String> {
    update_base(dir, game, &|d: &Path| steamcmd_app_90(job, d, game), &|msg: &str| setup::Progress::detail(job, msg))
}

/// What's missing from a dedicated server download for `game` (None: it's whole). Not only
/// hlds.exe and liblist.gam: on one Mac, SteamCMD's validate removed Half-Life (app 70) and
/// Counter-Strike (app 10) from an existing download and still said "Success!" (QA4-F F7),
/// and a server made from that hangs at "Console initialized." forever.
pub(crate) fn base_problem(dir: &Path, game: &str) -> Option<String> {
    let need = if crate::gamebin::LINUX {
        ["hlds_linux", "valve/gfx.wad", "valve/delta.lst", "valve/dlls/hl.so", "valve/liblist.gam"]
    } else {
        ["hlds.exe", "valve/gfx.wad", "valve/delta.lst", "valve/dlls/hl.dll", "valve/liblist.gam"]
    };
    for f in need.iter().map(|f| f.to_string()).chain([format!("{game}/liblist.gam"), format!("{game}/{}", crate::gamebin::MP)]) {
        if !dir.join(&f).is_file() {
            return Some(format!("{f} is missing"));
        }
    }
    let count = |d: &Path, limit: usize| crate::archive::walk(d).into_iter().take(limit).count();
    // (a whole download has about 4200 files in valve and over 1000 in cstrike or czero)
    if count(&dir.join("valve"), 1000) < 1000 {
        return Some("valve/ is nearly empty".into());
    }
    let maps = std::fs::read_dir(dir.join(game).join("maps")).map(|r| r.flatten().filter(|f| f.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("bsp"))).count()).unwrap_or(0);
    if maps < 3 {
        return Some(format!("{game}/maps has no maps"));
    }
    None
}

/// Updates (or makes) a server download in `dir` with `run` (SteamCMD), and only says it worked
/// when the result is whole (base_problem). A whole download is kept aside first (an APFS clone
/// on a Mac: instant, no space), so a run that strips it puts the old one back instead of
/// leaving every new server broken. When that isn't possible, a fresh download into an empty
/// folder replaces it, checked the same way; the stripped one is only removed once the fresh
/// one is whole. P5 (QA4-F F7).
pub(crate) fn update_base(dir: &Path, game: &str, run: &dyn Fn(&Path) -> Result<(), String>, say: &dyn Fn(&str)) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let was_whole = base_problem(dir, game).is_none();
    let kept = if was_whole { keep_aside(dir) } else { None };
    let r = run(dir);
    let problem = base_problem(dir, game);
    if r.is_ok() && problem.is_none() {
        if let Some(k) = kept {
            let _ = std::fs::remove_dir_all(k);
        }
        return Ok(());
    }
    let why = problem.clone().unwrap_or_else(|| r.clone().err().unwrap_or_default());
    eprintln!("server download in {} isn't whole after SteamCMD ({why})", dir.display());
    // the kept copy back: the servers made from it work as before (just not updated this time)
    if let Some(k) = kept {
        let broken = sibling(dir, "stripped");
        if std::fs::rename(dir, &broken).is_ok() && std::fs::rename(&k, dir).is_ok() {
            let _ = std::fs::remove_dir_all(&broken);
            if base_problem(dir, game).is_none() {
                say("SteamCMD left the server download incomplete, so the one from before was kept.");
                return Ok(());
            }
        }
    }
    // a fresh download into an empty folder, then swapped in
    say("The server download was incomplete. Downloading it again into a fresh folder…");
    let fresh = sibling(dir, "fresh");
    let _ = std::fs::remove_dir_all(&fresh);
    std::fs::create_dir_all(&fresh).map_err(|e| e.to_string())?;
    let r2 = run(&fresh);
    if let Some(p) = base_problem(&fresh, game) {
        let _ = std::fs::remove_dir_all(&fresh);
        return Err(r2.err().unwrap_or_else(|| format!("The server download from Steam came out incomplete ({p}). Try again later; nothing was changed.")));
    }
    let old = sibling(dir, "old");
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(dir, &old).map_err(|e| crate::i18n::Msg::new("servers.couldntSwapFreshServer", "Couldn't swap in the fresh server download ({{reason}}).").arg("reason", &e).en())?;
    if let Err(e) = std::fs::rename(&fresh, dir) {
        let _ = std::fs::rename(&old, dir);
        return Err(crate::i18n::Msg::new("servers.couldntSwapFreshServer", "Couldn't swap in the fresh server download ({{reason}}).").arg("reason", &e).en());
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(())
}

/// `dir.<what>` next to it (".base" -> ".base.fresh").
fn sibling(dir: &Path, what: &str) -> PathBuf {
    let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "base".into());
    dir.with_file_name(format!("{name}.{what}"))
}

/// A copy of a whole download kept while SteamCMD works on it: an APFS clone on a Mac (instant,
/// no extra space); elsewhere none (a full copy is a gigabyte), and the fresh download covers it.
fn keep_aside(dir: &Path) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let k = sibling(dir, "kept");
    let _ = std::fs::remove_dir_all(&k);
    let mut c = sys::command("cp");
    c.arg("-c").arg("-R").arg(dir).arg(&k);
    match sys::run_output(c, Duration::from_secs(300)) {
        Some((true, _, _)) if k.join("hlds.exe").is_file() => Some(k),
        _ => {
            let _ = std::fs::remove_dir_all(&k);
            None
        }
    }
}

/// One SteamCMD run (up to 4 tries) of app 90 for `game` into `dir`.
fn steamcmd_app_90(job: &Job, dir: &Path, game: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut last = String::new();
    for attempt in 1..=4 {
        let mut cmd = sys::command(steamcmd_exe());
        cmd.current_dir(steamcmd_dir())
            .arg("+@sSteamCmdForcePlatformType")
            // (Valve's Windows server, run through CrossOver on a Mac; Linux runs its own)
            .arg(if crate::gamebin::LINUX { "linux" } else { "windows" })
            .arg("+force_install_dir")
            .arg(dir)
            .arg("+login")
            .arg("anonymous")
            .arg("+app_set_config")
            .arg("90")
            .arg("mod")
            .arg(game)
            .arg("+app_update")
            .arg("90")
            .arg("validate")
            .arg("+quit")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = cmd.spawn().map_err(|e| crate::i18n::Msg::new("servers.steamcmdDidntStart", "SteamCMD didn't start ({{reason}}).").arg("reason", &e).en())?;
        sys::tie_to_app(&child);
        let mut ok = false;
        if let Some(out) = child.stdout.take() {
            for line in BufReader::new(out).split(b'\n').map_while(Result::ok) {
                let line = String::from_utf8_lossy(&line).trim().to_string();
                if let Some((f, text)) = parse_progress(&line) {
                    job_progress(job, f, &text);
                } else if line.contains("Success! App '90' fully installed") {
                    ok = true;
                } else if line.starts_with("Error!") || line.starts_with("ERROR") {
                    last = line.clone();
                }
            }
        }
        let _ = child.wait();
        sys::untie(child.id());
        if ok && hlds_in(dir).is_file() && dir.join(game).join("liblist.gam").is_file() {
            return Ok(());
        }
        setup::Progress::detail(job, &format!("Trying again ({attempt} of 4)…"));
    }
    Err(if last.is_empty() {
        "SteamCMD couldn't download the server. Check your internet connection and free disk space (it needs about 1 GB), then try again.".into()
    } else {
        format!("SteamCMD couldn't download the server: {last}")
    })
}

fn job_progress(job: &Job, f: f64, text: &str) {
    setup::Progress::fraction(job, f);
    setup::Progress::detail(job, text);
}

/// Copies everything in `from` into `to` (files that are already there are kept
/// unless `overwrite`). On a Mac's APFS disk, copies are clones and take no space.
pub(crate) fn copy_tree(from: &Path, to: &Path, overwrite: bool, filter: &dyn Fn(&Path) -> bool) -> Result<u64, String> {
    let mut n = 0;
    for f in crate::archive::walk(from) {
        let Ok(rel) = f.strip_prefix(from) else { continue };
        if !filter(rel) {
            continue;
        }
        let dest = to.join(rel);
        if dest.exists() && !overwrite {
            continue;
        }
        if let Some(d) = dest.parent() {
            std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("servers.couldntMake", "Couldn't make {{folder}} ({{reason}}).").arg("folder", &d.display()).arg("reason", &e).en())?;
        }
        sys::retry_in_use(|| std::fs::copy(&f, &dest)).map_err(|e| crate::i18n::Msg::new("servers.couldntCopy", "Couldn't copy {{rel}} ({{reason}}).").arg("rel", &rel.display()).arg("reason", &e).en())?;
        n += 1;
    }
    Ok(n)
}

// ---- making a server -----------------------------------------------------------------

#[derive(Deserialize)]
pub struct NewServer {
    pub name: String,
    pub game: String,
    /// "local" (copy My game), a server id, or "fresh"
    #[serde(default)]
    pub template: String,
    /// for "fresh": what to install
    #[serde(default)]
    pub components: Vec<String>,
    #[serde(default)]
    pub visibility: Option<String>,
    /// to join it (empty: none)
    #[serde(default)]
    pub password: String,
}

/// The game folder a template copies from, and the components installed there.
fn template_source(template: &str, game: &str, client: &Install, catalog: &[Value]) -> Option<(PathBuf, Vec<String>)> {
    let dir = match template {
        "local" | "" => client.hl.join(game),
        "fresh" => return None,
        id => {
            let e = get(id)?;
            if e.game != game {
                return None;
            }
            e.dir.join(&e.game)
        }
    };
    let rec = setup::record::Record::open(&dir);
    // the mods and add-ons it has (setup puts in the foundation and our own plugins itself)
    let comps = catalog
        .iter()
        .filter(|c| setup::components::installable(c))
        .filter_map(|c| c["id"].as_str())
        .filter(|id| rec.installed(id))
        .map(String::from)
        .collect();
    Some((dir, comps))
}

/// A copy of another server starts in the mode that server plays now. For one on another
/// machine that's the machine's word: this computer's copy of its current.txt is only what
/// was last sent there, never what the plugin wrote since (a copy of a server playing Classic
/// started in Warcraft 3). A mode the copy doesn't have, or no answer: Classic. Copies of the
/// player's own game keep its current.txt as copied; a fresh server starts as usual.
fn carry_start_mode(entry: &Entry, game_dir: &Path) {
    let template = entry.setup_with.as_ref().map(|w| w.template.clone()).unwrap_or_default();
    if matches!(template.as_str(), "" | "local" | "fresh") {
        return;
    }
    let playing = game_for(&template, || None).map(|g| crate::extras::current_mode(&g)).unwrap_or_default();
    let modes = crate::extras::parse_modes(&sys::read_game_text(&game_dir.join("addons/amxmodx/configs/gamemodes/modes.ini")).unwrap_or_default());
    let mode = start_mode_for(&playing, &modes);
    let _ = std::fs::write(game_dir.join("addons/amxmodx/data/gamemodes/current.txt"), format!("{mode}\n"));
    // and its plugin list, or the copy starts with the mode's settings but none of its plugins
    let _ = crate::app_api::write_mode_plugins(&game_dir.join("addons/amxmodx/configs"), &mode);
}

/// The mode a copy starts in: the template's, if the copy has it, else Classic.
fn start_mode_for(playing: &str, modes: &[(String, String)]) -> String {
    let p = playing.trim();
    if !p.is_empty() && modes.iter().any(|(id, _)| id == p) { p.to_string() } else { "classic".into() }
}

/// Game Mode Menu settings worth carrying over: presets, saved settings, admins…
/// not the panel's password, live status or logs, nor the template's history (its
/// stats, reports, matches and who played there belong to it, not to a new server).
fn settings_filter(rel: &Path) -> bool {
    let name = rel.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let history = matches!(
        name.as_str(),
        "stats.json" | "stats.json.part" | "playtime.txt" | "seen.json" | "reports.json" | "matches.json" | "scrim_status.json" | "recent.txt"
        // (its bot regulars and who was on last map: a new server gets its own crowd - copied,
        // every server made from one had the same faces)
        | "regulars.ini" | "lastmap_people.txt"
    );
    // (the player's own plugins: their lists come with their files, plugins::carry; the marker
    // that keeps gm_simrec to Career nights in the player's own game is that game's alone: a
    // server, or the map simulator's hidden one, with it records nothing)
    !matches!(name.as_str(), "status.json" | "friends.cfg" | "reunion.cfg" | "my_plugins.json" | crate::pluginpack::LIST | crate::career::RECORDER_MARK)
        && !crate::gamesecrets::is_secret(&name)
        && !history
        && !name.ends_with(".log")
        && !name.ends_with(".reading")
        && !half_written(&name)
}

/// A server made as a copy of the player's own game (the "Your game" template)
fn is_own_game_template(e: &Entry) -> bool {
    e.setup_with.as_ref().is_none_or(|w| matches!(w.template.as_str(), "" | "local"))
}

/// The Base Builder bases saved in a game (data/gamemodes/bases/...): a copy of your own game
/// gets yours as Play's (savedbases.rs), so they're never also made the server's own
fn is_saved_bases(rel: &Path) -> bool {
    rel.components().next().is_some_and(|c| c.as_os_str().eq_ignore_ascii_case("bases"))
}

/// Maps and what custom maps need (textures, models, sounds, sprites, overviews).
/// Files a restore or a backup is still writing (backup.rs): never synced.
fn half_written(name: &str) -> bool {
    name.ends_with(".lsrestore") || name.ends_with(".lsbackup.part") || name.ends_with(".tmp")
}

pub(crate) fn content_filter(rel: &Path) -> bool {
    let name = rel.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if half_written(&name) {
        return false;
    }
    let first = rel.components().next().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).unwrap_or_default();
    let root_wad = rel.components().count() == 1 && rel.extension().map(|e| e.eq_ignore_ascii_case("wad")).unwrap_or(false);
    root_wad || matches!(first.as_str(), "maps" | "models" | "sound" | "sprites" | "gfx" | "overviews" | "resource")
}

pub fn create(req: NewServer, client: Install, res: PathBuf) -> Result<(String, String), String> {
    let name = crate::sharing::clean_name(&req.name);
    if name.is_empty() {
        return Err(crate::i18n::Msg::new("servers.giveServerName", "Give the server a name.").en().into());
    }
    if !["cstrike", "czero"].contains(&req.game.as_str()) {
        return Err(crate::i18n::Msg::new("servers.pickCounterStrike1", "Pick Counter-Strike 1.6 or Condition Zero.").en().into());
    }
    let join_pw = req.password.trim().to_string();
    if !crate::sharing::password_ok(&join_pw) {
        return Err(crate::i18n::Msg::new("browser.passwordsCanUseLettersNumbers", "Passwords can use letters, numbers, - and _ (up to 24).").en().into());
    }
    if client.kind == "crossover" && !Path::new(CROSSOVER_WINE).is_file() {
        return Err(crate::i18n::Msg::new("servers.crossoverIsntInstalledApplications", "CrossOver isn't installed in Applications. The server runs through it, like the game.").en().into());
    }
    let catalog = setup::components::load_catalog(&res)?;
    let (source, components) = match template_source(&req.template, &req.game, &client, &catalog) {
        Some((dir, comps)) => (Some(dir), comps),
        None if req.template == "fresh" => (None, req.components.clone()),
        None => return Err(crate::i18n::Msg::new("servers.templateIsntThereAny", "That template isn't there any more, or it's for the other game.").en().into()),
    };
    let root = root_for(&client)?;
    let list = load();
    let id = slug_in(&name, &list, &root);
    let entry = Entry {
        id: id.clone(),
        name: name.clone(),
        game: req.game.clone(),
        port: free_port(&list),
        dir: root.join(&id),
        kind: client.kind.clone(),
        bottle: client.bottle.clone(),
        visibility: req.visibility.filter(|v| ["lan", "unlisted", "listed"].contains(&v.as_str())).unwrap_or_else(default_visibility),
        map: default_map(),
        maxplayers: default_slots(),
        ready: false,
        imported: false,
        hltv: Default::default(), voice: Default::default(), chatty: Default::default(), botvoice: Default::default(),
        restart: None,
        remote: None,
        // kept so Try again can carry on with the same details
        setup_with: Some(SetupWith { template: req.template.clone(), components: req.components.clone(), password: join_pw.clone() }),
        listen_ip: String::new(),
        extra_args: String::new(), tick_rate: None,
        bots_when_empty: None,
        ls_listed: false,
        public_address: None, web_status: Default::default(), pending_restart: Default::default(), service_stale: false, keep_running: None, notify_joins: None, notify_helpers: None, auto_update: None, own_copies: false, extra_folders: vec![], extra_folders_checked: false, suggested_folders: vec![], blocked_links: vec![], service_problem: String::new(),
    };
    make_server_dir(&entry)?;
    edit(|l| l.push(entry.clone()))?;
    let entry_id = entry.id.clone();
    let job = local_setup(entry, root.join(".base"), source, components, join_pw, res).inspect_err(|_| {
        // setup was busy with something else: don't leave a server that never gets set up
        let _ = edit(|l| l.retain(|e| e.id != entry_id));
    })?;
    Ok((id, job))
}

/// Sets up a server on this computer (a new one, or one whose setup stopped part way: each
/// step is safe to run again). base: Valve's download, shared by the servers. The job's id.
fn local_setup(entry: Entry, base: PathBuf, source: Option<PathBuf>, components: Vec<String>, join_pw: String, res: PathBuf) -> Result<String, String> {
    let g = entry.game.clone();
    let steps = vec![
        setup::server_step(&g, "srv-steamcmd", "Getting SteamCMD (Valve's server downloader)", 1.0),
        setup::server_step(&g, "srv-download", "Downloading the server from Valve", 8.0),
        setup::server_step(&g, "srv-copy", "Making the server's folder", 1.0),
        setup::server_step(&g, "srv-engine", "Installing Loner-Strike's server engine", 0.5),
        setup::server_step(&g, "srv-settings", "Copying settings and admins", 0.3),
        setup::server_step(&g, "srv-maps", "Copying maps", 2.0),
        setup::server_step(&g, "srv-done", "Finishing up", 0.1),
    ];
    let entry_id = entry.id.clone();
    setup::start_job_for("server", Some(&entry_id), steps, move |job| {
        job.run(&format!("{g}/srv-steamcmd"), || ensure_steamcmd(job))?;
        job.run(&format!("{g}/srv-download"), || download_hlds(job, &base, &g))?;
        job.run(&format!("{g}/srv-copy"), || {
            // the engine and this game's folder (not the other game's)
            let other = if g == "cstrike" { "czero" } else { "cstrike" };
            let keep_other = g == "czero"; // Condition Zero uses CS 1.6's files too
            copy_tree(&base, &entry.dir, false, &|rel: &Path| {
                let first = rel.components().next().map(|c| c.as_os_str().to_string_lossy().to_string()).unwrap_or_default();
                first != "steamapps" && (keep_other || first != other)
            })
            .map(|_| ())
        })?;
        // Loner-Strike itself, with the same modes as the template
        let plan = setup::plan_install(entry.install(), &[g.clone()], &components, &res, false)?;
        job.insert_before(&format!("{g}/srv-engine"), plan.step_list());
        let store = Arc::new(crate::gamebanana::MapStore::new_server(&entry.dir, &entry.dir.join(&g), &sys::app_dir(), Arc::new(Mutex::new(None))));
        setup::install_into(job, &plan, &res, Some(store))?;
        job.run(&format!("{g}/srv-engine"), || install_engine(job, &entry.dir, &g, entry.own_copies))?;
        job.run(&format!("{g}/srv-settings"), || local_settings(&entry, source.as_deref(), &join_pw))?;
        job.run(&format!("{g}/srv-maps"), || match &source {
            Some(src) => copy_tree(src, &entry.dir.join(&g), false, &content_filter).map(|_| ()),
            None => Ok(()),
        })?;
        job.run(&format!("{g}/srv-done"), || edit(|l| {
            l.iter_mut().filter(|e| e.id == entry.id).for_each(|e| {
                e.ready = true;
                // (the join password setup used isn't kept once it's done: the server has it)
                if let Some(w) = e.setup_with.as_mut() {
                    w.password.clear();
                }
            })
        }))?;
        // the bot voice pack, before its first start
        crate::botvoice::live::server_made(&entry.id);
        Ok(())
    })
}

/// A new server's bot count when nothing set one: Play's own first count (Play.tsx)
pub(crate) const START_BOTS: u32 = 9;

/// A server with no saved bot count (a fresh one: the engine's bot_quota is 0) gets START_BOTS, so
/// "Bots play on an empty server" has bots to play with from the first start rather than none until
/// some are added with + (B13 on the c12 Linux build). A copy keeps the count it came with.
fn ensure_bot_count(game_dir: &Path) -> Result<(), String> {
    if crate::app_api::cfg_values(&game_dir.join("addons/amxmodx/data/gamemodes/global.cfg")).iter().any(|(k, _)| k == "bot_quota") {
        return Ok(());
    }
    crate::app_api::save_bots(game_dir, None, START_BOTS).map_err(|e| e.to_string())
}

/// local_setup's settings step: the template's settings (none of its secrets or history) and its
/// own plugins, the saved bases, the start mode, the name and join password, the panel's RCON password and empty
/// ban lists.
fn local_settings(entry: &Entry, source: Option<&Path>, join_pw: &str) -> Result<(), String> {
    let gdir = entry.dir.join(&entry.game);
    let data = gdir.join("addons/amxmodx/data/gamemodes");
    if let Some(src) = source {
        // (a copy of your own game: the bases you saved in Play come as Play's, below)
        let mine = is_own_game_template(entry);
        copy_tree(&src.join("addons/amxmodx/data/gamemodes"), &data, true, &|rel: &Path| settings_filter(rel) && !(mine && is_saved_bases(rel)))?;
        // and its own plugins (the Mods page's), with what their packs brought
        crate::plugins::carry(src, &gdir)?;
    }
    let _ = std::fs::create_dir_all(&data);
    crate::savedbases::carry_quietly(entry);
    carry_start_mode(entry, &gdir);
    write_join(&data, &entry.name, join_pw, bots_when_empty(entry), false)?;
    // the panel's RCON password now, not at the first start: the app asks the server for things
    // as soon as it's made, and knocks with what this file says (B1)
    crate::gamesecrets::ensure_panel_password(&data)?;
    ensure_bot_count(&gdir)?;
    // empty ban lists, so the server doesn't complain it has none
    for f in ["banned.cfg", "listip.cfg"] {
        let p = gdir.join(f);
        if !p.exists() {
            let _ = std::fs::write(p, "");
        }
    }
    Ok(())
}

/// A server only the map simulator uses, when there's none on this computer: built the way
/// local_setup builds one from the "Your game" template (Valve's download in `.base`, shared
/// with every server and kept; a copy of it at `dir`; Loner-Strike with the mods the game has;
/// the engine; the game's mode settings). It isn't in the server list, and the caller deletes
/// `dir` when it's done. Runs as the setup job; returns its id.
pub(crate) fn start_hidden_server(client: Install, dir: PathBuf, game: String, res: PathBuf) -> Result<String, String> {
    if !["cstrike", "czero"].contains(&game.as_str()) {
        return Err(crate::i18n::Msg::new("servers.pickCounterStrike1", "Pick Counter-Strike 1.6 or Condition Zero.").en().into());
    }
    let catalog = setup::components::load_catalog(&res)?;
    let (source, components) = template_source("local", &game, &client, &catalog).ok_or_else(|| crate::i18n::Msg::new("servers.gamesOwnFilesCouldnt", "The game's own files couldn't be read.").en())?;
    let base = root_for(&client)?.join(".base");
    let g = game.clone();
    let steps = vec![
        setup::server_step(&g, "sim-steamcmd", "Getting SteamCMD (Valve's server downloader)", 1.0),
        setup::server_step(&g, "sim-download", "Downloading the server from Valve (the first time only)", 8.0),
        setup::server_step(&g, "sim-copy", "Making the map simulator's hidden server", 1.0),
        setup::server_step(&g, "sim-engine", "Installing Loner-Strike's server engine", 0.5),
        setup::server_step(&g, "sim-settings", "Copying your game's modes", 0.3),
    ];
    setup::start_job("server", steps, move |job| {
        job.run(&format!("{g}/sim-steamcmd"), || ensure_steamcmd(job))?;
        job.run(&format!("{g}/sim-download"), || download_hlds(job, &base, &g))?;
        job.run(&format!("{g}/sim-copy"), || {
            let other = if g == "cstrike" { "czero" } else { "cstrike" };
            let keep_other = g == "czero";
            copy_tree(&base, &dir, false, &|rel: &Path| {
                let first = rel.components().next().map(|c| c.as_os_str().to_string_lossy().to_string()).unwrap_or_default();
                first != "steamapps" && (keep_other || first != other)
            })
            .map(|_| ())
        })?;
        let install = Install { hl: dir.clone(), kind: client.kind.clone(), bottle: client.bottle.clone(), games: vec![g.clone()], dedicated: true };
        let plan = setup::plan_install(install, &[g.clone()], &components, &res, false)?;
        job.insert_before(&format!("{g}/sim-engine"), plan.step_list());
        setup::install_into(job, &plan, &res, None)?;
        job.run(&format!("{g}/sim-engine"), || install_engine(job, &dir, &g, false))?;
        job.run(&format!("{g}/sim-settings"), || {
            let data = dir.join(&g).join("addons/amxmodx/data/gamemodes");
            copy_tree(&source.join("addons/amxmodx/data/gamemodes"), &data, true, &settings_filter)?;
            let _ = std::fs::create_dir_all(&data);
            for f in ["banned.cfg", "listip.cfg"] {
                let p = dir.join(&g).join(f);
                if !p.exists() {
                    let _ = std::fs::write(p, "");
                }
            }
            Ok(())
        })
    })
}

// ---- a server on another machine (a Linux VPS) ------------------------------------------

#[derive(Deserialize)]
pub struct NewRemote {
    pub name: String,
    pub game: String,
    pub host: String,
    #[serde(default)]
    pub user: String,
    pub key: String,
    #[serde(default)]
    pub ssh_port: Option<u16>,
    #[serde(default)]
    pub template: String,
    #[serde(default)]
    pub components: Vec<String>,
    #[serde(default)]
    pub visibility: Option<String>,
    /// The fingerprint the player confirmed (from the probe)
    #[serde(default)]
    pub host_key: String,    /// to join it (empty: none)
    #[serde(default)]
    pub password: String,
    /// The game port (None: the first one no other server on that machine uses)
    #[serde(default)]
    pub port: Option<u16>,
}

/// A machine's address as typed: spaces and stray punctuation around it go
/// ("play.example.com," pasted from a list).
fn clean_host(h: &str) -> String {
    h.trim().trim_matches(|c: char| c.is_whitespace() || ",;/".contains(c)).trim_end_matches('.').to_string()
}

/// The fingerprint of a machine the player has confirmed already: one a server of theirs is on
/// (the same address and SSH port). Connecting checks it, so it's only ever good for that machine.
pub fn confirmed_key(all: &[Entry], host: &str, ssh_port: u16) -> Option<String> {
    let host = clean_host(host);
    let here = |r: &crate::remote::RemoteInfo| !host.is_empty() && r.ssh_port == ssh_port && clean_host(&r.host).eq_ignore_ascii_case(&host);
    let mut keys: Vec<String> = all.iter().filter_map(|e| e.remote.as_ref()).filter(|r| here(r)).filter_map(|r| r.host_key.clone()).filter(|k| k.starts_with("SHA256:")).collect();
    keys.dedup();
    // (two that don't agree: the person looks)
    if keys.len() == 1 { keys.pop() } else { None }
}

/// The machine a NewRemote describes (checked; no identity yet).
fn remote_of(req: &NewRemote) -> Result<crate::remote::RemoteInfo, String> {
    remote_info(&req.host, &req.user, &req.key, req.ssh_port)
}

/// A machine as typed in (checked; no identity yet): New server's, and adopt.rs's.
pub(crate) fn remote_info(host: &str, user: &str, key: &str, ssh_port: Option<u16>) -> Result<crate::remote::RemoteInfo, String> {
    let host = clean_host(host);
    if host.is_empty() || !host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:".contains(c)) {
        return Err(crate::i18n::Msg::new("servers.enterMachinesAddressLike", "Enter the machine's address, like 146.235.20.10 or myserver.example.com.").en().into());
    }
    let user = if user.trim().is_empty() { "ubuntu".to_string() } else { user.trim().to_string() };
    if !user.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)) {
        return Err(crate::i18n::Msg::new("servers.userNameHasCharacters", "That user name has characters it can't have.").en().into());
    }
    Ok(crate::remote::RemoteInfo { host, user, key: PathBuf::from(crate::sys::clean_path(key)), ssh_port: ssh_port.unwrap_or(22), host_key: None })
}

/// What of this computer's copy goes up to the machine: Loner-Strike's plugins, configs,
/// data and content. Not the Windows engine files (the machine has its own Linux ones),
/// the plugin sources, the game's own liblist.gam (set up there for Metamod), or Reunion's
/// settings (the machine's own salt: its players' IDs).
fn upload_filter(rel: &Path) -> bool {
    let p = rel.to_string_lossy().replace('\\', "/").to_lowercase();
    !(p.starts_with("dlls/")
        || p.starts_with("addons/metamod/")
        || p.starts_with("addons/reunion/")
        || p == "reunion.cfg"
        || p == "lsrcon.cfg"
        || p.starts_with("addons/amxmodx/dlls/")
        || p.starts_with("addons/amxmodx/modules/")
        || p.starts_with("addons/amxmodx/scripting/")
        || p == "liblist.gam"
        || p.ends_with(".dll")
        || p.ends_with(".exe"))
}

/// After a change on a settings page (or anything else here): what changed goes up.
pub fn sync_settings(id: &str) {
    // a request may have started something that's still writing (a download): the
    // background sync keeps looking closely for a while
    mark_changed(id);
    if let Some(e) = get(id).filter(|e| e.ready && e.remote.is_some()) {
        let _ = sync(&e, false);
    }
}

/// Servers whose copy here was changed lately, and until when sync_loop looks at them
/// every round instead of once a minute.
static CHANGED: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);
/// How long after a change a server is looked at every round
const CHANGED_FOR: Duration = Duration::from_secs(180);
/// How often sync_loop looks at a server nothing was known to change
const IDLE_CHECK: Duration = Duration::from_secs(60);

/// This server's copy here was (or is being) changed: sync_loop looks at it closely.
pub fn mark_changed(id: &str) {
    CHANGED.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(id.to_string(), Instant::now() + CHANGED_FOR);
}

/// mark_changed for whichever server on another machine has its game folder here
/// (a map or a skin downloaded straight into it).
pub fn mark_changed_dir(game_dir: &Path) {
    for e in load().into_iter().filter(|e| e.remote.is_some() && e.dir.join(&e.game) == game_dir) {
        mark_changed(&e.id);
    }
}

/// Whether sync_loop should walk this server's files now: changed lately, or not
/// looked at for a minute.
fn due(id: &str, last_walk: Option<Instant>) -> bool {
    let hot = CHANGED.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(id).copied()).is_some_and(|t| Instant::now() < t);
    hot || last_walk.is_none_or(|t| t.elapsed() >= IDLE_CHECK)
}

// ---- keeping a server on another machine in step with this computer's copy --------------

/// What was last uploaded: path -> (size, modified seconds).
type Manifest = std::collections::BTreeMap<String, (u64, u64)>;

fn manifest_path(e: &Entry) -> PathBuf {
    e.dir.join(".uploaded.json")
}

/// A server whose bot brain update isn't finished: its copy here has (or is getting) the new
/// foundation and plugins, but its engine side (on a Linux machine, the machine's own
/// foundation) doesn't yet. Set before the copy here changes, cleared when update_files
/// finishes. Meanwhile the update is offered again (setup_api::server_outdated) and a Linux
/// server only gets its settings, not plugins built for the new engine. In the server's
/// folder beside the game (never uploaded), so it outlasts an app restart.
fn engine_pending_path(e: &Entry) -> PathBuf {
    e.dir.join(".engine-update-pending")
}

pub fn engine_update_pending(e: &Entry) -> bool {
    engine_pending_path(e).exists()
}

fn hold_engine_update(e: &Entry) -> Result<(), String> {
    sys::write_atomic(&engine_pending_path(e), b"1\n").map_err(|err| crate::i18n::Msg::new("servers.couldntNoteUpdateServers", "Couldn't note the update in the server's folder ({{reason}}).").arg("reason", &err).en())
}

/// hold_engine_update around `start`, which starts the job that changes the copy here: noted
/// first (so nothing built for the new engine goes up while it runs), and taken back if the job
/// didn't start (one noted before, by an update that stopped part way, stays).
pub fn hold_engine_update_for<T>(e: &Entry, start: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let before = engine_update_pending(e);
    hold_engine_update(e)?;
    let r = start();
    if r.is_err() && !before {
        engine_update_done(e);
    }
    r
}

pub(crate) fn engine_update_done(e: &Entry) {
    let _ = std::fs::remove_file(engine_pending_path(e));
}

/// What a sync sends while the server's engine update isn't finished (engine_update_pending):
/// only its settings (data/), and the upload record moves on for those alone, so the rest goes
/// up once the update is in.
fn held_back(saved: Option<&Manifest>, now: &Manifest, changed: &mut std::collections::HashSet<String>, gone: &mut Vec<String>) -> Option<Manifest> {
    let settings = |k: &String| k.starts_with("addons/amxmodx/data/");
    changed.retain(settings);
    gone.retain(settings);
    let mut m = saved?.clone();
    for k in changed.iter() {
        if let Some(v) = now.get(k) {
            m.insert(k.clone(), *v);
        }
    }
    for k in gone.iter() {
        m.remove(k);
    }
    Some(m)
}

/// The same file as recorded (records from before kept whole seconds)
fn same_file(old: &(u64, u64), now: &(u64, u64)) -> bool {
    old.0 == now.0 && (old.1 == now.1 || (old.1 < 100_000_000_000 && now.1 / 1_000_000_000 == old.1))
}

/// Files the server on the machine keeps itself: the plugin or a command typed in the game
/// writes them there, and the app reads and edits them on the machine directly
/// (remote::game_file / put_game_file). Sent once when the server is set up, so a
/// template's admins, mutes and map lists come along; never again after that, and never
/// removed from the machine.
const MACHINE_KEPT: &[&str] = &[
    "addons/amxmodx/configs/users.ini",
    "addons/amxmodx/data/gamemodes/gags.txt",
    "addons/amxmodx/data/gamemodes/favorites.txt",
    "addons/amxmodx/data/gamemodes/hidden_maps.txt",
];

/// Files the server on the machine writes itself, or the app keeps only here: never sent
/// from this computer's copy, and never removed from the machine (the ban lists are
/// edited on the machine directly, see admins.rs; stats, matches and the map history are
/// written by the plugin; seen.json and reports.json are this computer's record of what
/// it read from the machine's logs).
pub(crate) fn server_owned(key: &str) -> bool {
    const DATA: &str = "addons/amxmodx/data/gamemodes/";
    let data_file = key.strip_prefix(DATA).filter(|f| !f.contains('/'));
    matches!(key, "banned.cfg" | "listip.cfg")
        || MACHINE_KEPT.contains(&key)
        || data_file.is_some_and(|f| {
            matches!(
                f,
                "status.json" | "recent.txt" | "stats.json" | "stats.json.part" | "playtime.txt" | "matches.json" | "scrim_status.json" | "bots.txt" | "seen.json" | "reports.json" | "content_status.json" | "content_left_out.txt"
            )
        })
        || key.starts_with("addons/amxmodx/logs/")
        || key.ends_with(".log")
        || key.ends_with(".reading")
        || key.ends_with(".taking")
}

/// Files the plugin writes that aren't the server's own record: sent when this computer
/// changed them (an add-on switched with the server off), but not when everything goes
/// up again after Valve's update, where the copy here may be older than the machine's.
fn plugin_written(key: &str) -> bool {
    matches!(key, "addons/amxmodx/configs/plugins-gamemode.ini" | "addons/amxmodx/configs/plugins-gmaddons.ini")
}

/// The settings and records under addons/amxmodx/data that a machine keeps as it has them when
/// everything goes up again after Valve's update (Send::AllButData). Not the dictionaries in
/// data/lang: they're Loner-Strike's text, and a machine without them shows raw keys
/// ("ML_NOTFOUND: PB_RTV_WANTS_MAP") for every message, menu and vote.
fn machine_settings(key: &str) -> bool {
    key.starts_with("addons/amxmodx/data/") && !key.starts_with("addons/amxmodx/data/lang/")
}

/// The record of what's on the machine after a sync sent `changed`: those as they are here, the
/// rest as the last record had them. A file it didn't send (a setting the machine keeps, after
/// Valve's update) isn't recorded as there, so a later sync still sends it when it changes here
/// or when the machine never had it.
fn recorded_after(saved: Option<&Manifest>, now: &Manifest, changed: &std::collections::HashSet<String>) -> Manifest {
    now.iter()
        .filter_map(|(k, v)| if changed.contains(k) { Some((k.clone(), *v)) } else { saved.and_then(|s| s.get(k)).map(|o| (k.clone(), *o)) })
        .collect()
}

/// What a sync sends and removes, from the record of the last upload (`saved`) and what's
/// here now. (changed, gone)
fn plan_sync(mode: Send, saved: Option<&Manifest>, now: &Manifest) -> (std::collections::HashSet<String>, Vec<String>) {
    match (saved, mode) {
        // (first: after Valve's update put stock configs back, the record can't be trusted)
        (_, Send::AllButData) => (now.keys().filter(|k| !machine_settings(k) && !plugin_written(k)).cloned().collect(), vec![]),
        (_, Send::Everything) => (now.keys().cloned().collect(), vec![]),
        (Some(old), Send::Changes) => (
            now.iter().filter(|(k, v)| !old.get(*k).is_some_and(|o| same_file(o, v))).map(|(k, _)| k.clone()).collect(),
            // a record from before a file became the server's own, or stopped being sent
            // (upload_filter: 1.1.0 sent a host's own Reunion): it isn't gone, so it stays on the machine
            old.keys().filter(|k| !now.contains_key(*k) && !server_owned(k) && upload_filter(Path::new(k))).cloned().collect(),
        ),
        (None, Send::Changes) => (std::collections::HashSet::new(), vec![]),
    }
}

/// Writes the record of what was uploaded, unless it's what's there already (most
/// rounds nothing changed). Whether it wrote.
/// An update put back on a Linux server's machine and in the copy here (setup_api put_in): what
/// it changed leaves the upload record, so the next sync checks each of those again and the machine
/// ends up as this copy, whatever of it went up before the update stopped. `paths` are relative to
/// the server's folder (the game's own are in the record).
pub fn forget_uploaded(e: &Entry, paths: &[String]) {
    forget_in(&manifest_path(e), &e.game, paths);
}

/// 2.0.0's sync after Valve's update recorded Loner-Strike's dictionaries (data/lang) as sent
/// without sending them, so machines updated that way have none, and an update leaves them out
/// again (setup only rewrites a dictionary that changed). Once per server, they leave the upload
/// record, so the next sync sends every one.
fn resend_dictionaries_once(mp: &Path, game: &str) {
    let done = mp.with_file_name(".uploaded-lang-201");
    if done.exists() {
        return;
    }
    forget_in(mp, game, &[format!("{game}/addons/amxmodx/data/lang")]);
    let _ = std::fs::write(&done, "");
}

fn forget_in(mp: &Path, game: &str, paths: &[String]) {
    let Some(mut m) = std::fs::read_to_string(mp).ok().and_then(|t| serde_json::from_str::<Manifest>(&t).ok()) else { return };
    let prefix = format!("{game}/");
    let before = m.len();
    for p in paths {
        if let Some(rel) = p.strip_prefix(&prefix) {
            // (a folder: everything in it)
            let folder = format!("{rel}/");
            m.retain(|k, _| k != rel && !k.starts_with(&folder));
        }
    }
    if m.len() != before {
        let _ = sys::write_atomic(mp, serde_json::to_string(&m).unwrap_or_default().as_bytes());
    }
}

fn save_manifest(path: &Path, saved: Option<&Manifest>, now: &Manifest) -> bool {
    if saved == Some(now) {
        return false;
    }
    sys::write_atomic(path, serde_json::to_string(now).unwrap_or_default().as_bytes()).is_ok()
}

/// This computer's copy as it is now (what upload_filter lets through, minus files the
/// app brings back from the machine).
fn current_files(e: &Entry) -> Manifest {
    let gdir = e.dir.join(&e.game);
    let mut m = Manifest::new();
    for f in crate::archive::walk(&gdir) {
        let Ok(rel) = f.strip_prefix(&gdir) else { continue };
        if !upload_filter(rel) {
            continue;
        }
        let key = rel.to_string_lossy().replace('\\', "/");
        if server_owned(&key) {
            continue;
        }
        let Ok(meta) = std::fs::metadata(&f) else { continue };
        // nanoseconds: two saves within the same second still differ
        let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos() as u64).unwrap_or(0);
        m.insert(key, (meta.len(), modified));
    }
    m
}

/// Notes that a change waits for the server's next restart (kept in the server list).
pub fn set_pending_restart(id: &str, what: Pending) {
    let Some(e) = get(id) else { return };
    let p = &e.pending_restart;
    let already = match what {
        Pending::Files => p.files,
        Pending::Options => p.options,
        Pending::Hltv => p.hltv,
        Pending::Sounds => p.sounds,
    };
    if already {
        return;
    }
    // sounds come in with the next map: remember which map is on now
    let map = if what == Pending::Sounds { current_map(&e).unwrap_or_default() } else { String::new() };
    let _ = edit(|l| {
        for x in l.iter_mut().filter(|x| x.id == id) {
            let p = &mut x.pending_restart;
            match what {
                Pending::Files => p.files = true,
                Pending::Options => p.options = true,
                Pending::Hltv => p.hltv = true,
                Pending::Sounds => {
                    p.sounds = true;
                    p.sounds_map = map.clone();
                }
            }
        }
    });
}

/// The map a running server is playing (None if it doesn't answer).
fn current_map(e: &Entry) -> Option<String> {
    let g = game_for(&e.id, || None)?;
    let st = g.state();
    (st["online"] == json!(true)).then(|| st["state"]["map"].as_str().unwrap_or("").to_string())
}

/// Sounds waiting for a map change: cleared once the server plays another map (asked
/// only while something's waiting, and the server is up).
pub fn check_sounds_pending(e: &Entry) {
    if !e.pending_restart.sounds || !running(&e.id) {
        return;
    }
    let Some(now) = current_map(e) else { return };
    if !now.is_empty() && !now.eq_ignore_ascii_case(&e.pending_restart.sounds_map) {
        clear_sounds_pending(&e.id);
    }
}

/// The map changed (or restarted): sounds are in.
pub fn clear_sounds_pending(id: &str) {
    if get(id).is_some_and(|e| e.pending_restart.sounds) {
        let _ = edit(|l| {
            for x in l.iter_mut().filter(|x| x.id == id) {
                x.pending_restart.sounds = false;
                x.pending_restart.sounds_map.clear();
            }
        });
    }
}

/// The server started or stopped: everything waiting is in (or will be at its start).
fn clear_pending_restart(id: &str) {
    // and ask the machine again next time rather than show what it was a moment ago
    if let Some(m) = SEEN.lock().unwrap().as_mut() {
        m.remove(id);
    }
    if get(id).is_some_and(|e| e.pending_restart != PendingRestart::default()) {
        let _ = edit(|l| l.iter_mut().filter(|e| e.id == id).for_each(|e| e.pending_restart = PendingRestart::default()));
    }
}

/// The server a game is (None for the player's own game).
pub fn id_of(g: &Game) -> Option<String> {
    if !g.dedicated {
        return None;
    }
    load().into_iter().find(|e| e.dir == g.hl && e.game == g.name).map(|e| e.id)
}

/// Whether a file sent to the machine is only used once the map changes or the server
/// restarts (plugins, modules, models, sounds, maps), not straight away like the
/// settings the app reloads. The game folder's own .txt files (mapcycle.txt, motd.txt)
/// are read again as they're needed.
fn needs_restart(key: &str) -> bool {
    let root_txt = !key.contains('/') && key.to_ascii_lowercase().ends_with(".txt");
    !key.starts_with("addons/amxmodx/data/") && !key.starts_with("addons/amxmodx/configs/") && !key.ends_with(".nav") && !root_txt
}

/// Brings the machine in step with this computer's copy: uploads files that are new or
/// changed since the last upload and removes ones the app uploaded that are gone here.
/// Files the server writes itself (stats, its saved settings, logs) were never uploaded
/// by the app after setup, so they're left alone. `everything`: send it all (setup).
/// Returns (sent, removed).
pub fn sync(e: &Entry, everything: bool) -> Result<(usize, usize), String> {
    sync_as(e, if everything { Send::Everything } else { Send::Changes }, &|_, _| {})
}

/// sync, telling `progress` (bytes sent, bytes in all) while files go up.
pub fn sync_with_progress(e: &Entry, progress: &dyn Fn(u64, u64)) -> Result<(usize, usize), String> {
    sync_as(e, Send::Changes, progress)
}

/// What a sync sends.
#[derive(Clone, Copy, PartialEq)]
enum Send {
    /// what changed since the last one (or, with no record of one, what the machine lacks)
    Changes,
    /// every file (a fresh setup)
    Everything,
    /// every file but the settings, which the machine keeps (after Valve's files were updated)
    AllButData,
}

/// How each server's last upload went: (when, Ok((sent, removed)) or Err(why)), for diagnostics.
static LAST_SYNC: Mutex<Option<HashMap<String, (Instant, Result<(usize, usize), String>)>>> = Mutex::new(None);

/// How a server's last upload went this session: (seconds ago, result).
pub fn last_sync(id: &str) -> Option<(u64, Result<(usize, usize), String>)> {
    LAST_SYNC.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(id).map(|(at, r)| (at.elapsed().as_secs(), r.clone()))
}

fn sync_as(e: &Entry, mode: Send, progress: &dyn Fn(u64, u64)) -> Result<(usize, usize), String> {
    let r = sync_files(e, mode, progress);
    if e.remote.is_some() {
        if let Err(why) = &r {
            crate::diagnostics::log_error(&format!("sync {}", e.name), why);
        }
        LAST_SYNC.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(e.id.clone(), (Instant::now(), r.clone()));
    }
    r
}

fn sync_files(e: &Entry, mode: Send, progress: &dyn Fn(u64, u64)) -> Result<(usize, usize), String> {
    let everything = mode == Send::Everything;
    let _g = sync_guard();
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.serverComputer", "That server is on this computer.").en())?;
    // deleted or being rebuilt since the caller looked: nothing to send (and nothing to
    // make again on either side)
    match get(&e.id) {
        Some(now) if (everything || now.ready) && e.dir.join(&e.game).is_dir() => {}
        _ => return Ok((0, 0)),
    }
    copy_navs(e);
    // the bases saved in Play, into the copy here: they go up with the rest (savedbases.rs)
    crate::savedbases::carry_quietly(e);
    // set up again (all of it going up): the mic spammers' soundboard, sent straight to the machine
    // and never part of the copy, goes again too (STAB L4)
    if everything {
        crate::botvoice::micspam::forget_sent(&e.id);
    }
    let to = format!("{}/{}", crate::remote::server_dir(&e.id), e.game);
    resend_dictionaries_once(&manifest_path(e), &e.game);
    let saved: Option<Manifest> = std::fs::read_to_string(manifest_path(e)).ok().and_then(|t| serde_json::from_str(&t).ok());
    let now = current_files(e);
    let (mut changed, mut gone) = plan_sync(mode, saved.as_ref(), &now);
    if saved.is_none() && mode == Send::Changes {
        // a server from before the app kept a record: only what the machine doesn't have
        // goes up. What's there stays (it may have changed on the machine, and sending all
        // of it, maps included, would tie up the connection for minutes)
        let there = crate::remote::list_files(r, &to)?;
        changed = now.keys().filter(|k| !there.contains(*k)).cloned().collect();
    }
    // its bot brain update didn't finish on the machine: settings only (see held_back)
    let held = (mode == Send::Changes && engine_update_pending(e)).then(|| held_back(saved.as_ref(), &now, &mut changed, &mut gone));
    if everything {
        // a new server: the template's admins, mutes and map lists go up once
        changed.extend(MACHINE_KEPT.iter().filter(|k| e.dir.join(&e.game).join(k).is_file()).map(|k| k.to_string()));
    }
    if !changed.is_empty() {
        crate::remote::upload_dir_with(r, &e.dir.join(&e.game), &to, &|rel: &Path| changed.contains(&rel.to_string_lossy().replace('\\', "/")), progress)?;
    }
    for chunk in gone.chunks(80) {
        crate::remote::remove_in(r, &chunk.iter().map(|g| format!("{to}/{g}")).collect::<Vec<_>>())?;
    }
    match &held {
        // (what was sent: after Valve's update the settings stay as the machine has them, and the
        // record keeps what it knew of them)
        None if mode == Send::AllButData => {
            save_manifest(&manifest_path(e), saved.as_ref(), &recorded_after(saved.as_ref(), &now, &changed));
        }
        None => {
            save_manifest(&manifest_path(e), saved.as_ref(), &now);
        }
        // (no record yet: the next sync compares with the machine again)
        Some(None) => {}
        Some(Some(m)) => {
            save_manifest(&manifest_path(e), saved.as_ref(), m);
        }
    }
    let touched = || changed.iter().chain(gone.iter());
    if touched().any(|p| p.starts_with("addons/amxmodx/data/") || p.starts_with("addons/amxmodx/configs/")) {
        if let Some(rc) = e.rcon() {
            let _ = rc.send("amx_reloadadmins;gm_vipreload;gm_extrasreload;gm_commreload;gm_scrimreload;gm_botchat_reload");
        }
    }
    // plugins, modules, models, sounds, maps: only loaded when a map starts
    if !everything {
        // sounds: the next map precaches them; the rest only at a restart
        if touched().any(|p| needs_restart(p) && !p.starts_with("sound/")) {
            set_pending_restart(&e.id, Pending::Files);
        }
        if touched().any(|p| p.starts_with("sound/")) {
            set_pending_restart(&e.id, Pending::Sounds);
        }
    }
    Ok((changed.len(), gone.len()))
}

/// Renames the server whose data folder is `data` (Play with friends sets the name players
/// see; the server list keeps the same one). Nothing for the player's own game.
pub fn rename_by_data(data: &Path, name: &str) {
    let name: String = crate::sharing::clean_name(name);
    let of = |e: &Entry| e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes");
    if name.is_empty() || !load().iter().any(|e| of(e) == data && e.name != name) {
        return;
    }
    let _ = edit(|l| l.iter_mut().filter(|e| of(e) == data).for_each(|e| e.name = name.clone()));
}

/// The server on another machine a Game is about (None for any other game).
pub fn entry_for(g: &Game) -> Option<Entry> {
    g.remote.as_ref()?;
    load().into_iter().find(|e| e.remote.is_some() && e.dir == g.hl && e.game == g.name)
}

/// Brings files the plugin rewrote on the machine (`keys`, relative to the game folder)
/// back into this computer's copy, and records them as uploaded, so the next sync
/// doesn't send the old copy back over them. A file that isn't on the machine is
/// removed here too.
pub fn pull_files(e: &Entry, keys: &[&str]) -> Result<(), String> {
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.serverComputer", "That server is on this computer.").en())?;
    let _g = sync_guard();
    let gdir = e.dir.join(&e.game);
    let got = crate::remote::cat_files(r, &format!("{}/{}", crate::remote::server_dir(&e.id), e.game), keys)?;
    let path = manifest_path(e);
    let saved: Option<Manifest> = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok());
    let mut m = saved.clone().unwrap_or_default();
    for (k, data) in keys.iter().zip(got) {
        let p = gdir.join(k);
        match data {
            Some(bytes) => {
                if let Some(d) = p.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                sys::write_atomic(&p, &bytes).map_err(|err| crate::i18n::Msg::new("servers.couldntSave", "Couldn't save {{file}} ({{reason}}).").arg("file", &k).arg("reason", &err).en())?;
            }
            None => {
                let _ = std::fs::remove_file(&p);
            }
        }
        // (only with a record: without one the next sync compares with the machine itself)
        if saved.is_some() {
            match std::fs::metadata(&p) {
                Ok(meta) => {
                    let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos() as u64).unwrap_or(0);
                    m.insert(k.to_string(), (meta.len(), modified));
                }
                Err(_) => {
                    m.remove(*k);
                }
            }
        }
    }
    if saved.is_some() {
        save_manifest(&path, saved.as_ref(), &m);
    }
    Ok(())
}

/// Every few seconds: servers on other machines get what changed here (a mod installed,
/// a map downloaded, a plugin added), whichever page did it.
static SYNCING: Mutex<()> = Mutex::new(());
/// When sync_loop tries a server again after it failed
static RETRY_AT: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);

/// Held while a server's files go up, and while one is deleted or wiped, so the two
/// never cross.
fn sync_guard() -> std::sync::MutexGuard<'static, ()> {
    SYNCING.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn sync_loop() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        // when each server's files were last walked
        let mut walked: HashMap<String, Instant> = HashMap::new();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(6));
            // not while a setup job runs (it may be writing the copy); teaching bots maps
            // only writes this computer's game, so syncs go on meanwhile
            let job = setup::current();
            if job.state == "running" && job.kind != crate::navs::JOB_KIND {
                continue;
            }
            // a machine that failed is left alone for a minute
            let mut wait = RETRY_AT.lock().unwrap_or_else(|e| e.into_inner());
            let wait = wait.get_or_insert_with(HashMap::new);
            for e in load().into_iter().filter(|e| e.ready && e.remote.is_some()) {
                if wait.get(&e.id).is_some_and(|t| Instant::now() < *t) {
                    continue;
                }
                // walking every file is the costly part: only for a server changed lately,
                // else once a minute (a change nothing told us about still goes up)
                if !due(&e.id, walked.get(&e.id).copied()) {
                    continue;
                }
                walked.insert(e.id.clone(), Instant::now());
                match sync(&e, false) {
                    Ok(_) => {
                        wait.remove(&e.id);
                        // (a machine that was away when the app opened: once a session)
                        if let Some(r) = &e.remote {
                            migrate_remote_secrets(r, &e.id, &e.game, false);
                        }
                        // (the owner's own links to maps elsewhere: into the server's settings, once)
                        move_owner_links(&e);
                        look_at_own_reunion(&e, false);
                        // start options saved while the machine couldn't be reached, or its
                        // service and helpers (lsrcon) from an older Loner-Strike: written
                        // again now (checked once a run; it doesn't restart the server)
                        static CHECKED: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);
                        let first = CHECKED.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(Default::default).insert(e.id.clone());
                        let old = first && e.remote.as_ref().is_some_and(|r| !crate::remote::service_current(r, &e.id).unwrap_or(true));
                        if e.service_stale || old {
                            // (a game already running keeps the sandbox it started in, an older
                            // version's: it gets this one's at its next start, so one is asked for)
                            if write_service(&e).is_ok() && old && running(&e.id) {
                                set_pending_restart(&e.id, Pending::Options);
                            }
                        }
                    }
                    Err(_) => {
                        wait.insert(e.id.clone(), Instant::now() + Duration::from_secs(60));
                    }
                }
            }
        });
    });
}

/// The bots' navigation files this computer's games have learned (CS 1.6 ships none),
/// so the server's bots know those maps without learning them again: a newer one here
/// replaces the server's copy, nothing is ever deleted (navs.rs has the rules).
fn copy_navs(e: &Entry) {
    // reading the game's maps folders (and, for a new map on a machine, asking it): once
    // a minute is plenty
    static LAST: Mutex<Option<HashMap<String, Instant>>> = Mutex::new(None);
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let last = last.get_or_insert_with(HashMap::new);
        if last.get(&e.id).is_some_and(|t| t.elapsed() < Duration::from_secs(60)) {
            return;
        }
        last.insert(e.id.clone(), Instant::now());
    }
    crate::navs::copy_to_server(e, None, true);
}

/// Bot navigation that came into this computer's game since its servers started (the nav pack):
/// into every server running here now. A map a server loaded without a nav is loaded again for
/// its bots by the plugin once the file is there (gamemodes.sma task_learn_guard; H3, c13 Arch
/// bench). A map a server is playing on a nav of its own waits for its next map change (navs::
/// Loaded, S-035): the bot brain's next save of its map knowledge would overwrite the pack's.
/// Servers on other machines get them with their next upload (sync_files), which waits the same way.
pub fn send_new_navs() {
    let running: Vec<String> = with_runs(|r| r.procs.keys().cloned().collect());
    for e in load().into_iter().filter(|e| e.remote.is_none() && e.ready && running.contains(&e.id)) {
        let sent = crate::navs::copy_to_server(&e, None, true);
        if !sent.sent.is_empty() {
            eprintln!("nav pack: {} got {}", e.name, sent.sent.join(", "));
        }
        if !sent.waiting.is_empty() {
            eprintln!("nav pack: {} is playing {}: sent at its next map change", e.name, sent.waiting.join(", "));
            navs_wait(&e.id, &sent.waiting);
        }
    }
}

/// What a server has loaded, for sending navs (navs::Loaded).
pub fn loaded_map(e: &Entry) -> crate::navs::Loaded {
    if !running(&e.id) {
        return crate::navs::Loaded::Stopped;
    }
    match current_map(e) {
        Some(m) if !m.is_empty() => crate::navs::Loaded::Map(m),
        _ => crate::navs::Loaded::Unknown,
    }
}

/// Maps waiting to go into servers running here (navs::Loaded), by server id, and whether the
/// thread that sends them is on (both under the one lock, so a map noted as it ends isn't missed).
static NAVS_WAITING: Mutex<NavsWaiting> = Mutex::new(NavsWaiting { maps: None, sending: false });

struct NavsWaiting {
    maps: Option<HashMap<String, std::collections::BTreeSet<String>>>,
    sending: bool,
}
/// How often the waiting maps are tried, and the longest they're tried for (after that, a
/// server's next start sends them, or the next nav pack run).
const NAVS_RETRY_EVERY: Duration = Duration::from_secs(15);
const NAVS_WAIT_MOST: Duration = Duration::from_secs(12 * 3600);

/// Notes `maps` as waiting for server `id` (one on this computer) to play another map.
pub fn navs_wait(id: &str, maps: &[String]) {
    if maps.is_empty() || get(id).is_none_or(|e| e.remote.is_some()) {
        return;
    }
    let mut w = NAVS_WAITING.lock().unwrap_or_else(|p| p.into_inner());
    w.maps.get_or_insert_with(HashMap::new).entry(id.to_string()).or_default().extend(maps.iter().map(|m| m.to_lowercase()));
    if !w.sending {
        w.sending = true;
        std::thread::spawn(send_waiting_navs);
    }
}

/// Tries the waiting maps every few seconds: each goes in once its server plays another map;
/// a server that stopped gets them at its start. Ends when nothing waits, or after NAVS_WAIT_MOST.
fn send_waiting_navs() {
    let until = Instant::now() + NAVS_WAIT_MOST;
    loop {
        std::thread::sleep(NAVS_RETRY_EVERY);
        let now: Vec<(String, Vec<String>)> = {
            let mut w = NAVS_WAITING.lock().unwrap_or_else(|p| p.into_inner());
            let list = w.maps.get_or_insert_with(HashMap::new);
            if list.is_empty() || Instant::now() >= until {
                list.clear();
                w.sending = false;
                return;
            }
            list.iter().map(|(id, maps)| (id.clone(), maps.iter().cloned().collect())).collect()
        };
        for (id, maps) in now {
            let mut still = Vec::new();
            if let Some(e) = get(&id).filter(|e| e.ready && e.remote.is_none() && running(&e.id)) {
                for m in &maps {
                    let s = crate::navs::copy_to_server(&e, Some(m), true);
                    if !s.sent.is_empty() {
                        eprintln!("nav pack: {} got {} (after a map change)", e.name, s.sent.join(", "));
                    }
                    still.extend(s.waiting);
                }
            }
            let mut w = NAVS_WAITING.lock().unwrap_or_else(|p| p.into_inner());
            let list = w.maps.get_or_insert_with(HashMap::new);
            // (only the maps tried now: one noted meanwhile stays)
            if let Some(left) = list.get_mut(&id) {
                for m in &maps {
                    if !still.iter().any(|x| x.eq_ignore_ascii_case(m)) {
                        left.remove(m);
                    }
                }
                if left.is_empty() {
                    list.remove(&id);
                }
            }
        }
    }
}

/// Writes a server's service on its machine again (its start options), and notes
/// whether that worked: if not, it's tried again before the next start and by the
/// background sync, so a change made while the machine was away isn't lost.
pub fn write_service(e: &Entry) -> Result<(), String> {
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.serverComputer", "That server is on this computer.").en())?;
    let set = |stale: bool, problem: &str| {
        if get(&e.id).is_some_and(|x| x.service_stale != stale || x.service_problem != problem) {
            let _ = edit(|l| {
                l.iter_mut().filter(|x| x.id == e.id).for_each(|x| {
                    x.service_stale = stale;
                    x.service_problem = problem.to_string();
                })
            });
        }
    };
    // (from the list as it is now: the start options may have changed since `e` was read)
    let now = get(&e.id).unwrap_or_else(|| e.clone());
    // (a unit from before 2.0's fence about to be replaced: the links in its folder the fence won't
    // follow any more are looked at first, so its settings can say why a map no longer opens)
    if !now.extra_folders_checked && !crate::remote::service_current(r, &now.id).unwrap_or(true) {
        move_owner_links(&now);
    }
    let mut said = String::new();
    let ok = crate::remote::exec_script(r, &now.id, &crate::remote::service_sh(&now.id, &now.game, &launch_args(&now), &now.connect()), |l| {
        said.push_str(l);
        said.push('\n');
    });
    match ok {
        Ok(0) => {
            set(false, "");
            Ok(())
        }
        Ok(_) => {
            // (a folder of the owner's linked where the fence won't follow: the unit from before stays,
            // and it's said how to put it right, here and on the server's page)
            if let Some(why) = crate::remote::moved_refusal(&said, crate::i18n::Msg::new("remote.movedThenStart", "then start the server. Until then it keeps its service from the older Loner-Strike.").en()) {
                set(true, &why);
                return Err(why);
            }
            set(true, "");
            Err(crate::remote::problem(&said).unwrap_or_else(|| crate::i18n::Msg::new("servers.savedHereButServers", "Saved here, but the server's service couldn't be updated. It's tried again before the server next starts.").en()))
        }
        Err(err) => {
            set(true, "");
            Err(crate::i18n::Msg::new("servers.savedHereButServers2", "Saved here, but the server's machine couldn't be reached to update its service ({{reason}}). It's tried again before the server next starts.").arg("reason", &err).en())
        }
    }
}

/// Puts this computer's copy of a server's files on its machine, all of it (setup).
pub fn upload(e: &Entry) -> Result<u64, String> {
    sync(e, true).map(|(n, _)| n as u64)
}

/// Sets up a server on a Linux machine over SSH: the machine and Valve's server first
/// (remote::SETUP_SH), then Loner-Strike built here like any server, uploaded, and run
/// as a service. Returns (id, job).
pub fn create_remote(req: NewRemote, client: Install, res: PathBuf) -> Result<(String, String), String> {
    let name = crate::sharing::clean_name(&req.name);
    if name.is_empty() {
        return Err(crate::i18n::Msg::new("servers.giveServerName", "Give the server a name.").en().into());
    }
    if !["cstrike", "czero"].contains(&req.game.as_str()) {
        return Err(crate::i18n::Msg::new("servers.pickCounterStrike1", "Pick Counter-Strike 1.6 or Condition Zero.").en().into());
    }
    let join_pw = req.password.trim().to_string();
    if !crate::sharing::password_ok(&join_pw) {
        return Err(crate::i18n::Msg::new("browser.passwordsCanUseLettersNumbers", "Passwords can use letters, numbers, - and _ (up to 24).").en().into());
    }
    let mut info = remote_of(&req)?;
    // the machine the player confirmed, and no other: connecting checks its identity
    // against this fingerprint, now and every time after
    if !req.host_key.starts_with("SHA256:") {
        return Err(crate::i18n::Msg::new("servers.checkServerFirst", "Check the server first.").en().into());
    }
    info.host_key = Some(req.host_key.clone());
    let (_, arch) = crate::remote::exec(&info, "uname -m")
        .map_err(|e| if e.contains("identity") { "The server's fingerprint isn't the one you confirmed. Check the server again.".to_string() } else { e })?;
    if arch.trim() != "x86_64" {
        return Err(crate::i18n::Msg::new("servers.machineCounterStrikeServer", "That machine is {{arch}}. The Counter-Strike server only runs on x86 (AMD or Intel) machines.").arg("arch", &arch.trim()).en());
    }
    if client.kind == "crossover" && !Path::new(CROSSOVER_WINE).is_file() {
        return Err(crate::i18n::Msg::new("servers.crossoverIsntInstalledApplications2", "CrossOver isn't installed in Applications. It's needed here to build the server's plugins.").en().into());
    }
    let catalog = setup::components::load_catalog(&res)?;
    let (source, components) = match template_source(&req.template, &req.game, &client, &catalog) {
        Some((dir, comps)) => (Some(dir), comps),
        None if req.template == "fresh" || req.template.is_empty() => (None, req.components.clone()),
        None => return Err(crate::i18n::Msg::new("servers.templateIsntThereAny", "That template isn't there any more, or it's for the other game.").en().into()),
    };
    let root = root_for(&client)?;
    let list = load();
    // its game port: the one asked for, else the first no other server there uses; checked
    // against the app's list and what listens on the machine now, before anything changes
    let port = match req.port {
        Some(p) => p,
        None => suggest_remote_port(&info, &list, "").ok_or_else(|| crate::i18n::Msg::new("servers.everyGamePortMachine", "Every game port on this machine (27015 to 27019) is used by another server already.").en())?,
    };
    let live = crate::remote::listening(&info).map(|(udp, _)| udp)?;
    remote_port_free(port, &info, &list, "", Some(&live))?;
    let id = slug_in(&name, &list, &root);
    let entry = Entry {
        id: id.clone(),
        name: name.clone(),
        game: req.game.clone(),
        port,
        dir: root.join(&id),
        kind: client.kind.clone(),
        bottle: client.bottle.clone(),
        visibility: req.visibility.filter(|v| ["lan", "unlisted", "listed"].contains(&v.as_str())).unwrap_or_else(|| "unlisted".into()),
        map: default_map(),
        maxplayers: default_slots(),
        ready: false,
        imported: false,
        hltv: Default::default(), voice: Default::default(), chatty: Default::default(), botvoice: Default::default(),
        restart: None,
        remote: Some(info.clone()),
        setup_with: Some(SetupWith { template: req.template.clone(), components: req.components.clone(), password: join_pw.clone() }),
        listen_ip: String::new(),
        extra_args: String::new(), tick_rate: None,
        bots_when_empty: None,
        ls_listed: false,
        public_address: None, web_status: Default::default(), pending_restart: Default::default(), service_stale: false, keep_running: None, notify_joins: None, notify_helpers: None, auto_update: None, own_copies: false, extra_folders: vec![], extra_folders_checked: true, suggested_folders: vec![], blocked_links: vec![], service_problem: String::new(),
    };
    make_server_dir(&entry)?;
    edit(|l| l.push(entry.clone()))?;
    let job = remote_setup(entry, source, components, res).inspect_err(|_| {
        let _ = edit(|l| l.retain(|e| e.id != id));
    })?;
    Ok((id, job))
}

/// Runs remote::SETUP_SH on the machine (the machine, Valve's server and the engine
/// add-ons; safe to run again, which is also how Valve's updates come in), showing its
/// stages and Valve's download on the job.
pub(crate) fn machine_setup(job: &setup::Job, r: &crate::remote::RemoteInfo, id: &str, g: &str) -> Result<(), String> {
    // the script reports its stages; Valve's download reports its own progress
    const STAGES: &[(&str, f64, &str)] = &[
        ("packages", 0.03, "Installing the 32-bit libraries the server needs"),
        ("firewall", 0.07, "Opening the game ports in the machine's firewall, closing RCON to the internet"),
        ("security", 0.08, "Turning on automatic security updates and fail2ban"),
        ("steamcmd", 0.1, "Getting SteamCMD"),
        ("server", 0.15, "Downloading the server from Valve (a few minutes)"),
        ("foundation", 0.88, "Installing Metamod-P, AMX Mod X and ReGameDLL"),
        ("reunion", 0.95, "Setting up players with their own copy of the game"),
        ("ready", 1.0, "The machine is ready"),
    ];
    let mut failed = String::new();
    let mut last = String::new();
    let script = format!("{} {} bash -s", crate::remote::setup_env(id, g), crate::remote::ONE_AT_A_TIME);
    let mut each = |line: &str| {
        if let Some(stage) = line.strip_prefix("@@STEP ") {
            if let Some((_, f, text)) = STAGES.iter().find(|(s, _, _)| *s == stage) {
                job_progress(job, *f, text);
            }
        } else if let Some(why) = line.strip_prefix("@@FAIL ") {
            failed = why.to_string();
        } else if let Some((f, text)) = parse_progress(line) {
            job_progress(job, 0.15 + f * 0.75, &text);
        } else if !line.trim().is_empty() {
            last = line.trim().chars().take(160).collect();
        }
    };
    let mut code = crate::remote::exec_stream(r, &script, crate::remote::setup_machine_sh().as_bytes(), &mut each)?;
    if code == 0 {
        // (SteamCMD's folders writable for SteamCMD and Valve's download only; the rest, in the
        // server's own folder)
        code = crate::remote::script_in(r, &crate::gamelimits::Fence::Setup(crate::remote::server_dir(id)), &crate::remote::setup_steam_sh(id, g), &mut each)?;
        if code == 0 {
            code = crate::remote::script_in(r, &crate::gamelimits::Fence::server(id), &crate::remote::setup_foundation_sh(id, g, &[]), &mut each)?;
        }
    }
    if code != 0 {
        if code == 75 {
            return Err(crate::i18n::Msg::new("remote.setupBusy", "Another setup is still running on that machine. Try again in a few minutes.").en());
        }
        return Err(if !failed.is_empty() { failed } else if let Some(why) = crate::remote::problem(&last) { why } else if !last.is_empty() { format!("Setup on the server stopped: {last}") } else { "Setup on the server stopped.".into() });
    }
    Ok(())
}

/// The setup job for a server on another machine (also "Try again" after a setup that
/// stopped: every step is safe to run again). Returns the job id.
fn remote_setup(entry: Entry, source: Option<PathBuf>, components: Vec<String>, res: PathBuf) -> Result<String, String> {
    let g = entry.game.clone();
    let host = entry.remote.as_ref().map(|r| r.host.clone()).unwrap_or_default();
    let steps = vec![
        setup::server_step(&g, "srv-machine", &format!("Setting up {host}: libraries, firewall, Valve's server"), 10.0),
        setup::server_step(&g, "srv-settings", "Copying settings and admins", 0.3),
        setup::server_step(&g, "srv-upload", "Uploading Loner-Strike to the server (this can take a few minutes)", 1.5),
        setup::server_step(&g, "srv-service", "Starting it as a service", 0.3),
        setup::server_step(&g, "srv-done", "Finishing up", 0.1),
    ];
    let server = entry.id.clone();
    setup::start_job_for("server", Some(&server), steps, move |job| {
        let r = entry.remote.clone().unwrap();
        job.run(&format!("{g}/srv-machine"), || machine_setup(job, &r, &entry.id, &g))?;
        // this computer's copy: the game's own liblist.gam from the machine, then Loner-Strike
        // built into it like any server
        let gdir = entry.dir.join(&g);
        std::fs::create_dir_all(&gdir).map_err(|e| e.to_string())?;
        let liblist = crate::remote::read_file(&r, &format!("{}/{g}/liblist.gam", crate::remote::server_dir(&entry.id)))?;
        std::fs::write(gdir.join("liblist.gam"), liblist).map_err(|e| e.to_string())?;
        let plan = setup::plan_install(entry.install(), &[g.clone()], &components, &res, false)?;
        job.insert_before(&format!("{g}/srv-settings"), plan.step_list());
        let store = Arc::new(crate::gamebanana::MapStore::new_server(&entry.dir, &gdir, &sys::app_dir(), Arc::new(Mutex::new(None))));
        setup::install_into(job, &plan, &res, Some(store))?;
        let data = gdir.join("addons/amxmodx/data/gamemodes");
        job.run(&format!("{g}/srv-settings"), || {
            if let Some(src) = &source {
                // (a copy of your own game: the bases you saved in Play come as Play's, below)
                let mine = is_own_game_template(&entry);
                copy_tree(&src.join("addons/amxmodx/data/gamemodes"), &data, true, &|rel: &Path| settings_filter(rel) && !(mine && is_saved_bases(rel)))?;
                // and its own plugins, which go up with the rest (not their sources: upload_filter)
                crate::plugins::carry(src, &gdir)?;
            }
            let _ = std::fs::create_dir_all(&data);
            crate::savedbases::carry_quietly(&entry);
            carry_start_mode(&entry, &entry.dir.join(&g));
            // the password from the form, or the one it has now when this runs again
            let pw = Some(join_password(&entry)).filter(|p| !p.is_empty()).or(entry.setup_with.as_ref().map(|w| w.password.clone())).unwrap_or_default();
            write_join(&data, &entry.name, &pw, bots_when_empty(&entry), false)?;
            // the panel's RCON password, which the plugin reads on the machine
            crate::gamesecrets::ensure_panel_password(&data)?;
            // (a first setup only: set up again, the machine's own count stays as the game saved it)
            if !entry.ready {
                ensure_bot_count(&gdir)?;
            }
            for f in ["banned.cfg", "listip.cfg"] {
                let p = gdir.join(f);
                if !p.exists() {
                    let _ = std::fs::write(p, "");
                }
            }
            Ok(())
        })?;
        job.run(&format!("{g}/srv-upload"), || upload(&entry).map(|n| setup::Progress::detail(job, &format!("{n} files uploaded"))))?;
        job.run(&format!("{g}/srv-service"), || {
            let mut failed = String::new();
            let code = crate::remote::exec_script(&r, &entry.id, &crate::remote::service_sh(&entry.id, &entry.game, &launch_args(&entry), &entry.connect()), |line| {
                if !line.starts_with("@@") && !line.trim().is_empty() {
                    failed = line.trim().to_string();
                }
            })?;
            if code != 0 {
                return Err(crate::i18n::Msg::new("servers.couldntSetUpService", "Couldn't set up the service ({{failed}}).").arg("failed", &failed).en());
            }
            check_own_copies(&entry)?;
            crate::remote::systemctl(&r, &entry.id, "start")?;
            // shared control on the server itself (helpers don't need this computer on);
            // the server works without it, so a problem here is only noted
            if let Err(why) = crate::control::agent::install(&entry, &res) {
                setup::Progress::note(job, &format!("Shared control isn't set up on the server yet: {why} It's tried again when you invite someone."));
            }
            Ok(())
        })?;
        job.run(&format!("{g}/srv-done"), || edit(|l| {
            l.iter_mut().filter(|e| e.id == entry.id).for_each(|e| {
                e.ready = true;
                // (the join password setup used isn't kept once it's done: the server has it)
                if let Some(w) = e.setup_with.as_mut() {
                    w.password.clear();
                }
            })
        }))?;
        // a rebuilt machine gets its website status page back (if it can't, its status says why)
        crate::webstatus::refresh(&entry.id);
        Ok(())
    })
}

/// A failed bot brain update put back on its Linux machine (setup_api::send_back_owed): the server's
/// part of setup again from its foundation on, with the foundation the machine had
/// (setup::foundation::LINUX_FOUNDATIONS), in the game's sandbox; then every Loner-Strike file sent
/// again over it from this copy (put back already), as update_files does.
pub(crate) fn foundation_again(e: &Entry, f: &crate::setup::foundation::LinuxFoundation) -> Result<(), String> {
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.serverComputer", "That server is on this computer.").en())?;
    let (mut failed, mut last) = (String::new(), String::new());
    let code = crate::remote::script_in(r, &crate::gamelimits::Fence::server(&e.id), &crate::remote::setup_foundation_sh(&e.id, &e.game, &f.env()), |line| {
        if let Some(why) = line.strip_prefix("@@FAIL ") {
            failed = why.to_string();
        } else if !line.starts_with("@@") && !line.trim().is_empty() {
            last = line.trim().chars().take(160).collect();
        }
    })?;
    if code != 0 {
        if code == 75 {
            return Err(crate::i18n::Msg::new("remote.setupBusy", "Another setup is still running on that machine. Try again in a few minutes.").en());
        }
        return Err(if !failed.is_empty() { failed } else if let Some(why) = crate::remote::problem(&last) { why } else { format!("Setup on the server stopped: {last}") });
    }
    sync_as(e, Send::AllButData, &|_, _| {}).map(|_| ())
}

/// Every Loner-Strike file sent to a Linux server's machine again from this copy, as after an engine
/// update (the settings stay as the machine has them): a send-back whose record couldn't be read
pub(crate) fn send_all_again(e: &Entry) -> Result<(), String> {
    sync_as(e, Send::AllButData, &|_, _| {}).map(|_| ())
}

/// Files an update changed (`paths`, relative to the server's folder), sent to its Linux machine
/// again as this copy has them (put back: the last good version), and the ones the update added
/// removed there, through a sync's own uploads and removals (in the game's sandbox); the upload
/// record follows them. Files the server keeps itself are never sent or removed.
pub(crate) fn send_again(e: &Entry, paths: &[String]) -> Result<(), String> {
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.serverComputer", "That server is on this computer.").en())?;
    let _g = sync_guard();
    let prefix = format!("{}/", e.game);
    let keys: std::collections::BTreeSet<String> = paths.iter().filter_map(|p| p.strip_prefix(&prefix)).filter(|k| !server_owned(k)).map(str::to_string).collect();
    let gdir = e.dir.join(&e.game);
    let now = current_files(e);
    let send: std::collections::HashSet<String> = keys.iter().filter(|k| now.contains_key(*k)).cloned().collect();
    // (only one that isn't here at all: one here that isn't sent stays as the machine has it)
    let gone: Vec<String> = keys.iter().filter(|k| !now.contains_key(*k) && std::fs::symlink_metadata(gdir.join(k)).is_err()).cloned().collect();
    let to = format!("{}/{}", crate::remote::server_dir(&e.id), e.game);
    if !send.is_empty() {
        crate::remote::upload_dir_with(r, &gdir, &to, &|rel: &Path| send.contains(&rel.to_string_lossy().replace('\\', "/")), &|_, _| {})?;
    }
    for chunk in gone.chunks(80) {
        crate::remote::remove_in(r, &chunk.iter().map(|g| format!("{to}/{g}")).collect::<Vec<_>>())?;
    }
    let mp = manifest_path(e);
    if let Some(saved) = std::fs::read_to_string(&mp).ok().and_then(|t| serde_json::from_str::<Manifest>(&t).ok()) {
        let mut m = saved.clone();
        for k in &keys {
            match now.get(k) {
                Some(v) => {
                    m.insert(k.clone(), *v);
                }
                None => {
                    m.remove(k);
                }
            }
        }
        save_manifest(&mp, Some(&saved), &m);
    }
    Ok(())
}

/// Re-downloads Valve's files into the base copy and refreshes the server's engine files.
pub fn update_files(e: Entry, res: Option<PathBuf>) -> Result<String, String> {
    if running(&e.id) || process_alive(&e) {
        return Err(crate::i18n::Msg::new("servers.stopServerFirst", "Stop the server first.").en().into());
    }
    let g = e.game.clone();
    if let Some(r) = e.remote.clone() {
        // on the machine: the setup script again (SteamCMD checks Valve's files, the add-ons
        // are put back), then every Loner-Strike file sent again over whatever it replaced
        let host = r.host.clone();
        let steps = vec![
            setup::server_step(&g, "srv-machine", &format!("Updating {host}: Valve's server files"), 10.0),
            setup::server_step(&g, "srv-upload", "Sending Loner-Strike's files again (this can take a few minutes)", 1.5),
            setup::server_step(&g, "srv-control", "Updating the service and shared control", 0.2),
        ];
        let res = res.ok_or_else(|| crate::i18n::Msg::new("servers.lonerStrikesModFiles", "Loner-Strike's mod files are missing from the app. Reinstalling the app should fix it.").en())?;
        let id = e.id.clone();
        return setup::start_job_for("server", Some(&id), steps, move |job| {
            job.run(&format!("{g}/srv-machine"), || machine_setup(job, &r, &e.id, &g))?;
            // everything but the settings goes up again over what setup put back (the
            // machine's own stats and bans stay as they are)
            job.run(&format!("{g}/srv-upload"), || sync_as(&e, Send::AllButData, &|_, _| {}).map(|_| ()))?;
            // (the server works without it: only noted)
            job.run(&format!("{g}/srv-control"), || {
                // the game's service as this version writes it (its sandbox), from the next start
                if let Err(why) = write_service(&e) {
                    setup::Progress::note(job, &format!("The server's service wasn't updated: {why}"));
                }
                if let Err(why) = crate::control::agent::install(&e, &res) {
                    setup::Progress::note(job, &format!("Shared control on the server wasn't updated: {why}"));
                }
                // the machine and its files are this version's now: plugins go up again, and an
                // update that didn't go in before is no longer owed there
                engine_update_done(&e);
                crate::setup_api::forgive(&e);
                // the website status page as this version writes it (its routes, its status
                // script), if it's on (nothing otherwise; a problem shows in its status)
                crate::webstatus::refresh(&e.id);
                Ok(())
            })
        });
    }
    let dir = e.dir.clone();
    engine_job(e, dir)
}

/// Valve's files checked again and the server engine put in `dir`: the server's folder, or the
/// copy its update is prepared in (updateswap.rs).
pub(crate) fn engine_job(e: Entry, dir: PathBuf) -> Result<String, String> {
    let g = e.game.clone();
    let base = e.dir.parent().ok_or_else(|| crate::i18n::Msg::new("servers.isntServerFolderLoner", "That isn't a server folder Loner-Strike can use.").en())?.join(".base");
    let steps = vec![
        setup::server_step(&g, "srv-steamcmd", "Getting SteamCMD", 0.5),
        setup::server_step(&g, "srv-download", "Checking Valve's server files", 8.0),
        setup::server_step(&g, "srv-copy", "Updating the server", 1.0),
        setup::server_step(&g, "srv-engine", "Installing Loner-Strike's server engine", 0.5),
    ];
    let id = e.id.clone();
    setup::start_job_for("server", Some(&id), steps, move |job| {
        job.run(&format!("{g}/srv-steamcmd"), || ensure_steamcmd(job))?;
        job.run(&format!("{g}/srv-download"), || download_hlds(job, &base, &g))?;
        // engine files only: never the game folders, which hold Loner-Strike's changes
        job.run(&format!("{g}/srv-copy"), || {
            copy_tree(&base, &dir, true, &|rel: &Path| rel.components().count() == 1 && rel.extension().map(|x| x != "gam").unwrap_or(true)).map(|_| ())
        })?;
        // Valve's engine files just came back: Loner-Strike's go over them again
        job.run(&format!("{g}/srv-engine"), || install_engine(job, &dir, &g, e.own_copies))?;
        // (in a copy: once that's swapped in)
        if dir == e.dir {
            engine_update_done(&e);
        }
        Ok(())
    })
}

/// Loner-Strike's server engine on a dedicated server on this computer: our ReHLDS (Valve's
/// engine with ReHLDS's fixes, and it tells the bots who is talking on voice), ReAPI for
/// plugins, and Reunion when the server allows players with their own copy of the game
/// (`own_copies`, reunion.rs; off: see set_reunion). Everything is downloaded first,
/// so a failed download changes nothing. The Valve files it replaces are kept in .valve-engine
/// the first time, to go back to.
/// relocalizebugfix, which earlier versions put in, is taken out of Metamod's list: it was
/// built for ReHLDS API 2 and never loads on ours (API 3; `meta list` shows it as "fail"). The
/// bot brain does its job now ('#' in chat drawn as a fullwidth sign; '%' and '#' in names).
fn install_engine(job: &dyn setup::Progress, dir: &Path, game: &str, own_copies: bool) -> Result<(), String> {
    use setup::foundation::{REAPI, REHLDS};
    // (someone's own reunion.cfg that isn't safe with the setting: said before anything changes)
    if own_copies {
        reunion_cfg_now(&dir.join(game))?;
    }
    let tmp = setup::TempDir::new()?;
    let get = |p: &setup::foundation::Pinned, sub: &str| -> Result<PathBuf, String> {
        let file = setup::fetch::download(p.url, Some(p.sha256), p.what, job)?;
        let to = tmp.0.join(sub);
        setup::fetch::unpack(&file, &to)?;
        Ok(to)
    };
    // (all three before anything changes)
    let rh = get(&REHLDS, "rh")?;
    let ra = get(&REAPI, "reapi")?;
    let reu = if own_copies { Some(get(&setup::foundation::REUNION, "reunion")?) } else { None };

    let (bin, engine) = if crate::gamebin::LINUX { (rh.join("bin").join("linux32"), "engine_i486.so") } else { (rh.join("bin").join("win32"), "swds.dll") };
    if !bin.join(engine).is_file() {
        return Err(crate::i18n::Msg::new("servers.rehldsDownloadMissingEngine", "The ReHLDS download is missing its engine. Try again.").en().into());
    }
    let keep = dir.join(".valve-engine");
    for (full, rel) in setup::foundation::tree(&bin) {
        let dest = dir.join(&rel);
        let kept = keep.join(&rel);
        if dest.is_file() && !kept.exists() {
            copy_engine_file(&dest, &kept)?;
        }
        copy_engine_file(&full, &dest)?;
    }

    let gdir = dir.join(game);
    let reapi = if crate::gamebin::LINUX { "addons/amxmodx/modules/reapi_amxx_i386.so" } else { "addons/amxmodx/modules/reapi_amxx.dll" };
    copy_engine_file(&ra.join(reapi), &gdir.join(reapi))?;

    for w in set_reunion(&gdir, reu.as_deref(), false)? {
        job.note(&w);
    }
    let _ = std::fs::remove_dir_all(gdir.join("addons/relocalizebugfix"));
    Ok(())
}

fn copy_engine_file(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    sys::retry_in_use(|| std::fs::copy(from, to)).map(|_| ()).map_err(|e| crate::i18n::Msg::new("servers.couldntCopyIfServer", "Couldn't copy {{file}} ({{reason}}). If the server is running, stop it and try again.").arg("file", &to.display()).arg("reason", &e).en())
}

/// A game folder's reunion.cfg files on this computer, in every place Reunion looks
fn local_reunion_cfgs(gdir: &Path) -> Result<crate::reunion::Cfgs, String> {
    let read = |dir: &Path| match sys::read_latin1(&dir.join(crate::reunion::CFG)) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        // (there, but nobody can tell what's in it)
        Err(e) => Err(crate::i18n::Msg::new("fastdl.couldntRead", "Couldn't read {{path}} ({{reason}}).").arg("path", &crate::reunion::CFG).arg("reason", &e).en()),
    };
    let mut c = crate::reunion::Cfgs { game: read(gdir)?, ..Default::default() };
    for d in crate::reunion::cfg_dirs(&std::fs::read(gdir.join("addons/metamod/plugins.ini")).unwrap_or_default()) {
        c.own.extend(read(&gdir.join(d))?);
    }
    if let Some(root) = gdir.parent() {
        c.root = read(root)?;
    }
    Ok(c)
}

/// The reunion.cfg a game folder on this computer has to get (None: what's there stays), or why
/// what Reunion would read can't be used with the setting on (every place it looks: reunion::Cfgs).
fn reunion_cfg_now(gdir: &Path) -> Result<Option<String>, String> {
    local_reunion_cfgs(gdir)?.needed()
}

/// How an owner's own Reunion is set up (a line for it in plugins.ini while our setting is off),
/// for the server's page: "safe", "unsafe" with what to change (reunion::cfg_problems), or
/// "unknown" when it couldn't be read. Only said: it's theirs, so nothing is changed or refused.
/// Null: it isn't loaded, or has no settings (it doesn't start then).
fn own_reunion_state(loaded: bool, cfgs: impl FnOnce() -> Result<crate::reunion::Cfgs, String>) -> Value {
    if !loaded {
        return Value::Null;
    }
    match cfgs().map(|c| c.problems()) {
        Ok(None) => Value::Null,
        Ok(Some(p)) if p.is_empty() => json!({"state": "safe"}),
        Ok(Some(p)) => json!({"state": "unsafe", "settings": p}),
        Err(_) => json!({"state": "unknown"}),
    }
}

/// own_reunion_state of servers on other machines, as last looked at (and when)
static OWN_REUNION: Mutex<Option<HashMap<String, (Instant, Value)>>> = Mutex::new(None);

/// own_reunion_state for the app's server view: read now on this computer, as last seen on a
/// machine (look_at_own_reunion)
fn own_reunion_view(e: &Entry) -> Value {
    if e.own_copies || !e.ready {
        return Value::Null;
    }
    if e.remote.is_some() {
        return OWN_REUNION.lock().unwrap_or_else(|p| p.into_inner()).as_ref().and_then(|m| m.get(&e.id)).map(|(_, v)| v.clone()).unwrap_or(Value::Null);
    }
    let gdir = e.dir.join(&e.game);
    let ini = std::fs::read(gdir.join("addons/metamod/plugins.ini")).unwrap_or_default();
    own_reunion_state(crate::reunion::loaded(&ini, crate::gamebin::LINUX), || local_reunion_cfgs(&gdir))
}

/// Looks at an owner's own Reunion on a server's machine: every ten minutes in the background
/// (sync_loop), and at a start (`now`). A machine that can't be reached keeps what was seen last.
fn look_at_own_reunion(e: &Entry, now: bool) {
    let Some(r) = e.remote.as_ref().filter(|_| !e.own_copies) else { return };
    {
        let mut m = OWN_REUNION.lock().unwrap_or_else(|p| p.into_inner());
        let m = m.get_or_insert_with(HashMap::new);
        let last = m.get(&e.id).map(|(_, v)| v.clone());
        if !now && m.get(&e.id).is_some_and(|(t, _)| t.elapsed() < Duration::from_secs(600)) {
            return;
        }
        // (noted first: one that can't be reached isn't asked again at once)
        m.insert(e.id.clone(), (Instant::now(), last.unwrap_or(Value::Null)));
    }
    let Ok(ini) = crate::remote::read_file_opt(r, &format!("{}/{}/addons/metamod/plugins.ini", crate::remote::server_dir(&e.id), e.game)) else { return };
    let v = own_reunion_state(crate::reunion::loaded(&ini.unwrap_or_default(), true), || remote_reunion_cfgs(r, e));
    OWN_REUNION.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(HashMap::new).insert(e.id.clone(), (Instant::now(), v));
}

/// Before every start of a server with "Allow players with their own copy of the game" on: its
/// reunion.cfg checked again (it may have been edited), Loner-Strike's own put back as it should
/// be. An Err doesn't start it. Nothing at all for a server with the setting off.
pub(crate) fn check_own_copies(e: &Entry) -> Result<(), String> {
    if !e.own_copies {
        return Ok(());
    }
    let Some(r) = &e.remote else {
        let gdir = e.dir.join(&e.game);
        if let Some(t) = reunion_cfg_now(&gdir)? {
            sys::write_atomic(&gdir.join(crate::reunion::CFG), t.as_bytes()).map_err(|err| err.to_string())?;
        }
        return Ok(());
    };
    let c = remote_reunion_cfgs(r, e)?;
    let new = c.needed()?;
    // (ours, edited or gone: the machine's setup step writes it again)
    if new.is_some() && c.game.as_deref().is_none_or(|t| !crate::reunion::cfg_problems(t).is_empty()) {
        apply_own_copies(e)?;
    }
    Ok(())
}

/// A Linux server's reunion.cfg files, as its machine has them in every place Reunion looks
fn remote_reunion_cfgs(r: &crate::remote::RemoteInfo, e: &Entry) -> Result<crate::reunion::Cfgs, String> {
    let dir = format!("{}/{}", crate::remote::server_dir(&e.id), e.game);
    let ini = crate::remote::read_file_opt(r, &format!("{dir}/addons/metamod/plugins.ini"))?.unwrap_or_default();
    let mut rels = vec![crate::reunion::CFG.to_string(), format!("../{}", crate::reunion::CFG)];
    rels.extend(crate::reunion::cfg_dirs(&ini).iter().filter(|d| !d.is_empty()).map(|d| format!("{d}/{}", crate::reunion::CFG)));
    let names: Vec<&str> = rels.iter().map(String::as_str).collect();
    let mut got = crate::remote::cat_files(r, &dir, &names)?.into_iter().map(|f| f.map(|b| crate::rcon::latin1(&b)));
    Ok(crate::reunion::Cfgs { game: got.next().flatten(), root: got.next().flatten(), own: got.flatten().collect() })
}

/// Reunion in a game folder on this computer, from its unpacked download `reu` (refused with
/// someone's own reunion.cfg that isn't safe, with nothing changed), or None: the setting's off.
/// Off, its plugins.ini line is taken out when the owner just turned it off (`turned_off`) or the
/// setting was on here before (reunion.cfg is ours); a line the owner added themselves, with
/// their own reunion.cfg, stays through setup and updates. Its files and reunion.cfg always
/// stay, so its salt and the players' IDs do. Also takes relocalizebugfix out of plugins.ini.
/// What the owner should know comes back. A missing plugins.ini is an error (Metamod isn't set up).
fn set_reunion(gdir: &Path, reu: Option<&Path>, turned_off: bool) -> Result<Vec<String>, String> {
    let linux = crate::gamebin::LINUX;
    let ini = gdir.join("addons/metamod/plugins.ini");
    // as bytes: the file may not be UTF-8, and its other lines must stay as they are
    let missing = || crate::i18n::Msg::new("servers.metamodPluginsIniMissing", "Metamod's plugins.ini is missing from the server ({{path}}). Repair the server and try again.").arg("path", &ini.display()).en();
    let Ok(text) = std::fs::read(&ini) else {
        // (with Reunion off there's nothing to take out: only said)
        return match reu {
            Some(_) => Err(missing().into()),
            None => Ok(vec![missing().into()]),
        };
    };
    let out = without_relocalizebugfix(&text).unwrap_or_else(|| text.clone());
    let out = match reu {
        Some(reu) => {
            let cfg = reunion_cfg_now(gdir)?;
            copy_engine_file(&reu.join(crate::reunion::dll(linux)), &gdir.join(crate::reunion::dll(linux)))?;
            if let Some(t) = cfg {
                sys::write_atomic(&gdir.join(crate::reunion::CFG), t.as_bytes()).map_err(|e| e.to_string())?;
            }
            crate::reunion::with_plugins_line(&out, linux).unwrap_or(out)
        }
        None if turned_off || sys::read_latin1(&gdir.join(crate::reunion::CFG)).is_ok_and(|t| t.starts_with(crate::reunion::MARK)) => crate::reunion::without_plugins_line(&out).unwrap_or(out),
        None => out,
    };
    if out != text {
        sys::write_atomic(&ini, &out).map_err(|e| e.to_string())?;
    }
    Ok(Vec::new())
}

/// Setup's progress where nobody watches it (a setting's download)
struct Unwatched;
impl setup::Progress for Unwatched {
    fn detail(&self, _: &str) {}
    fn fraction(&self, _: f64) {}
    fn note(&self, _: &str) {}
}

/// "Allow players with their own copy of the game" as `e` has it now, put in place: Reunion
/// downloaded and loaded first, or its plugins.ini line taken out (on this computer, or the
/// machine's own setup step for a Linux server). From the next start. Refused, with nothing
/// changed, when a reunion.cfg of the owner's isn't safe with it on.
pub(crate) fn apply_own_copies(e: &Entry) -> Result<Vec<String>, String> {
    let gdir = e.dir.join(&e.game);
    let Some(r) = &e.remote else {
        let reu = if e.own_copies {
            reunion_cfg_now(&gdir)?;
            let p = &setup::foundation::REUNION;
            let file = setup::fetch::download(p.url, Some(p.sha256), p.what, &Unwatched)?;
            let tmp = setup::TempDir::new()?;
            setup::fetch::unpack(&file, &tmp.0)?;
            Some(tmp)
        } else {
            None
        };
        return set_reunion(&gdir, reu.as_ref().map(|t| t.0.as_path()), !e.own_copies);
    };
    // (someone's own file: before the machine changes anything)
    if e.own_copies {
        remote_reunion_cfgs(r, e)?.needed()?;
    }
    let sh = crate::remote::setup_server_stage(&e.id, &e.game, "reunion", &format!("REU_OFF={}", if e.own_copies { 0 } else { 1 })).ok_or_else(|| crate::i18n::Msg::new("remote.appsSetupScriptMissing", "The app's setup script is missing a part.").en())?;
    let (mut failed, mut last) = (String::new(), String::new());
    let code = crate::remote::script_in(r, &crate::gamelimits::Fence::server(&e.id), &sh, |l| {
        if let Some(why) = l.strip_prefix("@@FAIL ") {
            failed = why.to_string();
        } else if !l.starts_with("@@") && !l.trim().is_empty() {
            last = l.trim().chars().take(160).collect();
        }
    })?;
    if code != 0 {
        return Err(if failed.is_empty() { crate::i18n::Msg::new("servers.didntWorkMachine", "It didn't work on the machine ({{last}}).").arg("last", &last).en().into() } else { failed });
    }
    if e.own_copies {
        remote_reunion_cfgs(r, e)?.needed()?;
    }
    // its unit checks it before every start on the machine while it's on (remote.rs service_sh);
    // if that couldn't be written now, it's tried again before the next start
    let _ = write_service(e);
    Ok(Vec::new())
}

/// Metamod's plugins.ini without its relocalizebugfix lines (None when it has none)
fn without_relocalizebugfix(text: &[u8]) -> Option<Vec<u8>> {
    let has = |l: &[u8]| l.windows(16).any(|w| w.eq_ignore_ascii_case(b"relocalizebugfix"));
    if !has(text) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len());
    for line in text.split_inclusive(|&b| b == b'\n') {
        if !has(line) {
            out.extend_from_slice(line);
        }
    }
    Some(out)
}

// ---- bringing in a server the player already runs ------------------------------------

/// `key "value"` or `key value` from a .cfg
/// P5 (QA4-F F5): the panel's RCON password file (the plugin sets rcon_password from it as a map
/// loads, and the app knocks with it). Servers made before 1.0 may not have it: it's written from
/// the server's own rcon_password (server.cfg), so tools that know that one keep working, else a
/// new one. Only on this computer, only with Loner-Strike's plugins there, never over a file
/// that's there. True when it wrote one.
pub(crate) fn ensure_panel_rcon(e: &Entry) -> bool {
    if e.remote.is_some() {
        return false;
    }
    let g = e.dir.join(&e.game);
    let data = g.join("addons/amxmodx/data/gamemodes");
    crate::gamesecrets::migrate(&data);
    let file = data.join(crate::gamesecrets::PANEL_RCON);
    if std::fs::read_to_string(&file).is_ok_and(|t| !t.trim().is_empty()) || !g.join("addons/amxmodx/plugins/gamemodes.amxx").is_file() {
        return false;
    }
    let cfg = std::fs::read_to_string(g.join("server.cfg")).unwrap_or_default();
    let pw = cfg_value(&cfg, "rcon_password").filter(|p| p.len() >= 6 && p.chars().all(|c| c.is_ascii_graphic() && c != '"')).unwrap_or_else(crate::gamesecrets::new_panel_password);
    let _ = std::fs::create_dir_all(&data);
    sys::write_secret(&file, format!("{pw}\n").as_bytes()).is_ok()
}

/// At the first start of 1.0 (and every start after: it's quick), the file for every server on
/// this computer that isn't running (a running one keeps what it has until it restarts).
pub fn migrate_panel_rcon() {
    std::thread::spawn(|| {
        // every server's secret files under their .ini names (1.2), running or not: a running
        // one has its RCON password set already, and the next start passes it too (lsrcon.cfg)
        for e in load().iter().filter(|e| e.ready) {
            migrate_local_secrets(e);
            retire_owner_passwords(e);
        }
        // a start's one-shot cfg left behind by a crash (steam.rs: it can hold a join password)
        crate::steam::remove_cmdline_leftovers();
        for e in load().iter().filter(|e| e.remote.is_none() && e.ready) {
            if !with_runs(|r| r.procs.contains_key(&e.id)) && !left_running(e) && ensure_panel_rcon(e) {
                eprintln!("server {}: wrote the panel's RCON password file (made before 1.0)", e.id);
            }
        }
    });
}

fn cfg_value(text: &str, key: &str) -> Option<String> {
    text.lines().rev().find_map(|l| {
        let l = l.split("//").next().unwrap_or("").trim();
        let rest = l.strip_prefix(key)?;
        if !rest.starts_with([' ', '\t']) {
            return None;
        }
        Some(rest.trim().trim_matches('"').to_string())
    })
}

/// Registers an existing HLDS folder (nothing in it is moved or deleted) and brings
/// its name, password and SteamID admins into the app.
/// The server's own welcome page (motd.txt, motd.html or its motdfile) becomes the
/// welcome page, since Loner-Strike's own replaces it once it's added. Valve's
/// stock one is left out. Returns "url", "page" or "" (nothing, or too long).
fn import_motd(game_dir: &Path, cfg: &str, data: &Path) -> &'static str {
    if data.join("welcome.html").exists() || data.join("welcome_url.txt").exists() {
        return "";
    }
    let named = cfg_value(cfg, "motdfile").filter(|f| !f.is_empty() && !f.contains("..") && !f.contains(':'));
    for name in named.into_iter().chain(["motd.html".to_string(), "motd.txt".to_string()]) {
        let Ok(text) = sys::read_latin1(&game_dir.join(&name)) else { continue };
        let t = text.trim();
        let lower = t.to_lowercase();
        if t.is_empty() || lower.contains("counter-strike.net") || lower.contains("steampowered.com") || lower.contains("no_motd") {
            continue;
        }
        if (lower.starts_with("http://") || lower.starts_with("https://")) && !t.contains(char::is_whitespace) {
            let _ = sys::write_latin1(&data.join("welcome_url.txt"), t);
            return "url";
        }
        if t.len() <= crate::welcome::MAX_HTML {
            let _ = sys::write_latin1(&data.join("welcome.html"), t);
            return "page";
        }
        return "";
    }
    ""
}

pub fn import(dir: &Path) -> Result<Value, String> {
    let dir = sys::canonical(dir).map_err(|_| crate::i18n::Msg::new("servers.folderIsntThere", "That folder isn't there.").en())?;
    if !hlds_in(&dir).is_file() {
        return Err(crate::i18n::Msg::new("servers.folderHasNoPick", "That folder has no {{file}}. Pick the folder the dedicated server is in.").arg("file", &HLDS).en());
    }
    let game = ["cstrike", "czero"]
        .into_iter()
        .find(|g| dir.join(g).join("liblist.gam").is_file() && (g == &"cstrike" || !dir.join("cstrike/addons").is_dir()))
        .ok_or_else(|| crate::i18n::Msg::new("servers.noCounterStrike1", "No Counter-Strike 1.6 or Condition Zero folder in there.").en())?;
    let (kind, bottle) = if cfg!(windows) {
        ("windows".to_string(), None)
    } else if crate::gamebin::LINUX {
        ("linux".to_string(), None)
    } else {
        let b = bottle_of(&dir).ok_or_else(|| crate::i18n::Msg::new("servers.macServerHasInside", "On a Mac the server has to be inside a CrossOver bottle (its drive_c), so it can run.").en())?;
        ("crossover".to_string(), Some(b))
    };
    let list = load();
    if list.iter().any(|e| e.dir == dir) {
        return Err(crate::i18n::Msg::new("servers.serverListAlready", "That server is in the list already.").en().into());
    }
    let cfg = sys::read_latin1(&dir.join(game).join("server.cfg")).unwrap_or_default();
    let name = cfg_value(&cfg, "hostname").filter(|n| !n.is_empty()).unwrap_or_else(|| "Imported server".into());
    let name: String = crate::sharing::clean_name(&name);
    let password = cfg_value(&cfg, "sv_password").unwrap_or_default();
    let id = slug(&name, &list);
    let entry = Entry {
        id: id.clone(),
        name: name.clone(),
        game: game.into(),
        port: free_port(&list),
        dir: dir.clone(),
        kind,
        bottle,
        // unlisted like a new server (listing it, and bots on empty with that, is the host's
        // choice), or this network only when its server.cfg says so
        visibility: if cfg_value(&cfg, "sv_lan").as_deref() == Some("1") { "lan".into() } else { default_visibility() },
        map: default_map(),
        maxplayers: default_slots(),
        ready: true,
        imported: true,
        hltv: Default::default(), voice: Default::default(), chatty: Default::default(), botvoice: Default::default(),
        restart: None,
        remote: None,
        setup_with: None,
        listen_ip: String::new(),
        extra_args: String::new(), tick_rate: None,
        bots_when_empty: None,
        ls_listed: false,
        public_address: None, web_status: Default::default(), pending_restart: Default::default(), service_stale: false, keep_running: None, notify_joins: None, notify_helpers: None, auto_update: None, own_copies: false, extra_folders: vec![], extra_folders_checked: false, suggested_folders: vec![], blocked_links: vec![], service_problem: String::new(),
    };
    // name and password as the Friends tab keeps them (it writes friends.cfg only when
    // something changes there, so the server's own server.cfg keeps working meanwhile)
    let data = dir.join(game).join("addons/amxmodx/data/gamemodes");
    let _ = std::fs::create_dir_all(&data);
    if friends(&data).is_none() {
        let _ = sys::write_secret(&data.join(crate::gamesecrets::FRIENDS), json!({"name": name, "password": password}).to_string().as_bytes());
    }
    // the panel uses the server's own RCON password, so existing admin tools keep working
    if let Some(pw) = cfg_value(&cfg, "rcon_password").filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_graphic() && c != '"')) {
        let _ = sys::write_secret(&data.join(crate::gamesecrets::PANEL_RCON), format!("{pw}\n").as_bytes());
    }
    // whether bots play with nobody on: only that line in friends.cfg (and again before
    // each start), so the server's own name and password still come from server.cfg
    let _ = write_bots_line(&entry);
    let welcome = import_motd(&dir.join(game), &cfg, &data);
    let admins = crate::admins::import_users(&dir.join(game), &data);
    // (a server you already had: never marked, so never deleted)
    edit(|l| l.push(entry.clone()))?;
    let loner = setup::record::Record::open(&dir.join(game)).installed("core");
    Ok(json!({"ok": true, "id": id, "admins": admins, "loner": loner, "welcome": welcome}))
}

// ---- running servers ------------------------------------------------------------------

struct Proc {
    child: Child,
    started: Instant,
    /// when it last answered a query (the frozen-server check)
    answered: Instant,
    /// stopped on purpose (don't restart it)
    stopping: bool,
}

#[derive(Default)]
struct Runs {
    procs: HashMap<String, Proc>,
    crashes: HashMap<String, Vec<Instant>>,
    /// why a server isn't running ("crashed 3 times")
    errors: HashMap<String, String>,
}

static RUNS: Mutex<Option<Runs>> = Mutex::new(None);

fn with_runs<T>(f: impl FnOnce(&mut Runs) -> T) -> T {
    let mut r = RUNS.lock().unwrap();
    f(r.get_or_insert_with(Runs::default))
}

pub fn running(id: &str) -> bool {
    if let Some(e) = get(id).filter(|e| e.remote.is_some()) {
        return remote_active(&e);
    }
    with_runs(|r| r.procs.contains_key(id)) || get(id).map(|e| left_running(&e)).unwrap_or(false)
}

/// A server on another machine: is its service running? (asked over SSH, kept a few seconds)
fn remote_active(e: &Entry) -> bool {
    remote_state(e).0
}

static SEEN: Mutex<Option<HashMap<String, (Instant, (bool, u64))>>> = Mutex::new(None);
/// Servers whose state is being asked right now (one question at a time per server)
static ASKING: Mutex<Option<std::collections::HashSet<String>>> = Mutex::new(None);

/// Servers on other machines that didn't answer the last time they were asked (and why)
static UNREACHABLE: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// Why the machine a server is on didn't answer last time, if it didn't.
pub(crate) fn unreachable(id: &str) -> Option<String> {
    UNREACHABLE.lock().unwrap().as_ref().and_then(|m| m.get(id).cloned())
}

/// (running, seconds up), asked over SSH and kept a few seconds. While a question is
/// already out, or the connection is busy, the last answer stands. A machine that
/// doesn't answer isn't shown as running, and `unreachable` says why.
fn remote_state(e: &Entry) -> (bool, u64) {
    let Some(r) = &e.remote else { return (false, 0) };
    let last = SEEN.lock().unwrap().as_ref().and_then(|m| m.get(&e.id).cloned());
    let known = || last.map(|(at, (on, secs))| (on, if on { secs + at.elapsed().as_secs() } else { 0 })).unwrap_or((false, 0));
    if last.is_some_and(|(at, _)| at.elapsed() < Duration::from_secs(4)) {
        return known();
    }
    if !ASKING.lock().unwrap().get_or_insert_with(Default::default).insert(e.id.clone()) {
        return if unreachable(&e.id).is_some() { (false, 0) } else { known() };
    }
    let state = crate::remote::active(r, &e.id);
    ASKING.lock().unwrap().get_or_insert_with(Default::default).remove(&e.id);
    match state {
        Ok(state) => {
            SEEN.lock().unwrap().get_or_insert_with(HashMap::new).insert(e.id.clone(), (Instant::now(), state));
            // running and meant to be listed: back on the server list if it fell off (W2)
            if state.0 && e.ls_listed {
                crate::browser::ensure_listed(&e.connect());
            }
            if let Some(m) = UNREACHABLE.lock().unwrap().as_mut() {
                m.remove(&e.id);
            }
            state
        }
        Err(err) if crate::remote::is_busy(&err) => known(),
        Err(err) => {
            UNREACHABLE.lock().unwrap().get_or_insert_with(HashMap::new).insert(e.id.clone(), err);
            (false, 0)
        }
    }
}


/// A server's state for diagnostics, without asking its machine: (state, last error).
/// A server on another machine says what it said last time it was asked.
pub fn last_state(e: &Entry) -> (String, Option<String>) {
    if !e.ready {
        let job = setup::current();
        let busy = job.kind == "server" && job.state == "running" && job.server.as_ref().is_none_or(|id| *id == e.id);
        return (if busy { "setting up" } else { "setup failed" }.into(), None);
    }
    if e.remote.is_some() {
        let seen = SEEN.lock().unwrap().as_ref().and_then(|m| m.get(&e.id).cloned());
        let state = match seen {
            Some((at, (on, _))) => format!("{} ({})", if on { "running" } else { "stopped" }, crate::diagnostics::ago(at.elapsed().as_secs())),
            None => "not checked yet".into(),
        };
        return (state, unreachable(&e.id).map(|w| format!("machine didn't answer: {w}")));
    }
    let (on, err) = with_runs(|r| (r.procs.contains_key(&e.id), r.errors.get(&e.id).cloned()));
    if on {
        ("running".into(), None)
    } else if left_running(e) {
        ("running (from before the app started)".into(), None)
    } else {
        (if err.is_some() { "crashed" } else { "stopped" }.into(), err)
    }
}

/// A server still up from before the app last closed ("keep servers running"):
/// it answers on its port with its RCON password.
fn left_running(e: &Entry) -> bool {
    // (gm_status: the app's own poll, which the console leaves out; any answer will do,
    // "unknown command" too)
    e.ready && e.rcon().map(|r| r.send("gm_status").is_ok()).unwrap_or(false)
}

pub(crate) fn launch_args(e: &Entry) -> Vec<String> {
    let mut a: Vec<String> = vec!["-console".into(), "-game".into(), e.game.clone(), "-port".into(), e.port.to_string(), "-condebug".into()];
    if e.visibility != "listed" {
        // no heartbeats to Steam's server list. LAN too: sv_lan 1 alone doesn't keep a server
        // off it (Steam's library still registers it, name, map and players; seen 2026-12-11
        // with ISteamApps/GetServersAtAddress). Steam's library then answers no server queries;
        // our ReHLDS (ls11 on) answers them itself, so the LAN browser, favorites, history and
        // the status tools still see the server (sv_ls_queries)
        a.push("-nomaster".into());
    }
    let map = if safe_start_map(&e.map) { e.map.clone() } else { default_map() };
    a.extend([
        "+sv_lan".into(),
        if e.visibility == "lan" { "1" } else { "0" }.into(),
        "+maxplayers".into(),
        e.maxplayers.clamp(2, 32).to_string(),
        "+map".into(),
        map,
    ]);
    if let Some(ip) = e.bind_ip() {
        a.extend(["+ip".into(), ip]);
    }
    // (bots on an empty server aren't a start option: ReGameDLL's game.cfg sets
    // bot_join_after_player back on every map, so friends.cfg carries it, see write_bots_line)
    let extra = extra_args(&e.extra_args).unwrap_or_default();
    let cfg = sys::read_latin1(&e.dir.join(&e.game).join("server.cfg")).unwrap_or_default();
    a.extend(netcode_args(&extra, &cfg, e.remote.is_some() || e.kind == "linux", e.tick_rate));
    a.extend(extra);
    a
}

/// Whether bots play while nobody's on: the host's choice, else on for a server listed
/// in Steam's browser (so it shows players there), off for the others.
pub fn bots_when_empty(e: &Entry) -> bool {
    e.bots_when_empty.unwrap_or(e.visibility == "listed")
}

/// Netcode defaults for a dedicated server (never the player's own listen server, which
/// doesn't come through here): a higher tick rate and update/rate limits that suit
/// today's connections, so what players see is closer to their real ping. A higher
/// sys_ticrate costs CPU, and bots think every tick too: 300 (players get at most 101 updates a
/// second, and on shared-CPU hosts 300 holds steadier than 500; measured on a Hetzner CPX21).
/// Anything the host set in the extra start options or the server's own server.cfg wins
/// (left out here). On a Linux machine -pingboost 1 too (not under Windows or wine,
/// where it does nothing useful).
/// The tick rates a host picks from (sys_ticrate): 300 is the default
pub(crate) const TICK_RATES: &[u32] = &[100, 300, 500, 1000];

pub(crate) const NETCODE: &[(&str, &str)] = &[
    ("sys_ticrate", "300"),
    ("sv_maxupdaterate", "101"),
    ("sv_minupdaterate", "30"),
    ("sv_maxrate", "100000"),
    ("sv_minrate", "25000"),
];

fn netcode_args(extra: &[String], server_cfg: &str, linux: bool, tick: Option<u32>) -> Vec<String> {
    let given = |name: &str| extra.iter().any(|w| w.trim_start_matches(['+', '-']).eq_ignore_ascii_case(name));
    let mut a = Vec::new();
    for (cvar, value) in NETCODE {
        if !given(cvar) && cfg_value(server_cfg, cvar).is_none() {
            // (the tick rate the host picked, in place of the default)
            let value = match tick.filter(|t| *cvar == "sys_ticrate" && TICK_RATES.contains(t)) {
                Some(t) => t.to_string(),
                None => value.to_string(),
            };
            a.extend([format!("+{cvar}"), value]);
        }
    }
    if linux && !given("pingboost") {
        a.extend(["-pingboost".into(), "1".into()]);
    }
    a
}

/// .../Bottles/<bottle>/drive_c/Some Folder/hlds.exe -> C:\Some Folder\hlds.exe
pub(crate) fn windows_path(p: &Path) -> Option<String> {
    let s = p.to_string_lossy();
    let i = s.find("/drive_c/")?;
    Some(format!("C:\\{}", s[i + 9..].replace('/', "\\")))
}

/// The CrossOver bottle a path is in.
fn bottle_of(p: &Path) -> Option<String> {
    let s = p.to_string_lossy();
    let i = s.find("/Bottles/")?;
    let rest = &s[i + 9..];
    rest.find("/drive_c/").map(|j| rest[..j].to_string())
}

fn spawn(e: &Entry) -> Result<Child, String> {
    if !e.hlds().is_file() {
        return Err(crate::i18n::Msg::new("servers.serversFilesAreMissing", "The server's files are missing. Delete it and make it again.").en().into());
    }
    e.pin_address();
    // it may come up with other plugins: its console suggestions are asked for again
    crate::consolehints::forget(&e.id);
    let log = std::fs::File::create(e.dir.join("loner-strike-server.log")).map_err(|err| err.to_string())?;
    // (steam_appid.txt is written here too, before the first start)
    let mut cmd = hlds_command(&e.kind, e.bottle.as_deref(), &e.dir, &e.game, false)?;
    // the panel's RCON password from the start, as on a Linux server's machine (remote.rs
    // service_sh): the plugin sets it too, but one from before 1.2 reads its old file name
    let mut args = launch_args(e);
    if let Some(pw) = crate::gamesecrets::read(&e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes"), crate::gamesecrets::PANEL_RCON).filter(|p| p.chars().all(|c| c.is_ascii_graphic() && c != '"')) {
        if sys::write_secret(&e.dir.join(&e.game).join("lsrcon.cfg"), format!("rcon_password \"{pw}\"\n").as_bytes()).is_ok() {
            args.extend(["+exec".into(), "lsrcon.cfg".into()]);
        }
    }
    cmd.args(args)
        .current_dir(&e.dir)
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(|err| err.to_string())?)
        .stderr(log);
    let child = cmd.spawn().map_err(|err| crate::i18n::Msg::new("servers.serverDidntStart", "The server didn't start ({{reason}}).").arg("reason", &err).en())?;
    // not tied to the app: whether servers stop with it is decided when it quits
    // (main.rs), so turning "Keep servers running" on also keeps the ones already going.
    // Its pid is kept, so one the app lost track of (a crash) can still be ended.
    // (with its start time: a pid alone can belong to another program after a while, procmatch.rs)
    let _ = std::fs::write(pid_file(e), crate::procmatch::pid_file_text(child.id()));
    Ok(child)
}

fn pid_file(e: &Entry) -> PathBuf {
    e.dir.join("loner-strike-server.pid")
}

/// Ends this server's process from an earlier session that the app lost track of
/// (it crashed or was force-quit), if it's still there: only when the pid is still
/// this server (its path in the command line on a Mac, hlds.exe on Windows).
fn end_leftover(e: &Entry) {
    let file = pid_file(e);
    let Ok(text) = std::fs::read_to_string(&file) else { return };
    // only the very program the app started: the pid, its executable and its start time
    // (Windows reuses pids quickly; another server or program may have this one now)
    if let Some((pid, started)) = crate::procmatch::parse_pid_file(&text) {
        // (CrossOver's wine is given the server's Windows path, C:\...\hlds.exe)
        let win = windows_path(&e.hlds());
        // (ended, then waited for: Windows lets go of its files only once it's really gone; on
        // Windows it ran as the windowless copy, or as hlds.exe from an older version)
        if let Some(exe) = hlds_programs(&e.dir).into_iter().find(|exe| crate::procmatch::end_if_ours(pid, started, exe, win.as_deref())) {
            for _ in 0..50 {
                if !crate::procmatch::is_ours(pid, started, &exe, win.as_deref()) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    let _ = std::fs::remove_file(&file);
    end_wine_side(e);
}

/// Whether this server's program is running on this computer, whether or not it answers: one
/// the app started this session or an earlier one, or (a Mac, Linux) one started from its folder
/// some other way. On Windows such a one shows in the files it holds (updateswap::in_use).
pub(crate) fn process_alive(e: &Entry) -> bool {
    if e.remote.is_some() {
        return false;
    }
    if with_runs(|r| r.procs.get_mut(&e.id).is_some_and(|p| !matches!(p.child.try_wait(), Ok(Some(_))))) {
        return true;
    }
    if left_alive(e) {
        return true;
    }
    #[cfg(unix)]
    {
        let mut c = sys::command("ps");
        c.args(["-axo", "pid=,command="]);
        let ps = sys::run_output(c, Duration::from_secs(5)).map(|(_, out, _)| out).unwrap_or_default();
        if let Some(win) = windows_path(&e.hlds()) {
            return !crate::procmatch::wine_side_pids(&ps, &win, std::process::id()).is_empty();
        }
        let commands: String = ps.lines().filter_map(|l| l.trim_start().split_once(char::is_whitespace).map(|(_, c)| format!("{}\n", c.trim_start()))).collect();
        return crate::procmatch::runs(&commands, &e.hlds().to_string_lossy());
    }
    #[cfg(not(unix))]
    false
}

/// Whether the program the app started in an earlier session (its pid file) is still running
fn left_alive(e: &Entry) -> bool {
    let Some((pid, started)) = std::fs::read_to_string(pid_file(e)).ok().and_then(|t| crate::procmatch::parse_pid_file(&t)) else { return false };
    hlds_programs(&e.dir).iter().any(|exe| crate::procmatch::is_ours(pid, started, exe, windows_path(&e.hlds()).as_deref()))
}

/// Waits until a server's program has really ended and nothing holds its files (a stop, or the
/// server's answers ending, comes before that). An Err: what's still in the way, after `limit`.
pub(crate) fn wait_files_free(e: &Entry, changes: &[crate::updateswap::Change], limit: Duration) -> Result<(), String> {
    if let Some(r) = &e.remote {
        // a service the app doesn't see running can still be starting again and again: one whose
        // game crashes as it starts (a 1.1 server on a Linux older than its plugins, 2.0 bench
        // proof). Stopped too, and waited for, or the update finds it up for a moment and gives up
        if crate::remote::service_busy(r, &e.id).unwrap_or(false) {
            let _ = crate::remote::systemctl(r, &e.id, "stop");
        }
        let until = Instant::now() + limit;
        while running(&e.id) {
            if Instant::now() >= until {
                return Err(crate::i18n::Msg::new("servers.updateStillRunning", "The server's program didn't end, so the update didn't go in and nothing was changed. Stop the server, then press Update now.").en());
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        return Ok(());
    }
    let until = Instant::now() + limit;
    loop {
        let alive = process_alive(e);
        let held = if alive { None } else { crate::updateswap::in_use(&e.dir, changes) };
        if !alive && held.is_none() {
            return Ok(());
        }
        if Instant::now() >= until {
            return Err(match held {
                Some(file) => crate::i18n::Msg::new("servers.updateFileInUse", "{{file}} is in use by another program, so the update didn't go in and nothing was changed. Close what has it open (this server started some other way, or an antivirus scan), then press Update now.").arg("file", &file).en(),
                None => crate::i18n::Msg::new("servers.updateStillRunning", "The server's program didn't end, so the update didn't go in and nothing was changed. Stop the server, then press Update now.").en(),
            });
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Parity A (QA4-F F6): on a Mac, ending wine's launcher leaves the server itself (the
/// Windows-side hlds.exe) running on its port; it's ended by its Windows path, which is this
/// server's alone. True when nothing of it is left (always on other systems).
pub(crate) fn end_wine_side(e: &Entry) -> bool {
    #[cfg(target_os = "macos")]
    {
        if e.remote.is_none() {
            if let Some(win) = windows_path(&e.hlds()) {
                return crate::procmatch::end_wine_side(&win, Duration::from_secs(3));
            }
        }
        true
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = e;
        true
    }
}

/// One start at a time, so a double click (or the crash watcher racing a restart) can't
/// launch two copies; a restore (backup.rs) takes it too while it marks a server as busy.
pub(crate) static STARTING: Mutex<()> = Mutex::new(());

/// Servers on other machines being started, and how many starts of each are going (sync,
/// service and systemctl take a while over SSH, and local starts mustn't wait on them, so
/// STARTING isn't held for it). A restore checks this with STARTING held and refuses one
/// that's starting.
static REMOTE_STARTS: Mutex<Option<HashMap<String, u32>>> = Mutex::new(None);

/// Marks a server on another machine as starting until it's dropped (the end of start()).
struct RemoteStart(String);

impl RemoteStart {
    fn new(id: &str) -> RemoteStart {
        *REMOTE_STARTS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).entry(id.to_string()).or_insert(0) += 1;
        RemoteStart(id.to_string())
    }
}

impl Drop for RemoteStart {
    fn drop(&mut self) {
        if let Some(all) = REMOTE_STARTS.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            if let Some(n) = all.get_mut(&self.0) {
                *n -= 1;
                if *n == 0 {
                    all.remove(&self.0);
                }
            }
        }
    }
}

/// Whether a server on another machine is being started right now (call with STARTING held).
pub(crate) fn remote_starting(id: &str) -> bool {
    REMOTE_STARTS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|s| s.contains_key(id))
}

pub fn start(id: &str) -> Result<(), String> {
    start_as(id, false).inspect(|_| {
        crate::hostwatch::starting(id);
        want_radar(id);
    })
}

/// A server started: its map gets a radar if it has none (tools/autoradar.rs), in its folder here,
/// so the players joining download it from the next load (the map's .res lists it)
fn want_radar(id: &str) {
    if let (Some(e), Some(g)) = (get(id), game_for(id, || None)) {
        crate::tools::autoradar::want_in(&g, &e.map);
    }
}

/// start, by the updater once a server's updates are in (or put back)
pub(crate) fn start_after_update(id: &str) -> Result<(), String> {
    start_as(id, true).inspect(|_| {
        crate::hostwatch::starting(id);
        want_radar(id);
    })
}

fn start_as(id: &str, by_update: bool) -> Result<(), String> {
    // never while an update is swapped in: it's started when that's done
    let updating = || !by_update && crate::setup_api::wish(id, true);
    let wait = || crate::i18n::Msg::new("servers.updatesAreGoingStarts2", "Its updates are going in. It starts again by itself when they're in.").en();
    if updating() {
        return Err(wait());
    }
    let e = get(id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
    if crate::backup::restoring_server(id) {
        return Err(crate::backup::RESTORING_SERVER.into());
    }
    if !e.ready {
        return Err(crate::i18n::Msg::new("servers.serverIsntFinishedSetting", "This server isn't finished setting up.").en().into());
    }
    // an update that didn't finish is settled first: never started half updated
    if !by_update {
        crate::setup_api::settle(&e)?;
    }
    crate::setup_api::clear_stale_mark(&e);
    check_own_copies(&e)?;
    look_at_own_reunion(&e, true);
    // whoever runs Loner-Strike is Owner on their own server (their Steam account here, when
    // the game here goes through Steam; for a game started directly, the ID they claimed in game)
    migrate_local_secrets(&e);
    if let Some(r) = &e.remote {
        migrate_remote_secrets(r, &e.id, &e.game, true);
    }
    if let Some(g) = game_for(id, || None) {
        let own_copy = crate::navs::local_hl().is_some_and(|hl| !crate::steam::via_steam(&hl));
        let steam = if own_copy { None } else { crate::steam::own_steamid(None) };
        if let Some(steam) = steam {
            let _ = crate::admins::ensure_owner(&g, &steam, &crate::steam::persona_name().unwrap_or_default());
        }
        fold_claim(&g);
        retire_owner_passwords(&e);
    }
    // the Base Builder bases saved in Play, as they are now (savedbases.rs; one on another machine
    // gets them with its sync)
    if e.remote.is_none() {
        crate::savedbases::carry_quietly(&e);
    }
    // whether bots play on an empty server and whether it's listed (friends.cfg runs after every map)
    let bots_changed = write_bots_line(&e).unwrap_or(false);
    // the creatures of maps that aren't on it any more go (tools/creaturesrv.rs)
    let bots_changed = crate::tools::creaturesrv::prune(&e.dir.join(&e.game)).unwrap_or(false) || bots_changed;
    // (and their custom weapons' blocks: tools/weaponsend.rs)
    let bots_changed = crate::tools::weaponsend::prune(&e.dir.join(&e.game)).unwrap_or(false) || bots_changed;
    if e.ls_listed {
        // the list checks the server itself, so once it's had time to load a map
        let address = e.connect();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(45));
            if let Err(why) = crate::browser::register(&address) {
                crate::diagnostics::log_error("server list", &why);
            }
        });
    }
    // (systemd starts one copy at most, and a slow machine mustn't hold up local starts)
    if let Some(r) = &e.remote {
        // it may come up with other plugins: its console suggestions are asked for again
        crate::consolehints::forget(id);
        // checked with starts held, and marked as starting until systemctl has answered, so a
        // restore can't begin anywhere in between (it refuses a server that's starting)
        let _starting = {
            let _g = STARTING.lock().unwrap_or_else(|e| e.into_inner());
            if crate::backup::restoring_server(id) {
                return Err(crate::backup::RESTORING_SERVER.into());
            }
            RemoteStart::new(id)
        };
        // the Rules page's tables: the host's changes, kept in the copy here, back in their files
        // there (an update may have laid the shipped ones in), then up with the rest (STAB M2)
        let tables_changed = crate::modetables::before_start(&e.dir.join(&e.game));
        if bots_changed || tables_changed {
            let _ = sync(&e, false);
        }
        // start options saved while the machine couldn't be reached go there first; and a
        // unit an older Loner-Strike wrote (its sandbox) is written again, without asking
        if e.service_stale || !crate::remote::service_current(r, &e.id).unwrap_or(true) {
            write_service(&e)?;
        }
        // bot voices set up again after an app update (a new pack, ls-tts or model; in the background,
        // and the owner's live switch stays as it is whatever the new test says)
        crate::botvoice::linux::after_update(&e.id);
        // (voice commands too: a new ls-voice, ls-intent or unit since it was set up, SC-5)
        crate::voice::after_update(&e.id);
        // (the order model with AI Conversation alone, the same way)
        crate::voice::chatty_orders_after_update(&e.id);
        // (and its HLTV unit, the same way)
        if e.hltv.enabled && !crate::remote::hltv_current(r, &e.id).unwrap_or(true) {
            let _ = crate::hltv::remote_apply(&e, true);
        }
        // the fixed Ham Sandwich (the official one crashes on map changes): a server set
        // up before it existed gets it here, at a start
        if let Err(why) = crate::remote::ensure_ham(r, &e.id, &e.game) {
            crate::diagnostics::log_error("ham sandwich", &why);
        }
        // Half-Life's monster models as the players' games have them (hlmodels.rs)
        crate::hlmodels::copy_to_server(&e);
        clear_pending_restart(&e.id);
        return crate::remote::systemctl(r, &e.id, "start");
    }
    let _g = STARTING.lock().unwrap_or_else(|e| e.into_inner());
    // checked again now that a restore (or an update: run_update) can't begin in between
    if crate::backup::restoring_server(id) {
        return Err(crate::backup::RESTORING_SERVER.into());
    }
    if updating() {
        return Err(wait());
    }
    if with_runs(|r| r.procs.contains_key(id)) || left_running(&e) {
        return Ok(());
    }
    // one from before that doesn't answer (hung, or still shutting down) would hold the port
    end_leftover(&e);
    // the bots' newer navigation files from this computer's games
    crate::navs::copy_to_server(&e, None, true);
    // Half-Life's monster models as the players' games have them (hlmodels.rs)
    crate::hlmodels::copy_to_server(&e);
    // the fixed Ham Sandwich, if something put another one in since setup (hamguard.rs)
    crate::hamguard::before_start(&e.dir.join(&e.game), &format!("starting {}", e.name));
    crate::modetables::before_start(&e.dir.join(&e.game));
    // a server made before 1.0 has no panel_rcon.ini: the plugin reads it as the map loads,
    // so it's there before the start, never written later under a running server (QA4-F F5)
    ensure_panel_rcon(&e);
    // maps that crash the game while they load: in its hidden list, so the plugin never offers them
    if let Some(g) = game_for(&e.id, || None) {
        let hid = g.hide_broken();
        if !hid.is_empty() {
            eprintln!("{}: hid {} (crashes the game while it loads)", e.name, hid.join(", "));
        }
    }
    if let Some(other) = load().iter().find(|o| o.id != e.id && o.port == e.port && with_runs(|r| r.procs.contains_key(&o.id))) {
        return Err(format!("\"{}\" is using port {} already. Stop it first, or change this server's port.", other.name, e.port));
    }
    // another program on this computer (or a server the app doesn't know): Windows' hlds would
    // quietly take the next port, and the app couldn't reach it (procmatch.rs / sys.rs)
    // (a server just ended can take a moment to let go of its port)
    let free = || sys::udp_port_free(e.bind_ip().as_deref(), e.port);
    if !free() && !(0..10).any(|_| {
        std::thread::sleep(Duration::from_millis(300));
        free()
    }) {
        return Err(crate::i18n::Msg::new("servers.portUseAnotherProgram", "Port {{port}} is in use by another program on this computer. Close it, or change this server's port.").arg("port", &e.port).en());
    }
    let child = spawn(&e)?;
    with_runs(|r| {
        r.errors.remove(id);
        r.procs.insert(id.into(), Proc { child, started: Instant::now(), answered: Instant::now(), stopping: false });
    });
    clear_pending_restart(&e.id);
    crate::hltv::server_started(&e);
    crate::voice::server_started(&e);
    watch();
    Ok(())
}

/// Asks the server to quit (RCON), then ends it if it hasn't after a few seconds.
pub fn stop(id: &str) {
    // (being stopped for its update already: it stays stopped after)
    if crate::setup_api::wish(id, false) {
        return;
    }
    // (an update's start that didn't work yet isn't tried again)
    if let Some(e) = get(id).filter(|e| crate::updateswap::pending(&e.dir)) {
        let _ = crate::updateswap::want(&e.dir, false);
    }
    stop_now(id);
}

/// stop, by the updater
pub(crate) fn stop_now(id: &str) {
    let e = get(id);
    if let Some(e) = e.as_ref().filter(|e| e.remote.is_some()) {
        clear_pending_restart(&e.id);
        // HLTV's demo finished first (its service stops with the server's anyway)
        if e.hltv.enabled {
            crate::hltv::stop(e);
        }
        let _ = crate::remote::systemctl(e.remote.as_ref().unwrap(), &e.id, "stop");
        return;
    }
    // HLTV first, so its demo is finished properly; voice too
    if let Some(e) = &e {
        crate::hltv::stop(e);
        crate::voice::stop(e);
        clear_pending_restart(&e.id);
    }
    let child = with_runs(|r| {
        r.procs.get_mut(id).map(|p| p.stopping = true);
        r.procs.remove(id).map(|p| p.child)
    });
    let Some(mut child) = child else {
        // one left running from before: ask it to quit, and wait until it has (so a
        // restart right after doesn't find it still there and skip starting it)
        if let Some(e) = &e {
            if let Some(rcon) = e.rcon() {
                let _ = rcon.send("quit");
            }
            for _ in 0..30 {
                if !left_running(e) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            // (it stops answering before it has ended: left to end by itself first)
            for _ in 0..50 {
                if !left_alive(e) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            end_leftover(e);
        }
        return;
    };
    if let Some(rcon) = e.as_ref().and_then(|e| e.rcon()) {
        let _ = rcon.send("quit");
    }
    let mut ended = false;
    for _ in 0..50 {
        if matches!(child.try_wait(), Ok(Some(_))) {
            sys::untie(child.id());
            ended = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if !ended {
        sys::stop_child(child, Duration::from_secs(3));
    }
    // (a hung server: its launcher is gone, the server itself may not be)
    if let Some(e) = &e {
        end_wine_side(e);
    }
}

/// Stops every server this session started, all at once (each can take seconds).
/// Remove everything: stops and deletes every server on this computer (only folders it
/// made), and the servers folders' own working copies when they're left empty. Servers on
/// other machines aren't touched. What couldn't be deleted, for the summary.
pub fn remove_local_all() -> (Vec<String>, Vec<String>) {
    let (mut done, mut failed) = (Vec::new(), Vec::new());
    let guard = sync_guard();
    let mut roots = std::collections::BTreeSet::new();
    for e in load().into_iter().filter(|e| e.remote.is_none()) {
        stop_now(&e.id);
        if let Some(root) = e.dir.parent() {
            roots.insert(root.to_path_buf());
        }
        if made_here(&e) && e.dir.is_dir() {
            match std::fs::remove_dir_all(&e.dir) {
                Ok(()) => done.push(e.name.clone()),
                Err(err) => failed.push(format!("{} ({err})", e.dir.display())),
            }
        } else {
            done.push(e.name.clone());
        }
    }
    drop(guard);
    // the servers folders: their shared download and the bots' map learner, then the
    // folders themselves if nothing else is in them
    for root in roots {
        for sub in [".base", ".nav-learner"] {
            let d = root.join(sub);
            if d.is_dir() {
                if let Err(err) = std::fs::remove_dir_all(&d) {
                    failed.push(format!("{} ({err})", d.display()));
                }
            }
        }
        let _ = std::fs::remove_dir(&root);
        if let Some(parent) = root.parent().filter(|p| p.file_name().is_some_and(|n| n == "Loner-Strike")) {
            let _ = std::fs::remove_dir(parent);
        }
    }
    (done, failed)
}

/// Whether two versions of a server differ only in this app's own switches.
fn same_but_app_switches(a: &Entry, b: &Entry) -> bool {
    let strip = |e: &Entry| {
        let mut v = serde_json::to_value(e).unwrap_or_default();
        if let Some(o) = v.as_object_mut() {
            for k in ["keep_running", "notify_joins", "notify_helpers", "auto_update"] {
                o.remove(k);
            }
        }
        v
    };
    strip(a) == strip(b)
}

/// Whether a server's joins show as notifications.
pub(crate) fn notifies_joins(e: &Entry) -> bool {
    e.notify_joins.unwrap_or_else(|| !crate::app_api::load_settings().mute_joins)
}

/// Whether what helpers do on a server shows as notifications.
pub(crate) fn notifies_helpers(e: &Entry) -> bool {
    e.notify_helpers.unwrap_or_else(|| !crate::app_api::load_settings().mute_helpers)
}

/// Whether a server on this computer keeps running after the app closes.
pub(crate) fn keeps_running(e: &Entry) -> bool {
    e.keep_running.unwrap_or_else(|| crate::app_api::load_settings().keep_servers)
}

/// The app is closing: servers on this computer stop, except the ones set to keep running.
pub fn stop_on_exit() {
    let ids: Vec<String> = with_runs(|r| r.procs.keys().cloned().collect());
    let threads: Vec<_> = ids.into_iter().filter(|id| !get(id).is_some_and(|e| keeps_running(&e))).map(|id| std::thread::spawn(move || stop_now(&id))).collect();
    for t in threads {
        let _ = t.join();
    }
}


/// Switches a server that's just been started to `mode` once it answers (a server starts in
/// the mode it was last in; the plugin reloads the map for a new one). Gives up after a few
/// minutes: a server that never came up has its own message.
fn start_in_mode(id: &str, mode: &str) {
    let (id, mode) = (id.to_string(), mode.to_string());
    std::thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(240);
        while Instant::now() < until {
            std::thread::sleep(Duration::from_secs(3));
            let Some(g) = game_for(&id, || None) else { continue };
            let st = g.state();
            if st["online"] != json!(true) {
                continue;
            }
            if st["state"]["mode"].as_str() != Some(mode.as_str()) {
                if let Err(e) = g.command("gm_mode", &[mode.clone()]) {
                    eprintln!("server {id}: couldn't switch to {mode} after starting: {e:?}");
                }
            }
            // started in a mode the host picked: its rotation's maps the server lacks come from
            // your game (mapcopy::after_rotation_choice; a server on this computer only)
            crate::mapcopy::note_mode(&id, &mode);
            let _ = crate::mapcopy::mode_turned_on(&g, &mode);
            return;
        }
    });
}

/// A server that froze (still running, no longer answering) for this long is ended, and
/// the crash watcher starts it again. Any answer counts; a map change takes far less.
const FROZEN_AFTER: Duration = Duration::from_secs(90);
/// Not checked this soon after it starts (loading the first map)
const FROZEN_GRACE: Duration = Duration::from_secs(120);

/// Ends servers that stopped answering (on their own thread: a query can take a moment).
fn watch_frozen() {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_secs(15));
        let due: Vec<String> = with_runs(|r| r.procs.iter().filter(|(_, p)| !p.stopping && p.started.elapsed() > FROZEN_GRACE).map(|(id, _)| id.clone()).collect());
        for id in due {
            let mut ended = false;
            let Some(e) = get(&id) else { continue };
            // the server-info query, else RCON: a server started with -nomaster (not on the
            // public list) may never answer the query while it plays on fine
            let answers = crate::browser::info(&format!("{}:{}", e.local_host(), e.port)).is_some() || e.rcon().is_some_and(|r| r.send("gm_status").is_ok());
            with_runs(|r| {
                let Some(p) = r.procs.get_mut(&id) else { return };
                if answers {
                    p.answered = Instant::now();
                } else if p.answered.elapsed() > FROZEN_AFTER && p.started.elapsed() > FROZEN_GRACE {
                    eprintln!("server {id} hasn't answered for {} s: ending it so it starts again", FROZEN_AFTER.as_secs());
                    let _ = p.child.kill();
                    // (the crash watcher sees it end and starts it again)
                    p.answered = Instant::now();
                    ended = true;
                }
            });
            // Parity A (QA4-F F6): the server itself too, not only wine's launcher
            if ended {
                end_wine_side(&e);
            }
        }
    });
}

/// Restarts servers that crash (up to MAX_RESTARTS times in CRASH_WINDOW).
fn watch() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        watch_frozen();
        std::thread::spawn(|| loop {
            std::thread::sleep(Duration::from_secs(3));
            let died: Vec<String> = with_runs(|r| {
                let mut out = Vec::new();
                for (id, p) in r.procs.iter_mut() {
                    if !p.stopping && matches!(p.child.try_wait(), Ok(Some(_))) {
                        out.push(id.clone());
                    }
                }
                for id in &out {
                    if let Some(p) = r.procs.remove(id) {
                        sys::untie(p.child.id());
                    }
                }
                out
            });
            for id in died {
                let recent = with_runs(|r| {
                    let list = r.crashes.entry(id.clone()).or_default();
                    list.retain(|t| t.elapsed() < CRASH_WINDOW);
                    list.push(Instant::now());
                    list.len()
                });
                let restarted = if recent > MAX_RESTARTS {
                    with_runs(|r| r.errors.insert(id.clone(), "The server keeps crashing, so it was left off. Check its console. If it started after a mod or plugin change, remove that, or use Repair in the Mods tab.".into()));
                    false
                } else if let Err(e) = start(&id) {
                    // a restore stopped it on purpose: nothing to report on its card
                    if e != crate::backup::RESTORING_SERVER {
                        with_runs(|r| r.errors.insert(id.clone(), e));
                    }
                    false
                } else {
                    true
                };
                // (left off: its voice goes with it now, not a minute or two later by itself)
                if !restarted {
                    if let Some(e) = get(&id) {
                        crate::voice::stop(&e);
                    }
                }
            }
        });
    });
}

/// The last lines of the server's console (qconsole.log, from -condebug).
fn console(e: &Entry) -> Vec<String> {
    if let Some(r) = &e.remote {
        return without_polls(crate::remote::console(r, &e.id, &e.game), "127.0.0.1", &|n| crate::consolehints::is_setting(&e.id, n)).iter().map(|l| hide_passwords(l)).collect();
    }
    let mut lines = Vec::new();
    for p in [e.dir.join("qconsole.log"), e.dir.join(&e.game).join("qconsole.log"), e.dir.join("loner-strike-server.log")] {
        let Ok(mut f) = std::fs::File::open(&p) else { continue };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let _ = f.seek(SeekFrom::Start(len.saturating_sub(48 * 1024)));
        let mut buf = Vec::new();
        let _ = f.read_to_end(&mut buf);
        lines = crate::rcon::latin1(&buf).lines().map(String::from).collect();
        if !lines.is_empty() {
            break;
        }
    }
    let mut lines = without_polls(lines, &e.local_host(), &|n| crate::consolehints::is_setting(&e.id, n));
    let skip = lines.len().saturating_sub(300);
    lines.split_off(skip).into_iter().map(|l| hide_passwords(&l)).collect()
}

// (shared with ls-control, the shared control service on a Linux server)
use crate::control::common::{hide_passwords, without_polls};

pub(crate) fn view(e: &Entry) -> Value {
    // sounds wait for a map change: looked at only while something's waiting
    let pending = if e.pending_restart.sounds {
        check_sounds_pending(e);
        get(&e.id).map(|x| x.pending_restart).unwrap_or_else(|| e.pending_restart.clone())
    } else {
        e.pending_restart.clone()
    };
    let installed = setup::record::component_ids_cached(&e.dir.join(&e.game));
    let loner = installed.iter().any(|c| c == "core");
    let (state, uptime, error) = if e.remote.is_some() && e.ready {
        let (on, secs) = remote_state(e);
        // never had an answer yet (the connection busy with an upload, say): not known
        // to be stopped either
        let asked = SEEN.lock().unwrap().as_ref().is_some_and(|m| m.contains_key(&e.id)) || unreachable(&e.id).is_some();
        (if on { "running" } else if asked { "stopped" } else { "checking" }, secs, None)
    } else {
        with_runs(|r| match r.procs.get(&e.id) {
            Some(p) => ("running", p.started.elapsed().as_secs(), None),
            None => (if r.errors.contains_key(&e.id) { "crashed" } else { "stopped" }, 0, r.errors.get(&e.id).cloned()),
        })
    };
    // still up from before the app last closed
    let (state, error) = if state == "stopped" && e.remote.is_none() && left_running(e) { ("running", None) } else { (state, error) };
    // not ready: setting up while a server setup job runs; otherwise it stopped part way
    // (an error, or the app closed during it) and can only be deleted
    let (state, error) = if e.ready {
        (state, error)
    } else {
        let job = setup::current();
        // (a job that doesn't say which server it's for counts for any)
        let ours = job.kind == "server" && job.server.as_ref().is_none_or(|id| *id == e.id);
        if ours && job.state == "running" {
            ("setting-up", None)
        } else {
            let why = ours.then_some(job.error).flatten();
            let again = "Setting it up didn't finish. Try again carries on from where it stopped.";
            ("failed", Some(why.map(|w| format!("Setting it up stopped: {w}")).unwrap_or_else(|| again.into())))
        }
    };
    let mut v = json!({"id": e.id, "name": e.name, "game": e.game, "port": e.port, "visibility": e.visibility, "map": e.map,
           "maxplayers": e.maxplayers, "ready": e.ready, "state": state, "uptime": uptime, "error": error,
           "imported": e.imported, "loner": loner, "dir": e.dir,
           "host": e.remote.as_ref().map(|r| r.host.clone()), "address": e.address(),
           "public_address": e.public_address, "connect": e.connect(), "pending_restart": pending.view(),
           // a server on this computer whose LAN address can't be told: the page says so instead of an address
           "lan_unknown": e.remote.is_none() && e.public_address.is_none() && e.lan_address().is_none(),
           "listen_ip": e.listen_ip, "extra_args": e.extra_args, "tick_rate": e.tick_rate.unwrap_or(300), "password": join_password(e),
           "bots_when_empty": bots_when_empty(e), "bots_when_empty_set": e.bots_when_empty.is_some(), "keep_running": e.remote.is_none() && keeps_running(e), "extra_folders": e.extra_folders, "suggested_folders": e.suggested_folders, "notify_joins": notifies_joins(e), "notify_helpers": notifies_helpers(e), "ls_listed": e.ls_listed,
           "unreachable": e.remote.as_ref().and_then(|_| unreachable(&e.id)),
           // on another machine the daily restart is done by the app: only while it's open
           "restart_needs_app": e.remote.is_some() && e.restart.as_ref().is_some_and(|r| r.on),
           "service_stale": e.service_stale,
           // live bot voice lines paused by the game while it's busy (the frame time), as last asked
           "bot_voice_paused": e.remote.as_ref().filter(|_| e.botvoice.live).and_then(|_| crate::botvoice::linux::paused(&e.id)),
           "auto_update": e.auto_update != Some(false),
           "own_copies": e.own_copies, "owner_claim": claim_view(e), "own_reunion": own_reunion_view(e),
           "installed": installed});
    // (beside the rest: json! itself is at the compiler's limit of fields)
    v["service_problem"] = json!(e.service_problem);
    v["blocked_links"] = json!(e.blocked_links);
    v
}

// ---- which game the panel controls -----------------------------------------------------

static GAMES: Mutex<Option<HashMap<String, Arc<Game>>>> = Mutex::new(None);

/// The Game for "local" (the player's own game) or a server id. Kept, so switching
/// back and forth keeps caches and running installs.
pub fn game_for(target: &str, local: impl FnOnce() -> Option<Game>) -> Option<Arc<Game>> {
    let mut games = GAMES.lock().unwrap();
    let games = games.get_or_insert_with(HashMap::new);
    if let Some(g) = games.get(target) {
        // its password file written after this was kept (the first start of a server made in
        // this session, a restore): the file's password from now on, never a made-up one (B1)
        let Some(now) = g.with_current_password() else { return Some(g.clone()) };
        let now = Arc::new(now);
        games.insert(target.into(), now.clone());
        return Some(now);
    }
    let g = if target == "local" {
        local()?
    } else {
        let e = get(target).filter(|e| e.ready)?;
        let mut g = Game::on_port(&e.dir, &e.game, e.port, true);
        if let Some(r) = &e.remote {
            if let Some(rc) = e.rcon() {
                g.rcon = Arc::new(rc);
            }
            // remote paths are relative to the user's home (sftp starts there)
            g.remote = Some((r.clone(), format!("{}/{}", crate::remote::server_dir(&e.id), e.game)));
        } else if e.bind_ip().is_some() {
            // a server bound to one address doesn't answer on 127.0.0.1
            if let Some(rc) = e.rcon() {
                g.rcon = Arc::new(rc);
            }
        }
        g
    };
    let g = Arc::new(g);
    games.insert(target.into(), g.clone());
    Some(g)
}

/// Switches the panel to the player's own CS 1.6 or Condition Zero, live.
pub fn use_local(st: &Shared, hl: &str, game: &str) {
    crate::app_api::set_local_game(hl, game);
    forget("local");
    let s = crate::app_api::load_settings();
    st.set_game(game_for("local", || crate::app_api::pick_game(&s)));
}

/// The player's own game when the app has none (it started with no game found): picked now from
/// what's found, so a game folder chosen on "No game found", or a game installed since and found
/// by Look again, counts at once rather than after a restart (B3 on the c12 Linux build). And a
/// game whose folder was taken off the list and isn't found any more is let go (another one
/// found is picked). True when the game changed.
pub fn refresh_local(st: &Shared) -> bool {
    refresh_local_with(st, &crate::steam::find_installs(), || crate::app_api::pick_game(&crate::app_api::load_settings()))
}

/// refresh_local with the games found, and how the app's game is picked
fn refresh_local_with(st: &Shared, installs: &[Install], pick: impl FnOnce() -> Option<Game>) -> bool {
    let had = st.local_game();
    if had.as_ref().is_some_and(|g| installs.iter().any(|i| crate::steam::same_dir(&i.hl, &g.hl) && i.games.contains(&g.name))) {
        return false;
    }
    if had.is_none() && installs.is_empty() {
        return false;
    }
    forget("local");
    let g = game_for("local", pick);
    let changed = had.is_some() || g.is_some();
    st.set_game(g);
    changed
}

pub(crate) fn forget(target: &str) {
    if let Some(g) = GAMES.lock().unwrap().as_mut() {
        g.remove(target);
    }
}

// ---- API -----------------------------------------------------------------------------

fn forbidden() -> (StatusCode, Json<Value>) {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

fn answer(r: Result<Value, String>) -> (StatusCode, Json<Value>) {
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

/// The player's own game install (servers are made from it and joined with it).
pub(crate) fn client(st: &Shared) -> Option<Install> {
    let local = st.local_game()?;
    crate::steam::find_installs().into_iter().find(|i| i.hl == local.hl)
}

async fn api_list(State(st): State<Shared>, on: Option<axum::Extension<crate::server::OnComputer>>) -> Json<Value> {
    // servers friends shared with you are this computer's app's (a phone can't reach them)
    let with_shared = on.is_some();
    let res = crate::setup_api::resources_for(&st).ok();
    // view() can ask a server left running over RCON: not on the async workers
    let v = tokio::task::spawn_blocking(move || {
        let mut list: Vec<Value> = load()
            .iter()
            .map(|e| {
                let mut v = view(e);
                // Loner-Strike's parts older than this app's, and whether they're being put in
                let outdated = res.as_ref().map(|r| crate::setup_api::server_outdated(r, e)).unwrap_or_default();
                v["outdated"] = json!(outdated);
                let updating = crate::setup_api::updating(&e.id);
                v["updating"] = json!(updating.is_some());
                // (started again when its updates are in: it was running)
                v["restarts_after"] = json!(updating == Some(true));
                v["update_queued"] = json!(crate::setup_api::queued(&e.id));
                let (phase, job) = crate::setup_api::update_phase(&e.id).unzip();
                v["update_phase"] = json!(phase);
                v["update_job"] = json!(job.filter(|j| !j.is_empty()));
                // (failed too often: tried again only with Update now)
                // (why its last try didn't work)
                v["update_error"] = json!(crate::setup_api::update_error(&e.id).map(|why| json!({"error": why})));
                // (its machine is owed its last good version: the server's page offers the ways out)
                // (not while an update is going in: its machine part is noted as owed first, before
                // the files go over, so it would read as failed while they're still being unpacked)
                let owed = updating.is_none() && crate::setup_api::owes(&e);
                v["send_back_owed"] = json!(owed);
                if owed {
                    v["send_back_why"] = json!(crate::setup_api::owed_why(&e));
                    v["reinstalling"] = json!(crate::setup_api::reinstalling(&e.id));
                }
                v["auto_update_stopped"] = json!(crate::setup_api::auto_update_stopped(e));
                // on another machine, its bot brain update not in yet: uploads but settings wait
                // for it (held_back)
                v["uploads_held"] = json!(e.remote.is_some() && e.ready && engine_update_pending(e));
                v
            })
            .collect();
        // servers friends shared with you, after your own
        if with_shared {
            list.extend(crate::control::client::list());
        }
        json!({"servers": list, "steamcmd": steamcmd_exe().is_file()})
    })
    .await
    .unwrap_or_else(|_| json!({"servers": [], "steamcmd": false}));
    Json(v)
}

#[derive(Deserialize)]
struct Select {
    id: String,
}

async fn api_select(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<Select>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    // "local:cstrike" / "local:czero": the player's own game
    if let Some(game) = req.id.strip_prefix("local:") {
        let game = game.to_string();
        let st2 = st.clone();
        let ok = tokio::task::spawn_blocking(move || {
            let installs = crate::steam::find_installs();
            let cur = st2.game().filter(|g| !g.dedicated).map(|g| g.hl.clone());
            let pick = installs
                .iter()
                .filter(|i| i.games.contains(&game))
                .max_by_key(|i| Some(&i.hl) == cur.as_ref())
                .map(|i| i.hl.to_string_lossy().to_string());
            pick.map(|hl| use_local(&st2, &hl, &game)).is_some()
        })
        .await
        .unwrap_or(false);
        return answer(if ok { Ok(json!({"ok": true})) } else { Err(crate::i18n::Msg::new("servers.gameIsntInstalled", "That game isn't installed.").en().into()) });
    }
    answer(Err(crate::i18n::Msg::new("servers.pickCS16", "Pick CS 1.6 or Condition Zero.").en().into()))
}

async fn api_create_remote(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<NewRemote>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let res = crate::setup_api::resources_for(&st);
    let st2 = st.clone();
    let r = tokio::task::spawn_blocking(move || {
        let client = client(&st2).ok_or_else(|| crate::i18n::Msg::new("servers.setUpGameComputer", "Set up the game on this computer first: the server's plugins are built with it.").en())?;
        create_remote(req, client, res?).map(|(id, job)| json!({"ok": true, "id": id, "job": job}))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

/// The app window only: a first look at a machine (its fingerprint to confirm, and
/// whether it can run the server) before setting it up.
async fn api_probe_remote(headers: HeaderMap, Json(req): Json<NewRemote>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || {
        let info = remote_of(&req)?;
        let (fingerprint, known, arch) = crate::remote::probe(&info)?;
        // the ports the app's servers already use on this machine, and the first free one
        let mut me = info.clone();
        me.host_key = Some(fingerprint.clone());
        let all = load();
        let used: Vec<Value> = machine_ports(&me, &all, "").into_iter().map(|(p, by, hltv)| json!({"port": p, "by": by, "hltv": hltv})).collect();
        Ok(json!({"ok": true, "fingerprint": fingerprint, "known": known, "arch": arch, "x86": arch == "x86_64",
                  "port": suggest_remote_port(&me, &all, ""), "used": used}))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

/// The Linux machines the app's servers are on (one each, however it's saved), for New
/// server's "Use a machine you already have": how to reach it and what runs there.
pub(crate) fn machines(all: &[Entry]) -> Vec<Value> {
    let mut out: Vec<(crate::remote::RemoteInfo, Vec<Value>)> = Vec::new();
    for e in all.iter().filter(|e| !e.imported) {
        let Some(r) = &e.remote else { continue };
        let server = json!({"name": e.name, "port": e.port});
        match out.iter_mut().find(|(m, _)| crate::remote::same_machine(m, r)) {
            Some((_, list)) => list.push(server),
            None => out.push((r.clone(), vec![server])),
        }
    }
    out.into_iter()
        .map(|(r, servers)| json!({"host": r.host, "user": r.user, "key": r.key, "ssh_port": r.ssh_port, "servers": servers}))
        .collect()
}

async fn api_machines(headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>) -> (StatusCode, Json<Value>) {
    // (key paths on this computer: the computer's own window only)
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    answer(Ok(json!({"machines": machines(&load())})))
}

/// The app window only: a file picker for the SSH key.
async fn api_pick_key(State(st): State<Shared>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return answer(Err(crate::i18n::Msg::new("backup.notAvailable", "Not available.").en().into())) };
    let r = tokio::task::spawn_blocking(move || {
        let start = dirs::home_dir().map(|h| h.join(".ssh")).filter(|p| p.is_dir());
        let mut d = app.dialog().file().set_title("Pick the SSH key you log in to the server with (the file without .pub)");
        if let Some(s) = start {
            d = d.set_directory(s);
        }
        match d.blocking_pick_file().and_then(|p| p.into_path().ok()) {
            Some(p) if p.extension().map(|e| e == "pub").unwrap_or(false) => Err(crate::i18n::Msg::new("servers.thatsPublicHalfPub", "That's the public half (.pub). Pick the file with the same name without .pub.").en()),
            Some(p) => Ok(json!({"ok": true, "path": p})),
            None => Ok(json!({"cancelled": true})),
        }
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

async fn api_create(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<NewServer>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    let res = crate::setup_api::resources_for(&st);
    let st2 = st.clone();
    let r = tokio::task::spawn_blocking(move || {
        let client = client(&st2).ok_or_else(|| crate::i18n::Msg::new("servers.setUpGameFirst", "Set up the game first: servers are made from it.").en())?;
        create(req, client, res?).map(|(id, job)| json!({"ok": true, "id": id, "job": job}))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

#[derive(Deserialize, Default)]
struct Change {
    name: Option<String>,
    visibility: Option<String>,
    map: Option<String>,
    maxplayers: Option<u32>,
    port: Option<u16>,
    /// the join password ("" for none)
    password: Option<String>,
    listen_ip: Option<String>,
    extra_args: Option<String>,
    /// the server's tick rate (sys_ticrate): one of TICK_RATES
    tick_rate: Option<u32>,
    /// bots keep playing with nobody on
    bots_when_empty: Option<bool>,
    /// on this computer: keep running after the app closes
    keep_running: Option<bool>,
    notify_joins: Option<bool>,
    notify_helpers: Option<bool>,
    /// updates put in by themselves once nobody is playing
    auto_update: Option<bool>,
    /// a domain name shown in place of the IP ("" clears it)
    public_address: Option<String>,
    /// on the Loner-Strike server list
    ls_listed: Option<bool>,
    /// "Allow players with their own copy of the game" (Reunion)
    own_copies: Option<bool>,
    /// a Linux server: other folders on its machine its game may read (maps kept elsewhere)
    extra_folders: Option<Vec<String>>,
    /// the folders found linked from its folder, put aside without allowing them
    dismiss_suggested: Option<bool>,
    /// the note about links its game can't follow any more put aside (2.0 review R-016)
    dismiss_blocked: Option<bool>,
}

/// The folders a Linux server's game may read besides its own, as the owner gives them: whole plain
/// paths (letters, digits, - _ . /), at most 8, never / or a system folder whole, never the home
/// folder or anything in loner-strike or .ssh. The machine's fence checks them again where they are.
pub(crate) fn extra_folders_ok(list: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    // (an empty line is nothing; "/" (all of it) is refused, not taken for nothing)
    for p in list.iter().map(|p| p.trim()).filter(|p| !p.is_empty()).map(|p| if p.chars().all(|c| c == '/') { "/".to_string() } else { p.trim_end_matches('/').to_string() }) {
        let plain = p.starts_with('/') && p.len() <= 200 && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c)) && !p.split('/').skip(1).any(|c| c.is_empty() || c == "." || c == "..");
        let parts: Vec<&str> = p.split('/').skip(1).collect();
        let system = matches!(parts.first().copied(), Some("etc" | "boot" | "root" | "var" | "usr" | "bin" | "sbin" | "lib" | "lib32" | "lib64")) && parts.len() < 3;
        // (where anyone, the game too, can make things: never at any depth)
        let runtime = matches!(parts.first().copied(), Some("proc" | "sys" | "dev" | "run" | "tmp")) || parts.starts_with(&["var", "tmp"]);
        // (nothing in a home folder: the machine refuses it there too)
        let home_like = matches!(parts.first().copied(), Some("home" | "root"));
        let ours = parts.iter().any(|c| *c == "loner-strike" || *c == ".ssh");
        if !plain || parts.len() < 2 || system || runtime || home_like || ours {
            return Err(crate::i18n::Msg::new("servers.extraFolderNotOk", "{{path}} can't be a folder the game reads: give the whole path of a folder you made for it outside the home folder, like /mnt/maps (not a system folder, a home folder or Loner-Strike's own).").arg("path", &p).en());
        }
        if !out.contains(&p) {
            out.push(p);
        }
    }
    if out.len() > 8 {
        return Err(crate::i18n::Msg::new("servers.extraFoldersTooMany", "At most 8 folders.").en());
    }
    Ok(out)
}

/// What makes a folder unsafe for a game to read, on its machine, where it really is (links followed):
/// /, the home folder, any server's folder, SteamCMD's, Steam's client folder, or a folder inside or
/// above any of those. A python program (python3 -I -S): argv folders, prints LS-FOLDERS <json>:
/// [[given, real, why or ""]]. Also lsjail's own rule for --ro-owner (remote.rs), at start.
const FOLDER_CHECK_PY: &str = r#"import json, os, sys
home = os.path.realpath(os.path.expanduser("~"))
# (the servers first: one under the home folder is said as a server's)
bad = []
top = os.path.join(home, "loner-strike", "servers")
try:
    for n in os.listdir(top):
        bad.append((os.path.realpath(os.path.join(top, n)), "server"))
except OSError:
    pass
bad.append((os.path.realpath(top), "server"))
for d in ("loner-strike/steamcmd", "loner-strike/steam", ".steam/sdk32"):
    bad.append((os.path.realpath(os.path.join(home, d)), "unsafe"))
bad += [("/", "unsafe"), (home, "unsafe")]
def why(real, given):
    # (a link as its last part: what it leads to can change; nor where anyone can make things)
    if real != os.path.join(os.path.realpath(os.path.dirname(os.path.abspath(given))), os.path.basename(os.path.abspath(given))):
        return "link"
    if any(real == t or real.startswith(t + "/") for t in ("/proc", "/sys", "/dev", "/run", "/tmp", "/var/tmp")):
        return "unsafe"
    for b, kind in bad:
        if b == "/":
            if real == "/":
                return kind
            continue
        if real == b or real.startswith(b + "/") or b.startswith(real.rstrip("/") + "/"):
            return kind
    return ""
out = []
for p in sys.argv[1:]:
    try:
        real = os.path.realpath(p)
        os.stat(real)
    except OSError:
        out.append([p, "", "missing"])
        continue
    out.append([p, real, why(real, p)])
print("LS-FOLDERS " + json.dumps(out))"#;

/// The owner's other folders checked on the server's machine (FOLDER_CHECK_PY): Err with the first
/// unsafe one, said plainly
fn folders_ok_on_machine(e: &Entry, list: &[String]) -> Result<(), String> {
    for (p, real, why) in folder_verdicts(e, list)? {
        match why.as_str() {
            "" => {}
            "missing" => return Err(crate::i18n::Msg::new("servers.extraFolderMissing", "{{path}} isn't on the server's machine.").arg("path", &p).en()),
            "link" => return Err(crate::i18n::Msg::new("servers.extraFolderLink", "{{path}} is a link (to {{real}}): give the folder itself.").arg("path", &p).arg("real", &real).en()),
            "server" => return Err(crate::i18n::Msg::new("servers.extraFolderServer", "{{path}} is (or leads into) a server's own folder ({{real}}), so no game may read it.").arg("path", &p).arg("real", &real).en()),
            _ => return Err(crate::i18n::Msg::new("servers.extraFolderUnsafe", "{{path}} is (or leads into or above) the home folder, SteamCMD's or the root ({{real}}), so no game may read it.").arg("path", &p).arg("real", &real).en()),
        }
    }
    Ok(())
}

/// FOLDER_CHECK_PY's answer for each folder, on the server's machine: (given, real, why or "")
fn folder_verdicts(e: &Entry, list: &[String]) -> Result<Vec<(String, String, String)>, String> {
    let Some(r) = e.remote.as_ref() else { return Ok(list.iter().map(|p| (p.clone(), p.clone(), String::new())).collect()) };
    if list.is_empty() {
        return Ok(vec![]);
    }
    let args: String = list.iter().map(|p| format!(" {}", crate::remote::shell_quote(p))).collect();
    let (_, out) = crate::remote::exec_in_for(r, &e.id, &format!("/usr/bin/python3 -I -S -c {}{args}", crate::remote::shell_quote(FOLDER_CHECK_PY)))?;
    out.lines().find_map(|l| l.strip_prefix("LS-FOLDERS ")).and_then(|j| serde_json::from_str(j).ok()).ok_or_else(|| crate::i18n::Msg::new("servers.extraFoldersNotChecked", "Couldn't check those folders on the server's machine, so nothing was changed. Try again.").en())
}

/// Once, at a Linux server's next sync or when its service from before 2.0's fence is first written
/// again (2.0): links in its folder to anything elsewhere, which the fence no longer follows. Those
/// to a folder that may be allowed (for a file, the folder it's in) are offered in its settings as
/// suggested folders, never allowed by themselves (the game could have made them); the rest (into
/// the home folder, a system folder, another server's...) are said there as links the game can't
/// follow any more, so a map that no longer opens has a reason (2.0 review R-016).
fn move_owner_links(e: &Entry) {
    if e.extra_folders_checked {
        return;
    }
    let Some((offered, blocked)) = suggested_links(e) else { return };
    let _ = edit(|l| {
        l.iter_mut().filter(|x| x.id == e.id).for_each(|x| {
            x.suggested_folders = offered.clone();
            x.blocked_links = blocked.clone();
            x.extra_folders_checked = true;
        })
    });
}

/// The most links a look reports of each kind; past it, one line says how many more there are
const LINKS_SAID: usize = 20;

/// Every link in a Linux server's folder that leads out of it (a python program, python3 -I -S:
/// argv the folder; prints LS-LINKS <json>: [[link from the folder, where it really leads, whether
/// that's a folder]]). A link that leads nowhere is left out (it never worked).
const LINKS_PY: &str = r#"import json, os, sys
top = os.path.realpath(sys.argv[1])
found = []
def walk(d, n):
    if n > 8 or len(found) >= 500:
        return
    try:
        entries = list(os.scandir(d))
    except OSError:
        return
    for e in entries:
        try:
            if e.is_symlink():
                real = os.path.realpath(e.path)
                if (real + "/").startswith(top + "/") or not os.path.exists(real):
                    continue
                found.append([os.path.relpath(e.path, sys.argv[1]), real, os.path.isdir(real)])
            elif e.is_dir(follow_symlinks=False):
                walk(e.path, n + 1)
        except OSError:
            pass
walk(sys.argv[1], 0)
print("LS-LINKS " + json.dumps(found))"#;

/// The links out of a Linux server's folder (LINKS_PY), sorted: (folders that may be offered, "link ->
/// where it leads" for the rest). None when the machine couldn't be asked.
fn suggested_links(e: &Entry) -> Option<(Vec<String>, Vec<String>)> {
    let r = e.remote.as_ref()?;
    let cmd = format!("/usr/bin/python3 -I -S -c {} \"$HOME\"/{}", crate::remote::shell_quote(LINKS_PY), crate::remote::shell_quote(&crate::remote::server_dir(&e.id)));
    let Ok((0, out)) = crate::remote::exec_in_for(r, &e.id, &cmd) else { return None };
    let found = out.lines().find_map(|l| l.strip_prefix("LS-LINKS ")).and_then(|j| serde_json::from_str::<Vec<(String, String, bool)>>(j).ok())?;
    let mut candidates: Vec<String> = found.iter().map(|(_, real, dir)| link_folder(real, *dir)).filter(|f| extra_folders_ok(std::slice::from_ref(f)).is_ok()).collect();
    candidates.sort();
    candidates.dedup();
    // (each one judged where it really is, on the machine, all in one go)
    let safe: Vec<String> = folder_verdicts(e, &candidates).ok()?.into_iter().filter(|(_, _, why)| why.is_empty()).map(|(p, _, _)| p).collect();
    Some(sort_links(&found, &safe, &e.extra_folders))
}

/// The folder a link's game would read: a file's link, the folder it's in
fn link_folder(real: &str, dir: bool) -> String {
    if dir {
        return real.to_string();
    }
    real.rsplit_once('/').map(|(d, _)| if d.is_empty() { "/" } else { d }).unwrap_or(real).to_string()
}

/// The links found (link, where it leads, a folder?) sorted by the folders that may be allowed
/// (`safe`): (those folders, offered once each and not already `allowed`; "link -> where" for the
/// rest, the first LINKS_SAID and a line for more)
fn sort_links(found: &[(String, String, bool)], safe: &[String], allowed: &[String]) -> (Vec<String>, Vec<String>) {
    let (mut offered, mut blocked) = (Vec::new(), Vec::new());
    for (link, real, dir) in found {
        let f = link_folder(real, *dir);
        if safe.contains(&f) {
            if !allowed.contains(&f) && !offered.contains(&f) {
                offered.push(f);
            }
        } else {
            blocked.push(format!("{link} -> {real}"));
        }
    }
    // (offered ones are buttons, each a folder: no line for more)
    offered.truncate(LINKS_SAID);
    (offered, said_up_to(blocked))
}

/// The first LINKS_SAID of a list, and a line for how many more there are
fn said_up_to(mut list: Vec<String>) -> Vec<String> {
    if list.len() > LINKS_SAID {
        let more = list.len() - LINKS_SAID;
        list.truncate(LINKS_SAID);
        list.push(crate::i18n::Msg::new("servers.andMoreLinks", "and {{count}} more").arg("count", more).en());
    }
    list
}

/// What only the owner at the computer changes (the app window, or an AI agent of theirs there, which
/// asks first): which folders on the machine a server's game may read, and the offered ones put aside.
/// Never from the phone, a co-host helping run the server, or anything else.
fn owner_here_only(req: &mut Change, on_computer: bool, helper: bool) {
    if !on_computer || helper {
        req.extra_folders = None;
        req.dismiss_suggested = None;
        req.dismiss_blocked = None;
    }
}

/// What the owner's phone doesn't change (its link travels over plain Wi-Fi): the extra
/// start options, which can run anything on the machine. The rest of the request goes on.
fn phone_change(req: &mut Change) {
    req.extra_args = None;
    // (nor which folders the game may read)
    req.extra_folders = None;
    req.dismiss_suggested = None;
    req.dismiss_blocked = None;
}

async fn api_change(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, helper: Option<axum::Extension<crate::control::Helper>>, Json(req): Json<Change>) -> (StatusCode, Json<Value>) {
    // the app window or the owner's phone, or an Admin helping run this server (their request
    // only carries the settings their role changes: control::rules trimmed it)
    if !from_panel(&headers) || (!crate::server::owner(&on, &phone) && helper.is_none()) {
        return forbidden();
    }
    let mut req = req;
    if on.is_none() && phone.is_some() {
        phone_change(&mut req);
    }
    owner_here_only(&mut req, on.is_some(), helper.is_some());
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
        if let Some(v) = &req.visibility {
            if !["lan", "unlisted", "listed"].contains(&v.as_str()) {
                return Err(crate::i18n::Msg::new("servers.unknownVisibility", "Unknown visibility.").en());
            }
        }
        if let Some(m) = &req.map {
            if !safe_start_map(m) {
                return Err(if m.contains('$') { "A server can't start on a map with $ in its name. Pick it from the rotation once it's running.".into() } else { "That isn't a map name.".into() });
            }
            if let Some(why) = game_for(&id, || None).and_then(|g| g.cant_load(m)) {
                return Err(why.into());
            }
        }
        // (the same machine: by address, or by SSH identity for one saved as an IP and a host name)
        let same = |o: &Entry| match (&o.remote, &e.remote) {
            (Some(a), Some(b)) => crate::remote::same_machine(a, b),
            (None, None) => true,
            _ => false,
        };
        if let Some(p) = req.port {
            let all = load();
            let taken = all.iter().any(|o| o.id != id && o.port == p && same(o));
            // HLTV's ports count too, this server's own included
            let hltv = all.iter().any(|o| same(o) && o.hltv.enabled && (if o.id == id { o.hltv.port == Some(p) } else { crate::hltv::port_of(o) == p }));
            if hltv {
                return Err(crate::i18n::Msg::new("servers.portUsedHLTVPick", "Port {{port}} is used by HLTV. Pick another one.").arg("port", &p).en());
            }
            if let Some(r) = e.remote.as_ref().filter(|_| p != e.port) {
                // and what listens on the machine now (another program, or a server the app doesn't know)
                let live = crate::remote::listening(r).map(|(udp, _)| udp)?;
                remote_port_free(p, r, &all, &id, Some(&live))?;
            }
            // (servers this app made start at 27016: 27015 is your own game's)
            let lowest = if e.imported { 1024 } else { FIRST_PORT };
            if e.remote.is_none() && (!(lowest..=65000).contains(&p) || taken) {
                return Err(crate::i18n::Msg::new("servers.pickPort65000No", "Pick a port from {{lowest}} to 65000 that no other server uses.").arg("lowest", &lowest).en());
            }
            if running(&id) && p != e.port {
                return Err(crate::i18n::Msg::new("servers.stopServerChangePort", "Stop the server to change its port.").en().into());
            }
        }
        let listen_ip = req.listen_ip.as_ref().map(|t| t.trim().to_string());
        if let Some(ip) = listen_ip.as_ref().filter(|t| !t.is_empty()) {
            if e.remote.is_some() {
                return Err(crate::i18n::Msg::new("servers.serverLinuxMachineListens", "A server on a Linux machine listens on all of its addresses. Leave the listen address empty.").en().into());
            }
            if ip.parse::<std::net::Ipv4Addr>().is_err() {
                return Err(crate::i18n::Msg::new("servers.listenAddressIPAddress", "The listen address is an IP address like 192.168.1.20, or empty for all of them.").en().into());
            }
        }
        let public_address = req.public_address.as_deref().map(clean_public_address).transpose()?;
        let extra = req.extra_args.as_ref().map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "));
        if let Some(t) = &extra {
            extra_args(t)?;
        }
        if req.tick_rate.is_some_and(|t| !TICK_RATES.contains(&t)) {
            return Err(crate::i18n::Msg::new("servers.tickRate100300", "The tick rate is 100, 300, 500 or 1000.").en().into());
        }
        let password = req.password.as_ref().map(|p| p.trim().to_string());
        if password.as_ref().is_some_and(|p| !crate::sharing::password_ok(p)) {
            return Err(crate::i18n::Msg::new("browser.passwordsCanUseLettersNumbers", "Passwords can use letters, numbers, - and _ (up to 24).").en().into());
        }
        let folders = req.extra_folders.as_ref().map(|f| extra_folders_ok(f)).transpose()?;
        // (and where they really are on its machine: never into a server's folder, home or SteamCMD's)
        if let Some(f) = folders.as_ref().filter(|f| **f != e.extra_folders) {
            folders_ok_on_machine(&e, f)?;
        }
        let restart_needed = |old: &Entry, new: &Entry| old.extra_folders != new.extra_folders || old.own_copies != new.own_copies || old.port != new.port || old.visibility != new.visibility || old.maxplayers != new.maxplayers || old.listen_ip != new.listen_ip || old.extra_args != new.extra_args || old.tick_rate.unwrap_or(300) != new.tick_rate.unwrap_or(300);
        let name = req.name.as_ref().map(|n| crate::sharing::clean_name(n));
        if name.as_ref().is_some_and(|n| n.is_empty()) {
            return Err(crate::i18n::Msg::new("servers.giveServerName", "Give the server a name.").en().into());
        }
        edit(|l| {
            if let Some(e) = l.iter_mut().find(|e| e.id == id) {
                if let Some(n) = &name {
                    e.name = n.clone();
                }
                if let Some(v) = &req.visibility {
                    e.visibility = v.clone();
                }
                if let Some(m) = &req.map {
                    e.map = m.clone();
                }
                if let Some(m) = req.maxplayers {
                    e.maxplayers = m.clamp(2, 32);
                }
                if let Some(p) = req.port {
                    e.port = p;
                }
                if let Some(ip) = &listen_ip {
                    e.listen_ip = ip.clone();
                }
                if let Some(t) = &extra {
                    e.extra_args = t.clone();
                }
                if let Some(t) = req.tick_rate {
                    e.tick_rate = if t == 300 { None } else { Some(t) };
                }
                if let Some(k) = req.keep_running {
                    e.keep_running = Some(k);
                }
                if let Some(n) = req.notify_joins {
                    e.notify_joins = Some(n);
                }
                if let Some(n) = req.notify_helpers {
                    e.notify_helpers = Some(n);
                }
                if let Some(a) = req.auto_update {
                    e.auto_update = Some(a);
                }
                if let Some(b) = req.bots_when_empty {
                    e.bots_when_empty = Some(b);
                }
                if let Some(a) = &public_address {
                    e.public_address = a.clone();
                }
                if let Some(l) = req.ls_listed {
                    e.ls_listed = l;
                }
                if let Some(o) = req.own_copies {
                    e.own_copies = o;
                }
                if let Some(f) = &folders {
                    e.extra_folders = f.clone();
                    e.extra_folders_checked = true;
                    // (a suggested one allowed or not: it's been answered)
                    e.suggested_folders.retain(|x| !f.contains(x));
                }
                if req.dismiss_suggested == Some(true) {
                    e.suggested_folders.clear();
                }
                if req.dismiss_blocked == Some(true) {
                    e.blocked_links.clear();
                }
            }
        })?;
        let now = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
        // Reunion in or out (a download, or the machine's setup step): the setting goes back if
        // that didn't work (someone's own reunion.cfg that isn't safe refuses it).
        let warnings = if now.own_copies != e.own_copies && now.ready {
            match apply_own_copies(&now) {
                Ok(w) => w,
                Err(why) => {
                    let _ = edit(|l| l.iter_mut().filter(|x| x.id == id).for_each(|x| x.own_copies = e.own_copies));
                    return Err(why);
                }
            }
        } else {
            Vec::new()
        };
        // bots on an empty server: a cvar, so a running server takes it now (and the start
        // options carry it from the next start); only if it can't be told, a restart
        let bots_live = if bots_when_empty(&e) != bots_when_empty(&now) && running(&id) {
            now.rcon().is_some_and(|rc| rc.send(&format!("bot_join_after_player {}", if bots_when_empty(&now) { 0 } else { 1 })).is_ok())
        } else {
            true
        };
        // the name players see and the join password, applied now if it's running
        // the list setting, told to a running server now (friends.cfg keeps it for later maps)
        if e.ls_listed != now.ls_listed && running(&id) {
            if let Some(rc) = now.rcon() {
                let _ = rc.send(&format!("ls_list {}", if now.ls_listed { 1 } else { 0 }));
            }
        }
        if name.is_some() || password.is_some() || bots_when_empty(&e) != bots_when_empty(&now) || e.ls_listed != now.ls_listed {
            let pw = password.clone().unwrap_or_else(|| join_password(&now));
            write_join(&now.dir.join(&now.game).join("addons/amxmodx/data/gamemodes"), &now.name, &pw, bots_when_empty(&now), now.ls_listed)?;
            if running(&id) {
                if let Some(rc) = now.rcon() {
                    let _ = rc.send(&format!("hostname \"{}\";sv_password \"{pw}\"", crate::sharing::clean_name(&now.name)));
                }
            }
        }
        // the cached connection to it knows the old port and address (bind_ip: the listen
        // address, or the automatic one, which visibility turns on and off)
        if now.port != e.port || now.bind_ip() != e.bind_ip() {
            forget(&id);
        }
        // on another machine the start options live in its service: write it again (and
        // bring its files up to date with this computer's copy while at it)
        let old = e.clone();
        let restart = running(&id) && (restart_needed(&e, &now) || !bots_live);
        if restart {
            set_pending_restart(&id, Pending::Options);
        }
        // (only this app's own switches changed, notifications or keeping it running: nothing
        // on the machine changes, so it needn't be reachable)
        if let Some(e) = get(&id).filter(|e| e.ready && e.remote.is_some() && !same_but_app_switches(&old, e)) {
            if restart_needed(&old, &e) {
                // (noted first: if the machine can't be reached it's written before the next start)
                let _ = edit(|l| l.iter_mut().filter(|x| x.id == id).for_each(|x| x.service_stale = true));
            }
            sync(&e, false)?;
            write_service(&e)?;
            // HLTV's settings name the server's port and password: written again to match
            if e.hltv.enabled && (old.port != e.port || old.visibility != e.visibility || password.is_some() || old.extra_folders != e.extra_folders) {
                crate::hltv::remote_apply(&e, true)?;
            }
            // the website status asks the game on its port
            if e.web_status.enabled && old.port != e.port {
                crate::webstatus::apply(&e, true)?;
            }
        }
        // just put on the list: the list checks the server itself now (if it's down, the
        // next start asks again)
        let listing = if now.ls_listed && !e.ls_listed && running(&id) {
            match crate::browser::register(&now.connect()) {
                Ok(()) => json!({"ok": true}),
                Err(why) => json!({"ok": false, "error": why}),
            }
        } else {
            Value::Null
        };
        // (a visibility change alone needs a restart anyway; the bots part was applied above)
        Ok(json!({"ok": true, "restart": restart, "public_address": now.public_address, "connect": now.connect(), "listing": listing, "warnings": warnings}))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

/// The one-time owner claim (in the game folder, gamesecrets.rs): the app writes the SHA-256 of a
/// code on a server of its own just before this computer's game joins it with the code (setinfo
/// _lsclaim, which the server sees and other players don't). gamemodes.sma hashes what the
/// player presents, uses the file up on any try with the right code, and takes it within
/// CLAIM_SECS from a player with a hardware-based VALVE_ ID (Reunion's): they get the Owner's
/// access for that visit (once the server has claimed Owners, listed under the hash, only they
/// do) and it writes OWNER_CLAIMED, which the app folds in (fold_claim) on
/// the status read while a claim waits, and at a start. A code seen by another server is no
/// use: only its hash is on this one, valid once, for that while.
pub(crate) const OWNER_CLAIM: &str = "addons/amxmodx/data/gamemodes/owner_claim.ini";
/// The answer: "VALVE_1:0:1234\tName" (claimed), or "-\t<why>" (turned down)
pub(crate) const OWNER_CLAIMED: &str = "addons/amxmodx/data/gamemodes/owner_claimed.ini";
/// How long a claim waits (gamemodes.sma's CLAIM_SECS), and a little for the last status read
const CLAIM_SECS: u64 = 120;
/// The setting the game sends the code in. A key starting with "_" stays between the client and
/// the server.
const CLAIM_KEY: &str = "_lsclaim";
/// gamemodes.sma's refusals that matter here: a try with another code, and the right code from an
/// ID that isn't one of the server's claimed Owners
const WRONG_CODE: &str = "wrong code";
const OTHER_ID: &str = "other id";

/// A claim's state, for the app (by the server's data folder on this computer)
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ClaimState {
    Waiting(Instant),
    Claimed(String),
    Refused(String),
}

static CLAIMS: Mutex<Option<HashMap<PathBuf, ClaimState>>> = Mutex::new(None);

fn set_claim(data: &Path, st: Option<ClaimState>) {
    let mut c = CLAIMS.lock().unwrap_or_else(|e| e.into_inner());
    let m = c.get_or_insert_with(HashMap::new);
    match st {
        Some(st) => m.insert(data.to_path_buf(), st),
        None => m.remove(data),
    };
}

fn claim_of(data: &Path) -> Option<ClaimState> {
    CLAIMS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(data).cloned())
}

/// The claim for the app's server view: none, waiting (with the seconds left), claimed, turned
/// down (and why), or too late
fn claim_view(e: &Entry) -> Value {
    match claim_of(&e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes")) {
        None => Value::Null,
        Some(ClaimState::Waiting(t)) if t.elapsed().as_secs() > CLAIM_SECS + 15 => json!({"state": "expired"}),
        Some(ClaimState::Waiting(t)) => json!({"state": "waiting", "left": CLAIM_SECS.saturating_sub(t.elapsed().as_secs())}),
        Some(ClaimState::Claimed(id)) => json!({"state": "claimed", "id": id}),
        Some(ClaimState::Refused(why)) => json!({"state": "refused", "why": why}),
    }
}

/// A new claim code and the hash that goes on the server
pub(crate) fn new_claim() -> (String, String) {
    use rand::Rng;
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnpqrstuvwxyz23456789";
    let mut rng = rand::thread_rng();
    let code: String = (0..24).map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char).collect();
    let hash = claim_hash(&code);
    (code, hash)
}

/// The SHA-256 of a claim code, as hex (what gamemodes.sma's hash_string gives)
pub(crate) fn claim_hash(code: &str) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(code.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether this computer's game is the player's own copy (not started through Steam, so
/// without a SteamID the app knows)
fn own_copy_here() -> bool {
    crate::navs::local_hl().is_some_and(|hl| !crate::steam::via_steam(&hl))
}

/// What goes in OWNER_CLAIM for a code's `hash`: it, and below it the IDs it may give Owner to
/// (`owners`, the ones who claimed this server before). None: whoever has the code claims it.
fn claim_file(hash: &str, owners: &[String]) -> String {
    let mut out = format!("{hash}\n");
    for id in owners {
        out.push_str(&format!("{id}\n"));
    }
    out
}

/// The game's arguments that make this computer's player Owner on our own server `e` for the
/// visit (a new code's hash written on it first), when the game here is the player's own copy:
/// the first time they claim the server, after that only an ID that claimed it gets it. Nothing
/// when the game here goes through Steam, or the hash couldn't be written (joining still works).
pub(crate) fn owner_claim_args(e: &Entry) -> Vec<String> {
    if !own_copy_here() {
        return Vec::new();
    }
    let Some(g) = game_for(&e.id, || None) else { return Vec::new() };
    let (code, hash) = new_claim();
    match crate::remote::put_game_file(&g, OWNER_CLAIM, claim_file(&hash, &crate::admins::claimed_owners(&g.data)).as_bytes()) {
        Ok(()) => {
            // an answer from an earlier claim isn't this one's
            let _ = crate::remote::remove_game_file(&g, OWNER_CLAIMED);
            set_claim(&g.data, Some(ClaimState::Waiting(Instant::now())));
            vec!["+setinfo".into(), CLAIM_KEY.into(), code]
        }
        Err(why) => {
            crate::diagnostics::log_error("owner claim", &why);
            Vec::new()
        }
    }
}

/// A server whose claimed Owners had a standing password (1.2's first versions): out of its
/// users.ini, then out of this computer's game (once it's closed), then its file. Tried again at
/// app start, a start and a Join until it's all done.
fn retire_owner_passwords(e: &Entry) {
    if !e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes").join(crate::gamesecrets::OWNER_PASSWORDS).is_file() {
        return;
    }
    let Some(g) = game_for(&e.id, || None) else { return };
    if let Err(why) = crate::admins::drop_owner_passwords(&g) {
        crate::diagnostics::log_error("owner passwords", &why);
        return;
    }
    if sys::game_running() || crate::navs::local_hl().is_some_and(|hl| !clear_join_secrets(&hl)) {
        return;
    }
    let _ = crate::remote::remove_game_file(&g, &format!("addons/amxmodx/data/gamemodes/{}", crate::gamesecrets::OWNER_PASSWORDS));
}

/// What a Join put in the game's settings taken out of its config.cfg, where the game saves it
/// when it quits: it would be sent to every server joined later, and an old code there wins over
/// the next Join's. For a game that isn't running. Whether it's all out.
pub(crate) fn clear_join_secrets(hl: &Path) -> bool {
    let old: std::collections::HashSet<String> = load().iter().flat_map(|e| crate::admins::owner_passwords(&e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes")).into_values()).collect();
    let mut ok = true;
    for game in ["cstrike", "czero"] {
        let cfg = hl.join(game).join("config.cfg");
        match std::fs::read(&cfg) {
            Ok(text) => {
                if let Some(new) = without_join_secrets(&text, &old) {
                    ok &= sys::write_atomic(&cfg, &new).is_ok();
                }
            }
            Err(e) => ok &= e.kind() == std::io::ErrorKind::NotFound,
        }
    }
    ok
}

/// config.cfg's bytes without claim codes and the standing passwords in `old` (any other _pw is
/// the player's own, for someone else's server), or None when it has none. As bytes: the rest
/// may be in any encoding.
fn without_join_secrets(text: &[u8], old: &std::collections::HashSet<String>) -> Option<Vec<u8>> {
    let secret = |line: &[u8]| {
        let line = String::from_utf8_lossy(line);
        let mut words = line.split_whitespace().map(|w| w.trim_matches('"'));
        if !words.next().is_some_and(|w| w.eq_ignore_ascii_case("setinfo")) {
            return false;
        }
        match (words.next(), words.next()) {
            (Some(k), _) if k.eq_ignore_ascii_case(CLAIM_KEY) => true,
            (Some(k), Some(v)) => k.eq_ignore_ascii_case(PASSWORD_FIELD) && old.contains(v),
            _ => false,
        }
    };
    let mut out = Vec::with_capacity(text.len());
    for line in text.split_inclusive(|&b| b == b'\n') {
        if !secret(line) {
            out.extend_from_slice(line);
        }
    }
    (out.len() != text.len()).then_some(out)
}

/// clear_join_secrets once the game that's starting now has been closed again
fn clear_after_game(hl: PathBuf) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WATCHING: AtomicBool = AtomicBool::new(false);
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        // (a slow start: not taken for a closed game)
        std::thread::sleep(Duration::from_secs(90));
        while sys::game_running() {
            std::thread::sleep(Duration::from_secs(15));
        }
        // (its last writes)
        std::thread::sleep(Duration::from_secs(3));
        WATCHING.store(false, Ordering::SeqCst);
        clear_join_secrets(&hl);
    });
}

/// What a claim's answer says (OWNER_CLAIMED's first line): None when there's nothing in it
pub(crate) fn parse_claimed(text: &str) -> Option<ClaimState> {
    let line = text.lines().next().unwrap_or_default();
    let mut parts = line.splitn(2, '\t');
    let id = parts.next().unwrap_or_default().trim();
    let rest = parts.next().unwrap_or_default().trim();
    match id {
        "" => None,
        "-" => Some(ClaimState::Refused(rest.chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ').take(24).collect())),
        id => Some(ClaimState::Claimed(id.to_uppercase())),
    }
}

/// A claim's answer (OWNER_CLAIMED) taken in: a claimed Owner made Owner on the server's admin
/// list (unless others claimed it before: only they're its Owners), a refusal noted for the app;
/// the file removed. An empty file is only removed. A wrong code while a claim waits is someone
/// else's try (it doesn't use the code up): the right one can still come, so it goes on waiting,
/// and the file stays for the plugin to write over (removing it could lose an answer just in).
fn fold_claim(g: &Game) {
    let Ok(Some(bytes)) = crate::remote::game_file(g, OWNER_CLAIMED) else { return };
    let text = crate::rcon::latin1(&bytes);
    let mut st = parse_claimed(&text);
    let waiting = matches!(claim_of(&g.data), Some(ClaimState::Waiting(t)) if t.elapsed().as_secs() <= CLAIM_SECS + 15);
    if waiting && matches!(&st, Some(ClaimState::Refused(why)) if why == WRONG_CODE) {
        return;
    }
    let owners = crate::admins::claimed_owners(&g.data);
    if matches!(&st, Some(ClaimState::Claimed(id)) if !owners.is_empty() && !owners.contains(id)) {
        st = Some(ClaimState::Refused(OTHER_ID.into()));
    }
    if let Some(ClaimState::Claimed(id)) = &st {
        let name = text.lines().next().unwrap_or_default().splitn(2, '\t').nth(1).unwrap_or_default().trim().to_string();
        if let Err(why) = crate::admins::ensure_claimed_owner(g, id, &name) {
            crate::diagnostics::log_error("owner claim", &why);
            return;
        }
    }
    if let Some(st) = st {
        set_claim(&g.data, Some(st));
    }
    let _ = crate::remote::remove_game_file(g, OWNER_CLAIMED);
}

/// On the status read (game.rs): a claim's answer taken in while one waits for it
pub(crate) fn poll_claim(g: &Game) {
    if matches!(claim_of(&g.data), Some(ClaimState::Waiting(t)) if t.elapsed().as_secs() <= CLAIM_SECS + 15) {
        fold_claim(g);
    }
}

/// The game a join is for, as one of the two folder names, and only when it's installed here
pub(crate) fn join_game(game: &str, installed: &[String]) -> Result<&'static str, String> {
    let g = match game {
        "cstrike" => "cstrike",
        "czero" => "czero",
        _ => return Err(crate::i18n::Msg::new("servers.joinGameNotOne", "That server's game isn't Counter-Strike 1.6 or Condition Zero.").en()),
    };
    if !installed.iter().any(|i| i == g) {
        return Err(crate::i18n::Msg::new("browser.thisServerRunsWhichIsnt", "This server runs {{game}}, which isn't installed here.").arg("game", if g == "czero" { "Condition Zero" } else { "Counter-Strike 1.6" }).en());
    }
    Ok(g)
}

/// Starts this computer's game joining a server: told by Steam when the game is open
/// (closed and started again for an unlisted server once `restart` says so), else started
/// with the address. Your own servers' Join and a shared server's (control::client::join).
pub(crate) fn launch_join(st: &Shared, game: &str, address: &str, password: Option<String>, unlisted: bool, restart: bool, on_computer: bool, claim: Vec<String>) -> Result<Value, String> {
    let client = client(st).ok_or_else(|| crate::i18n::Msg::new("servers.couldntFindGameJoin", "Couldn't find the game to join with.").en())?;
    // (the game's folder name goes into paths here: only one of the two games, and one that's
    // installed; a shared or remote join's name never reaches a path as it came)
    let game = join_game(game, &client.games)?;
    // the game already open: Steam tells it to join; otherwise it starts joining
    // (a game started directly can't be told: it starts again with the address, too)
    if sys::game_running() && (unlisted || !crate::steam::via_steam(&client.hl)) {
        // an unlisted server doesn't answer the game's lookups, so the open game
        // can't be told to join it: it has to start again with the address
        if !restart {
            return Ok(json!({"ok": true, "need_restart_game": true}));
        }
        // closing the game is for the person at the computer, not a phone
        if !on_computer {
            return Err(crate::i18n::Msg::new("servers.closeGameComputerFirst", "Close the game on the computer first, then press Join.").en().into());
        }
        sys::close_game()?;
    } else if sys::game_running() {
        let url = match &password {
            Some(p) => format!("steam://connect/{address}/{p}"),
            None => format!("steam://connect/{address}"),
        };
        return crate::steam::open_steam_url(&client.hl, &url).map(|_| json!({"ok": true}));
    }
    // the game's console to qconsole.log (the overlay key is read there on a server that isn't this
    // game's own: a co-op night, a friend's), the overlay key bound, and the game's window as Play
    // starts it (the player's resolution; borderless at the screen's size: gamevideo.rs)
    let mut args = vec!["-condebug".to_string()];
    let dir = client.hl.join(game);
    let window = crate::gamevideo::before_start(st.app.get(), &client.hl, &dir);
    crate::overlay::before_join(&dir, window.borderless);
    args.extend(window.args);
    if let Some(p) = password {
        args.extend(["+password".to_string(), p]);
    }
    let with_code = !claim.is_empty();
    args.extend(claim);
    args.extend(["+connect".to_string(), address.to_string()]);
    let appid = if game == "cstrike" { "10" } else { "80" };
    crate::steam::launch(&client.hl, appid, &args)?;
    crate::gamecrash::watch(&client.hl, &dir, "join");
    if with_code {
        clear_after_game(client.hl.clone());
    }
    Ok(json!({"ok": true}))
}

/// The modes a server has (from its copy of modes.ini on this computer) and the one it was
/// last in, for starting it in a mode
/// A new server's next steps (its Overview's checklist): each one done from what the server
/// really has. mode: a mode picked (gamemodes/current.txt); maps: its rotation set here (the
/// game's own list kept aside as mapcycle-original.txt the first time); join: who can join
/// decided (a password, or a visibility other than the default); admin: someone in its admin
/// list. The page hides the list once all are done. `tab` is the server page's tab for each.
async fn api_next_steps(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
        let am = e.dir.join(&e.game).join("addons/amxmodx");
        let data = am.join("data/gamemodes");
        let picked = match game_for(&id, || None) {
            Some(g) if g.remote.is_some() => crate::remote::game_file(&g, "addons/amxmodx/data/gamemodes/current.txt").ok().flatten().map(|b| crate::rcon::latin1(&b)),
            _ => std::fs::read_to_string(data.join("current.txt")).ok(),
        };
        let mode = picked.is_some_and(|t| !t.trim().is_empty());
        let maps = data.join("mapcycle-original.txt").exists();
        let join = !join_password(&e).is_empty() || e.visibility != default_visibility();
        let admin = crate::admins::has_people(&data);
        let step = |id: &str, done: bool, tab: &str| json!({"id": id, "done": done, "tab": tab});
        let steps = vec![step("mode", mode, "modes"), step("maps", maps, "extras"), step("join", join, "join"), step("admin", admin, "admins")];
        let all_done = steps.iter().all(|s| s["done"] == true);
        Ok(json!({"steps": steps, "done": all_done}))
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    answer(r)
}

async fn api_modes(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
        let am = e.dir.join(&e.game).join("addons/amxmodx");
        let modes = crate::extras::parse_modes(&sys::read_game_text(&am.join("configs/gamemodes/modes.ini")).unwrap_or_default());
        // the mode it was last in, as the server has it (a VPS server's copy here can be old)
        let saved = match game_for(&id, || None) {
            Some(g) if g.remote.is_some() => crate::remote::game_file(&g, "addons/amxmodx/data/gamemodes/current.txt").ok().flatten().map(|b| crate::rcon::latin1(&b)),
            _ => std::fs::read_to_string(am.join("data/gamemodes/current.txt")).ok(),
        };
        let current = saved.map(|t| t.trim().to_string()).filter(|m| !m.is_empty() && modes.iter().any(|(id, _)| id == m)).unwrap_or_else(|| "classic".into());
        Ok(json!({"modes": modes.iter().map(|(id, name)| json!({"id": id, "name": name})).collect::<Vec<_>>(), "mode": current}))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("servers.couldntReadServersModes", "Couldn't read the server's modes.").en().into()));
    answer(r)
}

/// What can't be done while a server's updates go in
pub(crate) const UPDATING_BUSY: crate::i18n::Msg = crate::i18n::Msg::new("servers.updatingBusy", "This server's updates are going in. Try again in a moment.");

async fn api_action(State(st): State<Shared>, UrlPath((id, action)): UrlPath<(String, String)>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, body: Option<Json<Value>>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let body = body.map(|Json(b)| b).unwrap_or_default();
    if !action_allowed(&action, on.is_some(), phone.is_some()) {
        return answer(Err(crate::i18n::Msg::new("appApi.doThatFromTheComputer", "Do that from the computer running Loner-Strike.").en().into()));
    }
    if matches!(action.as_str(), "delete" | "forget" | "rebuild" | "retry" | "put-back" | "reinstall") && crate::backup::restoring_server(&id) {
        return answer(Err(crate::backup::RESTORING_SERVER_BUSY.into()));
    }
    // (nor one whose update is going in: it's on its files)
    if matches!(action.as_str(), "delete" | "forget" | "rebuild" | "retry" | "update" | "put-back" | "reinstall") && crate::setup_api::updating(&id).is_some() {
        return answer(Err(UPDATING_BUSY.en()));
    }
    let st2 = st.clone();
    let on_computer = on.is_some();
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        match action.as_str() {
            "start" => {
                // (its update is being swapped in: it's started when that's done)
                if crate::setup_api::wish(&id, true) {
                    return Ok(json!({"ok": true, "when_updated": true}));
                }
                start(&id)?;
                // started in a mode picked beforehand: switched to it once it's up
                if let Some(mode) = body["mode"].as_str().filter(|m| !m.is_empty() && m.len() <= 31 && m.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) {
                    start_in_mode(&id, mode);
                }
                Ok(json!({"ok": true}))
            }
            "stop" => {
                stop(&id);
                Ok(json!({"ok": true}))
            }
            "restart" => {
                if crate::setup_api::wish(&id, true) {
                    return Ok(json!({"ok": true, "when_updated": true}));
                }
                stop(&id);
                start(&id).map(|_| json!({"ok": true}))
            }
            // Loner-Strike's updates for it now (its plugins and bot brain), stopped and started
            // again around it if it's running; asks first when people are playing
            "apply-updates" => crate::setup_api::apply_updates(&st2, &id, body["force"].as_bool() == Some(true)),
            "update" => {
                let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
                // (its machine still owed its last good version: this is the reinstall that settles it)
                if crate::setup_api::owes(&e) {
                    let res = Some(crate::setup_api::resources_for(&st2)?);
                    return crate::setup_api::reinstall(&e, res).map(|job| json!({"ok": true, "job": job}));
                }
                crate::setup_api::settle(&e)?;
                // (a Linux server's shared control program comes from the app's resources)
                let res = e.remote.as_ref().map(|_| crate::setup_api::resources_for(&st2)).transpose()?;
                update_files(e, res).map(|job| json!({"ok": true, "job": job}))
            }
            // a Linux server whose update didn't go in and whose last good version couldn't be sent
            // back by itself: tried again now ("Put this server back to its last good version"),
            // or every file sent again as this version has them ("Reinstall this server's files")
            "put-back" => {
                let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
                crate::setup_api::put_back_now(&e).map(|done| json!({"ok": true, "put_back": done}))
            }
            "reinstall" => {
                let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
                if e.remote.is_none() {
                    return Err(crate::i18n::Msg::new("servers.reinstallLinuxOnly", "Reinstalling a server's files is for a server on a Linux machine. For this one, click Update next to Update Valve's server files on its Health tab.").en());
                }
                let res = Some(crate::setup_api::resources_for(&st2)?);
                crate::setup_api::reinstall(&e, res).map(|job| json!({"ok": true, "job": job}))
            }
            "join" => {
                let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
                let pw = Some(join_password(&e)).filter(|p| !p.is_empty());
                let restart = body["restart"].as_bool().unwrap_or(false);
                // (the code only when the game will really start with it, not for the "close it first?" answer)
                let starts = !sys::game_running() || restart;
                retire_owner_passwords(&e);
                let claim = if starts && on_computer { owner_claim_args(&e) } else { Vec::new() };
                launch_join(&st2, &e.game, &e.join_address(), pw, e.visibility == "unlisted", restart, on_computer, claim)
            }
            "rebuild" => {
                // a server on another machine, wiped and set up again with the same details
                let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
                let r = e.remote.clone().ok_or_else(|| crate::i18n::Msg::new("servers.rebuildScratchServersAnother", "Rebuild from scratch is for servers on another machine.").en())?;
                let client = client(&st2).ok_or_else(|| crate::i18n::Msg::new("tools.studio.settings.setGameComputerFirst", "Set up the game on this computer first.").en())?;
                let res = crate::setup_api::resources_for(&st2)?;
                // everything that can say no goes first, so a refusal leaves the server as it was
                if setup::current().state == "running" {
                    return Err(crate::i18n::Msg::new("servers.somethingElseBeingSet", "Something else is being set up. Wait for it to finish, then rebuild.").en().into());
                }
                let mut with = e.setup_with.clone().unwrap_or(SetupWith { template: "local".into(), components: vec![], password: String::new() });
                // the join password lives in this computer's copy, which is about to go
                let pw = join_password(&e);
                if !pw.is_empty() {
                    with.password = pw;
                }
                let catalog = setup::components::load_catalog(&res)?;
                let (source, components) = match template_source(&with.template, &e.game, &client, &catalog) {
                    Some((dir, comps)) => (Some(dir), comps),
                    None => (None, with.components.clone()),
                };
                let guard = sync_guard();
                crate::remote::remove(&r, &e.id, false)?;
                edit(|l| {
                    l.iter_mut().filter(|x| x.id == id).for_each(|x| {
                        x.ready = false;
                        x.setup_with = Some(with.clone());
                    })
                })?;
                // this computer's copy too (only ever a folder we made: <servers root>/<id>)
                let ok_dir = made_here(&e);
                if ok_dir && e.dir.is_dir() {
                    std::fs::remove_dir_all(&e.dir).map_err(|err| crate::i18n::Msg::new("servers.couldntClearComputersCopy", "Couldn't clear this computer's copy ({{reason}}).").arg("reason", &err).en())?;
                }
                drop(guard);
                // (after the sync lock: shared lists take theirs first, then sync)
                crate::lists::forget(&id);
                forget(&id);
                let mut e = e;
                e.ready = false;
                e.setup_with = Some(with);
                let job = remote_setup(e, source, components, res)?;
                Ok(json!({"ok": true, "job": job}))
            }
            "retry" => {
                // a setup that stopped part way, again with the same details
                let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
                // a fresh setup wouldn't bring the backup's settings, admins or passwords
                if crate::backup::restore_unfinished(&id) {
                    return Err(crate::i18n::Msg::new("servers.serverWasMadeRestore", "This server was made by a restore that didn't finish. Delete it in the list, then restore the backup again.").en().into());
                }
                if e.ready {
                    return Err(crate::i18n::Msg::new("servers.onlyServerWhoseSetup", "Only a server whose setup didn't finish can be tried again.").en().into());
                }
                let client = client(&st2).ok_or_else(|| crate::i18n::Msg::new("tools.studio.settings.setGameComputerFirst", "Set up the game on this computer first.").en())?;
                let res = crate::setup_api::resources_for(&st2)?;
                // on this computer: the same steps again, in the folder it has
                if e.remote.is_none() {
                    let with = e.setup_with.clone().unwrap_or(SetupWith { template: "local".into(), components: vec![], password: join_password(&e) });
                    let catalog = setup::components::load_catalog(&res)?;
                    let (source, components) = match template_source(&with.template, &e.game, &client, &catalog) {
                        Some((dir, comps)) => (Some(dir), comps),
                        None => (None, with.components.clone()),
                    };
                    let base = root_for(&client)?.join(".base");
                    make_server_dir(&e)?;
                    let job = local_setup(e, base, source, components, with.password, res)?;
                    return Ok(json!({"ok": true, "job": job}));
                }
                let with = e.setup_with.clone().unwrap_or(SetupWith { template: "local".into(), components: vec![], password: String::new() });
                let catalog = setup::components::load_catalog(&res)?;
                let (source, components) = match template_source(&with.template, &e.game, &client, &catalog) {
                    Some((dir, comps)) => (Some(dir), comps),
                    None => (None, with.components.clone()),
                };
                let job = remote_setup(e, source, components, res)?;
                Ok(json!({"ok": true, "job": job}))
            }
            // a server on another machine, off this computer only: it keeps running there as it is,
            // for another computer to take over (Add one you already run: adopt.rs). This
            // computer's copy goes; nothing on the machine is touched.
            "forget" => {
                let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
                if e.remote.is_none() {
                    return Err(crate::i18n::Msg::new("adopt.forgetOnlyRemote", "Only a server on a Linux machine can be removed from this computer alone.").en());
                }
                let guard = sync_guard();
                if made_here(&e) && e.dir.is_dir() {
                    std::fs::remove_dir_all(&e.dir).map_err(|err| crate::i18n::Msg::new("servers.couldntDeleteServersFolder", "Couldn't delete the server's folder ({{reason}}).").arg("reason", &err).en())?;
                }
                edit(|l| l.retain(|x| x.id != id))?;
                drop(guard);
                crate::lists::forget(&id);
                forget(&id);
                crate::backup::forget_server(&id);
                Ok(json!({"ok": true}))
            }
            "delete" => {
                let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
                // no upload starts while it goes (one would make its folders again)
                let guard = sync_guard();
                // on another machine: its service and folder there go too (if it can be reached)
                let mut note = None;
                if let Some(r) = &e.remote {
                    if let Err(err) = crate::remote::remove(r, &e.id, true) {
                        note = Some(format!("{err} Its files are still on {}.", r.host));
                    }
                }
                stop(&id);
                // only ever a folder we made: <servers root>/<id>
                let ok_dir = made_here(&e);
                if ok_dir && e.dir.is_dir() {
                    std::fs::remove_dir_all(&e.dir).map_err(|err| crate::i18n::Msg::new("servers.couldntDeleteServersFolder", "Couldn't delete the server's folder ({{reason}}).").arg("reason", &err).en())?;
                }
                edit(|l| l.retain(|x| x.id != id))?;
                drop(guard);
                // people helping run it lose access with it (shared control)
                crate::control::forget_server(&id);
                // (after the sync lock: shared lists take theirs first, then sync)
                crate::lists::forget(&id);
                forget(&id);
                crate::webstatus::forget_token(&id);
                crate::backup::forget_server(&id);
                Ok(json!({"ok": true, "note": note}))
            }
            _ => Err(crate::i18n::Msg::new("community.unknownAction", "Unknown action.").en().into()),
        }
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

/// Who may ask a server for an action. Anyone allowed this far (a helper's role was checked by
/// control::guard) starts, stops, restarts and joins; the owner's phone also puts updates in;
/// rebuilding, setting up again and deleting (which also reach a VPS through the SSH key)
/// are for the computer.
fn action_allowed(action: &str, on_computer: bool, on_phone: bool) -> bool {
    on_computer || matches!(action, "start" | "stop" | "restart" | "join") || (on_phone && matches!(action, "apply-updates" | "update"))
}

// ---- the security check (a server on a Linux machine) ------------------------------------

/// A fence's refusal of a folder the owner moved with a link (~/loner-strike, its servers folder or
/// a server's own folder) the fence won't follow (2.0 review R-014): the owner's doing, no hacking
fn return_moved() -> &'static str {
    "its folder on the machine (or Loner-Strike's) is a link to a place the game's fence won't follow (the home folder, a system folder, another server's, or one another account can change), so it refused to start it"
}

/// What to do about it
const MOVED_TODO: &str = "Move that folder to one of your own outside the home folder (like /srv/cs) or on a disk of its own and link it again, or move it back. The server's settings say which link it is when it's next started.";

/// What's checked on the machine, each with whether it's right and, if not, what the app can
/// do about it ("fix": the item to send back) or what the person can.
fn security_items(e: &Entry) -> Result<Value, String> {
    let r = e.remote.as_ref().ok_or_else(|| crate::i18n::Msg::new("servers.securityCheckServersLinux", "The security check is for servers on a Linux machine.").en())?;
    let (_, out) = crate::remote::exec_quick(r, &crate::remote::security_check_sh(&e.id))?;
    let kv: HashMap<&str, &str> = out.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim(), v.trim())).collect();
    let get = |k: &str| kv.get(k).copied().unwrap_or("");
    let item = |id: &str, label: &str, ok: bool, why: &str, fix: Option<&str>| json!({"id": id, "label": label, "ok": ok, "why": why, "fix": fix});
    let known = !get("passwordauthentication").is_empty();
    let items = vec![
        item("passwords", "SSH logins with a key only", !known || (get("passwordauthentication") == "no" && get("kbdinteractiveauthentication") != "yes"),
            "Password logins are on, so anyone on the internet can keep guessing. Loner-Strike uses your key, so turning passwords off is safe.", Some("passwords")),
        item("user", "Not running as root", get("uid") != "0",
            "The server runs as root, the most powerful account. It still works, but a bug in the game could reach the whole machine. A separate user is safer: the full guide on GitHub shows how to add one.", None),
        item("rcon", "RCON closed to the internet", get("rcon_rules").parse::<u32>().unwrap_or(0) >= 1 && get("firewall_boot") == "enabled",
            if get("rcon_open_choice") == "yes" {
                "Left open because another game server runs on this machine, and its owner may manage it with remote RCON (HLSW or a web panel). Closing it covers every game server here (UDP 27015-27020): Loner-Strike's own servers don't need it open."
            } else {
                "Anyone can try the console password from the internet. Only this machine needs it (Loner-Strike reaches it over SSH)."
            },
            Some("firewall")),
        item("updates", "Automatic security updates", get("updates") == "yes",
            "Security fixes for the machine aren't installed by themselves.", Some("security")),
        item("fail2ban", "fail2ban slowing down login guessing", get("fail2ban") == "active",
            "Bots try SSH logins all day. fail2ban blocks an address after a few failures.", Some("security")),
        item("reboot", "No restart waiting", get("reboot") != "yes",
            "An update (usually a new kernel) is waiting for the machine to restart. Restart it when nobody's playing; the server starts again by itself.", Some("reboot")),
        item("sandbox", "The game in its sandbox", get("sandbox") != "0",
            "The game's service is from an older Loner-Strike. It's updated at the server's next start.", None),
        // (its shared control and voice: fenced too, or why not)
        item("side", "Shared control and voice fenced in too", !out.lines().any(|l| l.starts_with("side_unfenced=")),
            &{
                let why: Vec<String> = out.lines().filter_map(|l| l.strip_prefix("side_unfenced=")).map(|v| {
                    let (name, why) = v.split_once(':').unwrap_or((v, ""));
                    let what = if name.ends_with("-voice") { "Voice commands" } else if name.ends_with("-roles") { "Community roles" } else { "Shared control" };
                    match why {
                        "filter" if get("landlock") == "0" => format!("{what}: the kernel has no Landlock."),
                        "stale" => format!("{what}: its service was written before this machine could fence it in (a newer kernel or systemd since). It's written again with the fence when you next change it or invite someone."),
                        "filter" => format!("{what}: this machine's systemd is too old to let the fence run under the service's system-call filter."),
                        _ => format!("{what}: its service is from an older Loner-Strike; it's updated when you next change it or invite someone."),
                    }
                }).collect();
                why.join(" ")
            },
            None),
        // (the game that's running now: in the sandbox its service has, or still in the one it started in)
        item("running-side", "Its HLTV, voice and shared control in the current sandbox", !out.lines().any(|l| l.starts_with("svc_old=")),
            &{
                let names: Vec<&str> = out.lines().filter_map(|l| l.strip_prefix("svc_old=")).map(|n| if n.ends_with("-hltv") { "HLTV" } else if n.ends_with("-voice") { "voice commands" } else if n.ends_with("-roles") { "community roles" } else { "shared control" }).collect();
                let side = names.iter().any(|n| n.contains("shared") || n.contains("roles"));
                format!("Still running in the older setup they started with: {}. {}", names.join(", "), if side { "Restart them (below): shared control doesn't restart with the server. HLTV and voice move over when the server restarts." } else { "They move over when the server restarts." })
            },
            out.lines().any(|l| l.starts_with("svc_old=") && (l.ends_with("-control") || l.ends_with("-roles"))).then_some("restart-side")),
        item("running", "The running game in the current sandbox", get("sandbox") == "0" || (get("game_sandbox") != "old" && get("game_nnp") != "0"),
            if get("game_nnp") == "0" {
                "The game that's running isn't in a sandbox at all. Restart the server: it starts in its sandbox."
            } else {
                "The game was started before its service was last updated, so it still runs in the older setup it started with (an older Loner-Strike's sandbox, or settings from before). Restart the server to move it into the current one."
            },
            None),
        // (an answer without the line: a machine checked by an older version's script, said nothing)
        item("fence", "The game fenced in by the machine's kernel", get("landlock") != "0",
            "This machine's Linux kernel doesn't have Landlock switched on, so the game's sandbox can't fully keep a hacked game away from your account's other programs. Ubuntu 22.04 and newer have it: reinstall the machine with Ubuntu 24.04 at your provider, or turn Landlock on in the kernel's settings.", None),
    ];
    // the machine's health: disk, memory, CPU, and the logs kept in check
    let num = |k: &str| get(k).parse::<f64>().ok();
    let mut health = vec![];
    if let Some(used) = num("disk_used") {
        let free = num("disk_free_mb").unwrap_or(0.0) / 1024.0;
        let server = num("server_mb").map(|m| format!(" This server takes {:.1} GB.", m / 1024.0)).unwrap_or_default();
        health.push(item("disk", &format!("Disk space ({used:.0}% used, {free:.1} GB free)"), used < 85.0,
            &format!("The disk is getting full. When it's full the server can't write its logs or stats and may stop.{server} Cleaning up old logs helps; otherwise remove maps you don't use or move to a bigger plan."), Some("logs")));
    }
    if let (Some(total), Some(avail)) = (num("mem_total_mb"), num("mem_avail_mb")) {
        health.push(item("memory", &format!("Memory ({:.0} MB free of {:.0} MB)", avail, total), avail >= total * 0.1 && avail >= 150.0,
            "Memory is nearly used up, so the machine may slow down or stop the server. Fewer bots or servers on this machine help, or a plan with more memory.", None));
    }
    if let (Some(load), Some(cores)) = (num("load"), num("cores")) {
        health.push(item("cpu", &format!("CPU (load {load:.1} on {cores:.0} core{})", if cores == 1.0 { "" } else { "s" }), load <= cores * 1.5,
            "The machine is busier than its processors keep up with, which players feel as lag. Fewer bots or servers on it help, or a plan with more CPU.", None));
    }
    // its side services that their fence keeps from starting: in plain words, and what to do
    // (only the kind of refusal comes from the machine, never its text: the sentences are the app's)
    for (n, w) in out.lines().filter_map(|l| l.strip_prefix("side_error=")).filter_map(|v| v.split_once('|')) {
        let (what, fix, todo) = if n.ends_with("-voice") {
            ("Voice commands", None, "Turn voice commands off and on again in the server's AI & voice tab: that writes them again.")
        } else {
            ("Shared control", Some("control"), "Set it up again (below): Loner-Strike puts plain files back where they belong, then starts it.")
        };
        let why = match w {
            "link" => "one of its files or folders in the server's folder was replaced with a link to somewhere else (the game can do that; it may be hacked), so its fence refused to start it",
            // (a folder the owner moved: no hacking in it)
            "moved" => return_moved(),
            "home" => "it was asked to use the home folder itself, which its fence never allows",
            _ => "its fence refused to start it",
        };
        let (todo, fix) = if w == "moved" { (MOVED_TODO, None) } else { (todo, fix) };
        health.push(item(&format!("fence-{n}"), &format!("{what} running"), false, &format!("{what} isn't running: {why}. {todo}"), fix));
    }
    // the game itself, the same way (only the kind of refusal comes from the machine)
    if let Some(w) = kv.get("game_error").copied() {
        let why = match w {
            "moved" => format!("{} {}", return_moved(), MOVED_TODO),
            "link" => "one of the folders it needs in the server's folder was replaced with a link to somewhere else (the game can do that; it may be hacked), so its fence won't start it. Reinstall the server's files (on the server's page) to put plain ones back.".to_string(),
            "home" => "it was asked to use the home folder itself, which its fence never allows.".to_string(),
            _ => "its fence won't start it.".to_string(),
        };
        health.push(item("fence-game", "The game running", false, &format!("The game isn't running: {why}"), None));
    }
    health.push(item("logs", "Logs kept in check", get("logs_timer") == "enabled",
        "Nothing trims the server's logs, so they grow until the disk is full. Loner-Strike can trim them once a day.", Some("security")));
    // what the app itself does in the server's folder (uploads, settings): with the game's limits
    // where the machine can (gamelimits), else said here, never only in the log
    let mut items = items;
    if let Ok(l) = crate::gamelimits::of(r) {
        // (2.0 review R-048: an account whose home folder systemd-run can't be given is its own reason)
        let why = if crate::gamelimits::odd_account(r) {
            "The home folder of the account Loner-Strike signs in as has characters the game's limits can't be given (a space, % or the like), so what Loner-Strike does in the server's folder (uploads, settings, edits) runs without them. Sign in as an account whose home folder has only letters, digits and . _ - @ + in its path."
        } else {
            "This machine can't run what Loner-Strike does in the server's folder (uploads, settings, edits) with the game's limits, so that runs without them. It needs systemd 245 or newer (Ubuntu 20.04, Debian 11 and later) and sudo without a password for the user Loner-Strike signs in as."
        };
        items.push(item("applimits", "Loner-Strike's own changes in the sandbox too", l.is_some(), why, None));
    }
    let items: Vec<Value> = items.into_iter().chain(health).collect();
    Ok(json!({"ok": true, "items": items, "user": get("user")}))
}

async fn api_security(UrlPath(id): UrlPath<String>, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>) -> (StatusCode, Json<Value>) {
    // (a GET that only reads the machine: the owner only, like the fixes; the page's
    // X-Panel header only comes with its POSTs)
    if !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    answer(tokio::task::spawn_blocking(move || get(&id).ok_or("That server isn't there any more.".to_string()).and_then(|e| security_items(&e))).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("crashes.theCheckDidntFinish", "The check didn't finish.").en().into())))
}

// ---- Valve's server, ahead of the first bots match --------------------------------------

/// About how much Valve's dedicated server download is (app 90 with cstrike and czero, plus
/// SteamCMD itself): what the first "Let bots play" fetched on the r62 Windows bench.
pub(crate) const BASE_MB: u32 = 1100;

/// Whether Career's "Let bots play" (the map simulator's hidden server) can start without first
/// downloading Valve's server: a server of the player's on this computer to copy, or Valve's
/// download (`.base`, shared with every server the app makes) already whole. The first bots match
/// otherwise downloads about 1 GB and sets the hidden server up, about 15 minutes on the r62
/// Windows bench, with no word before the click (finding 4).
fn base_view(client: &Install, game: &str) -> Value {
    let own = !crate::tools::health::sources(game).is_empty();
    let whole = root_for(client).is_ok_and(|r| base_problem(&r.join(".base"), game).is_none());
    let job = setup::current();
    let getting = job.state == "running" && job.steps.iter().any(|s| s.id == format!("{game}/base-download"));
    json!({"ready": own || whole, "own_server": own, "mb": BASE_MB, "minutes": [10, 20], "getting": getting})
}

#[derive(Deserialize)]
struct BaseQuery {
    #[serde(default)]
    game: Option<String>,
}

fn base_game(q: Option<String>, st: &Shared) -> String {
    q.filter(|g| ["cstrike", "czero"].contains(&g.as_str())).unwrap_or_else(|| st.local_game().map(|g| crate::tools::health::game_folder(&g).to_string()).unwrap_or_else(|| "cstrike".into()))
}

async fn api_base(State(st): State<Shared>, axum::extract::Query(q): axum::extract::Query<BaseQuery>) -> (StatusCode, Json<Value>) {
    let game = base_game(q.game, &st);
    answer(tokio::task::spawn_blocking(move || client(&st).ok_or_else(|| crate::i18n::Msg::new("servers.noGameFound", "Loner-Strike didn't find the game on this computer.").en()).map(|c| base_view(&c, &game))).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("crashes.theCheckDidntFinish", "The check didn't finish.").en())))
}

/// Downloads Valve's server now (setup's job, with its progress), so the first bots match starts
/// in about a minute: offered on Career's home and before the first "Let bots play".
async fn api_base_get(State(st): State<Shared>, headers: HeaderMap, Json(q): Json<BaseQuery>) -> (StatusCode, Json<Value>) {
    if !crate::panel_api::from_panel(&headers) {
        return forbidden();
    }
    let game = base_game(q.game, &st);
    answer(
        tokio::task::spawn_blocking(move || -> Result<Value, String> {
            let c = client(&st).ok_or_else(|| crate::i18n::Msg::new("servers.noGameFound", "Loner-Strike didn't find the game on this computer.").en())?;
            if base_view(&c, &game)["ready"] == json!(true) {
                return Ok(json!({"ok": true, "ready": true}));
            }
            let base = root_for(&c)?.join(".base");
            let g = game.clone();
            let steps = vec![
                setup::server_step(&g, "base-steamcmd", "Getting SteamCMD (Valve's server downloader)", 1.0),
                setup::server_step(&g, "base-download", "Downloading the server from Valve (about 1 GB, the first time only)", 8.0),
            ];
            let job = setup::start_job("server", steps, move |job| {
                job.run(&format!("{g}/base-steamcmd"), || ensure_steamcmd(job))?;
                job.run(&format!("{g}/base-download"), || download_hlds(job, &base, &g))
            })?;
            Ok(json!({"ok": true, "job": job}))
        })
        .await
        .unwrap_or_else(|_| Err(crate::i18n::Msg::new("setup.didntStart", "It didn't start.").en())),
    )
}

// ---- Windows' firewall (winfirewall.rs) ---------------------------------------------------

/// What the player said when the app asked about the firewall rule for this server: "added",
/// "declined" (asked once; Host › the server can still add it).
fn firewall_file(e: &Entry) -> PathBuf {
    e.dir.join("loner-strike-firewall.txt")
}

/// Whether Windows' firewall still has to let this server in: a server of this computer's on
/// Windows that other computers join (every visibility) with no rule for its program. `ask`: the
/// app hasn't asked about it yet (the first Start asks, Host's page offers it after).
fn firewall_view(e: &Entry) -> Value {
    if !cfg!(windows) || e.remote.is_some() || e.kind == "crossover" {
        return json!({"needed": false});
    }
    let exe = e.dir.join(HLDS_WINDOWLESS);
    let has = crate::winfirewall::has_rule(&exe);
    let said = std::fs::read_to_string(firewall_file(e)).unwrap_or_default().trim().to_string();
    json!({"needed": has == Some(false), "unknown": has.is_none(), "ask": has == Some(false) && said.is_empty(), "said": said, "rule": crate::winfirewall::RULE_NAME})
}

/// A program the firewall rule may be for: hlds-windowless.exe or hltv.exe, straight in the folder
/// of a server on this computer from the server list, by an absolute path with no "." or ".." in it.
fn firewall_program_ok(p: &Path) -> bool {
    use std::path::Component;
    let named = p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case(HLDS_WINDOWLESS) || n.eq_ignore_ascii_case("hltv.exe"));
    let plain = p.is_absolute() && !p.components().any(|c| matches!(c, Component::CurDir | Component::ParentDir));
    named && plain && p.parent().is_some_and(|dir| load().iter().any(|e| e.remote.is_none() && e.dir == dir))
}

async fn api_firewall(UrlPath(id): UrlPath<String>, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>) -> (StatusCode, Json<Value>) {
    if !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    answer(tokio::task::spawn_blocking(move || get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en()).map(|e| firewall_view(&e))).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("crashes.theCheckDidntFinish", "The check didn't finish.").en())))
}

#[derive(Deserialize)]
struct FirewallSet {
    /// true: add the rule (Windows' administrator prompt); false: not now (asked, so the first
    /// Start doesn't ask again)
    add: bool,
}

/// Adds the rule for this server's program (and its HLTV's), or notes that the player said not now.
async fn api_firewall_set(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<FirewallSet>) -> (StatusCode, Json<Value>) {
    // (the computer's owner, at the computer: Windows' prompt shows there)
    if !crate::panel_api::from_panel(&headers) || !crate::server::owner(&on, &phone) || phone.is_some() {
        return forbidden();
    }
    answer(
        tokio::task::spawn_blocking(move || -> Result<Value, String> {
            let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
            if !req.add {
                let _ = std::fs::write(firewall_file(&e), "declined\n");
                return Ok(firewall_view(&e));
            }
            let exe = e.dir.join(HLDS_WINDOWLESS);
            let hltv = e.dir.join("hltv.exe");
            // (a rule only ever for a server program of the app's own: in a server folder from its list)
            if ![&exe, &hltv].iter().all(|p| firewall_program_ok(p)) {
                return Err(crate::i18n::Msg::new("firewall.notAServer", "That isn't one of your servers' programs.").en());
            }
            let hltv_name = format!("{} (HLTV)", e.name);
            crate::winfirewall::add_rules(&[(exe.as_path(), e.name.as_str()), (hltv.as_path(), hltv_name.as_str())])?;
            let _ = std::fs::write(firewall_file(&e), "added\n");
            Ok(firewall_view(&e))
        })
        .await
        .unwrap_or_else(|_| Err(crate::i18n::Msg::new("firewall.addFailed", "Windows didn't add the firewall rule. The server still starts; if Windows asks about \"Loner-Strike game server\", that's this server: click Allow.").en())),
    )
}

#[derive(Deserialize)]
struct SecurityFix {
    item: String,
}

async fn api_security_fix(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<SecurityFix>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    answer(
        tokio::task::spawn_blocking(move || -> Result<Value, String> {
            let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
            let r = e.remote.clone().ok_or_else(|| crate::i18n::Msg::new("servers.securityCheckServersLinux", "The security check is for servers on a Linux machine.").en())?;
            let mut last = String::new();
            let run = |script: String, last: &mut String| -> Result<(), String> {
                let code = crate::remote::exec_stream(&r, &format!("{} bash -s", crate::remote::setup_env(&e.id, &e.game)), script.as_bytes(), |l| {
                    if !l.starts_with("@@") && !l.trim().is_empty() {
                        *last = l.trim().chars().take(160).collect();
                    }
                })?;
                if code != 0 {
                    return Err(crate::i18n::Msg::new("servers.didntWorkMachine", "It didn't work on the machine ({{last}}).").arg("last", &last).en());
                }
                Ok(())
            };
            match req.item.as_str() {
                "passwords" => run(crate::remote::SSH_KEYS_ONLY_SH.to_string(), &mut last)?,
                "logs" => crate::remote::logs_now(&r, &e.id, &e.game)?,
                "firewall" => {
                    // (chosen here: closed for every game server on the machine, and remembered)
                    let pre = "sudo -n rm -f /etc/lonerstrike/rcon-open; sudo -n mkdir -p /etc/lonerstrike; sudo -n touch /etc/lonerstrike/rcon-asked\n";
                    let stage = crate::remote::setup_stage("firewall").ok_or_else(|| crate::i18n::Msg::new("servers.isntSomethingAppCan", "That isn't something the app can fix.").en())?;
                    run(stage.replacen("sudo tee /usr/local/sbin/lonerstrike-firewall", &format!("{pre}sudo tee /usr/local/sbin/lonerstrike-firewall"), 1), &mut last)?
                }
                // shared control: set up again (its plain files put back) and started; or restarted
                // into the current sandbox
                "control" => crate::control::agent::install(&e, &crate::setup_api::resources_for(&st)?)?,
                "restart-side" => {
                    let u = crate::control::agent::unit(&e.id);
                    let (code, out) = crate::remote::exec_quick_for(&r, &format!("sudo -n systemctl try-restart {u} {u}-roles"), 60)?;
                    if code != 0 {
                        return Err(crate::i18n::Msg::new("servers.didntWorkMachine", "It didn't work on the machine ({{last}}).").arg("last", out.trim()).en());
                    }
                }
                "security" => run(crate::remote::setup_stage("security").ok_or_else(|| crate::i18n::Msg::new("servers.isntSomethingAppCan", "That isn't something the app can fix.").en())?, &mut last)?,
                "reboot" => {
                    // (never with people on; the game starts again by itself after)
                    if view(&e)["state"] == "running" {
                        if let Some((info, _)) = crate::browser::info(&e.join_address()) {
                            if info.players.saturating_sub(info.bots) > 0 {
                                return Err(crate::i18n::Msg::new("servers.peopleArePlayingRestart", "People are playing on it. Restart the machine when they've left.").en().into());
                            }
                        }
                    }
                    let _ = crate::remote::exec_quick(&r, "sudo -n systemctl reboot");
                    return Ok(json!({"ok": true, "rebooting": true}));
                }
                _ => return Err(crate::i18n::Msg::new("servers.isntSomethingAppCan", "That isn't something the app can fix.").en().into()),
            }
            security_items(&e)
        })
        .await
        .unwrap_or_else(|_| Err(crate::i18n::Msg::new("servers.didntFinish", "It didn't finish.").en().into())),
    )
}

/// The console password, shown: the app window only (never the phone, whose link travels over
/// plain Wi-Fi: the password reaches the whole server).
async fn api_rcon_password(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    let pw = get(&id).and_then(|e| crate::gamesecrets::read(&e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes"), crate::gamesecrets::PANEL_RCON));
    answer(pw.map(|p| json!({"ok": true, "password": p.trim()})).ok_or_else(|| crate::i18n::Msg::new("servers.serverHasNoConsole", "This server has no console password yet.").en()))
}

#[derive(Deserialize)]
struct NewRconPassword {
    #[serde(default)]
    password: Option<String>,
}

/// A new console password: the one given, or a random one. The running server gets it
/// straight away (over the old one), then the file the app and the plugin read it from.
/// The owner's phone only makes a random one and never sees it (whoever knows it has the
/// whole server, and the phone's link travels over plain Wi-Fi).
async fn api_set_rcon_password(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<NewRconPassword>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    let on_phone = on.is_none();
    if on_phone && req.password.is_some() {
        return answer(Err(crate::i18n::Msg::new("servers.typeYourOwnConsole", "Type your own console password on the computer running Loner-Strike. Here you can make a random one.").en().into()));
    }
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
        let pw = match req.password.map(|p| p.trim().to_string()) {
            Some(p) => {
                if !(8..=32).contains(&p.len()) || !p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
                    return Err(crate::i18n::Msg::new("servers.consolePasswordsAre8", "Console passwords are 8 to 32 letters, numbers, - and _.").en().into());
                }
                p
            }
            None => crate::gamesecrets::new_panel_password(),
        };
        // the running server takes it first: if it can't be told, nothing changes (the app
        // would otherwise lose its way in)
        if running(&id) {
            let told = e.rcon().map(|rc| rc.send(&format!("rcon_password \"{pw}\"")).is_ok()).unwrap_or(false);
            if !told {
                return Err(crate::i18n::Msg::new("servers.serverDidntTakeNew", "The server didn't take the new password, so it wasn't changed. Try again, or stop the server and change it then.").en().into());
            }
        }
        let data = e.dir.join(&e.game).join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).map_err(|err| err.to_string())?;
        sys::write_secret(&data.join(crate::gamesecrets::PANEL_RCON), format!("{pw}\n").as_bytes()).map_err(|err| err.to_string())?;
        let _ = std::fs::remove_file(data.join("panel_rcon.txt"));
        // (friends.cfg has it too, for an older plugin)
        crate::gamesecrets::ready_game(&e.dir.join(&e.game));
        forget(&id);
        // on another machine: the file goes up, and the service's copy (read at start) too
        if e.remote.is_some() && e.ready {
            // (noted first: if the machine can't be reached now, the background sync sends
            // the file and writes the service again, and a start does before starting)
            let _ = edit(|l| l.iter_mut().filter(|x| x.id == id).for_each(|x| x.service_stale = true));
            sync(&e, false)?;
            write_service(&e)?;
        }
        Ok(if on_phone { json!({"ok": true}) } else { json!({"ok": true, "password": pw}) })
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

async fn api_console(UrlPath(id): UrlPath<String>) -> Json<Value> {
    Json(match get(&id) {
        Some(e) => json!({"lines": tokio::task::spawn_blocking(move || console(&e)).await.unwrap_or_default()}),
        None => json!({"lines": []}),
    })
}

#[derive(Deserialize)]
struct ConsoleCmd {
    command: String,
}

#[derive(Deserialize, Default)]
struct HintsReq {
    #[serde(default)]
    refresh: bool,
    /// just this setting's current value
    #[serde(default)]
    value: Option<String>,
}

/// The running server's commands and settings, for suggestions while typing in its console,
/// or with `value`, one setting's current value (null for a password or an unknown name).
/// A POST so the page's request carries X-Panel; the owner only (it shows settings' values).
/// The phone gets what its console may send (the helpers' Admin rules), as helpers do.
async fn api_console_hints(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, req: Option<Json<HintsReq>>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    let on_phone = on.is_none();
    let req = req.map(|Json(r)| r).unwrap_or_default();
    let r = tokio::task::spawn_blocking(move || {
        let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
        let rcon = e.rcon().ok_or_else(|| crate::i18n::Msg::new("control.serverIsntSetUp", "The server isn't set up yet.").en())?;
        let fits = |n: &str| !on_phone || crate::control::rules::console_line(crate::control::Role::Admin, n).is_ok();
        if let Some(name) = req.value {
            let name = name.trim();
            let v = if fits(name) { crate::consolehints::value(&id, &rcon, name) } else { None };
            return Ok(json!({"ok": true, "value": v}));
        }
        let refresh = req.refresh;
        crate::consolehints::for_server(&id, &rcon, refresh).map(|items| json!({"ok": true, "items": items.into_iter().filter(|i| fits(&i.n)).collect::<Vec<_>>()}))
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

/// Whether a console line may be sent: one command (no `;` or line breaks), never the
/// console password; from the owner's phone also only what an Admin helper may send
/// (control::rules), since its link travels over plain Wi-Fi.
fn console_check(cmd: &str, on_phone: bool) -> Result<(), String> {
    let cmd = cmd.trim();
    if cmd.is_empty() || cmd.len() > 200 || cmd.chars().any(|c| c.is_control()) {
        return Err(crate::i18n::Msg::new("control.rules.thatCommandCantBeSent", "That command can't be sent.").en().into());
    }
    // (several commands joined with ; are fine at the computer, each one checked: none may set
    // the console password, which would cut the app off from the server; the phone sends one
    // at a time, within the helpers' rules below)
    if on_phone && cmd.contains(';') {
        return Err(crate::i18n::Msg::new("control.rules.oneCommandAtATime", "One command at a time (no ;).").en().into());
    }
    for part in cmd.split(';') {
        // (in any case, quoted, or through another command: amx_cvar rcon_password x)
        if crate::control::rules::names_in(part).iter().any(|w| w.starts_with("rcon_password")) {
            return Err(crate::i18n::Msg::new("control.rules.thatCommandCantBeSent", "That command can't be sent.").en().into());
        }
    }
    if on_phone {
        crate::control::rules::console_line(crate::control::Role::Admin, cmd).map_err(|_| crate::i18n::Msg::new("servers.commandCanOnlySent", "That command can only be sent from the computer running Loner-Strike.").en())?;
    }
    Ok(())
}

/// Any console command, for the server's owner (at the computer, or on their phone within
/// console_check's rules). Helpers have their own route on the sharing listener
/// (control::api_helper_console).
async fn api_console_cmd(UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<ConsoleCmd>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    let cmd = req.command.trim().to_string();
    if let Err(why) = console_check(&cmd, on.is_none()) {
        return answer(Err(why));
    }
    let r = tokio::task::spawn_blocking(move || {
        let e = get(&id).ok_or_else(|| crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en())?;
        let rcon = e.rcon().ok_or_else(|| crate::i18n::Msg::new("control.serverIsntSetUp", "The server isn't set up yet.").en())?;
        // (keys and passwords blanked, as in the console: cvarlist prints them all)
        rcon.send(&cmd).map(|out| json!({"reply": out.lines().map(hide_passwords).collect::<Vec<_>>().join("\n")})).map_err(|_| crate::i18n::Msg::new("consolehints.theServerDidntAnswerCheck", "The server didn't answer. Check that it's running.").en())
    })
    .await
    .unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

#[derive(Deserialize)]
struct ImportReq {
    dir: String,
}

async fn api_import(headers: HeaderMap, Json(req): Json<ImportReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || import(Path::new(&crate::sys::clean_path(&req.dir)))).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
    answer(r)
}

/// The system's folder picker (the app window only).
async fn api_pick_folder(State(st): State<Shared>, headers: HeaderMap, body: Option<Json<Value>>) -> (StatusCode, Json<Value>) {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return answer(Err(crate::i18n::Msg::new("sounds.noWindow", "No window.").en().into())) };
    // the same picker for a server you already run, a game folder, or where servers go
    let title = match body.as_ref().and_then(|Json(b)| b["purpose"].as_str()) {
        Some("servers") => "Pick the folder new servers go in",
        Some("game") => "Pick the Half-Life folder (with cstrike or czero inside)",
        _ => if crate::gamebin::LINUX { "Pick the dedicated server's folder (with hlds_linux)" } else { "Pick the dedicated server's folder (with hlds.exe)" },
    };
    let picked = tokio::task::spawn_blocking(move || app.dialog().file().set_title(title).blocking_pick_folder())
        .await
        .ok()
        .flatten();
    answer(Ok(json!({"dir": picked.and_then(|p| p.into_path().ok()).map(|p| p.to_string_lossy().to_string())})))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/servers", route_get(api_list).post(api_create))
        .route("/api/servers/select", post(api_select))
        .route("/api/servers/:id", post(api_change))
        .route("/api/servers/:id/console", route_get(api_console))
        .route("/api/servers/:id/modes", route_get(api_modes))
        .route("/api/servers/:id/next-steps", route_get(api_next_steps))
        .route("/api/servers/:id/rcon-password", post(api_set_rcon_password))
        .route("/api/servers/base", route_get(api_base))
        .route("/api/servers/base/get", post(api_base_get))
        .route("/api/servers/:id/firewall", route_get(api_firewall).post(api_firewall_set))
        .route("/api/servers/:id/security", route_get(api_security))
        .route("/api/servers/:id/security/fix", post(api_security_fix))
        // a POST, so it carries X-Panel (a plain GET from the page doesn't)
        .route("/api/servers/:id/rcon-password/show", post(api_rcon_password))
        .route("/api/servers/:id/:action", post(api_action))
}

/// The app window and the owner's phone, never the sharing listener: the console (the phone
/// within console_check's rules; helpers have their own in control::share_routes).
pub fn owner_routes() -> Router<Shared> {
    Router::new()
        .route("/api/servers/:id/console/send", post(api_console_cmd))
        .route("/api/servers/:id/console/hints", post(api_console_hints))
}

/// Only for the app window, not the phone link: importing a folder (which can then be
/// started, so it runs whatever hlds.exe is in it), the folder and key pickers, and making
/// a server on another machine.
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/servers/import", post(api_import))
        .route("/api/servers/pick-folder", post(api_pick_folder))
        .route("/api/servers/remote", post(api_create_remote))
        .route("/api/servers/remote/probe", post(api_probe_remote))
        .route("/api/servers/remote/scan", post(crate::adopt::api_scan))
        .route("/api/servers/remote/adopt", post(crate::adopt::api_adopt))
        .route("/api/servers/machines", route_get(api_machines))
        .route("/api/servers/pick-key", post(api_pick_key))
}

// ---- daily restart (Server extras' Schedule tab) ------------------------------------
//
// A running server can restart itself once a day at a set local time, while the app is
// open. Players get a warning 5 minutes and 1 minute before, through gm_extras'
// gm_extraswarn (a fixed command with a number), and once more as it restarts.

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DailyRestart {
    #[serde(default)]
    pub on: bool,
    #[serde(default = "default_restart_hour")]
    pub hour: u8,
    #[serde(default)]
    pub minute: u8,
}

fn default_restart_hour() -> u8 {
    5
}

impl Default for DailyRestart {
    fn default() -> Self {
        DailyRestart { on: false, hour: default_restart_hour(), minute: 0 }
    }
}

impl DailyRestart {
    pub fn time(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

/// "04:30" -> (4, 30)
pub fn parse_time(s: &str) -> Option<(u8, u8)> {
    let (h, m) = s.trim().split_once(':')?;
    if h.is_empty() || h.len() > 2 || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (h, m): (u8, u8) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some((h, m))
}

/// The daily restart of the server in `dir` (the folder with hlds.exe) running `game`.
pub fn restart_of(dir: &Path, game: &str) -> Option<DailyRestart> {
    load().into_iter().find(|e| e.dir == dir && e.game == game).map(|e| e.restart.unwrap_or_default())
}

pub fn set_restart(dir: &Path, game: &str, r: DailyRestart) -> Result<(), String> {
    if get_by_dir(dir, game).is_none() {
        return Err(crate::i18n::Msg::new("crashes.serverIsntMore", "That server isn't there any more.").en().into());
    }
    edit(|l| l.iter_mut().filter(|e| e.dir == dir && e.game == game).for_each(|e| e.restart = Some(r.clone())))?;
    schedule_restarts();
    Ok(())
}

fn get_by_dir(dir: &Path, game: &str) -> Option<Entry> {
    load().into_iter().find(|e| e.dir == dir && e.game == game)
}

/// What to do now (minute of the day) for a restart at `at`: Some(5) and Some(1) warn,
/// Some(0) restarts.
pub fn restart_step(now: u32, at: u32) -> Option<u32> {
    let left = (at + 1440 - now % 1440) % 1440;
    [5, 1, 0].contains(&left).then_some(left)
}

/// (a key for today, minute of the day), local time.
#[cfg(unix)]
fn local_now() -> (u32, u32) {
    // SAFETY: localtime_r only writes into the tm we pass
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        ((tm.tm_year as u32) * 1000 + tm.tm_yday as u32, (tm.tm_hour * 60 + tm.tm_min) as u32)
    }
}

#[cfg(windows)]
fn local_now() -> (u32, u32) {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: GetLocalTime only fills in the struct we pass
    let st = unsafe {
        let mut st: SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut st);
        st
    };
    (st.wYear as u32 * 10000 + st.wMonth as u32 * 100 + st.wDay as u32, st.wHour as u32 * 60 + st.wMinute as u32)
}

/// Starts the one thread that runs every server's daily restart (main.rs, and when a
/// schedule is saved).
/// Servers on this computer kept running from an earlier session (the app quit, or was
/// updated: the Windows installer ends ls-voice) get their voice back, once at launch. Only a
/// server the app starts itself gets it otherwise, and start() leaves one already up alone.
pub fn resume_voice() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(|| {
            for e in load().into_iter().filter(|e| e.remote.is_none() && e.voice.enabled) {
                if !with_runs(|r| r.procs.contains_key(&e.id)) && left_running(&e) {
                    crate::voice::server_started(&e);
                }
            }
        });
    });
}

pub fn schedule_restarts() {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        std::thread::spawn(|| {
            let mut done: std::collections::HashSet<String> = std::collections::HashSet::new();
            loop {
                std::thread::sleep(Duration::from_secs(15));
                let (day, now) = local_now();
                done.retain(|k| k.ends_with(&format!("@{day}")));
                for e in load() {
                    let Some(r) = e.restart.clone().filter(|r| r.on && e.ready) else { continue };
                    let Some(left) = restart_step(now, r.hour as u32 * 60 + r.minute as u32) else { continue };
                    // each step once a day
                    if !done.insert(format!("{}#{left}@{day}", e.id)) || !running(&e.id) {
                        continue;
                    }
                    if left > 0 {
                        if let Some(rcon) = e.rcon() {
                            let _ = rcon.send(&format!("gm_extraswarn {left}"));
                        }
                    } else {
                        let id = e.id.clone();
                        std::thread::spawn(move || restart_now(&id));
                    }
                }
            }
        });
    });
}

fn restart_now(id: &str) {
    if let Some(rcon) = get(id).and_then(|e| e.rcon()) {
        let _ = rcon.send("gm_extraswarn 0");
    }
    std::thread::sleep(Duration::from_secs(3));
    stop(id);
    if let Err(err) = start(id) {
        if err != crate::backup::RESTORING_SERVER {
            with_runs(|r| r.errors.insert(id.to_string(), format!("The daily restart couldn't start it again: {err}")));
        }
    }
}

#[cfg(test)]
mod restart_tests {
    use super::*;

    #[test]
    fn restart_times() {
        assert_eq!(parse_time("05:00"), Some((5, 0)));
        assert_eq!(parse_time(" 4:30 "), Some((4, 30)));
        assert_eq!(parse_time("23:59"), Some((23, 59)));
        for bad in ["24:00", "12:60", "12", "1:5", "ab:cd", "-1:00", "12:00:00", ""] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
        assert_eq!(DailyRestart::default().time(), "05:00");
        let at = 5 * 60;
        assert_eq!(restart_step(at - 5, at), Some(5));
        assert_eq!(restart_step(at - 1, at), Some(1));
        assert_eq!(restart_step(at, at), Some(0));
        assert_eq!(restart_step(at - 3, at), None);
        assert_eq!(restart_step(at + 1, at), None, "after the time: nothing until tomorrow");
        // just after midnight, warnings come the evening before
        assert_eq!(restart_step(1440 - 4, 1), Some(5));
        assert_eq!(restart_step(0, 1), Some(1));
        // servers.json from before schedules existed still loads
        let e: Entry = serde_json::from_str(r#"{"id":"x","name":"x","game":"czero","port":27016,"dir":"/x","kind":"crossover","bottle":null}"#).unwrap();
        assert!(e.restart.is_none());
        let r: DailyRestart = serde_json::from_str(r#"{"on":true}"#).unwrap();
        assert_eq!(r.time(), "05:00");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A join's game name goes into paths (the overlay key's files, the game's start): only one of
    /// the two games, installed here; a name a shared or remote join sent is never taken as a folder
    #[test]
    fn a_joins_game_is_one_of_the_two() {
        let both = vec!["cstrike".to_string(), "czero".to_string()];
        assert_eq!(join_game("cstrike", &both), Ok("cstrike"));
        assert_eq!(join_game("czero", &both), Ok("czero"));
        for bad in ["..\\..", "../..", "cstrike/../..", "", "valve", "CSTRIKE", "czero\\x", "/etc"] {
            assert!(join_game(bad, &both).is_err(), "{bad}");
        }
        assert!(join_game("czero", &["cstrike".to_string()]).is_err(), "not installed here");
    }

    /// The owner's other folders for a Linux server's game: whole plain paths of their own, never a
    /// system folder whole, the home folder or Loner-Strike's own; at most 8
    /// On a real machine (a bench): LS_BENCH_HOST/USER/KEY and a server folder there at
    /// loner-strike/servers/ls-putback-bench with its unit written (setup_api's send-back proof
    /// does that), plus loner-strike/servers/ls-proof-b. A link the game makes to a folder elsewhere
    /// is only offered, never readable; a folder that leads into another server is refused when it's
    /// saved and when the game starts. `cargo test owner_folders_on_a_real_machine -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn owner_folders_on_a_real_machine() {
        use crate::remote::{self, RemoteInfo};
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let mut r = RemoteInfo { host: env("LS_BENCH_HOST"), user: env("LS_BENCH_USER"), key: env("LS_BENCH_KEY").into(), ssh_port: env("LS_BENCH_PORT").parse().unwrap_or(22), host_key: None };
        let (fingerprint, _, _) = remote::probe(&r).unwrap();
        r.host_key = Some(fingerprint);
        let id = "ls-putback-bench";
        let out = |cmd: &str| remote::exec(&r, cmd).unwrap().1.trim().to_string();
        let e: Entry = serde_json::from_value(serde_json::json!({"id": id, "name": id, "game": "cstrike", "dir": std::env::temp_dir(), "port": 27993, "kind": "linux", "remote": r})).unwrap();
        // the owner's maps folder elsewhere, and what a hacked game links to (a folder of the account's
        // outside the home folder, as /opt/... here)
        out("sudo -n mkdir -p /srv/ls-proof-maps /srv/ls-proof-other && sudo -n chown $(id -u):$(id -g) /srv/ls-proof-maps /srv/ls-proof-other && echo map > /srv/ls-proof-maps/m.txt && echo secret > /srv/ls-proof-other/s.txt && sudo -n ln -sfn ~/loner-strike/servers/ls-proof-b /srv/ls-proof-into-b");
        out(&format!("cd ~/{} && ln -sfn /srv/ls-proof-other cstrike/ls-planted && echo planted", remote::server_dir(id)));
        // 1. found at the look: offered (2.0 review R-016: every link out is offered or said), never
        // allowed by this
        let (offered, blocked) = suggested_links(&e).unwrap();
        println!("offered: {offered:?}, blocked: {blocked:?}");
        assert!(offered.contains(&"/srv/ls-proof-other".to_string()) && e.extra_folders.is_empty());
        // and the game, as its unit fences it (no folder allowed), can't read through the link
        let unit = format!("/etc/systemd/system/{}.service", remote::unit(id));
        let jail = out(&format!(r"grep '^ExecStart=' {unit} | sed 's/^ExecStart=//; s| [^ ]*/hlds_linux .*||'"));
        let props = out(&format!(r#"sed -n '/^\[Service\]/,/^\[Install\]/p' {unit} | grep -E '^(NoNewPrivileges|CapabilityBoundingSet|AmbientCapabilities|PrivateTmp|PrivateDevices|Protect[A-Za-z]+|Restrict[A-Za-z]+|LockPersonality|InaccessiblePaths|ReadOnlyPaths|ReadWritePaths)=' | sed "s/^/-p '/; s/$/'/" | tr '\n' ' '"#));
        let as_game = |extra: &str, what: &str| out(&format!("cd ~/{} && sudo -n systemd-run --quiet --pipe --wait --collect --uid=$(id -un) --working-directory=$PWD {props} {jail} {extra} /bin/sh -c {} 2>&1; echo rc=$?", remote::server_dir(id), remote::shell_quote(what)));
        let read = as_game("", "cat cstrike/ls-planted/s.txt");
        assert!(!read.contains("secret"), "the planted link gives nothing: {read}");
        // 2. a folder the owner allows is readable; one that leads into another server isn't, at save...
        assert!(folders_ok_on_machine(&e, &["/srv/ls-proof-maps".into()]).is_ok());
        let into_b = folders_ok_on_machine(&e, &["/srv/ls-proof-into-b".into()]);
        let b_itself = folders_ok_on_machine(&e, &[out("realpath ~/loner-strike/servers/ls-proof-b")]);
        println!("save: {into_b:?} / {b_itself:?}");
        assert!(into_b.is_err() && b_itself.as_ref().is_err_and(|w| w.contains("server's own folder")));
        // ...and at the game's start (lsjail itself), with what's opened
        let ok = as_game("--ro-owner /srv/ls-proof-maps", "cat /srv/ls-proof-maps/m.txt");
        let no = as_game("--ro-owner /srv/ls-proof-into-b --ro-owner $HOME/loner-strike/servers/ls-proof-b", "cat ~/loner-strike/servers/ls-proof-b/cstrike/lsrcon.cfg");
        println!("start: {ok} / {no}");
        assert!(ok.contains("map") && !no.contains("secret-of-b") && no.contains("left out"));
        out(&format!("rm -f ~/{}/cstrike/ls-planted; sudo -n rm -rf /srv/ls-proof-maps /srv/ls-proof-other /srv/ls-proof-into-b", remote::server_dir(id)));
        println!("OWNER FOLDERS PROOF PASSED");
    }

    #[test]
    fn extra_folders_are_the_owners_own() {
        assert_eq!(extra_folders_ok(&["/mnt/maps/".into(), " /srv/cs/maps ".into(), "/mnt/maps".into(), "".into()]), Ok(vec!["/mnt/maps".to_string(), "/srv/cs/maps".to_string()]));
        for bad in ["/", "mnt/maps", "/etc", "/usr", "/var", "/home", "/home/u", "/home/u/loner-strike/servers/other", "/home/u/.ssh", "/mnt/../etc", "/mnt//x", "/mnt/a b", "/mnt/$x", "/mnt/a'b", "/proc/1", "/run/user"] {
            assert!(extra_folders_ok(&[bad.to_string()]).is_err(), "{bad}");
        }
        assert!(extra_folders_ok(&["/home/u/maps".into()]).is_err() && extra_folders_ok(&["/etc/cs/maps".into(), "/srv/a/b".into()]).is_ok());
        assert!(extra_folders_ok(&(0..9).map(|i| format!("/mnt/m{i}")).collect::<Vec<_>>()).is_err());
        let mut c: Change = serde_json::from_value(serde_json::json!({"extra_folders": ["/mnt/maps"], "extra_args": "+x"})).unwrap();
        phone_change(&mut c);
        assert!(c.extra_folders.is_none() && c.extra_args.is_none(), "never from the phone");
    }

    /// 2.0: an update put back on a Linux server's machine leaves the upload record for what it
    /// changed (files and folders), so the next sync checks those again; the rest stays
    #[test]
    fn a_put_back_update_leaves_the_upload_record() {
        let d = std::env::temp_dir().join(format!("ls-forget-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        let mp = d.join(".uploaded.json");
        let m: Manifest = [("motd.txt", (1, 1)), ("addons/a/x.amxx", (2, 2)), ("addons/b.ini", (3, 3)), ("maps/de_x.bsp", (4, 4)), ("addonsx/y", (5, 5))].iter().map(|(k, v)| (k.to_string(), *v)).collect();
        std::fs::write(&mp, serde_json::to_string(&m).unwrap()).unwrap();
        forget_in(&mp, "cstrike", &["cstrike/motd.txt".into(), "cstrike/addons".into(), "swds.dll".into(), "czero/maps/de_x.bsp".into()]);
        let left: Manifest = serde_json::from_str(&std::fs::read_to_string(&mp).unwrap()).unwrap();
        assert_eq!(left.keys().collect::<Vec<_>>(), ["addonsx/y", "maps/de_x.bsp"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// P5 (QA4-F F7): a whole fake server download (the files base_problem checks, 1000 in valve, 3 maps).
    fn fake_base(dir: &Path, game: &str) {
        let (hl, server) = if crate::gamebin::LINUX { ("valve/dlls/hl.so", "dlls/cs.so") } else { ("valve/dlls/hl.dll", "dlls/mp.dll") };
        for f in [HLDS, "valve/gfx.wad", "valve/delta.lst", hl, "valve/liblist.gam"].iter().map(|f| f.to_string()).chain([format!("{game}/liblist.gam"), format!("{game}/{server}")]) {
            let p = dir.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"x").unwrap();
        }
        std::fs::create_dir_all(dir.join("valve/sound")).unwrap();
        for i in 0..1000 {
            std::fs::write(dir.join(format!("valve/sound/s{i}.wav")), b"x").unwrap();
        }
        std::fs::create_dir_all(dir.join(game).join("maps")).unwrap();
        for m in ["de_a", "de_b", "cs_c"] {
            std::fs::write(dir.join(game).join(format!("maps/{m}.bsp")), b"x").unwrap();
        }
    }

    /// What SteamCMD did to the Mac's download: apps 70 and 10 gone, "Success!" anyway.
    fn strip(dir: &Path) {
        let _ = std::fs::remove_dir_all(dir.join("valve"));
        let _ = std::fs::remove_dir_all(dir.join("cstrike/maps"));
    }

    #[test]
    fn a_stripped_server_download_is_never_taken_for_whole() {
        let root = std::env::temp_dir().join(format!("ls-base-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let base = root.join(".base");
        let said = std::sync::Mutex::new(Vec::<String>::new());
        let say = |m: &str| said.lock().unwrap().push(m.to_string());
        // a fresh download that comes out whole
        update_base(&base, "cstrike", &|d: &Path| { fake_base(d, "cstrike"); Ok(()) }, &say).unwrap();
        assert!(base_problem(&base, "cstrike").is_none());
        assert!(base_problem(&base, "czero").is_some(), "another game isn't there");
        // an update that strips it and says it worked: put right (the kept copy on a Mac, a
        // fresh download elsewhere), and never left stripped
        let runs = std::sync::atomic::AtomicUsize::new(0);
        update_base(&base, "cstrike", &|d: &Path| {
            if runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 { strip(d) } else { fake_base(d, "cstrike") }
            Ok(())
        }, &say).unwrap();
        assert!(base_problem(&base, "cstrike").is_none(), "{:?}", base_problem(&base, "cstrike"));
        assert!(!said.lock().unwrap().is_empty());
        // SteamCMD stripping it every time: on a Mac the kept copy comes back; elsewhere the
        // fresh one fails, it says so, and nothing is swapped
        let r = update_base(&base, "cstrike", &|d: &Path| { strip(d); Ok(()) }, &say);
        if cfg!(target_os = "macos") {
            assert!(r.is_ok() && base_problem(&base, "cstrike").is_none());
        } else {
            assert!(r.unwrap_err().contains("incomplete"));
        }
        // no leftovers next to it
        for what in ["kept", "fresh", "old", "stripped"] {
            assert!(!sibling(&base, what).exists(), "{what}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// P5 (QA4-F F5): a server made before 1.0 gets panel_rcon.ini from its own rcon_password
    /// (else a new one), only with Loner-Strike's plugins there, and never over one that's there.
    #[test]
    fn panel_rcon_for_servers_made_before_1_0() {
        let root = std::env::temp_dir().join(format!("ls-panelrcon-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut e: Entry = serde_json::from_str(r#"{"id":"old-one","name":"x","game":"cstrike","port":27016,"dir":"/x","kind":"crossover","bottle":null}"#).unwrap();
        e.dir = root.clone();
        let g = root.join("cstrike");
        let file = g.join("addons/amxmodx/data/gamemodes/panel_rcon.ini");
        std::fs::create_dir_all(&g).unwrap();
        std::fs::write(g.join("server.cfg"), "hostname \"Old\"\nrcon_password \"oldsecret1\"\n").unwrap();
        assert!(!ensure_panel_rcon(&e), "no Loner-Strike plugins: nothing written");
        std::fs::create_dir_all(g.join("addons/amxmodx/plugins")).unwrap();
        std::fs::write(g.join("addons/amxmodx/plugins/gamemodes.amxx"), b"x").unwrap();
        assert!(ensure_panel_rcon(&e));
        assert_eq!(std::fs::read_to_string(&file).unwrap().trim(), "oldsecret1");
        assert!(!ensure_panel_rcon(&e), "there already");
        std::fs::remove_file(&file).unwrap();
        std::fs::write(g.join("server.cfg"), "hostname \"Old\"\n").unwrap();
        assert!(ensure_panel_rcon(&e));
        assert_eq!(std::fs::read_to_string(&file).unwrap().trim().len(), 24);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// B1 (Linux c12, every platform): a server made in this app session was asked for things
    /// (its page) before its first start. The Game kept for it had a made-up password, the start
    /// wrote another to panel_rcon.ini, and the app knocked with the wrong one (Bad Rcon, "remove
    /// the rcon_password line") until it restarted. Now setup writes the file, and a kept Game
    /// follows the file.
    #[test]
    fn b1_a_server_made_this_session_is_controlled_with_its_own_password() {
        let root = std::env::temp_dir().join(format!("ls-b1-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let g = root.join("cstrike");
        let data = g.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(g.join("addons/amxmodx/plugins")).unwrap();
        std::fs::write(g.join("addons/amxmodx/plugins/gamemodes.amxx"), b"x").unwrap();
        let mut e: Entry = serde_json::from_str(r#"{"id":"x","name":"bench test","game":"cstrike","port":27016,"dir":"/x","kind":"linux","bottle":null}"#).unwrap();
        e.dir = root.clone();
        e.id = format!("b1-{}", std::process::id());
        let id = e.id.clone();

        // setup's settings step writes the password file, before anything asks the server
        local_settings(&e, None, "").unwrap();
        let set_up = crate::gamesecrets::read(&data, crate::gamesecrets::PANEL_RCON).expect("setup wrote panel_rcon.ini");
        // (B13: and a bot count, or "Bots play on an empty server" has none to play with)
        assert!(crate::app_api::cfg_values(&data.join("global.cfg")).contains(&("bot_quota".into(), START_BOTS.to_string())));
        std::fs::write(data.join("global.cfg"), "bot_quota \"4\"\n").unwrap();
        local_settings(&e, None, "").unwrap();
        assert_eq!(std::fs::read_to_string(data.join("global.cfg")).unwrap(), "bot_quota \"4\"\n", "a count already there stays");
        assert_eq!(set_up.len(), 24);
        assert!(!ensure_panel_rcon(&e), "the first start keeps setup's password");
        let page = game_for_kept(&id, Game::on_port(&root, "cstrike", e.port, true));
        assert_eq!(page.rcon.password(), set_up);

        // a Game kept before the file was there (a server set up by an older version, or the
        // file gone) follows the file its first start writes
        forget(&id);
        std::fs::remove_file(data.join(crate::gamesecrets::PANEL_RCON)).unwrap();
        let made_up = game_for_kept(&id, Game::on_port(&root, "cstrike", e.port, true)).rcon.password().to_string();
        assert!(ensure_panel_rcon(&e));
        let started = crate::gamesecrets::read(&data, crate::gamesecrets::PANEL_RCON).unwrap();
        assert_ne!(made_up, started);
        let now = game_for(&id, || None).unwrap();
        assert_eq!(now.rcon.password(), started, "the kept Game knocks with the file's password");
        assert!(Arc::ptr_eq(&now, &game_for(&id, || None).unwrap()), "and is kept again (same caches)");
        // a restore (or anything else) writing another: that one from then on
        std::fs::write(data.join(crate::gamesecrets::PANEL_RCON), "Restored-pw-123\n").unwrap();
        assert_eq!(game_for(&id, || None).unwrap().rcon.password(), "Restored-pw-123");
        forget(&id);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// C16: a server made as a copy of your game got your plugins' list (my_plugins.json) but none of
    /// their files and no plugins.ini lines, so it ran without them (and an update then listed
    /// .amxx files it hadn't got). Now the copy gets each listed plugin's .amxx and .sma, what its
    /// plugin pack brought (settings, models), both lists and the plugins.ini block; never over a
    /// file setup installed or one already there that's different, and never a list name it has
    /// no file for. Running the step again (Try again) changes nothing.
    #[test]
    fn a_copy_of_your_game_gets_your_own_plugins() {
        use sha2::Digest;
        let root = std::env::temp_dir().join(format!("ls-ownplug-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let src = root.join("game/cstrike");
        let put = |base: &PathBuf, rel: &str, body: &str| {
            let p = base.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        };
        let sum = |body: &str| format!("{:x}", sha2::Sha256::digest(body.as_bytes()));
        let am = "addons/amxmodx";
        // your game: two plugins of your own (one from source), one from a pack with its settings and
        // model, a name that's Loner-Strike's own, one with no file, and two whose names the new
        // server already has (one setup installed, one something else)
        put(&src, &format!("{am}/data/gamemodes/my_plugins.json"), r#"["mine", "fromsource", "packed", "gm_botchat", "gone", "setupone", "clash"]"#);
        put(&src, &format!("{am}/plugins/mine.amxx"), "MINE");
        put(&src, &format!("{am}/plugins/fromsource.amxx"), "BUILT");
        put(&src, &format!("{am}/scripting/fromsource.sma"), "public plugin_init() {}");
        put(&src, &format!("{am}/plugins/gm_botchat.amxx"), "PLAYERS OLD BUILD");
        put(&src, &format!("{am}/plugins/setupone.amxx"), "YOURS");
        put(&src, &format!("{am}/plugins/clash.amxx"), "YOURS TOO");
        put(&src, &format!("{am}/plugins/packed.amxx"), "PACKED");
        put(&src, &format!("{am}/configs/packed.ini"), "speed 2");
        put(&src, "models/packed/p.mdl", "MODEL");
        put(&src, "sound/shared.wav", "WAV");
        let packs = serde_json::json!([{
            "id": "ab12", "name": "Packed plugin",
            "plugins": ["packed"],
            "files": {
                format!("{am}/plugins/packed.amxx"): sum("PACKED"),
                format!("{am}/configs/packed.ini"): sum("speed 2"),
                "models/packed/p.mdl": sum("MODEL"),
                // (gone from your game since: not in the copy's list)
                "models/packed/gone.mdl": sum("NOT THERE"),
            },
            "uses": {"sound/shared.wav": sum("WAV")},
        }]);
        put(&src, &format!("{am}/data/gamemodes/plugin_packs.json"), &packs.to_string());
        // the new server as setup leaves it: its plugins.ini and the files it installed
        let mut e: Entry = serde_json::from_str(r#"{"id":"x","name":"copy test","game":"cstrike","port":27016,"dir":"/x","kind":"linux","bottle":null}"#).unwrap();
        e.dir = root.join("server");
        e.id = format!("ownplug-{}", std::process::id());
        let g = e.dir.join("cstrike");
        put(&g, &format!("{am}/configs/plugins.ini"), "admin.amxx\r\ngamemodes.amxx\t\t; Loner-Strike\r\n");
        put(&g, &format!("{am}/plugins/gm_botchat.amxx"), "OURS");
        put(&g, &format!("{am}/plugins/setupone.amxx"), "YOURS");
        put(&g, &format!("{am}/plugins/clash.amxx"), "SOMETHING ELSE");
        put(&g, "addons/loner-strike/record.json", &serde_json::json!({"files": {
            format!("{am}/plugins/gm_botchat.amxx"): {"components": ["core"]},
            format!("{am}/plugins/setupone.amxx"): {"components": ["core"]},
        }}).to_string());

        local_settings(&e, Some(&src), "").unwrap();
        let read = |rel: &str| std::fs::read_to_string(g.join(rel)).ok();
        let list = || serde_json::from_str::<Vec<String>>(&read(&format!("{am}/data/gamemodes/my_plugins.json")).unwrap()).unwrap();
        assert_eq!(list(), ["mine", "fromsource", "packed"]);
        assert_eq!(read(&format!("{am}/plugins/mine.amxx")).as_deref(), Some("MINE"));
        assert_eq!(read(&format!("{am}/plugins/fromsource.amxx")).as_deref(), Some("BUILT"));
        assert_eq!(read(&format!("{am}/scripting/fromsource.sma")).as_deref(), Some("public plugin_init() {}"));
        assert_eq!(read(&format!("{am}/plugins/packed.amxx")).as_deref(), Some("PACKED"));
        assert_eq!(read(&format!("{am}/configs/packed.ini")).as_deref(), Some("speed 2"));
        assert_eq!(read("models/packed/p.mdl").as_deref(), Some("MODEL"));
        assert_eq!(read("sound/shared.wav").as_deref(), Some("WAV"));
        // never over setup's files or another file of the same name
        assert_eq!(read(&format!("{am}/plugins/gm_botchat.amxx")).as_deref(), Some("OURS"));
        assert_eq!(read(&format!("{am}/plugins/clash.amxx")).as_deref(), Some("SOMETHING ELSE"));
        // they load in every mode, after what setup wrote
        let ini = read(&format!("{am}/configs/plugins.ini")).unwrap();
        assert!(ini.starts_with("admin.amxx\r\ngamemodes.amxx\t\t; Loner-Strike\r\n"), "{ini}");
        let block: Vec<&str> = ini.lines().skip_while(|l| !l.contains("your own plugins")).skip(1).take_while(|l| !l.starts_with("; ---- end")).collect();
        assert_eq!(block, ["mine.amxx", "fromsource.amxx", "packed.amxx"], "{ini}");
        // the copy's pack list: only what's there as the pack left it
        let carried = crate::pluginpack::load(&g.join(format!("{am}/data/gamemodes")));
        assert_eq!(carried.len(), 1);
        assert_eq!(carried[0].plugins, ["packed"]);
        assert_eq!(carried[0].files.keys().collect::<Vec<_>>(), [&format!("{am}/configs/packed.ini"), &format!("{am}/plugins/packed.amxx"), &"models/packed/p.mdl".to_string()]);
        assert_eq!(carried[0].uses.keys().collect::<Vec<_>>(), ["sound/shared.wav"]);
        // (so the server's backups pack them as yours, and its plugin can't be removed apart from its pack)
        assert_eq!(crate::pluginpack::pack_of(&g.join(format!("{am}/data/gamemodes")), "packed").as_deref(), Some("Packed plugin"));

        // Try again: the same, the block once
        local_settings(&e, Some(&src), "").unwrap();
        assert_eq!(list(), ["mine", "fromsource", "packed"]);
        assert_eq!(read(&format!("{am}/configs/plugins.ini")).unwrap(), ini);

        // a game with none of its own: no list and no block in the copy
        let plain = root.join("plain/cstrike");
        put(&plain, &format!("{am}/data/gamemodes/presets/a.cfg"), "x");
        e.dir = root.join("server2");
        let g2 = e.dir.join("cstrike");
        put(&g2, &format!("{am}/configs/plugins.ini"), "admin.amxx\r\n");
        local_settings(&e, Some(&plain), "").unwrap();
        assert!(!g2.join(format!("{am}/data/gamemodes/my_plugins.json")).exists());
        assert!(!g2.join(format!("{am}/data/gamemodes/plugin_packs.json")).exists());
        assert_eq!(std::fs::read_to_string(g2.join(format!("{am}/configs/plugins.ini"))).unwrap(), "admin.amxx\r\n");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// B3 (c12 Linux build): the app started with no game; a game folder chosen on "No game
    /// found" (or a game found by Look again) becomes the app's game at once, it's kept while it's
    /// found, and let go when its folder is taken off the list and it isn't found any more.
    #[test]
    fn b3_a_game_found_after_the_start_is_the_apps_game_at_once() {
        use std::sync::{OnceLock, RwLock};
        let root = std::env::temp_dir().join(format!("ls-b3-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let hl = root.join("Half-Life");
        std::fs::create_dir_all(hl.join("cstrike")).unwrap();
        let st: Shared = Arc::new(crate::server::AppState {
            current: RwLock::new(None),
            hosts: RwLock::new(vec![]),
            lan_hosts: RwLock::new(vec![]),
            token: RwLock::new(String::new()),
            app: OnceLock::new(),
            phone: Mutex::new(crate::app_api::Phone::default()),
        });
        let found = [Install { hl: hl.clone(), kind: "linux".into(), bottle: None, games: vec!["cstrike".into()], dedicated: false }];
        // (the app's own folder, as Game::new: the backups store set_game points at stays the tests')
        let app = sys::app_dir();
        let pick = || Some(Game::with_app_dir(&hl, "cstrike", &app));
        // still nothing found: nothing changes
        assert!(!refresh_local_with(&st, &[], pick));
        assert!(st.local_game().is_none());
        // the folder chosen: the app's game now
        assert!(refresh_local_with(&st, &found, pick));
        let g = st.local_game().expect("the game counts at once");
        assert_eq!((g.hl.clone(), g.name.as_str()), (hl.clone(), "cstrike"));
        // looked again: the same game, kept
        assert!(!refresh_local_with(&st, &found, || panic!("not picked again")));
        assert!(Arc::ptr_eq(&g, &st.local_game().unwrap()));
        // its folder taken off the list, and not found any more
        assert!(refresh_local_with(&st, &[], || None));
        assert!(st.local_game().is_none());
        forget("local");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A Game kept for `id` as game_for keeps one (the server's page asked for it).
    fn game_for_kept(id: &str, g: Game) -> Arc<Game> {
        GAMES.lock().unwrap().get_or_insert_with(HashMap::new).insert(id.into(), Arc::new(g));
        game_for(id, || None).unwrap()
    }

    /// Shared creatures reach a Linux server with the next upload: creatures.ini and the models
    /// and sounds the app copies into its folder here go up, and come off when they're gone.
    #[test]
    fn shared_creatures_go_up_with_the_server_folder() {
        for key in ["addons/amxmodx/configs/gamemodes/creatures.ini", "models/qa/runner_x.mdl", "sound/qa/x.wav"] {
            assert!(upload_filter(Path::new(key)) && !server_owned(key), "{key}");
        }
    }

    #[test]
    fn console_lines_by_who_sends_them() {
        // anyone: one command, never the console password (in any case, quoted or chained)
        for line in ["status;rcon_password x", "say hi; RCON_PASSWORD x", "RCON_PASSWORD x", "\"rcon_password\" x", "  rcon_password x", "amx_cvar rcon_password x", "amx_cvar \"RCON_password\" x", "alias x \"rcon_password y\"", "status\nquit", ""] {
            assert!(console_check(line, false).is_err(), "computer: {line:?}");
            assert!(console_check(line, true).is_err(), "phone: {line:?}");
        }
        // joined with ; at the computer, each part checked; the phone sends one at a time
        for line in ["status; say hi", "mp_restartgame 1;say back in a sec"] {
            assert!(console_check(line, false).is_ok(), "computer: {line}");
            assert!(console_check(line, true).is_err(), "phone: {line}");
        }
        // the computer: the rest goes
        for line in ["status", "exec server.cfg", "meta list", "sv_downloadurl http://example.com", "say hi"] {
            assert!(console_check(line, false).is_ok(), "computer: {line}");
        }
        // the phone: what an Admin helper may send, no more
        for line in ["status", "say hi", "changelevel de_dust2", "mp_timelimit 30"] {
            assert!(console_check(line, true).is_ok(), "phone: {line}");
        }
        for line in ["exec x.cfg", "meta list", "amxx plugins", "sv_downloadurl http://x", "log on", "localinfo a b", "servercfgfile x.cfg", "motd_write x", "gm_ai_url http://x", "quit", "sv_password x"] {
            assert!(console_check(line, true).is_err(), "phone: {line}");
        }
    }

    /// (2.0 review R-016) Every link out of a server's folder is said after the upgrade: one to a
    /// folder that may be allowed is offered (a file's: the folder it's in), the rest (into the home
    /// folder, a system folder...) are listed as links the game can't follow, never dropped. As found
    /// on the bench for a 1.1 server (the old look found none of these: same disk, home folder)
    #[test]
    fn every_link_out_is_offered_or_said() {
        let found = [
            ("cstrike/models_custom".to_string(), "/srv/fix3/content/models".to_string(), true),
            ("cstrike/maps_custom".to_string(), "/home/fix3b/mymaps".to_string(), true),
            ("cstrike/maps/fy_x.bsp".to_string(), "/home/fix3b/mymaps/fy_x.bsp".to_string(), false),
            ("cstrike/sound/a.wav".to_string(), "/srv/fix3/content/sound/a.wav".to_string(), false),
            ("cstrike/sound/b.wav".to_string(), "/srv/fix3/content/sound/b.wav".to_string(), false),
        ];
        // (what extra_folders_ok and the machine's check let through)
        let candidates: Vec<String> = found.iter().map(|(_, r, d)| link_folder(r, *d)).filter(|f| extra_folders_ok(std::slice::from_ref(f)).is_ok()).collect();
        assert_eq!(candidates, ["/srv/fix3/content/models", "/srv/fix3/content/sound", "/srv/fix3/content/sound"]);
        let (offered, blocked) = sort_links(&found, &["/srv/fix3/content/models".into(), "/srv/fix3/content/sound".into()], &[]);
        assert_eq!(offered, ["/srv/fix3/content/models", "/srv/fix3/content/sound"]);
        assert_eq!(blocked, ["cstrike/maps_custom -> /home/fix3b/mymaps", "cstrike/maps/fy_x.bsp -> /home/fix3b/mymaps/fy_x.bsp"]);
        // one allowed already isn't offered again
        assert_eq!(sort_links(&found, &["/srv/fix3/content/models".into()], &["/srv/fix3/content/models".into()]).0, Vec::<String>::new());
        // many: the first ones, and how many more
        let many: Vec<(String, String, bool)> = (0..25).map(|i| (format!("cstrike/maps/m{i}.bsp"), format!("/home/u/m{i}.bsp"), false)).collect();
        let (_, blocked) = sort_links(&many, &[], &[]);
        assert_eq!((blocked.len(), blocked.last().map(String::as_str)), (LINKS_SAID + 1, Some("and 5 more")));
        assert_eq!(link_folder("/x.bsp", false), "/");
    }

    /// (2.0 review R-014) The fence's refusal of a folder the owner moved, from the unit's script, said
    /// with what to do (lsjail's line as it came on the bench); any other lsjail line isn't this
    #[test]
    fn a_moved_folder_the_fence_wont_follow_is_said_plainly() {
        let said = "@@STEP x\nlsjail: /home/cs/loner-strike/servers/s1 leads to /home/cs/.config, which isn't where it should be [moved:home]\n";
        let then = "then start the server. Until then it keeps its service from the older Loner-Strike.";
        let why = crate::remote::moved_refusal(said, then.into()).unwrap();
        assert!(why.contains("/home/cs/loner-strike/servers/s1 is a link to /home/cs/.config") && why.contains("inside it on the same disk") && why.contains("keeps its service from the older Loner-Strike") && !why.contains("hack"), "{why}");
        assert!(crate::remote::moved_refusal("lsjail: /a leads to /b, which isn't where it should be [inside]\n", then.into()).is_none());
        assert!(crate::remote::moved_refusal("lsjail: /home/cs is the home folder or above it\n", then.into()).is_none());
        assert!(crate::remote::moved_refusal("", then.into()).is_none());
    }

    /// Which folders a game may read: only the owner at the computer changes them (or puts the offered
    /// ones aside); the phone and a co-host's request leave them as they are, the rest goes on
    #[test]
    fn only_the_owner_here_changes_what_a_game_may_read() {
        let asked = || Change { name: Some("n".into()), extra_folders: Some(vec!["/mnt/maps".into()]), dismiss_suggested: Some(true), dismiss_blocked: Some(true), ..Default::default() };
        // the owner at the computer (the app window, or their agent there)
        let mut c = asked();
        owner_here_only(&mut c, true, false);
        assert_eq!((c.extra_folders.as_deref(), c.dismiss_suggested, c.dismiss_blocked), (Some(&["/mnt/maps".to_string()][..]), Some(true), Some(true)));
        // a co-host (shared control), even through the computer's own listener
        for (on_computer, helper) in [(true, true), (false, true)] {
            let mut c = asked();
            owner_here_only(&mut c, on_computer, helper);
            assert!(c.extra_folders.is_none() && c.dismiss_suggested.is_none() && c.dismiss_blocked.is_none() && c.name.is_some(), "{on_computer} {helper}");
        }
        // the owner's phone
        let mut c = asked();
        phone_change(&mut c);
        owner_here_only(&mut c, false, false);
        assert!(c.extra_folders.is_none() && c.dismiss_suggested.is_none() && c.dismiss_blocked.is_none() && c.name.is_some());
    }

    #[test]
    fn the_phone_leaves_the_extra_start_options_alone() {
        let mut req = Change { name: Some("New name".into()), extra_args: Some("+exec evil.cfg".into()), tick_rate: Some(500), ..Default::default() };
        phone_change(&mut req);
        assert_eq!(req.extra_args, None);
        assert_eq!((req.name.as_deref(), req.tick_rate), (Some("New name"), Some(500)), "the rest of the request goes on");
    }

    #[test]
    fn who_may_ask_for_what() {
        // a helper (neither the computer nor the phone): only what their role was let through for
        for a in ["start", "stop", "restart", "join"] {
            assert!(action_allowed(a, false, false), "{a}");
        }
        for a in ["apply-updates", "update", "delete", "rebuild", "retry"] {
            assert!(!action_allowed(a, false, false), "helper: {a}");
        }
        // the owner's phone: running the server and its updates, never rebuilding or deleting
        for a in ["start", "stop", "restart", "join", "apply-updates", "update"] {
            assert!(action_allowed(a, false, true), "phone: {a}");
        }
        for a in ["delete", "rebuild", "retry", "something-new"] {
            assert!(!action_allowed(a, false, true), "phone: {a}");
        }
        // the app window: everything
        for a in ["delete", "rebuild", "retry", "update", "apply-updates", "start"] {
            assert!(action_allowed(a, true, false), "computer: {a}");
        }
    }

    #[test]
    fn manifest_written_only_on_change() {
        let dir = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "manifest-").unwrap();
        let path = dir.join(".uploaded.json");
        let mut now = Manifest::new();
        now.insert("maps/de_x.bsp".into(), (10, 5));
        assert!(save_manifest(&path, None, &now));
        let saved: Manifest = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(!save_manifest(&path, Some(&saved), &now), "nothing changed: not written again");
        let mut later = now.clone();
        later.insert("maps/de_y.bsp".into(), (3, 6));
        assert!(save_manifest(&path, Some(&saved), &later));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn walks_when_changed_or_once_a_minute() {
        let id = "test-due-server";
        assert!(due(id, None), "never walked");
        assert!(!due(id, Some(Instant::now())));
        assert!(due(id, Instant::now().checked_sub(IDLE_CHECK)));
        mark_changed(id);
        assert!(due(id, Some(Instant::now())), "changed lately");
    }

    #[test]
    fn progress_lines() {
        let (f, t) = parse_progress(" Update state (0x61) downloading, progress: 59.91 (542930389 / 906205254)").unwrap();
        assert!((f - 0.5991).abs() < 1e-6);
        assert_eq!(t, "Downloading the server (543 of 906 MB)");
        assert!(parse_progress("Success! App '90' fully installed.").is_none());
    }

    #[test]
    fn servers_sharing_a_linux_machine_get_their_own_ports() {
        let on_box = |id: &str, name: &str, port: u16, host: &str, key: &str| -> Entry {
            serde_json::from_value(json!({"id": id, "name": name, "game": "cstrike", "port": port, "dir": "/tmp/x", "kind": "crossover", "ready": true,
                "remote": {"host": host, "user": "cs", "key": "/k", "ssh_port": 22, "host_key": key}})).unwrap()
        };
        let mut at = on_box("at", "Alone Together", 27015, "178.156.241.180", "SHA256:box");
        let r = |host: &str, key: &str| crate::remote::RemoteInfo { host: host.into(), user: "cs".into(), key: "/k".into(), ssh_port: 22, host_key: Some(key.into()) };
        // the same machine by its host name: 27015 is taken, so 27016
        let named = r("play.lonerstrike.com", "SHA256:box");
        assert_eq!(suggest_remote_port(&named, &[at.clone()], ""), Some(27016));
        assert_eq!(remote_port_free(27015, &named, &[at.clone()], "", None).unwrap_err(), "Port 27015 is already used on this machine by “Alone Together”. Pick another.");
        assert!(remote_port_free(27016, &named, &[at.clone()], "", None).is_ok());
        // what listens there now counts too
        let live: std::collections::BTreeSet<u16> = [27016].into();
        assert!(remote_port_free(27016, &named, &[at.clone()], "", Some(&live)).unwrap_err().contains("another program"));
        assert!(remote_port_free(27020, &named, &[], "", None).is_err(), "27020 is HLTV's");
        // its HLTV port counts; another machine is free; a machine full of servers has none
        at.hltv.enabled = true;
        assert!(machine_ports(&named, &[at.clone()], "").contains(&(27020, "Alone Together".into(), true)));
        assert_eq!(suggest_remote_port(&r("203.0.113.9", "SHA256:other"), &[at.clone()], ""), Some(27015));
        let full: Vec<Entry> = (0..5).map(|i| on_box(&format!("s{i}"), "S", 27015 + i, "178.156.241.180", "SHA256:box")).collect();
        assert_eq!(suggest_remote_port(&named, &full, ""), None);
        // the server itself doesn't count against its own port
        assert!(remote_port_free(27015, &named, &[at.clone()], "at", None).is_ok());
    }

    #[test]
    fn machines_are_listed_once_however_they_are_saved() {
        let on_box = |id: &str, port: u16, host: &str| -> Entry {
            serde_json::from_value(json!({"id": id, "name": id, "game": "cstrike", "port": port, "dir": "/tmp/x", "kind": "crossover", "ready": true,
                "remote": {"host": host, "user": "cs", "key": "/k", "ssh_port": 22, "host_key": "SHA256:box"}})).unwrap()
        };
        let m = machines(&[on_box("a", 27015, "178.156.241.180"), on_box("b", 27016, "play.lonerstrike.com")]);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0]["servers"].as_array().unwrap().len(), 2);
        assert_eq!((m[0]["host"].as_str(), m[0]["user"].as_str()), (Some("178.156.241.180"), Some("cs")));
    }

    #[test]
    fn a_copy_starts_in_its_templates_mode() {
        let modes = vec![("classic".to_string(), "Classic".to_string()), ("war3".into(), "Warcraft 3".into()), ("br".into(), "Battle Royale".into())];
        assert_eq!(start_mode_for("br\n", &modes), "br");
        assert_eq!(start_mode_for("zombie", &modes), "classic", "a mode the copy doesn't have");
        assert_eq!(start_mode_for("", &modes), "classic", "no answer");
    }

    #[test]
    fn only_a_confirmed_machines_fingerprint_is_used_again() {
        let on = |host: &str, port: u16, key: Option<&str>| -> Entry {
            serde_json::from_value(json!({"id": "a", "name": "a", "game": "cstrike", "port": 27015, "dir": "/tmp/x", "kind": "crossover", "ready": true,
                "remote": {"host": host, "user": "cs", "key": "/k", "ssh_port": port, "host_key": key}})).unwrap()
        };
        let here: Entry = serde_json::from_value(json!({"id": "l", "name": "l", "game": "cstrike", "port": 27015, "dir": "/tmp/x", "kind": "crossover", "ready": true})).unwrap();
        let all = [here, on("play.example.com", 22, Some("SHA256:one")), on("play.example.com", 22, Some("SHA256:one")), on("none.example.com", 22, None), on("odd.example.com", 22, Some("MD5:x")), on("two.example.com", 22, Some("SHA256:a")), on("two.example.com", 22, Some("SHA256:b"))];
        assert_eq!(confirmed_key(&all, "play.example.com", 22).as_deref(), Some("SHA256:one"));
        assert_eq!(confirmed_key(&all, " PLAY.example.com., ", 22).as_deref(), Some("SHA256:one"), "as it's typed");
        for (host, port) in [("play.example.com", 2222), ("other.example.com", 22), ("example.com", 22), ("none.example.com", 22), ("odd.example.com", 22), ("two.example.com", 22), ("", 22), (" ", 22)] {
            assert_eq!(confirmed_key(&all, host, port), None, "{host}:{port}");
        }
        assert_eq!(confirmed_key(&[], "play.example.com", 22), None);
    }

    #[test]
    fn machine_addresses_are_tidied() {
        assert_eq!(clean_host("play.lonerstrike.com,"), "play.lonerstrike.com");
        assert_eq!(clean_host("  203.0.113.10 ; "), "203.0.113.10");
        assert_eq!(clean_host("play.example.com."), "play.example.com");
    }

    #[test]
    fn slugs_are_unique() {
        let e = |id: &str| Entry {
            id: id.into(), name: String::new(), game: "cstrike".into(), port: 27015, dir: PathBuf::new(), kind: String::new(),
            bottle: None, visibility: default_visibility(), map: default_map(), maxplayers: 20, ready: true, imported: false, hltv: Default::default(), voice: Default::default(), chatty: Default::default(), botvoice: Default::default(), restart: None, remote: None, setup_with: None, listen_ip: String::new(), extra_args: String::new(), tick_rate: None, bots_when_empty: None, ls_listed: false, public_address: None, web_status: Default::default(), pending_restart: Default::default(), service_stale: false, keep_running: None, notify_joins: None, notify_helpers: None, auto_update: None, own_copies: false, extra_folders: vec![], extra_folders_checked: false, suggested_folders: vec![], blocked_links: vec![], service_problem: String::new(),
        };
        assert_eq!(slug("Friday Night Frags!", &[]), "friday-night-frags");
        assert_eq!(slug("Friday Night Frags", &[e("friday-night-frags")]), "friday-night-frags-2");
        assert_eq!(slug("¿?", &[]), "server");
        assert_eq!(slug("Loner-Strike | Battle Royale | Last Stand", &[]), "loner-strike-battle-royale-last", "never ends in - where it was cut");
        assert!(!slug("sh-aaaaaaaaaaaaaaaaaaaaaaaaaaaa-b", &[]).ends_with('-'));
        assert_eq!(free_port(&[e("a")]), 27016, "the game's 27015 is never handed out");
        let mut b = e("b");
        b.port = 27016;
        assert_eq!(free_port(&[b]), 27017);
    }

    #[test]
    fn public_addresses() {
        let ok = |t: &str| clean_public_address(t).unwrap();
        assert_eq!(ok(""), None);
        assert_eq!(ok("   "), None, "empty clears it");
        assert_eq!(ok(" Play.LonerStrike.com "), Some("play.lonerstrike.com".into()));
        assert_eq!(ok("play.example.com:27016"), Some("play.example.com:27016".into()));
        assert_eq!(ok("play.example.com."), Some("play.example.com".into()));
        assert_eq!(ok("203.0.113.10"), Some("203.0.113.10".into()));
        assert_eq!(ok("203.0.113.10:27015"), Some("203.0.113.10:27015".into()));
        assert_eq!(ok("my-home.duckdns.org:65535"), Some("my-home.duckdns.org:65535".into()));
        assert_eq!(ok("localhost"), Some("localhost".into()));
        let long = format!("{}.com", vec!["a".repeat(60); 5].join("."));
        assert!(long.len() > 253);
        for bad in [
            "http://play.example.com", "https://play.example.com", "play.example.com/join", "play example.com", "play.example.com:0",
            "play.example.com:65536", "play.example.com:", "play.example.com:+1", "play.example.com:27016:1", ":27016", "-play.example.com",
            "play-.example.com", "play..example.com", ".example.com", "1.2.3.999", "1.2.3", "play_x.example.com", "user@play.example.com",
            "play.example.com?x", "[::1]:27015", &"a".repeat(64), &long,
        ] {
            assert_eq!(clean_public_address(bad), Err(PUBLIC_ADDRESS_HELP.to_string()), "{bad}");
        }
    }

    #[test]
    fn connect_addresses() {
        let mut e: Entry = serde_json::from_str(r#"{"id":"x","name":"x","game":"cstrike","port":27016,"dir":"/x","kind":"windows","bottle":null}"#).unwrap();
        assert!(e.public_address.is_none(), "servers.json from before public addresses still loads");
        // on Windows a server that needs Steam is started on the internet adapter (bind_ip)
        if cfg!(windows) {
            assert_eq!(e.bind_ip(), route_ip());
            assert_eq!(launch_args(&e).iter().any(|w| w == "+ip"), route_ip().is_some());
        }
        e.visibility = "lan".into();
        assert_eq!(e.bind_ip(), None, "This network: left to hlds");
        // unset: Join on this computer uses 127.0.0.1, but friends are shown this computer's
        // LAN address, never 127.0.0.1 (linuxfix2-120); unknown only without a real network
        assert_eq!(e.join_address(), "127.0.0.1:27016");
        match crate::lanaddr::lan_ip() {
            Some(ip) => {
                assert_eq!(e.connect(), format!("{ip}:27016"));
                assert_eq!(e.lan_address(), Some(format!("{ip}:27016")));
                assert!(!e.connect().starts_with("127."));
            }
            None => assert_eq!(e.lan_address(), None, "the servers list says lan_unknown"),
        }
        e.listen_ip = "0.0.0.0".into();
        assert_eq!(e.lan_address(), crate::lanaddr::lan_ip().map(|ip| format!("{ip}:27016")), "every address: the LAN one is shown");
        e.listen_ip = "192.168.1.20".into();
        assert_eq!(e.connect(), "192.168.1.20:27016");
        e.public_address = Some("home.example.com".into());
        assert_eq!(e.connect(), "home.example.com:27016");
        assert_eq!(e.join_address(), "192.168.1.20:27016", "a server on this computer is joined directly");
        e.public_address = Some("home.example.com:28000".into());
        assert_eq!(e.connect(), "home.example.com:28000", "a port it names is kept");
        assert_eq!(e.public_at(27020).as_deref(), Some("home.example.com:27020"));

        e.listen_ip.clear();
        e.public_address = None;
        e.port = 27015;
        e.remote = serde_json::from_value(serde_json::json!({"host": "203.0.113.10", "key": "/k"})).unwrap();
        assert_eq!(e.connect(), "203.0.113.10:27015");
        assert_eq!(e.join_address(), "203.0.113.10:27015");
        assert_eq!(e.public_at(27020), None);
        e.public_address = Some("play.lonerstrike.com".into());
        assert_eq!(e.connect(), "play.lonerstrike.com", "27015 is the game's usual port: left off");
        assert_eq!(e.join_address(), "play.lonerstrike.com");
        e.port = 27017;
        assert_eq!(e.connect(), "play.lonerstrike.com:27017");
        // saved and loaded again
        let back: Entry = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
        assert_eq!(back.public_address.as_deref(), Some("play.lonerstrike.com"));
    }

    #[test]
    fn listing_flags() {
        let mut e = Entry {
            id: "x".into(), name: "x".into(), game: "cstrike".into(), port: 27016, dir: PathBuf::new(), kind: String::new(),
            bottle: None, visibility: "lan".into(), map: "de_dust2;quit".into(), maxplayers: 99, ready: true, imported: false, hltv: Default::default(), voice: Default::default(), chatty: Default::default(), botvoice: Default::default(), restart: None, remote: None, setup_with: None, listen_ip: String::new(), extra_args: String::new(), tick_rate: None, bots_when_empty: None, ls_listed: false, public_address: None, web_status: Default::default(), pending_restart: Default::default(), service_stale: false, keep_running: None, notify_joins: None, notify_helpers: None, auto_update: None, own_copies: false, extra_folders: vec![], extra_folders_checked: false, suggested_folders: vec![], blocked_links: vec![], service_problem: String::new(),
        };
        let a = launch_args(&e).join(" ");
        assert!(a.contains("-nomaster") && a.contains("+sv_lan 1") && a.contains("+maxplayers 32") && a.contains("+map de_dust2") && !a.contains("quit"));
        e.visibility = "listed".into();
        let a = launch_args(&e).join(" ");
        assert!(!a.contains("-nomaster") && a.contains("+sv_lan 0") && a.contains("-port 27016"));
    }

    #[test]
    fn bots_on_an_empty_server() {
        let mut e: Entry = serde_json::from_str(r#"{"id":"x","name":"x","game":"cstrike","port":27016,"dir":"/nonexistent-ls","kind":"windows","bottle":null,"visibility":"unlisted"}"#).unwrap();
        assert!(!bots_when_empty(&e), "existing unlisted servers keep waiting for a human");
        assert!(!launch_args(&e).join(" ").contains("bot_join_after_player"));
        e.visibility = "listed".into();
        assert!(bots_when_empty(&e), "listed: on unless the host turned it off");
        // never a start option (game.cfg sets it back on every map): friends.cfg has it
        assert!(!launch_args(&e).join(" ").contains("bot_join_after_player"));
        e.bots_when_empty = Some(false);
        assert!(!bots_when_empty(&e));
        e.visibility = "lan".into();
        e.bots_when_empty = Some(true);
        assert!(bots_when_empty(&e));
        assert!(extra_args("+bot_join_after_player 1").is_err(), "set by the app");
        // the setting is kept, and left out of servers.json while unset
        assert!(serde_json::to_string(&e).unwrap().contains("\"bots_when_empty\":true"));
        e.bots_when_empty = None;
        assert!(!serde_json::to_string(&e).unwrap().contains("bots_when_empty"));
    }

    #[test]
    fn netcode_defaults() {
        let a = netcode_args(&[], "", false, None).join(" ");
        assert_eq!(a, "+sys_ticrate 300 +sv_maxupdaterate 101 +sv_minupdaterate 30 +sv_maxrate 100000 +sv_minrate 25000");
        assert!(netcode_args(&[], "", true, None).join(" ").ends_with("-pingboost 1"), "Linux only");
        assert!(netcode_args(&[], "", false, Some(500)).join(" ").starts_with("+sys_ticrate 500 "), "the host's pick");
        assert!(netcode_args(&[], "", false, Some(77)).join(" ").starts_with("+sys_ticrate 300 "), "not one of the choices: the default");
        let typed: Vec<String> = ["+sys_ticrate".into(), "1000".into()].to_vec();
        assert!(!netcode_args(&typed, "", false, Some(500)).join(" ").contains("sys_ticrate"), "typed in the extra options wins");
        // the host's own values win: extra start options and server.cfg
        let extra: Vec<String> = ["+sys_ticrate", "1000", "-pingboost", "3"].iter().map(|s| s.to_string()).collect();
        let a = netcode_args(&extra, "sv_maxrate \"50000\"\n// sv_minrate 1\n", true, None).join(" ");
        assert!(!a.contains("sys_ticrate") && !a.contains("pingboost") && !a.contains("sv_maxrate"));
        assert!(a.contains("+sv_minrate 25000"), "a commented-out line isn't a setting");
        // in the full command line, before the host's extra options
        let mut e: Entry = serde_json::from_str(r#"{"id":"x","name":"x","game":"cstrike","port":27016,"dir":"/nonexistent-ls","kind":"windows","bottle":null}"#).unwrap();
        e.extra_args = "+sv_maxupdaterate 60".into();
        let a = launch_args(&e).join(" ");
        assert!(a.contains("+sys_ticrate 300") && !a.contains("+sv_maxupdaterate 101") && a.ends_with("+sv_maxupdaterate 60") && !a.contains("pingboost"));
    }

    #[test]
    fn extra_start_options() {
        assert_eq!(extra_args("  -pingboost 2   +sv_gravity 600 ").unwrap(), ["-pingboost", "2", "+sv_gravity", "600"]);
        assert!(extra_args("").unwrap().is_empty());
        assert!(extra_args("+map de_dust2").is_err(), "the app sets the map");
        assert!(extra_args("+RCON_PASSWORD x").is_err());
        assert!(extra_args("+say $(reboot)").is_err());
        assert!(extra_args("+say \"hi\"").is_err());
        assert!(extra_args("hello").is_err(), "starts with - or +");
        assert!(extra_args("+port 27030").is_err(), "the app sets the port");
    }

    #[test]
    fn sync_records() {
        // the machine's own files never go up from this computer's copy
        assert!(server_owned("banned.cfg") && server_owned("listip.cfg") && server_owned("addons/amxmodx/logs/L1106.log"));
        assert!(!server_owned("addons/amxmodx/configs/plugins.ini") && !server_owned("maps/de_dust2.bsp"));
        // a record from before (whole seconds) still matches the same file
        assert!(same_file(&(10, 1_700_000_000), &(10, 1_700_000_000_123_456_789)));
        assert!(!same_file(&(10, 1_700_000_000), &(11, 1_700_000_000_123_456_789)));
        assert!(!same_file(&(10, 1_700_000_000_000_000_001), &(10, 1_700_000_000_000_000_002)), "two saves in one second");
    }

    #[test]
    fn machine_kept_files_are_never_sent_or_removed() {
        for k in ["addons/amxmodx/configs/users.ini", "addons/amxmodx/data/gamemodes/gags.txt", "addons/amxmodx/data/gamemodes/favorites.txt",
                  "addons/amxmodx/data/gamemodes/hidden_maps.txt", "addons/amxmodx/data/gamemodes/recent.txt", "addons/amxmodx/data/gamemodes/stats.json",
                  "addons/amxmodx/data/gamemodes/seen.json", "addons/amxmodx/data/gamemodes/reports.log.reading", "addons/amxmodx/data/gamemodes/chat.log"] {
            assert!(server_owned(k), "{k}");
        }
        assert!(!server_owned("addons/amxmodx/data/gamemodes/global.cfg") && !server_owned("addons/amxmodx/data/gamemodes/addons.txt"));
        // an old record still lists files that are the machine's own now: they're not "gone"
        let mut old = Manifest::new();
        old.insert("addons/amxmodx/configs/users.ini".into(), (5, 1));
        old.insert("addons/amxmodx/data/gamemodes/gags.txt".into(), (5, 1));
        old.insert("maps/de_old.bsp".into(), (5, 1));
        old.insert("maps/de_x.bsp".into(), (5, 1));
        let mut now = Manifest::new();
        now.insert("maps/de_x.bsp".into(), (6, 2));
        now.insert("addons/amxmodx/configs/plugins-gmaddons.ini".into(), (1, 1));
        let (changed, gone) = plan_sync(Send::Changes, Some(&old), &now);
        assert_eq!(gone, vec!["maps/de_old.bsp".to_string()]);
        assert!(changed.contains("maps/de_x.bsp") && changed.contains("addons/amxmodx/configs/plugins-gmaddons.ini"));
        // everything again after Valve's update: not the settings, not what the plugin writes
        let (changed, gone) = plan_sync(Send::AllButData, Some(&old), &now);
        assert!(gone.is_empty() && changed.contains("maps/de_x.bsp") && !changed.contains("addons/amxmodx/configs/plugins-gmaddons.ini"));
        // a map cycle at the game folder's root is read as it's needed
        assert!(!needs_restart("mapcycle.txt") && !needs_restart("motd.txt"));
        assert!(needs_restart("maps/de_x.bsp") && needs_restart("addons/amxmodx/plugins/x.amxx") && !needs_restart("maps/de_x.nav"));
    }

    /// A round-end track turned off on a server's Sounds page (moved into the off folder in the
    /// copy here): the machine's playing copy goes, the off one goes up; turned on again, back
    #[test]
    fn round_music_off_follows_to_the_machine() {
        let on = "sound/roundsound/t_win/a.mp3".to_string();
        let off = "sound/roundsound/t_win/off/a.mp3".to_string();
        let mut old = Manifest::new();
        old.insert(on.clone(), (5, 1));
        old.insert("maps/de_x.bsp".into(), (5, 1));
        let mut now = Manifest::new();
        // (a move keeps the file's size and time)
        now.insert(off.clone(), (5, 1));
        now.insert("maps/de_x.bsp".into(), (5, 1));
        let (changed, gone) = plan_sync(Send::Changes, Some(&old), &now);
        assert_eq!(gone, vec![on.clone()], "the machine doesn't keep playing it");
        assert_eq!(changed.into_iter().collect::<Vec<_>>(), vec![off.clone()]);
        let (changed, gone) = plan_sync(Send::Changes, Some(&now), &old);
        assert_eq!((changed.into_iter().collect::<Vec<_>>(), gone), (vec![on], vec![off]));
        assert!(upload_filter(Path::new("sound/roundsound/t_win/off/a.mp3")) && !server_owned("sound/roundsound/t_win/off/a.mp3"));
    }

    /// After Valve's update everything goes up again but the machine's settings: Loner-Strike's
    /// dictionaries go too (2.0.0 left them out with the settings, and the official servers showed
    /// raw keys for every message), and the record lists only what went, so a setting that never
    /// went up isn't taken for being there
    #[test]
    fn all_but_data_sends_the_dictionaries_and_records_what_went() {
        let mut old = Manifest::new();
        old.insert("addons/amxmodx/data/gamemodes/global.cfg".into(), (5, 1));
        let mut now = Manifest::new();
        now.insert("addons/amxmodx/data/gamemodes/global.cfg".into(), (6, 2));
        now.insert("addons/amxmodx/data/gamemodes/new_setting.cfg".into(), (3, 2));
        now.insert("addons/amxmodx/data/lang/loner_en.txt".into(), (9, 2));
        now.insert("addons/amxmodx/data/lang/loner_pl.txt".into(), (9, 2));
        now.insert("addons/amxmodx/plugins/gm_pubserver.amxx".into(), (7, 2));
        let (changed, gone) = plan_sync(Send::AllButData, Some(&old), &now);
        assert!(gone.is_empty());
        let mut sent: Vec<&str> = changed.iter().map(String::as_str).collect();
        sent.sort();
        assert_eq!(sent, ["addons/amxmodx/data/lang/loner_en.txt", "addons/amxmodx/data/lang/loner_pl.txt", "addons/amxmodx/plugins/gm_pubserver.amxx"]);
        let rec = recorded_after(Some(&old), &now, &changed);
        // what went, as it is here; a setting kept on the machine, as the record knew it; a new
        // setting that didn't go isn't recorded, so the next sync sends it
        assert_eq!(rec.get("addons/amxmodx/data/lang/loner_pl.txt"), Some(&(9, 2)));
        assert_eq!(rec.get("addons/amxmodx/data/gamemodes/global.cfg"), Some(&(5, 1)));
        assert_eq!(rec.get("addons/amxmodx/data/gamemodes/new_setting.cfg"), None);
        let (next, _) = plan_sync(Send::Changes, Some(&rec), &now);
        assert!(next.contains("addons/amxmodx/data/gamemodes/new_setting.cfg") && next.contains("addons/amxmodx/data/gamemodes/global.cfg"));
        assert!(!next.contains("addons/amxmodx/data/lang/loner_en.txt") && !next.contains("addons/amxmodx/plugins/gm_pubserver.amxx"));
    }

    /// A record from 2.0.0 that lists the dictionaries it never sent: they leave it once
    #[test]
    fn dictionaries_leave_a_2_0_0_record_once() {
        let dir = std::env::temp_dir().join(format!("ls-langonce-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mp = dir.join(".uploaded.json");
        let mut m = Manifest::new();
        m.insert("addons/amxmodx/data/lang/loner_en.txt".into(), (9, 2));
        m.insert("addons/amxmodx/data/lang/loner_pl.txt".into(), (9, 2));
        m.insert("addons/amxmodx/plugins/gamemodes.amxx".into(), (7, 2));
        std::fs::write(&mp, serde_json::to_string(&m).unwrap()).unwrap();
        resend_dictionaries_once(&mp, "cstrike");
        let after: Manifest = serde_json::from_str(&std::fs::read_to_string(&mp).unwrap()).unwrap();
        assert_eq!(after.keys().collect::<Vec<_>>(), ["addons/amxmodx/plugins/gamemodes.amxx"]);
        // sent and recorded again: a later sync leaves them in the record
        std::fs::write(&mp, serde_json::to_string(&m).unwrap()).unwrap();
        resend_dictionaries_once(&mp, "cstrike");
        let again: Manifest = serde_json::from_str(&std::fs::read_to_string(&mp).unwrap()).unwrap();
        assert_eq!(again.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The first sync after 1.1.0, with the record it kept: what 1.2 doesn't send any more (a
    /// host's own Reunion, lsrcon.cfg) stays on the machine; what's really gone here goes, and a
    /// secret file's old name only together with its new one going up
    #[test]
    fn first_sync_after_1_1_0_keeps_the_machines_files() {
        let root = std::env::temp_dir().join(format!("ls-sync110-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let g = root.join("cstrike");
        let files = ["addons/reunion/reunion_mm_i386.so", "addons/reunion/reunion.cfg", "addons/Reunion/README.txt", "reunion.cfg", "lsrcon.cfg", "server.cfg", "maps/de_x.bsp",
                     "addons/amxmodx/plugins/gamemodes.amxx", "addons/amxmodx/data/gamemodes/panel_rcon.txt", "addons/amxmodx/data/gamemodes/friends.json"];
        for f in files {
            let p = g.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "x").unwrap();
        }
        // .uploaded.json as 1.1.0 wrote it: every one of them, and a map deleted here since
        let mut record = serde_json::Map::new();
        for f in files.iter().copied().chain(["maps/de_deleted.bsp"]) {
            record.insert(f.into(), json!([1, 1_763_000_000_123_456_789u64]));
        }
        let old: Manifest = serde_json::from_str(&Value::Object(record).to_string()).unwrap();
        let e: Entry = serde_json::from_str(&json!({"id": "x", "name": "x", "game": "cstrike", "port": 27016, "dir": root, "kind": "linux", "bottle": null}).to_string()).unwrap();
        migrate_local_secrets(&e);
        let (changed, gone) = plan_sync(Send::Changes, Some(&old), &current_files(&e));
        assert_eq!(gone, vec!["addons/amxmodx/data/gamemodes/friends.json".to_string(), "addons/amxmodx/data/gamemodes/panel_rcon.txt".into(), "maps/de_deleted.bsp".into()]);
        for new in ["panel_rcon.ini", "friends.ini"] {
            assert!(changed.contains(&format!("addons/amxmodx/data/gamemodes/{new}")), "{new} goes up (before anything is removed)");
        }
        assert!(changed.iter().all(|k| !k.to_lowercase().contains("reunion") && k != "lsrcon.cfg"));
        // gone from the copy here too (an update's clean-up): the machine's still stays
        std::fs::remove_file(g.join("reunion.cfg")).unwrap();
        std::fs::remove_dir_all(g.join("addons/reunion")).unwrap();
        assert_eq!(plan_sync(Send::Changes, Some(&old), &current_files(&e)).1, gone);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// While a bot brain update hasn't reached the machine, only settings go up, and the record
    /// moves on for those alone (the plugins go up once the update is in)
    #[test]
    fn held_sync_sends_settings_only() {
        let mut old = Manifest::new();
        old.insert("addons/amxmodx/plugins/gamemodes.amxx".into(), (5, 1));
        old.insert("addons/amxmodx/data/gamemodes/global.cfg".into(), (5, 1));
        old.insert("addons/amxmodx/data/gamemodes/old.cfg".into(), (5, 1));
        old.insert("maps/de_old.bsp".into(), (5, 1));
        let mut now = Manifest::new();
        now.insert("addons/amxmodx/plugins/gamemodes.amxx".into(), (6, 2));
        now.insert("addons/amxmodx/plugins/gm_new.amxx".into(), (6, 2));
        now.insert("addons/amxmodx/data/gamemodes/global.cfg".into(), (6, 2));
        let (mut changed, mut gone) = plan_sync(Send::Changes, Some(&old), &now);
        let m = held_back(Some(&old), &now, &mut changed, &mut gone).unwrap();
        assert_eq!(changed.into_iter().collect::<Vec<_>>(), vec!["addons/amxmodx/data/gamemodes/global.cfg".to_string()]);
        assert_eq!(gone, vec!["addons/amxmodx/data/gamemodes/old.cfg".to_string()]);
        assert_eq!(m.get("addons/amxmodx/data/gamemodes/global.cfg"), Some(&(6, 2)));
        assert_eq!(m.get("addons/amxmodx/plugins/gamemodes.amxx"), Some(&(5, 1)), "still the old one there");
        assert!(!m.contains_key("addons/amxmodx/plugins/gm_new.amxx") && m.contains_key("maps/de_old.bsp") && !m.contains_key("addons/amxmodx/data/gamemodes/old.cfg"));
        // after the update, the next sync sends the rest
        let (changed, gone) = plan_sync(Send::Changes, Some(&m), &now);
        assert!(changed.contains("addons/amxmodx/plugins/gm_new.amxx") && changed.contains("addons/amxmodx/plugins/gamemodes.amxx") && gone == vec!["maps/de_old.bsp".to_string()]);
        // no record yet: nothing is noted
        let (mut changed, mut gone) = (now.keys().cloned().collect(), vec![]);
        assert!(held_back(None, &now, &mut changed, &mut gone).is_none() && changed.len() == 1);
    }

    /// A server name of 63 bytes of UTF-8 (Steam's limit) reaches friends.cfg's quoted hostname
    /// and friends.ini whole; a longer one is cut between characters
    #[test]
    fn server_names_up_to_63_bytes() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "names-").unwrap();
        let name = format!("Café {}", "x".repeat(57)); // 6 + 57 = 63 bytes
        assert_eq!(name.len(), 63);
        write_join(&dir, &name, "", false, false).unwrap();
        let cfg = std::fs::read_to_string(dir.join("friends.cfg")).unwrap();
        assert!(cfg.contains(&format!("hostname \"{name}\"\n")), "{cfg}");
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("friends.ini")).unwrap()).unwrap();
        assert_eq!(saved["name"], name.as_str());
        write_join(&dir, &format!("{name}é\"; quit"), "", false, false).unwrap();
        assert!(std::fs::read_to_string(dir.join("friends.cfg")).unwrap().contains(&format!("hostname \"{name}\"\n")), "cut whole, nothing after the quote");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn friends_cfg_list_line() {
        let cfg = "// Written by Loner-Strike\nhostname \"A\"\nbot_join_after_player 0\n";
        assert_eq!(with_list_line(cfg, false), cfg, "never listed: left alone");
        let on = with_list_line(cfg, true);
        assert_eq!(on, format!("{cfg}ls_list 1\n"));
        assert_eq!(with_list_line(&on, true), on, "the same twice");
        let off = with_list_line(&on, false);
        assert_eq!(off, format!("{cfg}ls_list 0\n"), "taken off: it says so");
        assert_eq!(with_list_line(&with_bots_line(&on, false), true).matches("ls_list").count(), 1);
    }

    #[test]
    fn friends_cfg_bots_line() {
        assert_eq!(with_bots_line("", true), "// Written by Loner-Strike\nbot_join_after_player 0\n");
        let cfg = "// Written by Loner-Strike's Friends tab\nhostname \"A\"\nsv_password \"\"\nbot_join_after_player 0\n";
        let off = with_bots_line(cfg, false);
        assert_eq!(off, "// Written by Loner-Strike's Friends tab\nhostname \"A\"\nsv_password \"\"\nbot_join_after_player 1\n");
        assert_eq!(with_bots_line(&off, false), off, "the same twice");
        assert_eq!(off.matches("bot_join_after_player").count(), 1);
    }

    #[test]
    fn friends_cfg_creature_lines_by_host() {
        let cfg = "// Written by Loner-Strike\nhostname \"A\"\n";
        let on = with_creature_lines(cfg, 128);
        assert_eq!(on, format!("{cfg}ls_creature_max 128\nls_creature_adaptive 1\n"));
        assert_eq!(with_creature_lines(&on, 128), on, "the same twice");
        assert_eq!(with_creature_lines(&on, 24).matches("ls_creature_max").count(), 1);
        let mac: Entry = serde_json::from_str(r#"{"id":"x","name":"x","game":"cstrike","port":27016,"dir":"/x","kind":"crossover","bottle":null}"#).unwrap();
        let win: Entry = serde_json::from_str(r#"{"id":"x","name":"x","game":"cstrike","port":27016,"dir":"/x","kind":"windows","bottle":null}"#).unwrap();
        assert_eq!(creature_cap(&mac), CREATURES_CROSSOVER);
        assert_eq!(creature_cap(&win), CREATURES_NATIVE);
    }

    /// The engine install as an update runs it, on a copy of a server: `LS_ENGINE_TEST_DIR=<a
    /// copy> cargo test -- --ignored engine_install_on_a_copy` (network: the pinned downloads).
    /// Our ReHLDS goes in, the files it replaced are kept in .valve-engine (the first time only).
    #[test]
    #[ignore]
    fn engine_install_on_a_copy() {
        use sha2::Digest;
        let dir = PathBuf::from(std::env::var("LS_ENGINE_TEST_DIR").expect("LS_ENGINE_TEST_DIR"));
        let sum = |p: &Path| -> String { sha2::Sha256::digest(std::fs::read(p).unwrap()).iter().map(|b| format!("{b:02x}")).collect() };
        let kept_before = dir.join(".valve-engine/swds.dll").is_file().then(|| sum(&dir.join(".valve-engine/swds.dll")));
        let engine_before = sum(&dir.join("swds.dll"));
        install_engine(&setup::Quiet, &dir, "cstrike", true).unwrap();
        let file = setup::fetch::download(setup::foundation::REHLDS.url, Some(setup::foundation::REHLDS.sha256), "ReHLDS", &setup::Quiet).unwrap();
        let tmp = setup::TempDir::new().unwrap();
        setup::fetch::unpack(&file, &tmp.0).unwrap();
        assert_eq!(sum(&dir.join("swds.dll")), sum(&tmp.0.join("bin/win32/swds.dll")), "our ReHLDS is in");
        let kept = sum(&dir.join(".valve-engine/swds.dll"));
        match kept_before {
            Some(k) => assert_eq!(kept, k, "the kept engine stays as it was"),
            None => assert_eq!(kept, engine_before, "the replaced engine is kept"),
        }
        assert!(dir.join("cstrike/addons/amxmodx/modules/reapi_amxx.dll").is_file());
        assert!(!std::fs::read_to_string(dir.join("cstrike/addons/metamod/plugins.ini")).unwrap_or_default().contains("relocalizebugfix"));
        // Reunion: its library, loaded first, and a salted reunion.cfg kept from then on
        let linux = crate::gamebin::LINUX;
        assert!(dir.join("cstrike").join(crate::reunion::dll(linux)).is_file());
        assert!(std::fs::read_to_string(dir.join("cstrike/addons/metamod/plugins.ini")).unwrap().starts_with(&crate::reunion::plugins_line(linux)));
        let cfg = std::fs::read_to_string(dir.join("cstrike/reunion.cfg")).unwrap();
        let salt = crate::reunion::salt_in(&cfg).unwrap();
        install_engine(&setup::Quiet, &dir, "cstrike", true).unwrap();
        assert_eq!(crate::reunion::salt_in(&std::fs::read_to_string(dir.join("cstrike/reunion.cfg")).unwrap()), Some(salt), "the same salt: the same IDs");
    }

    /// "Allow players with their own copy of the game": on puts Reunion first in plugins.ini with
    /// our reunion.cfg, off takes only its line out (the salt stays); someone's own reunion.cfg
    /// that isn't safe refuses it, at a start too, and their own line stays through an update; no plugins.ini is an error when turning it on
    #[test]
    fn reunion_on_and_off_on_this_computer() {
        let root = std::env::temp_dir().join(format!("ls-reunion-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (g, reu) = (root.join("cstrike"), root.join("reu"));
        let linux = crate::gamebin::LINUX;
        std::fs::create_dir_all(reu.join("addons/reunion")).unwrap();
        std::fs::write(reu.join(crate::reunion::dll(linux)), b"lib").unwrap();
        std::fs::create_dir_all(&g).unwrap();
        assert!(set_reunion(&g, Some(&reu), false).is_err(), "no Metamod: said, nothing done");
        assert_eq!(set_reunion(&g, None, true).unwrap().len(), 1);
        std::fs::create_dir_all(g.join("addons/metamod")).unwrap();
        let ini = g.join("addons/metamod/plugins.ini");
        std::fs::write(&ini, "linux addons/amxmodx/dlls/amxmodx_mm_i386.so\n").unwrap();
        assert!(set_reunion(&g, Some(&reu), false).unwrap().is_empty());
        assert!(std::fs::read_to_string(&ini).unwrap().starts_with(&crate::reunion::plugins_line(linux)));
        assert!(g.join(crate::reunion::dll(linux)).is_file());
        let salt = crate::reunion::salt_in(&std::fs::read_to_string(g.join("reunion.cfg")).unwrap()).unwrap();
        assert!(set_reunion(&g, None, true).unwrap().is_empty());
        assert_eq!(std::fs::read_to_string(&ini).unwrap(), "linux addons/amxmodx/dlls/amxmodx_mm_i386.so\n");
        assert_eq!(crate::reunion::salt_in(&std::fs::read_to_string(g.join("reunion.cfg")).unwrap()), Some(salt), "kept for next time");
        let ours = std::fs::read_to_string(g.join("reunion.cfg")).unwrap();
        // the setting on before (ours is there) and off now: an update takes a line left over out
        std::fs::write(&ini, format!("{}\n", crate::reunion::plugins_line(linux))).unwrap();
        set_reunion(&g, None, false).unwrap();
        assert!(!std::fs::read_to_string(&ini).unwrap().contains("reunion_mm"));
        // a start puts ours back as it should be; with the setting off it's never looked at
        let mut e: Entry = serde_json::from_str(&json!({"id": "x", "name": "x", "game": "cstrike", "port": 27016, "dir": root, "kind": "windows", "bottle": null, "ready": true}).to_string()).unwrap();
        let edited = ours.replace("cid_RevEmu = 2", "cid_RevEmu = 1");
        std::fs::write(g.join("reunion.cfg"), &edited).unwrap();
        check_own_copies(&e).unwrap();
        assert_eq!(std::fs::read_to_string(g.join("reunion.cfg")).unwrap(), edited);
        e.own_copies = true;
        check_own_copies(&e).unwrap();
        assert_eq!(std::fs::read_to_string(g.join("reunion.cfg")).unwrap(), ours);
        // the owner's own unsafe reunion.cfg: refused with nothing changed, at a start too
        let theirs = "cid_RevEmu = 1\nSteamIdHashSalt = 0\n";
        std::fs::write(g.join("reunion.cfg"), theirs).unwrap();
        let before = std::fs::read(&ini).unwrap();
        let why = set_reunion(&g, Some(&reu), false).unwrap_err();
        assert!(why.contains("cid_RevEmu = 2") && why.contains("SteamIdHashSalt"), "{why}");
        assert_eq!(std::fs::read(&ini).unwrap(), before);
        assert!(check_own_copies(&e).is_err());
        assert_eq!(std::fs::read_to_string(g.join("reunion.cfg")).unwrap(), theirs);
        // one in the server's root, or Reunion's own folder: checked the same
        std::fs::remove_file(g.join("reunion.cfg")).unwrap();
        std::fs::write(root.join("reunion.cfg"), theirs).unwrap();
        assert!(check_own_copies(&e).is_err() && set_reunion(&g, Some(&reu), false).is_err());
        assert!(!g.join("reunion.cfg").exists(), "ours isn't put over it");
        std::fs::write(g.join("reunion.cfg"), &ours).unwrap();
        check_own_copies(&e).unwrap();
        std::fs::write(g.join("addons/reunion/reunion.cfg"), theirs).unwrap();
        assert!(check_own_copies(&e).is_err());
        std::fs::remove_file(g.join("addons/reunion/reunion.cfg")).unwrap();
        std::fs::write(g.join("reunion.cfg"), theirs).unwrap();
        // with the setting off, their own line and file stay through an update, and it starts
        e.own_copies = false;
        let own = format!("{}\nlinux addons/amxmodx/dlls/amxmodx_mm_i386.so\n", crate::reunion::plugins_line(linux));
        std::fs::write(&ini, &own).unwrap();
        set_reunion(&g, None, false).unwrap();
        assert_eq!(std::fs::read_to_string(&ini).unwrap(), own);
        check_own_copies(&e).unwrap();
        // ... but what isn't safe in it is said on its page, and nothing is changed
        let v = own_reunion_view(&e);
        assert_eq!(v["state"], "unsafe");
        assert!(v["settings"].as_array().unwrap().iter().any(|s| s == "cid_RevEmu = 2"), "{v}");
        assert_eq!(std::fs::read_to_string(g.join("reunion.cfg")).unwrap(), theirs);
        std::fs::write(g.join("reunion.cfg"), &ours).unwrap();
        assert_eq!(own_reunion_view(&e), json!({"state": "safe"}));
        std::fs::write(g.join("reunion.cfg"), theirs).unwrap();
        // not with our setting on (that refuses it), nor with no line
        assert!(own_reunion_view(&Entry { own_copies: true, ..e.clone() }).is_null());
        assert_eq!(own_reunion_state(true, || Err("x".into())), json!({"state": "unknown"}));
        assert!(own_reunion_state(false, || Err("x".into())).is_null());
        // turning the setting off by hand takes it out
        set_reunion(&g, None, true).unwrap();
        assert!(!std::fs::read_to_string(&ini).unwrap().contains("reunion_mm"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The owner claim: only the code's SHA-256 goes on the server (as the plugin's hash_string
    /// writes it), the answer is taken in once and its file removed (an empty one too)
    /// Admins' passwords only ever go in "_pw" (a private userinfo key), and every
    /// friends.cfg the app writes pins amx_password_field to it, whatever was there
    #[test]
    fn owner_password_key_is_pinned() {
        assert!(PASSWORD_FIELD.starts_with('_') && CLAIM_KEY.starts_with('_'));
        let edited = "// mine\nhostname \"X\"\namx_password_field \"pw\"\nAMX_PASSWORD_FIELD setinfo\n";
        let out = with_password_field_line(edited);
        assert_eq!(out.matches("amx_password_field").count() + out.matches("AMX_PASSWORD_FIELD").count(), 1);
        assert!(out.ends_with("amx_password_field \"_pw\"\n") && out.contains("hostname \"X\""));
        assert_eq!(with_password_field_line(&out), out, "the same twice");
        let dir = std::env::temp_dir().join(format!("ls-pwfield-{}", std::process::id()));
        write_join(&dir, "S", "", false, false).unwrap();
        assert!(std::fs::read_to_string(dir.join("friends.cfg")).unwrap().contains("amx_password_field \"_pw\""));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// What a Join put in the game's config.cfg goes; the player's own _pw for another server,
    /// and everything else, stays as it is
    #[test]
    fn join_secrets_leave_config_cfg() {
        let old: std::collections::HashSet<String> = ["OldStanding12345".to_string()].into();
        let cfg = b"name \"J\xe4ger\"\r\nsetinfo \"_lsclaim\" \"abc\"\r\nSETINFO _pw OldStanding12345\r\nsetinfo \"_vgui_menus\" \"1\"\r\n";
        let out = without_join_secrets(cfg, &old).unwrap();
        assert_eq!(out, b"name \"J\xe4ger\"\r\nsetinfo \"_vgui_menus\" \"1\"\r\n".to_vec());
        assert_eq!(without_join_secrets(&out, &old), None);
        assert_eq!(without_join_secrets(b"setinfo \"_pw\" \"mine\"\n", &old), None);
    }

    #[test]
    fn owner_claim_hashed_and_taken_in_once() {
        assert_eq!(claim_hash("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let (code, hash) = new_claim();
        assert_eq!(code.len(), 24);
        assert_eq!(hash, claim_hash(&code));
        assert!(!hash.contains(&code) && hash.len() == 64);
        assert_ne!(new_claim().0, code, "a new code every time");
        assert_eq!(parse_claimed("VALVE_1:0:42\tMe\n"), Some(ClaimState::Claimed("VALVE_1:0:42".into())));
        assert_eq!(parse_claimed("-\twrong code\n"), Some(ClaimState::Refused("wrong code".into())));
        assert_eq!(parse_claimed(""), None);
        assert_eq!(parse_claimed("\n"), None);

        let root = std::env::temp_dir().join(format!("ls-claim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (hl, app) = (root.join("srv"), root.join("app"));
        std::fs::create_dir_all(hl.join("cstrike/addons/amxmodx/data/gamemodes")).unwrap();
        std::fs::create_dir_all(hl.join("cstrike/addons/amxmodx/configs")).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        let g = Game::with_app_dir(&hl, "cstrike", &app);
        let answer = g.dir.join(OWNER_CLAIMED);
        // nothing waiting: the status read leaves it alone
        std::fs::write(&answer, "VALVE_1:0:42\tMe\n").unwrap();
        poll_claim(&g);
        assert!(answer.exists());
        set_claim(&g.data, Some(ClaimState::Waiting(Instant::now())));
        poll_claim(&g);
        assert!(!answer.exists(), "taken in once");
        assert_eq!(claim_of(&g.data), Some(ClaimState::Claimed("VALVE_1:0:42".into())));
        // on the list, with no standing access: the next Join's code is for that ID alone
        let users = std::fs::read_to_string(hl.join("cstrike/addons/amxmodx/configs/users.ini")).unwrap_or_default();
        assert!(!users.contains("VALVE_") && !g.data.join(crate::gamesecrets::OWNER_PASSWORDS).exists());
        assert_eq!(crate::admins::claimed_owners(&g.data), vec!["VALVE_1:0:42".to_string()]);
        assert_eq!(claim_file("abc", &crate::admins::claimed_owners(&g.data)), "abc\nVALVE_1:0:42\n");
        assert_eq!(claim_file("abc", &[]), "abc\n");
        // the same ID again: fine. Another one: not taken in
        set_claim(&g.data, Some(ClaimState::Waiting(Instant::now())));
        std::fs::write(&answer, "VALVE_1:0:42\tMe\n").unwrap();
        poll_claim(&g);
        assert_eq!(claim_of(&g.data), Some(ClaimState::Claimed("VALVE_1:0:42".into())));
        set_claim(&g.data, Some(ClaimState::Waiting(Instant::now())));
        std::fs::write(&answer, "VALVE_1:0:99\tOther\n").unwrap();
        poll_claim(&g);
        assert_eq!(claim_of(&g.data), Some(ClaimState::Refused(OTHER_ID.into())));
        assert_eq!(crate::admins::claimed_owners(&g.data), vec!["VALVE_1:0:42".to_string()]);
        // someone's wrong code while it waits: the right one after it is still taken in
        set_claim(&g.data, Some(ClaimState::Waiting(Instant::now())));
        std::fs::write(&answer, "-\twrong code\n").unwrap();
        poll_claim(&g);
        assert!(matches!(claim_of(&g.data), Some(ClaimState::Waiting(_))));
        std::fs::write(&answer, "VALVE_1:0:42\tMe\n").unwrap();
        poll_claim(&g);
        assert_eq!(claim_of(&g.data), Some(ClaimState::Claimed("VALVE_1:0:42".into())));
        assert!(!answer.exists());
        // a refusal is noted; an empty answer is only removed
        set_claim(&g.data, Some(ClaimState::Waiting(Instant::now())));
        std::fs::write(&answer, "-\ttoo late\n").unwrap();
        poll_claim(&g);
        assert_eq!(claim_of(&g.data), Some(ClaimState::Refused("too late".into())));
        set_claim(&g.data, Some(ClaimState::Waiting(Instant::now())));
        std::fs::write(&answer, "").unwrap();
        poll_claim(&g);
        assert!(!answer.exists());
        assert!(matches!(claim_of(&g.data), Some(ClaimState::Waiting(_))));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A machine that was away when the app opened is tried again in the same session
    #[test]
    fn secret_files_are_tried_again() {
        assert!(secrets_retry_due(None, false));
        assert!(!secrets_retry_due(Some(Duration::from_secs(5)), false), "not on every status read");
        assert!(secrets_retry_due(Some(Duration::from_secs(120)), false));
        assert!(secrets_retry_due(Some(Duration::from_secs(5)), true), "a start");
    }

    #[test]
    fn relocalizebugfix_taken_out() {
        let ini = b"win32 addons\\amxmodx\\dlls\\amxmodx_mm.dll\r\nwin32 addons\\relocalizebugfix\\relocalizebugfix_mm.dll\r\n; mine\xff\r\n";
        assert_eq!(without_relocalizebugfix(ini).unwrap(), b"win32 addons\\amxmodx\\dlls\\amxmodx_mm.dll\r\n; mine\xff\r\n".to_vec());
        assert!(without_relocalizebugfix(b"win32 addons\\amxmodx\\dlls\\amxmodx_mm.dll\r\n").is_none());
    }

    #[test]
    fn pending_restart_kept() {
        let mut e: Entry = serde_json::from_str(r#"{"id":"x","name":"x","game":"cstrike","port":27016,"dir":"/x","kind":"windows","bottle":null}"#).unwrap();
        assert!(e.pending_restart.is_clear());
        assert!(!serde_json::to_string(&e).unwrap().contains("pending_restart"), "left out while nothing waits");
        e.pending_restart.options = true;
        e.pending_restart.sounds = true;
        e.pending_restart.sounds_map = "de_dust2".into();
        let back: Entry = serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
        assert_eq!(back.pending_restart, e.pending_restart);
        assert_eq!(back.pending_restart.view(), json!({"files": false, "options": true, "hltv": false, "sounds": true}));
        // a list saved with the plain flag still loads
        let old: Entry = serde_json::from_str(r#"{"id":"x","name":"x","game":"cstrike","port":27016,"dir":"/x","kind":"windows","bottle":null,"pending_restart":true}"#).unwrap();
        assert!(old.pending_restart.files && !old.pending_restart.options);
    }

    /// r62 finding 2: hlds.exe's windowless copy differs from it only in the subsystem (windowed
    /// to console); a console program stays one, and what isn't a Windows program is left alone.
    #[test]
    fn windowless_hlds_is_hlds_marked_as_a_console_program() {
        let pe = |magic: u16, subsystem: u16| {
            let mut b = vec![0u8; 0x200];
            b[..2].copy_from_slice(b"MZ");
            b[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
            b[0x80..0x84].copy_from_slice(b"PE\0\0");
            b[0x98..0x9a].copy_from_slice(&magic.to_le_bytes());
            b[0x98 + 68..0x98 + 70].copy_from_slice(&subsystem.to_le_bytes());
            b
        };
        for magic in [0x10b, 0x20b] {
            let gui = pe(magic, 2);
            let cui = console_subsystem(&gui).unwrap();
            assert_eq!(cui, pe(magic, 3));
            assert_eq!(gui.iter().zip(&cui).filter(|(a, b)| a != b).count(), 1, "one byte changes");
            assert_eq!(console_subsystem(&cui).unwrap(), cui);
        }
        assert!(console_subsystem(&pe(0x10b, 1)).is_none(), "a driver isn't touched");
        assert!(console_subsystem(&pe(0x999, 2)).is_none());
        assert!(console_subsystem(b"#!/bin/sh\n").is_none());
        assert!(console_subsystem(&[]).is_none());
        let mut short = pe(0x10b, 2);
        short[0x3c..0x40].copy_from_slice(&0xffffu32.to_le_bytes());
        assert!(console_subsystem(&short).is_none());
    }

    /// On Windows, a real hlds.exe (LS_HLDS_EXE): the copy is made next to it, is a console program,
    /// and runs from an ssh session (no window station; hlds.exe itself exits there at once).
    #[test]
    #[ignore]
    #[cfg(windows)]
    fn windowless_hlds_copy_of_a_real_server() {
        let dir = PathBuf::from(std::env::var("LS_HLDS_DIR").unwrap());
        let copy = windowless_hlds(&dir);
        assert_eq!(copy, dir.join(HLDS_WINDOWLESS));
        let b = std::fs::read(&copy).unwrap();
        assert_eq!(console_subsystem(&b).unwrap(), b);
        // made again only when hlds.exe changes
        let t = std::fs::metadata(&copy).unwrap().modified().unwrap();
        std::thread::sleep(Duration::from_millis(1100));
        windowless_hlds(&dir);
        assert_eq!(std::fs::metadata(&copy).unwrap().modified().unwrap(), t);
    }

    #[test]
    fn paths_and_cfg() {
        let p = Path::new("/Users/x/Library/Application Support/CrossOver/Bottles/Steam/drive_c/HLDS/hlds.exe");
        assert_eq!(windows_path(p).unwrap(), "C:\\HLDS\\hlds.exe");
        assert_eq!(bottle_of(p).unwrap(), "Steam");
        let cfg = "hostname \"My \"Server\"\nsv_password secret // comment\nsv_passwordx 1\n";
        assert_eq!(cfg_value(cfg, "hostname").unwrap(), "My \"Server");
        assert_eq!(cfg_value(cfg, "sv_password").unwrap(), "secret");
    }

    #[test]
    fn console_hides_passwords() {
        assert_eq!(hide_passwords(r#"rcon 350334764 "6QO7jG8" quit"#), r#"rcon 350334764 "••••" quit"#);
        assert_eq!(hide_passwords(r#"sv_password "abc""#), r#"sv_password "••••""#);
        assert_eq!(hide_passwords("Connection to Steam servers successful."), "Connection to Steam servers successful.");
    }

    #[test]
    fn filters() {
        assert!(content_filter(Path::new("maps/de_x.bsp")) && content_filter(Path::new("halflife.wad")) && content_filter(Path::new("sound/a/b.wav")));
        assert!(!content_filter(Path::new("addons/amxmodx/x.amxx")) && !content_filter(Path::new("dlls/mp.dll")) && !content_filter(Path::new("sub/x.wad")));
        assert!(settings_filter(Path::new("presets/a.cfg")) && !settings_filter(Path::new("plugin_packs.json")) && !settings_filter(Path::new("panel_rcon.txt")) && !settings_filter(Path::new("friends.json")));
        // (the own plugins' list comes with their files: plugins::carry)
        assert!(!settings_filter(Path::new("my_plugins.json")));
        for f in ["panel_rcon.ini", "friends.ini", "owner_claim.ini", "owner_claimed.ini", "owner_passwords.ini", "reunion.cfg"] {
            assert!(!settings_filter(Path::new(f)), "{f}");
        }
        // a template's history stays with it
        for f in ["stats.json", "seen.json", "reports.json", "chat.log", "matches.json", "regulars.ini", "lastmap_people.txt"] {
            assert!(!settings_filter(Path::new(f)), "{f}");
        }
        assert!(settings_filter(Path::new("gags.txt")) && settings_filter(Path::new("favorites.txt")));
        // (your game's Career-only recorder marker: a server made from it records the map simulator's runs)
        assert!(!settings_filter(Path::new("simrec_career.ini")));
    }

    #[test]
    fn console_hides_the_apps_own_checks() {
        let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let got = without_polls(l(&["Rcon from 127.0.0.1:34335:", "rcon 352348701 \"x\" gm_status", "[TFR] Tyler : ace haha", "rcon 1 \"x\" amxx plugins"]), "127.0.0.1", &|_| false);
        // a server started on the network adapter: the app knocks from there (and from
        // 127.0.0.1 in older lines of the same log); someone else's RCON stays
        assert_eq!(without_polls(l(&["Rcon from 192.168.1.20:5000:", "Rcon from 127.0.0.1:1:", "Rcon from 10.0.0.9:7:"]), "192.168.1.20", &|_| false), l(&["Rcon from 10.0.0.9:7:"]));
        assert_eq!(got, l(&["[TFR] Tyler : ace haha", "rcon 1 \"x\" amxx plugins"]));
        // the console suggestions' lists and setting lookups; a real command stays
        let got = without_polls(l(&["Rcon from 127.0.0.1:2:", "rcon 5 \"x\" cmdlist", "Rcon from 127.0.0.1:3:", "rcon 6 \"x\" amx_help 11", "Rcon from 127.0.0.1:4:", "rcon 7 \"x\" mp_roundtime", "Rcon from 127.0.0.1:5:", "rcon 8 \"x\" changelevel de_inferno"]), "127.0.0.1", &|n| n == "mp_roundtime");
        // a one-word command someone typed stays
        let typed = without_polls(l(&["Rcon from 127.0.0.1:9:", "rcon 9 \"x\" status"]), "127.0.0.1", &|n| n == "mp_roundtime");
        assert_eq!(typed, l(&["rcon 9 \"x\" status"]));
        assert_eq!(got, l(&["rcon 8 \"x\" changelevel de_inferno"]));
    }
}
