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

/// A Linux server's update that didn't go in whole on its machine is put back by sending the last
/// good version again (2.0): the app has it (this computer's copy, put back by updateswap, and the
/// bot brain's pinned downloads, setup::foundation::LINUX_FOUNDATIONS), and sends it the way any
/// update goes: uploads and the server's part of setup, in the game's sandbox. Nothing is kept on
/// the machine and nothing there is read to do it, so a hacked game can't change what is put back,
/// and nothing that runs as root or outside the game's sandbox does any of it.
///
/// While the machine's part runs (and until it's been put back) the server's folder has this mark,
/// and its unit doesn't start the server while it's there (START_GUARD_SH), so a cut-off update, a
/// closed app or a reboot never starts it half updated. The game could remove the mark itself,
/// which gains it nothing: it can already change every file the mark protects.
pub const UPDATE_MARK: &str = ".ls-update-pending";

/// What the game's unit checks before every start: no update mark (UPDATE_MARK), else it says why
/// (`lsctl start` and the app show the journal's "Not started" line). No `$`, `%`, `'` or quote (it
/// sits in a unit file, quoted).
pub const START_GUARD_SH: &str = "[ ! -e .ls-update-pending ] || { echo Not started: an update of this server is being put back. Loner-Strike sends it the last good version again, then starts it.; exit 1; }";

/// What a server's folder may still have from 2.0's first put-back (its copy kept on the machine):
/// removed with the mark, never read
const OLD_KEEP: &str = ".ls-update .ls-update.new";

/// Marks the server's folder (UPDATE_MARK) before its machine's part, in the game's sandbox.
/// A directory: `mkdir` never writes through a link someone left in its place.
pub fn update_hold(r: &RemoteInfo, id: &str) -> Result<(), String> {
    let (code, out) = exec_in_for(r, id, &update_hold_sh(id))?;
    if code != 0 {
        let why = out.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string();
        return Err(problem(&out).unwrap_or_else(|| crate::i18n::Msg::new("remote.updateNotMarked", "Couldn't note the update on the server, so nothing was changed there ({{reason}}). Try again.").arg("reason", &why).en()));
    }
    Ok(())
}

fn update_hold_sh(id: &str) -> String {
    format!("cd \"$HOME\"/{} && rm -f -- {UPDATE_MARK} 2>/dev/null; mkdir -p -- {UPDATE_MARK}", shell_quote(&server_dir(id)))
}

/// The machine has the update (or the last good version again): the mark goes, so the server may
/// start (and what 2.0's first put-back may have left there)
pub fn update_final(r: &RemoteInfo, id: &str) -> Result<(), String> {
    let (code, out) = exec_in_for(r, id, &update_final_sh(id))?;
    if code != 0 {
        return Err(out.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string());
    }
    Ok(())
}

/// Opens up a mark the game made unreadable (so `rm -rf` can take it), never through a link: each
/// folder opened with O_NOFOLLOW from the one above it and changed through that handle, so a link
/// swapped in at any moment is never followed (no check, then an act on a name). Its failures don't
/// matter (rm says what's left).
const OPEN_UP_PY: &str = r#"import os, sys
def up(d, name, depth):
    try:
        h = os.open(name, os.O_PATH | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=d)
    except OSError:
        return
    try:
        # (through the handle: an unreadable folder can be opened this way only)
        os.chmod("/proc/self/fd/%d" % h, 0o700)
        fd = os.open("/proc/self/fd/%d" % h, os.O_RDONLY | os.O_DIRECTORY)
        try:
            if depth < 64:
                for n in os.listdir(fd):
                    up(fd, n, depth + 1)
        finally:
            os.close(fd)
    except OSError:
        pass
    finally:
        os.close(h)
up(None, sys.argv[1], 0)"#;

fn update_final_sh(id: &str) -> String {
    // (as the game: the walk never follows a link (OPEN_UP_PY), rm -rf neither; and in the server's
    // own fence, so what rm takes off is in this server's folder only)
    let clean = format!("/usr/bin/python3 -I -S -c {} {UPDATE_MARK}; rm -rf -- {UPDATE_MARK} {OLD_KEEP}", shell_quote(OPEN_UP_PY));
    format!(
        "cd \"$HOME\"/{} && if [ -x /usr/local/bin/lsjail ]; then /usr/local/bin/lsjail --rw \"$PWD\" /bin/sh -c {c}; else /bin/sh -c {c}; fi",
        shell_quote(&server_dir(id)),
        c = shell_quote(&clean)
    )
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
            crate::i18n::Msg::new("remote.keyPassphrase", "That key has a passphrase, which isn't supported yet. Make a key without one for the server.").en()
        } else {
            // the usual mix-up: hosts differ in which account they give you
            let m = match r.user.as_str() {
                "ubuntu" => crate::i18n::Msg::new("remote.keyRefusedUbuntu", "The server didn't accept the key for {{user}} ({{reason}}). Check the user name (Hetzner, DigitalOcean and Vultr use root) and that this key was added to the server."),
                "root" => crate::i18n::Msg::new("remote.keyRefusedRoot", "The server didn't accept the key for {{user}} ({{reason}}). Check the user name (Oracle and AWS use ubuntu) and that this key was added to the server."),
                _ => crate::i18n::Msg::new("remote.keyRefused", "The server didn't accept the key for {{user}} ({{reason}}). Check the user name and that this key was added to the server."),
            };
            m.arg("user", &r.user).arg("reason", e.message()).en()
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
    const CHANGED: crate::i18n::Msg = crate::i18n::Msg::new("remote.identityChanged", "The server's identity has changed since this computer last connected, so the app won't connect. If you rebuilt the machine, run ssh-keygen -R with its address, then delete this server in Loner-Strike and make it again with New server. Otherwise don't connect: someone may be intercepting the connection.");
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
    #[cfg(test)]
    if let Some(v) = stand_in::ran(cmd) {
        return v;
    }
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

/// Runs a command whose output is data (adopt.rs's packed server folder), handing `read` its
/// output as it comes. On the long work's connection; never tried a second time (what was read is
/// the caller's to throw away). The exit code, and what the command said on stderr (cut short).
pub fn exec_reading(r: &RemoteInfo, cmd: &str, read: &mut dyn FnMut(&mut dyn Read) -> Result<(), String>) -> Result<(i32, String), String> {
    let s = session(r, false)?;
    let s = s.lock().unwrap();
    s.set_timeout(120_000);
    let fail = |e: ssh2::Error| crate::i18n::Msg::new("remote.couldntConnectCheckMachine", "Couldn't connect to {{host}} ({{reason}}). Check the machine is running.").arg("host", &r.host).arg("reason", &e).en();
    let mut ch = match s.channel_session() {
        Ok(ch) => ch,
        Err(e) => {
            drop(s);
            drop_session(r, false);
            return Err(fail(e));
        }
    };
    ch.exec(cmd).map_err(fail)?;
    ch.send_eof().map_err(fail)?;
    let got = read(&mut ch);
    if got.is_err() {
        // (not read to the end: the command is left to stop with the closed connection)
        let _ = ch.close();
        return got.map(|_| (0, String::new()));
    }
    // (the rest of the output read off, so the command can end and say how it went)
    let _ = std::io::copy(&mut (&mut ch).take(MAX_READ), &mut std::io::sink());
    let mut err = Vec::new();
    let _ = ch.stderr().take(64 << 10).read_to_end(&mut err);
    let _ = ch.wait_close();
    let code = ch.exit_status().unwrap_or(-1);
    got?;
    Ok((code, crate::rcon::latin1(&err)))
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
    #[cfg(test)]
    if let Some(v) = stand_in::ran(cmd) {
        return v;
    }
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

/// exec_quick_for, with `input` on the command's stdin (what mustn't be in its arguments: every
/// program of the account can read those in /proc)
pub fn exec_quick_input(r: &RemoteInfo, cmd: &str, input: &[u8], secs: u32) -> Result<(i32, String), String> {
    #[cfg(test)]
    if let Some(v) = stand_in::ran(cmd) {
        return v;
    }
    with_session_quick(r, |s, started| {
        s.set_timeout(secs * 1000);
        let mut ch = s.channel_session()?;
        ch.exec(&format!("{cmd} 2>&1"))?;
        started.set(true);
        ch.write_all(input).map_err(|_| ssh2::Error::new(ssh2::ErrorCode::Session(-7), "the command's input couldn't be sent"))?;
        ch.send_eof()?;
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

/// exec_in, fenced to that one server's folder
pub fn exec_in_for(r: &RemoteInfo, id: &str, cmd: &str) -> Result<(i32, String), String> {
    let l = crate::gamelimits::of(r)?;
    exec(r, &crate::gamelimits::command_fenced(l.as_ref(), &crate::gamelimits::Fence::server(id), cmd))
}

/// exec_quick_for, in a server's folder
pub fn exec_quick_in(r: &RemoteInfo, cmd: &str, secs: u32) -> Result<(i32, String), String> {
    let l = crate::gamelimits::of(r)?;
    exec_quick_for(r, &crate::gamelimits::command(l.as_ref(), cmd), secs)
}

/// exec_quick_for of a command that reads in the server's folder `dir` is in: in that server's
/// fence, reading held to it too (SEC-H1). Refused for a folder outside every server's.
pub fn exec_quick_reading(r: &RemoteInfo, dir: &str, cmd: &str, secs: u32) -> Result<(i32, String), String> {
    let within = servers_folder(dir).ok_or_else(|| not_read_outside(dir))?;
    let l = crate::gamelimits::of(r)?;
    exec_quick_for(r, &crate::gamelimits::command_fenced(l.as_ref(), &crate::gamelimits::Fence::Reads(within), cmd), secs)
}

/// A script all of which is in a server's folder (fenced to `f`), its output passed on line by line
pub fn script_in(r: &RemoteInfo, f: &crate::gamelimits::Fence, text: &str, line: impl FnMut(&str)) -> Result<i32, String> {
    let l = crate::gamelimits::of(r)?;
    exec_stream(r, &crate::gamelimits::shell_fenced(l.as_ref(), f), text.as_bytes(), line)
}

/// A script with parts in server `id`'s folder (gamelimits::script), fenced to it
pub fn exec_script(r: &RemoteInfo, id: &str, text: &str, line: impl FnMut(&str)) -> Result<i32, String> {
    let l = crate::gamelimits::of(r)?;
    exec_stream(r, "bash -s", crate::gamelimits::script_fenced(l.as_ref(), &crate::gamelimits::Fence::server(id), text).as_bytes(), line)
}

/// The fence for a path: its server's own folder when it's in one, else the servers' folder
fn fence_of(path: &str) -> crate::gamelimits::Fence {
    servers_folder(path).map(crate::gamelimits::Fence::Folder).unwrap_or(crate::gamelimits::Fence::Servers)
}

/// Writes a file in a server's folder (making the folders it's in), replacing what's in it: only
/// once all of it has come, so a connection cut part way leaves the file as it was. (Written into,
/// not replaced: the file may be a link, or one that shared control's service holds.)
pub fn write_in(r: &RemoteInfo, path: &str, data: &[u8]) -> Result<(), String> {
    #[cfg(test)]
    if let Some(v) = stand_in::write("write_in", path, data) {
        return v;
    }
    let l = crate::gamelimits::of(r)?;
    let within = held_to(path)?;
    let cmd = write_in_sh(path, data.len(), within.as_deref());
    let mut last = String::new();
    let code = exec_stream(r, &crate::gamelimits::filter_fenced(l.as_ref(), &fence_of(path), &cmd), data, |l| {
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
    let l = crate::gamelimits::of(r)?;
    let first = paths.first().and_then(|p| servers_folder(p));
    let fence = match first {
        Some(f) if paths.iter().all(|p| servers_folder(p).as_deref() == Some(f.as_str())) => crate::gamelimits::Fence::Folder(f),
        _ => crate::gamelimits::Fence::Servers,
    };
    let (code, out) = exec(r, &crate::gamelimits::command_fenced(l.as_ref(), &fence, &remove_sh(paths, &held)))?;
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
/// an empty file. Every one is read_in (SEC-H1): held to that server's folder, in its fence with
/// reading held to it too, so a link the game left there that leads out of it is refused, never
/// followed (a map cycle made a link to another server's lsrcon.cfg came back whole before).
pub fn read_file_opt(r: &RemoteInfo, path: &str) -> Result<Option<Vec<u8>>, String> {
    read_in(r, path)
}

/// read_file_opt held to the server's own folder, as write_in writes: in its fence (the game's
/// limits for that folder), and with ONLY_IN_THE_SERVERS_FOLDER a link on the way, or the file
/// itself as a link, is followed only while it leads to somewhere in the folder; one leading out
/// of it is refused ("Not read: outside this server's folder"), never read. (STAB H1: a game's
/// files read by the app to be written back, the Rules page's tables)
pub fn read_in(r: &RemoteInfo, path: &str) -> Result<Option<Vec<u8>>, String> {
    #[cfg(test)]
    if let Some(v) = stand_in::read(path) {
        return v;
    }
    let l = crate::gamelimits::of(r)?;
    read_by(r, path, &read_in_cmd(l.as_ref(), path)?)
}

/// read_in's command, as it goes to the machine: its script in the server's fence with reading
/// held to that folder (SEC-H1: whatever a link on the way leads to by the time it's read)
fn read_in_cmd(l: Option<&crate::gamelimits::Limits>, path: &str) -> Result<String, String> {
    let within = held_to(path).map_err(|_| not_read_outside(path))?;
    // (no fence on this machine: nothing may be looked at first and read after - NOFOLLOW_READ_PY)
    if let (None, Some(w)) = (l, within.as_deref()) {
        return Ok(nofollow_read_sh(w, path));
    }
    Ok(crate::gamelimits::filter_fenced(l, &read_fence_of(path), &read_in_sh(path, within.as_deref())))
}

/// The fence a read of a path runs in: its server's own folder, reading held to it too (SEC-H1)
fn read_fence_of(path: &str) -> crate::gamelimits::Fence {
    servers_folder(path).map(crate::gamelimits::Fence::Reads).unwrap_or(crate::gamelimits::Fence::Servers)
}

fn not_read_outside(path: &str) -> String {
    crate::i18n::Msg::new("remote.couldntReadTheServers", "Couldn't read the server's {{path}} ({{details}}).").arg("path", path).arg("details", "outside this server's folder").en()
}

/// read_in's command: the file and READ_END on the output; exit 44 when it isn't there, 45 (the
/// reason on the error output) when it can't be read or leads out of the folder
fn read_in_sh(path: &str, within: Option<&str>) -> String {
    let Some(w) = within else {
        let p = shell_quote(path);
        return format!("export LC_ALL=C; [ -e {p} ] || exit 44; if cat -- {p}; then printf '\\nLS-READ-END'; exit 0; fi; exit 45");
    };
    let rel = below(w, path);
    let (dir, name) = rel.rsplit_once('/').unwrap_or((".", &rel));
    format!(
        "export LC_ALL=C; ls_no='Not read'; F={into}; eval \"$F\"; W=$(realpath -e -- {w} 2>/dev/null) || exit 44; ls_into \"$W\" \"$W\" {dir} look >&2; c=$?; [ $c = 2 ] && exit 44; [ $c = 0 ] || exit 45; p=\"$ls_dir\"/{name}; if [ -L \"$p\" ]; then q=$(realpath -e -- \"$p\" 2>/dev/null) || exit 44; case \"$q\" in \"$W\"/*) p=$q ;; *) echo \"Not read: outside this server's folder ($p is a link to $q).\" >&2; exit 45 ;; esac; fi; [ -f \"$p\" ] || exit 44; if cat -- \"$p\"; then printf '\\nLS-READ-END'; exit 0; fi; exit 45",
        w = shell_quote(w),
        dir = shell_quote(dir),
        name = shell_quote(name),
        into = shell_quote(INTO_SH),
    )
}

/// Prints a file of a server's folder (`argv[2]`, from that folder `argv[1]` on), the last `argv[3]`
/// bytes of it when that isn't 0, opening it a part at a time from the folder down with no link
/// followed anywhere on the way or as the file itself (the kernel refuses each, O_NOFOLLOW): never
/// another file, whatever the game swaps in meanwhile. Anything else (not there, a link, not a
/// plain file, "..") prints nothing. (SEC-H1, for the reads the app makes every few seconds, a
/// server's status and console: as safe as the fence without starting a service each time.)
const PLAIN_READ_PY: &str = r#"import os, stat, sys
try:
    fd = os.open(sys.argv[1], os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
    parts, tail = sys.argv[2].split("/"), int(sys.argv[3])
    if any(p in ("", ".", "..") for p in parts):
        raise OSError("not a plain path")
    for p in parts[:-1]:
        n = os.open(p, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC, dir_fd=fd)
        os.close(fd)
        fd = n
    f = os.open(parts[-1], os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | os.O_CLOEXEC, dir_fd=fd)
    st = os.fstat(f)
    if not stat.S_ISREG(st.st_mode):
        raise OSError("not a plain file")
    if tail and st.st_size > tail:
        os.lseek(f, st.st_size - tail, 0)
    while True:
        b = os.read(f, 65536)
        if not b:
            break
        sys.stdout.buffer.write(b)
    sys.stdout.buffer.flush()
except (OSError, ValueError):
    pass
"#;

/// The reads of a machine that runs the app's commands without the fence ("as before 1.2": no
/// systemd-run, or no sudo without a password; gamelimits::of None). There nothing holds a read to the
/// server's folder but the read itself, so it can't look first and read after (a game that swaps a
/// link in between would get another file read): each part of the path is opened from the one before
/// with no link followed (O_NOFOLLOW, dir_fd), from the server's own folder down - itself reached the
/// same way from loner-strike/ - so a link anywhere, the file itself one too, is refused by the kernel
/// at the open, whatever is swapped in when. (A link that stays in the folder is refused too there:
/// only with the fence is one followed.)
///   argv[1] "one": argv[2] the server's folder, argv[3] the path below it: the file then "\nLS-READ-END",
///           exit 44 when it isn't there, 45 with "Not read: ..." on the error output when it's refused
///   argv[1] "cat": argv[2] the folder, argv[3] the folder below it the names are in, argv[4..] the names:
///           for each, CAT_MARK then "Y" and the file or "N" (cat_files_sh's output)
const NOFOLLOW_READ_PY: &str = r#"import errno, os, stat, sys
NF = os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC
class Refused(Exception):
    pass
def parts(p):
    ps = [x for x in p.split("/") if x not in ("", ".")]
    if ".." in ps:
        raise Refused("a .. in it")
    return ps
def down(fd, ps):
    for p in ps:
        try:
            n = os.open(p, NF | os.O_DIRECTORY, dir_fd=fd)
        except OSError as e:
            if e.errno == errno.ENOENT:
                raise
            raise Refused(p + " is a link or not a folder")
        os.close(fd)
        fd = n
    return fd
def folder(w):
    # (the home folder's own path up to loner-strike/ as it is; from there on, no link)
    i = w.split("/").index("loner-strike") if "loner-strike" in w.split("/") else -1
    pre, rest = "/".join(w.split("/")[:i]) if i > 0 else "", "/".join(w.split("/")[i:]) if i >= 0 else w
    fd = os.open(pre or ".", os.O_RDONLY | os.O_DIRECTORY | os.O_CLOEXEC)
    return down(fd, parts(rest))
def read(fd, name):
    try:
        f = os.open(name, NF | os.O_NONBLOCK, dir_fd=fd)
    except OSError as e:
        if e.errno == errno.ENOENT:
            raise
        raise Refused(name + " is a link")
    try:
        if not stat.S_ISREG(os.fstat(f).st_mode):
            raise Refused(name + " is not a plain file")
        out = []
        while True:
            b = os.read(f, 65536)
            if not b:
                return b"".join(out)
            out.append(b)
    finally:
        os.close(f)
def one(w, rel):
    ps = parts(rel)
    if not ps:
        raise Refused("not a file")
    fd = down(folder(w), ps[:-1])
    try:
        return read(fd, ps[-1])
    finally:
        os.close(fd)
o = sys.stdout.buffer
if sys.argv[1] == "one":
    try:
        o.write(one(sys.argv[2], sys.argv[3]) + b"\nLS-READ-END")
        o.flush()
    except FileNotFoundError:
        sys.exit(44)
    except (Refused, OSError) as e:
        sys.stderr.write("Not read: outside this server's folder or not a plain file (%s: %s)\n" % (sys.argv[3], e))
        sys.exit(45)
else:
    for name in sys.argv[4:]:
        o.write(b"\n@@LS-FILE@@\n")
        try:
            b = one(sys.argv[2], (sys.argv[3] + "/" + name) if sys.argv[3] not in ("", ".") else name)
            o.write(b"Y" + b)
        except (Refused, OSError):
            o.write(b"N")
    o.flush()
"#;

/// NOFOLLOW_READ_PY's command for one file (read_in on a machine without the fence)
fn nofollow_read_sh(within: &str, path: &str) -> String {
    format!("cd \"$HOME\" && /usr/bin/python3 -I -S -c {} one {} {}", shell_quote(NOFOLLOW_READ_PY), shell_quote(within), shell_quote(&below(within, path)))
}

/// NOFOLLOW_READ_PY's command for cat_files (a machine without the fence)
fn nofollow_cat_sh(within: &str, dir: &str, rels: &[&str]) -> String {
    let names = rels.iter().map(|f| shell_quote(f)).collect::<Vec<_>>().join(" ");
    format!("cd \"$HOME\" && /usr/bin/python3 -I -S -c {} cat {} {} {names}", shell_quote(NOFOLLOW_READ_PY), shell_quote(within), shell_quote(&below(within, dir)))
}

/// A command printing a file of a server's folder as PLAIN_READ_PY reads it (its last `tail` bytes
/// when that isn't 0): nothing for one outside every server's folder. Runs from the home folder.
pub fn plain_read_sh(path: &str, tail: u64) -> String {
    match servers_folder(path) {
        Some(w) => format!("/usr/bin/python3 -I -S -c {} {} {} {tail}", shell_quote(PLAIN_READ_PY), shell_quote(&w), shell_quote(&below(&w, path))),
        None => "true".into(),
    }
}

/// Runs a read command (read_file_opt's, read_in's) and takes the file from its output
fn read_by(r: &RemoteInfo, path: &str, cmd: &str) -> Result<Option<Vec<u8>>, String> {
    #[cfg(test)]
    if let Some(v) = stand_in::ran(cmd) {
        return v.map(|_| None);
    }
    let (code, mut v, err) = with_session(r, |s| {
        s.set_timeout(120_000);
        let mut ch = s.channel_session()?;
        ch.exec(cmd)?;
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
    #[cfg(test)]
    if let Some(v) = stand_in::write("write_file", path, data) {
        return v;
    }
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
        &crate::gamelimits::filter_fenced(l.as_ref(), &fence_of(to), &unpack_sh(to, servers_folder(to).and_then(|f| f.rsplit('/').next().map(String::from)).is_some_and(|id| runs_as_signed_in(r, &id)))),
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
/// `owned`: the server's service runs as the signed-in user (runs_as_signed_in): its admins' file
/// (users.ini, which can hold their passwords) is kept to that user too (2.0 review R-046).
fn unpack_sh(to: &str, owned: bool) -> String {
    let within = servers_folder(to).unwrap_or_else(|| to.to_string());
    let admins = if owned { "f=\"$R/addons/amxmodx/configs/users.ini\"; if [ -f \"$f\" ] && [ ! -L \"$f\" ] && [ -O \"$f\" ]; then chmod go-rwx \"$f\"; fi\n" } else { "" };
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
{admins}exit 0",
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

/// Where Loner-Strike's own folders really are, as the fence takes them (lsjail) and lsrcon finds
/// a server's password file (Python, after `import os, pwd, stat, sys`): `where(path)`. An owner may
/// have moved ~/loner-strike, its servers folder or a server's own folder with a link (1.1 followed
/// any link: 2.0 review R-014..R-016); that link is followed only to a folder of the account's own
/// that no game and no other account can make lead somewhere else. Every other link on the way
/// (one in a server's folder: the game can make those) is refused.
macro_rules! link_rule_py {
    () => {
        r#"# (link_rule) ~/loner-strike, its servers folder and a server's own folder may each be the owner's
# link to a folder elsewhere, followed only when that folder is the account's own (the link too), is
# not /, the home folder or above it, nor inside the home folder (unless on a disk of its own), a
# system or runtime folder or another account's home folder (nor above one), and has no folder above
# it that another account may change (rename it away, put another in its place); and only when what
# it leads to reaches no other server's folder nor Loner-Strike's others (SteamCMD's, its programs,
# shared control's), nor they it. Any other link on the way is refused.
uid = os.getuid()
home = pwd.getpwuid(uid).pw_dir
real_home = os.path.realpath(home)
above = set()
for p in (os.path.abspath(home), real_home):
    while True:
        try:
            st = os.stat(p)
            above.add((st.st_dev, st.st_ino))
        except OSError:
            pass
        if p == "/":
            break
        p = os.path.dirname(p)
disks = {os.stat("/").st_dev, os.stat(real_home).st_dev}
SYSTEM = ("/bin", "/boot", "/dev", "/etc", "/lib", "/lib32", "/lib64", "/libx32", "/proc", "/run", "/sbin", "/snap", "/sys", "/tmp", "/usr", "/var")
OWN = ("loner-strike/steamcmd", "loner-strike/steam", "loner-strike/bin", "loner-strike/control", ".steam", ".ssh")

def inside(p, top):
    return p == top or p.startswith(top.rstrip("/") + "/")

def own_group(gid):
    # (a group only this account is in: its usual private group)
    try:
        import grp
        me = pwd.getpwuid(uid).pw_name
        return all(m == me for m in grp.getgrgid(gid).gr_mem) and all(a.pw_gid != gid or a.pw_uid == uid for a in pwd.getpwall())
    except (ImportError, KeyError, OSError):
        return False

def owners_link(link, tgt):
    # why the owner's link (at one of those three places) can't be followed to tgt, or ""
    try:
        if os.lstat(link).st_uid != uid:
            return "theirs"
        st = os.stat(tgt)
    except OSError:
        return "gone"
    if not stat.S_ISDIR(st.st_mode):
        return "gone"
    if st.st_uid != uid:
        return "theirs"
    if tgt == "/" or (st.st_dev, st.st_ino) in above or (inside(tgt, real_home) and st.st_dev in disks):
        return "home"
    if any(inside(tgt, s) for s in SYSTEM):
        return "system"
    try:
        homes = [os.path.realpath(a.pw_dir) for a in pwd.getpwall() if a.pw_dir.startswith("/")]
    except OSError:
        return "account"
    if any(h not in ("/", real_home) and (inside(tgt, h) or inside(h, tgt)) for h in homes):
        return "account"
    p = tgt
    while p != "/":
        p = os.path.dirname(p)
        try:
            st = os.stat(p)
        except OSError:
            return "gone"
        sticky = st.st_mode & stat.S_ISVTX
        if st.st_uid not in (0, uid) or (st.st_mode & 0o002 and not sticky) or (st.st_mode & 0o020 and not sticky and not own_group(st.st_gid)):
            return "open"
    return ""

def apart(parts, real):
    # a moved folder reaches no other server's folder nor Loner-Strike's others, nor they it (its own,
    # and those inside or above it by name, aside)
    names = [o.split("/") for o in OWN]
    try:
        names += [["loner-strike", "servers", n] for n in os.listdir(os.path.join(real_home, "loner-strike", "servers"))]
    except OSError:
        pass
    for n in names:
        k = min(len(n), len(parts))
        if n[:k] == parts[:k]:
            continue
        other = os.path.realpath(os.path.join(real_home, *n))
        if inside(real, other) or inside(other, real):
            return False
    return True

def where(path):
    # where a path really is, and how: (real, "") through no link, (real, "moved") through the owner's
    # moved folders, (None, why) when a link on the way leads where it may not ("inside": a link
    # anywhere else; "moved:<why>": an owner's one refused)
    path = os.path.abspath(path)
    if not path.startswith(home.rstrip("/") + "/"):
        # (outside the home folder: folders above it may be the machine's own links)
        return os.path.join(os.path.realpath(os.path.dirname(path)), os.path.basename(path)), ""
    parts = path[len(home.rstrip("/")) + 1:].split("/")
    cur, how = real_home, ""
    for i, part in enumerate(parts):
        nxt = os.path.join(cur, part)
        if os.path.islink(nxt):
            if parts[:i + 1] not in (["loner-strike"], ["loner-strike", "servers"]) and not (i == 2 and parts[:2] == ["loner-strike", "servers"]):
                return None, "inside"
            tgt = os.path.realpath(nxt)
            why = owners_link(nxt, tgt)
            if why:
                return None, "moved:" + why
            nxt, how = tgt, "moved"
        cur = nxt
    if how and not apart(parts, cur):
        return None, "moved:shared"
    return cur, how
"#
    };
}

/// The game's fence (`/usr/local/bin/lsjail`: Landlock), installed with every unit that runs a
/// server's programs (service_sh, hltv_sh, logs_sh). Its text is the app's own; it reads nothing
/// from a server's folder.
macro_rules! lsjail_sh {
    () => {
        concat!(r#"sudo tee /usr/local/bin/lsjail.new >/dev/null <<'LSJAIL'
#!/usr/bin/python3 -IS
# lsjail [--rw <folder>]... [--ro <folder>]... [--ro-owner <folder>]... [--reads] [--lib <folder>] <program> [args]: runs one of a
# Loner-Strike server's programs (the game, HLTV, their helpers, its voice and shared control, the log
# upkeep; written by the app) fenced in by the kernel (Landlock): it may write only in the --rw folders,
# its own /tmp, /var/tmp and /dev/shm, and devices and /proc entries that are already there, and it
# can't look into or trace any program outside the fence. With --reads it may also read only those,
# the --ro folders and the system's own (programs, libraries, settings): never a file in another
# server's folder (its passwords) or the account's home, nor list what's in them. Where the kernel can (Landlock 6), it also can't signal a
# program outside the fence or reach one's abstract socket. The kernel checks the file itself, never
# the path that led to it, so no link, renamed folder or /proc/<pid>/root of a program outside the
# sandbox gets it anywhere else; nor does a link it makes in its own folder widen what it may read. --lib: LD_LIBRARY_PATH for the program only (never for this one,
# which a library in the game's folder would otherwise run as). A kernel without Landlock (before
# 5.13, or switched off) runs it without (the app's security check says so); any other failure
# starts nothing. `lsjail --check <folder>...`: whether each would be taken as a --rw folder (the
# app asks before it writes a unit), nothing run.
import ctypes, os, pwd, stat, sys

def die(why):
    print("lsjail: " + why, file=sys.stderr, flush=True)
    sys.exit(1)

if sys.argv[1:] == ["--abi"]:
    # (the kernel asked directly: its Landlock version, 0 for none (ENOSYS, EOPNOTSUPP); anything
    # else it says is no answer: exit 2)
    import ctypes as _c
    _l = _c.CDLL(None, use_errno=True)
    _l.syscall.restype = _c.c_long
    _v = _l.syscall(_c.c_long(444), None, _c.c_long(0), _c.c_long(1))
    if _v < 0 and _c.get_errno() not in (38, 95):
        sys.exit(2)
    print(max(_v, 0))
    sys.exit(0)
"#, link_rule_py!(), r#"
def judge(path, fd):
    # why a --rw path (opened as fd) can't be one, or None: never the home folder or above it, and
    # what was opened must be where the way there leads (link_rule: only the owner's moved folders
    # followed), so nothing swapped in meanwhile
    st = os.fstat(fd)
    if (st.st_dev, st.st_ino) in above:
        return "%s is the home folder or above it" % path
    real = os.readlink("/proc/self/fd/%d" % fd)
    want, how = where(path)
    if want is None or real != want:
        return "%s leads to %s, which isn't where it should be [%s]" % (path, real, how or "changed")
    return None

if sys.argv[1:2] == ["--check"]:
    for d in sys.argv[2:]:
        try:
            fd = os.open(d, os.O_PATH | os.O_CLOEXEC)
        except OSError:
            # (a folder that isn't there: nothing to use in it)
            continue
        why = judge(d, fd)
        os.close(fd)
        if why:
            die(why)
    sys.exit(0)
args, rw, ro, owner, lib, reads = sys.argv[1:], [], [], [], None, False
while args and args[0] in ("--rw", "--ro", "--ro-owner", "--lib", "--reads"):
    if args[0] == "--reads":
        reads, args = True, args[1:]
        continue
    if len(args) < 2:
        break
    if args[0] == "--rw":
        rw.append(args[1])
    elif args[0] == "--ro":
        ro.append(args[1])
    elif args[0] == "--ro-owner":
        owner.append(args[1])
    else:
        lib = args[1]
    args = args[2:]
if args and args[0] == "--":
    args = args[1:]
if not args or not args[0].startswith("/"):
    die("usage: lsjail [--rw <folder>]... [--ro <folder>]... [--reads] [--lib <folder>] </path/to/program> [args]")
env = dict(os.environ)
for k in ("LD_LIBRARY_PATH", "LD_PRELOAD", "LD_AUDIT"):
    env.pop(k, None)
if lib:
    env["LD_LIBRARY_PATH"] = lib

libc = ctypes.CDLL(None, use_errno=True)
libc.syscall.restype = ctypes.c_long
L = ctypes.c_long
CREATE, ADD, RESTRICT = 444, 445, 446
abi = libc.syscall(L(CREATE), None, L(0), L(1))
if abi < 0:
    e = ctypes.get_errno()
    if e not in (38, 95):
        die("Landlock: error %d" % e)
    print("lsjail: no Landlock in this kernel: running without the fence", file=sys.stderr, flush=True)
    os.execve(args[0], args, env)
# (tests on a newer kernel: as an older one fences, never less)
cap = env.pop("LSJAIL_ABI", "")
if cap.isdigit() and 0 < int(cap) < abi:
    abi = int(cap)

# what's fenced: every way of writing, and with --reads reading and listing too (running a program
# isn't: a program can't be read or changed by running it)
WRITE, RMDIR, RMFILE, CHAR, DIR, REG, SOCK, FIFO, BLOCK, SYM = (1 << n for n in (1, 4, 5, 6, 7, 8, 9, 10, 11, 12))
READ, LIST = 1 << 2, 1 << 3
REFER, TRUNCATE = 1 << 13, 1 << 14
ALL = WRITE | RMDIR | RMFILE | CHAR | DIR | REG | SOCK | FIFO | BLOCK | SYM
if abi >= 2:
    ALL |= REFER
if abi >= 3:
    ALL |= TRUNCATE
FILES = WRITE | (TRUNCATE if abi >= 3 else 0)
LOOK = READ | LIST if reads else 0
HANDLED = ALL | LOOK

class Attr(ctypes.Structure):
    _fields_ = [("fs", ctypes.c_uint64)]

class Attr6(ctypes.Structure):
    # (Landlock 6: handled_access_fs, handled_access_net, scoped)
    _fields_ = [("fs", ctypes.c_uint64), ("net", ctypes.c_uint64), ("scoped", ctypes.c_uint64)]

class Beneath(ctypes.Structure):
    _pack_ = 1
    _fields_ = [("allowed", ctypes.c_uint64), ("fd", ctypes.c_int32)]

# abstract unix sockets (1) and signals (2) of programs outside the fence, where the kernel can
rs = -1
if abi >= 6:
    attr = Attr6(HANDLED, 0, 3)
    rs = libc.syscall(L(CREATE), ctypes.byref(attr), L(ctypes.sizeof(attr)), L(0))
    if rs < 0:
        # (a kernel that says 6 but won't take it: fenced as before, without the scopes)
        print("lsjail: Landlock scopes refused (error %d): fenced without them" % ctypes.get_errno(), file=sys.stderr, flush=True)
if rs < 0:
    attr = Attr(HANDLED)
    rs = libc.syscall(L(CREATE), ctypes.byref(attr), L(ctypes.sizeof(attr)), L(0))
if rs < 0:
    die("Landlock: error %d" % ctypes.get_errno())

def allow(path, access, mine):
    try:
        fd = os.open(path, os.O_PATH | os.O_CLOEXEC)
    except OSError:
        # (a folder that isn't there: nothing to use in it)
        return
    st = os.fstat(fd)
    # one that leads somewhere else (a link, a renamed folder) is refused, but for the owner's moved
    # folders (link_rule). Every part below the home folder is looked at (the game owns those inside
    # its folder)
    if mine:
        why = judge(path, fd)
        if why:
            die(why)
    if not stat.S_ISDIR(st.st_mode):
        # (a file: only what a file can be given)
        access &= WRITE | READ | (TRUNCATE if abi >= 3 else 0)
    rule = Beneath(access, fd)
    if libc.syscall(L(ADD), L(rs), L(1), ctypes.byref(rule), L(0)) != 0:
        die("Landlock: %s: error %d" % (path, ctypes.get_errno()))
    os.close(fd)

for d in rw:
    allow(d, ALL | LOOK, True)
for d in ro:
    allow(d, LOOK, False)
# the owner's own folders from the server's settings, read-only: opened once, and judged where that
# really is (no check, then an open of a name): never /, the home folder, any server's folder,
# SteamCMD's or Steam's client folder, nor a folder inside or above one of them; never through a link
# as its last part (what that leads to can change), nor where anyone can make things (/tmp, /dev/shm...)
unsafe = [real_home]
for d in ("loner-strike/steamcmd", "loner-strike/steam", ".steam/sdk32", "loner-strike/servers"):
    unsafe.append(os.path.realpath(os.path.join(real_home, d)))
try:
    for n in os.listdir(os.path.join(real_home, "loner-strike", "servers")):
        unsafe.append(os.path.realpath(os.path.join(real_home, "loner-strike", "servers", n)))
except OSError:
    pass
for d in owner if reads else []:
    try:
        fd = os.open(d, os.O_PATH | os.O_CLOEXEC | os.O_DIRECTORY)
    except OSError:
        continue
    real = os.readlink("/proc/self/fd/%d" % fd)
    st = os.fstat(fd)
    given = os.path.abspath(d)
    link = real != os.path.join(os.path.realpath(os.path.dirname(given)), os.path.basename(given))
    runtime = any(real == t or real.startswith(t + "/") for t in ("/proc", "/sys", "/dev", "/run", "/tmp", "/var/tmp"))
    if link or runtime or real == "/" or (st.st_dev, st.st_ino) in above or any(real == u or real.startswith(u + "/") or u.startswith(real + "/") for u in unsafe):
        print("lsjail: %s (%s) isn't a folder the game may read: left out" % (d, real), file=sys.stderr, flush=True)
        os.close(fd)
        continue
    rule = Beneath(LOOK, fd)
    if libc.syscall(L(ADD), L(rs), L(1), ctypes.byref(rule), L(0)) != 0:
        die("Landlock: %s: error %d" % (d, ctypes.get_errno()))
    os.close(fd)
for d in ("/tmp", "/var/tmp", "/dev/shm"):
    allow(d, ALL | LOOK, False)
for d in ("/dev", "/proc"):
    allow(d, FILES | LOOK, False)
if reads:
    # (nothing above the allowed folders, not even / , may be listed: the engine tries to list each
    # folder from / down to its own thousands of times a minute and does without it (bench: files and
    # maps asked for in another case still found, rounds with bots played), so the home folder and
    # other servers' folders stay unlistable)
    # the system's own: programs, libraries, settings, the kernel's views
    # (of /run only what finds names (DNS): never the journal or the account's own runtime folder)
    # (not /opt: an owner's own things may be kept there; folders of theirs come as --ro-owner)
    for d in ("/usr", "/lib", "/lib32", "/lib64", "/libx32", "/bin", "/sbin", "/etc", "/sys", "/run/systemd/resolve", "/run/resolvconf", "/run/nscd", "/var/lib/ca-certificates"):
        allow(d, LOOK, False)
    # (and wherever this machine keeps its name servers: NetworkManager's, connman's... its folder,
    # as they replace the file by renaming a new one over it; never /run itself)
    rc = os.path.dirname(os.path.realpath("/etc/resolv.conf"))
    if (rc.startswith("/run/") or rc.startswith("/usr/")) and not rc.startswith(real_home):
        allow(rc, LOOK, False)
    # (never because of a link in a fenced folder: the program there could make one to anything. An
    # owner's own folders for maps or the like come as --ro, from the server's settings)
if libc.prctl(38, ctypes.c_ulong(1), ctypes.c_ulong(0), ctypes.c_ulong(0), ctypes.c_ulong(0)) != 0 or libc.syscall(L(RESTRICT), L(rs), L(0)) != 0:
    die("Landlock: error %d" % ctypes.get_errno())
os.close(rs)
os.execve(args[0], args, env)
LSJAIL
sudo chmod 755 /usr/local/bin/lsjail.new
# (only a changed one replaces it: its time is when programs started before it were last fenced)
if cmp -s /usr/local/bin/lsjail.new /usr/local/bin/lsjail; then sudo rm -f /usr/local/bin/lsjail.new; else sudo mv -f /usr/local/bin/lsjail.new /usr/local/bin/lsjail; fi
"#)
    };
}

/// The fence's own text (lsjail_sh!'s program), as the machine should have it
pub fn lsjail_py() -> String {
    lsjail_sh!().split_once("<<'LSJAIL'\n").map(|(_, t)| t).and_then(|t| t.split_once("\nLSJAIL\n")).map(|(t, _)| format!("{t}\n")).unwrap_or_default()
}

/// For the side units that have a system-call filter (shared control, the bots' voice): the line that
/// lets the fence (lsjail, always in front of their program) work under that filter. Fails closed:
/// only two answers it knows leave a unit without the fence, each said in its journal by lsjail and in
/// the security check (`$LSF` then makes the filter answer "no such call", which lsjail takes for a
/// kernel without Landlock): the kernel has no Landlock, or this systemd doesn't know Landlock's calls.
/// The kernel is asked directly (lsjail --abi: only its ENOSYS or EOPNOTSUPP is "no Landlock"), never
/// a file that may just not be there. Anything else it can't tell stops the script before the unit is
/// written (the old one stays).
pub const FENCE_PROBE_SH: &str = r#"LSF=""
LSV=$("${LS_LSJAIL:-/usr/local/bin/lsjail}" --abi 2>/dev/null) || { echo "@@FAIL Couldn't ask this machine's kernel whether it has Landlock, so its service wasn't changed. Try again."; exit 3; }
case "$LSV" in
  0) LSF="SystemCallErrorNumber=ENOSYS" ;;
  [1-9]|[1-9][0-9])
    LSA=$(systemd-analyze syscall-filter 2>/dev/null) || { echo "@@FAIL Couldn't ask systemd which system calls it knows, so its service wasn't changed. Try again."; exit 3; }
    if printf '%s\n' "$LSA" | grep -qw landlock_create_ruleset; then LSF="SystemCallFilter=landlock_create_ruleset landlock_add_rule landlock_restrict_self"
    elif printf '%s\n' "$LSA" | grep -qw read; then LSF="SystemCallErrorNumber=ENOSYS"
    else echo "@@FAIL systemd's answer about system calls wasn't clear, so its service wasn't changed. Try again."; exit 3; fi ;;
  *) echo "@@FAIL The kernel's answer about Landlock wasn't clear, so its service wasn't changed. Try again."; exit 3 ;;
esac
"#;

/// What puts the fence on a machine (gamelimits, before the app's first command in a sandbox there)
pub fn lsjail_install_sh() -> &'static str {
    lsjail_sh!()
}

/// The machine's lsrcon (`/usr/local/bin/lsrcon`, LSRCON_REV): how the app sends a server's
/// commands to its game there. Installed with every server's service (service_sh), and on its own
/// before the first command of a run to a machine an older Loner-Strike set up (helpers_sh): 1.1's
/// read the command from its arguments, and took this version's "-" for the command itself
/// (2.0 review R-013).
macro_rules! lsrcon_sh {
    () => {
        concat!(r#"sudo tee /usr/local/bin/lsrcon >/dev/null <<'LSRCON'
#!/usr/bin/python3 -IS
# lsrcon rev 2
# lsrcon <port> <password file> <command>: a server command to a game on this machine,
# for the Loner-Strike app (it sends commands over SSH, so the password stays here).
# One packet a command: the game's challenge is kept (~/.cache/lonerstrike/rcon-<port>) and used
# again, as the app does. A kept one the game turns away (it restarted) is asked for again once and
# the command sent again: only when the whole answer is the engine's refusal ("No challenge for your
# address.", "Bad challenge." or "Bad rcon_password."), never an answer that just has those words in
# it (a say or a plugin's text: it ran). No answer at all to a kept one: the game's gone (exit 2),
# and the command is never sent twice. Only the game's own packets count: the socket is bound to
# 127.0.0.1 and connected to the game's port, so the system drops anything from elsewhere.
import os, pwd, socket, stat, sys
"#, link_rule_py!(), r#"# (the password file only as a plain file in a server's folder, opened where it really is: never
# through a link the game put there, so no other file's first line goes to the game's port)
# (and only in the server's own folder, found as the game's fence finds it (link_rule: the owner's
# link to it elsewhere too): lsrcon never hands a game another server's password)
given = os.path.abspath(sys.argv[2])
mine = given.split("/loner-strike/servers/", 1)[1].split("/", 1)[0] if "/loner-strike/servers/" in given else ""
base = where(os.path.join(home, "loner-strike", "servers", mine))[0] if mine not in ("", ".", "..") else None
real = os.path.realpath(given)
try:
    fd = os.open(real, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
except OSError:
    sys.exit(2)
if not base or not real.startswith(base + "/") or os.readlink("/proc/self/fd/%d" % fd) != real or not stat.S_ISREG(os.fstat(fd).st_mode):
    sys.exit(2)
port, pw = int(sys.argv[1]), os.fdopen(fd, encoding="latin-1").readline(200).strip()
# the command: "-" reads it from the input (the app's way: a command, a new password in it, never
# in a program's arguments, which every program of this user can read in /proc)
CMD = sys.stdin.buffer.read(65536).rstrip(b"\r\n") if sys.argv[3:] == ["-"] else " ".join(sys.argv[3:]).encode("latin-1")
if not pw or not all("!" <= c <= "~" for c in pw):
    sys.exit(2)
P = b"\xff\xff\xff\xff"
GAME = ("127.0.0.1", port)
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
    got, open_ = [], {}
    while True:
        try:
            d = s.recv(65535)
        except (socket.timeout, OSError):
            break
        if len(d) > 9 and d[:4] == b"\xfe\xff\xff\xff":
            k, n, t = d[4:8], d[8] >> 4, d[8] & 15
            g = open_.get(k)
            if g is None or len(g[1]) >= g[0]:
                g = open_[k] = (t, {})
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
"#)
    };
}

/// The servers' log upkeep (its script, unit and daily timer), the same in setup and whenever a
/// server's service is written (service_sh), so a machine set up by an older version gets this
/// version's sandbox and fence for it at the next sync. Needs `$LIMITS` and `$LIMITS_ROOT`.
macro_rules! logs_sh {
    () => {
        concat!(
            lsjail_sh!(),
            r#"# the servers' logs kept from filling the disk, once a day: the console log (-condebug, never
# cut by the game) back to its last 5 MB past 20 MB, the game's and AMX Mod X's day logs gone
# after 30 days
sudo tee /usr/local/sbin/lonerstrike-logs >/dev/null <<LSLOGS
#!/bin/sh
# Loner-Strike: keeps the servers' logs from filling the disk (written by the app)
# (runs as the servers' own user, never root: the game can write in these folders, so a link
# put there is never followed into anything that user can't already change)
# (and each server's logs fenced to its own folder: one game's log never reaches another's files.
# A server's folder the owner moved with a link is its folder too, where the fence follows that link
# (its link rule); one it won't follow is left alone, its words in the journal)
for d in $HOME/loner-strike/servers/*/; do
  /usr/local/bin/lsjail --rw "\${d%/}" /bin/sh -c '
    d=\$1
    for f in "\$d"qconsole.log "\$d"*/qconsole.log; do
      [ -f "\$f" ] && [ ! -L "\$f" ] || continue
      if [ "\$(stat -c %s "\$f")" -gt 20971520 ]; then
        t=\$(mktemp) && tail -c 5242880 "\$f" > "\$t" && cat "\$t" > "\$f"; rm -f "\$t"
      fi
    done
    find -P "\$d" -xdev -path "*/logs/*" -name "*.log" -type f -mtime +30 -delete 2>/dev/null
    true' sh "\$d"
done
exit 0
LSLOGS
sudo chmod 755 /usr/local/sbin/lonerstrike-logs
ROOT_LIMITS=""; [ "$(id -u)" != 0 ] || ROOT_LIMITS="$LIMITS_ROOT"
# (the script itself writes nothing: every server's part runs in that server's own fence, so the
# unit has none around it, which would keep a moved server's folder out. Those folders the fence
# follows are writable to the unit too: the sandbox has the home folder read-only, and a root
# account's system. Plain paths only, as the sandbox's lines take them)
LS_MOVED=""
for d in "$HOME"/loner-strike/servers/*/; do
  d=${d%/}
  [ -L "$d" ] && /usr/local/bin/lsjail --check "$d" >/dev/null 2>&1 || continue
  t=$(realpath -e -- "$d") || continue
  case "$t" in /*[!A-Za-z0-9_./@+-]*|"") continue ;; esac
  LS_MOVED="$LS_MOVED -$t"
done
printf '[Unit]\n# loner-strike logs unit 4\nDescription=Loner-Strike log upkeep\n\n[Service]\nType=oneshot\nUser=%s\nExecStart=/usr/local/sbin/lonerstrike-logs\nNice=19\n%s\n%s\n%s\n' "$(whoami)" "$(printf '%s' "$LIMITS" | sed "s|[\$]HOME|$HOME|g")" "$ROOT_LIMITS" "${LS_MOVED:+ReadWritePaths=$LS_MOVED}" | sudo tee /etc/systemd/system/lonerstrike-logs.service >/dev/null
printf '[Unit]\nDescription=Loner-Strike log upkeep, daily\n\n[Timer]\nOnCalendar=daily\nPersistent=true\nRandomizedDelaySec=1h\n\n[Install]\nWantedBy=timers.target\n' | sudo tee /etc/systemd/system/lonerstrike-logs.timer >/dev/null
sudo systemctl daemon-reload
sudo systemctl enable --now lonerstrike-logs.timer >/dev/null 2>&1 || true

"#
        )
    };
}

/// What the setup scripts here say when they fail (`fail "..."` / `echo "@@FAIL ..."`): templates
/// the reply middleware recognizes (i18n::annotate) when a job's error is one of them, byte for byte
/// what the script prints with the shell's values in the placeholders
#[allow(dead_code)]
const SCRIPT_TEXTS: [crate::i18n::Msg; 12] = [
    crate::i18n::Msg::new("remote.script.checksum", "{{file}} didn't match its checksum."),
    crate::i18n::Msg::new("remote.script.download", "Couldn't download {{file}}."),
    crate::i18n::Msg::new("remote.script.noMetamodPlugins", "Metamod's plugins.ini is missing on the server ({{path}}). Repair the server (Update server files) and try again."),
    crate::i18n::Msg::new("remote.script.notDebian", "Only Ubuntu and Debian are supported. Reinstall the machine with Ubuntu 24.04 at your provider."),
    crate::i18n::Msg::new("remote.script.noSudo", "The user {{user}} can't use sudo without a password, which setup needs. Use the root user instead, or give this user sudo without a password."),
    crate::i18n::Msg::new("remote.script.notX86", "This machine is {{arch}}. The Counter-Strike server only runs on x86 (AMD or Intel) machines."),
    crate::i18n::Msg::new("remote.script.oldGlibc", "This machine's Linux is too old for the server (glibc {{version}}). It needs Ubuntu 22.04, Debian 12 or newer: reinstall the machine with Ubuntu 24.04 at your provider."),
    crate::i18n::Msg::new("remote.script.valveUnfinished", "Valve's download didn't finish. Try again in a while."),
    crate::i18n::Msg::new("remote.script.landlockUnknown", "Couldn't ask this machine's kernel whether it has Landlock, so its service wasn't changed. Try again."),
    crate::i18n::Msg::new("remote.script.syscallsUnknown", "Couldn't ask systemd which system calls it knows, so its service wasn't changed. Try again."),
    crate::i18n::Msg::new("remote.script.syscallsUnclear", "systemd's answer about system calls wasn't clear, so its service wasn't changed. Try again."),
    crate::i18n::Msg::new("remote.script.landlockUnclear", "The kernel's answer about Landlock wasn't clear, so its service wasn't changed. Try again."),
];

/// Sets up the machine and the server (safe to run again): the 32-bit libraries the
/// server needs, the game ports in the machine's own firewall, SteamCMD and Valve's
/// server, then Metamod-P, AMX Mod X and ReGameDLL (Linux builds, checked by sha256).
/// Progress lines start with @@STEP; a failure with @@FAIL.
pub const SETUP_SH: &str = concat!(r#"set -eu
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
# the sandbox's places, made before anything runs in it (SANDBOX_PATHS for the units): the servers'
# folder, SteamCMD's, and the link the game finds Steam's client by (made here: the server's part
# of setup runs in the sandbox, where the home folder is read-only)
mkdir -p "$HOME/loner-strike/servers" "$HOME/.steam/sdk32"
# (and this server's own folder: the only one its setup may write in, and the servers' folder
# above it is read-only there)
mkdir -p "$SRV"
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
"#,
    logs_sh!(),
    r#"step steamcmd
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
"#);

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
///   game that is root without capabilities could still change every file root owns.
/// - A server's own units take SANDBOX with only that server's folder writable (unit_sandbox): a
///   ReadWritePaths entry is resolved by systemd, and listing the server's folder is safe only because
///   no game can rename or replace it (its parent, the servers' folder, is read-only to every game).
///   The app's own work (gamelimits) and the log upkeep take SANDBOX as it is.
/// - Every program a server's unit runs is fenced in by the kernel too (lsjail, JAIL): a program of
///   the same user outside the sandbox (the app's SSH commands, the watchdog, the owner's login)
///   leads back out of it through /proc/<pid>/root, where none of the read-only lines apply.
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
InaccessiblePaths=$HOME/.ssh -/run/user -/run/dbus -/run/systemd/private -/run/systemd/userdb -/run/systemd/io.system.ManagedOOM -/run/snapd.socket -/run/snapd-snap.socket -/run/docker.sock -/run/containerd -/run/podman -/run/udev/control -/var/snap/lxd/common/lxd/unix.socket -/var/lib/lxd/unix.socket -/var/log/journal -/run/log
ReadOnlyPaths=$HOME
ReadWritePaths=$HOME/loner-strike/servers -$HOME/loner-strike/steamcmd -$HOME/loner-strike/steam";

/// A server's own units (the game, HLTV): SANDBOX, but only the server's own folder writable (not
/// SteamCMD's either, which the app's own setup runs: 2.0 review), so the game can't rename or replace its folder (or reach another server's): the path
/// its unit starts it in, and that systemd follows for these lines, is the app's (2.0 review: with
/// the whole servers' folder writable, a game could make its own folder a link for its next start,
/// and be started somewhere else). A server folder that's the owner's own link to another disk
/// stays writable (systemd follows the link they made). `$SRV` is filled in where the unit is written.
pub fn unit_sandbox() -> String {
    SANDBOX.lines().map(|l| if l.starts_with("ReadWritePaths=") { "ReadWritePaths=$SRV" } else { l }).collect::<Vec<_>>().join("\n")
}

/// In front of every program a server's unit runs (lsjail, Landlock): only the server's own folder
/// writable, nothing outside the sandbox reachable, not even through /proc/<pid>/root of a program
/// of the same user that runs outside it (2.0 review: the read-only home folder alone didn't stop
/// that); and readable only its own folder, the app's fixed Ham Sandwich and the system's own, so a
/// game can't read another server's passwords (--reads). `$SRV` and `$HOME` are filled in where the
/// unit is written.
const JAIL: &str = "/usr/local/bin/lsjail --rw $SRV --reads --ro $HOME/loner-strike/bin";

/// The game and HLTV: SteamCMD's folders and Steam's client readable too (the Steam library the
/// engine loads; Valve's files, no secret: an anonymous login), and the engine's libraries theirs (LD_LIBRARY_PATH, which the unit itself no longer sets: a library left in the
/// game's folder would run in every program the unit starts)
const GAME_JAIL: &str = "/usr/local/bin/lsjail --rw $SRV --reads --ro $HOME/loner-strike/steamcmd --ro $HOME/loner-strike/steam --ro $HOME/.steam/sdk32 --lib $SRV";

/// GAME_JAIL with the owner's own folders the server's game may read (Entry::extra_folders, from its
/// settings: never anything found in its folder)
fn game_jail(id: &str) -> String {
    let extra: String = crate::servers::get(id).map(|e| e.extra_folders).unwrap_or_default().iter().map(|p| format!(" --ro-owner {}", shell_quote(p))).collect();
    format!("{GAME_JAIL}{extra}")
}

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
            format!("ExecCondition={JAIL} /usr/local/bin/lsreunion $SRV {game} 3\nExecStartPre={JAIL} /usr/local/bin/lsreunion $SRV {game}\n"),
            format!("sudo tee /usr/local/bin/lsreunion >/dev/null <<'LSREUNION'\n{}LSREUNION\nsudo chmod 755 /usr/local/bin/lsreunion\n", crate::reunion::check_py()),
        )
    } else {
        (String::new(), String::new())
    };
    let unit = unit(id);
    let game_jail = game_jail(id);
    let list_line = if list.is_empty() { String::new() } else { format!("ExecStartPost=-{JAIL} /usr/local/bin/lsregister {} $SRV/{game}\n", shell_quote(list)) };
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
  # (a new file, made only if no name is there (set -C), then renamed over the old one: never
  # written through a link the game left in its place; the service runs as this user)
  t="$SRV/{game}/lsrcon.cfg.ls-new"
  rm -f -- "$t"
  (set -C; printf 'rcon_password "%s"\n' "$(tr -d '\r\n"' < "$PW")" > "$t")
  chmod 600 "$t"
  mv -fT -- "$t" "$SRV/{game}/lsrcon.cfg"
fi
# the ban lists are the server's own (never uploaded): empty ones to start with, so the
# game doesn't say it couldn't load them
umask 022
for f in banned.cfg listip.cfg; do [ -e "$SRV/{game}/$f" ] || : > "$SRV/{game}/$f"; done
@OUT
{sandbox_paths}
LIMITS={limits}
LIMITS_ROOT={limits_root}
{logs}{reunion_check}{link_check}sudo tee /etc/systemd/system/{unit}.service >/dev/null <<EOF
[Unit]
# {rev}
Description=Loner-Strike server {id}
After=network-online.target
Wants=network-online.target

[Service]
User=$(whoami)
WorkingDirectory=$SRV
# not while an update is going in, or one that didn't is being put back (UPDATE_MARK: the app
# sends the last good version again, then removes it). A condition: no restart every few seconds
# meanwhile (a systemd before 243 skips that line: the check before the start does it then)
ExecCondition=/bin/sh -c 'cd $SRV && {guard}'
ExecStartPre=/bin/sh -c 'cd $SRV && {guard}'
# every program the unit runs is fenced in (lsjail: only this server's folder writable, nothing
# outside the sandbox reachable); the engine's libraries for the game only
#
# the fixed Ham Sandwich (the official one corrupts memory at map changes, see ensure_ham):
# put back from the machine's copy before every start, whoever starts it (the app, lsctl, a
# restart after a crash), if anything replaced it ($$: systemd's own escape for a shell variable)
ExecStartPre=-{JAIL} /bin/sh -c 'f="$HOME/loner-strike/bin/hamsandwich_fixed_i386.so"; m="$SRV/{game}/addons/amxmodx/modules/hamsandwich_amxx_i386.so"; if [ -f "\$\$f" ] && [ -f "\$\$m" ] && ! cmp -s "\$\$f" "\$\$m"; then cp "\$\$f" "\$\$m.new" && mv -f "\$\$m.new" "\$\$m"; fi'
ExecStartPre=-{JAIL} /usr/local/bin/lscrashinfo start $SRV {game} {unit}
ExecStopPost=-{JAIL} /usr/local/bin/lscrashinfo stop $SRV {game} {unit}
{list_line}{reunion_line}ExecStart={game_jail} $SRV/hlds_linux {args}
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
{lsrcon}# a server that froze (still running, no longer answering) is ended, and systemd starts it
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
        sandbox = unit_sandbox(),
        sandbox_paths = SANDBOX_PATHS,
        guard = START_GUARD_SH,
        limits = shell_quote(SANDBOX),
        limits_root = shell_quote(ROOT_SANDBOX),
        logs = logs_sh!(),
        lsrcon = lsrcon_sh!(),
        link_check = link_check_sh(id, ""),
        rev = SERVICE_REV,
        ham_sha = HAM_LINUX_SHA
    )
}

/// Before a unit that runs a server's programs is written (the game's, HLTV's, voice's, shared
/// control's): Loner-Strike's folders as the fence takes them (lsjail --check: the server's folder,
/// the servers' folder, and `extra`, shell words). One an owner moved with a link the fence won't
/// follow stops the script (exit 4) with lsjail's own line, so the unit there stays as it was and
/// the app says which link (moved_refusal) (2.0 review R-014). Needs lsjail on the machine (lsjail_sh!).
pub fn link_check_sh(id: &str, extra: &str) -> String {
    format!("# the server's folders as its fence takes them (an owner's link it won't follow: the unit stays as it was)\n/usr/local/bin/lsjail --check \"$HOME/{}\" \"$HOME/loner-strike/servers\"{extra} 2>&1 || exit 4\n", server_dir(id))
}

/// The fence's refusal of a folder an owner moved with a link (lsjail's own line, from a unit's
/// script or a command: `lsjail: <path> leads to <real>, which isn't where it should be
/// [moved:<why>]`), said plainly with what to do and, in `then`, what's next and what stayed (2.0
/// review R-014). Only the kind of refusal and the two paths come from the machine; the words are
/// the app's. None for anything else.
pub fn moved_refusal(said: &str, then: String) -> Option<String> {
    let line = said.lines().map(str::trim).find(|l| l.starts_with("lsjail: ") && l.contains(" leads to ") && l.contains("[moved:"))?;
    let (path, rest) = line.strip_prefix("lsjail: ")?.split_once(" leads to ")?;
    let (real, rest) = rest.split_once(", which isn't where it should be [moved:")?;
    let why = match rest.trim_end_matches(']') {
        "home" => crate::i18n::Msg::new("servers.movedHome", "that's the home folder, a folder above it, or a folder inside it on the same disk"),
        "system" => crate::i18n::Msg::new("servers.movedSystem", "that's a system folder"),
        "account" => crate::i18n::Msg::new("servers.movedAccount", "that's another account's home folder, or a folder that holds one"),
        "open" => crate::i18n::Msg::new("servers.movedOpen", "another account can change a folder above it"),
        "theirs" => crate::i18n::Msg::new("servers.movedTheirs", "that folder, or the link, isn't owned by the account Loner-Strike signs in as"),
        "shared" => crate::i18n::Msg::new("servers.movedShared", "that's also another server's folder or one of Loner-Strike's own (or holds one)"),
        _ => crate::i18n::Msg::new("servers.movedGone", "that folder isn't there"),
    }
    .en();
    Some(
        crate::i18n::Msg::new("remote.movedFolderRefused", "On the server's machine, {{path}} is a link to {{real}}, which the game's fence won't follow: {{why}}. Move that folder to one of your own outside the home folder (like /srv/cs) or on a disk of its own and link it again, {{then}}")
            .arg("path", path)
            .arg("real", real)
            .arg("why", &why)
            .arg("then", then)
            .en(),
    )
}

/// What a side service's script ends with when the check stopped it (moved_refusal's `then`)
pub fn moved_then_again() -> String {
    crate::i18n::Msg::new("remote.movedThenAgain", "then try again. Its service on the machine wasn't changed.").en()
}

/// The line lsrcon_sh!'s program has: one without it (1.1's, or an earlier 2.0's) is replaced
pub const LSRCON_REV: &str = "# lsrcon rev 2";

/// lsrcon on its own (the rest of a server's service untouched): put on a machine whose lsrcon
/// isn't this version's, then checked. Fails (not 0) when it couldn't be.
pub fn helpers_sh() -> String {
    format!(
        "set -eu\n[ \"$(id -u)\" = 0 ] && ! command -v sudo >/dev/null && sudo() {{ [ \"$1\" = -n ] && shift; \"$@\"; }}\nif ! grep -qxF '{LSRCON_REV}' /usr/local/bin/lsrcon 2>/dev/null; then\n{}fi\ngrep -qxF '{LSRCON_REV}' /usr/local/bin/lsrcon\n",
        lsrcon_sh!()
    )
}

/// Makes sure a machine's lsrcon takes commands as this version sends them (helpers_sh), once a run
/// of the app per machine: 2.0 sends a command on lsrcon's input, which 1.1's took as the command
/// "-" (2.0 review R-013). One that couldn't be put there is tried again after a minute; meanwhile
/// Err, which the caller says.
pub fn ensure_lsrcon(r: &RemoteInfo) -> Result<(), String> {
    use std::collections::{HashMap, HashSet};
    use std::time::{Duration, Instant};
    static DONE: Mutex<Option<HashSet<String>>> = Mutex::new(None);
    static TRIED: Mutex<Option<HashMap<String, (Instant, String)>>> = Mutex::new(None);
    let key = format!("{}@{}:{}", r.user, r.host, r.ssh_port);
    if DONE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).contains(&key) {
        return Ok(());
    }
    if let Some((at, why)) = TRIED.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).get(&key) {
        if at.elapsed() < Duration::from_secs(60) {
            return Err(why.clone());
        }
    }
    // (on the quick checks' connection: never behind an upload; a current one is only looked at)
    match exec_quick_input(r, "bash -s", helpers_sh().as_bytes(), 30) {
        Ok((0, _)) => {
            DONE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(key);
            Ok(())
        }
        done => {
            let why = match done {
                Err(e) => e,
                Ok((_, out)) => {
                    let last: String = out.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("").chars().take(160).collect();
                    problem(&out).unwrap_or_else(|| crate::i18n::Msg::new("remote.lsrconNotUpdated", "Couldn't update Loner-Strike's console helper on the machine ({{reason}}), so the server's console can't take commands from here yet.").arg("reason", &last).en())
                }
            };
            TRIED.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(key, (Instant::now(), why.clone()));
            Err(why)
        }
    }
}

/// A line in the game's unit naming how it's written: a unit without it is written again
/// before the server's next start (raise it whenever service_sh's unit changes)
pub const SERVICE_REV: &str = "loner-strike unit 16";

/// Whether the server's HLTV unit on the machine is the one this version writes (true when it
/// has none).
pub fn hltv_current(r: &RemoteInfo, id: &str) -> Result<bool, String> {
    let f = format!("/etc/systemd/system/{}.service", hltv_unit(id));
    let (code, _) = exec_quick(r, &format!("[ ! -e {f} ] || grep -qxF '# {SERVICE_REV}' {f}"))?;
    Ok(code == 0)
}

/// Whether a server's service runs as the account the app signs in as (as the app writes it), asked
/// outside the sandbox (systemd can't be asked from inside it: 2.0 review R-046). Not one changed by
/// hand to run as another user, nor one not written yet, nor a machine that couldn't be asked. A yes
/// is kept for the run.
pub fn runs_as_signed_in(r: &RemoteInfo, id: &str) -> bool {
    use std::collections::HashSet;
    static YES: Mutex<Option<HashSet<String>>> = Mutex::new(None);
    let key = format!("{}@{}:{}/{id}", r.user, r.host, r.ssh_port);
    if YES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).contains(&key) {
        return true;
    }
    let yes = exec_quick(r, &format!("[ \"$(systemctl show -p User --value {} 2>/dev/null)\" = \"$(id -un)\" ]", unit(id))).is_ok_and(|(c, _)| c == 0);
    if yes {
        YES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(key);
    }
    yes
}

/// Whether the server's unit on the machine is the one this version writes. (Not reachable,
/// or no unit: says so, and the start that asked finds out the rest.)
pub fn service_current(r: &RemoteInfo, id: &str) -> Result<bool, String> {
    let (code, _) = exec_quick(r, &format!("grep -qxF '# {SERVICE_REV}' /etc/systemd/system/{}.service", unit(id)))?;
    Ok(code == 0)
}

/// Whether the server's service is up, or on its way up or down: a game that crashes as it starts
/// keeps its service "activating" (restarted every few seconds) while it never counts as running.
pub fn service_busy(r: &RemoteInfo, id: &str) -> Result<bool, String> {
    let (_, out) = exec_quick(r, &format!("systemctl is-active {}", unit(id)))?;
    Ok(busy_word(&out))
}

/// systemctl is-active's word for a service that isn't at rest (not inactive, failed or unknown)
fn busy_word(out: &str) -> bool {
    matches!(out.lines().next().unwrap_or("").trim(), "active" | "activating" | "deactivating" | "reloading" | "refreshing")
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
    // (never through a link the game left: plain_read_sh. The last 64 KB, then its last 200 lines,
    // a line cut at the start left out)
    const TAIL: u64 = 64 << 10;
    exec_quick(r, &format!("cd \"$HOME\" && {}", plain_read_sh(&format!("{}/{game}/qconsole.log", server_dir(id)), TAIL)))
        .map(|(_, o)| last_lines(&o, 200, o.len() as u64 >= TAIL))
        .unwrap_or_default()
}

/// The last `n` lines of a file's end, the first one left out when the end was cut there
fn last_lines(text: &str, n: usize, cut: bool) -> Vec<String> {
    let lines: Vec<&str> = text.lines().skip(usize::from(cut)).collect();
    lines[lines.len().saturating_sub(n)..].iter().map(|l| l.to_string()).collect()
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
        // its folder, then what only its owner can remove of it (the folder itself, not through a link).
        // (A server's folder that's the owner's link: the link goes, what it leads to stays. Through
        // ~/loner-strike or its servers folder moved with a link the fence follows (link_rule), the
        // fenced part removes it there; one it won't follow says why.)
        let fenced = exec_in(r, &format!("rm -rf \"$HOME/{dir}\""));
        (code, out) = exec(r, &format!("cd \"$HOME\" && if [ ! -L loner-strike ] && [ ! -L loner-strike/servers ]; then rm -rf {dir}; fi; [ ! -e {dir} ] && [ ! -L {dir} ]"))?;
        if code != 0 {
            if let Ok((_, said)) = fenced {
                if let Some(l) = said.lines().map(str::trim).find(|l| l.starts_with("lsjail: ")) {
                    out = l.to_string();
                }
            }
        }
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
    let game_jail = game_jail(id);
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
{lsjail}{link_check}sudo tee /etc/systemd/system/{u}.service >/dev/null <<EOF
[Unit]
# {rev}
Description=Loner-Strike HLTV {id}
After={main}.service
BindsTo={main}.service

[Service]
User=$(whoami)
WorkingDirectory=$SRV
ExecStartPre=/bin/sleep 5
ExecStart={game_jail} $SRV/hltv -port {port} +exec loner-strike-hltv.cfg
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
        sandbox = unit_sandbox(),
        sandbox_paths = SANDBOX_PATHS,
        lsjail = lsjail_sh!(),
        // (turned off, the unit written stays off: nothing to keep it from)
        link_check = if on { link_check_sh(id, "") } else { String::new() },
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

/// Files of a server's folder (`rels` from `dir` in it), each None when it isn't there. Read in
/// that server's fence with reading held to it (SEC-H1), and a file that is, or is reached through,
/// a link leading out of the server's folder is taken as not there: never read.
pub fn cat_files(r: &RemoteInfo, dir: &str, rels: &[&str]) -> Result<Vec<Option<Vec<u8>>>, String> {
    let l = crate::gamelimits::of(r)?;
    let (code, out) = exec_quick_for(r, &cat_files_cmd(l.as_ref(), dir, rels)?, 15)?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("remote.couldntReadTheServersFiles", "Couldn't read the server's files ({{details}}).").arg("details", &out.trim()).en());
    }
    Ok(split_cat(&out, rels.len()))
}

/// cat_files' command, as it goes to the machine
fn cat_files_cmd(l: Option<&crate::gamelimits::Limits>, dir: &str, rels: &[&str]) -> Result<String, String> {
    let within = servers_folder(dir).ok_or_else(|| not_read_outside(dir))?;
    if l.is_none() {
        return Ok(nofollow_cat_sh(&within, dir, rels));
    }
    Ok(crate::gamelimits::command_fenced(l, &crate::gamelimits::Fence::Reads(within.clone()), &cat_files_sh(&within, dir, rels)))
}

/// cat_files' script: each file where it really is (every link on the way followed), read only
/// when that's in the server's folder `within`
fn cat_files_sh(within: &str, dir: &str, rels: &[&str]) -> String {
    let names = rels.iter().map(|f| shell_quote(f)).collect::<Vec<_>>().join(" ");
    format!(
        "W=$(realpath -e -- {w} 2>/dev/null) && cd {d} 2>/dev/null || exit 0; for f in {names}; do printf {m}; q=$(realpath -e -- \"$f\" 2>/dev/null) || q=; case \"$q\" in \"$W\"/*) ;; *) q= ;; esac; if [ -n \"$q\" ] && [ -f \"$q\" ]; then printf Y; cat -- \"$q\"; else printf N; fi; done",
        w = shell_quote(within),
        d = shell_quote(dir),
        m = shell_quote(&CAT_MARK.replace('\n', "\\n"))
    )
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
    // (what's moved aside is read as plain_read_sh reads, never through a link the game made of it)
    let read = plain_read_sh(&format!("{dir}/{rel}.taking"), 0);
    let cmd = format!("cd {d} 2>/dev/null || exit 0; [ -e {t} ] || [ -L {t} ] || mv {f} {t} 2>/dev/null || exit 0; cd \"$HOME\" && {read} && cd {d} && rm -f {t}", d = shell_quote(dir));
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
    let (_, out) = exec_quick_reading(r, &rel, &format!("cd \"$HOME\" && if [ -f {q} ]; then sha256sum {q} | cut -c1-64; else echo none; fi"), 15)?;
    match out.trim() {
        HAM_LINUX_SHA | "none" => return Ok(false),
        _ => {}
    }
    let new = format!("{rel}.new");
    write_in(r, &new, HAM_LINUX)?;
    // (fenced to this server's folder: a link the game left there leads nowhere else)
    let l = crate::gamelimits::of(r)?;
    let (code, out) = exec_quick_for(r, &crate::gamelimits::command_fenced(l.as_ref(), &crate::gamelimits::Fence::server(id), &format!("cd \"$HOME\" && mv -fT -- {} {q}", shell_quote(&new))), 15)?;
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

/// The server's part of setup up to its foundation (SteamCMD and Valve's server): the only part
/// that writes SteamCMD's folders (gamelimits::Fence::Setup); the rest is setup_foundation_sh
pub fn setup_steam_sh(id: &str, game: &str) -> String {
    let t = SETUP_SH.split_once("\nstep steamcmd\n").map(|(_, t)| t).unwrap_or_default();
    let t = t.split("\nstep foundation\n").next().unwrap_or_default();
    server_stage(id, game, &format!("step steamcmd\n{t}\n"))
}

/// One stage of the server's part on its own (Reunion's), `extra` set for it
pub fn setup_server_stage(id: &str, game: &str, name: &str, extra: &str) -> Option<String> {
    let body = SETUP_SH.split_once("\nstep steamcmd\n")?.1.split(&format!("\nstep {name}\n")).nth(1)?.split("\nstep ").next()?;
    Some(server_stage(id, game, &format!("{extra}\n{body}\n")))
}

/// The server's part of setup from its foundation on (Metamod-P, AMX Mod X, ReGameDLL, ReHLDS, ReAPI,
/// then Reunion as the server has it), with `pins` (FOUNDATION_ENV's names) in place of this
/// version's: a failed bot brain update put back (setup_api::send_back_owed), run like the server's
/// part of any setup, in the game's sandbox (script_in). The pins are the app's own.
pub fn setup_foundation_sh(id: &str, game: &str, pins: &[(&str, &str)]) -> String {
    let body = SETUP_SH.split_once("\nstep foundation\n").map(|(_, t)| t).unwrap_or_default();
    let again: String = pins.iter().filter(|(k, _)| FOUNDATION_ENV.iter().any(|(n, _)| n == k)).map(|(k, v)| format!(" {k}={}", shell_quote(v))).collect();
    let again = if again.is_empty() { String::new() } else { format!("export{again}\n") };
    server_stage(id, game, &format!("{again}step foundation\n{body}"))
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
# (the kernel asked directly; a machine without the fence program yet: its list of security modules)
LSV=$(/usr/local/bin/lsjail --abi 2>/dev/null) || LSV=$(tr ',' '\n' < /sys/kernel/security/lsm 2>/dev/null | grep -cx landlock)
echo "landlock=$LSV"
# the side services' fence as their units have it (FENCE_PROBE_SH): unfenced only for a reason it knows
for f in /etc/systemd/system/lonerstrike-{id}-control.service /etc/systemd/system/lonerstrike-{id}-control-roles.service /etc/systemd/system/lonerstrike-{id}-voice.service; do
  [ -f "$f" ] || continue
  n=$(basename "$f" .service)
  if ! grep -q '^ExecStart=/usr/local/bin/lsjail ' "$f"; then echo "side_unfenced=$n:old"
  elif grep -qx 'SystemCallErrorNumber=ENOSYS' "$f"; then
    # (written without the fence, but this machine could have it now: a newer kernel or systemd)
    if [ "${{LSV:-0}}" != 0 ] && systemd-analyze syscall-filter 2>/dev/null | grep -qw landlock_create_ruleset; then echo "side_unfenced=$n:stale"; else echo "side_unfenced=$n:filter"; fi
  else echo "side_fenced=$n"; fi
done
# the running game's own sandbox: started before its service was last written is the one it had then
# (systemd's start time and the unit file's, never anything the game can change)
pid=$(systemctl show -p MainPID --value {unit} 2>/dev/null || echo 0)
if [ "${{pid:-0}}" != 0 ]; then
  echo "game_nnp=$(awk '$1=="NoNewPrivs:"{{print $2}}' /proc/$pid/status 2>/dev/null)"
  # (in UTC: a zone's short name is read as another's by date; and a unit written but not loaded yet
  # is the old one whenever the game started)
  t=$(TZ=UTC date -d "$(TZ=UTC systemctl show -p ExecMainStartTimestamp --value {unit} 2>/dev/null)" +%s 2>/dev/null || echo 0)
  u=$(stat -c %Y /etc/systemd/system/{unit}.service 2>/dev/null || echo 0)
  # (and the fence program: one started before it changed runs with the old one)
  j=$(stat -c %Y /usr/local/bin/lsjail 2>/dev/null || echo 0); [ "$j" -le "$u" ] || u=$j
  r=$(systemctl show -p NeedDaemonReload --value {unit} 2>/dev/null)
  if [ "${{t:-0}}" -ge "${{u:-0}}" ] && [ "$r" != yes ]; then echo "game_sandbox=current"; else echo "game_sandbox=old"; fi
else
  echo "game_sandbox=stopped"
fi
# its HLTV, voice and shared control the same way: one still running in the setup it started with,
# and one its fence keeps from starting (lsjail's own words from its journal)
for n in {unit}-hltv {unit}-voice {unit}-control {unit}-control-roles; do
  f=/etc/systemd/system/$n.service
  [ -f "$f" ] || continue
  if systemctl is-active --quiet "$n"; then
    t=$(TZ=UTC date -d "$(TZ=UTC systemctl show -p ExecMainStartTimestamp --value "$n" 2>/dev/null)" +%s 2>/dev/null || echo 0)
    u=$(stat -c %Y "$f" 2>/dev/null || echo 0)
    j=$(stat -c %Y /usr/local/bin/lsjail 2>/dev/null || echo 0); [ "$j" -le "$u" ] || u=$j
    r=$(systemctl show -p NeedDaemonReload --value "$n" 2>/dev/null)
    if [ "${{t:-0}}" -lt "${{u:-0}}" ] || [ "$r" = yes ]; then echo "svc_old=$n"; fi
  fi
  # (its fence refused it: its last run failed, or systemd is starting it again after one. Only the
  # side services, whose words are the app's; never the text itself, only what kind of refusal)
  case "$n" in *-hltv) continue ;; esac
  st=$(systemctl show -p ActiveState --value "$n" 2>/dev/null); sub=$(systemctl show -p SubState --value "$n" 2>/dev/null)
  if [ "$st" = failed ] || [ "$sub" = auto-restart ]; then
    inv=$(systemctl show -p InvocationID --value "$n" 2>/dev/null)
    w=$(sudo -n journalctl -u "$n" ${{inv:+_SYSTEMD_INVOCATION_ID=$inv}} -n 30 --no-pager -o cat 2>/dev/null | grep '^lsjail: ' | grep -v 'left out\|running without\|fenced without' | tail -n 1)
    case "$w" in
      "") ;;
      *"leads to"*"[moved:"*) echo "side_error=$n|moved" ;;
      *"leads to"*) echo "side_error=$n|link" ;;
      *"home folder"*) echo "side_error=$n|home" ;;
      *) echo "side_error=$n|other" ;;
    esac
  fi
done
# the game itself kept from starting by its fence (2.0 review R-014: a folder the owner moved with a
# link the fence won't follow): the kind of refusal only, from its last run
st=$(systemctl show -p ActiveState --value {unit} 2>/dev/null); sub=$(systemctl show -p SubState --value {unit} 2>/dev/null)
if [ "$st" = failed ] || [ "$sub" = auto-restart ]; then
  inv=$(systemctl show -p InvocationID --value {unit} 2>/dev/null)
  w=$(sudo -n journalctl -u {unit} ${{inv:+_SYSTEMD_INVOCATION_ID=$inv}} -n 30 --no-pager -o cat 2>/dev/null | grep '^lsjail: ' | grep -v 'left out\|running without\|fenced without' | tail -n 1)
  case "$w" in
    "") ;;
    *"leads to"*"[moved:"*) echo "game_error=moved" ;;
    *"leads to"*) echo "game_error=link" ;;
    *"home folder"*) echo "game_error=home" ;;
    *) echo "game_error=other" ;;
  esac
fi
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

/// Tests: a machine stood in for on this thread (`stand_in::machine`), so code that reads and
/// writes a Linux server's files can be checked without one. It records which writer each write
/// went through (write_in, fenced; write_file, never in a server's folder).
#[cfg(test)]
pub(crate) mod stand_in {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    #[derive(Default)]
    pub struct Machine {
        /// path (from the home folder) -> content
        pub files: BTreeMap<String, Vec<u8>>,
        /// (writer, path), in order
        pub writes: Vec<(&'static str, String)>,
    }

    thread_local! {
        static MACHINE: RefCell<Option<Machine>> = const { RefCell::new(None) };
    }

    /// Stands in for every machine on this thread until the guard goes
    pub fn machine(files: &[(&str, &[u8])]) -> Guard {
        MACHINE.with(|m| *m.borrow_mut() = Some(Machine { files: files.iter().map(|(p, b)| (p.to_string(), b.to_vec())).collect(), writes: vec![] }));
        Guard
    }

    pub struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            MACHINE.with(|m| *m.borrow_mut() = None);
        }
    }

    pub fn with<T>(f: impl FnOnce(&Machine) -> T) -> T {
        MACHINE.with(|m| f(m.borrow().as_ref().expect("a machine stood in for")))
    }

    thread_local! {
        static SENT: RefCell<Option<(Option<crate::gamelimits::Limits>, Vec<String>)>> = const { RefCell::new(None) };
    }

    /// Every command for a machine on this thread is kept, never sent (each answered with nothing,
    /// exit 0), with `limits` as the machine's (gamelimits::of), until the guard goes: what the app
    /// would ask a machine
    pub fn commands(limits: Option<crate::gamelimits::Limits>) -> Sent {
        SENT.with(|s| *s.borrow_mut() = Some((limits, vec![])));
        Sent
    }

    pub struct Sent;
    impl Sent {
        pub fn all(&self) -> Vec<String> {
            SENT.with(|s| s.borrow().as_ref().map(|s| s.1.clone()).unwrap_or_default())
        }
    }
    impl Drop for Sent {
        fn drop(&mut self) {
            SENT.with(|s| *s.borrow_mut() = None);
        }
    }

    pub(super) fn ran(cmd: &str) -> Option<Result<(i32, String), String>> {
        SENT.with(|s| s.borrow_mut().as_mut().map(|s| s.1.push(cmd.to_string())).map(|_| Ok((0, String::new()))))
    }

    /// The machine's limits while commands() keeps them (Some(...)): gamelimits::of
    pub fn limits() -> Option<Option<crate::gamelimits::Limits>> {
        SENT.with(|s| s.borrow().as_ref().map(|s| s.0.clone()))
    }

    pub(super) fn read(path: &str) -> Option<Result<Option<Vec<u8>>, String>> {
        MACHINE.with(|m| m.borrow().as_ref().map(|m| Ok(m.files.get(path).cloned())))
    }

    pub(super) fn write(how: &'static str, path: &str, data: &[u8]) -> Option<Result<(), String>> {
        MACHINE.with(|m| {
            let mut m = m.borrow_mut();
            let m = m.as_mut()?;
            m.writes.push((how, path.to_string()));
            m.files.insert(path.to_string(), data.to_vec());
            Some(Ok(()))
        })
    }
}

#[cfg(test)]
mod tests {

    /// The machine's lsrcon (in service_sh): one packet a command once it has the game's challenge,
    /// kept between runs; a challenge the game turns away is asked for again once and the command
    /// sent again; no answer to a kept one is never a second send. Runs the script with Python
    /// against a stand-in game on a local port (skipped where there's no Python 3). The password
    /// file's fence (only a plain file in the server's own folder, checked through /proc: a Linux
    /// machine's) is linuxsafe's and is proven on a real machine; here it's swapped for a plain
    /// open so the protocol runs anywhere. Commands go in on the input ("-"), as the app sends them.
    #[test]
    fn lsrcon_keeps_the_challenge() {
        let py = ["python3", "python"].into_iter().find(|p| {
            crate::sys::host_command(p).arg("-c").arg("import sys; sys.exit(0 if sys.version_info[0] == 3 else 1)").output().is_ok_and(|o| o.status.success())
        });
        let Some(py) = py else {
            eprintln!("no Python 3 here: lsrcon_keeps_the_challenge skipped");
            return;
        };
        let sh = service_sh_for("x", "cstrike", &["-game".to_string()], "", false);
        let from = sh.find("<<'LSRCON'\n").unwrap() + "<<'LSRCON'\n".len();
        let script = &sh[from..from + sh[from..].find("\nLSRCON\n").unwrap()];
        let (rule, fence, after) = (script.find("# (link_rule)").unwrap(), script.find("# (the password file only as a plain file").unwrap(), script.find("# the command: \"-\" reads it").unwrap());
        assert!(rule < fence && fence < after && script[fence..after].contains("O_NOFOLLOW") && script[fence..after].contains("where(") && script.contains("import os, pwd, socket, stat, sys\n"));
        // (the same program helpers_sh puts on a machine on its own)
        assert!(helpers_sh().contains(&script[..after]) && script.contains(&format!("\n{LSRCON_REV}\n")));
        let script = format!(
            "{}port, pw = int(sys.argv[1]), open(sys.argv[2], encoding=\"latin-1\").readline(200).strip()\n{}",
            &script[..rule].replace("import os, pwd, socket, stat, sys\n", "import os, socket, sys\n"),
            &script[after..]
        );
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
            use std::io::Write;
            let mut c = crate::sys::host_command(py)
                .arg("-IS")
                .arg(dir.join("lsrcon"))
                .arg(port.to_string())
                .arg(dir.join("pw"))
                .arg("-")
                .env("HOME", &dir)
                .env("USERPROFILE", &dir)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            c.stdin.take().unwrap().write_all(format!("{cmd}\n").as_bytes()).unwrap();
            let o = c.wait_with_output().unwrap();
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
    fn a_service_that_keeps_restarting_counts_as_busy() {
        // (2.0 bench proof: a 1.1 server crashing as it starts was "activating" between tries, the
        // app saw it stopped, and its update gave up on "Stop the server first")
        for w in ["active", "activating\n", "deactivating", "reloading"] {
            assert!(busy_word(w), "{w}");
        }
        for w in ["inactive", "failed\n", "unknown", ""] {
            assert!(!busy_word(w), "{w}");
        }
    }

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
        assert!(svc.contains(&format!("ExecStartPost=-{JAIL} /usr/local/bin/lsregister 'play.example.com:27016' $SRV/cstrike\nExecStart=")), "{svc}");
        assert!(svc.contains("sudo tee /usr/local/bin/lsregister") && svc.contains("[\"ls_list\", \"1\"]") && svc.contains("os.fork()") && svc.contains("(\"User-Agent\", \"LonerStrike-lsregister/1\")"), "named, or Cloudflare refuses it");
        assert!(!service_sh("x", "cstrike", &["-game".into(), "cstrike".into()], "").contains("/usr/local/bin/lsregister '"), "no address: no line");
        assert!(svc.contains("ExecStart=/usr/local/bin/lswatchdog 27016 lonerstrike-x") && svc.contains("print(f\"{unit} hasn't"));
        assert!(svc.contains(&format!("ExecStart={GAME_JAIL} $SRV/hlds_linux '-game' 'cstrike' '-port' '27016'")) && svc.contains("lsctl") && svc.contains("b\"\\xff\\xff\\xff\\xff\""));
        // the sandbox in the game's own unit (before the watchdog's), not the watchdog's
        let game = &svc[svc.find("Description=Loner-Strike server x\n").unwrap()..svc.find("lsctl:").unwrap()];
        assert!(game.contains("NoNewPrivileges=yes") && game.contains("InaccessiblePaths=$HOME/.ssh") && svc.contains("mkdir -p \"$HOME/.ssh\"") && !game.contains("ProtectSystem"));
        // (2.0) the home folder read-only but for the servers', no local sockets, and signed in as
        // root the system read-only (the same lines in every unit with the game's limits)
        // (2.0 review) of the servers' folder only its own writable (unit_sandbox)
        assert!(game.contains("ReadOnlyPaths=$HOME\nReadWritePaths=$SRV\n") && !game.lines().any(|l| l.starts_with("ReadWritePaths") && l.contains("steamcmd")) && !game.contains("--rw $HOME/loner-strike/steamcmd") && game.contains("RestrictAddressFamilies=AF_INET AF_INET6 AF_NETLINK") && game.contains(&format!("{}\n$LS_ROOT_LIMITS\n", unit_sandbox())));
        assert_eq!(unit_sandbox().lines().count(), SANDBOX.lines().count());
        assert!(SANDBOX.contains("ReadWritePaths=$HOME/loner-strike/servers ") && !unit_sandbox().contains("loner-strike/servers"));
        assert!(SANDBOX_PATHS.ends_with(ROOT_SANDBOX_SH) && ROOT_SANDBOX_SH.ends_with(&format!("LS_ROOT_LIMITS='{ROOT_SANDBOX}'")) && svc.contains(SANDBOX_PATHS));
        let hltv = hltv_sh("x", "cfg", "admin", 27020, true);
        assert!(hltv.contains(&format!("{}\n$LS_ROOT_LIMITS\n", unit_sandbox())) && hltv.contains(SANDBOX_PATHS));
        // the server's own folder is a ReadWritePaths (systemd resolves it when the unit starts),
        // but no game can rename or replace it: the servers' folder above it is writable to none
        let hltv_unit = &hltv[hltv.find("sudo tee /etc/systemd/system/lonerstrike-x-hltv.service").unwrap()..];
        assert!(!game.contains("ReadWritePaths=$HOME/loner-strike/servers") && !hltv_unit.contains("ReadWritePaths=$HOME/loner-strike/servers"));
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
        assert!(m.contains("\"$ROOT_LIMITS\" \"${LS_MOVED:+ReadWritePaths=$LS_MOVED}\" | sudo tee /etc/systemd/system/lonerstrike-logs.service") && setup_env("x", "cstrike").contains("LIMITS_ROOT='ProtectSystem=strict'"));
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
        if !crate::sys::host_command(py).arg("--version").output().is_ok_and(|o| o.status.success()) {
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
        let out = crate::sys::host_command(py).arg(&t).arg(&file).output().unwrap();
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
        let (check, start) = (unit.find(&format!("ExecStartPre={JAIL} /usr/local/bin/lsreunion $SRV cstrike\n")).unwrap(), unit.find("ExecStart=/usr/local/bin/lsjail").unwrap());
        assert!(check < start);
        // refused: left stopped, not started again every 5 seconds
        assert!(unit.contains(&format!("ExecCondition={JAIL} /usr/local/bin/lsreunion $SRV cstrike 3\n")) && unit.contains("\nRestart=always\n"));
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
            let o = crate::sys::host_command("bash").arg("-n").arg("-c").arg(sh).output().unwrap();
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
                        unit = (unit || l.contains("<<")) && !matches!(l, "EOF" | "LSRCON" | "LSWATCH" | "LSCRASH" | "LSREG" | "LSREUNION" | "LSCFG" | "LSJAIL" | "LSLOGS");
                        let writes = [" > \"$SRV", "> \"$p\"", "chmod", "install -d", "rm -f"].iter().any(|w| l.contains(w)) && (l.contains("$SRV") || l.contains("loner-strike/servers"));
                        assert!(inside || unit || !writes, "{l}");
                        assert!(!inside || !l.contains("sudo"), "{l}");
                    }
                }
            }
            assert!(parts == 1 && !inside);
        }
    }

    /// A server's unit doesn't start it while an update is going in or being put back (the app's
    /// fixed mark, no text from the server's folder), and runs every program fenced in (lsjail),
    /// the engine's libraries for the game alone; HLTV's the same; and the log upkeep too, written
    /// with every service (so an older machine's gets it at its next sync)
    #[test]
    fn a_servers_unit_waits_for_its_update_and_fences_every_program() {
        assert!(!START_GUARD_SH.contains(['$', '%', '\'', '`', '"']) && START_GUARD_SH.contains(UPDATE_MARK) && SERVICE_REV == "loner-strike unit 16");
        for own in [false, true] {
            let svc = service_sh_for("x", "cstrike", &["-game".to_string(), "cstrike".to_string()], "play.example.com:27016", own);
            let from = svc.find("sudo tee /etc/systemd/system/lonerstrike-x.service").unwrap();
            let unit = &svc[from..from + svc[from..].find("\nEOF\n").unwrap()];
            let guard = format!("ExecCondition=/bin/sh -c 'cd $SRV && {START_GUARD_SH}'\nExecStartPre=/bin/sh -c 'cd $SRV && {START_GUARD_SH}'\n");
            assert!(unit.contains(&guard), "{unit}");
            let first_program = unit.lines().position(|l| l.contains("lsjail")).unwrap();
            assert!(unit.lines().position(|l| l.starts_with("ExecStartPre=/bin/sh -c 'cd $SRV && [ ! -e")).unwrap() < first_program);
            for l in unit.lines().filter(|l| l.starts_with("Exec")) {
                let (_, cmd) = l.split_once('=').unwrap();
                let cmd = cmd.trim_start_matches('-');
                assert!(cmd.starts_with("/usr/local/bin/lsjail --rw $SRV ") || cmd == format!("/bin/sh -c 'cd $SRV && {START_GUARD_SH}'"), "{l}");
                assert_eq!(cmd.contains("--lib"), l.starts_with("ExecStart="), "{l}");
            }
            assert!(!unit.contains("LD_LIBRARY_PATH") && !unit.contains(".ls-update/") && !unit.contains("tar "));
            // installed before the unit that runs it, from the app's own text (no expansion)
            let jail = svc.find("sudo tee /usr/local/bin/lsjail.new >/dev/null <<'LSJAIL'\n#!/usr/bin/python3 -IS\n").unwrap();
            assert!(jail < from && svc[jail..].contains("\nLSJAIL\nsudo chmod 755 /usr/local/bin/lsjail.new\n") && svc[jail..].contains("if cmp -s /usr/local/bin/lsjail.new /usr/local/bin/lsjail; then sudo rm -f /usr/local/bin/lsjail.new; else sudo mv -f /usr/local/bin/lsjail.new /usr/local/bin/lsjail; fi\n"));
            // the log upkeep's unit as setup writes it, fenced too
            // (2.0 review R-014: no fence around the log upkeep's script, which writes nothing itself;
            // each server's part runs in its own fence, a moved server's folder too)
            let logs = "ExecStart=/usr/local/sbin/lonerstrike-logs\\n";
            assert!(svc.contains(logs) && SETUP_SH.contains(logs) && svc.contains("# loner-strike logs unit 4") && svc.find(logs).unwrap() < from);
            assert!(svc.contains("  /usr/local/bin/lsjail --rw \"\\${d%/}\" /bin/sh -c '") && !svc.contains("[ -L \"\\${d%/}\" ] && continue"));
            assert!(svc.contains(&format!("LIMITS={}\nLIMITS_ROOT={}\n", shell_quote(SANDBOX), shell_quote(ROOT_SANDBOX))));
        }
        let hltv = hltv_sh("x", "cfg", "admin", 27020, true);
        let at = hltv.find("sudo tee /etc/systemd/system/lonerstrike-x-hltv.service").unwrap();
        assert!(hltv.contains(&format!("ExecStart={GAME_JAIL} $SRV/hltv -port 27020")) && !hltv[at..].contains("LD_LIBRARY_PATH") && hltv.find("<<'LSJAIL'").unwrap() < at);
        assert!(SETUP_SH.find("<<'LSJAIL'").unwrap() < SETUP_SH.find("lonerstrike-logs.service").unwrap());
        // the mark: fixed names in the server's folder, nothing else
        assert_eq!(update_hold_sh("x"), "cd \"$HOME\"/'loner-strike/servers/x' && rm -f -- .ls-update-pending 2>/dev/null; mkdir -p -- .ls-update-pending");
        let fin = update_final_sh("x");
        assert!(fin.starts_with("cd \"$HOME\"/'loner-strike/servers/x' && if [ -x /usr/local/bin/lsjail ]; then /usr/local/bin/lsjail --rw \"$PWD\" /bin/sh -c "), "{fin}");
        assert!(fin.contains("O_NOFOLLOW") && fin.contains("O_PATH") && !fin.contains("chmod -R") && !fin.contains("[ -L") && fin.contains("rm -rf -- .ls-update-pending .ls-update .ls-update.new"), "{fin}");
    }

    /// The owner's other folders reach the game's fence as read-only, quoted; nothing else does
    #[test]
    fn the_owners_folders_reach_the_fence_only_from_its_settings() {
        assert_eq!(game_jail("not-a-server"), GAME_JAIL);
        let py = lsjail_py();
        assert!(!py.contains("scandir") && !py.contains("islink(e") && py.contains("--ro-owner"), "nothing in a fenced folder decides what's readable");
        assert!(py.contains("for d in owner if reads else []:") && py.contains("os.readlink(\"/proc/self/fd/%d\" % fd)"));
    }

    /// The side units' fence probe fails closed: only a kernel without Landlock or a systemd that
    /// doesn't know its calls leaves a unit's program unfenced (and says so in the unit); any answer
    /// it can't read stops the script before a unit is written
    #[cfg(unix)]
    #[test]
    fn the_fence_probe_fails_closed() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("ls-probe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bin")).unwrap();
        let script = |name: &str, body: &str| {
            let p = d.join("bin").join(name);
            std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        let run = |abi: &str, analyze: &str| {
            script("lsjail", abi);
            script("systemd-analyze", analyze);
            let sh = format!("set -eu\n{FENCE_PROBE_SH}echo \"LSF=$LSF\"\n");
            let path = format!("{}:{}", d.join("bin").display(), crate::sys::host_var("PATH").unwrap_or_default());
            // (no list of the kernel's security modules anywhere: it's never read)
            let o = crate::sys::host_command("bash").arg("-c").arg(&sh).env("PATH", path).env("LS_LSJAIL", d.join("bin/lsjail")).output().unwrap();
            (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).to_string())
        };
        let known = "printf '@known\\n    read\\n    landlock_create_ruleset\\n    write\\n'";
        let old = "printf '@known\\n    read\\n    write\\n'";
        // Landlock and a systemd that knows it: the filter line, fenced
        assert_eq!(run("echo 4", known), (0, "LSF=SystemCallFilter=landlock_create_ruleset landlock_add_rule landlock_restrict_self\n".into()));
        // the two reasons it knows for no fence (the kernel says it has none; systemd doesn't know its calls)
        assert_eq!(run("echo 0", known), (0, "LSF=SystemCallErrorNumber=ENOSYS\n".into()));
        assert_eq!(run("echo 6", old), (0, "LSF=SystemCallErrorNumber=ENOSYS\n".into()));
        // anything else: stopped before a unit is written
        for (abi, analyze) in [("exit 2", known), ("echo maybe", known), ("echo", known), ("echo 4", "exit 1"), ("echo 4", "echo garbled"), ("echo 4", "kill -9 $$")] {
            let (code, out) = run(abi, analyze);
            assert!(code == 3 && out.contains("@@FAIL") && !out.contains("LSF="), "{abi} / {analyze}: {code} {out}");
        }
        // no fence program at all: stopped too
        let _ = std::fs::remove_file(d.join("bin/lsjail"));
        let sh = format!("set -eu\n{FENCE_PROBE_SH}echo \"LSF=$LSF\"\n");
        let o = crate::sys::host_command("bash").arg("-c").arg(&sh).env("LS_LSJAIL", d.join("bin/lsjail")).output().unwrap();
        assert!(o.status.code() == Some(3) && !String::from_utf8_lossy(&o.stdout).contains("LSF="));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Taking an unreadable mark off opens it up through handles only: a mark that's a link, or one
    /// holding links, never changes what they lead to
    #[cfg(target_os = "linux")]
    #[test]
    fn opening_up_the_mark_never_follows_a_link() {
        use std::os::unix::fs::PermissionsExt;
        if !std::path::Path::new("/usr/bin/python3").exists() {
            return;
        }
        let d = std::env::temp_dir().join(format!("ls-openup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("victim")).unwrap();
        std::fs::set_permissions(d.join("victim"), std::fs::Permissions::from_mode(0o500)).unwrap();
        let run = |mark: &str| crate::sys::host_command("/usr/bin/python3").arg("-I").arg("-S").arg("-c").arg(OPEN_UP_PY).arg(mark).current_dir(&d).status().unwrap();
        std::os::unix::fs::symlink(d.join("victim"), d.join("link")).unwrap();
        run("link");
        std::fs::create_dir_all(d.join("mark/a")).unwrap();
        std::os::unix::fs::symlink(d.join("victim"), d.join("mark/a/in")).unwrap();
        std::fs::set_permissions(d.join("mark/a"), std::fs::Permissions::from_mode(0o000)).unwrap();
        std::fs::set_permissions(d.join("mark"), std::fs::Permissions::from_mode(0o000)).unwrap();
        run("mark");
        assert_eq!(std::fs::metadata(d.join("victim")).unwrap().permissions().mode() & 0o777, 0o500);
        assert_eq!(std::fs::metadata(d.join("mark/a")).unwrap().permissions().mode() & 0o777, 0o700);
        std::fs::set_permissions(d.join("victim"), std::fs::Permissions::from_mode(0o700)).unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The fence on this machine (Linux with Landlock): the program writes in its --rw folder and
    /// /tmp only, not beside it, not through a link out, and can't look into a program outside it
    #[cfg(target_os = "linux")]
    #[test]
    fn lsjail_fences_a_program_in() {
        let lsm = std::fs::read_to_string("/sys/kernel/security/lsm").unwrap_or_default();
        if !lsm.split(',').any(|l| l.trim() == "landlock") || !std::path::Path::new("/usr/bin/python3").exists() {
            println!("no Landlock here: skipped");
            return;
        }
        // (not in /tmp, which every fenced program may use)
        let d = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(format!(".ls-jail-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("rw/sub")).unwrap();
        std::fs::create_dir_all(d.join("out")).unwrap();
        std::os::unix::fs::symlink(d.join("out"), d.join("rw/link-out")).unwrap();
        let py = lsjail_py();
        assert!(py.starts_with("#!/usr/bin/python3 -IS\n") && py.ends_with("os.execve(args[0], args, env)\n"));
        std::fs::write(d.join("lsjail"), py).unwrap();
        let mut outside = crate::sys::host_command("/bin/sleep").arg("30").spawn().unwrap();
        std::fs::write(d.join("out/secret"), "s").unwrap();
        let sh = format!("cd {rw} && echo a > sub/a && mv sub/a b && echo t > /tmp/ls-jail-t && rm /tmp/ls-jail-t && cat /etc/hostname >/dev/null && echo FENCE-OK; echo x > ../out/x 2>/dev/null && echo WROTE-BESIDE; echo x > link-out/y 2>/dev/null && echo WROTE-THROUGH-LINK; ls /proc/{pid}/root/ >/dev/null 2>&1 && echo SAW-OUTSIDE; cat ../out/secret 2>/dev/null && echo READ-BESIDE; cat link-out/secret 2>/dev/null && echo READ-THROUGH-LINK; true", rw = d.join("rw").display(), pid = outside.id());
        let o = crate::sys::host_command("/usr/bin/python3").arg("-I").arg("-S").arg(d.join("lsjail")).arg("--rw").arg(d.join("rw")).arg("--reads").arg("/bin/sh").arg("-c").arg(&sh).output().unwrap();
        let _ = outside.kill();
        let said = String::from_utf8_lossy(&o.stdout).to_string();
        assert!(said.contains("FENCE-OK") && !said.contains("WROTE") && !said.contains("SAW-OUTSIDE") && !said.contains("READ-"), "{said} {}", String::from_utf8_lossy(&o.stderr));
        assert!(!d.join("out/x").exists() && !d.join("out/y").exists());
        // the home folder (or above it) is never a --rw folder
        let home = std::env::var("HOME").unwrap();
        let o = crate::sys::host_command("/usr/bin/python3").arg("-I").arg("-S").arg(d.join("lsjail")).arg("--rw").arg(&home).arg("/bin/true").output().unwrap();
        assert!(!o.status.success() && String::from_utf8_lossy(&o.stderr).contains("home folder"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// (2.0 review R-013) lsrcon goes on a machine on its own, before a command, only when the one
    /// there isn't this version's (1.1's took the "-" this version sends for the command itself), and
    /// it's checked after; the unit's script puts the same one there
    #[test]
    fn an_older_lsrcon_is_replaced_on_its_own() {
        let h = helpers_sh();
        let one_one = "#!/usr/bin/env python3\n# lsrcon <port> <password file> <command>: a server command to a game on this machine,\nimport socket, sys\nport, pw = int(sys.argv[1]), open(sys.argv[2]).read().strip()\n";
        assert!(!one_one.lines().any(|l| l == LSRCON_REV));
        let check = format!("grep -qxF '{LSRCON_REV}' /usr/local/bin/lsrcon");
        assert!(h.starts_with("set -eu\n") && h.contains(&format!("if ! {check} 2>/dev/null; then\nsudo tee /usr/local/bin/lsrcon >/dev/null <<'LSRCON'\n#!/usr/bin/python3 -IS\n{LSRCON_REV}\n")) && h.ends_with(&format!("fi\n{check}\n")), "{h}");
        assert!(!h.contains("systemd/system") && !h.contains("daemon-reload"), "the server's service stays as it is");
        assert!(service_sh("x", "cstrike", &[], "").contains(lsrcon_sh!()));
    }

    /// (2.0 review R-046) An upload keeps the admins' file (users.ini, their passwords) to the user its
    /// server runs as, as the app sets it up; one changed by hand to run as another user keeps it
    /// readable to that user
    #[test]
    fn an_upload_keeps_the_admins_file_to_the_servers_user() {
        let (mine, theirs) = (unpack_sh("loner-strike/servers/t/cstrike", true), unpack_sh("loner-strike/servers/t/cstrike", false));
        assert!(mine.contains("f=\"$R/addons/amxmodx/configs/users.ini\"; if [ -f \"$f\" ] && [ ! -L \"$f\" ] && [ -O \"$f\" ]; then chmod go-rwx \"$f\"; fi\nexit 0"), "{mine}");
        assert!(!theirs.contains("users.ini") && theirs.ends_with("2>/dev/null\nexit 0"));
    }

    /// (2.0 review R-014, R-015) The owner's moved folders: ~/loner-strike, its servers folder or a
    /// server's own folder as a link the fence follows to a folder of the account's own elsewhere, and
    /// lsrcon finds the password file there; never into the home folder, a system folder, another
    /// server's folder or one below a folder anyone may change, nor through a link inside a server's
    /// folder. Run with a stand-in home (pwd's answers swapped in a wrapper); Linux only.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_owners_moved_folders_are_followed_only_where_safe() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        if !std::path::Path::new("/usr/bin/python3").exists() {
            return;
        }
        // (not in /tmp: a system folder to the rule)
        let d = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(format!(".ls-linkrule-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (h, el) = (d.join("home"), d.join("elsewhere"));
        for f in ["home/.config", "home/loner-strike/servers/plain/cstrike", "elsewhere/a/cstrike", "elsewhere/ls/servers/m/cstrike", "elsewhere/open/e/cstrike", "elsewhere/b/cstrike"] {
            std::fs::create_dir_all(d.join(f)).unwrap();
        }
        std::fs::set_permissions(el.join("open"), std::fs::Permissions::from_mode(0o777)).unwrap();
        for (s, at) in [("a", "elsewhere/a"), ("b", "elsewhere/b"), ("e", "elsewhere/open/e")] {
            std::fs::write(d.join(at).join("cstrike/pw.ini"), format!("pw-{s}\n")).unwrap();
        }
        std::fs::write(h.join("loner-strike/servers/plain/cstrike/pw.ini"), "pw-plain\n").unwrap();
        std::fs::write(el.join("ls/servers/m/cstrike/pw.ini"), "pw-m\n").unwrap();
        std::fs::write(h.join(".config/pw.ini"), "pw-home\n").unwrap();
        let servers = h.join("loner-strike/servers");
        symlink(el.join("a"), servers.join("a")).unwrap();
        symlink(h.join(".config"), servers.join("into-home")).unwrap();
        symlink("/etc", servers.join("system")).unwrap();
        symlink(el.join("open/e"), servers.join("open")).unwrap();
        // a game's link in its own folder, to another server's
        symlink(el.join("b/cstrike"), el.join("a/game-made")).unwrap();
        let wrap = d.join("wrap.py");
        std::fs::write(&wrap, "import os, pwd, sys\nme = pwd.getpwuid(os.getuid())\nfake = pwd.struct_passwd((me.pw_name, me.pw_passwd, me.pw_uid, me.pw_gid, me.pw_gecos, sys.argv[1], me.pw_shell))\npwd.getpwuid = lambda u: fake\npwd.getpwall = lambda: [fake]\nprog = sys.argv[2]\nsys.argv = sys.argv[2:]\nexec(compile(open(prog).read(), prog, 'exec'))\n").unwrap();
        std::fs::write(d.join("lsjail"), lsjail_py()).unwrap();
        let rcon = lsrcon_sh!().split_once("<<'LSRCON'\n").unwrap().1;
        let rcon = &rcon[..rcon.find("# the command: \"-\" reads it").unwrap()];
        std::fs::write(d.join("lsrcon"), format!("{rcon}print('FOUND ' + pw)\n")).unwrap();
        let run = |prog: &str, args: &[&std::path::Path]| {
            let o = crate::sys::host_command("/usr/bin/python3").arg("-I").arg("-S").arg(&wrap).arg(&h).arg(d.join(prog)).args(args).current_dir(&h).output().unwrap();
            (o.status.code(), String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr))
        };
        let check = |p: &std::path::Path| run("lsjail", &[std::path::Path::new("--check"), p]);
        // a server's own folder moved elsewhere, and all of ~/loner-strike moved: followed
        assert_eq!(check(&servers.join("plain")).0, Some(0));
        assert_eq!(check(&servers.join("a")), (Some(0), String::new()));
        assert_eq!(check(&servers).0, Some(0));
        // what the fence won't follow, and why
        for (s, why) in [("into-home", "[moved:home]"), ("system", "[moved:"), ("open", "[moved:open]")] {
            let (code, said) = check(&servers.join(s));
            assert!(code == Some(1) && said.contains("leads to") && said.contains(why), "{s}: {said}");
        }
        let (code, said) = check(&servers.join("a/game-made"));
        assert!(code == Some(1) && said.contains("[inside]"), "{said}");
        // lsrcon: the password file in the server's own folder, moved or not
        let pw = |s: &str, f: &str| run("lsrcon", &[std::path::Path::new("27015"), std::path::Path::new("loner-strike/servers").join(s).join(f).as_path()]);
        assert_eq!(pw("plain", "cstrike/pw.ini"), (Some(0), "FOUND pw-plain\n".to_string()));
        assert_eq!(pw("a", "cstrike/pw.ini"), (Some(0), "FOUND pw-a\n".to_string()));
        // never through a refused link, nor another server's through a link in its folder
        for (s, f) in [("into-home", "pw.ini"), ("open", "cstrike/pw.ini"), ("a", "game-made/pw.ini")] {
            assert_eq!(pw(s, f).0, Some(2), "{s}/{f}");
        }
        // two servers' folders that are one: neither is followed
        symlink(el.join("a"), servers.join("twin")).unwrap();
        for s in ["twin", "a"] {
            let (code, said) = check(&servers.join(s));
            assert!(code == Some(1) && said.contains("[moved:shared]"), "{s}: {said}");
            assert_eq!(pw(s, "cstrike/pw.ini").0, Some(2), "{s}");
        }
        std::fs::remove_file(servers.join("twin")).unwrap();
        // ~/loner-strike itself moved: the same
        std::fs::rename(h.join("loner-strike"), d.join("old-ls")).unwrap();
        symlink(el.join("ls"), h.join("loner-strike")).unwrap();
        assert_eq!(check(&h.join("loner-strike/servers/m")).0, Some(0));
        assert_eq!(pw("m", "cstrike/pw.ini"), (Some(0), "FOUND pw-m\n".to_string()));
        std::fs::set_permissions(el.join("open"), std::fs::Permissions::from_mode(0o700)).unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    /// (2.0 review R-014) Every unit that runs a server's programs (the game's, HLTV's, shared control's;
    /// voice's in voice.rs) is written only once the server's folders pass the fence's own check, made
    /// after this version's fence is on the machine: a folder the owner moved with a link it won't
    /// follow keeps the unit as it was (exit 4, lsjail's line for moved_refusal). HLTV turned off is
    /// written as it is (it won't start)
    #[test]
    fn every_unit_of_a_servers_programs_waits_for_the_folder_check() {
        let check = link_check_sh("x", "");
        assert!(check.ends_with("\n/usr/local/bin/lsjail --check \"$HOME/loner-strike/servers/x\" \"$HOME/loner-strike/servers\" 2>&1 || exit 4\n"), "{check}");
        let in_order = |sh: &str, check: &str, unit: &str| {
            let (jail, c, u) = (sh.find("sudo tee /usr/local/bin/lsjail.new").unwrap(), sh.find(check).unwrap(), sh.find(&format!("sudo tee /etc/systemd/system/{unit}.service")).unwrap());
            jail < c && c < u && sh[c..].starts_with(check)
        };
        assert!(in_order(&service_sh_for("x", "cstrike", &["-game".to_string()], "", false), &check, &unit("x")));
        assert!(in_order(&hltv_sh("x", "cfg", "pw", 27020, true), &check, &hltv_unit("x")));
        assert!(!hltv_sh("x", "cfg", "pw", 27020, false).contains(&check));
        let control = crate::control::agent::install_sh("x", "cstrike", 9090);
        assert!(in_order(&control, &link_check_sh("x", " \"$HOME/loner-strike/control/x\""), &crate::control::agent::unit("x")));
        // what the app makes of the check's refusal, for a side service
        let said = "lsjail: /home/cs/loner-strike/servers/x leads to /tmp/x, which isn't where it should be [moved:system]\n";
        let why = moved_refusal(said, moved_then_again()).unwrap();
        assert!(why.contains("/home/cs/loner-strike/servers/x is a link to /tmp/x") && why.contains("a system folder") && why.ends_with("then try again. Its service on the machine wasn't changed."), "{why}");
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
        let out = crate::sys::host_command("sh").arg("-c").arg(script).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "friday-night\nzz-control\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    #[cfg(unix)]
    fn scripts_parse() {
        use std::io::Write;
        let svc = service_sh("x", "cstrike", &["-game".into(), "cstrike".into()], "");
        for sh in [SETUP_SH.to_string(), svc] {
            let mut p = crate::sys::host_command("bash").arg("-n").stdin(std::process::Stdio::piped()).spawn().unwrap();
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
            let mut p = crate::sys::host_command("bash").arg("-n").stdin(std::process::Stdio::piped()).spawn().unwrap();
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
            let mut p = crate::sys::host_command("bash").arg("-n").stdin(std::process::Stdio::piped()).spawn().unwrap();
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
        let mut p = crate::sys::host_command("sh").arg("-c").arg(format!("{cmd} 2>&1")).current_dir(dir).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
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
            if name.split('/').any(|p| p == "..") {
                // (a hostile archive's name, written as is: the tar crate's own set_path refuses "..")
                h.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
                h.set_cksum();
                tar.append(&h, *data).unwrap();
                continue;
            }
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
        let up = unpack_sh("loner-strike/servers/t/cstrike", true);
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
        let (code, out) = run_here(&root, &unpack_sh("loner-strike/servers/t/cstrike/../../../outside", true), &tgz(&[("x.cfg", b"x")]));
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

    /// read_in (STAB H1): a file in the server's folder comes back whole, one that isn't there is
    /// exit 44, and held to the folder a link out of it (on the way, or as the file) is never read
    #[test]
    fn a_file_is_read_only_inside_the_servers_folder() {
        if !cfg!(target_os = "linux") {
            return;
        }
        let root = std::env::temp_dir().join(format!("ls-readin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let server = root.join("loner-strike/servers/t");
        std::fs::create_dir_all(server.join("cstrike/cfg")).unwrap();
        std::fs::create_dir_all(root.join("outside")).unwrap();
        std::fs::write(root.join("outside/secret"), b"secret").unwrap();
        std::fs::write(server.join("cstrike/cfg/a.ini"), b"a = 1").unwrap();
        link(&root.join("outside"), &server.join("cstrike/out"));
        link(&root.join("outside/secret"), &server.join("cstrike/s.ini"));
        link(&server.join("cstrike/cfg/a.ini"), &server.join("cstrike/in.ini"));
        let w = "loner-strike/servers/t";
        let p = |rel: &str| format!("loner-strike/servers/t/cstrike/{rel}");
        let read = |rel: &str| run_here(&root, &read_in_sh(&p(rel), Some(w)), b"");
        assert_eq!(read("cfg/a.ini"), (0, "a = 1\nLS-READ-END".to_string()));
        assert_eq!(read("in.ini").0, 0, "a link to a file in it");
        assert_eq!(read("cfg/none.ini").0, 44);
        assert_eq!(read("nofolder/x.ini").0, 44);
        // (the reason goes to the error output, which read_by reads apart: both here, the script grouped)
        let read_all = |rel: &str| run_here(&root, &format!("{{ {}\n}}", read_in_sh(&p(rel), Some(w))), b"");
        for bad in ["s.ini", "out/secret", "../../../../outside/secret"] {
            let (code, out) = read_all(bad);
            assert!(code == 45 && !out.contains("secret\n") && out.contains("Not read: outside this server's folder"), "{bad}: {code} {out}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// SEC-H1: every read the app makes of a Linux server's folder (a game file, users.ini, the map
    /// cycle, the console) goes to the machine in that server's own fence with reading held to it
    /// (lsjail --reads), or opened with no link followed (PLAIN_READ_PY): a link the game left to
    /// another server's passwords is never followed. (The commands are printed, for the bench proof.)
    #[test]
    fn reads_of_a_servers_folder_stay_in_it() {
        let l = crate::gamelimits::test_limits("cs", "/home/cs").unwrap();
        let r = RemoteInfo { host: "bench.example".into(), user: "cs".into(), key: PathBuf::new(), ssh_port: 22, host_key: Some("SHA256:x".into()) };
        let fence = "/usr/local/bin/lsjail --rw '/home/cs/loner-strike/servers/ls-secproof' --reads ";
        let sent = stand_in::commands(Some(l.clone()));
        let _ = read_file_opt(&r, "loner-strike/servers/ls-secproof/cstrike/mapcycle.txt");
        let _ = cat_files(&r, "loner-strike/servers/ls-secproof/cstrike", &["mapcycle.txt", "addons/amxmodx/configs/users.ini"]);
        let _ = console(&r, "ls-secproof", "cstrike");
        let all = sent.all();
        drop(sent);
        let reads: Vec<&String> = all.iter().filter(|c| c.contains("ls-secproof")).collect();
        assert!(reads.len() >= 3, "{all:#?}");
        for c in &reads {
            println!("SENT {c}");
            assert!(c.contains(fence) || (c.starts_with("cd \"$HOME\" && /usr/bin/python3 -I -S -c ") && c.contains("O_NOFOLLOW")), "not held to the server's folder: {c}");
        }
        // what's outside every server's folder isn't read as one
        let sent = stand_in::commands(Some(l));
        assert!(read_file_opt(&r, "loner-strike/control/x/token").is_err() && cat_files(&r, "loner-strike/control", &["token"]).is_err());
        assert!(sent.all().is_empty());
    }

    /// SEC-H1's command-level bench proof: the exact commands this build sends a machine (from the real
    /// builders, through read_file_opt / game_file's read_in, cat_files and console, as stand_in::commands
    /// keeps them) for a server folder ls-sech1 of an account LS_PROOF_USER with home LS_PROOF_HOME,
    /// written one per line as JSON to LS_PROOF_OUT, with the fence this build puts on a machine
    /// (lsjail_py and its install script, as ensure_fence sends them). Run them on the bench as the
    /// app would (scripts/sech1-proof.sh). `cargo test -- --ignored sec_h1_bench_commands --nocapture`
    #[test]
    #[ignore]
    fn sec_h1_bench_commands() {
        use sha2::{Digest, Sha256};
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let (user, home, out) = (env("LS_PROOF_USER"), env("LS_PROOF_HOME"), env("LS_PROOF_OUT"));
        assert!(!user.is_empty() && home.starts_with('/') && !out.is_empty(), "LS_PROOF_USER, LS_PROOF_HOME, LS_PROOF_OUT");
        let l = crate::gamelimits::test_limits(&user, &home);
        let r = RemoteInfo { host: "bench".into(), user: user.clone(), key: PathBuf::new(), ssh_port: 22, host_key: Some("SHA256:x".into()) };
        let dir = format!("{}/cstrike", server_dir("ls-sech1"));
        let mut lines = vec![];
        let mut keep = |name: &str, f: &dyn Fn()| {
            // ("nofence ...": the same reads on a machine that runs commands without the fence)
            let sent = stand_in::commands(if name.starts_with("nofence ") { None } else { l.clone() });
            f();
            for (i, c) in sent.all().into_iter().enumerate() {
                lines.push(serde_json::json!({"name": format!("{name}#{i}"), "cmd": c}).to_string());
            }
        };
        for rel in ["server.cfg", "addons/amxmodx/configs/users.ini", "listenserver.cfg", "nothing.cfg", "mapcycle.txt", "motd.txt", "out/x.cfg"] {
            keep(&format!("read {rel}"), &|| drop(read_file_opt(&r, &format!("{dir}/{rel}"))));
        }
        // (game_file on a remote game is read_file_opt of "<its folder>/<rel>": the reads above)
        keep("cat_files", &|| drop(cat_files(&r, &dir, &["server.cfg", "mapcycle.txt", "motd.txt", "out/x.cfg", "listenserver.cfg"])));
        keep("console", &|| drop(console(&r, "ls-sech1", "cstrike")));
        for rel in ["server.cfg", "addons/amxmodx/configs/users.ini", "listenserver.cfg", "nothing.cfg", "mapcycle.txt", "motd.txt", "out/x.cfg"] {
            keep(&format!("nofence read {rel}"), &|| drop(read_file_opt(&r, &format!("{dir}/{rel}"))));
        }
        keep("nofence cat_files", &|| drop(cat_files(&r, &dir, &["server.cfg", "mapcycle.txt", "motd.txt", "out/x.cfg", "listenserver.cfg"])));
        let py = lsjail_py();
        lines.push(serde_json::json!({"name": "lsjail", "sha256": format!("{:x}", Sha256::digest(py.as_bytes())), "py": py, "install": lsjail_install_sh()}).to_string());
        // (and the whole script ensure_fence sends: compare, install when it differs, compare again)
        lines.push(serde_json::json!({"name": "fence_sh", "sh": crate::gamelimits::fence_sh()}).to_string());
        std::fs::write(&out, lines.join("\n") + "\n").unwrap();
        println!("{} commands and the fence to {out}", lines.len() - 2);
    }

    /// SEC-H1 on a real machine through the app's own remote path (a bench, never someone's server):
    /// LS_BENCH_HOST, LS_BENCH_USER, LS_BENCH_KEY (LS_BENCH_PORT), then
    /// `cargo test -- --ignored sec_h1_on_a_real_machine --nocapture`. Two server folders of its own
    /// (ls-sech1, ls-sech1other): the first's files are read as the app reads them (read_file_opt /
    /// read_in, cat_files, console), its links that lead out - to the other server's lsrcon.cfg, to a
    /// file outside every server, a folder out - are refused or read as missing, never followed, and
    /// a link inside the folder still reads. Everything it made is removed again.
    #[test]
    #[ignore]
    fn sec_h1_on_a_real_machine() {
        let env = |k: &str| std::env::var(k).unwrap_or_default();
        let mut r = RemoteInfo { host: env("LS_BENCH_HOST"), user: env("LS_BENCH_USER"), key: env("LS_BENCH_KEY").into(), ssh_port: env("LS_BENCH_PORT").parse().unwrap_or(22), host_key: None };
        let (fingerprint, _, _) = probe(&r).unwrap();
        r.host_key = Some(fingerprint);
        // (set up and checked outside the app's fences, as its own setup does)
        let out = |cmd: &str| exec(&r, cmd).unwrap().1.trim().to_string();
        println!("{}: limits {:?}", r.host, crate::gamelimits::of(&r));
        let (a, b) = (server_dir("ls-sech1"), server_dir("ls-sech1other"));
        let clean = || out(&format!("rm -rf {a} {b} ls-sech1-outside.txt ls-sech1-outdir"));
        clean();
        out(&format!(
            "mkdir -p {a}/cstrike/cfg {a}/cstrike/addons/amxmodx/configs {b}/cstrike ls-sech1-outdir && printf 'rcon_password SECRET-B' > {b}/cstrike/lsrcon.cfg && printf 'SECRET-HOME' > ls-sech1-outside.txt && printf 'SECRET-DIR' > ls-sech1-outdir/x.cfg && \
             printf 'hostname sech1' > {a}/cstrike/server.cfg && printf '\"STEAM_0:0:1\" \"\" \"abcdefghijklmnopqrstu\" \"ce\"' > {a}/cstrike/addons/amxmodx/configs/users.ini && printf 'line one\nline two\n' > {a}/cstrike/qconsole.log && \
             ln -s ../../ls-sech1other/cstrike/lsrcon.cfg {a}/cstrike/mapcycle.txt && ln -s \"$HOME/ls-sech1-outside.txt\" {a}/cstrike/motd.txt && ln -s \"$HOME/ls-sech1-outdir\" {a}/cstrike/out && ln -s server.cfg {a}/cstrike/listenserver.cfg"
        ));
        let dir = format!("{a}/cstrike");
        let text = |v: Option<Vec<u8>>| v.map(|b| String::from_utf8_lossy(&b).to_string());
        let mut fails = 0;
        let mut check = |name: &str, ok: bool, detail: String| {
            println!("{} {name}: {detail}", if ok { "PASS" } else { "FAIL" });
            fails += usize::from(!ok);
        };
        // ordinary reads work
        let cfg = read_file_opt(&r, &format!("{dir}/server.cfg"));
        check("server.cfg read", cfg.as_ref().is_ok_and(|v| text(v.clone()).as_deref() == Some("hostname sech1")), format!("{cfg:?}"));
        let users = read_file_opt(&r, &format!("{dir}/addons/amxmodx/configs/users.ini"));
        check("users.ini read", users.as_ref().is_ok_and(|v| text(v.clone()).is_some_and(|t| t.contains("STEAM_0:0:1"))), format!("{:?}", users.as_ref().map(|v| v.as_ref().map(|b| b.len()))));
        let inside = read_file_opt(&r, &format!("{dir}/listenserver.cfg"));
        check("a link inside the folder reads", inside.as_ref().is_ok_and(|v| text(v.clone()).as_deref() == Some("hostname sech1")), format!("{inside:?}"));
        let none = read_file_opt(&r, &format!("{dir}/nothing.cfg"));
        check("a missing file is None", matches!(none, Ok(None)), format!("{none:?}"));
        // links that lead out: refused, never their content
        for (name, rel) in [("link to the other server's lsrcon.cfg", "mapcycle.txt"), ("link to a file outside every server", "motd.txt"), ("through a folder link out", "out/x.cfg")] {
            let got = read_file_opt(&r, &format!("{dir}/{rel}"));
            let leaked = format!("{got:?}").contains("SECRET");
            check(name, !leaked && !matches!(got, Ok(Some(_))), format!("{got:?}"));
        }
        // cat_files: the plain ones back, the links out as missing
        let cat = cat_files(&r, &dir, &["server.cfg", "mapcycle.txt", "motd.txt", "out/x.cfg", "listenserver.cfg"]);
        let shown = format!("{:?}", cat.as_ref().map(|v| v.iter().map(|f| text(f.clone())).collect::<Vec<_>>()));
        check(
            "cat_files",
            !shown.contains("SECRET") && cat.as_ref().is_ok_and(|v| v.len() == 5 && text(v[0].clone()).as_deref() == Some("hostname sech1") && v[1].is_none() && v[2].is_none() && v[3].is_none()),
            shown,
        );
        // the console: read with no link followed, and a console that's a link out reads nothing
        let lines = console(&r, "ls-sech1", "cstrike");
        check("console read", lines == vec!["line one".to_string(), "line two".to_string()], format!("{lines:?}"));
        out(&format!("rm {dir}/qconsole.log && ln -s ../../ls-sech1other/cstrike/lsrcon.cfg {dir}/qconsole.log"));
        let lines = console(&r, "ls-sech1", "cstrike");
        check("a console that's a link out", !format!("{lines:?}").contains("SECRET"), format!("{lines:?}"));
        // nothing outside was changed
        check("outside left as it was", out(&format!("cat {b}/cstrike/lsrcon.cfg; cat ls-sech1-outside.txt")) == "rcon_password SECRET-BSECRET-HOME", String::new());
        clean();
        check("cleaned up", out(&format!("ls -d {a} {b} ls-sech1-outside.txt ls-sech1-outdir 2>/dev/null; true")).is_empty(), String::new());
        assert_eq!(fails, 0, "SEC-H1 on {}: {fails} failed", r.host);
    }

    /// SEC-H1 on this machine: cat_files' script and PLAIN_READ_PY read what's in the server's
    /// folder (a link to a file in it too, for cat_files) and nothing through a link out of it
    #[test]
    fn server_files_are_never_read_through_a_link_out() {
        if !cfg!(target_os = "linux") || !Path::new("/usr/bin/python3").exists() {
            return;
        }
        let root = std::env::temp_dir().join(format!("ls-catfiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let server = root.join("loner-strike/servers/t");
        let other = root.join("loner-strike/servers/b/cstrike");
        std::fs::create_dir_all(server.join("cstrike/cfg")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("lsrcon.cfg"), b"SECRET").unwrap();
        std::fs::write(server.join("cstrike/server.cfg"), b"hostname x").unwrap();
        link(&other.join("lsrcon.cfg"), &server.join("cstrike/mapcycle.txt"));
        link(&other, &server.join("cstrike/out"));
        link(&server.join("cstrike/server.cfg"), &server.join("cstrike/in.cfg"));
        let w = "loner-strike/servers/t";
        let (code, out) = run_here(&root, &cat_files_sh(w, "loner-strike/servers/t/cstrike", &["server.cfg", "in.cfg", "mapcycle.txt", "out/lsrcon.cfg", "../../b/cstrike/lsrcon.cfg", "none.cfg"]), b"");
        assert_eq!(code, 0, "{out}");
        assert_eq!(split_cat(&out, 6), vec![Some(b"hostname x".to_vec()), Some(b"hostname x".to_vec()), None, None, None, None], "{out}");
        let read = |rel: &str, tail: u64| run_here(&root, &plain_read_sh(&format!("loner-strike/servers/t/cstrike/{rel}"), tail), b"");
        assert_eq!(read("server.cfg", 0), (0, "hostname x".into()));
        assert_eq!(read("server.cfg", 4), (0, "me x".into()));
        for bad in ["mapcycle.txt", "out/lsrcon.cfg", "../../b/cstrike/lsrcon.cfg", "in.cfg", "cfg", "none.cfg"] {
            assert_eq!(read(bad, 0), (0, String::new()), "{bad}");
        }
        assert_eq!(plain_read_sh("loner-strike/control/x/token", 0), "true", "outside every server's folder: nothing");
        // a machine without the fence (gamelimits::of None): read_in and cat_files open each part with
        // no link followed - the plain file read, every link refused at its open (the one inside too),
        // and a server folder that's itself a link refused
        let home = |cmd: String| format!("HOME='{}'; {cmd}", root.display());
        let one = |rel: &str| run_here(&root, &home(read_in_cmd(None, &format!("{w}/cstrike/{rel}")).unwrap()), b"");
        assert_eq!(one("server.cfg"), (0, "hostname x\nLS-READ-END".into()));
        assert_eq!(one("none.cfg").0, 44);
        for bad in ["mapcycle.txt", "out/lsrcon.cfg", "in.cfg", "../../b/cstrike/lsrcon.cfg"] {
            let (code, out) = one(bad);
            assert!(code == 45 && out.starts_with("Not read") && !out.contains("SECRET"), "{bad}: {code} {out}");
        }
        let (code, out) = run_here(&root, &home(cat_files_cmd(None, &format!("{w}/cstrike"), &["server.cfg", "in.cfg", "mapcycle.txt", "out/lsrcon.cfg", "none.cfg"]).unwrap()), b"");
        assert_eq!(code, 0, "{out}");
        assert_eq!(split_cat(&out, 5), vec![Some(b"hostname x".to_vec()), None, None, None, None], "{out}");
        std::fs::rename(&server, root.join("loner-strike/servers/t.real")).unwrap();
        link(&root.join("loner-strike/servers/b"), &server);
        let (code, out) = one("lsrcon.cfg");
        assert!(code == 45 && !out.contains("SECRET"), "the server's folder a link: {code} {out}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A machine without the fence is sent no sudo, systemd-run or lsjail for a read, and its reads
    /// are NOFOLLOW_READ_PY (no look first, read after)
    #[test]
    fn reads_without_the_fence_never_look_then_read() {
        let p = "loner-strike/servers/x/cstrike/mapcycle.txt";
        for c in [read_in_cmd(None, p).unwrap(), cat_files_cmd(None, "loner-strike/servers/x/cstrike", &["a.cfg", "b.cfg"]).unwrap()] {
            assert!(c.contains("O_NOFOLLOW") && c.contains("dir_fd") && !c.contains("realpath") && !c.contains("sudo") && !c.contains("lsjail"), "{c}");
        }
        // with the fence, as before (lsjail --reads)
        let l = crate::gamelimits::test_limits("cs", "/home/cs").unwrap();
        assert!(read_in_cmd(Some(&l), p).unwrap().contains("--reads"));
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
        println!("@@unpack\n{}", unpack_sh(&format!("{t}/cstrike"), true));
        println!("@@unpack-up\n{}", unpack_sh(&format!("{t}/cstrike/../../../outside"), true));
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
