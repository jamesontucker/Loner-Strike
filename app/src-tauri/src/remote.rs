//! Servers on a Linux machine somewhere else (a VPS): everything goes over SSH with the
//! player's own key, through a session the app keeps open while it's in use (ssh2: the
//! same on Mac and Windows, nothing needed on the computer). Nothing listens on the
//! server but the game and SSH.
//!
//! On the server (see SETUP_SH): Valve's server under ~/loner-strike/servers/<id>, the
//! Linux builds of Metamod-P, AMX Mod X and ReGameDLL, a systemd service per server
//! (lonerstrike-<id>: runs without the app, restarts on a crash or a reboot), and a small
//! `lsctl` helper for managing it by hand over SSH.

use serde::{Deserialize, Serialize};
use ssh2::Session;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Where and how to reach the machine.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RemoteInfo {
    pub host: String,
    #[serde(default = "default_user")]
    pub user: String,
    /// The private key file on this computer (OpenSSH format, ed25519 or RSA)
    pub key: PathBuf,
    #[serde(default = "default_ssh_port")]
    pub ssh_port: u16,
    /// The machine's identity (SHA-256 of its host key), saved on first connect; a
    /// different one later means something is pretending to be it, so the app won't connect
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_key: Option<String>,
}

fn default_user() -> String {
    "ubuntu".into()
}

fn default_ssh_port() -> u16 {
    22
}

impl RemoteInfo {
    fn label(&self) -> String {
        format!("{}@{}:{}", self.user, self.host, self.ssh_port)
    }
}

/// A Linux server's update that may be put back (2.0, no root code): before its machine's part,
/// what it changes there is kept in the server's own folder (`.ls-update/keep.tar`, the paths that
/// weren't there in `absent`), in the game's sandbox. Until the app makes the update final
/// (update_final), the game's unit puts it back before any start (PUT_BACK_SH in its
/// ExecStartPre), so a cut-off update, a closed app or a reboot never starts the server half
/// updated; the app puts it back at once when the machine's part fails. All of it runs as the game,
/// in its sandbox: a hacked game could change the kept copy, but nothing it couldn't change anyway.
/// Answers by exit code (and a fixed word) only.
pub const UPDATE_KEEP: &str = ".ls-update";

/// Puts a kept update back, in a server's folder (the unit's ExecStartPre and update_put_back):
/// every kept file as it was, the ones that weren't there removed, then the copy goes. No `$`, `%`
/// or `'` (it sits in a unit file, quoted). A copy still being made (no keep.tar) goes too: the
/// machine's part never began.
pub const PUT_BACK_SH: &str = "if [ -f .ls-update/keep.tar ]; then tar -xpf .ls-update/keep.tar --no-same-owner && { [ ! -s .ls-update/absent ] || xargs -0 rm -rf -- < .ls-update/absent; } && rm -rf .ls-update; else rm -rf .ls-update .ls-update.new; fi";

/// The paths an update keeps: `changes` (the app's own list, relative to the server's folder;
/// anything absolute or with `..` left out), and with a new bot brain what the machine's own setup
/// replaces too (the game's addons/, dlls/ and liblist.gam; the engine's files: keep_sh)
pub fn keep_paths(game: &str, changes: &[String], brain: bool) -> Vec<String> {
    let mut v: Vec<String> = changes.iter().filter(|p| !p.is_empty() && !p.starts_with('/') && !p.split('/').any(|c| c.is_empty() || c == "." || c == "..")).cloned().collect();
    if brain {
        for x in ["addons", "dlls", "liblist.gam"] {
            v.push(format!("{game}/{x}"));
        }
    }
    v.sort();
    v.dedup();
    v
}

/// The command that keeps them, in the server's folder (run in the game's sandbox: exec_in)
pub fn keep_sh(id: &str, paths: &[String], brain: bool) -> String {
    let mut out = format!(
        "set -e\ncd \"$HOME\"/{dir}\nrm -rf .ls-update.new .ls-update\nmkdir .ls-update.new\n: > .ls-update.new/list\n: > .ls-update.new/absent\nls_keep() {{ if [ -e \"$1\" ] || [ -L \"$1\" ]; then printf '%s\\0' \"$1\" >> .ls-update.new/list; else printf '%s\\0' \"$1\" >> .ls-update.new/absent; fi; }}\n",
        dir = shell_quote(&server_dir(id))
    );
    for p in paths {
        out.push_str(&format!("ls_keep {}\n", shell_quote(p)));
    }
    if brain {
        // (the engine: every file beside the game folders)
        out.push_str("find . -maxdepth 1 \\( -type f -o -type l \\) ! -name '.*' -print0 >> .ls-update.new/list\n");
    }
    // (a dot now and then: a big addons folder takes a while, and the connection waits for output)
    // (GNU tar's options before the names: an --exclude after them would be refused)
    out.push_str("tar -cf .ls-update.new/keep.tar --exclude='*/logs/*' --exclude='*.log' --checkpoint=2000 --checkpoint-action=dot --null -T .ls-update.new/list\nmv .ls-update.new .ls-update\necho\necho LS-KEPT\n");
    out
}

/// Keeps what an update changes on its machine (see UPDATE_KEEP). Ok(false): this machine runs the
/// app's work without the game's limits (an old systemd, no sudo): nothing kept, the update goes on
/// as before 2.0.
pub fn update_keep(r: &RemoteInfo, id: &str, game: &str, changes: &[String], brain: bool) -> Result<bool, String> {
    if crate::gamelimits::of(r)?.is_none() {
        return Ok(false);
    }
    let (code, out) = exec_in(r, &keep_sh(id, &keep_paths(game, changes, brain), brain))?;
    if code != 0 || !out.contains("LS-KEPT") {
        let why = out.lines().map(str::trim).filter(|l| !l.is_empty() && !l.chars().all(|c| c == '.')).last().unwrap_or("").to_string();
        return Err(problem(&out).unwrap_or_else(|| crate::i18n::Msg::new("remote.updateNotKept", "Couldn't keep a copy of what the update changes on the server, so nothing was changed ({{reason}}). Free some space on it, then try again.").arg("reason", &why).en()));
    }
    Ok(true)
}

/// The update went in on its machine: the kept copy goes, so nothing puts it back any more
pub fn update_final(r: &RemoteInfo, id: &str) -> Result<(), String> {
    let (code, out) = exec_in(r, &format!("cd \"$HOME\"/{} && rm -rf {UPDATE_KEEP}", shell_quote(&server_dir(id))))?;
    if code != 0 {
        return Err(out.trim().to_string());
    }
    Ok(())
}

/// Puts a kept update back now (as the unit would at the next start)
pub fn update_put_back(r: &RemoteInfo, id: &str) -> Result<(), String> {
    let (code, out) = exec_in(r, &format!("cd \"$HOME\"/{} && {PUT_BACK_SH}", shell_quote(&server_dir(id))))?;
    if code != 0 {
        return Err(out.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string());
    }
    Ok(())
}

/// A server's folder on the machine (relative to the user's home).
pub fn server_dir(id: &str) -> String {
    format!("loner-strike/servers/{id}")
}

pub fn unit(id: &str) -> String {
    format!("lonerstrike-{id}")
}

/// The HLTV service that goes with a server (started and stopped with it).
pub fn hltv_unit(id: &str) -> String {
    format!("lonerstrike-{id}-hltv")
}

// ---- the connection --------------------------------------------------------------------

// open sessions, with the fingerprint each one was verified against. Two per machine:
// one for long work (uploads, setup, downloads) and one for quick checks (status,
// console, server commands), so a long transfer never makes a live page look offline.
static SESSIONS: Mutex<Option<HashMap<String, (Arc<Mutex<Session>>, String)>>> = Mutex::new(None);

fn connect(r: &RemoteInfo) -> Result<Session, String> {
    let addr = (r.host.as_str(), r.ssh_port)
        .to_socket_addrs()
        .map_err(|_| crate::i18n::Msg::new("remote.couldntFindCheckTheAddress", "Couldn't find {{host}}. Check the address.").arg("host", &r.host).en())?
        .next()
        .ok_or_else(|| crate::i18n::Msg::new("remote.couldntFind", "Couldn't find {{host}}.").arg("host", &r.host).en())?;
    let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
        .map_err(|_| crate::i18n::Msg::new("remote.couldntReachOnPortCheck", "Couldn't reach {{host}} on port {{ssh_port}}. Check the machine is running and SSH (TCP 22) is open.").arg("host", &r.host).arg("ssh_port", &r.ssh_port).en())?;
    let mut s = Session::new().map_err(|e| e.to_string())?;
    s.set_tcp_stream(tcp);
    s.set_timeout(30_000);
    s.handshake().map_err(|e| crate::i18n::Msg::new("remote.sshDidntStart", "SSH didn't start ({{reason}}).").arg("reason", &e).en())?;
    check_identity(&s, r)?;
    if !r.key.is_file() {
        return Err(crate::i18n::Msg::new("remote.keyFileIsnt", "The key file {{key}} isn't there.").arg("key", &r.key.display()).en());
    }
    let first = std::fs::read_to_string(&r.key).unwrap_or_default();
    if first.starts_with("PuTTY-User-Key-File") {
        return Err(crate::i18n::Msg::new("remote.thatsAPuttyKeyPpk", "That's a PuTTY key (.ppk). Export it as an OpenSSH key in PuTTYgen (Conversions, then Export OpenSSH key) and pick that.").en().into());
    }
    // libssh2 opens files with the ANSI API on Windows, so a key under a non-ASCII
    // user name (C:\\Users\\José) can't be opened by path: hand it the text instead
    let auth = if r.key.to_string_lossy().is_ascii() || first.is_empty() {
        s.userauth_pubkey_file(&r.user, None, &r.key, None)
    } else {
        s.userauth_pubkey_memory(&r.user, None, &first, None)
    };
    auth.map_err(|e| {
        if first.contains("ENCRYPTED") || e.message().contains("passphrase") {
            "That key has a passphrase, which isn't supported yet. Make a key without one for the server.".to_string()
        } else {
            format!(
                "The server didn't accept the key for {} ({}). Check the user name{} and that this key was added to the server.",
                r.user,
                e.message(),
                // the usual mix-up: hosts differ in which account they give you
                match r.user.as_str() {
                    "ubuntu" => " (Hetzner, DigitalOcean and Vultr use root)",
                    "root" => " (Oracle and AWS use ubuntu)",
                    _ => "",
                }
            )
        }
    })?;
    if !s.authenticated() {
        return Err(crate::i18n::Msg::new("remote.serverDidntAcceptKey", "The server didn't accept the key.").en().into());
    }
    s.set_keepalive(true, 30);
    Ok(s)
}

/// The machine's fingerprint, written the way `ssh` shows it: SHA256:<base64, no padding>.
fn fingerprint(s: &Session) -> Option<String> {
    s.host_key_hash(ssh2::HashType::Sha256).map(|h| format!("SHA256:{}", base64_nopad(h)))
}

fn base64_nopad(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..=c.len() {
            out.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
        }
    }
    out
}

/// Whether this computer's SSH has the machine on record (~/.ssh/known_hosts) with this key.
fn in_known_hosts(s: &Session, r: &RemoteInfo) -> bool {
    let (Some((key, _)), Some(home)) = (s.host_key(), dirs::home_dir()) else { return false };
    let Some(kh) = known_hosts(s, &home) else { return false };
    matches!(kh.check_port(&r.host, r.ssh_port, key), ssh2::CheckResult::Match)
}

/// This computer's ~/.ssh/known_hosts, read by the app (libssh2 can't open paths
/// with non-ASCII characters on Windows). Lines it doesn't understand are skipped.
fn known_hosts(s: &Session, home: &std::path::Path) -> Option<ssh2::KnownHosts> {
    let text = std::fs::read_to_string(home.join(".ssh/known_hosts")).ok()?;
    let mut kh = s.known_hosts().ok()?;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let _ = kh.read_str(line, ssh2::KnownHostFileKind::OpenSSH);
    }
    Some(kh)
}

/// A first look at a machine, before setting anything up: its fingerprint (for the
/// player to confirm), whether this computer's SSH already knows it, and its CPU type.
/// Uses a connection of its own that isn't kept, since the identity isn't confirmed yet.
pub fn probe(r: &RemoteInfo) -> Result<(String, bool, String), String> {
    let mut first = r.clone();
    first.host_key = None;
    let s = connect(&first)?;
    // it answers now: the next real connection tries straight away
    forget_down(r);
    let fp = fingerprint(&s).ok_or_else(|| crate::i18n::Msg::new("remote.serverDidntIdentifyItself", "The server didn't identify itself.").en())?;
    let known = in_known_hosts(&s, r);
    let mut arch = String::new();
    let mut ch = s.channel_session().map_err(|e| e.to_string())?;
    ch.exec("uname -m").map_err(|e| e.to_string())?;
    let _ = ch.read_to_string(&mut arch);
    let _ = ch.wait_close();
    Ok((fp, known, arch.trim().to_string()))
}

/// Is this really the machine? Its key must match what this computer's SSH has on
/// record for it (~/.ssh/known_hosts) and what the app saved the first time.
fn check_identity(s: &Session, r: &RemoteInfo) -> Result<(), String> {
    const CHANGED: &str = "The server's identity has changed since this computer last connected, so the app won't connect. If you rebuilt the machine, run ssh-keygen -R with its address, then delete this server in Loner-Strike and make it again with New server. Otherwise don't connect: someone may be intercepting the connection.";
    let (key, _) = s.host_key().ok_or_else(|| crate::i18n::Msg::new("remote.serverDidntIdentifyItself", "The server didn't identify itself.").en())?;
    if let Some(kh) = dirs::home_dir().and_then(|home| known_hosts(s, &home)) {
        if let ssh2::CheckResult::Mismatch = kh.check_port(&r.host, r.ssh_port, key) {
            return Err(CHANGED.into());
        }
    }
    if let Some(expected) = &r.host_key {
        if fingerprint(s).as_deref() != Some(expected.as_str()) {
            return Err(CHANGED.into());
        }
    }
    Ok(())
}



/// The open session for a machine (opened on first use, reopened if it dropped).
/// Only for a machine whose identity was confirmed (r.host_key): the probe before
/// setup uses its own connection that's never kept. `quick`: the quick checks' session.
fn session(r: &RemoteInfo, quick: bool) -> Result<Arc<Mutex<Session>>, String> {
    let expected = r.host_key.clone().ok_or_else(|| crate::i18n::Msg::new("remote.serversIdentityHasntBeen", "The server's identity hasn't been confirmed.").en())?;
    let key = session_key(r, quick);
    if let Some((s, fp)) = SESSIONS.lock().unwrap().as_ref().and_then(|m| m.get(&key).cloned()) {
        if fp == expected {
            return Ok(s);
        }
    }
    // a machine that just didn't answer isn't tried again straight away, so the page's
    // regular checks don't each wait out the connection timeout
    // (with the reason it gave: a changed identity or a refused key is worth seeing as is)
    if let Some((_, why)) = DOWN.lock().unwrap().as_ref().and_then(|m| m.get(&down_key(r)).cloned()).filter(|(t, _)| t.elapsed() < Duration::from_secs(20)) {
        return Err(why);
    }
    // connecting happens outside the list's lock (it can take seconds), so other
    // machines aren't held up; connect() checks the identity against r.host_key
    let s = match connect(r) {
        Ok(s) => s,
        Err(e) => {
            DOWN.lock().unwrap().get_or_insert_with(HashMap::new).insert(down_key(r), (std::time::Instant::now(), e.clone()));
            return Err(e);
        }
    };
    forget_down(r);
    let fp = fingerprint(&s).ok_or_else(|| crate::i18n::Msg::new("remote.serverDidntIdentifyItself", "The server didn't identify itself.").en())?;
    let mut all = SESSIONS.lock().unwrap();
    let all = all.get_or_insert_with(HashMap::new);
    // another thread may have connected meanwhile: use one session per machine
    if let Some((s, fp)) = all.get(&key) {
        if *fp == expected {
            return Ok(s.clone());
        }
    }
    let s = Arc::new(Mutex::new(s));
    all.insert(key, (s.clone(), fp));
    Ok(s)
}

fn session_key(r: &RemoteInfo, quick: bool) -> String {
    if quick {
        format!("{}|quick", r.label())
    } else {
        r.label()
    }
}

/// A machine with a given key: fixing the key (or picking another) isn't held back by
/// the last attempt's refusal
fn down_key(r: &RemoteInfo) -> String {
    format!("{}|{}", r.label(), r.key.display())
}

fn forget_down(r: &RemoteInfo) {
    if let Some(m) = DOWN.lock().unwrap().as_mut() {
        m.remove(&down_key(r));
    }
}

/// Machines that didn't answer, and when
static DOWN: Mutex<Option<HashMap<String, (std::time::Instant, String)>>> = Mutex::new(None);

fn drop_session(r: &RemoteInfo, quick: bool) {
    if let Some(all) = SESSIONS.lock().unwrap().as_mut() {
        all.remove(&session_key(r, quick));
    }
}

/// Runs `f` on the session, once more on a fresh one if the first try failed on the
/// connection (it may have dropped while idle).
fn with_session<T>(r: &RemoteInfo, f: impl Fn(&Session) -> Result<T, ssh2::Error>) -> Result<T, String> {
    for attempt in 0..2 {
        let s = session(r, false)?;
        let s = s.lock().unwrap();
        match f(&s) {
            Ok(v) => return Ok(v),
            Err(e) if attempt == 0 => {
                drop(s);
                drop_session(r, false);
                let _ = e;
            }
            Err(e) => return Err(crate::i18n::Msg::new("remote.couldntConnectCheckMachine", "Couldn't connect to {{host}} ({{reason}}). Check the machine is running.").arg("host", &r.host).arg("reason", &e).en()),
        }
    }
    unreachable!()
}

/// [Caps] What one command may print (a `find` of a big server folder is a few MB).
const MAX_OUTPUT: u64 = 32 << 20;
/// [Caps] The biggest file read whole from the machine: a long HLTV demo (a full match is
/// 50-150 MB; demos.rs scans up to 1 GB).
pub const MAX_READ: u64 = 1 << 30;

fn too_big_read() -> ssh2::Error {
    ssh2::Error::new(ssh2::ErrorCode::Session(-7), "That file on the server is over 1 GB, too big to copy here")
}

/// Runs a shell command; its exit code and output (stderr folded in).
pub fn exec(r: &RemoteInfo, cmd: &str) -> Result<(i32, String), String> {
    with_session(r, |s| {
        s.set_timeout(120_000);
        let mut ch = s.channel_session()?;
        ch.exec(&format!("{cmd} 2>&1"))?;
        // console text is Latin-1 (accented player names): bytes, not UTF-8
        let mut out = Vec::new();
        let _ = (&mut ch).take(MAX_OUTPUT).read_to_end(&mut out); // [Caps]
        ch.wait_close()?;
        Ok((ch.exit_status()?, crate::rcon::latin1(&out)))
    })
}

/// Like exec, for status checks and server commands: on the quick checks' own
/// connection (never held up by an upload or Valve's download); if another check holds
/// it for more than a few seconds it says so instead of waiting.
pub fn exec_quick(r: &RemoteInfo, cmd: &str) -> Result<(i32, String), String> {
    exec_quick_for(r, cmd, 15)
}

/// exec_quick with a longer limit, for commands that take a while to finish (stopping a
/// server) but shouldn't wait behind an upload.
pub fn exec_quick_for(r: &RemoteInfo, cmd: &str, secs: u32) -> Result<(i32, String), String> {
    with_session_quick(r, |s, started| {
        s.set_timeout(secs * 1000);
        let mut ch = s.channel_session()?;
        ch.exec(&format!("{cmd} 2>&1"))?;
        // from here the command has run: never again on a retry (a kick or a ban twice)
        started.set(true);
        let mut out = Vec::new();
        let _ = (&mut ch).take(MAX_OUTPUT).read_to_end(&mut out); // [Caps]
        ch.wait_close()?;
        Ok((ch.exit_status()?, crate::rcon::latin1(&out)))
    })
}

// ---- in a server's folder: with the game's own limits (gamelimits.rs) -------------------------

/// exec, in a server's folder
pub fn exec_in(r: &RemoteInfo, cmd: &str) -> Result<(i32, String), String> {
    let l = crate::gamelimits::of(r)?;
    exec(r, &crate::gamelimits::command(l.as_ref(), cmd))
}

/// exec_quick_for, in a server's folder
pub fn exec_quick_in(r: &RemoteInfo, cmd: &str, secs: u32) -> Result<(i32, String), String> {
    let l = crate::gamelimits::of(r)?;
    exec_quick_for(r, &crate::gamelimits::command(l.as_ref(), cmd), secs)
}

/// A script all of which is in a server's folder, its output passed on line by line
pub fn script_in(r: &RemoteInfo, text: &str, line: impl FnMut(&str)) -> Result<i32, String> {
    let l = crate::gamelimits::of(r)?;
    exec_stream(r, &crate::gamelimits::shell(l.as_ref()), text.as_bytes(), line)
}

/// A script with parts in a server's folder (gamelimits::script)
pub fn exec_script(r: &RemoteInfo, text: &str, line: impl FnMut(&str)) -> Result<i32, String> {
    let l = crate::gamelimits::of(r)?;
    exec_stream(r, "bash -s", crate::gamelimits::script(l.as_ref(), text).as_bytes(), line)
}

/// Writes a file in a server's folder (making the folders it's in), replacing what's in it: only
/// once all of it has come, so a connection cut part way leaves the file as it was. (Written into,
/// not replaced: the file may be a link, or one that shared control's service holds.)
pub fn write_in(r: &RemoteInfo, path: &str, data: &[u8]) -> Result<(), String> {
    let l = crate::gamelimits::of(r)?;
    let within = held_to(path)?;
    let cmd = write_in_sh(path, data.len(), within.as_deref());
    let mut last = String::new();
    let code = exec_stream(r, &crate::gamelimits::filter(l.as_ref(), &cmd), data, |l| {
        if !l.trim().is_empty() {
            last = l.trim().to_string();
        }
    })
    .map_err(|e| {
        // (cut off part way: nothing changed, which is worth saying)
        match e.strip_prefix(&format!("The connection to {} dropped (", r.host)).and_then(|why| why.strip_suffix(").")) {
            Some(why) => crate::i18n::Msg::new("remote.savingCutOff", "The connection to {{host}} dropped while saving {{path}} ({{reason}}), so it wasn't changed. Try again.").arg("host", &r.host).arg("path", path).arg("reason", why).en(),
            None => e,
        }
    })?;
    if code != 0 {
        return Err(problem(&last).unwrap_or_else(|| crate::i18n::Msg::new("remote.couldntSave", "Couldn't save {{path}} ({{reason}}).").arg("path", path).arg("reason", &last).en()));
    }
    Ok(())
}

fn write_in_sh(path: &str, size: usize, within: Option<&str>) -> String {
    // (the new content whole first, in a file of its own, then written into place)
    let take = format!("exec 2>&1; t=$(mktemp) && cat > \"$t\" && [ \"$(stat -c %s \"$t\")\" = {size} ]");
    let end = "; c=$?; [ -z \"$t\" ] || rm -f -- \"$t\"; [ $c = 0 ]";
    let Some(w) = within else {
        return format!("{take} && p={} && mkdir -p -- \"${{p%/*}}\" && cat \"$t\" > \"$p\"{end}", shell_quote(path));
    };
    // held to the server's folder: the way there checked (INTO_SH), and a file that's a link
    // written through only while it leads to somewhere in it
    let rel = below(w, path);
    let (dir, name) = rel.rsplit_once('/').unwrap_or((".", &rel));
    format!(
        "{take} && F={into} && eval \"$F\" && mkdir -p -- {w} && W=$(realpath -e -- {w}) && ls_into \"$W\" \"$W\" {dir} && p=\"$ls_dir\"/{name} && {{ [ ! -L \"$p\" ] || {{ q=$(realpath -m -- \"$p\"); case \"$q\" in \"$W\"/*) p=$q ;; *) echo \"Not written: outside this server's folder ($p is a link to $q).\"; false ;; esac; }}; }} && cat \"$t\" > \"$p\"{end}",
        w = shell_quote(w),
        dir = shell_quote(dir),
        name = shell_quote(name),
        into = shell_quote(INTO_SH),
    )
}

/// Removes files in a server's folder (paths from the home folder, as write_in's); one that isn't
/// there is fine. Held (ONLY_IN_THE_SERVERS_FOLDER), a path through a folder that's a link out of
/// the server's folder is refused, never removed there (a file that's a link is removed itself).
pub fn remove_in(r: &RemoteInfo, paths: &[String]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut held = Vec::new();
    for p in paths {
        held.push(held_to(p)?);
    }
    let (code, out) = exec_in(r, &remove_sh(paths, &held))?;
    if code != 0 {
        let why = out.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string();
        return Err(problem(&out).unwrap_or_else(|| crate::i18n::Msg::new("remote.couldntRemove", "Couldn't remove it on the server ({{reason}}).").arg("reason", &why).en()));
    }
    Ok(())
}

fn remove_sh(paths: &[String], held: &[Option<String>]) -> String {
    let mut out = format!("exec 2>&1; ls_no='Not removed'; F={}; eval \"$F\"; bad=0\n", shell_quote(INTO_SH));
    for (p, w) in paths.iter().zip(held) {
        match w {
            None => out.push_str(&format!("rm -f -- {} || bad=1\n", shell_quote(p))),
            Some(w) => {
                let rel = below(w, p);
                let (dir, name) = rel.rsplit_once('/').unwrap_or((".", &rel));
                out.push_str(&format!(
                    "if W=$(realpath -e -- {w} 2>/dev/null); then ls_into \"$W\" \"$W\" {dir} look; c=$?; if [ $c = 0 ]; then rm -f -- \"$ls_dir\"/{name} || bad=1; elif [ $c = 1 ]; then bad=1; fi; fi\n",
                    w = shell_quote(w),
                    dir = shell_quote(dir),
                    name = shell_quote(name)
                ));
            }
        }
    }
    out.push_str("[ $bad = 0 ]");
    out
}

/// After a file's content, when it came whole
const READ_END: &[u8] = b"\nLS-READ-END";

/// A file in a server's folder, or None if it isn't there. Any other failure is an error, never
/// an empty file.
pub fn read_file_opt(r: &RemoteInfo, path: &str) -> Result<Option<Vec<u8>>, String> {
    let l = crate::gamelimits::of(r)?;
    let p = shell_quote(path);
    let cmd = crate::gamelimits::filter(l.as_ref(), &format!("export LC_ALL=C; if cat -- {p} 2>/dev/null; then printf '\\nLS-READ-END'; exit 0; fi; cat -- {p} 2>&1 >/dev/null | grep -q 'No such file' && exit 44; exit 45"));
    let (code, mut v, err) = with_session(r, |s| {
        s.set_timeout(120_000);
        let mut ch = s.channel_session()?;
        ch.exec(&cmd)?;
        ch.send_eof()?;
        let mut v = Vec::new();
        (&mut ch).take(MAX_READ + 1).read_to_end(&mut v).map_err(|e| ssh2::Error::new(ssh2::ErrorCode::Session(-7), Box::leak(e.to_string().into_boxed_str())))?;
        if v.len() as u64 > MAX_READ {
            return Err(too_big_read()); // [Caps]
        }
        // (what went wrong before the read itself, a sudo that no longer lets the user in, says so
        // here: the file alone is on the output)
        let mut err = Vec::new();
        let _ = ch.stderr().take(64 << 10).read_to_end(&mut err);
        ch.wait_close()?;
        Ok((ch.exit_status()?, v, crate::rcon::latin1(&err)))
    })?;
    match code {
        // (a read cut off part way is an error, not a shorter file)
        0 if v.ends_with(READ_END) => {
            v.truncate(v.len() - READ_END.len());
            Ok(Some(v))
        }
        44 => Ok(None),
        _ => Err(problem(&err).unwrap_or_else(|| {
            let said = err.lines().map(str::trim).rfind(|l| !l.is_empty()).map(String::from).unwrap_or_else(|| code.to_string());
            crate::i18n::Msg::new("remote.couldntReadTheServers", "Couldn't read the server's {{path}} ({{details}}).").arg("path", path).arg("details", said).en()
        })),
    }
}

/// Runs `f` on the quick checks' session if it's free within a few seconds (long work
/// uses the other session, so only another quick command can be in front).
/// `f` gets a flag to set once its command has started, so a dropped connection after
/// that isn't retried.
fn with_session_quick<T>(r: &RemoteInfo, f: impl Fn(&Session, &std::cell::Cell<bool>) -> Result<T, ssh2::Error>) -> Result<T, String> {
    let started = std::cell::Cell::new(false);
    match quick_once(r, &f, &started) {
        // a session left idle may have been dropped by the machine: one more try on a fresh one
        Err((true, _)) if !started.get() => quick_once(r, &f, &started).map_err(|(_, e)| e),
        other => other.map_err(|(_, e)| e),
    }
}

/// One go of with_session_quick; an error says whether a fresh session might do better.
fn quick_once<T>(r: &RemoteInfo, f: &impl Fn(&Session, &std::cell::Cell<bool>) -> Result<T, ssh2::Error>, ran: &std::cell::Cell<bool>) -> Result<T, (bool, String)> {
    let s = session(r, true).map_err(|e| (false, e))?;
    let started = std::time::Instant::now();
    let guard = loop {
        if let Ok(g) = s.try_lock() {
            break g;
        }
        if started.elapsed() > Duration::from_secs(3) {
            return Err((false, format!("{} is busy with something else. Try again in a moment.", r.host)));
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let res = f(&guard, ran);
    drop(guard);
    res.map_err(|e| {
        // a missing file isn't a broken connection
        let broken = !matches!(e.code(), ssh2::ErrorCode::SFTP(_));
        if broken {
            drop_session(r, true);
        }
        (broken, format!("Couldn't connect to {} ({e}). Check the machine is running.", r.host))
    })
}

/// Runs a command with `input` on its stdin, passing its output on line by line (long jobs).
pub fn exec_stream(r: &RemoteInfo, cmd: &str, input: &[u8], line: impl FnMut(&str)) -> Result<i32, String> {
    exec_feed(r, cmd, |w| if input.is_empty() { Ok(()) } else { w.write_all(input).map_err(|e| format!("The connection to {} dropped ({e}).", r.host)) }, line)
}

/// exec_stream with stdin written by `feed` as the command runs (an upload packed on the
/// way out, never whole in memory). A feed that fails ends the command without
/// finishing its input, and is the error returned.
/// How long writing a command's input may go without the connection taking any of it
const FEED_STALL_MS: u32 = 60_000;

fn exec_feed(r: &RemoteInfo, cmd: &str, feed: impl FnOnce(&mut dyn Write) -> Result<(), String>, mut line: impl FnMut(&str)) -> Result<i32, String> {
    // a connection left idle may have been dropped on the way (nothing keeps it alive):
    // opening the command gets 30 s and, failing that, one more go on a fresh connection
    let mut attempt = 0;
    let (s, mut ch) = loop {
        let s = session(r, false)?;
        let opened = {
            let g = s.lock().unwrap();
            g.set_timeout(30_000);
            // (what the login shell itself prints to stderr before the command, a .bashrc's
            // complaint, isn't the command's: left unread it would keep the channel from ever
            // ending, and the job waiting for good)
            g.channel_session().and_then(|mut ch| {
                ch.handle_extended_data(ssh2::ExtendedData::Ignore)?;
                ch.exec(&format!("{cmd} 2>&1")).map(|_| ch)
            })
        };
        match opened {
            Ok(ch) => break (s, ch),
            Err(e) => {
                drop_session(r, false);
                attempt += 1;
                if attempt >= 2 {
                    return Err(crate::i18n::Msg::new("remote.couldntConnectCheckMachine", "Couldn't connect to {{host}} ({{reason}}). Check the machine is running.").arg("host", &r.host).arg("reason", &e).en());
                }
            }
        }
    };
    let s = s.lock().unwrap();
    // while the input goes up: a minute without the connection taking any is a stalled
    // route, not a slow one (the caller may try again on a fresh connection)
    s.set_timeout(FEED_STALL_MS);
    let mut feed = Some(feed);
    let mut fed: Result<(), String> = Ok(());
    let mut run = || -> Result<i32, ssh2::Error> {
        if let Some(feed) = feed.take() {
            // (nothing reads the command's output meanwhile, so a command fed a lot must
            // keep what it prints until its input has ended, as upload_dir_with's does: what
            // fills the channel meanwhile would stop it reading, and this writing, for good)
            if let Err(e) = feed(&mut ch) {
                // (the command may have ended early, a full disk say, closing its input: then
                // what it printed and its exit say why, not a stalled route)
                if ch.eof() {
                    s.set_timeout(5_000);
                    let mut out = String::new();
                    let _ = ch.read_to_string(&mut out);
                    let _ = ch.wait_close();
                    if let Ok(code) = ch.exit_status() {
                        if code != 0 {
                            for l in out.lines() {
                                line(l);
                            }
                            return Ok(code);
                        }
                    }
                }
                fed = Err(e);
                let _ = ch.close();
                return Ok(-1);
            }
        }
        ch.send_eof()?;
        // setup can be quiet for a while (Valve's download), but not forever: a machine that
        // stops answering ends the job instead of holding the connection
        s.set_timeout(15 * 60 * 1000);
        // read until the command has really finished (a quiet spell isn't the end),
        // passing complete lines on as they come
        let mut pending: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 8192];
        let mut quiet_since = std::time::Instant::now();
        loop {
            match ch.read(&mut chunk) {
                Ok(0) if ch.eof() => break,
                Ok(0) => std::thread::sleep(Duration::from_millis(50)),
                Ok(n) => {
                    quiet_since = std::time::Instant::now();
                    pending.extend_from_slice(&chunk[..n]);
                    while let Some(i) = pending.iter().position(|&b| b == b'\n') {
                        let l: Vec<u8> = pending.drain(..=i).collect();
                        line(String::from_utf8_lossy(&l).trim_end());
                    }
                }
                Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut | std::io::ErrorKind::Interrupted) => {}
                Err(e) => return Err(ssh2::Error::new(ssh2::ErrorCode::Session(-7), Box::leak(e.to_string().into_boxed_str()))),
            }
            // (the end is a read of nothing once the other side has finished, so lines
            // still buffered when it finished are read first)
            // nothing at all for 15 minutes: the machine has stopped answering
            if quiet_since.elapsed() > Duration::from_secs(15 * 60) {
                return Err(ssh2::Error::new(ssh2::ErrorCode::Session(-9), "no answer for 15 minutes"));
            }
        }
        if !pending.is_empty() {
            line(String::from_utf8_lossy(&pending).trim_end());
        }
        ch.wait_close()?;
        ch.exit_status()
    };
    let r2 = run();
    s.set_timeout(30_000);
    drop(s);
    if fed.is_err() {
        // the channel was cut off part way: the connection may be in a bad state
        drop_session(r, false);
    }
    fed?;
    r2.map_err(|e| {
        drop_session(r, false);
        format!("The connection to {} dropped ({e}).", r.host)
    })
}

/// A file in a server's folder, which has to be there
pub fn read_file(r: &RemoteInfo, path: &str) -> Result<Vec<u8>, String> {
    read_file_opt(r, path)?.ok_or_else(|| crate::i18n::Msg::new("remote.couldntReadTheServers", "Couldn't read the server's {{path}} ({{details}}).").arg("path", path).arg("details", "404").en())
}

/// W2 (fastdl.rs): `rel` under `root` is a plain file and no part of the way there is a link
/// (SFTP lstat on each part), so a read of it can't be sent outside the folder.
pub fn plain_file_under(r: &RemoteInfo, root: &str, rel: &str) -> Result<bool, String> {
    with_session(r, |s| {
        let sftp = s.sftp()?;
        let parts: Vec<&str> = rel.split('/').collect();
        let mut p = root.trim_end_matches('/').to_string();
        for (i, part) in parts.iter().enumerate() {
            p = format!("{p}/{part}");
            let ft = sftp.lstat(Path::new(&p))?.file_type();
            let last = i + 1 == parts.len();
            if ft.is_symlink() || (last && !ft.is_file()) || (!last && !ft.is_dir()) {
                return Ok(false);
            }
        }
        Ok(true)
    })
}

/// The files under `dir` on the machine (relative paths, "/" separated).
pub fn list_files(r: &RemoteInfo, dir: &str) -> Result<std::collections::HashSet<String>, String> {
    let (code, out) = exec(r, &format!("cd {} 2>/dev/null && find . -type f -printf '%P\\n'", shell_quote(dir)))?;
    if code != 0 {
        // not there yet: nothing on the machine
        return Ok(Default::default());
    }
    Ok(out.lines().filter(|l| !l.is_empty()).map(String::from).collect())
}

/// Writes a small file on the machine (replacing it): never in a server's folder (write_in).
pub fn write_file(r: &RemoteInfo, path: &str, data: &[u8]) -> Result<(), String> {
    with_session(r, |s| {
        let sftp = s.sftp()?;
        let mut f = sftp.create(Path::new(path))?;
        f.write_all(data).map_err(|e| ssh2::Error::new(ssh2::ErrorCode::Session(-7), Box::leak(e.to_string().into_boxed_str())))?;
        Ok(())
    })
}

/// Counts the bytes read through it (how far an upload has got).
struct Counting<'a, R> {
    inner: R,
    sent: &'a std::cell::Cell<u64>,
    total: u64,
    progress: &'a dyn Fn(u64, u64),
}

impl<R: Read> Read for Counting<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.sent.set(self.sent.get() + n as u64);
        (self.progress)(self.sent.get(), self.total);
        Ok(n)
    }
}

/// Uploads a folder (the files `keep` lets through) into `to` on the machine, as one
/// compressed archive unpacked there, telling `progress` (bytes sent, bytes in all) as
/// the files go up.
pub fn upload_dir_with(r: &RemoteInfo, from: &Path, to: &str, keep: &dyn Fn(&Path) -> bool, progress: &dyn Fn(u64, u64)) -> Result<u64, String> {
    held_to(to)?;
    let files: Vec<PathBuf> = crate::archive::walk(from).into_iter().filter(|f| f.strip_prefix(from).is_ok_and(|rel| keep(rel)) && f.is_file()).collect();
    let total: u64 = files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum();
    let sent = std::cell::Cell::new(0u64);
    let mut count = 0u64;
    // in pieces of about 24 MB, each its own archive: a route that stalls part way costs one
    // piece, sent again on a fresh connection (three tries), not the whole upload
    let mut pieces: Vec<&[PathBuf]> = Vec::new();
    let (mut at, mut size) = (0usize, 0u64);
    for (i, f) in files.iter().enumerate() {
        size += std::fs::metadata(f).map(|m| m.len()).unwrap_or(0);
        if size >= UPLOAD_PIECE || i + 1 - at >= 500 {
            pieces.push(&files[at..=i]);
            at = i + 1;
            size = 0;
        }
    }
    if at < files.len() {
        pieces.push(&files[at..]);
    }
    for piece in pieces {
        let before = sent.get();
        let mut tries = 0;
        loop {
            match upload_piece(r, from, to, piece, &sent, total, progress) {
                Ok(n) => {
                    count += n;
                    break;
                }
                // (the files themselves, or the server refusing them: trying again won't help)
                Err(Piece::Final(e)) => return Err(e),
                Err(Piece::Stalled(e)) => {
                    tries += 1;
                    drop_session(r, false);
                    if tries < 3 {
                        // (a moment for the route, and past the 20 s a failed connection is
                        // remembered for, so the next try really connects again)
                        std::thread::sleep(Duration::from_secs(if tries == 1 { 5 } else { 25 }));
                        forget_down(r);
                    }
                    if tries >= 3 {
                        return Err(crate::i18n::Msg::new("remote.theConnectionToKeptStalling", "The connection to {{host}} kept stalling while sending files ({{reason}}). The route between your internet and the server may be having trouble: try again later.").arg("host", &r.host).arg("reason", &e).en());
                    }
                    sent.set(before);
                    progress(before, total);
                }
            }
        }
    }
    Ok(count)
}

/// Upload pieces this big (before packing), at most
const UPLOAD_PIECE: u64 = 24 * 1024 * 1024;

/// Why a piece of an upload didn't go: worth another try, or not
enum Piece {
    Stalled(String),
    Final(String),
}

/// One piece of an upload: its files packed into the connection and unpacked there.
fn upload_piece(r: &RemoteInfo, from: &Path, to: &str, files: &[PathBuf], sent: &std::cell::Cell<u64>, total: u64, progress: &dyn Fn(u64, u64)) -> Result<u64, Piece> {
    let l = crate::gamelimits::of(r).map_err(Piece::Stalled)?;
    let mut count = 0u64;
    let mut said: Vec<String> = Vec::new();
    let read_error = std::cell::RefCell::new(None::<String>);
    // packed straight into the connection as it goes up (a map pack would otherwise
    // sit whole in memory first); settings (the panel's RCON password, the join
    // password) readable by this user only
    let code = exec_feed(
        r,
        &crate::gamelimits::filter(l.as_ref(), &unpack_sh(to)),
        |w| {
            let gz = flate2::write::GzEncoder::new(w, flate2::Compression::fast());
            let mut tar = tar::Builder::new(gz);
            for file in files {
                let rel = file.strip_prefix(from).unwrap_or(file);
                let name = rel.to_string_lossy().replace('\\', "/");
                let mut data = match std::fs::read(file) {
                    Ok(d) => d,
                    Err(e) => {
                        let why = format!("Couldn't read {name} ({e}).");
                        *read_error.borrow_mut() = Some(why.clone());
                        return Err(why);
                    }
                };
                // Linux reads a Windows line ending's CR as part of the line (in AMX Mod X's
                // configs a path ending in CR is a folder that doesn't exist): text goes up
                // with Linux line endings
                let lower = name.to_lowercase();
                if [".ini", ".cfg", ".txt", ".games"].iter().any(|x| lower.ends_with(x)) {
                    data = lf(&data);
                }
                let mut h = tar::Header::new_gnu();
                h.set_size(data.len() as u64);
                h.set_mode(0o644);
                h.set_mtime(std::fs::metadata(file).ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0));
                h.set_cksum();
                let reader = Counting { inner: &data[..], sent, total, progress };
                tar.append_data(&mut h, &name, reader).map_err(|e| crate::i18n::Msg::new("remote.couldntSend", "Couldn't send {{name}} ({{reason}}).").arg("name", &name).arg("reason", &e).en())?;
                count += 1;
            }
            tar.into_inner().and_then(|gz| gz.finish()).map(|_| ()).map_err(|e| e.to_string())
        },
        |l| said.push(l.to_string()),
    );
    if let Some(e) = read_error.into_inner() {
        return Err(Piece::Final(e));
    }
    match code {
        Ok(0) => Ok(count),
        Ok(_) => Err(Piece::Final(unpack_problem(&said))),
        Err(e) => Err(Piece::Stalled(e)),
    }
}

/// What the app writes, uploads and removes on a machine for a server is held to that server's own
/// folder (loner-strike/servers/<id>), as a game panel's file manager is held to its server's
/// directory: a path outside it, or a folder or file on the way that's a link out of it, is
/// refused ("Not written: outside this server's folder"), with or without the game's limits.
/// What the app manages for a server is all in that folder: its game files and configs, the
/// plugins' data and logs (cstrike/logs, addons/amxmodx/logs, addons/amxmodx/data), HLTV's demos
/// and hltv_admin.txt, valve/models and the fixed Ham Sandwich; FastDL is built and backups are
/// kept on this computer, a restore writing back into the folder. The machine's own (helpers in
/// loner-strike/bin and /usr/local/bin, ls-control, ls-voice, AI Conversation, the units) is
/// set up by setup's scripts, never through these. Off: written where the name leads, links and
/// all, as before 2.0.
pub const ONLY_IN_THE_SERVERS_FOLDER: bool = true;

/// The folder a path is held to (ONLY_IN_THE_SERVERS_FOLDER): Some(that server's folder), None when
/// not held; refused when held and outside any server's folder
pub fn held_to(path: &str) -> Result<Option<String>, String> {
    held_to_as(ONLY_IN_THE_SERVERS_FOLDER, path)
}

fn held_to_as(on: bool, path: &str) -> Result<Option<String>, String> {
    if !on {
        return Ok(None);
    }
    servers_folder(path).map(Some).ok_or_else(|| crate::i18n::Msg::new("remote.outsideServersFolder", "Not written: {{path}} is outside this server's folder.").arg("path", path).en())
}

/// The server's own folder (loner-strike/servers/<id>, as given) a path on the machine is in
pub fn servers_folder(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();
    let i = parts.windows(3).position(|w| w[0] == "loner-strike" && w[1] == "servers" && !["", ".", ".."].contains(&w[2]))?;
    Some(parts[..i + 3].join("/"))
}

/// `path` from `within` on, which starts it (servers_folder): "." when it's that folder itself
fn below(within: &str, path: &str) -> String {
    path.strip_prefix(within).map(|r| r.trim_start_matches('/')).filter(|r| !r.is_empty()).unwrap_or(".").to_string()
}

/// A shell function: `ls_into ROOT FROM PATH [look]` goes from the folder FROM (ROOT or a real
/// folder in it) down PATH, making the folders that aren't there (look: returning 2 instead), and
/// leaves the real folder in $ls_dir. A folder on the way that's a link is followed only while it
/// leads to somewhere in ROOT (a real path); one leading out of it, or a "..", is refused, said in
/// a line starting $ls_no ("Not written"), and nothing is made past it. (Its own variables all
/// start ls_: the scripts it's in keep theirs, write_in's temporary file $t say.)
const INTO_SH: &str = r#"ls_into() {
  ls_dir=$2; ls_rest=$3; ls_no=${ls_no:-Not written}
  while [ -n "$ls_rest" ]; do
    ls_c=${ls_rest%%/*}
    if [ "$ls_c" = "$ls_rest" ]; then ls_rest=; else ls_rest=${ls_rest#*/}; fi
    if [ -z "$ls_c" ] || [ "$ls_c" = . ]; then continue; fi
    if [ "$ls_c" = .. ]; then echo "$ls_no: outside this server's folder ($3 goes up out of it)."; return 1; fi
    ls_dir=$ls_dir/$ls_c
    if [ -L "$ls_dir" ]; then
      ls_t=$(realpath -e -- "$ls_dir") || { echo "$ls_no: $ls_dir is a link that leads nowhere."; return 1; }
      case "$ls_t/" in "$1"/*) ls_dir=$ls_t ;; *) echo "$ls_no: outside this server's folder ($ls_dir is a link to $ls_t)."; return 1 ;; esac
      [ -d "$ls_dir" ] || { echo "$ls_no: $ls_dir is not a folder."; return 1; }
    elif [ ! -e "$ls_dir" ]; then
      [ "$4" != look ] || return 2
      mkdir -- "$ls_dir" || return 1
    elif [ ! -d "$ls_dir" ]; then
      echo "$ls_no: $ls_dir is not a folder."; return 1
    fi
  done
}"#;

/// What unpacks a piece of an upload on the machine: first into a folder of its own beside the
/// files, then each file moved into place whole (a rename on the same disk), only once all of the
/// piece has come: a connection cut part way, or the app closed, leaves every file as it was, never
/// half a map or plugin. (Moved, as tar replaced them: a file that's a link is replaced, not written
/// through.) The way to every file is checked before any moves (INTO_SH): a folder that's a link leading out of the
/// server's folder is refused, as tar refuses one since its fix for CVE-2025-45582, with or without
/// the limits; one leading elsewhere in it is followed. One left by a machine that went down is
/// cleared a day later. tar's own messages go to a file and only their end comes back once it's
/// done: nothing reads the connection while the files go up, and a warning for every file would
/// fill it, leave tar waiting to print and the upload waiting on tar for good. (sh, not bash: the
/// login shell runs it on a machine without the limits, where the " 2>&1" after it reaches only its
/// last line: its first line folds in the rest's.)
fn unpack_sh(to: &str) -> String {
    let within = servers_folder(to).unwrap_or_else(|| to.to_string());
    format!(
        "exec 2>&1
mkdir -p -- {w} && W=$(realpath -e -- {w}) || exit 1
F={into}
eval \"$F\"
ls_into \"$W\" \"$W\" {rel} || exit 1
R=$ls_dir
find \"$R\" -maxdepth 1 -name '.ls-upload.*' -mmin +1440 -exec rm -rf -- {{}} + 2>/dev/null
s=$(mktemp -d \"$R/.ls-upload.XXXXXX\") || exit 1
trap 'rm -rf -- \"$s\"' EXIT
o=$(mktemp) || exit 1
tar xzf - -C \"$s\" >\"$o\" 2>&1; c=$?; tail -n 5 \"$o\"; rm -f -- \"$o\"
[ $c = 0 ] || exit 1
cd -- \"$s\" || exit 1
find . ! -type d -exec sh -c 'eval \"$1\"; W=$2; R=$3; shift 3; for f; do ls_into \"$W\" \"$R\" \"${{f%/*}}\" || exit 1; done' sh \"$F\" \"$W\" \"$R\" {{}} + || exit 1
find . ! -type d -exec sh -c 'eval \"$1\"; W=$2; R=$3; shift 3; for f; do ls_into \"$W\" \"$R\" \"${{f%/*}}\" && mv -fT -- \"$f\" \"$ls_dir/${{f##*/}}\" || exit 1; done' sh \"$F\" \"$W\" \"$R\" {{}} + || exit 1
cd /
chmod -R go-rwx \"$R/addons/amxmodx/data\" 2>/dev/null
exit 0",
        w = shell_quote(&within),
        rel = shell_quote(&below(&within, to)),
        into = shell_quote(INTO_SH),
    )
}

/// Why a piece of an upload wasn't unpacked, from what the machine said: its reason (tar's
/// "Exiting with failure status" is no reason), the disk or sudo in plain words.
fn unpack_problem(said: &[String]) -> String {
    let all = said.join("\n");
    if let Some(p) = problem(&all) {
        return p;
    }
    let why = said.iter().map(|l| l.trim()).find(|l| !l.is_empty() && !l.contains("Exiting with failure status")).or_else(|| said.iter().map(|l| l.trim()).rfind(|l| !l.is_empty())).unwrap_or("");
    crate::i18n::Msg::new("remote.couldntUnpackOnServer", "Couldn't put the files in place on the server ({{reason}}).").arg("reason", why).en()
}

/// Text with Windows line endings (CR LF) turned into Linux ones (LF).
fn lf(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for (i, &b) in data.iter().enumerate() {
        if b == b'\r' && data.get(i + 1) == Some(&b'\n') {
            continue;
        }
        out.push(b);
    }
    out
}

/// 'text' for a shell command line.
pub fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

// ---- what runs on the machine --------------------------------------------------------

/// Sets up the machine and the server (safe to run again): the 32-bit libraries the
/// server needs, the game ports in the machine's own firewall, SteamCMD and Valve's
/// server, then Metamod-P, AMX Mod X and ReGameDLL (Linux builds, checked by sha256).
/// Progress lines start with @@STEP; a failure with @@FAIL.
pub const SETUP_SH: &str = r#"set -eu
step() { echo "@@STEP $1"; }
fail() { echo "@@FAIL $*"; exit 3; }
BASE="$HOME/loner-strike"; SRV="$HOME/$SRVDIR"; G="$GAME"
[ "$(uname -m)" = x86_64 ] || fail "This machine is $(uname -m). The Counter-Strike server only runs on x86 (AMD or Intel) machines."
# root on an image without sudo: run the commands directly
[ "$(id -u)" = 0 ] && ! command -v sudo >/dev/null && sudo() { [ "$1" = -n ] && shift; "$@"; }
sudo -n true 2>/dev/null || fail "The user $(whoami) can't use sudo without a password, which setup needs. Use the root user instead, or give this user sudo without a password."

step packages
command -v apt-get >/dev/null || fail "Only Ubuntu and Debian are supported. Reinstall the machine with Ubuntu 24.04 at your provider."
# Ubuntu 22.04, Debian 12 or newer (glibc 2.35): what every part of a Loner-Strike server is
# made for and tested on (the bots' live voice lines need it too). Older ones are past their
# makers' support
GLIBC=$(getconf GNU_LIBC_VERSION 2>/dev/null | awk '{print $2}')
case "$GLIBC" in
  [0-9]*.[0-9]*) [ "$(printf '%s\n2.35\n' "$GLIBC" | sort -V | head -n1)" = 2.35 ] || fail "This machine's Linux is too old for the server (glibc $GLIBC). It needs Ubuntu 22.04, Debian 12 or newer: reinstall the machine with Ubuntu 24.04 at your provider." ;;
esac
# a machine that just booted is often still setting itself up and installing updates:
# wait for that instead of failing on apt's lock. No questions asked (sudo drops the
# environment, so it goes through env), and nothing may read this script from stdin.
command -v cloud-init >/dev/null && sudo cloud-init status --wait >/dev/null 2>&1 || true
apt_get() { sudo env DEBIAN_FRONTEND=noninteractive NEEDRESTART_MODE=a apt-get -o DPkg::Lock::Timeout=600 "$@" </dev/null; }
sudo dpkg --add-architecture i386
for i in 1 2 3 4 5; do apt_get update -qq >/dev/null 2>&1 && break; sleep 20; done
apt_get install -y -qq lib32gcc-s1 lib32stdc++6 libc6-i386 curl ca-certificates unzip xz-utils tar python3 >/dev/null

step firewall
# the game's ports open, and RCON from the internet dropped (only this machine uses RCON: the
# app over SSH, and shared control), set again by a small service at every boot (rules made
# by hand are gone after a restart; iptables-persistent would remove ufw on Ubuntu)
sudo tee /usr/local/sbin/lonerstrike-firewall >/dev/null <<'LSFW'
#!/bin/sh
# Loner-Strike: the game's ports open, RCON from outside dropped (written by the app)
command -v iptables >/dev/null || exit 0
if ! iptables -C INPUT -p udp --dport 27015:27020 -j ACCEPT 2>/dev/null; then
  # above a final REJECT rule if there is one (Oracle's images have one)
  pos=$(iptables -L INPUT --line-numbers -n | awk '$2=="REJECT" {print $1; exit}')
  if [ -n "$pos" ]; then iptables -I INPUT "$pos" -p udp --dport 27015:27020 -j ACCEPT
  else iptables -A INPUT -p udp --dport 27015:27020 -j ACCEPT; fi
fi
# RCON is an out-of-band packet (it starts ffffffff); the game skips spaces before the word, so
# any such packet with "rcon" anywhere in it is dropped (queries, connects and the game itself
# never have it). The first version matched one place only, and padding got past it
# (left out while /etc/lonerstrike/rcon-open is there: other game servers on this machine whose
# owner manages them with remote RCON; the Security panel asks before closing it for all)
R='! -i lo -p udp --dport 27015:27020 -m u32 --u32 0>>22&0x3C@8=0xFFFFFFFF -m string --algo bm --icase --string rcon -j DROP'
if [ -e /etc/lonerstrike/rcon-open ]; then
  # (left open on purpose: the live rules match what's kept for boot)
  while iptables -D INPUT $R 2>/dev/null; do :; done
  exit 0
fi
# (the new rule in first; the old ones only go once it's there, so a kernel without the u32
# match keeps what it had and says so instead of being left open)
if ! iptables -C INPUT $R 2>/dev/null && ! iptables -I INPUT $R; then
  echo "Couldn't add the RCON block (no u32 match in this kernel?); the older one stays." >&2
  exit 1
fi
for p in '|ffffffff|rcon' '|ffffffff|challenge rcon'; do
  iptables -D INPUT ! -i lo -p udp --dport 27015:27020 -m string --algo bm --from 28 --to 48 --hex-string "$p" -j DROP 2>/dev/null || true
done
exit 0
LSFW
sudo chmod 755 /usr/local/sbin/lonerstrike-firewall
# another game server already on this machine (not one of Loner-Strike's): RCON is left as it
# was, since its owner may run it remotely; the Security panel explains and asks. Asked once:
# a choice made there (rcon-open there or not) is kept
# (only on a machine with no RCON block yet: one that has it keeps it; and by the programs'
# own names, not anything that mentions them)
if [ ! -e /etc/lonerstrike/rcon-asked ] && ! sudo iptables -S INPUT 2>/dev/null | grep -q -i -- 'rcon\|72636f6e'; then
  other=""
  for p in $(pgrep -x 'hlds_linux|hlds_i686|hlds_amd|srcds_linux|srcds_i686|srcds_amd|hlds_run|srcds_run' 2>/dev/null); do
    cwd=$(sudo readlink "/proc/$p/cwd" 2>/dev/null || true)
    case "$cwd" in "$HOME/loner-strike/servers/"*|"") ;; *) other=1 ;; esac
  done
  sudo mkdir -p /etc/lonerstrike
  if [ -n "$other" ]; then
    sudo touch /etc/lonerstrike/rcon-open
    echo "Another game server runs on this machine, so RCON was left open to the internet. The server's Security panel can close it for all of them."
  fi
  sudo touch /etc/lonerstrike/rcon-asked
fi
sudo mkdir -p /etc/lonerstrike && sudo touch /etc/lonerstrike/rcon-asked
sudo tee /etc/systemd/system/lonerstrike-firewall.service >/dev/null <<'LSFWU'
[Unit]
Description=Loner-Strike game ports and RCON block
After=network-pre.target ufw.service netfilter-persistent.service
Wants=network-pre.target

[Service]
Type=oneshot
ExecStart=/usr/local/sbin/lonerstrike-firewall
RemainAfterExit=yes

[Install]
WantedBy=multi-user.target
LSFWU
sudo systemctl daemon-reload
sudo systemctl enable lonerstrike-firewall >/dev/null 2>&1 || true
sudo /usr/local/sbin/lonerstrike-firewall || true
if command -v ufw >/dev/null && sudo ufw status | grep -q "Status: active"; then sudo ufw allow 27015:27020/udp >/dev/null; fi

step security
# automatic security updates, and fail2ban to slow down the bots that try SSH logins all day
# (neither is needed for the game: a problem here is noted, not fatal)
apt_get install -y -qq unattended-upgrades fail2ban >/dev/null 2>&1 || echo "Couldn't install unattended-upgrades or fail2ban."
printf 'APT::Periodic::Update-Package-Lists "1";\nAPT::Periodic::Unattended-Upgrade "1";\n' | sudo tee /etc/apt/apt.conf.d/20auto-upgrades >/dev/null || true
sudo systemctl enable --now unattended-upgrades fail2ban >/dev/null 2>&1 || true
# the servers' logs kept from filling the disk, once a day: the console log (-condebug, never
# cut by the game) back to its last 5 MB past 20 MB, the game's and AMX Mod X's day logs gone
# after 30 days
sudo tee /usr/local/sbin/lonerstrike-logs >/dev/null <<LSLOGS
#!/bin/sh
# Loner-Strike: keeps the servers' logs from filling the disk (written by the app)
# (runs as the servers' own user, never root: the game can write in these folders, so a link
# put there is never followed into anything that user can't already change)
for d in $HOME/loner-strike/servers/*/; do
  [ -L "\${d%/}" ] && continue
  for f in "\$d"qconsole.log "\$d"*/qconsole.log; do
    [ -f "\$f" ] && [ ! -L "\$f" ] || continue
    if [ "\$(stat -c %s "\$f")" -gt 20971520 ]; then
      t=\$(mktemp) && tail -c 5242880 "\$f" > "\$t" && cat "\$t" > "\$f"; rm -f "\$t"
    fi
  done
  find -P "\$d" -xdev -path '*/logs/*' -name '*.log' -type f -mtime +30 -delete 2>/dev/null
done
exit 0
LSLOGS
sudo chmod 755 /usr/local/sbin/lonerstrike-logs
ROOT_LIMITS=""; [ "$(id -u)" != 0 ] || ROOT_LIMITS="$LIMITS_ROOT"
printf '[Unit]\nDescription=Loner-Strike log upkeep\n\n[Service]\nType=oneshot\nUser=%s\nExecStart=/usr/local/sbin/lonerstrike-logs\nNice=19\n%s\n%s\n' "$(whoami)" "$(printf '%s' "$LIMITS" | sed "s|[\$]HOME|$HOME|g")" "$ROOT_LIMITS" | sudo tee /etc/systemd/system/lonerstrike-logs.service >/dev/null
# the sandbox's places, made before anything runs in it (SANDBOX_PATHS for the units): the servers'
# folder, SteamCMD's, and the link the game finds Steam's client by (made here: the server's part
# of setup runs in the sandbox, where the home folder is read-only)
mkdir -p "$HOME/loner-strike/servers" "$HOME/.steam/sdk32"
S="$HOME/loner-strike/steamcmd"
if { [ -e "$S/steamcmd.sh" ] && [ ! -O "$S/steamcmd.sh" ]; } || { [ -e "$S/linux32/steamcmd" ] && [ ! -O "$S/linux32/steamcmd" ]; }; then S="$HOME/loner-strike/steam"; fi
mkdir -p "$S"
# (on a machine with Steam itself, ~/.steam/sdk32 is a link to Steam's own folder: its
# steamclient.so is left alone, and serves the server too. Only a missing one, or one that's a
# link this setup made, is linked to SteamCMD's)
SC="$HOME/.steam/sdk32/steamclient.so"
if [ ! -e "$SC" ] || case "$(readlink "$SC" 2>/dev/null)" in "$HOME/loner-strike"/*) true ;; *) false ;; esac; then
ln -sf "$S/linux32/steamclient.so" "$HOME/.steam/sdk32/steamclient.so"
fi
printf '[Unit]\nDescription=Loner-Strike log upkeep, daily\n\n[Timer]\nOnCalendar=daily\nPersistent=true\nRandomizedDelaySec=1h\n\n[Install]\nWantedBy=timers.target\n' | sudo tee /etc/systemd/system/lonerstrike-logs.timer >/dev/null
sudo systemctl daemon-reload
sudo systemctl enable --now lonerstrike-logs.timer >/dev/null 2>&1 || true

step steamcmd
S="$BASE/steamcmd"
# (signed in as root, an earlier version unpacked it with its makers' owner: a new one then)
if { [ -e "$S/steamcmd.sh" ] && [ ! -O "$S/steamcmd.sh" ]; } || { [ -e "$S/linux32/steamcmd" ] && [ ! -O "$S/linux32/steamcmd" ]; }; then S="$BASE/steam"; fi
mkdir -p "$S"; cd "$S"
[ -x steamcmd.sh ] || curl -fsSL --proto '=https' https://steamcdn-a.akamaihd.net/client/installer/steamcmd_linux.tar.gz | tar xz --no-same-owner

step server
mkdir -p "$SRV"
MOD=""; [ "$G" = czero ] && MOD="+app_set_config 90 mod czero"
# Valve's HLDS download often stops part way; running it again carries on
for i in 1 2 3 4 5; do
  ./steamcmd.sh +force_install_dir "$SRV" +login anonymous $MOD +app_update 90 validate +quit </dev/null | grep --line-buffered -E "Update state|Success|ERROR" || true
  [ -f "$SRV/hlds_linux" ] && [ -f "$SRV/$G/liblist.gam" ] && break
done
[ -f "$SRV/hlds_linux" ] && [ -f "$SRV/$G/liblist.gam" ] || fail "Valve's download didn't finish. Try again in a while."
# (~/.steam/sdk32/steamclient.so, the link the game finds Steam's client by, is made by the
# machine's part: the home folder is read-only here)

step foundation
cd "$SRV/$G"; TMP=$(mktemp -d)
# Loner-Strike's own copy first (once, quickly), then the original with a few tries
fetch() {
  if curl -fsSL --proto '=https' --max-time 300 "$MIRROR/${1##*/}" -o "$TMP/$2" 2>/dev/null && echo "$3  $TMP/$2" | sha256sum -c --quiet - 2>/dev/null; then return 0; fi
  curl -fsSL --proto '=https' --retry 5 --retry-delay 3 "$1" -o "$TMP/$2" || fail "Couldn't download $2."; echo "$3  $TMP/$2" | sha256sum -c --quiet - || fail "$2 didn't match its checksum."
}
fetch "$MM_URL" mm.tar.xz "$MM_SHA"
# (the same for Metamod's folder)
if [ -d addons/metamod ] && [ ! -O addons/metamod ]; then
  W="addons/metamod.was-$(date +%s)"; mv addons/metamod "$W"; mkdir addons/metamod; cp -R "$W/." addons/metamod/; rm -rf "$W" 2>/dev/null || true
fi
tar xJf "$TMP/mm.tar.xz" -C . --no-same-owner
fetch "$AMXX_URL" amxx.tar.gz "$AMXX_SHA"; fetch "$AMXXCS_URL" amxxcs.tar.gz "$AMXXCS_SHA"
# AMX Mod X's own settings already here stay as they are (users.ini with admins added in the
# game, plugins.ini; the app sends its copy of the rest): only missing ones come from the download.
# Never written over, not even for a moment (an unpack that stops part way leaves them as they
# were): everything else first, then the settings without replacing any (GNU tar 1.27+), the
# cstrike package's before the base's, as it went over the base's where both have one
CFGS='addons/amxmodx/configs/*'
tar xzf "$TMP/amxx.tar.gz" -C . --no-same-owner --exclude="$CFGS"; tar xzf "$TMP/amxxcs.tar.gz" -C . --no-same-owner --exclude="$CFGS"
tar xzf "$TMP/amxxcs.tar.gz" -C . --no-same-owner --skip-old-files --wildcards "$CFGS"; tar xzf "$TMP/amxx.tar.gz" -C . --no-same-owner --skip-old-files --wildcards "$CFGS"
fetch "$RG_URL" rg.zip "$RG_SHA"; unzip -o -q "$TMP/rg.zip" "bin/linux32/cstrike/*" -d "$TMP/rg"; cp -rf "$TMP/rg/bin/linux32/cstrike/." .
# Loner-Strike's engine (ReHLDS, which also tells the bots who is talking on voice). Valve's
# engine files, which steamcmd just checked, are kept in .valve-engine to go back to
fetch "$RH_URL" rh.zip "$RH_SHA"; unzip -o -q "$TMP/rh.zip" "bin/linux32/*" -d "$TMP/rh"
( cd "$TMP/rh/bin/linux32" && find . -type f ) | while read -r f; do
  if [ -f "$SRV/$f" ] && [ ! -e "$SRV/.valve-engine/$f" ]; then mkdir -p "$SRV/.valve-engine/$(dirname "$f")"; cp -p "$SRV/$f" "$SRV/.valve-engine/$f"; fi
done
cp -rf "$TMP/rh/bin/linux32/." "$SRV/"
chmod +x "$SRV/hlds_linux" "$SRV/hltv" 2>/dev/null || true
# ReAPI for plugins
fetch "$REAPI_URL" reapi.zip "$REAPI_SHA"; unzip -o -q "$TMP/reapi.zip" "addons/amxmodx/modules/reapi_amxx_i386.so" -d .
mkdir -p addons/metamod
# (the line added if missing: other Metamod plugins the owner put in stay)
touch addons/metamod/plugins.ini
grep -qF addons/amxmodx/dlls/amxmodx_mm_i386.so addons/metamod/plugins.ini || printf 'linux %s\n' addons/amxmodx/dlls/amxmodx_mm_i386.so >> addons/metamod/plugins.ini
# relocalizebugfix, which earlier versions put in, never loads on ReHLDS API 3 ("fail" in meta
# list): out. The bot brain does its job ('#' in chat, '%' and '#' in names)
sed -i '/relocalizebugfix/Id' addons/metamod/plugins.ini; rm -rf addons/relocalizebugfix
if grep -q '^gamedll_linux' liblist.gam; then sed -i 's|^gamedll_linux.*|gamedll_linux "addons/metamod/dlls/metamod.so"|' liblist.gam
else echo 'gamedll_linux "addons/metamod/dlls/metamod.so"' >> liblist.gam; fi
rm -rf "$TMP"

step reunion
# Reunion ("Allow players with their own copy of the game", per server: REU_ON, the app's
# reunion.rs): VALVE_ IDs for clients without Steam, first in Metamod's list. Off: our line
# goes (its files and reunion.cfg stay: the same salt, the same IDs when it's on again)
cd "$SRV/$G"
PI=addons/metamod/plugins.ini
[ -f "$PI" ] || fail "Metamod's plugins.ini is missing on the server ($G/$PI). Repair the server (Update server files) and try again."
if [ "${REU_ON:-0}" = 1 ]; then
  TMP=$(mktemp -d)
  fetch() {
    if curl -fsSL --proto '=https' --max-time 300 "$MIRROR/${1##*/}" -o "$TMP/$2" 2>/dev/null && echo "$3  $TMP/$2" | sha256sum -c --quiet - 2>/dev/null; then return 0; fi
    curl -fsSL --proto '=https' --retry 5 --retry-delay 3 "$1" -o "$TMP/$2" || fail "Couldn't download $2."; echo "$3  $TMP/$2" | sha256sum -c --quiet - || fail "$2 didn't match its checksum."
  }
  fetch "$REU_URL" reunion.zip "$REU_SHA"; unzip -o -q "$TMP/reunion.zip" "addons/reunion/reunion_mm_i386.so" -d .
  # Loner-Strike's own settings (this version's), with the salt it has (made once and kept);
  # someone's own reunion.cfg stays as it is (the app checks it)
  # (in the game folder, or in the server's root when there's none here)
  if { [ ! -f reunion.cfg ] && [ ! -f ../reunion.cfg ]; } || { [ -f reunion.cfg ] && head -n1 reunion.cfg | grep -qF "$REU_MARK"; }; then
    # (a salt that starts with 0 is hashing off)
    SALT=$(sed -n 's/^SteamIdHashSalt = \([A-Za-z1-9][A-Za-z0-9]\{15,\}\)$/\1/p' reunion.cfg 2>/dev/null | head -n1)
    [ -n "$SALT" ] || SALT=S$(tr -dc 'A-Za-z0-9' </dev/urandom | head -c 47)
    printf '%s' "$REU_CFG" | base64 -d | sed "s/@SALT@/$SALT/" > reunion.cfg.new && mv -f reunion.cfg.new reunion.cfg
  fi
  if ! grep -v '^[[:space:]]*[;/]' "$PI" | grep -qF reunion_mm_i386.so; then
    sed -i '1i linux addons/reunion/reunion_mm_i386.so' "$PI"
  fi
  rm -rf "$TMP"
elif [ "${REU_OFF:-0}" = 1 ] || { [ -f reunion.cfg ] && head -n1 reunion.cfg | grep -qF "$REU_MARK"; }; then
  # just turned off (REU_OFF), or on here before (reunion.cfg is ours). A line the owner added
  # themselves, with their own reunion.cfg, stays
  sed -i '/reunion_mm/Id' "$PI"
fi
step ready
"#;

/// Linux builds of the foundation, the same versions as setup/foundation.rs's Windows ones.
pub const FOUNDATION_ENV: &[(&str, &str)] = &[
    ("MM_URL", crate::setup::foundation::METAMOD_LINUX.url),
    ("MM_SHA", crate::setup::foundation::METAMOD_LINUX.sha256),
    ("AMXX_URL", crate::setup::foundation::AMXX_BASE_LINUX.url),
    ("AMXX_SHA", crate::setup::foundation::AMXX_BASE_LINUX.sha256),
    ("AMXXCS_URL", crate::setup::foundation::AMXX_CSTRIKE_LINUX.url),
    ("AMXXCS_SHA", crate::setup::foundation::AMXX_CSTRIKE_LINUX.sha256),
    ("RG_URL", crate::setup::foundation::REGAMEDLL.url),
    ("RG_SHA", crate::setup::foundation::REGAMEDLL.sha256),
    ("RH_URL", crate::setup::foundation::REHLDS.url),
    ("RH_SHA", crate::setup::foundation::REHLDS.sha256),
    ("REAPI_URL", crate::setup::foundation::REAPI.url),
    ("REAPI_SHA", crate::setup::foundation::REAPI.sha256),
    ("REU_URL", crate::setup::foundation::REUNION.url),
    ("REU_SHA", crate::setup::foundation::REUNION.sha256),
    ("REU_MARK", crate::reunion::MARK),
    ("MIRROR", crate::setup::fetch::MIRROR),
];

/// What the game (and HLTV) may do on the machine, in their systemd units: never gain
/// privileges (the login user's passwordless sudo stays out of reach of a hacked game), no
/// root powers, nothing of the kernel's, its own /tmp; and nothing that runs later with more
/// power can be changed from it.
///
/// - The home folder is read-only but for the servers' folders and SteamCMD's (measured on the
///   Ubuntu bench, 2.0: the game, HLTV and SteamCMD write nothing else there; Steam's client only
///   tries its logs). So no login file (.pam_environment, .curlrc that the app's own curl would
///   read, a .vimrc...) and no folder above a protected one can be changed or renamed (in 1.2 the
///   protected folders' parents could be: `mv ~/loner-strike ~/x` and a new ~/loner-strike/bin).
/// - No local sockets: the user's own systemd and D-Bus at /run/user/<uid> would run a command
///   outside the sandbox (`systemd-run --user`, while the app or the owner is signed in), and signed
///   in as root, systemd's private socket, the system bus, snapd's or docker's would run anything as
///   root. RestrictAddressFamilies stops 64-bit programs (bash, curl, python), but not the 32-bit
///   game: systemd can't filter i386's socket() and socketcall(), and the game's glibc uses
///   socketcall, so blocking that would cut its networking too. So those sockets are made
///   inaccessible by path as well (bench, 2.0: a 32-bit program gets "Permission denied" on each,
///   and hlds still runs, VAC on). Abstract sockets (no path) stay reachable for the 32-bit game:
///   on a server machine only root-only daemons listen there (multipathd, iscsid).
/// - Signed in as root (uid 0; ROOT_SANDBOX_SH adds it to the units, gamelimits to its commands):
///   the whole system read-only (ProtectSystem=strict) but the servers' and SteamCMD's folders, as a
///   game that is root without capabilities could still change every file root owns. (Never the
///   server's own folder as a ReadWritePaths: systemd resolves it when the unit starts, and the game
///   can swap loner-strike/servers/<id> for a link to /etc or its home. So signed in as root, a
///   server folder that's a link to another disk is read-only: the whole servers folder can be.)
///
/// Not SystemCallArchitectures=native (hlds_linux is 32-bit) nor MemoryDenyWriteExecute (Metamod
/// and AMX Mod X patch code in memory). A ReadWritePaths entry is resolved by systemd (a link is
/// followed), so only folders the game can't replace are listed: their parents are read-only.
pub const SANDBOX: &str = "NoNewPrivileges=yes
CapabilityBoundingSet=
AmbientCapabilities=
PrivateTmp=yes
PrivateDevices=yes
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectControlGroups=yes
ProtectClock=yes
RestrictSUIDSGID=yes
RestrictRealtime=yes
LockPersonality=yes
RestrictNamespaces=yes
RestrictAddressFamilies=AF_INET AF_INET6 AF_NETLINK
InaccessiblePaths=$HOME/.ssh -/run/user -/run/dbus -/run/systemd/private -/run/systemd/userdb -/run/systemd/io.system.ManagedOOM -/run/snapd.socket -/run/snapd-snap.socket -/run/docker.sock -/run/containerd -/run/podman -/run/udev/control -/var/snap/lxd/common/lxd/unix.socket -/var/lib/lxd/unix.socket
ReadOnlyPaths=$HOME
ReadWritePaths=$HOME/loner-strike/servers -$HOME/loner-strike/steamcmd -$HOME/loner-strike/steam";

/// The sandbox's extra lines when the machine's account is root (uid 0: a game that is root without
/// capabilities still owns /etc, /usr/local/bin, root's crontab, /lib...): everything read-only but
/// SANDBOX's ReadWritePaths. Measured on the bench: the game, its logs and plugin data, and SteamCMD's update run.
pub const ROOT_SANDBOX: &str = "ProtectSystem=strict";

/// For the unit scripts: `$LS_ROOT_LIMITS` is ROOT_SANDBOX's lines when signed in as root, else
/// empty (put on its own line in a unit, right after SANDBOX)
pub const ROOT_SANDBOX_SH: &str = r#"LS_ROOT_LIMITS=""
[ "$(id -u)" != 0 ] || LS_ROOT_LIMITS='ProtectSystem=strict'"#;

/// Makes every path the sandbox needs before its unit is written: the servers' folder (written),
/// and the old protected places (an empty .bash_profile would stop bash reading .profile, so it's
/// made to read it). Then `$LS_ROOT_LIMITS` (ROOT_SANDBOX_SH).
pub const SANDBOX_PATHS: &str = r#"umask 077
mkdir -p "$HOME/.ssh" "$HOME/loner-strike/bin" "$HOME/loner-strike/control" "$HOME/.config" "$HOME/.local/bin" "$HOME/.local/share/systemd" "$HOME/bin"
umask 022
mkdir -p "$HOME/loner-strike/servers"
umask 077
# (what bash would have read without it: .bash_login if there is one, else .profile)
if [ ! -e "$HOME/.bash_profile" ]; then
  if [ -e "$HOME/.bash_login" ]; then echo '. "$HOME/.bash_login"' > "$HOME/.bash_profile"
  else echo '[ -f "$HOME/.profile" ] && . "$HOME/.profile"' > "$HOME/.bash_profile"; fi
fi
for f in .bashrc .profile .bash_login .bash_logout .bash_aliases .zshrc .zprofile .zshenv; do [ -e "$HOME/$f" ] || : > "$HOME/$f"; done
umask 022
LS_ROOT_LIMITS=""
[ "$(id -u)" != 0 ] || LS_ROOT_LIMITS='ProtectSystem=strict'"#;

/// Where the watchdog asks a server whether it's answering: the address it listens on (the
/// last +ip, as the game runs its + commands in order) when that's one address, else 127.0.0.1.
fn watch_address(args: &[String]) -> String {
    args.iter()
        .enumerate()
        .filter(|(_, a)| *a == "+ip")
        .filter_map(|(i, _)| args.get(i + 1))
        .last()
        .and_then(|ip| ip.parse::<std::net::Ipv4Addr>().ok())
        .filter(|ip| !ip.is_unspecified())
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "127.0.0.1".into())
}

/// The systemd service for one server, and the `lsctl` helper for managing servers by hand.
/// `list`: the address the Loner-Strike server list knows the server by (its public one): after
/// every start the unit puts it back on the list (lsregister), when its friends.cfg says ls_list
/// 1, so a restart on the machine (a reboot, a crash, lsctl) never leaves it off. Empty: none.
pub fn service_sh(id: &str, game: &str, args: &[String], list: &str) -> String {
    service_sh_for(id, game, args, list, crate::servers::get(id).is_some_and(|e| e.own_copies))
}

/// service_sh, with "Allow players with their own copy of the game" on or not (`own_copies`): on,
/// the machine checks reunion.cfg before every start and doesn't start the server with one that
/// isn't safe (reunion::check_py). Off, the unit has nothing of it.
fn service_sh_for(id: &str, game: &str, args: &[String], list: &str, own_copies: bool) -> String {
    let (reunion_line, reunion_check) = if own_copies {
        (
            // the condition: not met, systemd leaves the server stopped, with no restart every few
            // seconds (Restart=always doesn't count it as a failure). A systemd before 243 skips
            // that line, so the check is before the start too.
            format!("ExecCondition=/usr/local/bin/lsreunion $SRV {game} 3\nExecStartPre=/usr/local/bin/lsreunion $SRV {game}\n"),
            format!("sudo tee /usr/local/bin/lsreunion >/dev/null <<'LSREUNION'\n{}LSREUNION\nsudo chmod 755 /usr/local/bin/lsreunion\n", crate::reunion::check_py()),
        )
    } else {
        (String::new(), String::new())
    };
    let unit = unit(id);
    let list_line = if list.is_empty() { String::new() } else { format!("ExecStartPost=-/usr/local/bin/lsregister {} $SRV/{game}\n", shell_quote(list)) };
    let dir = server_dir(id);
    // the game's port, for the watchdog to knock on
    let port = args.iter().position(|a| a == "-port").and_then(|i| args.get(i + 1)).and_then(|p| p.parse::<u16>().ok()).unwrap_or(27015);
    // and the address to knock on: the one the game is told to listen on (+ip: the server's
    // listen address, or one in its extra start options), else this machine itself
    let watch_ip = watch_address(args);
    // (the game's command line splits words at "-", so file names here have none)
    // all addresses: left to itself the server picks the name entry's 127.0.1.1 and
    // doesn't answer from outside; and the panel's RCON password from a file only this
    // user can read (the plugin sets it too, but the console shouldn't depend on it)
    let mut args = args.to_vec();
    if !args.iter().any(|a| a == "+ip") {
        args.extend(["+ip".into(), "0.0.0.0".into()]);
    }
    args.extend(["+exec".into(), "lsrcon.cfg".into()]);
    let args = args.iter().map(|a| shell_quote(a)).collect::<Vec<_>>().join(" ");
    format!(
        r#"set -eu
[ "$(id -u)" = 0 ] && ! command -v sudo >/dev/null && sudo() {{ [ "$1" = -n ] && shift; "$@"; }}
SRV="$HOME/{dir}"
@IN
SRV="$HOME/{dir}"
PW="$SRV/{game}/addons/amxmodx/data/gamemodes/panel_rcon.ini"
[ -f "$PW" ] || PW="$SRV/{game}/addons/amxmodx/data/gamemodes/panel_rcon.txt"
if [ -f "$PW" ]; then
  umask 077
  printf 'rcon_password "%s"\n' "$(tr -d '\r\n"' < "$PW")" > "$SRV/{game}/lsrcon.cfg"
  # (one from an earlier version keeps its mode otherwise; the service runs as this user)
  chmod 600 "$SRV/{game}/lsrcon.cfg"
fi
# the ban lists are the server's own (never uploaded): empty ones to start with, so the
# game doesn't say it couldn't load them
umask 022
for f in banned.cfg listip.cfg; do [ -e "$SRV/{game}/$f" ] || : > "$SRV/{game}/$f"; done
@OUT
{sandbox_paths}
{reunion_check}sudo tee /etc/systemd/system/{unit}.service >/dev/null <<EOF
[Unit]
# {rev}
Description=Loner-Strike server {id}
After=network-online.target
Wants=network-online.target

[Service]
User=$(whoami)
WorkingDirectory=$SRV
Environment=LD_LIBRARY_PATH=$SRV
# the fixed Ham Sandwich (the official one corrupts memory at map changes, see ensure_ham):
# put back from the machine's copy before every start, whoever starts it (the app, lsctl, a
# restart after a crash), if anything replaced it ($$: systemd's own escape for a shell variable)
ExecStartPre=-/bin/sh -c 'f="$HOME/loner-strike/bin/hamsandwich_fixed_i386.so"; m="$SRV/{game}/addons/amxmodx/modules/hamsandwich_amxx_i386.so"; if [ -f "\$\$f" ] && [ -f "\$\$m" ] && ! cmp -s "\$\$f" "\$\$m"; then cp "\$\$f" "\$\$m.new" && mv -f "\$\$m.new" "\$\$m"; fi'
# an update that didn't go in whole is put back first (UPDATE_KEEP, PUT_BACK_SH: in the game's
# sandbox, in the server's folder only); one that can't be put back keeps the server stopped
ExecStartPre=/bin/sh -c 'cd $SRV && {put_back}'
ExecStartPre=-/usr/local/bin/lscrashinfo start $SRV {game} {unit}
ExecStopPost=-/usr/local/bin/lscrashinfo stop $SRV {game} {unit}
{list_line}{reunion_line}ExecStart=$SRV/hlds_linux {args}
Restart=always
RestartSec=5
{sandbox}
$LS_ROOT_LIMITS

[Install]
WantedBy=multi-user.target
EOF
sudo tee /usr/local/bin/lsctl >/dev/null <<'EOF'
#!/bin/sh
# lsctl: Loner-Strike servers on this machine.  lsctl list | status | start | stop | restart | logs [server]
cmd=${{1:-help}}; id=${{2:-}}
# the servers: units that run a game (not their watchdog, HLTV or shared control, nor the
# firewall or log upkeep). Server names can have - in them, so it's what the unit runs
units() {{ for f in /etc/systemd/system/lonerstrike-*.service; do grep -q '^ExecStart=.*/hlds_linux ' "$f" 2>/dev/null && basename "$f" .service | sed 's/^lonerstrike-//'; done; }}
[ -z "$id" ] && id=$(units | head -n 1)
case "$cmd" in
  list) units ;;
  status) systemctl is-active "lonerstrike-$id" ;;
  stop) sudo systemctl stop "lonerstrike-$id" ;;
  start|restart) sudo systemctl "$cmd" "lonerstrike-$id" || exit
    # (a start its check refused isn't an error to systemctl: say why)
    [ "$(systemctl show -p Result --value "lonerstrike-$id")" != exec-condition ] || {{ sudo journalctl -u "lonerstrike-$id" -n 5 --no-pager -o cat; exit 1; }} ;;
  logs) tail -n "${{3:-100}}" "$HOME/loner-strike/servers/$id/"*/qconsole.log ;;
  *) echo "usage: lsctl list | status | start | stop | restart | logs [server] [lines]" ;;
esac
EOF
sudo chmod 755 /usr/local/bin/lsctl
sudo tee /usr/local/bin/lsrcon >/dev/null <<'LSRCON'
#!/usr/bin/python3 -IS
# lsrcon <port> <password file> <command>: a server command to a game on this machine,
# for the Loner-Strike app (it sends commands over SSH, so the password stays here).
# One packet a command: the game's challenge is kept (~/.cache/lonerstrike/rcon-<port>) and used
# again, as the app does. A kept one the game turns away (it restarted) is asked for again once and
# the command sent again: only when the whole answer is the engine's refusal ("No challenge for your
# address.", "Bad challenge." or "Bad rcon_password."), never an answer that just has those words in
# it (a say or a plugin's text: it ran). No answer at all to a kept one: the game's gone (exit 2),
# and the command is never sent twice. Only the game's own packets count: the socket is bound to
# 127.0.0.1 and connected to the game's port, so the system drops anything from elsewhere.
import os, socket, sys
port, pw = int(sys.argv[1]), open(sys.argv[2], encoding="latin-1").readline(200).strip()
if not pw or not all("!" <= c <= "~" for c in pw):
    sys.exit(2)
P = b"\xff\xff\xff\xff"
GAME = ("127.0.0.1", port)
CMD = " ".join(sys.argv[3:]).encode("latin-1")
KEEP = os.path.join(os.path.expanduser("~"), ".cache", "lonerstrike", "rcon-%d" % port)
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
s.settimeout(1.5)
try:
    s.bind(("127.0.0.1", 0))
    s.connect(GAME)
except OSError:
    sys.exit(2)

def kept():
    try:
        with open(KEEP, "rb") as f:
            c = f.read(16).strip()
        return c if c and c.lstrip(b"-").isdigit() else None
    except OSError:
        return None

def keep(c):
    try:
        os.makedirs(os.path.dirname(KEEP), mode=0o700, exist_ok=True)
        with open(KEEP + ".new", "wb") as f:
            f.write(c)
        os.replace(KEEP + ".new", KEEP)
    except OSError:
        pass

def forget():
    try:
        os.remove(KEEP)
    except OSError:
        pass

def challenge():
    s.settimeout(1.5)
    s.send(P + b"challenge rcon\n")
    c = s.recv(65535)[4:].split()[2]
    if not c.lstrip(b"-").isdigit():
        raise IndexError
    return c

# the answer: None for nothing at all. The first packet may take a while; after it a short quiet
# spell ends the answer, unless a split one (byte 8: part number << 4 | parts) is still missing
# parts; a long answer (cvarlist) mixes whole packets and split ones: kept in the order they came
def exchange(c):
    s.settimeout(1.5)
    s.send(P + b"rcon " + c + b' "' + pw.encode() + b'" ' + CMD + b"\n")
    got, open_ = [], {{}}
    while True:
        try:
            d = s.recv(65535)
        except (socket.timeout, OSError):
            break
        if len(d) > 9 and d[:4] == b"\xfe\xff\xff\xff":
            k, n, t = d[4:8], d[8] >> 4, d[8] & 15
            g = open_.get(k)
            if g is None or len(g[1]) >= g[0]:
                g = open_[k] = (t, {{}})
                got.append(g)
            g[1].setdefault(n, d[9:])
        else:
            got.append(d)
        s.settimeout(0.4 if any(len(g[1]) < g[0] for g in open_.values()) else 0.05)
    if not got:
        return None
    out = [d if isinstance(d, bytes) else b"".join(p for _, p in sorted(d[1].items())) for d in got]
    return b"".join(d[5:] if d[:4] == P and len(d) > 5 else d for d in out).replace(b"\0", b"")

# the engine's refusals, whole (each line trimmed): the answer is one of these and nothing else
BAD_PW = (b"Bad rcon_password.", b"Bad rcon_password.\nNo password set for this server.")
REFUSED = BAD_PW + (b"No challenge for your address.", b"Bad challenge.")

def whole(out):
    return b"\n".join(l.strip() for l in out.strip().splitlines())

def turned_away(out):
    return whole(out) in REFUSED

c = kept()
if c:
    out = exchange(c)
    if out is None:
        forget()
        sys.exit(2)
    if not turned_away(out):
        sys.stdout.buffer.write(out)
        sys.exit(0)
    forget()
try:
    c = challenge()
    out = exchange(c)
except (socket.timeout, OSError, IndexError):
    sys.exit(2)
if out is not None and not turned_away(out):
    keep(c)
# (its challenge refused straight after it was given: as if it weren't there)
if out is not None and turned_away(out) and whole(out) not in BAD_PW:
    sys.exit(2)
sys.stdout.buffer.write(out or b"")
LSRCON
sudo chmod 755 /usr/local/bin/lsrcon
# a server that froze (still running, no longer answering) is ended, and systemd starts it
# again like after a crash
sudo tee /usr/local/bin/lswatchdog >/dev/null <<'LSWATCH'
#!/usr/bin/python3 -IS
# lswatchdog <port> <unit> [address]: ends the game if it stops answering for 90 s, so systemd
# starts it again (Restart=always). Each knock asks two ways and any answer counts: the engine's
# own ping (A2A_PING, which the game's main loop answers whatever its settings) and the server-info
# query (A2S_INFO). That query alone isn't enough: Steam's part of the server answers it only while
# it talks to Steam's server list, so a server started with -nomaster (every one not listed in
# Steam's browser) never answers it, and 1.0 to 1.1 ended those every few minutes. A challenge
# (S2C_CHALLENGE) is an answer too. A map change takes far less than 90 s. The address is the one
# the game listens on when it's set to one (+ip), else 127.0.0.1.
import os, signal, socket, subprocess, sys, time
P = b"\xff\xff\xff\xff"
KNOCKS = (P + b"i", P + b"TSource Engine Query\x00")
GRACE, LIMIT, EVERY = 120, 90, 15
def answers(host, port, wait=2.0):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        s.connect((host, port))
        for k in KNOCKS:
            s.send(k)
        end = time.monotonic() + wait
        while True:
            left = end - time.monotonic()
            if left <= 0:
                return False
            s.settimeout(left)
            d = s.recv(1400)
            if d[:4] == P and len(d) > 4:
                return True
    except OSError:
        return False
    finally:
        s.close()
def end(unit):
    pid = subprocess.run(["systemctl", "show", "-p", "MainPID", "--value", unit], capture_output=True, text=True).stdout.strip()
    if pid.isdigit() and int(pid) > 0:
        print(f"{{unit}} hasn't answered for {{LIMIT}} s: ending it so it starts again", flush=True)
        try:
            os.kill(int(pid), signal.SIGKILL)
        except OSError:
            pass
def watch(port, unit, host, grace=GRACE, limit=LIMIT, every=EVERY, ask=answers, stop=end):
    time.sleep(grace)
    last = time.monotonic()
    while True:
        if ask(host, port):
            last = time.monotonic()
        elif time.monotonic() - last > limit:
            stop(unit)
            time.sleep(grace)
            last = time.monotonic()
        time.sleep(every)
if __name__ == "__main__":
    watch(int(sys.argv[1]), sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else "127.0.0.1")
LSWATCH
sudo chmod 755 /usr/local/bin/lswatchdog
sudo tee /usr/local/bin/lscrashinfo >/dev/null <<'LSCRASH'
#!/usr/bin/python3 -IS
# lscrashinfo start|stop <server folder> <game> <unit>: the server's crash records, for the app
# (crashes.rs) and the status service. start (ExecStartPre): crashes/modules.json, the modules
# and whether Ham Sandwich is the fixed one. stop (ExecStopPost): when the game ended any way
# but a clean exit, crashes/<UTC time>-<pid>.json with the map, the last log lines and the
# game DLL's ls_crash.log entry (stack, marks); the newest 100 are kept.
import glob, hashlib, json, os, subprocess, sys, time
cmd, srv, game, unit = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
g = os.path.join(srv, game)
out = os.path.join(g, "crashes")
os.makedirs(out, exist_ok=True)
HAM_FIXED = "HAMSHA_FIXED"
HAM_OFFICIAL = ("d6197ed086b8c7ba92fff623ae399f7f0139e957c3ac9b37e061e982573256b6",)
SIGNAMES = dict(zip(["11", "6", "7", "8", "4"], ["SEGV", "ABRT", "BUS", "FPE", "ILL"]))
def sha(p):
    try:
        with open(p, "rb") as f:
            return hashlib.sha256(f.read()).hexdigest()
    except OSError:
        return ""
def now_iso():
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
if cmd == "start":
    mods = []
    paths = glob.glob(os.path.join(g, "addons/amxmodx/modules/*.so")) + glob.glob(os.path.join(g, "addons/amxmodx/dlls/*.so")) + glob.glob(os.path.join(g, "dlls/*.so"))
    for p in sorted(paths):
        rel = os.path.relpath(p, g)
        h = sha(p)
        name = os.path.basename(p).split("_amxx")[0].split("_mm")[0].split(".")[0]
        verdict, why = "unknown", ""
        if name == "hamsandwich":
            if h == HAM_FIXED:
                verdict, why = "ok", "the fixed Ham Sandwich"
            elif h in HAM_OFFICIAL:
                verdict, why = "bad", "the official Ham Sandwich: it corrupts memory at map changes (the server crashes after a map vote)"
            else:
                why = "a Ham Sandwich the app doesn't know"
        mods.append(dict(file=rel, name=name, sha256=h, verdict=verdict, why=why))
    with open(os.path.join(out, "modules.json"), "w") as f:
        json.dump(dict(schema="loner-strike/modules", version=1, time=now_iso(), modules=mods), f)
    with open(os.path.join(out, ".started"), "w") as f:
        f.write(str(time.time()))
    sys.exit(0)
result = os.environ.get("SERVICE_RESULT", "")
code = os.environ.get("EXIT_CODE", "")
status = os.environ.get("EXIT_STATUS", "")
if result == "success" and code == "exited":
    sys.exit(0)
try:
    jobs = subprocess.run(["systemctl", "list-jobs", "--no-legend", unit], capture_output=True, text=True).stdout.split()
except OSError:
    jobs = []
at_stop = "stop" in jobs or "restart" in jobs or status == "TERM"
kind = "hang" if status == "KILL" else ("abort" if status == "ABRT" else "crash")
try:
    with open(os.path.join(out, ".started")) as f:
        started = float(f.read().strip())
except (OSError, ValueError):
    started = 0.0
lines = []
try:
    with open(os.path.join(g, "qconsole.log"), "rb") as f:
        f.seek(0, 2)
        f.seek(max(0, f.tell() - 65536))
        lines = f.read().decode("latin-1", "replace").splitlines()
except OSError:
    pass
mp = ""
for l in reversed(lines):
    if "Mapchange to " in l:
        mp = l.split("Mapchange to ", 1)[1].split()[0]
        break
mode = ""
try:
    with open(os.path.join(g, "addons/amxmodx/data/gamemodes/current.txt")) as f:
        mode = f.read().strip()
except OSError:
    pass
entry, stack, marks, fault, addr, module, offset = "", [], [], status, "", "", ""
crashlog = os.path.join(g, "ls_crash.log")
try:
    if time.time() - os.path.getmtime(crashlog) < 300:
        with open(crashlog, "r", errors="replace") as f:
            parts = [p for p in f.read().split("\n\n") if p.strip()]
        if parts:
            entry = parts[-1]
            sec = ""
            for l in entry.splitlines():
                t = l.strip()
                if t.startswith("signal "):
                    w = t.split()
                    fault = "SIG" + SIGNAMES.get(w[1], w[1])
                    addr = w[3] if len(w) > 3 else ""
                elif t.startswith("where:"):
                    module = t.split()[1].rsplit("/", 1)[-1]
                    if "+0x" in t:
                        offset = "0x" + t.split("+0x", 1)[1].split(")")[0]
                elif t.startswith("stack"):
                    sec = "stack"
                elif t.startswith("last marks"):
                    sec = "marks"
                elif sec == "stack" and t:
                    stack.append(t.rsplit("/", 1)[-1])
                elif sec == "marks" and t and not t.startswith("("):
                    marks.append(t)
except OSError:
    pass
stamp = time.strftime("%Y%m%d-%H%M%S", time.gmtime())
pid = os.environ.get("MAINPID", "0")
files = dict()
if entry:
    name = "ls_crash." + stamp + ".log"
    with open(os.path.join(out, name), "w") as f:
        f.write(entry + "\n")
    files["crashLog"] = name
rec = dict(schema="loner-strike/crash", version=1, time=now_iso(), map=mp, mode=mode,
           uptimeSec=int(time.time() - started) if started else None, mapSec=None, players=None, bots=None,
           kind=kind, fault=fault, address=addr, module=module, offset=offset,
           stack=stack[:64], marks=marks[-50:], lastLines=lines[-40:], atStop=at_stop,
           result=result, exitCode=code, exitStatus=status, files=files)
with open(os.path.join(out, stamp + "-" + pid + ".json"), "w") as f:
    json.dump(rec, f)
for old in sorted(glob.glob(os.path.join(out, "2*.json")))[:-100]:
    try:
        os.remove(old)
    except OSError:
        pass
LSCRASH
sudo sed -i "s/HAMSHA_FIXED/{ham_sha}/" /usr/local/bin/lscrashinfo
sudo chmod 755 /usr/local/bin/lscrashinfo
sudo tee /usr/local/bin/lsregister >/dev/null <<'LSREG'
#!/usr/bin/python3 -IS
# lsregister <address> <game folder>: after a start (the unit's ExecStartPost), puts the server
# back on the Loner-Strike server list, when its friends.cfg says ls_list 1. Returns at once and
# asks in the background while the map loads (the list checks the server itself). It names itself:
# Cloudflare in front of the list turns away Python's default User-Agent (HTTP 403).
import json, os, sys, time, urllib.request
addr, game = sys.argv[1], sys.argv[2]
try:
    with open(os.path.join(game, "addons/amxmodx/data/gamemodes/friends.cfg"), encoding="latin-1") as f:
        listed = any(line.split()[:2] == ["ls_list", "1"] for line in f)
except OSError:
    listed = False
if not listed or os.fork():
    sys.exit(0)
os.setsid()
time.sleep(45)
for _ in range(10):
    try:
        req = urllib.request.Request("https://list.lonerstrike.com/register", data=json.dumps(dict(address=addr)).encode(), headers=dict([("Content-Type", "application/json"), ("User-Agent", "LonerStrike-lsregister/1")]))
        with urllib.request.urlopen(req, timeout=20) as r:
            if json.load(r).get("ok"):
                print("lsregister: %s is on the Loner-Strike server list" % addr, flush=True)
                sys.exit(0)
    except Exception:
        pass
    time.sleep(30)
print("lsregister: %s couldn't be put on the list (the app asks again when it sees it running)" % addr, flush=True)
LSREG
sudo chmod 755 /usr/local/bin/lsregister
sudo tee /etc/systemd/system/{unit}-watchdog.service >/dev/null <<EOF
[Unit]
Description=Loner-Strike server {id} watchdog (starts it again if it freezes)
After={unit}.service
BindsTo={unit}.service

[Service]
User=$(whoami)
ExecStart=/usr/local/bin/lswatchdog {port} {unit} {watch_ip}
Restart=always
RestartSec=10

[Install]
WantedBy={unit}.service
EOF
sudo systemctl daemon-reload
sudo systemctl enable {unit} {unit}-watchdog >/dev/null 2>&1
# (a watchdog already running goes on with the script it started with: started again on this one)
sudo systemctl try-restart {unit}-watchdog >/dev/null 2>&1 || true
echo "@@STEP ready"
"#,
        sandbox = SANDBOX,
        sandbox_paths = SANDBOX_PATHS,
        put_back = PUT_BACK_SH,
        rev = SERVICE_REV,
        ham_sha = HAM_LINUX_SHA
    )
}

/// A line in the game's unit naming how it's written: a unit without it is written again
/// before the server's next start (raise it whenever service_sh's unit changes)
pub const SERVICE_REV: &str = "loner-strike unit 14";

/// Whether the server's HLTV unit on the machine is the one this version writes (true when it
/// has none).
pub fn hltv_current(r: &RemoteInfo, id: &str) -> Result<bool, String> {
    let f = format!("/etc/systemd/system/{}.service", hltv_unit(id));
    let (code, _) = exec_quick(r, &format!("[ ! -e {f} ] || grep -qxF '# {SERVICE_REV}' {f}"))?;
    Ok(code == 0)
}

/// Whether the server's unit on the machine is the one this version writes. (Not reachable,
/// or no unit: says so, and the start that asked finds out the rest.)
pub fn service_current(r: &RemoteInfo, id: &str) -> Result<bool, String> {
    let (code, _) = exec_quick(r, &format!("grep -qxF '# {SERVICE_REV}' /etc/systemd/system/{}.service", unit(id)))?;
    Ok(code == 0)
}

/// Is the server's service running, and for how many seconds?
pub fn active(r: &RemoteInfo, id: &str) -> Result<(bool, u64), String> {
    unit_state(r, &unit(id))
}

/// Is a service running, and for how many seconds?
pub fn unit_active(r: &RemoteInfo, u: &str) -> (bool, u64) {
    unit_state(r, u).unwrap_or((false, 0))
}

/// The connection was busy with something long (an upload, Valve's download), so the
/// machine wasn't asked: not a sign it's unreachable.
pub fn is_busy(err: &str) -> bool {
    err.contains("is busy with something else")
}

/// (running, seconds up), or why the machine couldn't be asked right now.
pub fn unit_state(r: &RemoteInfo, u: &str) -> Result<(bool, u64), String> {
    let (_, out) = exec_quick(r, &format!("systemctl is-active {u}; ps -o etimes= -p \"$(systemctl show -p MainPID --value {u})\" 2>/dev/null"))?;
    let mut lines = out.lines();
    let on = lines.next().map(|l| l.trim() == "active").unwrap_or(false);
    let secs = lines.next().and_then(|l| l.trim().parse().ok()).unwrap_or(0);
    Ok((on, secs))
}

/// The command for `systemctl`: a start the unit's own check refused (ExecCondition) is no error
/// to systemctl, so it's made one, with what the check said.
fn systemctl_sh(id: &str, action: &str) -> String {
    let u = unit(id);
    let run = format!("sudo systemctl {action} {u}");
    if !matches!(action, "start" | "restart") {
        return run;
    }
    format!("{run} && {{ [ \"$(systemctl show -p Result --value {u})\" != exec-condition ] || {{ sudo journalctl -u {u} -n 5 --no-pager -o cat | grep '^Not started'; false; }}; }}")
}

pub fn systemctl(r: &RemoteInfo, id: &str, action: &str) -> Result<(), String> {
    // on the quick connection: Start and Stop don't wait for an upload to finish
    let (code, out) = exec_quick_for(r, &systemctl_sh(id, action), 90)?;
    if code != 0 {
        let m = match action {
            "start" => crate::i18n::Msg::new("remote.serverDidntStart", "The server didn't start ({{details}})."),
            "stop" => crate::i18n::Msg::new("remote.serverDidntStop", "The server didn't stop ({{details}})."),
            "restart" => crate::i18n::Msg::new("remote.serverDidntRestart", "The server didn't restart ({{details}})."),
            _ => crate::i18n::Msg::new("remote.serverCommandFailed", "The server didn't do that ({{details}})."),
        };
        return Err(m.arg("details", out.trim()).en());
    }
    Ok(())
}

/// The last lines of the server's console log.
pub fn console(r: &RemoteInfo, id: &str, game: &str) -> Vec<String> {
    exec_quick_in(r, &format!("tail -n 200 \"$HOME/{}/{game}/qconsole.log\" 2>/dev/null", server_dir(id)), 15)
        .map(|(_, o)| o.lines().map(String::from).collect())
        .unwrap_or_default()
}

/// Takes the server off the machine: the service, its folder, its website status page
/// (Caddy and cloudflared themselves stay, as does a tunnel the host set up by hand), and
/// its shared control service. `for_good`: the server is being deleted, so its visit count
/// and the people helping run it go too (a rebuild keeps them).
pub fn remove(r: &RemoteInfo, id: &str, for_good: bool) -> Result<(), String> {
    let dir = server_dir(id);
    let units = format!(
        "{}{}{}{}{}{}true",
        if for_good { crate::webstatus::remove_sh(id) } else { crate::webstatus::off_sh(id) },
        crate::control::agent::remove_sh(id, for_good),
        crate::voice::remove_sh(id),
        crate::smartchat::linux::remove_sh(id),
        crate::botvoice::linux::remove_sh(id),
        remove_units_sh(id)
    );
    let (mut code, mut out) = exec(r, &units)?;
    if code == 0 {
        // its folder, then what only its owner can remove of it (the folder itself, not through a link)
        let _ = exec_in(r, &format!("rm -rf \"$HOME/{dir}\""));
        (code, out) = exec(r, &format!("cd \"$HOME\" && if [ ! -L loner-strike ] && [ ! -L loner-strike/servers ]; then rm -rf {dir}; fi; [ ! -e {dir} ] && [ ! -L {dir} ]"))?;
    }
    if code != 0 {
        return Err(crate::i18n::Msg::new("remote.couldntRemoveServer", "Couldn't remove it from the server ({{details}}).").arg("details", &out.trim()).en());
    }
    Ok(())
}

/// Every systemd unit a server has on its machine.
fn server_units(id: &str) -> Vec<String> {
    let u = unit(id);
    vec![
        u.clone(),
        format!("{u}-watchdog"),
        hltv_unit(id),
        crate::control::agent::unit(id),
        format!("{}-roles", crate::control::agent::unit(id)),
        crate::webstatus::unit(id),
        crate::webstatus::tunnel_unit(id),
        crate::voice::unit(id),
        crate::smartchat::linux::unit(id),
        crate::botvoice::linux::unit(id),
    ]
}

/// Takes all of a server's units off its machine: every one stopped first, together (so
/// none can start another again in between: a watchdog bound to the game, or units a
/// .wants folder ties together), then disabled, their files and .wants folders gone,
/// systemd told, and any left marked failed cleared. A unit still running after that is
/// an error, not a quiet leftover.
fn remove_units_sh(id: &str) -> String {
    let units = server_units(id);
    let names = units.iter().map(|u| format!("{u}.service")).collect::<Vec<_>>().join(" ");
    let files = units.iter().flat_map(|u| [format!("/etc/systemd/system/{u}.service"), format!("/etc/systemd/system/{u}.service.wants")]).collect::<Vec<_>>().join(" ");
    format!(
        "sudo systemctl stop {names} >/dev/null 2>&1; sudo systemctl disable {names} >/dev/null 2>&1; sudo rm -rf {files}; \
         sudo systemctl daemon-reload; sudo systemctl reset-failed {names} >/dev/null 2>&1; \
         for u in {names}; do if systemctl is-active --quiet \"$u\"; then echo \"$u is still running\"; exit 1; fi; done; "
    )
}

/// HLTV's settings and service on the machine. `cfg` is what it runs at start (with the
/// admin password, so only this user can read it); the admin password also goes in a
/// file of its own for lsrcon. With `on`, the service starts whenever the server does
/// (and now, if the server is up); without, it's stopped and left off.
pub fn hltv_sh(id: &str, cfg: &str, admin: &str, port: u16, on: bool) -> String {
    let main = unit(id);
    let u = hltv_unit(id);
    let dir = server_dir(id);
    let switch = if on {
        format!("sudo systemctl enable {u} >/dev/null 2>&1\nif systemctl is-active --quiet {main}; then sudo systemctl restart {u}; fi")
    } else {
        format!("sudo systemctl disable --now {u} >/dev/null 2>&1 || true")
    };
    format!(
        r#"set -eu
[ "$(id -u)" = 0 ] && ! command -v sudo >/dev/null && sudo() {{ [ "$1" = -n ] && shift; "$@"; }}
SRV="$HOME/{dir}"
# Valve's Linux server comes with HLTV; an old or partial download may not
[ -x "$SRV/hltv" ] || exit 3
@IN
SRV="$HOME/{dir}"
umask 077
cat > "$SRV/loner-strike-hltv.cfg" <<'LSCFG'
{cfg}
LSCFG
printf '%s\n' {admin} > "$SRV/hltv_admin.txt"
@OUT
{sandbox_paths}
sudo tee /etc/systemd/system/{u}.service >/dev/null <<EOF
[Unit]
# {rev}
Description=Loner-Strike HLTV {id}
After={main}.service
BindsTo={main}.service

[Service]
User=$(whoami)
WorkingDirectory=$SRV
Environment=LD_LIBRARY_PATH=$SRV
ExecStartPre=/bin/sleep 5
ExecStart=$SRV/hltv -port {port} +exec loner-strike-hltv.cfg
Restart=always
RestartSec=10
{sandbox}
$LS_ROOT_LIMITS

[Install]
WantedBy={main}.service
EOF
sudo systemctl daemon-reload
{switch}
"#,
        admin = shell_quote(admin),
        sandbox = SANDBOX,
        sandbox_paths = SANDBOX_PATHS,
        rev = SERVICE_REV
    )
}

/// HLTV's demos on the machine: (name, size, modified) for the .dem files in the server's
/// folder and its game folders.
pub fn demos(r: &RemoteInfo, id: &str, game: &str) -> Vec<(String, u64, u64)> {
    let cmd = format!("cd \"$HOME/{}\" && stat -c '%n|%s|%Y' {game}/*.dem *.dem cstrike/*.dem 2>/dev/null", server_dir(id));
    let Ok((_, out)) = exec_quick(r, &cmd) else { return Vec::new() };
    let mut seen = std::collections::HashSet::new();
    out.lines()
        .filter_map(|l| {
            let mut p = l.rsplitn(3, '|');
            let when = p.next()?.trim().parse().ok()?;
            let size = p.next()?.trim().parse().ok()?;
            let path = p.next()?;
            let name = path.rsplit('/').next()?.to_string();
            seen.insert(name.clone()).then_some((name, size, when))
        })
        .collect()
}

/// Where a demo is on the machine (relative to the server's folder), if it's there.
pub fn find_demo(r: &RemoteInfo, id: &str, game: &str, name: &str) -> Option<String> {
    let q = shell_quote(name);
    let cmd = format!("cd \"$HOME/{}\" && for d in {game} . cstrike; do [ -f \"$d\"/{q} ] && {{ echo \"$d\"; break; }}; done", server_dir(id));
    let (_, out) = exec(r, &cmd).ok()?;
    let d = out.lines().next()?.trim().to_string();
    (!d.is_empty()).then(|| format!("{}/{d}/{name}", server_dir(id)))
}

// ---- files the server keeps itself ----------------------------------------------------------
// The plugin (or a command typed in the game) writes some files on the machine: mutes, map
// favourites, admins added in game, stats, logs. For a server there they're read and
// edited on the machine, and this computer's copy is only kept in step (servers.rs never
// uploads them, see server_owned).

/// Separates the files cat_files prints.
const CAT_MARK: &str = "\n@@LS-FILE@@\n";

/// Several files of a folder on the machine in one command: each one's bytes, or None if
/// it isn't there. A failed command is an error, never missing files.
/// Whether two saved machines are the same one: the same address, or the same SSH identity
/// (an IP address and a host name for one machine, like 203.0.113.10 and play.example.com).
/// Ports are the machine's, whoever logs in, so the user doesn't matter.
pub fn same_machine(a: &RemoteInfo, b: &RemoteInfo) -> bool {
    a.host.eq_ignore_ascii_case(&b.host) || matches!((&a.host_key, &b.host_key), (Some(x), Some(y)) if x == y)
}

/// The ports something listens on, on the machine: (UDP, TCP), from `ss`.
pub fn listening(r: &RemoteInfo) -> Result<(std::collections::BTreeSet<u16>, std::collections::BTreeSet<u16>), String> {
    let (code, out) = exec_quick(r, "ss -Hlun 2>/dev/null; echo ---; ss -Hltn 2>/dev/null")?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("remote.couldntSeePortsUse", "Couldn't see which ports are in use on the machine.").en().into());
    }
    let (udp, tcp) = out.split_once("---").unwrap_or((&out, ""));
    Ok((listening_ports(udp), listening_ports(tcp)))
}

/// Local ports in `ss -H` lines: the first address:port on each line (the peer comes after).
fn listening_ports(text: &str) -> std::collections::BTreeSet<u16> {
    text.lines()
        .filter_map(|l| l.split_whitespace().find_map(|w| w.rsplit_once(':').and_then(|(_, p)| p.parse::<u16>().ok())))
        .collect()
}

pub fn cat_files(r: &RemoteInfo, dir: &str, rels: &[&str]) -> Result<Vec<Option<Vec<u8>>>, String> {
    let names = rels.iter().map(|f| shell_quote(f)).collect::<Vec<_>>().join(" ");
    let cmd = format!(
        "cd {} 2>/dev/null || exit 0; for f in {names}; do printf {}; if [ -f \"$f\" ]; then printf Y; cat \"$f\"; else printf N; fi; done",
        shell_quote(dir),
        shell_quote(&CAT_MARK.replace('\n', "\\n"))
    );
    let (code, out) = exec_quick_in(r, &cmd, 15)?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("remote.couldntReadTheServersFiles", "Couldn't read the server's files ({{details}}).").arg("details", &out.trim()).en());
    }
    Ok(split_cat(&out, rels.len()))
}

/// cat_files' output, file by file (Latin-1 text back to bytes).
fn split_cat(out: &str, n: usize) -> Vec<Option<Vec<u8>>> {
    let mut parts = out.split(CAT_MARK).skip(1);
    (0..n)
        .map(|_| {
            let p = parts.next()?;
            p.strip_prefix('Y').map(|b| b.chars().map(|c| c as u8).collect())
        })
        .collect()
}

/// A file of a game folder (`rel`, "/" separated) as the server has it: on the machine
/// for a server there, else this computer's. None: it isn't there. A failed read is an
/// error, never an empty file.
pub fn game_file(g: &crate::game::Game, rel: &str) -> Result<Option<Vec<u8>>, String> {
    match &g.remote {
        Some((r, dir)) => read_file_opt(r, &format!("{dir}/{rel}")),
        None => match std::fs::read(g.dir.join(rel)) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(crate::i18n::Msg::new("fastdl.couldntRead", "Couldn't read {{path}} ({{reason}}).").arg("path", &rel).arg("reason", &e).en()),
        },
    }
}

/// Writes a file of a game folder where the server has it (on the machine first, for a
/// server there), and keeps this computer's copy the same.
pub fn put_game_file(g: &crate::game::Game, rel: &str, data: &[u8]) -> Result<(), String> {
    if let Some((r, dir)) = &g.remote {
        // (its folder may not be there yet: data/studio_settings before a mode's first save)
        write_in(r, &format!("{dir}/{rel}"), data)?;
    }
    let p = g.dir.join(rel);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    crate::sys::write_atomic(&p, data).map_err(|e| crate::i18n::Msg::new("remote.couldntSave", "Couldn't save {{path}} ({{reason}}).").arg("path", &rel).arg("reason", &e).en())
}

/// Removes a file of a game folder where the server has it (on the machine too, for a server
/// there) and this computer's copy. A file that isn't there is fine.
pub fn remove_game_file(g: &crate::game::Game, rel: &str) -> Result<(), String> {
    if let Some((r, dir)) = &g.remote {
        remove_in(r, &[format!("{dir}/{rel}")])?;
    }
    match std::fs::remove_file(g.dir.join(rel)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// For a server on another machine: what the plugin has added to a log there since last
/// time (`rel`), moved aside, printed and removed in one command, and added to the end of
/// this computer's copy of the log, where the usual reading takes it in. Nothing to do for
/// a server here.
pub fn take_log(g: &crate::game::Game, rel: &str) -> Result<(), String> {
    let Some((r, dir)) = &g.remote else { return Ok(()) };
    let f = shell_quote(rel);
    let t = shell_quote(&format!("{rel}.taking"));
    // (a .taking left by a dropped connection is printed first, next time)
    let cmd = format!("cd {} 2>/dev/null || exit 0; [ -e {t} ] || mv {f} {t} 2>/dev/null || exit 0; cat {t} && rm -f {t}", shell_quote(dir));
    let (code, out) = exec_quick_in(r, &cmd, 15)?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("remote.couldntReadTheServers", "Couldn't read the server's {{path}} ({{details}}).").arg("path", &rel).arg("details", &out.trim()).en());
    }
    if out.is_empty() {
        return Ok(());
    }
    let bytes: Vec<u8> = out.chars().map(|c| c as u8).collect();
    let p = g.dir.join(rel);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    use std::io::Write as _;
    std::fs::OpenOptions::new().create(true).append(true).open(&p).and_then(|mut file| file.write_all(&bytes)).map_err(|e| crate::i18n::Msg::new("remote.couldntSave", "Couldn't save {{path}} ({{reason}}).").arg("path", &rel).arg("reason", &e).en())
}

/// AMX Mod X's Ham Sandwich for Linux with the special-bot queue fix (resources/linux/
/// hamsandwich/README.md): the official module uses freed memory on map changes.
const HAM_LINUX: &[u8] = include_bytes!("../resources/linux/hamsandwich/hamsandwich_amxx_i386.so");
const HAM_LINUX_SHA: &str = "dd398607f0dd15d22493dce920eb59f5bc62d5f6710205bff8bbd42c1202510e";

/// Puts the fixed Ham Sandwich on a server on a Linux machine, unless it's there already
/// (or AMX Mod X isn't). Sent beside the old one and renamed over it, so a server running
/// now keeps the copy it loaded; the fixed one loads from the next start. Whether it was sent.
pub fn ensure_ham(r: &RemoteInfo, id: &str, game: &str) -> Result<bool, String> {
    // the machine's own copy, which the unit puts back before every start (ExecStartPre)
    let keep = "loner-strike/bin/hamsandwich_fixed_i386.so";
    let (_, out) = exec_quick(r, &format!("cd \"$HOME\" && if [ -f {keep} ]; then sha256sum {keep} | cut -c1-64; else echo none; fi"))?;
    if out.trim() != HAM_LINUX_SHA {
        let (_, _) = exec_quick(r, "mkdir -p \"$HOME/loner-strike/bin\"")?;
        write_file(r, &format!("{keep}.new"), HAM_LINUX)?;
        let (code, out) = exec_quick(r, &format!("cd \"$HOME\" && mv -f {keep}.new {keep}"))?;
        if code != 0 {
            return Err(crate::i18n::Msg::new("remote.couldntKeepCopyFixed", "Couldn't keep a copy of the fixed Ham Sandwich ({{details}}).").arg("details", &out.trim()).en());
        }
    }
    let rel = format!("{}/{game}/addons/amxmodx/modules/hamsandwich_amxx_i386.so", server_dir(id));
    let q = shell_quote(&rel);
    let (_, out) = exec_quick_in(r, &format!("cd \"$HOME\" && if [ -f {q} ]; then sha256sum {q} | cut -c1-64; else echo none; fi"), 15)?;
    match out.trim() {
        HAM_LINUX_SHA | "none" => return Ok(false),
        _ => {}
    }
    let new = format!("{rel}.new");
    write_in(r, &new, HAM_LINUX)?;
    let (code, out) = exec_quick_in(r, &format!("cd \"$HOME\" && mv -f {} {q}", shell_quote(&new)), 15)?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("remote.couldntPutTheFixedHam", "Couldn't put the fixed Ham Sandwich in place ({{details}}).").arg("details", &out.trim()).en());
    }
    Ok(true)
}

/// What a machine runs Loner-Strike's Python with: only Python's own modules. (Its scripts there
/// start with `#!/usr/bin/python3 -IS`, the same.)
pub const PYTHON: &str = "/usr/bin/python3 -I -S";

/// In front of a setup script's shell: one at a time on a machine (one the app was closed under can
/// still be going there). A lock on the home folder itself: no file is made for it.
pub const ONE_AT_A_TIME: &str = "flock -w 600 -E 75 \"$HOME\"";

/// The usual reasons a machine's script or an upload fails, and what to do about them
pub fn problem(said: &str) -> Option<String> {
    if said.contains("No space left on device") {
        return Some(crate::i18n::Msg::new("remote.diskFull", "The machine's disk is full. Free some space on it, then try again.").en());
    }
    ["sudo: a password is required", "sudo: interactive authentication is required", "sudo: a terminal is required", "is not in the sudoers", "is not allowed to execute", "sudo: command not found", "sudo: not found"].iter().any(|s| said.contains(s)).then(|| {
        crate::i18n::Msg::new("remote.needsSudo", "The user Loner-Strike signs in as can't use sudo without a password on the machine any more, which it could when the server was set up. Give it that back (or sign in as root), then try again.").en()
    })
}

/// The env assignments for SETUP_SH.
/// One stage of SETUP_SH on its own, with the script's start (sudo, failing with a reason,
/// apt): how the security check puts right one thing without the whole setup.
pub fn setup_stage(name: &str) -> Option<String> {
    let head = SETUP_SH.split("\nstep packages\n").next()?;
    let apt = SETUP_SH.lines().find(|l| l.starts_with("apt_get()"))?;
    let body = SETUP_SH.split(&format!("\nstep {name}\n")).nth(1)?;
    let body = body.split("\nstep ").next()?;
    Some(format!("{head}\n{apt}\n{body}\n"))
}

/// The setup script in two: the machine's part (packages, firewall, upkeep), and the server's (from
/// Valve's download on), which is all in its own folders and needs nothing more than the game does.
pub fn setup_machine_sh() -> &'static str {
    SETUP_SH.split("\nstep steamcmd\n").next().unwrap_or_default()
}

pub fn setup_server_sh(id: &str, game: &str) -> String {
    server_stage(id, game, SETUP_SH.split_once("\nstep steamcmd\n").map(|(_, t)| format!("step steamcmd\n{t}")).unwrap_or_default().as_str())
}

/// One stage of the server's part on its own (Reunion's), `extra` set for it
pub fn setup_server_stage(id: &str, game: &str, name: &str, extra: &str) -> Option<String> {
    let body = SETUP_SH.split_once("\nstep steamcmd\n")?.1.split(&format!("\nstep {name}\n")).nth(1)?.split("\nstep ").next()?;
    Some(server_stage(id, game, &format!("{extra}\n{body}\n")))
}

fn server_stage(id: &str, game: &str, body: &str) -> String {
    let head: String = SETUP_SH.lines().take_while(|l| !l.starts_with("[ \"$(uname -m)\"")).map(|l| format!("{l}\n")).collect();
    // (one at a time on a machine, as ONE_AT_A_TIME)
    format!("export {}\nexec 9<\"$HOME\"; flock -w 600 9 || exit 75\n{head}{body}", setup_env(id, game))
}

/// What the security check reads on the machine (one line each, key=value); nothing changes.
pub fn security_check_sh(id: &str) -> String {
    format!(
        r#"echo "user=$(id -un)"
echo "uid=$(id -u)"
sudo -n sshd -T 2>/dev/null | awk '$1=="passwordauthentication"||$1=="kbdinteractiveauthentication"||$1=="permitrootlogin"{{print $1"="$2}}'
grep -qs 'Unattended-Upgrade "1"' /etc/apt/apt.conf.d/20auto-upgrades && echo "updates=yes" || echo "updates=no"
echo "fail2ban=$(systemctl is-active fail2ban 2>/dev/null)"
[ -e /var/run/reboot-required ] && echo "reboot=yes" || echo "reboot=no"
echo "rcon_rules=$(sudo -n iptables -S INPUT 2>/dev/null | grep -- '--string "rcon"' | grep -c -- '--icase')"
echo "firewall_boot=$(systemctl is-enabled lonerstrike-firewall 2>/dev/null)"
[ -e /etc/lonerstrike/rcon-open ] && echo "rcon_open_choice=yes" || echo "rcon_open_choice=no"
echo "sandbox=$(grep -c -xF '# {rev}' /etc/systemd/system/{unit}.service 2>/dev/null)"
echo "logs_timer=$(systemctl is-enabled lonerstrike-logs.timer 2>/dev/null)"
df -P / | awk 'NR==2{{gsub("%","",$5); print "disk_used="$5; print "disk_free_mb="int($4/1024)}}'
awk '/^MemTotal:/{{t=$2}} /^MemAvailable:/{{a=$2}} END{{print "mem_total_mb="int(t/1024); print "mem_avail_mb="int(a/1024)}}' /proc/meminfo
echo "cores=$(nproc)"
echo "load=$(cut -d' ' -f2 /proc/loadavg)"
du -sm "$HOME/loner-strike/servers/{id}" 2>/dev/null | awk '{{print "server_mb="$1}}'
"#,
        rev = SERVICE_REV,
        unit = unit(id),
        id = id
    )
}

/// Runs the log upkeep now (installing it first if this machine hasn't got it yet).
pub fn logs_now(r: &RemoteInfo, id: &str, game: &str) -> Result<(), String> {
    let (have, _) = exec_quick(r, "[ -x /usr/local/sbin/lonerstrike-logs ]")?;
    if have != 0 {
        let sh = setup_stage("security").ok_or_else(|| crate::i18n::Msg::new("remote.appsSetupScriptMissing", "The app's setup script is missing a part.").en())?;
        exec_stream(r, &format!("{} bash -s", setup_env(id, game)), sh.as_bytes(), |_| {})?;
    }
    // (as the servers' own user, the one the app logs in as: never root)
    let (code, out) = exec_in(r, "/usr/local/sbin/lonerstrike-logs")?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("remote.theLogUpkeepDidntRun", "The log upkeep didn't run ({{details}}).").arg("details", &out.trim()).en());
    }
    Ok(())
}

/// Turns SSH password and keyboard logins off (keys only), in a file of its own read before
/// the provider's (sshd takes the first value it finds); checked before SSH is told.
pub const SSH_KEYS_ONLY_SH: &str = r#"set -eu
[ "$(id -u)" = 0 ] && ! command -v sudo >/dev/null && sudo() { [ "$1" = -n ] && shift; "$@"; }
printf '# Loner-Strike: keys only (no password logins)\nPasswordAuthentication no\nKbdInteractiveAuthentication no\n' | sudo tee /etc/ssh/sshd_config.d/00-lonerstrike.conf >/dev/null
sudo sshd -t
sudo systemctl reload ssh 2>/dev/null || sudo systemctl reload sshd
"#;

pub fn setup_env(id: &str, game: &str) -> String {
    let mut env = vec![format!("SRVDIR={}", shell_quote(&server_dir(id))), format!("GAME={}", shell_quote(game))];
    env.extend(FOUNDATION_ENV.iter().map(|(k, v)| format!("{k}={}", shell_quote(v))));
    env.push(format!("REU_CFG={}", shell_quote(&crate::reunion::template_b64())));
    // "Allow players with their own copy of the game" (off for a server the app doesn't know)
    env.push(format!("REU_ON={}", if crate::servers::get(id).is_some_and(|e| e.own_copies) { 1 } else { 0 }));
    // (the upkeep's unit has the game's limits too)
    env.push(format!("LIMITS={}", shell_quote(SANDBOX)));
    env.push(format!("LIMITS_ROOT={}", shell_quote(ROOT_SANDBOX)));
    env.join(" ")
}

#[cfg(test)]
mod tests {

    /// The machine's lsrcon (in service_sh): one packet a command once it has the game's challenge,
    /// kept between runs; a challenge the game turns away is asked for again once and the command
    /// sent again; no answer to a kept one is never a second send. Runs the script with Python
    /// against a stand-in game on a local port (skipped where there's no Python 3).
    #[test]
    fn lsrcon_keeps_the_challenge() {
        let py = ["python3", "python"].into_iter().find(|p| {
            std::process::Command::new(p).arg("-c").arg("import sys; sys.exit(0 if sys.version_info[0] == 3 else 1)").output().is_ok_and(|o| o.status.success())
        });
        let Some(py) = py else {
            eprintln!("no Python 3 here: lsrcon_keeps_the_challenge skipped");
            return;
        };
        let sh = service_sh_for("x", "cstrike", &["-game".to_string()], "", false);
        let from = sh.find("<<'LSRCON'\n").unwrap() + "<<'LSRCON'\n".len();
        let script = &sh[from..from + sh[from..].find("\nLSRCON\n").unwrap()];
        let dir = std::env::temp_dir().join(format!("ls-lsrcon-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("lsrcon"), script).unwrap();
        std::fs::write(dir.join("pw"), "secret\n").unwrap();
        let game = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        game.set_read_timeout(Some(std::time::Duration::from_millis(300))).unwrap();
        let port = game.local_addr().unwrap().port();
        // the stand-in: answers challenges with `ch`, runs a command sent with it ("ok"), turns
        // any other away; `quiet` drops commands without a word (a game that's gone)
        let counts = std::sync::Arc::new(std::sync::Mutex::new((0u32, 0u32)));
        let ch = std::sync::Arc::new(std::sync::Mutex::new(("111".to_string(), false, false)));
        let (c2, h2) = (counts.clone(), ch.clone());
        let t = std::thread::spawn(move || {
            let mut buf = [0u8; 2048];
            loop {
                let Ok((n, from)) = game.recv_from(&mut buf) else {
                    if h2.lock().unwrap().2 {
                        return;
                    }
                    continue;
                };
                let text: String = buf[4..n].iter().map(|&b| b as char).collect();
                let (cur, quiet, _) = h2.lock().unwrap().clone();
                if text.starts_with("challenge rcon") {
                    c2.lock().unwrap().0 += 1;
                    let mut d = b"\xff\xff\xff\xff".to_vec();
                    d.extend(format!("challenge rcon {cur}\n").bytes());
                    game.send_to(&d, from).unwrap();
                } else if let Some(rest) = text.strip_prefix("rcon ") {
                    c2.lock().unwrap().1 += 1;
                    if quiet {
                        continue;
                    }
                    // (a challenge it didn't give: what ReHLDS says after a restart)
                    let reply = if rest.starts_with(&format!("{cur} \"secret\" say_refusals")) {
                        "No challenge for your address.\nBad rcon_password.\nhello\n"
                    } else if rest.starts_with(&format!("{cur} \"secret\" ")) {
                        "ok\n"
                    } else {
                        "No challenge for your address.\n"
                    };
                    let mut d = b"\xff\xff\xff\xffl".to_vec();
                    d.extend(reply.bytes());
                    game.send_to(&d, from).unwrap();
                }
            }
        });
        let run_cmd = |cmd: &str| {
            let o = std::process::Command::new(py)
                .arg("-IS")
                .arg(dir.join("lsrcon"))
                .arg(port.to_string())
                .arg(dir.join("pw"))
                .arg(cmd)
                .env("HOME", &dir)
                .env("USERPROFILE", &dir)
                .output()
                .unwrap();
            (o.status.code(), String::from_utf8_lossy(&o.stdout).to_string())
        };
        let run = || run_cmd("status");
        // the first: a challenge, then the command; the next two: the command alone
        for _ in 0..3 {
            assert_eq!(run(), (Some(0), "ok\n".to_string()));
        }
        assert_eq!(*counts.lock().unwrap(), (1, 3));
        assert!(dir.join(".cache").join("lonerstrike").join(format!("rcon-{port}")).is_file());
        // the game restarted with a new challenge: turned away, asked again, sent again
        ch.lock().unwrap().0 = "222".into();
        assert_eq!(run(), (Some(0), "ok\n".to_string()));
        assert_eq!(*counts.lock().unwrap(), (2, 5));
        // an answer that only has the refusals' words in it ran: given back, never sent again
        let (code, said) = run_cmd("say_refusals");
        assert!(code == Some(0) && said.contains("No challenge for your address.") && said.contains("hello"), "{said}");
        assert_eq!(*counts.lock().unwrap(), (2, 6));
        // no answer to the kept one: gone (2), sent once, and the kept challenge goes
        ch.lock().unwrap().1 = true;
        assert_eq!(run().0, Some(2));
        assert_eq!(*counts.lock().unwrap(), (2, 7));
        assert!(!dir.join(".cache").join("lonerstrike").join(format!("rcon-{port}")).exists());
        ch.lock().unwrap().2 = true;
        t.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
    use super::*;

    #[test]
    fn quoting() {
        assert_eq!(shell_quote("a b"), "'a b'");
        assert_eq!(base64_nopad(b"hello"), "aGVsbG8");
        assert_eq!(lf(b"a\r\nb\r\n\rc"), b"a\nb\n\rc");
        assert_eq!(base64_nopad(b"hi!"), "aGkh");
        assert_eq!(shell_quote("it's"), "'it'\\''s'");
        assert!(setup_env("my-server", "czero").contains("GAME='czero'"));
        let svc = service_sh("x", "cstrike", &["-game".into(), "cstrike".into(), "-port".into(), "27016".into()], "play.example.com:27016");
        // W2: back on the server list after every start (lsregister, when friends.cfg says so)
        assert!(svc.contains("ExecStartPost=-/usr/local/bin/lsregister 'play.example.com:27016' $SRV/cstrike\nExecStart="), "{svc}");
        assert!(svc.contains("sudo tee /usr/local/bin/lsregister") && svc.contains("[\"ls_list\", \"1\"]") && svc.contains("os.fork()") && svc.contains("(\"User-Agent\", \"LonerStrike-lsregister/1\")"), "named, or Cloudflare refuses it");
        assert!(!service_sh("x", "cstrike", &["-game".into(), "cstrike".into()], "").contains("ExecStartPost=-/usr/local/bin/lsregister"), "no address: no line");
        assert!(svc.contains("ExecStart=/usr/local/bin/lswatchdog 27016 lonerstrike-x") && svc.contains("print(f\"{unit} hasn't"));
        assert!(svc.contains("ExecStart=$SRV/hlds_linux '-game' 'cstrike' '-port' '27016'") && svc.contains("lsctl") && svc.contains("b\"\\xff\\xff\\xff\\xff\""));
        // the sandbox in the game's own unit (before the watchdog's), not the watchdog's
        let game = &svc[svc.find("Description=Loner-Strike server x\n").unwrap()..svc.find("lsctl:").unwrap()];
        assert!(game.contains("NoNewPrivileges=yes") && game.contains("InaccessiblePaths=$HOME/.ssh") && svc.contains("mkdir -p \"$HOME/.ssh\"") && !game.contains("ProtectSystem"));
        // (2.0) the home folder read-only but for the servers', no local sockets, and signed in as
        // root the system read-only (the same lines in every unit with the game's limits)
        assert!(game.contains("ReadOnlyPaths=$HOME\nReadWritePaths=$HOME/loner-strike/servers ") && game.contains("RestrictAddressFamilies=AF_INET AF_INET6 AF_NETLINK") && game.contains("{SANDBOX}\n$LS_ROOT_LIMITS\n".replace("{SANDBOX}", SANDBOX).as_str()));
        assert!(SANDBOX_PATHS.ends_with(ROOT_SANDBOX_SH) && ROOT_SANDBOX_SH.ends_with(&format!("LS_ROOT_LIMITS='{ROOT_SANDBOX}'")) && svc.contains(SANDBOX_PATHS));
        let hltv = hltv_sh("x", "cfg", "admin", 27020, true);
        assert!(hltv.contains(&format!("{SANDBOX}\n$LS_ROOT_LIMITS\n")) && hltv.contains(SANDBOX_PATHS));
        // never a ReadWritePaths of the server's own folder: systemd resolves it when the unit
        // starts, and the game can swap loner-strike/servers/<id> for a link (to its home, or /etc)
        assert!(!svc.contains("ReadWritePaths=-$SRV") && !hltv.contains("ReadWritePaths=-$SRV") && !svc.contains("ReadWritePaths=$SRV"));
        // the local sockets that would run something outside the sandbox, by path (the 32-bit game
        // isn't stopped by RestrictAddressFamilies)
        for sock in ["/run/user", "/run/dbus", "/run/systemd/private", "/run/snapd.socket", "/run/docker.sock"] {
            assert!(SANDBOX.lines().any(|l| l.starts_with("InaccessiblePaths=") && l.split_whitespace().any(|p| p.trim_start_matches("InaccessiblePaths=") == format!("-{sock}"))), "{sock}");
        }
        assert_eq!(ROOT_SANDBOX, "ProtectSystem=strict");
        // the setup part in the sandbox writes nothing in the home folder outside the servers' and
        // SteamCMD's; the machine's part makes the link to Steam's client and those folders
        let (m, srv) = (setup_machine_sh(), setup_server_sh("x", "cstrike"));
        assert!(!srv.contains("$HOME/.steam") && m.contains("ln -sf \"$S/linux32/steamclient.so\" \"$HOME/.steam/sdk32/steamclient.so\"") && m.contains("mkdir -p \"$HOME/loner-strike/servers\" \"$HOME/.steam/sdk32\""));
        assert!(m.contains("\"$ROOT_LIMITS\" | sudo tee /etc/systemd/system/lonerstrike-logs.service") && setup_env("x", "cstrike").contains("LIMITS_ROOT='ProtectSystem=strict'"));
    }

    /// The watchdog knocks where the game listens: a set +ip (the last one), else this machine
    #[test]
    fn watchdog_address() {
        let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<String>>();
        assert_eq!(watch_address(&a(&["-game", "cstrike", "-port", "27015"])), "127.0.0.1");
        assert_eq!(watch_address(&a(&["+ip", "0.0.0.0"])), "127.0.0.1");
        assert_eq!(watch_address(&a(&["+ip", "10.0.0.5", "+maxplayers", "20"])), "10.0.0.5");
        assert_eq!(watch_address(&a(&["+ip", "10.0.0.5", "+ip", "192.168.1.9"])), "192.168.1.9");
        assert_eq!(watch_address(&a(&["+ip", "not;an ip"])), "127.0.0.1");
        let svc = service_sh("x", "cstrike", &a(&["-game", "cstrike", "-port", "27016", "+ip", "10.0.0.5"]), "");
        assert!(svc.contains("ExecStart=/usr/local/bin/lswatchdog 27016 lonerstrike-x 10.0.0.5\n"));
    }

    /// The watchdog itself (Python, where there's one), against stand-in servers on this computer:
    /// a healthy server is never ended, whichever way it answers. One started with -nomaster
    /// answers the engine's ping but never the server-info query (Steam's part answers that only
    /// while it talks to Steam's server list: seen on Ubuntu 22.04 with ReHLDS and Valve's engine
    /// alike), and 1.0 to 1.1's watchdog, which asked only that, ended it every 3.5 minutes.
    #[test]
    fn watchdog_never_ends_a_healthy_server() {
        let py = if cfg!(windows) { "python" } else { "python3" };
        if !std::process::Command::new(py).arg("--version").output().is_ok_and(|o| o.status.success()) {
            eprintln!("no {py} here: skipping the watchdog's own checks");
            return;
        }
        let svc = service_sh("x", "cstrike", &["-game".into(), "cstrike".into(), "-port".into(), "27016".into(), "-nomaster".into()], "");
        let body = svc.split_once("<<'LSWATCH'\n").unwrap().1.split_once("\nLSWATCH\n").unwrap().0;
        assert!(svc.contains("sudo systemctl try-restart lonerstrike-x-watchdog"), "a running watchdog picks up the new script");
        let dir = std::env::temp_dir().join(format!("ls-lswatchdog-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("lswatchdog.py");
        std::fs::write(&file, format!("{body}\n")).unwrap();
        let test = r#"
import importlib.util, socket, sys, threading, time
spec = importlib.util.spec_from_file_location("lswatchdog", sys.argv[1])
w = importlib.util.module_from_spec(spec); spec.loader.exec_module(w)
P = b"\xff\xff\xff\xff"
INFO = P + b"TSource Engine Query\x00"
def serve(reply):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind(("127.0.0.1", 0))
    def run():
        while True:
            try:
                d, a = s.recvfrom(1400)
            except OSError:
                continue
            r = reply(d)
            if r:
                s.sendto(r, a)
    threading.Thread(target=run, daemon=True).start()
    return s.getsockname()[1]
# -nomaster (every server not listed in Steam's browser): the engine's ping only
nomaster = serve(lambda d: P + b"j\x00" if d in (P + b"i", P + b"ping\x00") else None)
listed = serve(lambda d: P + b"I\x30name\x00de_dust2\x00" if d == INFO else (P + b"j\x00" if d == P + b"i" else None))
info_only = serve(lambda d: P + b"I\x30name\x00" if d == INFO else None)
# Valve's newer query: a challenge first (S2C_CHALLENGE), only the info for a query that carries it
challenge = serve(lambda d: P + b"A\x01\x02\x03\x04" if d == INFO else (P + b"I\x30name\x00" if d == INFO + b"\x01\x02\x03\x04" else None))
frozen = serve(lambda d: None)
gone = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); gone.bind(("127.0.0.1", 0)); closed = gone.getsockname()[1]; gone.close()
for port in (nomaster, listed, info_only, challenge):
    assert w.answers("127.0.0.1", port), port
for port in (frozen, closed):
    assert not w.answers("127.0.0.1", port, wait=0.3), port
# its loop: a healthy server for many times the limit is never ended; a frozen one is
class Done(Exception):
    pass
def run(port, knocks):
    ended, n = [], [0]
    def ask(h, p):
        n[0] += 1
        if n[0] > knocks:
            raise Done
        return w.answers(h, p, wait=0.2)
    def stop(unit):
        ended.append(unit)
        raise Done
    try:
        w.watch(port, "lonerstrike-x", "127.0.0.1", grace=0, limit=0.3, every=0.05, ask=ask, stop=stop)
    except Done:
        pass
    return ended
for port in (nomaster, listed, challenge):
    assert run(port, 30) == [], port
assert run(frozen, 60) == ["lonerstrike-x"]
print("ok")
"#;
        let t = dir.join("check.py");
        std::fs::write(&t, test).unwrap();
        let out = std::process::Command::new(py).arg(&t).arg(&file).output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).contains("ok"), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }

    /// The machine checks reunion.cfg before a start only with the setting on: any other server's
    /// unit has nothing that could stop it
    #[test]
    fn reunion_checked_on_the_machine_when_on() {
        let args = ["-game".to_string(), "cstrike".to_string()];
        let on = service_sh_for("x", "cstrike", &args, "", true);
        let unit = &on[on.find("Description=Loner-Strike server x\n").unwrap()..];
        let (check, start) = (unit.find("ExecStartPre=/usr/local/bin/lsreunion $SRV cstrike\n").unwrap(), unit.find("ExecStart=$SRV").unwrap());
        assert!(check < start);
        // refused: left stopped, not started again every 5 seconds
        assert!(unit.contains("ExecCondition=/usr/local/bin/lsreunion $SRV cstrike 3\n") && unit.contains("\nRestart=always\n"));
        let start = systemctl_sh("x", "start");
        assert!(start.starts_with("sudo systemctl start lonerstrike-x && ") && start.contains("exec-condition"), "{start}");
        assert_eq!(systemctl_sh("x", "stop"), "sudo systemctl stop lonerstrike-x");
        assert!(on.contains("<<'LSREUNION'\n#!/usr/bin/python3 -IS\n") && on.contains("\nLSREUNION\nsudo chmod 755 /usr/local/bin/lsreunion\n") && !on.contains("@KINDS@"));
        let off = service_sh_for("x", "cstrike", &args, "", false);
        assert!(!off.contains("lsreunion"));
        assert_eq!(service_sh("x", "cstrike", &args, ""), off);
    }

    /// Python on the machine never loads anything from the user's folders or where it's run
    #[test]
    fn the_machines_python_is_isolated() {
        let svc = service_sh_for("x", "cstrike", &["-game".to_string(), "cstrike".to_string()], "", true);
        let first: Vec<&str> = svc.lines().filter(|l| l.starts_with("#!") && l.contains("python")).collect();
        assert!(first.len() >= 5 && first.iter().all(|l| *l == "#!/usr/bin/python3 -IS"), "{first:?}");
    }

    /// The setup script's two parts are all of it; the server's needs no more than the game does
    #[test]
    #[cfg(unix)]
    fn the_setup_scripts_parts() {
        let (a, b) = (setup_machine_sh(), setup_server_sh("x", "cstrike"));
        assert!(a.contains("\nstep security\n") && !a.contains("$SRV/") && !a.contains("step steamcmd"));
        for s in ["steamcmd", "server", "foundation", "reunion", "ready"] {
            assert!(b.contains(&format!("\nstep {s}\n")), "{s}");
        }
        let lines: usize = SETUP_SH.lines().count();
        assert!(a.lines().count() + b.lines().count() >= lines);
        assert!(!b.contains("sudo ") && !b.contains("apt-get"), "only the machine's part");
        let reu = setup_server_stage("x", "cstrike", "reunion", "REU_OFF=1").unwrap();
        assert!(reu.contains("\nREU_OFF=1\n") && reu.contains("sed -i '/reunion_mm/Id'") && !reu.contains("sudo ") && !reu.contains("\nstep "));
        for sh in [a, b.as_str(), reu.as_str()] {
            let o = std::process::Command::new("bash").arg("-n").arg("-c").arg(sh).output().unwrap();
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        }
    }

    /// Everything the app's scripts do in a server's folder is marked so (gamelimits::script)
    #[test]
    fn scripts_mark_their_parts_in_a_servers_folder() {
        for sh in [service_sh_for("x", "cstrike", &["-game".to_string()], "", true), hltv_sh("x", "cfg", "pw", 27020, true), crate::control::agent::install_sh("x", "cstrike", 9090)] {
            let mut inside = false;
            let (mut parts, mut unit) = (0, false);
            for l in sh.lines() {
                match l {
                    "@IN" => (inside, parts) = (true, parts + 1),
                    "@OUT" => inside = false,
                    _ => {
                        unit = (unit || l.contains("<<")) && !matches!(l, "EOF" | "LSRCON" | "LSWATCH" | "LSCRASH" | "LSREG" | "LSREUNION" | "LSCFG");
                        let writes = [" > \"$SRV", "> \"$p\"", "chmod", "install -d", "rm -f"].iter().any(|w| l.contains(w)) && (l.contains("$SRV") || l.contains("loner-strike/servers"));
                        assert!(inside || unit || !writes, "{l}");
                        assert!(!inside || !l.contains("sudo"), "{l}");
                    }
                }
            }
            assert!(parts == 1 && !inside);
        }
    }

    /// What goes in a server's unit is the app's own and the machine's names, never read from the
    /// server's folder
    #[test]
    fn an_update_kept_on_the_machine_is_put_back_before_any_start() {
        let svc = service_sh_for("x", "cstrike", &["-game".to_string(), "cstrike".to_string()], "", false);
        let from = svc.find("sudo tee /etc/systemd/system/lonerstrike-x.service").unwrap();
        let unit = &svc[from..from + svc[from..].find("\nEOF\n").unwrap()];
        // before anything else starts, in the unit's own sandbox (no + or ! prefix), and a put-back
        // that fails stops the start (no -)
        let line = format!("ExecStartPre=/bin/sh -c 'cd $SRV && {PUT_BACK_SH}'");
        assert!(unit.contains(&line), "{unit}");
        assert!(unit.find(&line).unwrap() < unit.find("ExecStartPre=-/usr/local/bin/lscrashinfo").unwrap());
        assert!(!PUT_BACK_SH.contains(['$', '%', '\'', '`', '"']) && SERVICE_REV == "loner-strike unit 14");
        // the paths kept: the app's own, never absolute or with ..
        let p = keep_paths("cstrike", &["cstrike/motd.txt".into(), "/etc/passwd".into(), "cstrike/../../x".into(), "a//b".into(), "swds.dll".into(), "cstrike/motd.txt".into()], false);
        assert_eq!(p, ["cstrike/motd.txt", "swds.dll"]);
        let b = keep_paths("czero", &[], true);
        assert_eq!(b, ["czero/addons", "czero/dlls", "czero/liblist.gam"]);
        // the command: each path quoted, in the server's folder, whole or not at all (renamed last)
        let sh = keep_sh("x", &["cstrike/it's $(id).cfg".into()], true);
        assert!(sh.starts_with("set -e\ncd \"$HOME\"/'loner-strike/servers/x'\n") && sh.contains("ls_keep 'cstrike/it'\\''s $(id).cfg'\n"), "{sh}");
        assert!(sh.contains("find . -maxdepth 1") && sh.find("-cf .ls-update.new/keep.tar").unwrap() < sh.find("mv .ls-update.new .ls-update").unwrap() && sh.trim_end().ends_with("LS-KEPT"));
        assert!(!keep_sh("x", &[], false).contains("find ."));
    }

    /// The put-back itself, in a shell here: kept files back, new ones gone, the copy gone; a copy
    /// still being made (no keep.tar) just goes
    #[cfg(target_os = "linux")]
    #[test]
    fn the_put_back_puts_it_back() {
        let d = std::env::temp_dir().join(format!("ls-putback-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("cstrike/addons")).unwrap();
        std::fs::write(d.join("cstrike/motd.txt"), "old motd").unwrap();
        std::fs::write(d.join("cstrike/addons/a.amxx"), "old plugin").unwrap();
        let home = d.to_string_lossy().to_string();
        let run = |sh: &str| std::process::Command::new("/bin/bash").arg("-c").arg(sh).env("HOME", &home).output().unwrap();
        // (the server's folder is $HOME/loner-strike/servers/x: here, a link to d)
        std::fs::create_dir_all(d.join("loner-strike/servers")).unwrap();
        std::os::unix::fs::symlink(&d, d.join("loner-strike/servers/x")).unwrap();
        let o = run(&keep_sh("x", &keep_paths("cstrike", &["cstrike/motd.txt".into(), "cstrike/addons/new.amxx".into(), "cstrike/addons/a.amxx".into()], false), false));
        assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).contains("LS-KEPT"), "{o:?}");
        // the update changes, adds, and stops part way
        std::fs::write(d.join("cstrike/motd.txt"), "new motd").unwrap();
        std::fs::write(d.join("cstrike/addons/new.amxx"), "new plugin").unwrap();
        std::fs::write(d.join("cstrike/addons/a.amxx"), "half").unwrap();
        let o = run(&format!("cd \"$HOME\"/loner-strike/servers/x && {PUT_BACK_SH}"));
        assert!(o.status.success(), "{o:?}");
        assert_eq!(std::fs::read_to_string(d.join("cstrike/motd.txt")).unwrap(), "old motd");
        assert_eq!(std::fs::read_to_string(d.join("cstrike/addons/a.amxx")).unwrap(), "old plugin");
        assert!(!d.join("cstrike/addons/new.amxx").exists() && !d.join(UPDATE_KEEP).exists());
        // nothing kept: nothing done (a server never updated starts as it is)
        let o = run(&format!("cd \"$HOME\"/loner-strike/servers/x && {PUT_BACK_SH}"));
        assert!(o.status.success() && std::fs::read_to_string(d.join("cstrike/motd.txt")).unwrap() == "old motd");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn nothing_from_a_servers_folder_reaches_its_unit() {
        for own in [false, true] {
            let svc = service_sh_for("x", "cstrike", &["-game".to_string(), "cstrike".to_string()], "", own);
            let from = svc.find("sudo tee /etc/systemd/system/lonerstrike-x.service").unwrap();
            let unit = &svc[from..from + svc[from..].find("\nEOF\n").unwrap()];
            // (all the shell fills in there)
            // (and $LS_ROOT_LIMITS: the app's own ROOT_SANDBOX lines, set by SANDBOX_PATHS from `id -u`)
            let filled = unit.replace("\\$", "").replace("$SRV", "").replace("$HOME", "").replace("$(whoami)", "").replace("$LS_ROOT_LIMITS", "");
            let body: String = filled.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>().join("\n");
            assert!(!body.contains('$') && !body.contains('`'), "{body}");
            assert!(svc.contains("SRV=\"$HOME/loner-strike/servers/x\"\n") && !svc.contains("readlink -f"));
        }
    }

    /// The usual failures say what to do
    #[test]
    fn a_machines_problems_are_said() {
        assert!(problem("tar: x: Cannot write: No space left on device").unwrap().contains("disk is full"));
        for s in ["sudo: a password is required", "cs is not in the sudoers file.", "bash: sudo: command not found"] {
            assert!(problem(s).unwrap().contains("sudo without a password"), "{s}");
        }
        assert!(problem("something else").is_none());
    }

    /// lsctl's list (and the server it picks with no name) is the game servers only, not the
    /// other lonerstrike-* units the machine has
    #[test]
    #[cfg(unix)]
    fn lsctl_lists_only_servers() {
        let svc = service_sh("x", "cstrike", &["-game".into(), "cstrike".into()], "");
        let line = svc.lines().find(|l| l.starts_with("units() {")).unwrap();
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "units-").unwrap();
        let unit = |name: &str, exec: &str| std::fs::write(dir.join(format!("{name}.service")), format!("[Service]\nExecStart={exec}\n")).unwrap();
        unit("lonerstrike-firewall", "/usr/local/sbin/lonerstrike-firewall");
        unit("lonerstrike-logs", "/usr/local/sbin/lonerstrike-logs");
        std::fs::write(dir.join("lonerstrike-logs.timer"), "[Timer]\n").unwrap();
        unit("lonerstrike-friday-night", "/home/u/loner-strike/servers/friday-night/hlds_linux '-game' 'cstrike'");
        unit("lonerstrike-friday-night-watchdog", "/usr/local/bin/lswatchdog 27015 lonerstrike-friday-night 127.0.0.1");
        unit("lonerstrike-friday-night-hltv", "/home/u/loner-strike/servers/friday-night/hltv -port 27020");
        unit("lonerstrike-friday-night-control", "/home/u/loner-strike/bin/ls-control serve --server friday-night --port 9090");
        unit("lonerstrike-zz-control", "/home/u/loner-strike/servers/zz-control/hlds_linux '-game' 'czero'");
        let script = format!("{}\nunits\n", line.replace("/etc/systemd/system", &dir.to_string_lossy()));
        let out = std::process::Command::new("sh").arg("-c").arg(script).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "friday-night\nzz-control\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[cfg(unix)]
    fn scripts_parse() {
        use std::io::Write;
        let svc = service_sh("x", "cstrike", &["-game".into(), "cstrike".into()], "");
        for sh in [SETUP_SH.to_string(), svc] {
            let mut p = std::process::Command::new("bash").arg("-n").stdin(std::process::Stdio::piped()).spawn().unwrap();
            p.stdin.take().unwrap().write_all(sh.as_bytes()).unwrap();
            assert!(p.wait().unwrap().success());
        }
        // the machine's own AMX Mod X settings (admins added in the game) survive its update:
        // every AMX Mod X unpack either leaves the settings out or never replaces one
        assert!(SETUP_SH.contains("CFGS='addons/amxmodx/configs/*'"));
        let untars: Vec<&str> = SETUP_SH.split([';', '\n']).map(str::trim).filter(|c| c.contains("tar xzf \"$TMP/amxx")).collect();
        assert_eq!(untars.len(), 4);
        for t in untars {
            assert!(t.ends_with("--exclude=\"$CFGS\"") || t.ends_with("--skip-old-files --wildcards \"$CFGS\""), "{t}");
        }
    }

    #[test]
    #[cfg(unix)]
    fn security_scripts() {
        use std::io::Write;
        for name in ["firewall", "security"] {
            let sh = setup_stage(name).unwrap();
            assert!(sh.starts_with("set -eu") && sh.contains("apt_get()") && !sh.contains("step steamcmd"), "{name}");
            let mut p = std::process::Command::new("bash").arg("-n").stdin(std::process::Stdio::piped()).spawn().unwrap();
            p.stdin.take().unwrap().write_all(sh.as_bytes()).unwrap();
            assert!(p.wait().unwrap().success(), "{name}");
        }
        assert!(setup_stage("firewall").unwrap().contains("lonerstrike-firewall") && !setup_stage("firewall").unwrap().contains("fail2ban"));
        assert!(setup_stage("nonsense").is_none());
        // Reunion: its own step (the setting runs it alone), off unless the server allows it
        let reu = setup_stage("reunion").unwrap();
        assert!(reu.contains("fetch() {") && reu.contains("REU_ON") && reu.contains("sed -i '/reunion_mm/Id'") && reu.contains("elif [ \"${REU_OFF:-0}\" = 1 ] || { [ -f reunion.cfg ] && head -n1 reunion.cfg | grep -qF \"$REU_MARK\"; }; then") && reu.contains("plugins.ini is missing"));
        assert!(!setup_stage("foundation").unwrap().contains("reunion_mm_i386.so"));
        assert!(setup_env("not-a-server", "cstrike").contains("REU_ON=0"));
        for sh in [security_check_sh("friday"), SSH_KEYS_ONLY_SH.to_string()] {
            let mut p = std::process::Command::new("bash").arg("-n").stdin(std::process::Stdio::piped()).spawn().unwrap();
            p.stdin.take().unwrap().write_all(sh.as_bytes()).unwrap();
            assert!(p.wait().unwrap().success(), "{sh}");
        }
        assert!(security_check_sh("friday").contains("lonerstrike-friday.service") && security_check_sh("friday").contains(SERVICE_REV));
    }

    #[test]
    fn ham_linux_is_the_documented_build() {
        use sha2::Digest;
        let sum: String = sha2::Sha256::digest(HAM_LINUX).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(sum, HAM_LINUX_SHA);
        assert_eq!(&HAM_LINUX[..4], b"\x7fELF");
    }

    #[test]
    fn cat_files_split() {
        let out = format!("{CAT_MARK}Ya\nb{CAT_MARK}N{CAT_MARK}Y");
        assert_eq!(split_cat(&out, 3), vec![Some(b"a\nb".to_vec()), None, Some(vec![])]);
        // a folder that isn't there prints nothing: every file missing
        assert_eq!(split_cat("", 2), vec![None, None]);
    }

    #[test]
    fn removing_a_server_stops_every_unit_first() {
        let sh = remove_units_sh("friday");
        for u in ["lonerstrike-friday", "lonerstrike-friday-watchdog", "lonerstrike-friday-hltv", "lonerstrike-friday-control", "lonerstrike-friday-control-roles", "lonerstrike-friday-status", "lonerstrike-friday-tunnel", "lonerstrike-friday-voice"] {
            assert!(sh.contains(&format!("{u}.service ")) || sh.contains(&format!("{u}.service;")), "{u}");
            assert!(sh.contains(&format!("/etc/systemd/system/{u}.service.wants")), "{u}'s .wants folder");
        }
        // stopped (all at once) before anything is disabled or deleted, then systemd told
        let at = |w: &str| sh.find(w).unwrap();
        assert!(at("systemctl stop") < at("systemctl disable") && at("systemctl disable") < at("rm -rf"));
        assert!(at("rm -rf") < at("daemon-reload") && at("daemon-reload") < at("reset-failed"));
        assert!(sh.contains("is still running\"; exit 1"), "a unit still running is an error");
        // the whole removal runs it before the server's folder goes
        assert!(!sh.contains("$HOME"));
    }

    #[test]
    fn listening_ports_and_machines() {
        let udp = "UNCONN 0      0            0.0.0.0:27015      0.0.0.0:*\nUNCONN 0 0 [::]:27020 [::]:*\nUNCONN 0 0 *:5353 *:*\n";
        assert_eq!(listening_ports(udp).into_iter().collect::<Vec<_>>(), vec![5353, 27015, 27020]);
        assert!(listening_ports("").is_empty());
        let m = |host: &str, key: Option<&str>| RemoteInfo { host: host.into(), user: "cs".into(), key: PathBuf::new(), ssh_port: 22, host_key: key.map(String::from) };
        assert!(same_machine(&m("203.0.113.10", Some("SHA256:a")), &m("play.example.com", Some("SHA256:a"))), "an IP and a host name for one machine");
        assert!(same_machine(&m("Play.Example.com", None), &m("play.example.com", Some("SHA256:a"))));
        assert!(!same_machine(&m("203.0.113.10", Some("SHA256:a")), &m("203.0.113.11", Some("SHA256:b"))));
        assert!(!same_machine(&m("203.0.113.10", None), &m("203.0.113.11", None)));
    }

    /// Runs one of the machine's commands here (GNU tools, as on the machine), with `input`
    fn run_here(dir: &Path, cmd: &str, input: &[u8]) -> (i32, String) {
        use std::io::Write as _;
        let mut p = std::process::Command::new("sh").arg("-c").arg(format!("{cmd} 2>&1")).current_dir(dir).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
        let _ = p.stdin.take().unwrap().write_all(input);
        let o = p.wait_with_output().unwrap();
        (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).to_string())
    }

    fn tgz(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
        for (name, data) in files {
            let mut h = tar::Header::new_gnu();
            h.set_size(data.len() as u64);
            h.set_mode(0o644);
            h.set_cksum();
            tar.append_data(&mut h, name, *data).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap()
    }

    // (the machine's tools are GNU's: the tests that run its scripts here run on Linux only, and
    // build everywhere)
    #[cfg(unix)]
    fn link(to: &Path, at: &Path) {
        std::os::unix::fs::symlink(to, at).unwrap()
    }
    #[cfg(not(unix))]
    fn link(_: &Path, _: &Path) {}
    #[cfg(unix)]
    fn mode(p: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(p).unwrap().permissions().mode() & 0o777
    }
    #[cfg(not(unix))]
    fn mode(_: &Path) -> u32 {
        0
    }

    /// An upload's piece goes in whole or not at all: cut short, every file is as it was and
    /// nothing is left behind. A folder on the way that's a link is followed only inside the
    /// server's folder: one leading out is refused before anything moves, and nothing is
    /// written where it leads
    #[test]
    fn a_piece_goes_in_whole_or_not_at_all() {
        if !cfg!(target_os = "linux") {
            return;
        }
        let root = std::env::temp_dir().join(format!("ls-unpack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let server = root.join("loner-strike/servers/t");
        let to = server.join("cstrike");
        let up = unpack_sh("loner-strike/servers/t/cstrike");
        std::fs::create_dir_all(to.join("maps")).unwrap();
        std::fs::create_dir_all(server.join("shared")).unwrap();
        std::fs::create_dir_all(root.join("outside")).unwrap();
        // a link to elsewhere in the server's folder, and one out of it
        link(&server.join("shared"), &to.join("sound"));
        link(&root.join("outside"), &to.join("out"));
        link(Path::new("/"), &to.join("root"));
        std::fs::write(to.join("maps/de_x.bsp"), b"old map").unwrap();
        std::fs::write(to.join("server.cfg"), b"old cfg").unwrap();
        let big: Vec<u8> = (0..400_000u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        let whole = tgz(&[("server.cfg", b"new cfg"), ("maps/de_x.bsp", &big), ("addons/a b/é.amxx", b"plugin"), ("sound/x.wav", b"wav"), ("addons/amxmodx/data/s.ini", b"s")]);
        let leftovers = || std::fs::read_dir(&to).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(".ls-upload")).count();
        // cut short part way: as it was, nothing new, nothing left over
        for cut in [10, whole.len() / 2, whole.len() - 30] {
            let (code, out) = run_here(&root, &up, &whole[..cut]);
            assert_ne!(code, 0, "{out}");
            assert_eq!(std::fs::read(to.join("maps/de_x.bsp")).unwrap(), b"old map");
            assert_eq!(std::fs::read(to.join("server.cfg")).unwrap(), b"old cfg");
            assert!(!to.join("addons").exists() && !server.join("shared/x.wav").exists() && leftovers() == 0, "{out}");
        }
        // whole: every file in place, through the link inside too, data private, nothing left over
        let (code, out) = run_here(&root, &up, &whole);
        assert_eq!(code, 0, "{out}");
        assert_eq!(std::fs::read(to.join("maps/de_x.bsp")).unwrap(), big);
        assert_eq!(std::fs::read(to.join("server.cfg")).unwrap(), b"new cfg");
        assert_eq!(std::fs::read(to.join("addons/a b/é.amxx")).unwrap(), b"plugin");
        assert_eq!(std::fs::read(server.join("shared/x.wav")).unwrap(), b"wav");
        assert!(to.join("sound").is_symlink());
        assert_eq!(mode(&to.join("addons/amxmodx/data")), 0o700);
        assert_eq!(leftovers(), 0);
        // through a link out of the server's folder (at any depth, or to /): refused before
        // anything moves, nothing made or written there, and said
        std::fs::create_dir_all(root.join("outside/deep")).unwrap();
        for bad in ["out/x.cfg", "out/new/x.cfg", "root/tmp/ls-unpack-x.cfg", "maps/../out/x.cfg"] {
            let (code, out) = run_here(&root, &up, &tgz(&[("server.cfg", b"newer"), (bad, b"x")]));
            assert_ne!(code, 0, "{bad}: {out}");
            assert!(out.contains("Not written") || out.contains(".."), "{bad}: {out}");
            assert_eq!(std::fs::read(to.join("server.cfg")).unwrap(), b"new cfg", "{bad}: nothing moved");
            assert!(std::fs::read_dir(root.join("outside")).unwrap().flatten().all(|e| e.file_name() == "deep") && !Path::new("/tmp/ls-unpack-x.cfg").exists(), "{bad}");
            assert_eq!(leftovers(), 0);
        }
        // a link out of it inside a link in it: still refused
        link(&root.join("outside"), &server.join("shared/out"));
        let (code, out) = run_here(&root, &up, &tgz(&[("sound/out/x.cfg", b"x")]));
        assert!(code != 0 && out.contains("Not written") && !root.join("outside/x.cfg").exists(), "{out}");
        // the server's folder itself: a destination going up and out of it is refused
        let (code, out) = run_here(&root, &unpack_sh("loner-strike/servers/t/cstrike/../../../outside"), &tgz(&[("x.cfg", b"x")]));
        assert!(code != 0 && !root.join("outside/x.cfg").exists(), "{out}");
        // a file that can't go in place: the reason, not tar's last word, and what was there stays
        std::fs::write(to.join("maps/de_x.bsp"), b"old map").unwrap();
        std::fs::create_dir_all(to.join("server.cfg.d")).unwrap();
        let (code, out) = run_here(&root, &up, &tgz(&[("maps/de_x.bsp", b"new"), ("server.cfg.d", b"x")]));
        assert_ne!(code, 0);
        assert!(unpack_problem(&out.lines().map(String::from).collect::<Vec<_>>()).contains("server.cfg.d"), "{out}");
        assert_eq!(leftovers(), 0);
        // one left by a machine that went down is cleared after a day, a fresh one isn't
        std::fs::create_dir_all(to.join(".ls-upload.old")).unwrap();
        std::fs::create_dir_all(to.join(".ls-upload.new")).unwrap();
        assert_eq!(run_here(&root, "touch -d '2 days ago' loner-strike/servers/t/cstrike/.ls-upload.old", b"").0, 0);
        assert_eq!(run_here(&root, &up, &tgz(&[("a.cfg", b"a")])).0, 0);
        assert!(!to.join(".ls-upload.old").exists() && to.join(".ls-upload.new").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A file written in a server's folder: only once all of it has come. Held to the folder
    /// (ONLY_IN_THE_SERVERS_FOLDER), a link out of it on the way, or as the file, is refused
    #[test]
    fn a_file_is_written_whole_or_not_at_all() {
        if !cfg!(target_os = "linux") {
            return;
        }
        let root = std::env::temp_dir().join(format!("ls-writein-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let server = root.join("loner-strike/servers/t");
        std::fs::create_dir_all(server.join("cstrike")).unwrap();
        std::fs::create_dir_all(root.join("outside")).unwrap();
        link(&root.join("outside"), &server.join("cstrike/out"));
        link(&root.join("outside/f.cfg"), &server.join("cstrike/f.cfg"));
        link(&server.join("cstrike/server.cfg"), &server.join("cstrike/in.cfg"));
        std::fs::create_dir_all(server.join("shared")).unwrap();
        link(&server.join("shared"), &server.join("cstrike/sound"));
        let w = "loner-strike/servers/t";
        for within in [None, Some(w)] {
            let p = |rel: &str| format!("loner-strike/servers/t/cstrike/{rel}");
            std::fs::write(server.join("cstrike/server.cfg"), b"old").unwrap();
            let (code, _) = run_here(&root, &write_in_sh(&p("server.cfg"), 10, within), b"new");
            assert_ne!(code, 0);
            assert_eq!(std::fs::read(server.join("cstrike/server.cfg")).unwrap(), b"old");
            assert_eq!(run_here(&root, &write_in_sh(&p("server.cfg"), 10, within), b"0123456789").0, 0);
            assert_eq!(std::fs::read(server.join("cstrike/server.cfg")).unwrap(), b"0123456789");
            assert_eq!(run_here(&root, &write_in_sh(&p("new dir/é.cfg"), 1, within), b"x").0, 0);
            assert_eq!(std::fs::read(server.join("cstrike/new dir/é.cfg")).unwrap(), b"x");
            // a link to a file in it: written through
            assert_eq!(run_here(&root, &write_in_sh(&p("in.cfg"), 2, within), b"in").0, 0);
            assert_eq!(std::fs::read(server.join("cstrike/server.cfg")).unwrap(), b"in");
            assert!(server.join("cstrike/in.cfg").is_symlink());
            // through a folder that's a link in it
            let (code, out) = run_here(&root, &write_in_sh(&p("sound/x.wav"), 3, within), b"wav");
            assert_eq!(code, 0, "{out}");
            assert_eq!(std::fs::read(server.join("shared/x.wav")).unwrap(), b"wav");
            // out of it, through a folder, a file, or ..
            for bad in ["out/x.cfg", "out/new/x.cfg", "f.cfg", "../../../../outside/y.cfg"] {
                let (code, out) = run_here(&root, &write_in_sh(&p(bad), 1, within), b"x");
                let wrote = std::fs::read_dir(root.join("outside")).unwrap().count() > 0;
                if within.is_some() {
                    assert!(code != 0 && !wrote, "{bad}: {out}");
                    // (the reason, last: nothing after it, the temporary file gone quietly)
                    assert!(out.trim_end().lines().last().is_some_and(|l| l.starts_with("Not written: outside this server's folder")), "{bad}: {out}");
                } else {
                    // (as before: where the name leads; the game's limits are what hold it)
                    let _ = std::fs::remove_dir_all(root.join("outside"));
                    std::fs::create_dir_all(root.join("outside")).unwrap();
                }
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Removing in a server's folder: what's there goes (a file that's a link: the link), what isn't
    /// is fine, and through a folder that's a link out of it nothing is removed
    #[test]
    fn removing_stays_in_the_servers_folder() {
        if !cfg!(target_os = "linux") {
            return;
        }
        let root = std::env::temp_dir().join(format!("ls-remove-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let server = root.join("loner-strike/servers/t");
        std::fs::create_dir_all(server.join("cstrike/maps")).unwrap();
        std::fs::create_dir_all(root.join("outside")).unwrap();
        std::fs::write(root.join("outside/keep.cfg"), b"keep").unwrap();
        link(&root.join("outside"), &server.join("cstrike/out"));
        link(&root.join("outside/keep.cfg"), &server.join("cstrike/l.cfg"));
        std::fs::write(server.join("cstrike/maps/a.bsp"), b"a").unwrap();
        let p = |rel: &str| format!("loner-strike/servers/t/cstrike/{rel}");
        let held = |ps: &[String]| ps.iter().map(|x| held_to_as(true, x).unwrap()).collect::<Vec<_>>();
        let ok = [p("maps/a.bsp"), p("maps/none.bsp"), p("nofolder/x"), p("l.cfg")];
        let (code, out) = run_here(&root, &remove_sh(&ok, &held(&ok)), b"");
        assert_eq!(code, 0, "{out}");
        assert!(!server.join("cstrike/maps/a.bsp").exists() && !server.join("cstrike/l.cfg").exists() && !server.join("cstrike/nofolder").exists());
        assert_eq!(std::fs::read(root.join("outside/keep.cfg")).unwrap(), b"keep");
        for bad in [p("out/keep.cfg"), p("../../../../outside/keep.cfg")] {
            let (code, out) = run_here(&root, &remove_sh(std::slice::from_ref(&bad), &held(std::slice::from_ref(&bad))), b"");
            assert!(code != 0 && out.contains("Not removed: outside this server's folder"), "{bad}: {out}");
            assert_eq!(std::fs::read(root.join("outside/keep.cfg")).unwrap(), b"keep");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Held, every folder the app manages in a server's folder takes its writes
    #[test]
    fn the_apps_folders_in_a_server_take_writes() {
        if !cfg!(target_os = "linux") {
            return;
        }
        let root = std::env::temp_dir().join(format!("ls-apps-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("loner-strike/servers/t")).unwrap();
        for rel in ["cstrike/server.cfg", "cstrike/addons/amxmodx/configs/plugins.ini", "cstrike/addons/amxmodx/data/gamemodes/x.json", "cstrike/logs/L1.log", "cstrike/addons/amxmodx/logs/x.log", "cstrike/addons/loner-strike/record.json", "cstrike/x.dem", "hltv_admin.txt", "valve/models/player.mdl.new", "cstrike/addons/amxmodx/modules/hamsandwich_amxx_i386.so.new"] {
            let path = format!("loner-strike/servers/t/{rel}");
            let w = held_to_as(true, &path).unwrap();
            let (code, out) = run_here(&root, &write_in_sh(&path, 2, w.as_deref()), b"ok");
            assert_eq!(code, 0, "{rel}: {out}");
            assert_eq!(std::fs::read(root.join(&path)).unwrap(), b"ok", "{rel}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_servers_own_folder() {
        assert_eq!(servers_folder("loner-strike/servers/a/cstrike/x.cfg").as_deref(), Some("loner-strike/servers/a"));
        assert_eq!(servers_folder("/home/u/loner-strike/servers/a").as_deref(), Some("/home/u/loner-strike/servers/a"));
        assert_eq!(servers_folder("loner-strike/servers/../x"), None);
        assert_eq!(servers_folder("/etc/x"), None);
        assert_eq!(below("loner-strike/servers/a", "loner-strike/servers/a"), ".");
        assert_eq!(below("loner-strike/servers/a", "loner-strike/servers/a/cstrike/x"), "cstrike/x");
        // held: the server's own folder, every folder the app manages there; nothing else
        assert!(ONLY_IN_THE_SERVERS_FOLDER);
        for p in ["loner-strike/servers/a/cstrike/server.cfg", "loner-strike/servers/a/cstrike/logs/L1.log", "loner-strike/servers/a/cstrike/addons/amxmodx/data/x", "loner-strike/servers/a/valve/models/x.mdl.new", "loner-strike/servers/a/hltv_admin.txt", "loner-strike/servers/a/./x.dem"] {
            assert_eq!(held_to_as(true, p), Ok(Some("loner-strike/servers/a".to_string())), "{p}");
        }
        for p in ["/etc/x", "/home/u/.bashrc", ".ssh/authorized_keys", "loner-strike/voice/x.bin", "loner-strike/bin/lsctl", "loner-strike/control/x", "x.cfg"] {
            assert!(held_to_as(true, p).is_err_and(|e| e.contains("outside this server's folder")), "{p}");
            assert_eq!(held_to_as(false, p), Ok(None));
        }
    }

    #[test]
    fn what_a_failed_unpack_says() {
        let said = |l: &[&str]| unpack_problem(&l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert!(said(&["tar: maps/x.bsp: Cannot open: Permission denied", "tar: Exiting with failure status due to previous errors"]).contains("(tar: maps/x.bsp: Cannot open: Permission denied)"));
        assert!(said(&["tar: Exiting with failure status due to previous errors"]).contains("Exiting"));
        assert!(said(&["tar: x: Wrote only 512 of 10240 bytes", "tar: x: Cannot write: No space left on device"]).contains("disk is full"));
        assert!(said(&["sudo: a password is required"]).contains("sudo"));
        assert!(said(&["sudo: interactive authentication is required"]).contains("sudo without a password"));
    }

    /// The machine's scripts as they are sent, to try by hand on a Linux machine
    #[test]
    #[ignore]
    fn print_machine_scripts() {
        let t = "loner-strike/servers/t";
        println!("@@unpack\n{}", unpack_sh(&format!("{t}/cstrike")));
        println!("@@unpack-up\n{}", unpack_sh(&format!("{t}/cstrike/../../../outside")));
        for (name, rel, size) in [("server10", "server.cfg", 10), ("newdir", "new dir/é.cfg", 1), ("in", "in.cfg", 2), ("out_x", "out/x.cfg", 1), ("out_new", "out/new/x.cfg", 1), ("f", "f.cfg", 1), ("up", "../../../../outside/y.cfg", 1)] {
            let path = format!("{t}/cstrike/{rel}");
            println!("@@w-{name}-none\n{}", write_in_sh(&path, size, None));
            println!("@@w-{name}-held\n{}", write_in_sh(&path, size, Some(t)));
        }
        let ok: Vec<String> = ["maps/a.bsp", "maps/none.bsp", "nofolder/x", "l.cfg"].iter().map(|r| format!("{t}/cstrike/{r}")).collect();
        println!("@@rm-ok\n{}", remove_sh(&ok, &ok.iter().map(|_| Some(t.to_string())).collect::<Vec<_>>()));
        for (name, rel) in [("out", "out/keep.cfg"), ("up", "../../../../outside/keep.cfg")] {
            let p = vec![format!("{t}/cstrike/{rel}")];
            println!("@@rm-{name}\n{}", remove_sh(&p, &[Some(t.to_string())]));
        }
        for rel in ["cstrike/addons/amxmodx/configs/plugins.ini", "cstrike/logs/L1.log", "cstrike/addons/amxmodx/logs/x.log", "cstrike/x.dem", "hltv_admin.txt", "valve/models/player.mdl.new"] {
            let path = format!("{t}/{rel}");
            println!("@@app-{}\n{}", rel.replace('/', "_"), write_in_sh(&path, 2, Some(t)));
        }
        println!("@@end");
    }
}
