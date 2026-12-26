//! One game folder (czero or cstrike) and the Game Mode Menu plugin inside it.
//! Live state over RCON, the commands the panel may send, and the health check. Maps and pictures are in maps.rs, the map store in
//! gamebanana.rs, playing with friends in sharing.rs.

use crate::gamebanana::MapStore;
use crate::rcon::{latin1, Rcon, RconError};
use crate::sharing::Sharing;
use crate::sys;
use regex::Regex;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Commands the panel may send. Everything else is refused.
const ALLOWED: &[&str] = &[
    "gm_mode", "gm_map", "gm_set", "gm_addon", "gm_addonset", "gm_restartmap", "gm_bots", "gm_match",
    "gm_player", "gm_nav", "gm_pause", "gm_team", "gm_preset", "gm_presetsave", "gm_presetdel", "gm_pos",
    "gm_crash", "gm_do", "gm_announce", "gm_votemode", "gm_order",
];

/// The overlay's orders to your bots (gm_order <userid> <order>): said for you in team chat, as
/// if typed (gm_botchat_ask), in the words the bots understand (misc:botCommands)
pub const ORDERS: &[(&str, &str)] = &[("follow", "follow me"), ("hold", "wait here"), ("gob", "go b"), ("goa", "go a"), ("save", "save your gun"), ("awp", "drop me an awp"), ("fallback", "fall back")];

/// The console line for an order from the overlay (None: not a userid, or not an order)
pub fn order_line(args: &[String]) -> Option<String> {
    let (uid, key) = (args.first()?, args.get(1)?);
    if uid.is_empty() || uid.len() > 6 || !uid.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let text = ORDERS.iter().find(|(k, _)| k == key)?.1;
    Some(format!("gm_botchat_ask {uid} \"{text}\" team"))
}
/// (the panel compares the key, game.offline, so keep it when changing the text)
fn offline() -> crate::i18n::Msg {
    crate::i18n::Msg::new("game.offline", "No game is loaded. Start one from Play.")
}
/// The game is open but its console didn't answer this time
fn no_answer() -> crate::i18n::Msg {
    crate::i18n::Msg::new("game.noAnswer", "The game didn't answer in time. It may be busy (a map loading, bots joining) or not hosting a map right now. Try again in a moment.")
}
const BAD_PASSWORD: &str = "The game didn't accept Loner-Strike's console password. Restart the map once.";

/// Why a command failed: the request was wrong (HTTP 400) or the game didn't take it (503).
#[derive(Debug)]
pub enum CmdError {
    Bad(String),
    Game(String),
}

/// A value worked out at most once per `ttl`: callers arriving while it's being worked
/// out wait for that answer instead of asking again (the app window, every phone and
/// the join notifier all poll the same game).
pub struct Recent<T> {
    ttl: Duration,
    value: Mutex<Option<(Instant, u64, T)>>,
    /// held while the value is worked out
    turn: Mutex<()>,
    /// bumped by clear(), so an answer begun before a change isn't kept after it
    generation: AtomicU64,
}

impl<T: Clone> Recent<T> {
    pub const fn new(ttl: Duration) -> Self {
        Recent { ttl, value: Mutex::new(None), turn: Mutex::new(()), generation: AtomicU64::new(0) }
    }

    fn fresh(&self) -> Option<T> {
        let gen = self.generation.load(Ordering::SeqCst);
        let v = self.value.lock().unwrap_or_else(|e| e.into_inner());
        v.as_ref().filter(|(at, g, _)| *g == gen && at.elapsed() < self.ttl).map(|(_, _, t)| t.clone())
    }

    pub fn get_or(&self, f: impl FnOnce() -> T) -> T {
        if let Some(v) = self.fresh() {
            return v;
        }
        let _turn = self.turn.lock().unwrap_or_else(|e| e.into_inner());
        // someone else may have just worked it out while this one waited
        if let Some(v) = self.fresh() {
            return v;
        }
        let gen = self.generation.load(Ordering::SeqCst);
        let v = f();
        *self.value.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), gen, v.clone()));
        v
    }

    /// Forgets the value (something changed it): the next caller asks again.
    pub fn clear(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        *self.value.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// Is the game open on this computer? (a process search: not on every state check)
pub(crate) fn game_open() -> bool {
    static OPEN: Recent<bool> = Recent::new(Duration::from_secs(5));
    OPEN.get_or(sys::game_running)
}

/// Splits lsrcon's reply from the status file sent after it in the same command.
const FILE_MARK: &str = "\n@@LS-STATUS-FILE@@\n";

pub struct Game {
    pub hl: PathBuf,
    pub name: String,
    pub dir: PathBuf,
    pub(crate) data: PathBuf,
    /// The app's own folder (records, caches)
    pub(crate) app: PathBuf,
    pub(crate) rcon: Arc<Rcon>,
    pub(crate) maps_cache: Arc<Mutex<Option<Vec<Value>>>>,
    pub store: Arc<MapStore>,
    pub sharing: Arc<Sharing>,
    /// The game's UDP port: 27015, or another for a second dedicated server
    pub port: u16,
    /// A dedicated server (not the game's own listen server)
    pub dedicated: bool,
    /// On another machine: how to reach it, and its game folder there (files the plugin
    /// writes, like status.json, are fetched from it)
    pub remote: Option<(crate::remote::RemoteInfo, String)>,
    /// The last state(), shared by everyone asking within a second
    status: Recent<Value>,
}

impl Game {
    pub fn new(hl: &Path, name: &str) -> Game {
        Game::on_port(hl, name, crate::sharing::GAME_PORT, false)
    }

    /// A game or dedicated server answering on `port`. They all share the app's
    /// one playit.gg agent.
    pub fn on_port(hl: &Path, name: &str, port: u16, dedicated: bool) -> Game {
        let app = sys::app_dir();
        // first run: bring over what the old Python panel knew
        if let Some(old) = sys::old_panel_dir() {
            for f in ["installed_maps.json", "map_sources.json"] {
                sys::adopt(&old.join(f), &app.join(f));
            }
        }
        let mut g = Game::with_app_dir(hl, name, &app);
        g.port = port;
        g.dedicated = dedicated;
        if dedicated {
            g.store = Arc::new(MapStore::new_server(hl, &g.dir, &app, g.maps_cache.clone()));
        }
        g.rcon = Arc::new(Rcon::new(g.rcon.password().to_string(), port));
        g.sharing = Sharing::global(&app, &g.data, port);
        g
    }

    pub fn with_app_dir(hl: &Path, name: &str, app: &Path) -> Game {
        let dir = hl.join(name);
        let data = dir.join("addons/amxmodx/data/gamemodes");
        let _ = std::fs::create_dir_all(crate::localdata::join(app, "cache"));
        // The plugin reads the same file, so both sides share the RCON password. A game
        // without Loner-Strike (never set up, or removed) gets nothing written into it: the
        // file is written once it's set up (ensure_password_file)
        // (a dedicated server never takes this made-up one: its file is written by its setup or
        // before its start, and servers::game_for swaps in what the file says: B1)
        let pw = crate::gamesecrets::read(&data, crate::gamesecrets::PANEL_RCON).unwrap_or_else(crate::gamesecrets::new_panel_password);
        let rcon = Arc::new(Rcon::new(pw, 27015));
        let maps_cache = Arc::new(Mutex::new(None));
        let store = Arc::new(MapStore::new(hl, &dir, app, maps_cache.clone()));
        let sharing = Arc::new(Sharing::new(app, &data, crate::sharing::GAME_PORT));
        Game { hl: hl.to_path_buf(), name: name.into(), dir, data, app: app.to_path_buf(), rcon, maps_cache, store, sharing, port: crate::sharing::GAME_PORT, dedicated: false, remote: None, status: Recent::new(Duration::from_secs(1)) }
    }

    /// For a dedicated server on this computer whose panel password file now says something else
    /// than the password this Game knocks with: the same Game (its caches and map store too) with
    /// the file's password. A Game made before the file was written (a server's page opened before
    /// its first start: B1), or kept over a restore, would knock with an old one until the app
    /// restarted. None when nothing changed, or for the player's own game (its file comes from
    /// ensure_password_file) and a server on another machine (servers::forget on a change there).
    pub(crate) fn with_current_password(&self) -> Option<Game> {
        if !self.dedicated || self.remote.is_some() {
            return None;
        }
        let pw = crate::gamesecrets::read(&self.data, crate::gamesecrets::PANEL_RCON)?;
        (pw != self.rcon.password()).then(|| Game {
            hl: self.hl.clone(),
            name: self.name.clone(),
            dir: self.dir.clone(),
            data: self.data.clone(),
            app: self.app.clone(),
            rcon: Arc::new(self.rcon.with_password(pw)),
            maps_cache: self.maps_cache.clone(),
            store: self.store.clone(),
            sharing: self.sharing.clone(),
            port: self.port,
            dedicated: self.dedicated,
            remote: None,
            status: Recent::new(Duration::from_secs(1)),
        })
    }

    /// The game's live state, asked at most once a second however many pages poll it.
    pub fn state(&self) -> Value {
        let v = self.status.get_or(|| self.state_now());
        // a map being played here with no radar gets one for its next load (each map once a run)
        if v["online"] == json!(true) {
            if let Some(map) = v["state"]["map"].as_str().filter(|m| !m.is_empty()) {
                crate::tools::autoradar::want_in(self, map);
            }
        }
        v
    }

    /// Writes the RCON password file for the plugin once Loner-Strike is set up in this
    /// game (its plugins are there), and never into a game without it. A dedicated server
    /// gets it from its setup (servers.rs local_setup, or on another machine its setup there),
    /// and one made before 1.0 just before it starts (servers.rs ensure_panel_rcon).
    fn ensure_password_file(&self) {
        // (a dedicated server on this computer gets it before it starts: servers.rs
        // ensure_panel_rcon; written here under a running one, the server never reads it and the
        // panel's new password locks the app out of it: QA4-F F5)
        if self.remote.is_some() || self.dedicated {
            return;
        }
        let pw_file = self.data.join(crate::gamesecrets::PANEL_RCON);
        if crate::gamesecrets::path(&self.data, crate::gamesecrets::PANEL_RCON).is_file() || !self.dir.join("addons/amxmodx/plugins/gamemodes.amxx").is_file() {
            return;
        }
        let _ = std::fs::create_dir_all(&self.data);
        let _ = crate::sys::write_secret(&pw_file, format!("{}\n", self.rcon.password()).as_bytes());
    }

    fn state_now(&self) -> Value {
        self.ensure_password_file();
        // a dedicated server on the game's port isn't the game: don't knock with the wrong password
        if !self.dedicated {
            if let Some(name) = crate::servers::running_on(self.port) {
                return json!({"online": false, "reason": crate::i18n::Msg::new("game.serverUsingGamesPort", "The server \"{{name}}\" is using your game's port ({{port}}). Stop it to host from your game.").arg("name", &name).arg("port", &self.port).en()});
            }
        }
        // on another machine the plugin writes status.json there: it comes back with the
        // reply, in the same SSH command
        let remote_file = self.remote.as_ref().map(|(_, dir)| format!("{dir}/addons/amxmodx/data/gamemodes/status.json"));
        let sent = match &remote_file {
            Some(f) => self.rcon.send_then_cat("gm_status", f, FILE_MARK),
            None => self.rcon.send("gm_status").map(|r| (r, None)),
        };
        let (reply, file) = match sent {
            Ok(r) => r,
            Err(RconError::BadPassword) => return json!({"online": false, "reason": self.bad_password_reason_cached()}),
            // game_open: the game is open on this computer but not hosting a map (main menu,
            // or playing on someone else's server)
            Err(RconError::Offline | RconError::Refused) => {
                let mut v = json!({"online": false, "game_open": !self.dedicated && game_open()});
                offline().put(&mut v, "reason");
                return v;
            }
        };
        // an owner claim waiting for its answer (servers.rs)
        if self.dedicated {
            crate::servers::poll_claim(self);
        }
        let path = self.data.join("status.json");
        if let (Some(bytes), true) = (file, reply.contains("GM status written")) {
            let _ = std::fs::write(&path, bytes);
        }
        let lines: Vec<String> = if reply.contains("GM status written") && path.exists() {
            latin1(&std::fs::read(&path).unwrap_or_default()).lines().map(String::from).collect()
        } else {
            reply.lines().filter_map(|l| l.strip_prefix("GM ").map(String::from)).collect()
        };
        if lines.is_empty() {
            return json!({"online": false, "reason": crate::i18n::Msg::new("game.theGameIsRunningBut", "The game is running but Loner-Strike isn't answering in it. Restart the map; if that doesn't help, open Mods and click Repair.").en()});
        }
        let mut out = json!({"online": true, "modes": [], "settings": [], "addons": [], "addonsets": [],
                             "players": [], "presets": [], "events": [], "me": {}});
        for line in lines {
            let Ok(Value::Object(mut obj)) = serde_json::from_str::<Value>(&line) else { continue };
            let kind = obj.remove("t").and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
            match kind.as_str() {
                "state" => out["state"] = Value::Object(obj),
                "me" => out["me"] = Value::Object(obj),
                "mode" | "setting" | "addon" | "addonset" | "player" | "preset" | "event" => {
                    if let Some(list) = out[format!("{kind}s")].as_array_mut() {
                        list.push(Value::Object(obj));
                    }
                }
                _ => {}
            }
        }
        out
    }

    pub fn command(&self, cmd: &str, args: &[String]) -> Result<Vec<String>, CmdError> {
        if !ALLOWED.contains(&cmd) {
            return Err(CmdError::Bad("unknown command".into()));
        }
        let line = if cmd == "gm_announce" {
            // free text: keep only characters that can't end or extend the console command
            let text = crate::control::common::announce_text(args);
            if text.is_empty() {
                return Err(CmdError::Bad("empty message".into()));
            }
            format!("gm_announce \"{text}\"")
        } else if cmd == "gm_order" {
            order_line(args).ok_or_else(|| CmdError::Bad("unknown order".into()))?
        } else {
            if !args.iter().all(|a| crate::maps::safe_arg(a)) {
                return Err(CmdError::Bad("invalid argument".into()));
            }
            // the map a change goes to (gm_map <map>, gm_mode <mode> <map>)
            let map = match cmd {
                "gm_map" => args.first(),
                "gm_mode" => args.get(1),
                _ => None,
            };
            if let Some(why) = map.and_then(|m| self.cant_load(m)) {
                return Err(CmdError::Bad(why.into()));
            }
            std::iter::once(cmd.to_string()).chain(args.iter().cloned()).collect::<Vec<_>>().join(" ")
        };
        // the next state() shows what the command did
        let sent = self.rcon.send(&line);
        self.status.clear();
        match sent {
            Ok(reply) if cmd == "gm_announce" => {
                let _ = reply;
                Ok(vec![])
            }
            Ok(reply) => Ok(reply.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()),
            Err(RconError::BadPassword) => Err(CmdError::Game(BAD_PASSWORD.into())),
            // (the game is open and hosting, but didn't answer in time: a hitch while bots pour in
            // or a map loads - 2026-12-18 21:06:51, 16 bots added in ZE - isn't "no game loaded")
            Err(RconError::Offline) if !self.dedicated && self.remote.is_none() && game_open() => Err(CmdError::Game(no_answer().en())),
            Err(RconError::Offline) => Err(CmdError::Game(offline().en())),
            Err(RconError::Refused) => Err(CmdError::Game(crate::i18n::Msg::new("game.consoleRefused", "That has characters the game's console can't take (emoji, other alphabets or line breaks).").en())),
        }
    }

    /// Checks that Metamod, AMX Mod X and the menu are wired up, fixing what a
    /// Steam update or file verification tends to undo.
    pub fn health(&self) -> Value {
        health_check(&self.dir, true, !self.dedicated)
    }

    /// The game turned the app's console password away: why, and what to do. On this
    /// computer the setup is checked (and in the player's own game, what a Steam update or
    /// file check undid is put back); then either Loner-Strike isn't loading at all (no
    /// password gets set, so none is accepted: also why there are no bots), or it is and a
    /// config sets its own after it.
    /// The same, worked out at most every 15 seconds: it looks at running processes (a
    /// PowerShell on Windows) and the setup, and the panel asks every second or so.
    fn bad_password_reason_cached(&self) -> String {
        static LAST: std::sync::Mutex<Option<(std::path::PathBuf, std::time::Instant, String)>> = std::sync::Mutex::new(None);
        // (one check at a time: the others meanwhile get the last answer, or the plain one)
        static CHECKING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let last = LAST.lock().unwrap().clone();
        if let Some((dir, at, why)) = &last {
            if *dir == self.dir && at.elapsed() < std::time::Duration::from_secs(15) {
                return why.clone();
            }
        }
        if CHECKING.swap(true, std::sync::atomic::Ordering::AcqRel) {
            return last.filter(|(dir, _, _)| *dir == self.dir).map(|(_, _, why)| why).unwrap_or_else(|| BAD_PASSWORD.into());
        }
        // (let go when done, even if the check panics: otherwise no check would ever run again)
        struct Done;
        impl Drop for Done {
            fn drop(&mut self) {
                CHECKING.store(false, std::sync::atomic::Ordering::Release);
            }
        }
        let done = Done;
        let why = self.bad_password_reason();
        drop(done);
        *LAST.lock().unwrap() = Some((self.dir.clone(), std::time::Instant::now(), why.clone()));
        why
    }

    fn bad_password_reason(&self) -> String {
        if self.remote.is_some() {
            return BAD_PASSWORD.into();
        }
        // (another copy of the game running: the app's setup isn't in it at all)
        if !self.dedicated {
            let running = sys::running_game_dirs();
            if let Some(other) = running.iter().find(|d| !sys::same_game_dir(d, &self.hl)) {
                return crate::i18n::Msg::new("game.otherCopyRunning", "A different copy of the game is running ({{running}}), not the one Loner-Strike is set up in ({{dir}}). Close it and start the game from Play.")
                    .arg("running", other)
                    .arg("dir", self.hl.display())
                    .en();
            }
        }
        if !self.dedicated && crate::steam::too_old(&self.hl) {
            return crate::steam::TOO_OLD.into();
        }
        // (put right by itself only in the player's own game: a dedicated or imported server's
        // files are only checked here)
        let h = health_check(&self.dir, !self.dedicated, !self.dedicated);
        let fixed: Vec<String> = h["fixed"].as_array().map(|a| a.iter().filter_map(|f| f.as_str().map(String::from)).collect()).unwrap_or_default();
        if !fixed.is_empty() {
            return fixed.join(" ");
        }
        let failed: Vec<String> = h["checks"]
            .as_array()
            .map(|a| {
                a.iter()
                    // (only the checks that keep Loner-Strike from loading: not the keys, the owner's
                    // rights or the warnings about another bot brain or bot files)
                    .filter(|c| !c["ok"].as_bool().unwrap_or(true) && c["name"].as_str().is_some_and(|n| LOADING_CHECKS.contains(&n)))
                    .filter_map(|c| c["name"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        if let [one] = failed.as_slice() {
            if let Some(m) = not_loading(one) {
                return m.en();
            }
        }
        if !failed.is_empty() {
            let plain: Vec<String> = failed.iter().map(|c| plain_check(c)).collect();
            // (files gone that Loner-Strike put there: often an antivirus taking them)
            let gone = plain.iter().any(|f| f.contains("missing"));
            let m = if gone {
                crate::i18n::Msg::new("game.notLoadingGone", "Loner-Strike isn't loading in this game, so there are no bots and the panel can't connect: {{problems}}. Your antivirus may have removed its files: allow the game's folder in it first. Open Mods and click Repair, then restart the game. More help: lonerstrike.com/docs#no-bots")
            } else {
                crate::i18n::Msg::new("game.notLoading", "Loner-Strike isn't loading in this game, so there are no bots and the panel can't connect: {{problems}}. Open Mods and click Repair, then restart the game. More help: lonerstrike.com/docs#no-bots")
            };
            return m.arg("problems", plain.join(", ")).en();
        }
        // (AMX Mod X writes its log as each map starts: a recent one means it's running)
        let amxx_running = std::fs::read_dir(self.dir.join("addons/amxmodx/logs"))
            .map(|d| {
                d.flatten().any(|e| {
                    e.file_name().to_string_lossy().starts_with('L')
                        && e.metadata().and_then(|m| m.modified()).map(|t| t.elapsed().map(|a| a.as_secs() < 3600).unwrap_or(false)).unwrap_or(false)
                })
            })
            .unwrap_or(false);
        if amxx_running {
            crate::i18n::Msg::new("game.otherRconPassword", "Something in the game sets its own console password after Loner-Strike does. Remove the rcon_password line from server.cfg, autoexec.cfg or listenserver.cfg in the game's folder, then restart the map. More help: lonerstrike.com/docs#bad-rcon").en()
        } else {
            crate::i18n::Msg::new("game.didntStart", "Loner-Strike didn't start in this game, so there are no bots and the panel can't connect. Restart the game. Still the same? Open Mods and click Repair. More help: lonerstrike.com/docs#no-bots").en()
        }
    }
}

/// The health checks that keep Loner-Strike from loading when they fail (the rcon message's list)
const LOADING_CHECKS: &[&str] = &["Game loads Metamod", "Metamod installed", "Metamod loads AMX Mod X", "AMX Mod X installed", "Game Mode Menu installed", "Game Mode Menu enabled"];

/// Why Loner-Strike isn't loading when one check failed (each a whole message, translated)
fn not_loading(check: &str) -> Option<crate::i18n::Msg> {
    Some(match check {
        "Game loads Metamod" => crate::i18n::Msg::new("game.notLoadingOne.liblist", "Loner-Strike isn't loading in this game, so there are no bots and the panel can't connect: the game isn't set to load the mods. Open Mods and click Repair, then restart the game. More help: lonerstrike.com/docs#no-bots"),
        "Metamod installed" => crate::i18n::Msg::new("game.notLoadingOne.metamod", "Loner-Strike isn't loading in this game, so there are no bots and the panel can't connect: Metamod is missing. Your antivirus may have removed its files: allow the game's folder in it first. Open Mods and click Repair, then restart the game. More help: lonerstrike.com/docs#no-bots"),
        "Metamod loads AMX Mod X" => crate::i18n::Msg::new("game.notLoadingOne.metamodPlugins", "Loner-Strike isn't loading in this game, so there are no bots and the panel can't connect: Metamod isn't set to load AMX Mod X. Open Mods and click Repair, then restart the game. More help: lonerstrike.com/docs#no-bots"),
        "AMX Mod X installed" => crate::i18n::Msg::new("game.notLoadingOne.amxx", "Loner-Strike isn't loading in this game, so there are no bots and the panel can't connect: AMX Mod X is missing. Your antivirus may have removed its files: allow the game's folder in it first. Open Mods and click Repair, then restart the game. More help: lonerstrike.com/docs#no-bots"),
        "Game Mode Menu installed" => crate::i18n::Msg::new("game.notLoadingOne.menu", "Loner-Strike isn't loading in this game, so there are no bots and the panel can't connect: the Game Mode Menu is missing. Your antivirus may have removed its files: allow the game's folder in it first. Open Mods and click Repair, then restart the game. More help: lonerstrike.com/docs#no-bots"),
        "Game Mode Menu enabled" => crate::i18n::Msg::new("game.notLoadingOne.menuOff", "Loner-Strike isn't loading in this game, so there are no bots and the panel can't connect: the Game Mode Menu is switched off. Open Mods and click Repair, then restart the game. More help: lonerstrike.com/docs#no-bots"),
        _ => return None,
    })
}

/// A failed check in plain words, for a message.
fn plain_check(name: &str) -> String {
    match name {
        "Game loads Metamod" => "the game isn't set to load the mods",
        "Metamod installed" => "Metamod is missing",
        "Metamod loads AMX Mod X" => "Metamod isn't set to load AMX Mod X",
        "AMX Mod X installed" => "AMX Mod X is missing",
        "Game Mode Menu installed" => "the Game Mode Menu is missing",
        "Game Mode Menu enabled" => "the Game Mode Menu is switched off",
        other => return other.to_string(),
    }
    .into()
}

/// The owner line AMX Mod X's own users.ini has: whoever hosts a game on this computer joins it as
/// "loopback" and is matched by that (d: by IP, e: no password), with every one of Owner's flags.
pub const LOOPBACK_OWNER: &str = "\"loopback\" \"\" \"abcdefghijklmnopqrstu\" \"de\"";

/// The host's line in the player's own users.ini: in their own game it's the only thing that makes
/// them its owner (the menus check ADMIN_CFG); a reinstall or a hand edit can take it away, and
/// setup never overwrites a users.ini.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerLine {
    /// an active "loopback" line with every owner flag, matched by IP with no password
    Fine,
    /// no "loopback" line at all, not even one switched off: the only case that's put back
    Missing,
    /// one the player changed (switched off with ;, other flags, a password): theirs, left alone
    Changed,
}

/// The fields of a users.ini entry line ("name" "password" "flags" "auth"), if it is one.
fn users_entry(line: &str) -> Option<[String; 4]> {
    let parts: Vec<&str> = line.trim().split('"').collect();
    // "loopback" "" "flags" "de": ["", loopback, " ", "", " ", flags, " ", de, ...]
    (parts.len() >= 9 && parts[0].is_empty()).then(|| [parts[1].into(), parts[3].into(), parts[5].into(), parts[7].into()])
}

pub fn loopback_owner(users: &str) -> OwnerLine {
    let owner = crate::admins::Role::Owner.flags();
    let loopback = |e: &Option<[String; 4]>| e.as_ref().is_some_and(|e| e[0].eq_ignore_ascii_case("loopback"));
    let mut off = false;
    for line in users.lines() {
        let t = line.trim();
        if t.starts_with(';') || t.starts_with("//") {
            // (a line switched off: ;"loopback" ..., // "loopback" ...)
            off |= loopback(&users_entry(t.trim_start_matches([';', '/', ' ', '\t'])));
            continue;
        }
        let e = users_entry(t);
        if let (true, Some(e)) = (loopback(&e), &e) {
            let fine = owner.chars().all(|c| e[2].contains(c)) && e[3].contains('d') && e[3].contains('e') && e[1].is_empty();
            return if fine { OwnerLine::Fine } else { OwnerLine::Changed };
        }
    }
    if off { OwnerLine::Changed } else { OwnerLine::Missing }
}

/// users.ini with the host's owner line added at the end, only when there's none at all
/// (loopback_owner Missing). Everything else stays as it is, line ends too.
pub fn with_loopback_owner(users: &str) -> Option<String> {
    if loopback_owner(users) != OwnerLine::Missing {
        return None;
    }
    let nl = if users.contains("\r\n") || users.is_empty() { "\r\n" } else { "\n" };
    let mut out = users.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(nl);
    }
    out.push_str(&format!("{LOOPBACK_OWNER}{nl}"));
    Some(out)
}

/// AMX Mod X's admin plugin in plugins.ini (admin.amxx, or admin_sql.amxx in its place).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdminPlugin {
    On,
    /// not there at all: the only case that's put back
    Missing,
    /// switched off with ; by the player: theirs, left alone
    Off,
}

pub fn admin_plugin(plugins: &str) -> AdminPlugin {
    if Regex::new(r"(?mi)^[ \t]*admin(?:_sql)?\.amxx\b").unwrap().is_match(plugins) {
        AdminPlugin::On
    } else if Regex::new(r"(?mi)^[ \t]*;[ \t;]*admin(?:_sql)?\.amxx\b").unwrap().is_match(plugins) {
        AdminPlugin::Off
    } else {
        AdminPlugin::Missing
    }
}

/// plugins.ini with AMX Mod X's admin plugin added, only when it isn't there at all (admin_plugin
/// Missing): first, as in AMX Mod X's own plugins.ini (the admin base comes before every other plugin).
pub fn with_admin_plugin(plugins: &str) -> Option<String> {
    if admin_plugin(plugins) != AdminPlugin::Missing {
        return None;
    }
    let nl = if plugins.contains("\r\n") || plugins.is_empty() { "\r\n" } else { "\n" };
    let line = format!("admin.amxx\t\t; admin base (required for any admin-related){nl}");
    // before the first plugin line (comments and blank lines at the top stay above it)
    let mut at = plugins.len();
    let mut pos = 0;
    for l in plugins.split_inclusive('\n') {
        let t = l.trim();
        if !t.is_empty() && !t.starts_with(';') {
            at = pos;
            break;
        }
        pos += l.len();
    }
    let mut out = plugins[..at].to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(nl);
    }
    out.push_str(&line);
    out.push_str(&plugins[at..]);
    Some(out)
}

/// The host's owner rights in the player's own game, as the app and /api/health say them: None
/// when all is well (or AMX Mod X isn't there), else {users, admin}: "missing" (POST
/// /api/setup/owner-rights puts it back), "changed" / "off" (the player's edit, left alone), or
/// "unreadable" (users.ini couldn't be read: nothing is said about it, nothing changed).
pub fn owner_rights(cz: &Path) -> Option<Value> {
    let cfg = cz.join("addons/amxmodx/configs");
    if !cfg.is_dir() {
        return None;
    }
    let users = match sys::read_latin1_for_change(&cfg.join("users.ini")) {
        Ok(t) => match loopback_owner(&t) {
            OwnerLine::Fine => Value::Null,
            OwnerLine::Missing => json!("missing"),
            OwnerLine::Changed => json!("changed"),
        },
        Err(_) => json!("unreadable"),
    };
    // (no plugins.ini at all: AMX Mod X loads nothing, setup's Repair is the fix, not this)
    let admin = match sys::read_latin1(&cfg.join("plugins.ini")) {
        Ok(t) => match admin_plugin(&t) {
            AdminPlugin::On => Value::Null,
            AdminPlugin::Missing => json!("missing"),
            AdminPlugin::Off => json!("off"),
        },
        Err(_) => Value::Null,
    };
    (!users.is_null() || !admin.is_null()).then(|| json!({"users": users, "admin": admin}))
}

/// Puts back the host's owner rights in the player's own game (POST /api/setup/owner-rights, the
/// app window only): the "loopback" line in users.ini and admin.amxx in plugins.ini, each only
/// when it's missing altogether. A line the player switched off or changed stays as it is; each
/// file is backed up next to itself first; a file that can't be read is never written. What was
/// put back (empty: nothing was missing).
pub fn put_back_owner(cz: &Path) -> Result<Vec<String>, String> {
    let cfg = cz.join("addons/amxmodx/configs");
    let mut fixed = Vec::new();
    let cant = |file: &str, e: std::io::Error| crate::i18n::Msg::new("game.cantRead", "Couldn't read {{file}}, so nothing in it was changed: {{error}}").arg("file", file).arg("error", e.to_string()).en();
    {
        // (the Admins page writes users.ini too: one change at a time)
        let _l = crate::admins::LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let users = cfg.join("users.ini");
        let text = sys::read_latin1_for_change(&users).map_err(|e| cant("users.ini", e))?;
        if let Some(new) = with_loopback_owner(&text) {
            if users.exists() {
                sys::write_secret_latin1(&cfg.join(format!("users.ini.before-owner-{}", sys::stamp())), &text).map_err(|e| e.to_string())?;
            }
            sys::make_writable(&users);
            sys::write_secret_latin1(&users, &new).map_err(|e| e.to_string())?;
            fixed.push(crate::i18n::Msg::new("game.ownerBack", "You weren't the owner in your own game any more (users.ini had lost its owner line). Put it back. Restart the map.").en());
        }
    }
    let pl = cfg.join("plugins.ini");
    match sys::read_latin1(&pl) {
        Ok(text) => {
            if let Some(new) = with_admin_plugin(&text) {
                sys::write_latin1(&cfg.join(format!("plugins.ini.before-owner-{}", sys::stamp())), &text).map_err(|e| e.to_string())?;
                sys::make_writable(&pl);
                sys::write_latin1_atomic(&pl, &new).map_err(|e| e.to_string())?;
                fixed.push(crate::i18n::Msg::new("game.adminBack", "AMX Mod X's admin plugin was missing from plugins.ini, so you had no owner rights in your own game. Added it back. Restart the map.").en());
            }
        }
        // (none at all: nothing loads, and that's setup's Repair, not this)
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(cant("plugins.ini", e)),
    }
    Ok(fixed)
}

/// The health check: {"ok", "checks": [{"name", "ok", "detail", "warning"?}], "fixed": [...]}.
/// `own`: the player's own game (not a server): the host's owner rights are checked, and another bot
/// brain or bot pack is warned about (neither is changed here: each has its own POST).
pub fn health_check(cz: &Path, repair: bool, own: bool) -> Value {
    let mut checks: Vec<Value> = Vec::new();
    let mut fixed: Vec<String> = Vec::new();
    // (warnings: said, nothing put right; after the other checks)
    let mut warnings: Vec<Value> = Vec::new();
    let am = cz.join("addons").join("amxmodx");
    let mut check = |name: &str, ok: bool, detail: &str| checks.push(json!({"name": name, "ok": ok, "detail": detail}));

    // (every set of the game's binaries setup puts in: on Linux both the native and Proton's
    // Windows one, gamebin.rs)
    let liblist = cz.join("liblist.gam");
    match sys::read_latin1(&liblist) {
        Ok(text) => match crate::setup::foundation::point_at_metamod(&text) {
            None => check("Game loads Metamod", true, ""),
            // (on Windows and the Mac, as before: a liblist.gam without a gamedll line isn't
            // repaired here; Linux adds whichever of its two lines is missing)
            Some(_) if !crate::gamebin::LINUX && !Regex::new(r#"(?m)^gamedll\s+""#).unwrap().is_match(&text) => check("Game loads Metamod", false, "liblist.gam doesn't point at Metamod"),
            Some(new) if repair => {
                let backup = cz.join(format!("liblist.gam.steam-{}", sys::stamp()));
                sys::make_writable(&liblist);
                if sys::write_latin1(&backup, &text).is_ok() && sys::write_latin1_atomic(&liblist, &new).is_ok() {
                    fixed.push(crate::i18n::Msg::new("game.liblistFixed", "Steam had reset liblist.gam, so the mods weren't loading. Fixed it. Restart the game.").en());
                    check("Game loads Metamod", true, "repaired");
                } else {
                    check("Game loads Metamod", false, "liblist.gam doesn't point at Metamod");
                }
            }
            Some(_) => check("Game loads Metamod", false, "liblist.gam doesn't point at Metamod"),
        },
        Err(_) => check("Game loads Metamod", false, "liblist.gam is missing"),
    }

    check("Metamod installed", crate::gamebin::FLAVORS.iter().all(|f| cz.join(f.metamod).exists()), "");
    let mm_ini = cz.join("addons/metamod/plugins.ini");
    let mm_text = sys::read_latin1(&mm_ini).unwrap_or_default();
    match crate::setup::foundation::add_amxx_lines(&mm_text) {
        None => check("Metamod loads AMX Mod X", true, ""),
        // (added to what's there: other Metamod plugins stay)
        Some(list) if repair && mm_ini.parent().map(|d| d.is_dir()).unwrap_or(false) => {
            sys::make_writable(&mm_ini);
            if sys::write_latin1_atomic(&mm_ini, &list).is_ok() {
                fixed.push(crate::i18n::Msg::new("game.metamodPluginsFixed", "Metamod's plugin list was missing AMX Mod X. Fixed it. Restart the game.").en());
                check("Metamod loads AMX Mod X", true, "repaired");
            } else {
                check("Metamod loads AMX Mod X", false, "");
            }
        }
        Some(_) => check("Metamod loads AMX Mod X", false, ""),
    }
    check("AMX Mod X installed", crate::gamebin::FLAVORS.iter().all(|f| cz.join(f.amxx_mm).exists()), "");
    check("Game Mode Menu installed", am.join("plugins/gamemodes.amxx").exists(), "");

    let pl_ini = am.join("configs/plugins.ini");
    let pl_text = sys::read_latin1(&pl_ini).unwrap_or_default();
    let enabled = Regex::new(r"(?m)^\s*gamemodes\.amxx").unwrap().is_match(&pl_text);
    if enabled {
        check("Game Mode Menu enabled", true, "");
    } else if repair && !pl_text.is_empty() {
        use std::io::Write;
        let res = std::fs::OpenOptions::new()
            .append(true)
            .open(&pl_ini)
            .and_then(|mut f| f.write_all(b"\r\ngamemodes.amxx\t\t; Game Mode Menu\r\n"));
        if res.is_ok() {
            fixed.push(crate::i18n::Msg::new("game.menuFixed", "The Game Mode Menu had been removed from plugins.ini. Added it back. Restart the map.").en());
            check("Game Mode Menu enabled", true, "repaired");
        } else {
            check("Game Mode Menu enabled", false, "");
        }
    } else {
        check("Game Mode Menu enabled", false, "");
    }

    // the host's owner rights in their own game: the "loopback" line, and the admin plugin that reads
    // it. Only said here (a GET that helpers, the phone and MCP reach mustn't change who's admin):
    // POST /api/setup/owner-rights puts back what's missing. (A server's owners are its Admins
    // page's, servers.rs ensure_owner.)
    if let Some(r) = own.then(|| owner_rights(cz)).flatten() {
        const FIX: &str = "POST /api/setup/owner-rights {hl, game} puts it back (Play shows the button; the file is backed up first)";
        match r["users"].as_str() {
            Some("missing") => check("Owner rights in your own game", false, &format!("users.ini has no \"loopback\" owner line: {FIX}")),
            Some("unreadable") => check("Owner rights in your own game", false, "users.ini can't be read, so it isn't changed"),
            Some(_) => warnings.push(json!({"name": "Owner rights in your own game", "ok": false, "warning": true,
                "detail": "users.ini's \"loopback\" line is switched off or isn't the stock owner line (flags abcdefghijklmnopqrstu, auth de, no password): changed by hand, so it's left as it is"})),
            None => check("Owner rights in your own game", true, ""),
        }
        match r["admin"].as_str() {
            Some("missing") => check("AMX Mod X admin plugin enabled", false, &format!("admin.amxx isn't in plugins.ini: {FIX}")),
            Some(_) => warnings.push(json!({"name": "AMX Mod X admin plugin enabled", "ok": false, "warning": true,
                "detail": "admin.amxx is switched off with ; in plugins.ini: changed by hand, so it's left as it is"})),
            None => check("AMX Mod X admin plugin enabled", true, ""),
        }
    } else if own && am.join("configs").is_dir() {
        check("Owner rights in your own game", true, "");
        check("AMX Mod X admin plugin enabled", true, "");
    }

    // another bot brain or a bot pack's files: said, never changed here (Play and Mods offer the fix)
    if own {
        let foreign = crate::setup::foundation::foreign_bots(cz);
        let game = cz.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if crate::setup::record::Record::open(cz).installed("foundation") {
            warnings.push(json!({"name": "Loner-Strike's bot brain in use", "ok": !foreign.brain, "warning": true,
                "detail": if foreign.brain { format!("the game's server code ({}) isn't Loner-Strike's: another mod or bot pack (or a Steam file check) put its own in, so the bots play without Loner-Strike's brain. Library > Mods: Use Loner-Strike's (POST /api/setup/use-our-brain {{hl, game: \"{game}\"}})", crate::gamebin::MP) } else { String::new() }}));
        }
        if game.eq_ignore_ascii_case("cstrike") && crate::setup::record::Record::open(cz).installed("core") {
            warnings.push(json!({"name": "Loner-Strike's bot files in use", "ok": foreign.files.is_empty(), "warning": true,
                "detail": if foreign.files.is_empty() { String::new() } else { format!("{} came from another bot pack: the bots use its names, skill levels and chatter instead of Loner-Strike's. Library > Mods: Use Loner-Strike's bot files (POST /api/setup/use-our-bot-files {{hl, game: \"cstrike\"}})", foreign.files.join(" and ")) }}));
        }
    }

    let binds = sys::read_latin1(&cz.join("config.cfg")).unwrap_or_default();
    let menu = binds.contains("\"gamemenu\"");
    check(
        "F3 and F4 keys bound",
        menu && binds.contains("\"gamequick\""),
        if menu { "" } else { "type  bind F3 gamemenu  in the console" },
    );
    checks.extend(warnings);
    let ok = checks.iter().all(|c| c["ok"] == json!(true));
    json!({"ok": ok, "checks": checks, "fixed": fixed})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_orders_are_fixed_lines() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(order_line(&a(&["3", "follow"])).as_deref(), Some("gm_botchat_ask 3 \"follow me\" team"));
        assert_eq!(order_line(&a(&["12", "awp"])).as_deref(), Some("gm_botchat_ask 12 \"drop me an awp\" team"));
        assert!(order_line(&a(&["3", "quit"])).is_none(), "only the listed orders");
        assert!(order_line(&a(&["3;quit", "follow"])).is_none(), "a userid is digits");
        assert!(order_line(&a(&["3"])).is_none());
    }

    #[test]
    fn recent_is_shared() {
        use std::sync::atomic::AtomicUsize;
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let r: Arc<Recent<usize>> = Arc::new(Recent::new(Duration::from_millis(300)));
        let slow = || {
            std::thread::sleep(Duration::from_millis(50));
            CALLS.fetch_add(1, Ordering::SeqCst) + 1
        };
        // callers arriving together wait for the one answer
        let threads: Vec<_> = (0..8).map(|_| { let r = r.clone(); std::thread::spawn(move || r.get_or(slow)) }).collect();
        let got: Vec<usize> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        assert!(got.iter().all(|&v| v == 1), "{got:?}");
        assert_eq!(r.get_or(slow), 1, "still fresh");
        r.clear();
        assert_eq!(r.get_or(slow), 2, "asked again after a change");
        std::thread::sleep(Duration::from_millis(350));
        assert_eq!(r.get_or(slow), 3, "asked again once stale");
    }

    #[test]
    fn health_repairs() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "health-").unwrap();
        let cz = root.join("czero");
        for d in ["addons/metamod/dlls", "addons/amxmodx/dlls", "addons/amxmodx/plugins", "addons/amxmodx/configs"] {
            std::fs::create_dir_all(cz.join(d)).unwrap();
        }
        use crate::gamebin::{AMXX_MM, LIBLIST_KEY, METAMOD_LIBLIST};
        std::fs::write(cz.join("liblist.gam"), "game \"CZ\"\r\ngamedll \"dlls\\czero.dll\"\r\ngamedll_linux \"dlls/cs.so\"\r\n").unwrap();
        for f in crate::gamebin::FLAVORS {
            std::fs::write(cz.join(f.metamod), "").unwrap();
            std::fs::write(cz.join(f.amxx_mm), "").unwrap();
        }
        std::fs::write(cz.join("addons/amxmodx/plugins/gamemodes.amxx"), "").unwrap();
        std::fs::write(cz.join("addons/amxmodx/configs/plugins.ini"), "admin.amxx\r\n").unwrap();
        std::fs::write(cz.join("config.cfg"), "bind \"F3\" \"gamemenu\"\nbind \"F4\" \"gamequick\"\n").unwrap();

        let h = health_check(&cz, false, false);
        assert_eq!(h["ok"], false);
        assert_eq!(h["fixed"].as_array().unwrap().len(), 0);

        let h = health_check(&cz, true, false);
        assert_eq!(h["ok"], true, "{h}");
        assert_eq!(h["fixed"].as_array().unwrap().len(), 3);
        let lib = std::fs::read_to_string(cz.join("liblist.gam")).unwrap();
        let want = if crate::gamebin::LINUX { "game \"CZ\"\r\ngamedll \"addons\\metamod\\dlls\\metamod.dll\"\r\ngamedll_linux \"addons/metamod/dlls/metamod.so\"\r\n".to_string() } else { format!("game \"CZ\"\r\n{LIBLIST_KEY} \"{METAMOD_LIBLIST}\"\r\ngamedll_linux \"dlls/cs.so\"\r\n") };
        assert_eq!(lib, want);
        assert!(std::fs::read_dir(&cz).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with("liblist.gam.steam-")));
        assert!(std::fs::read_to_string(cz.join("addons/metamod/plugins.ini")).unwrap().contains(AMXX_MM.rsplit('/').next().unwrap()));
        assert!(std::fs::read_to_string(cz.join("addons/amxmodx/configs/plugins.ini")).unwrap().contains("\r\ngamemodes.amxx"));

        let h = health_check(&cz, true, false);
        assert_eq!(h["ok"], true);
        assert_eq!(h["fixed"].as_array().unwrap().len(), 0);
        let names: Vec<&str> = h["checks"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap()).collect();
        assert_eq!(names.len(), 7);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn loopback_owner_line() {
        // the stock file: already fine, nothing changes
        let stock = "; AMX Mod X admins\r\n; \"STEAM_0:0:123456\" \"\" \"abcdefghijklmnopqrstu\" \"ce\"\r\n\r\n\"loopback\" \"\" \"abcdefghijklmnopqrstu\" \"de\"\r\n";
        assert_eq!(loopback_owner(stock), OwnerLine::Fine);
        assert_eq!(with_loopback_owner(stock), None);
        // AMX Mod X 1.10's own has a v as well: still fine
        assert_eq!(with_loopback_owner("\"loopback\" \"\" \"abcdefghijklmnopqrstuv\" \"de\"\n"), None);
        // gone (the player's own entries and comments stay, CRLF kept)
        let mine = "; my admins\r\n\"STEAM_0:1:42\" \"\" \"bt\" \"ce\"\r\n";
        assert_eq!(loopback_owner(mine), OwnerLine::Missing);
        let back = with_loopback_owner(mine).unwrap();
        assert_eq!(back, format!("{mine}{LOOPBACK_OWNER}\r\n"));
        assert_eq!(with_loopback_owner(&back), None, "once is enough");
        // no newline at the end, LF file: the line goes on a line of its own, LF
        assert_eq!(with_loopback_owner("; x\n\"STEAM_0:1:42\" \"\" \"bt\" \"ce\"").unwrap(), format!("; x\n\"STEAM_0:1:42\" \"\" \"bt\" \"ce\"\n{LOOPBACK_OWNER}\n"));
        // no file at all
        assert_eq!(with_loopback_owner("").unwrap(), format!("{LOOPBACK_OWNER}\r\n"));
        // an existing loopback entry is the player's: never changed or stripped, whatever it says
        for theirs in [
            "; \"loopback\" \"\" \"abcdefghijklmnopqrstu\" \"de\"\n",
            "//\"loopback\" \"\" \"abcdefghijklmnopqrstu\" \"de\"\n",
            "; top\n\"loopback\" \"\" \"z\" \"de\" ; mine\n\"STEAM_0:1:42\" \"\" \"bt\" \"ce\"\n",
            "\"loopback\" \"secret\" \"abcdefghijklmnopqrstu\" \"a\"\n",
            "\"LOOPBACK\" \"\" \"abc\" \"de\"\n",
        ] {
            assert_eq!(loopback_owner(theirs), OwnerLine::Changed, "{theirs}");
            assert_eq!(with_loopback_owner(theirs), None, "{theirs}");
        }
    }

    #[test]
    fn admin_plugin_line() {
        let stock = "; AMX Mod X plugins\r\n\r\n; Admin Base - Always one has to be activated\r\nadmin.amxx\t\t; admin base (required for any admin-related)\r\n;admin_sql.amxx\r\nadmincmd.amxx\r\n";
        assert_eq!(admin_plugin(stock), AdminPlugin::On);
        assert_eq!(with_admin_plugin(stock), None, "already fine, nothing changes");
        assert_eq!(with_admin_plugin("admin_sql.amxx\nadmincmd.amxx\n"), None, "the SQL one in its place counts");
        // switched off by the player: reported, never switched back on
        for off in ["; mine\r\n;admin.amxx\r\nadmincmd.amxx\r\n", "; admin.amxx\nadmincmd.amxx\n", ";;admin_sql.amxx\n"] {
            assert_eq!(admin_plugin(off), AdminPlugin::Off, "{off}");
            assert_eq!(with_admin_plugin(off), None, "{off}");
        }
        // gone altogether: first, below the comments at the top
        let gone = "; AMX Mod X plugins\r\n\r\nadmincmd.amxx\r\ngamemodes.amxx\r\n";
        assert_eq!(admin_plugin(gone), AdminPlugin::Missing);
        let back = with_admin_plugin(gone).unwrap();
        assert_eq!(back, "; AMX Mod X plugins\r\n\r\nadmin.amxx\t\t; admin base (required for any admin-related)\r\nadmincmd.amxx\r\ngamemodes.amxx\r\n");
        assert_eq!(with_admin_plugin(&back), None, "once is enough");
    }

    #[test]
    fn owner_rights_are_said_by_health_and_put_back_only_by_hand() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "health-owner-").unwrap();
        let cz = root.join("czero");
        for d in ["addons/metamod/dlls", "addons/amxmodx/dlls", "addons/amxmodx/plugins", "addons/amxmodx/configs"] {
            std::fs::create_dir_all(cz.join(d)).unwrap();
        }
        let cfg = cz.join("addons/amxmodx/configs");
        let (pl, users) = (cfg.join("plugins.ini"), cfg.join("users.ini"));
        std::fs::write(&pl, "; mine\r\nadmincmd.amxx\r\ngamemodes.amxx\r\n").unwrap();
        std::fs::write(&users, "; mine\r\n\"STEAM_0:1:42\" \"\" \"bt\" \"ce\"\r\n").unwrap();
        let named = |h: &Value, n: &str| h["checks"].as_array().unwrap().iter().find(|c| c["name"] == n).cloned();
        let files = || (std::fs::read(&users).unwrap(), std::fs::read(&pl).unwrap());
        let backups = || std::fs::read_dir(&cfg).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains(".before-owner-")).count();
        let start = files();

        // a server's folder: not looked at
        let h = health_check(&cz, true, false);
        assert!(named(&h, "Owner rights in your own game").is_none());
        // the own game, even with repair (GET /api/health, the polls): said, never changed
        let h = health_check(&cz, true, true);
        assert_eq!(named(&h, "Owner rights in your own game").unwrap()["ok"], false);
        assert_eq!(named(&h, "AMX Mod X admin plugin enabled").unwrap()["ok"], false);
        assert_eq!(h["fixed"].as_array().unwrap().len(), 0, "{h}");
        assert_eq!(files(), start, "a health check writes nothing");
        assert_eq!(owner_rights(&cz).unwrap(), json!({"users": "missing", "admin": "missing"}));

        // put back by hand: both, the player's lines kept, each file backed up first
        assert_eq!(put_back_owner(&cz).unwrap().len(), 2);
        assert_eq!(std::fs::read_to_string(&users).unwrap(), format!("; mine\r\n\"STEAM_0:1:42\" \"\" \"bt\" \"ce\"\r\n{LOOPBACK_OWNER}\r\n"));
        assert_eq!(std::fs::read_to_string(&pl).unwrap(), "; mine\r\nadmin.amxx\t\t; admin base (required for any admin-related)\r\nadmincmd.amxx\r\ngamemodes.amxx\r\n");
        assert_eq!(backups(), 2);
        assert_eq!(owner_rights(&cz), None);
        let h = health_check(&cz, true, true);
        assert_eq!(named(&h, "Owner rights in your own game").unwrap()["ok"], true);
        assert_eq!(named(&h, "AMX Mod X admin plugin enabled").unwrap()["ok"], true);

        // already fine: nothing changes, no new backups
        let before = files();
        assert!(put_back_owner(&cz).unwrap().is_empty());
        assert_eq!(files(), before);
        assert_eq!(backups(), 2);

        // the player's own edits: reported as warnings, left alone
        std::fs::write(&users, "\"loopback\" \"pw\" \"bt\" \"a\"\r\n").unwrap();
        std::fs::write(&pl, ";admin.amxx\r\ngamemodes.amxx\r\n").unwrap();
        let theirs = files();
        assert_eq!(owner_rights(&cz).unwrap(), json!({"users": "changed", "admin": "off"}));
        let h = health_check(&cz, true, true);
        assert_eq!(named(&h, "AMX Mod X admin plugin enabled").unwrap()["warning"], true);
        assert_eq!(named(&h, "Owner rights in your own game").unwrap()["warning"], true);
        assert!(put_back_owner(&cz).unwrap().is_empty());
        assert_eq!(files(), theirs, "a commented admin.amxx and an existing loopback entry stay as they are");

        // users.ini that can't be read (a folder in its place here): nothing written, said so
        std::fs::remove_file(&users).unwrap();
        std::fs::create_dir(&users).unwrap();
        std::fs::write(&pl, "gamemodes.amxx\r\n").unwrap();
        assert!(put_back_owner(&cz).unwrap_err().contains("users.ini"));
        assert!(users.is_dir(), "not replaced");
        assert_eq!(std::fs::read(&pl).unwrap(), b"gamemodes.amxx\r\n", "nothing else written either");
        assert_eq!(owner_rights(&cz).unwrap()["users"], "unreadable");
        // no users.ini at all: that's an empty one, and the line goes in
        std::fs::remove_dir(&users).unwrap();
        assert_eq!(put_back_owner(&cz).unwrap().len(), 2);
        assert_eq!(std::fs::read_to_string(&users).unwrap(), format!("{LOOPBACK_OWNER}\r\n"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
