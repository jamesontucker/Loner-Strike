//! ls-control: Loner-Strike's shared control for a server on a Linux machine.
//!
//! Friends helping run the server (Admins and Moderators) talk to this small service on
//! the server itself, so they can help while the owner's computer is off, and the owner
//! needs no port forwarding. It runs as the game server's own user
//! (lonerstrike-<id>-control.service), listens on 127.0.0.1 only, and is reached through
//! the server's website status front: Caddy or a Cloudflare Tunnel routes
//! https://<domain>/control/… to it (Caddy and Cloudflare take care of HTTPS).
//!
//! Every request goes through the same steps as the owner's own app (app/src-tauri/src/
//! control/mod.rs, `guard`), with the very same rules (control/rules.rs, compiled in here):
//!
//! 1. their key (one per person, made when they accepted the invite; only its hash is kept,
//!    compared in constant time)
//! 2. the same Loner-Strike version on both sides
//! 3. pinned to this one server: a member of another server, or a path naming another
//!    server, is refused
//! 4. `rules::check`: nothing gets through unless their role allows it (deny by default)
//! 5. what went through is done here through the game (RCON on 127.0.0.1 with the panel's
//!    password from panel_rcon.ini, the plugin's commands, the game's own log), or refused
//!    with "do that from the owner's app" when it needs the owner's files or downloads
//! 6. a change goes in the server's activity log
//!
//! The owner's app manages it over SSH with this same program's commands (`ls-control
//! invite …`, printing JSON): there's no owner key over HTTP.
//!
//! Files: ~/loner-strike/control/<id>/ (only this user can read it): config.json (written
//! by the owner's app), store.json (people and invites), log.jsonl (activity).

#[path = "../../src-tauri/src/control/rules.rs"]
mod rules;

#[path = "../../src-tauri/src/control/common.rs"]
mod common;

/// rules.rs asks for `crate::admins::valid_playerid`, its place in the app
mod admins {
    pub use crate::common::valid_playerid;
}

/// rules.rs words its refusals as the app's message templates (`crate::i18n::Msg`, app/src-tauri/src/
/// i18n.rs): here they're said in English, as the rest of ls-control's answers. (Without this the
/// service didn't build since the app's messages became templates.)
/// (`new` is a const fn, as the app's: rules.rs and common.rs list their messages in consts for the
/// reply middleware, DENY_TEXTS and OUTRANKED_MSG, and ls-control didn't build with a plain fn)
mod i18n {
    use std::borrow::Cow;

    pub struct Msg(Cow<'static, str>);

    impl Msg {
        pub const fn new(_key: &'static str, en: &'static str) -> Msg {
            Msg(Cow::Borrowed(en))
        }

        #[allow(dead_code)]
        pub fn arg(self, name: &str, value: impl std::fmt::Display) -> Msg {
            Msg(Cow::Owned(self.0.replace(&format!("{{{{{name}}}}}"), &value.to_string())))
        }

        pub fn en(self) -> String {
            self.0.into_owned()
        }
    }
}

mod api;
mod game;
mod roles;
mod store;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;

/// Loner-Strike's version (build.rs): helpers' apps must have the same one
pub const VERSION: &str = env!("LS_VERSION");
/// Two Loner-Strike versions that can share a server: the same major and minor version
/// (1.0.0 and 1.0.3 work together, so a helper isn't locked out while one app updates).
pub fn same_series(a: &str, b: &str) -> bool {
    let series = |v: &str| v.splitn(3, '.').take(2).collect::<Vec<_>>().join(".");
    !a.is_empty() && series(a) == series(b)
}


/// A helper's role on the server (the same names and JSON as the app's control::Role).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Moderator,
    Admin,
}

impl Role {
    pub fn parse(s: &str) -> Option<Role> {
        match s {
            "admin" => Some(Role::Admin),
            "moderator" => Some(Role::Moderator),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Role::Admin => "Admin",
            Role::Moderator => "Moderator",
        }
    }
}

/// A server id as the app makes them (and nothing that could leave its folder).
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 48 && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') && !id.starts_with('-')
}

/// Where one server's things are, under the game user's home.
#[derive(Clone, Debug)]
pub struct Paths {
    pub home: PathBuf,
    pub id: String,
}

impl Paths {
    pub fn new(home: PathBuf, id: &str) -> Result<Paths, String> {
        if !valid_id(id) {
            return Err("That isn't a server id.".into());
        }
        if !home.is_absolute() {
            return Err("HOME isn't set.".into());
        }
        Ok(Paths { home, id: id.to_string() })
    }
    /// This service's own folder for the server
    pub fn control_dir(&self) -> PathBuf {
        self.home.join("loner-strike/control").join(&self.id)
    }
    /// The server itself (Valve's server and the game folders)
    pub fn server_dir(&self) -> PathBuf {
        self.home.join("loner-strike/servers").join(&self.id)
    }
}

/// What the owner's app tells this service about the server (config.json).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Config {
    pub id: String,
    /// "cstrike" or "czero"
    pub game: String,
    /// the game's UDP port
    pub port: u16,
    /// where helpers' apps reach this service: https://<domain>/control ("" while the
    /// server has no website status front)
    #[serde(default)]
    pub url: String,
    /// "tunnel" behind a Cloudflare Tunnel (whose CF-Connecting-IP is then the visitor's
    /// address), anything else (Caddy) never trusts that header
    #[serde(default)]
    pub front: String,
    /// the server as helpers see it (name, map, address to join...): the owner's app
    /// writes only what it shows helpers, never a password
    #[serde(default)]
    pub view: Value,
}

impl Config {
    pub fn read(p: &Paths) -> Result<Config, String> {
        let t = std::fs::read_to_string(p.control_dir().join("config.json")).map_err(|_| "This server's shared control isn't set up. Set it up again from the owner's app.".to_string())?;
        let c: Config = serde_json::from_str(&t).map_err(|_| "This server's shared control settings are damaged. Set it up again from the owner's app.".to_string())?;
        if c.id != p.id || !matches!(c.game.as_str(), "cstrike" | "czero") || c.port == 0 {
            return Err("This server's shared control settings are for another server.".into());
        }
        if !c.url.is_empty() && !valid_url(&c.url) {
            return Err("This server's shared control address isn't an https:// address.".into());
        }
        Ok(c)
    }
    pub fn name(&self) -> String {
        self.view["name"].as_str().unwrap_or(&self.id).chars().take(64).collect()
    }
}

/// https://<host>/control: what invites carry (a host name, then exactly /control)
pub fn valid_url(u: &str) -> bool {
    let Some(rest) = u.strip_prefix("https://") else { return false };
    let Some(host) = rest.strip_suffix("/control") else { return false };
    !host.is_empty() && host.len() <= 253 && host.contains('.') && host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

// ---- command line ---------------------------------------------------------------------

const USAGE: &str = "ls-control: Loner-Strike's shared control for a server on this machine.
  ls-control version
  ls-control serve  --server <id> --port <port>          (the service; systemd runs it)
  ls-control roles  --server <id>                         (community roles: /link, supporters; systemd runs it)
  ls-control invite --server <id> --role admin|moderator [--steam STEAM_0:1:2] [--app <application>]
  ls-control list   --server <id> [--log <entries>]
  ls-control role   --server <id> --member <member id> --role admin|moderator
  ls-control remove --server <id> --member <member id>
  ls-control cancel --server <id> --invite <invite id>
  ls-control revoke-app --server <id> --app <application>  (a community roles Moderator, or their invite)
Every command but serve prints one line of JSON.";

/// --name value pairs after the command.
fn flags(args: &[String]) -> Result<std::collections::HashMap<String, String>, String> {
    let mut out = std::collections::HashMap::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let k = a.strip_prefix("--").ok_or_else(|| format!("Unexpected {a}."))?;
        let v = it.next().ok_or_else(|| format!("--{k} needs a value."))?;
        if v.len() > 300 || v.chars().any(|c| c.is_control()) {
            return Err(format!("--{k} has an odd value."));
        }
        out.insert(k.to_string(), v.clone());
    }
    Ok(out)
}

fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME").map(PathBuf::from).filter(|h| h.is_absolute()).ok_or_else(|| "HOME isn't set.".to_string())
}

fn run(args: &[String]) -> Result<Value, String> {
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    let f = flags(args.get(1..).unwrap_or(&[]))?;
    if cmd == "version" {
        return Ok(json!({"version": VERSION}));
    }
    if matches!(cmd, "help" | "--help" | "-h") {
        return Err(USAGE.into());
    }
    let id = f.get("server").ok_or("Say which server (--server <id>).")?;
    let paths = Paths::new(home()?, id)?;
    let files = store::Files::new(&paths);
    match cmd {
        "serve" => {
            let port: u16 = f.get("port").and_then(|p| p.parse().ok()).filter(|p| *p >= 1024).ok_or("Say which port to listen on (--port, 1024 or above).")?;
            // no internet here: community roles calls go through the roles unit
            roles::use_spool();
            api::serve(paths, port)?;
            Ok(json!({"ok": true}))
        }
        "roles" => {
            // the community roles unit: the /link relay, supporters, the spool (roles.rs)
            roles::run(paths);
            Ok(json!({"ok": true}))
        }
        "invite" => {
            let role = f.get("role").and_then(|r| Role::parse(r)).ok_or("Pick Admin or Moderator.")?;
            let config = Config::read(&paths)?;
            let steam = f.get("steam").map(String::as_str).unwrap_or("");
            // a Moderator invite for a community roles application (--app N): redeeming it is told to the list service
            let app = f.get("app").and_then(|a| a.parse::<u64>().ok()).unwrap_or(0);
            let (iid, text) = if app != 0 {
                if role != Role::Moderator {
                    return Err("Invites for applications are Moderator invites.".into());
                }
                files.invite_for_application(&config, steam, "owner", app)?
            } else {
                files.invite(&config, role, steam, "owner")?
            };
            Ok(json!({"ok": true, "invite": text, "id": iid, "expires": store::now() + 24 * 3600}))
        }
        "list" => {
            let n = f.get("log").and_then(|n| n.parse::<usize>().ok()).unwrap_or(200).min(3000);
            files.view(id, n)
        }
        "role" => {
            let role = f.get("role").and_then(|r| Role::parse(r)).ok_or("Pick Admin or Moderator.")?;
            let m = files.set_role(f.get("member").ok_or("Say who (--member).")?, role)?;
            Ok(json!({"ok": true, "member": store::member_view(&m)}))
        }
        "remove" => {
            let gone = files.remove(f.get("member").ok_or("Say who (--member).")?)?;
            for m in gone.iter().filter(|m| m.app != 0) {
                let _ = roles::revoked(&paths, m.app, "owner");
            }
            Ok(json!({"ok": true, "removed": gone.iter().map(store::member_view).collect::<Vec<_>>()}))
        }
        "revoke-app" => {
            // a community roles application's Moderator (or its unused invite) goes; the list service is told
            let app = f.get("app").and_then(|a| a.parse::<u64>().ok()).filter(|a| *a != 0).ok_or("Say which application (--app).")?;
            let gone = match files.member_of_application(app) {
                Some(m) => files.remove(&m.id)?,
                None => vec![],
            };
            files.cancel_application(app)?;
            // removed here whatever the list service says (a claim that ended can't be told any more)
            let told = roles::revoked(&paths, app, "owner");
            Ok(json!({"ok": true, "removed": gone.iter().map(store::member_view).collect::<Vec<_>>(), "warning": told.err()}))
        }
        "cancel" => {
            files.cancel(f.get("invite").ok_or("Say which invite (--invite).")?)?;
            Ok(json!({"ok": true}))
        }
        _ => Err(USAGE.into()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(v) => println!("{v}"),
        Err(e) => {
            println!("{}", json!({"error": e}));
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_urls() {
        assert!(valid_id("friday-frags") && valid_id("srv2"));
        for bad in ["", "../x", "a/b", "-x", "A", &"a".repeat(49)] {
            assert!(!valid_id(bad), "{bad}");
        }
        assert!(valid_url("https://status.example.com/control"));
        for bad in ["http://status.example.com/control", "https://status.example.com", "https://x@evil.com/control", "https://status.example.com/control/x", "https:///control", "https://localhost/control"] {
            assert!(!valid_url(bad), "{bad}");
        }
    }

    #[test]
    fn version_is_the_apps() {
        assert_eq!(VERSION.split('.').count(), 3);
        assert_eq!(run(&["version".into()]).unwrap()["version"], VERSION);
    }

    #[test]
    fn command_line() {
        assert!(flags(&["--server".into(), "x".into(), "--role".into(), "admin".into()]).is_ok());
        assert!(flags(&["--server".into()]).is_err() && flags(&["server".into(), "x".into()]).is_err());
        assert!(run(&["invite".into(), "--server".into(), "../etc".into(), "--role".into(), "admin".into()]).is_err());
    }
}
