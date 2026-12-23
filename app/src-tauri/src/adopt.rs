//! Taking over Loner-Strike servers that already run on a Linux machine (2.0): servers made by
//! this app on another computer (a new computer, a reinstall, a second one), found on the machine
//! and added here as they are, with the same ids, ports, settings, admins, passwords, map
//! rotations and plugins. Nothing is made again and Valve's files aren't downloaded again; the
//! server keeps running while it's added. Then the normal update (setup_api) brings it to this
//! version, as for any server.
//!
//! Two steps, both read-only on the machine:
//! - scan: SCAN_PY lists the servers under ~/loner-strike/servers that have a unit
//!   (lonerstrike-<id>.service): the start options it runs with, whether it runs, what's
//!   installed (its record), its name, how much would be copied, and its side services (HLTV,
//!   voice, AI Conversation, bot voices, shared control, website status).
//! - adopt: PACK_PY sends each picked server's game folder as a tar (plain files only: no link is
//!   followed, nothing outside the folder is read), unpacked here into the server's copy
//!   (servers::root_for) with every path checked (backup::safe_rel); then the server joins the
//!   list, ready. Its copy here has no upload record, so the first sync only sends what the
//!   machine lacks (servers.rs sync_files), and the machine keeps the rest.
//!
//! Left as they are: the machine's website status page (its record here stays off, with its port
//! kept so shared control stays where it is), the list service and anything that isn't one of
//! this app's servers. A server already in the list, or whose id another server here has, isn't
//! offered.

use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::servers::{self, Entry};
use crate::setup;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};

/// [Caps] servers looked at on one machine
const MAX_SERVERS: usize = 32;
/// [Caps] what one server's copy may be: files, bytes, and the biggest single file (PACK_PY
/// leaves bigger ones out)
const MAX_FILES: u64 = 200_000;
const MAX_BYTES: u64 = 40 << 30;
const MAX_FILE: u64 = 256 << 20;

/// Lists the app's servers on the machine as JSON on one line ("LS-SCAN {...}"). Reads only:
/// the units in /etc/systemd/system (LS_UNIT_DIR in tests), each server's record, name and
/// HLTV settings (no link followed), and systemctl's states (LS_FAKE_STATE in tests).
pub const SCAN_PY: &str = r#"import json, os, re, shlex, stat, subprocess, sys
home = os.environ.get("LS_HOME") or os.path.expanduser("~")
units = os.environ.get("LS_UNIT_DIR", "/etc/systemd/system")
NF = getattr(os, "O_NOFOLLOW", 0)
def read(parts, cap):
    try:
        fd = os.open(home, os.O_RDONLY)
    except OSError:
        return None
    try:
        for p in parts[:-1]:
            if p in ("", ".", ".."):
                return None
            n = os.open(p, os.O_RDONLY | NF, dir_fd=fd)
            os.close(fd)
            fd = n
        f = os.open(parts[-1], os.O_RDONLY | NF | getattr(os, "O_NONBLOCK", 0), dir_fd=fd)
        try:
            if not stat.S_ISREG(os.fstat(f).st_mode):
                return None
            return os.read(f, cap)
        finally:
            os.close(f)
    except OSError:
        return None
    finally:
        try:
            os.close(fd)
        except OSError:
            pass
def unit(name):
    try:
        with open(os.path.join(units, name + ".service"), "rb") as f:
            return f.read(262144).decode("utf-8", "replace")
    except OSError:
        return None
def args(text):
    for line in (text or "").splitlines():
        if line.startswith("ExecStart="):
            v = line[len("ExecStart="):].lstrip("-@+!")
            try:
                return shlex.split(v)
            except ValueError:
                return v.split()
    return []
def tail(a, names):
    for i, w in enumerate(a):
        if w.rsplit("/", 1)[-1] in names:
            return a[i + 1:]
    return a[1:]
def state(name, what):
    fake = os.environ.get("LS_FAKE_STATE")
    if fake is not None:
        return json.loads(fake).get(name + " " + what, "")
    try:
        return subprocess.run(["systemctl", what, name + ".service"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, timeout=10).stdout.decode("utf-8", "replace").strip()
    except Exception:
        return ""
def after(a, flag):
    if flag in a:
        i = a.index(flag)
        if i + 1 < len(a):
            return a[i + 1]
    return None
def num(v):
    try:
        return int(v)
    except (TypeError, ValueError):
        return None
def skip_file(n):
    return n.endswith(".log") or n.endswith(".dem")
SKIP_DIRS = ("logs", ".valve-engine")
def size_of(top):
    total = files = 0
    for d, dirs, fs in os.walk(top):
        dirs[:] = [x for x in dirs if x not in SKIP_DIRS and not os.path.islink(os.path.join(d, x))]
        for f in fs:
            if skip_file(f):
                continue
            try:
                st = os.lstat(os.path.join(d, f))
            except OSError:
                continue
            if stat.S_ISREG(st.st_mode) and st.st_size <= %MAXFILE%:
                total += st.st_size
                files += 1
    return total, files
def side(u):
    return unit(u) is not None and state(u, "is-enabled") == "enabled"
out = []
base = os.path.join(home, "loner-strike", "servers")
try:
    names = sorted(os.listdir(base))
except OSError:
    names = []
for sid in names[:%MAXSERVERS%]:
    d = os.path.join(base, sid)
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,63}", sid) or os.path.islink(d) or not os.path.isdir(d):
        continue
    u = "lonerstrike-" + sid
    t = unit(u)
    if t is None:
        continue
    a = tail(args(t), ("hlds_linux", "hlds_run"))
    game = after(a, "-game") or "cstrike"
    s = {"id": sid, "game": game, "args": a[:80], "active": state(u, "is-active"), "enabled": state(u, "is-enabled")}
    if game in ("cstrike", "czero"):
        rec = read(["loner-strike", "servers", sid, game, "addons", "loner-strike", "record.json"], 16 << 20)
        try:
            comps = json.loads(rec or b"{}").get("components") or {}
            s["components"] = {k: (v or {}).get("version") for k, v in comps.items() if isinstance(v, dict)}
        except ValueError:
            s["components"] = {}
        for fn in ("friends.ini", "friends.json"):
            raw = read(["loner-strike", "servers", sid, game, "addons", "amxmodx", "data", "gamemodes", fn], 65536)
            try:
                if raw:
                    s["name"] = json.loads(raw).get("name")
                    break
            except (ValueError, AttributeError):
                pass
        s["bytes"], s["files"] = size_of(os.path.join(d, game))
    h = unit(u + "-hltv")
    if h is not None:
        ha = tail(args(h), ("hltv",))
        hv = {"enabled": state(u + "-hltv", "is-enabled") == "enabled", "port": num(after(ha, "-port"))}
        cfg = (read(["loner-strike", "servers", sid, "loner-strike-hltv.cfg"], 65536) or b"").decode("latin-1")
        for line in cfg.splitlines():
            w = line.strip().split(None, 1)
            if len(w) == 2 and w[0] in ("hostname", "delay", "maxclients", "spectatorpassword", "record"):
                hv[w[0]] = w[1].strip().strip('"')
        s["hltv"] = hv
    for kind in ("voice", "chatty", "tts"):
        s[kind] = side(u + "-" + kind)
    c = unit(u + "-control")
    if c is not None:
        s["control"] = num(after(args(c), "--port"))
    w = unit(u + "-status")
    if w is not None:
        wa = args(w)
        s["status"] = {"listen": num(after(wa, "--listen")), "address": after(wa, "--address")}
    out.append(s)
print("LS-SCAN " + json.dumps({"servers": out}))
"#;

/// Sends the game folder under the home folder that argv[1] names ("loner-strike/servers/<id>/<game>")
/// as a tar on its output: plain files only, each opened from its folder with no link followed
/// (so a link the game left there leads nowhere), logs, demos and files over MAX_FILE left out
/// ("LS-SKIP <path>" on stderr). Each file is read whole before it goes in, so one the server
/// writes meanwhile goes in as it was read.
pub const PACK_PY: &str = r#"import io, os, stat, sys, tarfile
home = os.environ.get("LS_HOME") or os.path.expanduser("~")
NF = getattr(os, "O_NOFOLLOW", 0)
BIG = %MAXFILE%
SKIP_DIRS = ("logs", ".valve-engine")
def skip_file(n):
    return n.endswith(".log") or n.endswith(".dem")
fd = os.open(home, os.O_RDONLY)
for p in sys.argv[1].split("/"):
    if p in ("", ".", ".."):
        sys.exit(3)
    n = os.open(p, os.O_RDONLY | NF, dir_fd=fd)
    os.close(fd)
    fd = n
out = tarfile.open(fileobj=sys.stdout.buffer, mode="w|", format=tarfile.PAX_FORMAT)
def walk(dfd, rel):
    for name in sorted(os.listdir(dfd)):
        try:
            st = os.stat(name, dir_fd=dfd, follow_symlinks=False)
        except OSError:
            continue
        r = rel + name
        if stat.S_ISDIR(st.st_mode):
            if name in SKIP_DIRS:
                continue
            try:
                n = os.open(name, os.O_RDONLY | NF, dir_fd=dfd)
            except OSError:
                continue
            try:
                walk(n, r + "/")
            finally:
                os.close(n)
        elif stat.S_ISREG(st.st_mode) and not skip_file(name):
            if st.st_size > BIG:
                sys.stderr.write("LS-SKIP " + r + "\n")
                continue
            try:
                f = os.open(name, os.O_RDONLY | NF | getattr(os, "O_NONBLOCK", 0), dir_fd=dfd)
            except OSError:
                continue
            try:
                if not stat.S_ISREG(os.fstat(f).st_mode):
                    continue
                chunks = []
                left = BIG + 1
                while left > 0:
                    b = os.read(f, min(1 << 20, left))
                    if not b:
                        break
                    chunks.append(b)
                    left -= len(b)
                data = b"".join(chunks)
            finally:
                os.close(f)
            if len(data) > BIG:
                sys.stderr.write("LS-SKIP " + r + "\n")
                continue
            ti = tarfile.TarInfo(r)
            ti.size = len(data)
            ti.mtime = int(st.st_mtime)
            ti.mode = 0o644
            out.addfile(ti, io.BytesIO(data))
walk(fd, "")
out.close()
sys.stdout.buffer.flush()
"#;

fn scan_py() -> String {
    SCAN_PY.replace("%MAXFILE%", &MAX_FILE.to_string()).replace("%MAXSERVERS%", &MAX_SERVERS.to_string())
}

fn pack_py() -> String {
    PACK_PY.replace("%MAXFILE%", &MAX_FILE.to_string())
}

/// The command that runs a script on the machine (its own python, isolated: no site packages,
/// nothing from the current folder)
fn py_cmd(script: &str, args: &[&str]) -> String {
    let mut c = format!("/usr/bin/python3 -I -S -c {}", crate::remote::shell_quote(script));
    for a in args {
        c.push(' ');
        c.push_str(&crate::remote::shell_quote(a));
    }
    c
}

// ---- what the scan found ---------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Found {
    pub id: String,
    pub game: String,
    /// The game's start options as its unit has them (after the program)
    pub args: Vec<String>,
    /// systemctl is-active / is-enabled
    pub active: String,
    pub enabled: String,
    /// What's installed, by part, with its version (the server's record)
    pub components: std::collections::BTreeMap<String, Option<String>>,
    /// The name in its server settings (friends.ini)
    pub name: Option<String>,
    /// What copying its game folder takes
    pub bytes: u64,
    pub files: u64,
    pub hltv: Option<FoundHltv>,
    /// Side services turned on there
    pub voice: bool,
    pub chatty: bool,
    pub tts: bool,
    /// Shared control's port
    pub control: Option<u16>,
    /// The website status page's service (left as it is)
    pub status: Option<FoundStatus>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct FoundHltv {
    pub enabled: bool,
    pub port: Option<u16>,
    pub hostname: Option<String>,
    pub delay: Option<String>,
    pub maxclients: Option<String>,
    pub spectatorpassword: Option<String>,
    pub record: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct FoundStatus {
    pub listen: Option<u16>,
    pub address: Option<String>,
}

/// The scan's answer from what the script printed (its one LS-SCAN line).
pub fn parse_scan(out: &str) -> Result<Vec<Found>, String> {
    let line = out.lines().find_map(|l| l.strip_prefix("LS-SCAN ")).ok_or_else(|| crate::i18n::Msg::new("adopt.couldntLookOnMachine", "Couldn't look for servers on the machine ({{details}}).").arg("details", &last_line(out)).en())?;
    let v: Value = serde_json::from_str(line).map_err(|e| crate::i18n::Msg::new("adopt.couldntLookOnMachine", "Couldn't look for servers on the machine ({{details}}).").arg("details", &e).en())?;
    let list: Vec<Found> = v["servers"].as_array().map(|a| a.iter().take(MAX_SERVERS).filter_map(|s| serde_json::from_value(s.clone()).ok()).collect()).unwrap_or_default();
    // (only what a server's id can be: it names its folder and units)
    Ok(list.into_iter().filter(|f| valid_id(&f.id)).collect())
}

fn last_line(out: &str) -> String {
    out.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("no answer").chars().take(200).collect()
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && !id.starts_with('-')
}

/// The value after a start option (`-port 27015`)
fn after<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a.eq_ignore_ascii_case(flag))?;
    args.get(i + 1).map(String::as_str)
}

impl Found {
    pub fn port(&self) -> Option<u16> {
        after(&self.args, "-port").and_then(|p| p.parse().ok()).filter(|p| (1024..=65535).contains(p))
    }

    pub fn visibility(&self) -> &'static str {
        if !self.args.iter().any(|a| a == "-nomaster") {
            "listed"
        } else if after(&self.args, "+sv_lan") == Some("1") {
            "lan"
        } else {
            "unlisted"
        }
    }

    pub fn running(&self) -> bool {
        self.active == "active"
    }

    /// What the app can't take over as it is: None when it can
    pub fn unsupported(&self) -> Option<String> {
        if !["cstrike", "czero"].contains(&self.game.as_str()) {
            return Some(crate::i18n::Msg::new("adopt.notCounterStrike", "It isn't a Counter-Strike 1.6 or Condition Zero server.").en());
        }
        if self.port().is_none() {
            return Some(crate::i18n::Msg::new("adopt.noPort", "Its service doesn't say which port it uses.").en());
        }
        if !self.components.contains_key("core") {
            return Some(crate::i18n::Msg::new("adopt.noRecord", "Loner-Strike's record of what's installed isn't in its folder, so it can't be updated from here.").en());
        }
        if self.files == 0 || self.files > MAX_FILES || self.bytes > MAX_BYTES {
            return Some(crate::i18n::Msg::new("adopt.tooBig", "Its folder is empty, or too big to copy here.").en());
        }
        None
    }

    /// The start options the app doesn't write itself (servers::launch_args), as the extra start
    /// options; the tick rate when it's one of the app's own; and anything else left out, said.
    fn own_options(&self) -> (Vec<String>, Option<u32>, Vec<String>) {
        let mut extra = Vec::new();
        let mut dropped = Vec::new();
        let mut tick = None;
        let a = &self.args;
        let mut i = 0;
        while i < a.len() {
            let w = a[i].to_ascii_lowercase();
            let value = a.get(i + 1).map(String::as_str).unwrap_or("");
            let takes = |n: &str| w == n;
            if takes("-console") || takes("-condebug") || takes("-nomaster") {
                i += 1;
                continue;
            }
            // (+exec lsrcon.cfg: the console password's cfg, which the app's unit runs too)
            if ["-game", "-port", "+maxplayers", "+map", "+sv_lan", "+ip"].iter().any(|f| takes(f)) || takes("+exec") && value.eq_ignore_ascii_case("lsrcon.cfg") {
                i += 2;
                continue;
            }
            if takes("-pingboost") && value == "1" {
                i += 2;
                continue;
            }
            if let Some((cvar, default)) = servers::NETCODE.iter().find(|(c, _)| w == format!("+{c}")) {
                if *cvar == "sys_ticrate" {
                    if let Ok(t) = value.parse::<u32>() {
                        if servers::TICK_RATES.contains(&t) {
                            tick = (t != 300).then_some(t);
                            i += 2;
                            continue;
                        }
                    }
                }
                if value == *default {
                    i += 2;
                    continue;
                }
            }
            // a pair the app doesn't write: kept as an extra start option when it's one
            let pair: Vec<String> = if value.is_empty() || value.starts_with(['-', '+']) { vec![a[i].clone()] } else { vec![a[i].clone(), value.to_string()] };
            let step = pair.len();
            if servers::extra_args(&pair.join(" ")).is_ok() {
                extra.extend(pair);
            } else {
                dropped.push(pair.join(" "));
            }
            i += step;
        }
        (extra, tick, dropped)
    }
}

// ---- making its record here ------------------------------------------------------------

/// What the server's copy here says about it: its name, the Loner-Strike list, bots on an empty
/// server, and players with their own copy of the game (Reunion in Metamod's list).
#[derive(Default, Debug, PartialEq)]
pub struct Copied {
    pub name: Option<String>,
    pub ls_listed: bool,
    pub bots_when_empty: Option<bool>,
    pub own_copies: bool,
}

pub fn read_copy(gdir: &Path) -> Copied {
    let data = gdir.join("addons/amxmodx/data/gamemodes");
    let name = servers::friends(&data).and_then(|v| v["name"].as_str().map(crate::sharing::clean_name)).filter(|n| !n.is_empty());
    let cfg = std::fs::read_to_string(data.join("friends.cfg")).unwrap_or_default();
    let value = |key: &str| cfg.lines().map(str::trim).find_map(|l| l.strip_prefix(key).map(|v| v.trim().trim_matches('"').to_string()));
    let ls_listed = value("ls_list").as_deref() == Some("1");
    let bots_when_empty = value("bot_join_after_player").and_then(|v| match v.as_str() {
        "0" => Some(true),
        "1" => Some(false),
        _ => None,
    });
    let mm = std::fs::read_to_string(gdir.join("addons/metamod/plugins.ini")).unwrap_or_default();
    let own_copies = mm.lines().map(str::trim).any(|l| !l.starts_with(';') && !l.starts_with("//") && l.to_ascii_lowercase().contains("reunion"));
    Copied { name, ls_listed, bots_when_empty, own_copies }
}

/// The server's record in the list, from what was found on the machine and its copy here.
/// `notes`: what of its start options isn't kept.
pub fn entry_for(f: &Found, c: &Copied, r: &crate::remote::RemoteInfo, dir: PathBuf, kind: &str, bottle: Option<String>, notes: &mut Vec<String>) -> Result<Entry, String> {
    let port = f.port().ok_or_else(|| crate::i18n::Msg::new("adopt.noPort", "Its service doesn't say which port it uses.").en())?;
    let name = c.name.clone().or_else(|| f.name.as_deref().map(crate::sharing::clean_name)).filter(|n| !n.is_empty()).unwrap_or_else(|| f.id.clone());
    let (extra, tick, dropped) = f.own_options();
    for d in dropped {
        notes.push(crate::i18n::Msg::new("adopt.optionLeftOut", "{{name}}: the start option {{option}} isn't kept (the app can't run it as a start option).").arg("name", &name).arg("option", &d).en());
    }
    let listen_ip = after(&f.args, "+ip").filter(|ip| *ip != "0.0.0.0" && ip.parse::<std::net::IpAddr>().is_ok()).unwrap_or("").to_string();
    let map = after(&f.args, "+map").filter(|m| servers::safe_start_map(m)).map(String::from).unwrap_or_else(servers::default_map);
    let maxplayers = after(&f.args, "+maxplayers").and_then(|m| m.parse::<u32>().ok()).map(|m| m.clamp(2, 32)).unwrap_or(32);
    let hltv = match &f.hltv {
        Some(h) => {
            let mut s = crate::hltv::Settings { enabled: h.enabled, port: h.port, ..Default::default() };
            if let Some(n) = &h.hostname {
                // (the app's own "<name> TV" stays the default)
                if crate::sharing::clean_name(n) != crate::sharing::clean_name(&format!("{name} TV")) {
                    s.name = n.clone();
                }
            }
            if let Some(d) = h.delay.as_deref().and_then(|d| d.parse().ok()) {
                s.delay = d;
            }
            if let Some(m) = h.maxclients.as_deref().and_then(|m| m.parse().ok()) {
                s.max_spectators = m;
            }
            s.password = h.spectatorpassword.clone().unwrap_or_default();
            s.record = h.record.is_some();
            s
        }
        None => Default::default(),
    };
    let mut v = json!({
        "id": f.id, "name": name, "game": f.game, "port": port, "dir": dir, "kind": kind, "bottle": bottle,
        "visibility": f.visibility(), "map": map, "maxplayers": maxplayers, "ready": true, "imported": false,
        "hltv": hltv, "voice": {"enabled": f.voice},
        "remote": r, "listen_ip": listen_ip, "extra_args": extra.join(" "),
        "ls_listed": c.ls_listed, "own_copies": c.own_copies,
    });
    if let Some(t) = tick {
        v["tick_rate"] = json!(t);
    }
    if let Some(b) = c.bots_when_empty {
        v["bots_when_empty"] = json!(b);
    }
    // the website status page stays as it is on the machine (off here: the app doesn't change
    // it), with its port, which shared control's goes by (control::agent::port)
    if let Some(s) = &f.status {
        v["web_status"] = json!({"enabled": false, "port": s.listen});
        if let Some(a) = s.address.as_deref().and_then(|a| servers::clean_public_address(a).ok().flatten()) {
            v["public_address"] = json!(a);
        }
    }
    let e: Entry = serde_json::from_value(v).map_err(|e| e.to_string())?;
    // (AI Conversation and bot voices start off here: turned on again from their own tabs, which
    // set the machine's up as this version has them)
    if f.chatty || f.tts {
        notes.push(crate::i18n::Msg::new("adopt.aiNotTaken", "{{name}}: AI Conversation or bot voices run on the machine. Turn them on again from the server's page if you want them; until then they're left as they are.").arg("name", &name).en());
    }
    Ok(e)
}

// ---- copying a server's folder here ----------------------------------------------------

/// What a copy brought
#[derive(Default, Debug)]
pub struct Pulled {
    pub files: u64,
    pub bytes: u64,
    /// files left out (a name that isn't safe here, too big, or not a plain file)
    pub skipped: Vec<String>,
}

/// Unpacks PACK_PY's tar into `dest` (a new, empty folder): plain files only, every path checked
/// (backup::safe_rel), within MAX_FILES / MAX_BYTES / MAX_FILE. Secret files (gamesecrets) only
/// readable by this user. `progress` gets the bytes so far.
pub fn unpack(from: &mut dyn Read, dest: &Path, progress: &dyn Fn(u64)) -> Result<Pulled, String> {
    let mut ar = tar::Archive::new(from);
    let mut got = Pulled::default();
    let damaged = |e: std::io::Error| crate::i18n::Msg::new("adopt.copyBroke", "The copy from the machine broke off ({{reason}}). Try again.").arg("reason", &e).en();
    for entry in ar.entries().map_err(damaged)? {
        let mut entry = entry.map_err(damaged)?;
        let rel = entry.path().map_err(damaged)?.to_string_lossy().replace('\\', "/");
        if !entry.header().entry_type().is_file() {
            if !entry.header().entry_type().is_dir() {
                got.skipped.push(rel);
            }
            continue;
        }
        let size = entry.header().size().map_err(damaged)?;
        let Some(safe) = crate::backup::safe_rel(&rel).filter(|_| size <= MAX_FILE) else {
            got.skipped.push(rel);
            continue;
        };
        got.files += 1;
        got.bytes += size;
        if got.files > MAX_FILES || got.bytes > MAX_BYTES {
            return Err(crate::i18n::Msg::new("adopt.tooBig", "Its folder is empty, or too big to copy here.").en());
        }
        let path = dest.join(&safe);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut bytes = Vec::with_capacity(size as usize);
        (&mut entry).take(MAX_FILE + 1).read_to_end(&mut bytes).map_err(damaged)?;
        let name = rel.rsplit('/').next().unwrap_or("");
        let written = if crate::gamesecrets::is_secret(name) { crate::sys::write_secret(&path, &bytes) } else { std::fs::write(&path, &bytes) };
        written.map_err(|e| crate::i18n::Msg::new("adopt.couldntSaveCopy", "Couldn't save the server's copy on this computer ({{reason}}).").arg("reason", &e).en())?;
        progress(got.bytes);
    }
    if got.files == 0 {
        return Err(crate::i18n::Msg::new("adopt.tooBig", "Its folder is empty, or too big to copy here.").en());
    }
    Ok(got)
}

/// Copies a server's game folder from the machine into `dest`.
fn pull(r: &crate::remote::RemoteInfo, f: &Found, dest: &Path, progress: &dyn Fn(u64)) -> Result<Pulled, String> {
    let folder = format!("{}/{}", crate::remote::server_dir(&f.id), f.game);
    let mut got = None;
    let (code, err) = crate::remote::exec_reading(r, &py_cmd(&pack_py(), &[&folder]), &mut |out| {
        got = Some(unpack(out, dest, progress)?);
        Ok(())
    })?;
    let mut got = got.ok_or_else(|| crate::i18n::Msg::new("adopt.copyBroke", "The copy from the machine broke off ({{reason}}). Try again.").arg("reason", "no data").en())?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("adopt.copyBroke", "The copy from the machine broke off ({{reason}}). Try again.").arg("reason", &last_line(&err)).en());
    }
    got.skipped.extend(err.lines().filter_map(|l| l.strip_prefix("LS-SKIP ")).map(String::from));
    Ok(got)
}

// ---- the routes ------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct MachineReq {
    pub host: String,
    #[serde(default)]
    pub user: String,
    pub key: String,
    #[serde(default)]
    pub ssh_port: Option<u16>,
    /// The fingerprint the person confirmed (Check the machine)
    #[serde(default)]
    pub host_key: String,
    /// adopt: the servers picked, by id
    #[serde(default)]
    pub ids: Vec<String>,
}

fn machine_of(req: &MachineReq) -> Result<crate::remote::RemoteInfo, String> {
    let mut r = servers::remote_info(&req.host, &req.user, &req.key, req.ssh_port)?;
    if !req.host_key.starts_with("SHA256:") {
        return Err(crate::i18n::Msg::new("servers.checkServerFirst", "Check the server first.").en().into());
    }
    r.host_key = Some(req.host_key.clone());
    Ok(r)
}

/// The servers on the machine, each with whether it can be added here and why not.
pub fn scan(r: &crate::remote::RemoteInfo) -> Result<Vec<Found>, String> {
    let (_, out) = crate::remote::exec(r, &py_cmd(&scan_py(), &[]))?;
    if out.contains("python3: not found") || out.contains("No such file or directory") && !out.contains("LS-SCAN") {
        return Err(crate::i18n::Msg::new("adopt.noPython", "The machine has no python3, which looking for servers needs. Install it (sudo apt install python3), then try again.").en());
    }
    parse_scan(&out)
}

/// One found server as the page shows it
fn view(f: &Found, r: &crate::remote::RemoteInfo, all: &[Entry], root: Option<&Path>, outdated: Option<bool>) -> Value {
    let here = all.iter().find(|e| e.id == f.id);
    let (status, why) = match (here, f.unsupported()) {
        (Some(e), _) if e.remote.as_ref().is_some_and(|x| crate::remote::same_machine(x, r)) => ("added", crate::i18n::Msg::new("adopt.alreadyAdded", "It's in your servers already.").en()),
        (Some(e), _) => ("taken", crate::i18n::Msg::new("adopt.idTaken", "Another of your servers, {{name}}, has the same id ({{id}}), so this one can't be added too.").arg("name", &e.name).arg("id", &f.id).en()),
        (None, Some(why)) => ("unsupported", why),
        (None, None) if root.is_some_and(|r| r.join(&f.id).exists()) => ("taken", crate::i18n::Msg::new("adopt.folderThere", "A folder named {{id}} is already in this computer's servers folder.").arg("id", &f.id).en()),
        _ => ("ok", String::new()),
    };
    json!({
        "id": f.id, "name": f.name.as_deref().map(crate::sharing::clean_name).filter(|n| !n.is_empty()).unwrap_or_else(|| f.id.clone()),
        "game": f.game, "port": f.port(), "running": f.running(), "visibility": f.visibility(),
        "bytes": f.bytes, "files": f.files, "outdated": outdated,
        "hltv": f.hltv.as_ref().is_some_and(|h| h.enabled), "voice": f.voice, "ai": f.chatty || f.tts,
        "website": f.status.is_some(), "status": status, "why": why,
    })
}

/// Whether what's installed there is older than this version's (None: not known)
fn is_outdated(res: Option<&Path>, f: &Found) -> Option<bool> {
    let res = res?;
    let tmp = setup::TempDir::new().ok()?;
    let comps: serde_json::Map<String, Value> = f.components.iter().map(|(k, v)| (k.clone(), json!({"version": v}))).collect();
    let rec = tmp.0.join("addons/loner-strike");
    std::fs::create_dir_all(&rec).ok()?;
    std::fs::write(rec.join("record.json"), json!({"components": comps}).to_string()).ok()?;
    let rec = setup::record::Record::open(&tmp.0);
    Some(!setup::outdated(res, &rec).is_empty())
}

pub async fn api_scan(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<MachineReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || {
        let r = machine_of(&req)?;
        let found = scan(&r)?;
        let all = servers::load();
        let client = servers::client(&st);
        let root = client.as_ref().and_then(|c| servers::root_for(c).ok());
        let res = crate::setup_api::resources_for(&st).ok();
        let list: Vec<Value> = found.iter().map(|f| view(f, &r, &all, root.as_deref(), is_outdated(res.as_deref(), f))).collect();
        Ok(json!({"ok": true, "servers": list, "game_here": client.is_some()}))
    })
    .await
    .unwrap_or_else(|_| Err(internal()));
    answer(r)
}

/// Adds the picked servers, one after another, as one job: each copied here, then listed. One
/// that fails leaves nothing behind here (and nothing on the machine changed); the ones before
/// it stay added.
pub async fn api_adopt(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<MachineReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || {
        let r = machine_of(&req)?;
        if req.ids.is_empty() {
            return Err(crate::i18n::Msg::new("adopt.pickOne", "Pick at least one server to add.").en());
        }
        let client = servers::client(&st).ok_or_else(|| crate::i18n::Msg::new("servers.setUpGameComputer", "Set up the game on this computer first: the server's plugins are built with it.").en())?;
        if client.kind == "crossover" && !Path::new(servers::CROSSOVER_WINE).is_file() {
            return Err(crate::i18n::Msg::new("servers.crossoverIsntInstalledApplications2", "CrossOver isn't installed in Applications. It's needed here to build the server's plugins.").en());
        }
        let root = servers::root_for(&client)?;
        // (looked at again now: what's added is what's there)
        let found = scan(&r)?;
        let all = servers::load();
        let mut picked = Vec::new();
        for id in &req.ids {
            let f = found.iter().find(|f| &f.id == id).ok_or_else(|| crate::i18n::Msg::new("adopt.notThereNow", "{{id}} isn't on the machine any more.").arg("id", id).en())?;
            let v = view(f, &r, &all, Some(&root), None);
            if v["status"] != "ok" {
                return Err(format!("{}: {}", v["name"].as_str().unwrap_or(id), v["why"].as_str().unwrap_or("")));
            }
            picked.push(f.clone());
        }
        let steps: Vec<setup::Step> = picked
            .iter()
            .map(|f| setup::server_step(&f.game, &format!("adopt-{}", f.id), crate::i18n::Msg::new("adopt.copying", "Copying {{name}} from {{host}} ({{size}})").arg("name", f.name.as_deref().unwrap_or(&f.id)).arg("host", &r.host).arg("size", &gb(f.bytes)).en(), 1.0 + f.bytes as f64 / 1e9))
            .collect();
        let job = setup::start_job("adopt", steps, move |job| {
            let mut notes = Vec::new();
            for f in &picked {
                job.run(&format!("{}/adopt-{}", f.game, f.id), || adopt_one(job, &r, f, &root, &client, &mut notes))?;
            }
            for n in notes {
                setup::Progress::note(job, &n);
            }
            Ok(())
        })?;
        Ok(json!({"ok": true, "job": job}))
    })
    .await
    .unwrap_or_else(|_| Err(internal()));
    answer(r)
}

fn adopt_one(job: &setup::Job, r: &crate::remote::RemoteInfo, f: &Found, root: &Path, client: &crate::steam::Install, notes: &mut Vec<String>) -> Result<(), String> {
    let dir = root.join(&f.id);
    if dir.exists() || servers::get(&f.id).is_some() {
        return Err(crate::i18n::Msg::new("adopt.folderThere", "A folder named {{id}} is already in this computer's servers folder.").arg("id", &f.id).en());
    }
    // (copied beside it first, moved in place whole: a copy cut off leaves nothing)
    let part = root.join(format!(".{}.adopting", f.id));
    let _ = std::fs::remove_dir_all(&part);
    std::fs::create_dir_all(part.join(&f.game)).map_err(|e| e.to_string())?;
    let total = f.bytes.max(1);
    let done = (|| {
        let got = pull(r, f, &part.join(&f.game), &|n| {
            setup::Progress::fraction(job, (n as f64 / total as f64).min(1.0));
            setup::Progress::detail(job, &format!("{} / {}", gb(n), gb(total)));
        })?;
        if !got.skipped.is_empty() {
            notes.push(crate::i18n::Msg::new("adopt.filesLeftOut", "{{name}}: {{count}} files weren't copied here (logs, demos, very big files or names this computer can't use). They stay on the machine as they are.").arg("name", f.name.as_deref().unwrap_or(&f.id)).arg("count", &got.skipped.len()).en());
        }
        let c = read_copy(&part.join(&f.game));
        let e = entry_for(f, &c, r, dir.clone(), &client.kind, client.bottle.clone(), notes)?;
        std::fs::rename(&part, &dir).map_err(|err| err.to_string())?;
        // (marked as made by the app: it's this app's server now, Delete included)
        std::fs::write(dir.join(".loner-strike-server"), &e.id).map_err(|err| err.to_string())?;
        servers::edit(|l| {
            if !l.iter().any(|x| x.id == e.id) {
                l.push(e.clone());
            }
        })
    })();
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&part);
        if servers::get(&f.id).is_none() {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
    done
}

/// A size as the page writes it (Backup's bytes(): 1 GB = 10^9 bytes), so the copy's progress and
/// the "found" list say the same number
fn gb(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1e9)
    } else {
        format!("{} MB", (bytes as f64 / 1e6).round().max(1.0) as u64)
    }
}

fn internal() -> String {
    crate::i18n::Msg::new("extras.lonerStrikeHitAnInternal", "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.").en()
}

fn forbidden() -> (StatusCode, Json<Value>) {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

fn answer(r: Result<Value, String>) -> (StatusCode, Json<Value>) {
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_says_its_size_as_the_found_list_does() {
        // (bench proof: the list said 552 MB, the copy 526 MB, for the same server)
        assert_eq!(gb(552_400_000), "552 MB");
        assert_eq!(gb(2_130_000_000), "2.1 GB");
        assert_eq!(gb(10), "1 MB");
    }

    fn found(args: &[&str]) -> Found {
        Found {
            id: "loner-strike-alone-together".into(),
            game: "cstrike".into(),
            args: args.iter().map(|s| s.to_string()).collect(),
            active: "active".into(),
            components: [("core".to_string(), Some("9e48".to_string())), ("foundation".to_string(), Some("11ee".to_string()))].into_iter().collect(),
            name: Some("Loner-Strike | Classic | Human-like Bots".into()),
            bytes: 2_000_000_000,
            files: 18_000,
            ..Default::default()
        }
    }

    /// The live 1.1.0 Classic server's start options (2026-12-21), as its unit has them
    const LIVE: &[&str] = &["-console", "-game", "cstrike", "-port", "27015", "-condebug", "+sv_lan", "0", "+maxplayers", "32", "+map", "de_dust2", "+sv_maxupdaterate", "101", "+sv_minupdaterate", "30", "+sv_maxrate", "100000", "+sv_minrate", "25000", "-pingboost", "1", "+sys_ticrate", "300", "+ip", "0.0.0.0", "+exec", "lsrcon.cfg"];

    fn machine() -> crate::remote::RemoteInfo {
        crate::remote::RemoteInfo { host: "203.0.113.10".into(), user: "cs".into(), key: "/k".into(), ssh_port: 22, host_key: Some("SHA256:box".into()) }
    }

    #[test]
    fn a_live_servers_start_options_are_all_the_apps_own() {
        let f = found(LIVE);
        assert_eq!(f.port(), Some(27015));
        assert_eq!(f.visibility(), "listed");
        let (extra, tick, dropped) = f.own_options();
        assert!(extra.is_empty() && tick.is_none() && dropped.is_empty(), "{extra:?} {tick:?} {dropped:?}");
    }

    #[test]
    fn options_the_app_doesnt_write_are_kept_or_said() {
        let mut a: Vec<&str> = LIVE.to_vec();
        a.extend(["+sys_ticrate", "500", "-pingboost", "2", "+log", "on", "+sv_cheats", "\"1;quit\""]);
        let f = found(&a);
        let (extra, tick, dropped) = f.own_options();
        assert_eq!(tick, Some(500));
        assert_eq!(extra, vec!["-pingboost", "2", "+log", "on"]);
        assert_eq!(dropped, vec!["+sv_cheats \"1;quit\""]);
        let unlisted = found(&["-game", "czero", "-port", "27017", "-nomaster", "+sv_lan", "0"]);
        assert_eq!(unlisted.visibility(), "unlisted");
        assert_eq!(found(&["-port", "27017", "-nomaster", "+sv_lan", "1"]).visibility(), "lan");
    }

    #[test]
    fn the_record_keeps_ids_ports_and_leaves_the_website_status_alone() {
        let mut f = found(LIVE);
        f.voice = true;
        f.status = Some(FoundStatus { listen: Some(8092), address: Some("play.example.com:27016".into()) });
        f.hltv = Some(FoundHltv { enabled: false, port: Some(27020), hostname: Some("Loner-Strike | Classic | Human-like Bots TV".into()), delay: Some("30".into()), maxclients: Some("32".into()), ..Default::default() });
        let c = Copied { name: Some("Loner-Strike | Classic | Human-like Bots".into()), ls_listed: true, bots_when_empty: Some(true), own_copies: false };
        let mut notes = vec![];
        let e = entry_for(&f, &c, &machine(), PathBuf::from("/servers/loner-strike-alone-together"), "linux", None, &mut notes).unwrap();
        assert_eq!((e.id.as_str(), e.port, e.visibility.as_str(), e.maxplayers, e.map.as_str()), ("loner-strike-alone-together", 27015, "listed", 32, "de_dust2"));
        assert!(e.ready && !e.imported && e.ls_listed && e.voice.enabled && !e.chatty.enabled && !e.own_copies);
        assert_eq!(e.bots_when_empty, Some(true));
        assert!(!e.web_status.enabled, "the machine's status page isn't the app's to change here");
        assert_eq!(e.web_status.port, Some(8092), "shared control keeps its port");
        assert_eq!(crate::control::agent::port(&e), 9092);
        assert_eq!(e.public_address.as_deref(), Some("play.example.com:27016"));
        assert!(!e.hltv.enabled && e.hltv.name.is_empty(), "the default TV name stays the default");
        assert_eq!(e.remote.as_ref().unwrap().host_key.as_deref(), Some("SHA256:box"));
        assert!(e.extra_args.is_empty() && e.tick_rate.is_none() && e.listen_ip.is_empty());
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn only_servers_the_app_can_take_are_offered() {
        let mut f = found(LIVE);
        assert!(f.unsupported().is_none());
        f.components.clear();
        assert!(f.unsupported().is_some(), "no record: can't be updated");
        let mut g = found(&["-game", "valve", "-port", "27015"]);
        g.game = "valve".into();
        assert!(g.unsupported().is_some());
        assert!(found(&["-game", "cstrike"]).unsupported().is_some(), "no port");
        let out = "noise\nLS-SCAN {\"servers\": [{\"id\": \"ok-1\", \"game\": \"cstrike\"}, {\"id\": \"../etc\"}, {\"id\": \"Bad\"}]}\n";
        let list = parse_scan(out).unwrap();
        assert_eq!(list.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), vec!["ok-1"]);
        assert!(parse_scan("python3: not found").is_err());
    }

    /// A tar as PACK_PY sends it, with what a hacked game could leave in its folder
    fn tar_of(items: &[(&str, &[u8], tar::EntryType)]) -> Vec<u8> {
        let mut b = tar::Builder::new(Vec::new());
        for (path, data, kind) in items {
            let mut h = tar::Header::new_gnu();
            h.set_entry_type(*kind);
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            // (set as raw bytes: the builder would refuse "..")
            let name = h.as_old_mut().name.as_mut();
            name[..path.len()].copy_from_slice(path.as_bytes());
            h.set_cksum();
            b.append(&h, *data).unwrap();
        }
        b.into_inner().unwrap()
    }

    #[test]
    fn a_copy_takes_plain_files_inside_its_folder_only() {
        let t = tar_of(&[
            ("addons/amxmodx/configs/plugins.ini", b"gamemodes.amxx\n", tar::EntryType::Regular),
            ("addons/amxmodx/data/gamemodes/panel_rcon.txt", b"secret\n", tar::EntryType::Regular),
            ("maps/de_dust2.bsp", b"BSP", tar::EntryType::Regular),
            ("../outside.txt", b"x", tar::EntryType::Regular),
            ("/etc/passwd", b"x", tar::EntryType::Regular),
            ("addons/link", b"", tar::EntryType::Symlink),
            ("run.sh", b"#!/bin/sh", tar::EntryType::Regular),
        ]);
        let dir = setup::TempDir::new().unwrap();
        let got = unpack(&mut t.as_slice(), &dir.0, &|_| {}).unwrap();
        assert_eq!(got.files, 3);
        assert!(dir.0.join("maps/de_dust2.bsp").is_file() && dir.0.join("addons/amxmodx/configs/plugins.ini").is_file());
        assert!(!dir.0.parent().unwrap().join("outside.txt").exists() && !dir.0.join("etc/passwd").exists() && !dir.0.join("run.sh").exists());
        assert_eq!(got.skipped.len(), 4, "{:?}", got.skipped);
        assert!(unpack(&mut tar_of(&[]).as_slice(), &dir.0, &|_| {}).is_err(), "nothing copied is an error");
    }

    #[test]
    fn the_copy_says_how_the_server_was_set() {
        let dir = setup::TempDir::new().unwrap();
        let data = dir.0.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(dir.0.join("addons/metamod")).unwrap();
        std::fs::write(data.join("friends.json"), r#"{"name": "Loner-Strike | Battle Royale", "password": ""}"#).unwrap();
        std::fs::write(data.join("friends.cfg"), "// Written by Loner-Strike\nbot_join_after_player 0\nls_list 1\n").unwrap();
        std::fs::write(dir.0.join("addons/metamod/plugins.ini"), "linux addons/amxmodx/dlls/amxmodx_mm_i386.so\n;linux addons/reunion/reunion_mm_i386.so\n").unwrap();
        let c = read_copy(&dir.0);
        assert_eq!(c, Copied { name: Some("Loner-Strike | Battle Royale".into()), ls_listed: true, bots_when_empty: Some(true), own_copies: false });
        std::fs::write(dir.0.join("addons/metamod/plugins.ini"), "linux addons/reunion/reunion_mm_i386.so\n").unwrap();
        assert!(read_copy(&dir.0).own_copies);
    }

    /// The scripts as the machine runs them, on a stand-in machine here: a home folder with two
    /// servers made by 1.1.0 (units, records, a link the game left), when python3 is here
    #[test]
    fn the_scan_and_the_copy_on_a_stand_in_machine() {
        let Some(py) = ["python3", "python"].into_iter().find(|p| std::process::Command::new(p).arg("-c").arg("import tarfile").output().is_ok_and(|o| o.status.success())) else {
            eprintln!("no python here: skipped");
            return;
        };
        if cfg!(windows) {
            // (dir_fd isn't on Windows' python: the machine is Linux)
            return;
        }
        let home = setup::TempDir::new().unwrap();
        let h = &home.0;
        let units = h.join("units");
        std::fs::create_dir_all(&units).unwrap();
        let at = h.join("loner-strike/servers/alone-together/cstrike");
        std::fs::create_dir_all(at.join("addons/loner-strike")).unwrap();
        std::fs::create_dir_all(at.join("addons/amxmodx/data/gamemodes")).unwrap();
        std::fs::create_dir_all(at.join("maps")).unwrap();
        std::fs::create_dir_all(at.join("logs")).unwrap();
        std::fs::write(at.join("addons/loner-strike/record.json"), r#"{"components": {"core": {"version": "9e48"}, "foundation": {"version": "11ee"}}, "files": {}}"#).unwrap();
        std::fs::write(at.join("addons/amxmodx/data/gamemodes/friends.json"), r#"{"name": "Alone Together", "password": "pw"}"#).unwrap();
        std::fs::write(at.join("maps/de_dust2.bsp"), vec![7u8; 4096]).unwrap();
        std::fs::write(at.join("logs/L1221.log"), b"log").unwrap();
        std::fs::write(h.join("secret.txt"), b"not the game's").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(h.join("secret.txt"), at.join("maps/leak.txt")).unwrap();
        std::fs::write(units.join("lonerstrike-alone-together.service"), format!("[Service]\nExecStart={}\n", LIVE.iter().fold("/usr/local/bin/lsjail --rw $SRV $SRV/hlds_linux".to_string(), |a, w| format!("{a} '{w}'")))).unwrap();
        std::fs::write(units.join("lonerstrike-alone-together-status.service"), "[Service]\nExecStart=/usr/bin/python3 /opt/lonerstrike-status/status.py --listen 8090 --game 27015 --address play.example.com\n").unwrap();
        std::fs::write(units.join("lonerstrike-alone-together-voice.service"), "[Service]\nExecStart=/x/ls-voice\n").unwrap();
        // a folder without a unit isn't a server; a unit without a folder isn't either
        std::fs::create_dir_all(h.join("loner-strike/servers/stray/cstrike")).unwrap();
        std::fs::write(units.join("lonerstrike-gone.service"), "[Service]\nExecStart=/x -port 27019\n").unwrap();
        let state = r#"{"lonerstrike-alone-together is-active": "active", "lonerstrike-alone-together is-enabled": "enabled", "lonerstrike-alone-together-voice is-enabled": "enabled"}"#;
        let run = |script: &str, args: &[&str]| {
            std::process::Command::new(py).arg("-I").arg("-S").arg("-c").arg(script).args(args).env("LS_HOME", h).env("LS_UNIT_DIR", &units).env("LS_FAKE_STATE", state).output().unwrap()
        };
        let o = run(&scan_py(), &[]);
        let list = parse_scan(&String::from_utf8_lossy(&o.stdout)).unwrap_or_else(|e| panic!("{e} {}", String::from_utf8_lossy(&o.stderr)));
        assert_eq!(list.len(), 1);
        let f = &list[0];
        assert_eq!((f.id.as_str(), f.port(), f.running(), f.voice, f.name.as_deref()), ("alone-together", Some(27015), true, true, Some("Alone Together")));
        assert_eq!(f.status, Some(FoundStatus { listen: Some(8090), address: Some("play.example.com".into()) }));
        assert_eq!(f.components.get("foundation"), Some(&Some("11ee".to_string())));
        assert!(f.unsupported().is_none(), "{:?}", f.unsupported());
        let o = run(&pack_py(), &["loner-strike/servers/alone-together/cstrike"]);
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let dest = setup::TempDir::new().unwrap();
        let got = unpack(&mut o.stdout.as_slice(), &dest.0, &|_| {}).unwrap();
        assert_eq!(got.files, 3, "record, friends and the map; not the log, not the link");
        assert_eq!(std::fs::read(dest.0.join("maps/de_dust2.bsp")).unwrap().len(), 4096);
        assert!(!dest.0.join("maps/leak.txt").exists() && !dest.0.join("logs").exists());
        assert_eq!(read_copy(&dest.0).name.as_deref(), Some("Alone Together"));
        // (a path that climbs out isn't packed at all)
        assert!(!run(&pack_py(), &["loner-strike/../secret.txt"]).status.success());
    }
}
