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
/// exec, for a command that can take a while (and is safe to run again)
pub fn exec_for(r: &RemoteInfo, cmd: &str, secs: u32) -> Result<(i32, String), String> {
    with_session(r, |s| {
        s.set_timeout(secs * 1000);
        let mut ch = s.channel_session()?;
        ch.exec(&format!("{cmd} 2>&1"))?;
        let mut out = Vec::new();
        let _ = (&mut ch).take(MAX_OUTPUT).read_to_end(&mut out); // [Caps]
        ch.wait_close()?;
        Ok((ch.exit_status()?, crate::rcon::latin1(&out)))
    })
}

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

/// A file on the machine, or None if it isn't there. Any other failure is an error, never
/// an empty file.
pub fn read_file_opt(r: &RemoteInfo, path: &str) -> Result<Option<Vec<u8>>, String> {
    with_session(r, |s| {
        let sftp = s.sftp()?;
        let mut f = match sftp.open(Path::new(path)) {
            Ok(f) => f,
            // LIBSSH2_FX_NO_SUCH_FILE
            Err(e) if e.code() == ssh2::ErrorCode::SFTP(2) => return Ok(None),
            Err(e) => return Err(e),
        };
        let mut v = Vec::new();
        (&mut f).take(MAX_READ + 1).read_to_end(&mut v).map_err(|e| ssh2::Error::new(ssh2::ErrorCode::Session(-7), Box::leak(e.to_string().into_boxed_str())))?;
        if v.len() as u64 > MAX_READ {
            return Err(too_big_read()); // [Caps]
        }
        Ok(Some(v))
    })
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
    exec_feed(r, cmd, |w| if input.is_empty() { Ok(()) } else { w.write_all(input).map_err(|e| e.to_string()) }, line)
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
            g.channel_session().and_then(|mut ch| ch.exec(&format!("{cmd} 2>&1")).map(|_| ch))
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

pub fn read_file(r: &RemoteInfo, path: &str) -> Result<Vec<u8>, String> {
    with_session(r, |s| {
        let sftp = s.sftp()?;
        let mut f = sftp.open(Path::new(path))?;
        let mut v = Vec::new();
        // a read cut off part way is an error, not a shorter file
        (&mut f).take(MAX_READ + 1).read_to_end(&mut v).map_err(|e| ssh2::Error::new(ssh2::ErrorCode::Session(-7), Box::leak(e.to_string().into_boxed_str())))?;
        if v.len() as u64 > MAX_READ {
            return Err(too_big_read()); // [Caps]
        }
        Ok(v)
    })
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

/// Writes a small file on the machine (replacing it).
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
    let mut count = 0u64;
    let mut last = String::new();
    let read_error = std::cell::RefCell::new(None::<String>);
    // packed straight into the connection as it goes up (a map pack would otherwise
    // sit whole in memory first); settings (the panel's RCON password, the join
    // password) readable by this user only
    let code = exec_feed(
        r,
        // tar's own messages go to a file and only their end comes back once it's done:
        // nothing reads the connection while the files go up, and a warning for every file
        // would fill it, leave tar waiting to print and the upload waiting on tar for good
        &format!(
            "mkdir -p {to} && o=$(mktemp) && {{ tar xzf - -C {to} >\"$o\" 2>&1; c=$?; tail -n 5 \"$o\"; rm -f \"$o\"; [ $c = 0 ]; }} && {{ chmod -R go-rwx {to}/addons/amxmodx/data 2>/dev/null || true; }}",
            to = shell_quote(to)
        ),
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
        |l| last = l.to_string(),
    );
    if let Some(e) = read_error.into_inner() {
        return Err(Piece::Final(e));
    }
    match code {
        Ok(0) => Ok(count),
        Ok(_) => Err(Piece::Final(format!("Couldn't unpack the files on the server ({last}). Try again."))),
        Err(e) => Err(Piece::Stalled(e)),
    }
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
printf '[Unit]\nDescription=Loner-Strike log upkeep\n\n[Service]\nType=oneshot\nUser=%s\nExecStart=/usr/local/sbin/lonerstrike-logs\nNice=19\nNoNewPrivileges=yes\nPrivateTmp=yes\n' "$(whoami)" | sudo tee /etc/systemd/system/lonerstrike-logs.service >/dev/null
printf '[Unit]\nDescription=Loner-Strike log upkeep, daily\n\n[Timer]\nOnCalendar=daily\nPersistent=true\nRandomizedDelaySec=1h\n\n[Install]\nWantedBy=timers.target\n' | sudo tee /etc/systemd/system/lonerstrike-logs.timer >/dev/null
sudo systemctl daemon-reload
sudo systemctl enable --now lonerstrike-logs.timer >/dev/null 2>&1 || true

step steamcmd
mkdir -p "$BASE/steamcmd"; cd "$BASE/steamcmd"
[ -x steamcmd.sh ] || curl -fsSL --proto '=https' https://steamcdn-a.akamaihd.net/client/installer/steamcmd_linux.tar.gz | tar xz

step server
mkdir -p "$SRV"
MOD=""; [ "$G" = czero ] && MOD="+app_set_config 90 mod czero"
# Valve's HLDS download often stops part way; running it again carries on
for i in 1 2 3 4 5; do
  ./steamcmd.sh +force_install_dir "$SRV" +login anonymous $MOD +app_update 90 validate +quit </dev/null | grep --line-buffered -E "Update state|Success|ERROR" || true
  [ -f "$SRV/hlds_linux" ] && [ -f "$SRV/$G/liblist.gam" ] && break
done
[ -f "$SRV/hlds_linux" ] && [ -f "$SRV/$G/liblist.gam" ] || fail "Valve's download didn't finish. Try again in a while."
mkdir -p "$HOME/.steam/sdk32"
ln -sf "$BASE/steamcmd/linux32/steamclient.so" "$HOME/.steam/sdk32/steamclient.so"

step foundation
cd "$SRV/$G"; TMP=$(mktemp -d)
# Loner-Strike's own copy first (once, quickly), then the original with a few tries
fetch() {
  if curl -fsSL --proto '=https' --max-time 300 "$MIRROR/${1##*/}" -o "$TMP/$2" 2>/dev/null && echo "$3  $TMP/$2" | sha256sum -c --quiet - 2>/dev/null; then return 0; fi
  curl -fsSL --proto '=https' --retry 5 --retry-delay 3 "$1" -o "$TMP/$2" || fail "Couldn't download $2."; echo "$3  $TMP/$2" | sha256sum -c --quiet - || fail "$2 didn't match its checksum."
}
fetch "$MM_URL" mm.tar.xz "$MM_SHA"; tar xJf "$TMP/mm.tar.xz" -C .
fetch "$AMXX_URL" amxx.tar.gz "$AMXX_SHA"; fetch "$AMXXCS_URL" amxxcs.tar.gz "$AMXXCS_SHA"
# AMX Mod X's own settings already here stay as they are (users.ini with admins added in the
# game, plugins.ini; the app sends its copy of the rest): only missing ones come from the download.
# Never written over, not even for a moment (an unpack that stops part way leaves them as they
# were): everything else first, then the settings without replacing any (GNU tar 1.27+), the
# cstrike package's before the base's, as it went over the base's where both have one
CFGS='addons/amxmodx/configs/*'
tar xzf "$TMP/amxx.tar.gz" -C . --exclude="$CFGS"; tar xzf "$TMP/amxxcs.tar.gz" -C . --exclude="$CFGS"
tar xzf "$TMP/amxxcs.tar.gz" -C . --skip-old-files --wildcards "$CFGS"; tar xzf "$TMP/amxx.tar.gz" -C . --skip-old-files --wildcards "$CFGS"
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
    ("MM_URL", crate::setup::foundation::METAMOD_LINUX_SERVER.url),
    ("MM_SHA", crate::setup::foundation::METAMOD_LINUX_SERVER.sha256),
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
/// power can be changed from it: SSH keys, login scripts, user services, ls-control and its
/// store. Its own files are left as they were (no ProtectSystem / ReadWritePaths: what Steam
/// and add-ons write isn't all known). Not
/// SystemCallArchitectures=native (hlds_linux is 32-bit) nor MemoryDenyWriteExecute
/// (Metamod and AMX Mod X patch code in memory).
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
InaccessiblePaths=$HOME/.ssh
ReadOnlyPaths=$HOME/loner-strike/bin $HOME/loner-strike/control $HOME/.bashrc $HOME/.profile $HOME/.bash_profile $HOME/.bash_login $HOME/.bash_logout $HOME/.bash_aliases $HOME/.zshrc $HOME/.zprofile $HOME/.zshenv $HOME/.config $HOME/.local/bin $HOME/.local/share/systemd $HOME/bin";

/// Makes every path the sandbox protects before its unit is written: a path that isn't there
/// when the unit starts can't be protected, and is just what a hacked game would create (a
/// login script, a user service). An empty .bash_profile would stop bash reading .profile, so
/// it's made to read it; the rest start empty (an empty file or folder changes nothing).
pub const SANDBOX_PATHS: &str = r#"umask 077
mkdir -p "$HOME/.ssh" "$HOME/loner-strike/bin" "$HOME/loner-strike/control" "$HOME/.config" "$HOME/.local/bin" "$HOME/.local/share/systemd" "$HOME/bin"
# (what bash would have read without it: .bash_login if there is one, else .profile)
if [ ! -e "$HOME/.bash_profile" ]; then
  if [ -e "$HOME/.bash_login" ]; then echo '. "$HOME/.bash_login"' > "$HOME/.bash_profile"
  else echo '[ -f "$HOME/.profile" ] && . "$HOME/.profile"' > "$HOME/.bash_profile"; fi
fi
for f in .bashrc .profile .bash_login .bash_logout .bash_aliases .zshrc .zprofile .zshenv; do [ -e "$HOME/$f" ] || : > "$HOME/$f"; done
umask 022"#;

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
for f in banned.cfg listip.cfg; do [ -e "$SRV/{game}/$f" ] || : > "$SRV/{game}/$f"; done
{sandbox_paths}
{reunion_check}sudo tee /usr/local/bin/lsputback >/dev/null <<'LSPUTBACK'
{put_back_py}LSPUTBACK
sudo chmod 755 /usr/local/bin/lsputback
# an update that isn't final put back (update_keep_sh), in the game's own sandbox, before the server
# starts after a reboot or when the app asks. The archive is root's: only once every file is back
# does root (+) remove it, by its fixed name
sudo tee /etc/systemd/system/{put_back}.service >/dev/null <<EOF
[Unit]
Description=Loner-Strike server {id}: puts an unfinished update back
ConditionPathExists={tar}
Before={unit}.service

[Service]
Type=oneshot
TimeoutStartSec=600
User=$(whoami)
# (the folder as it really is now: an owner's link to another disk is fine, one left since isn't)
ExecStart=/usr/local/bin/lsputback back {tar} $(readlink -f "$SRV")
ExecStartPost=+/bin/rm -f {tar}
{sandbox}
# (signed in as root: files that came with another owner can be put back too. Nobody else gets it)
CapabilityBoundingSet=CAP_DAC_OVERRIDE CAP_FOWNER
EOF
sudo tee /etc/systemd/system/{unit}.service >/dev/null <<EOF
[Unit]
# {rev}
Description=Loner-Strike server {id}
After=network-online.target {put_back}.service
Wants=network-online.target {put_back}.service

[Service]
User=$(whoami)
WorkingDirectory=$SRV
Environment=LD_LIBRARY_PATH=$SRV
# never half updated: not while an update of it waits to be put back (ExecCondition doesn't try
# again every few seconds; a systemd before 243 skips that line)
ExecCondition=/bin/sh -c '{pending}'
ExecStartPre=/bin/sh -c '{pending}'
# the fixed Ham Sandwich (the official one corrupts memory at map changes, see ensure_ham):
# put back from the machine's copy before every start, whoever starts it (the app, lsctl, a
# restart after a crash), if anything replaced it ($$: systemd's own escape for a shell variable)
ExecStartPre=-/bin/sh -c 'f="$HOME/loner-strike/bin/hamsandwich_fixed_i386.so"; m="$SRV/{game}/addons/amxmodx/modules/hamsandwich_amxx_i386.so"; if [ -f "\$\$f" ] && [ -f "\$\$m" ] && ! cmp -s "\$\$f" "\$\$m"; then cp "\$\$f" "\$\$m.new" && mv -f "\$\$m.new" "\$\$m"; fi'
ExecStartPre=-/usr/local/bin/lscrashinfo start $SRV {game} {unit}
ExecStopPost=-/usr/local/bin/lscrashinfo stop $SRV {game} {unit}
{list_line}{reunion_line}ExecStart=$SRV/hlds_linux {args}
Restart=always
RestartSec=5
{sandbox}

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
# for the Loner-Strike app (it sends commands over SSH, so the password stays here)
import socket, sys
port, pw = int(sys.argv[1]), open(sys.argv[2]).read().strip()
P = b"\xff\xff\xff\xff"
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
s.settimeout(1.5)
try:
    s.sendto(P + b"challenge rcon\n", ("127.0.0.1", port))
    ch = s.recv(65535)[4:].split()[2]
    s.sendto(P + b"rcon " + ch + b' "' + pw.encode() + b'" ' + " ".join(sys.argv[3:]).encode("latin-1") + b"\n", ("127.0.0.1", port))
except (socket.timeout, OSError, IndexError):
    sys.exit(2)
# the first packet may take a while; after it a short quiet spell ends the answer,
# unless a split one (byte 8: part number << 4 | parts) is still missing parts
# a long answer (cvarlist) mixes whole packets and split ones: kept in the order they came
got, open_ = [], {{}}
while True:
    try:
        d = s.recv(65535)
    except socket.timeout:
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
out = [d if isinstance(d, bytes) else b"".join(p for _, p in sorted(d[1].items())) for d in got]
sys.stdout.buffer.write(b"".join(d[5:] if d[:4] == P and len(d) > 5 else d for d in out).replace(b"\0", b""))
LSRCON
sudo chmod 755 /usr/local/bin/lsrcon
# a server that froze (still running, no longer answering) is ended, and systemd starts it
# again like after a crash
sudo tee /usr/local/bin/lswatchdog >/dev/null <<'LSWATCH'
#!/usr/bin/python3 -IS
# lswatchdog <port> <unit> [address]: ends the game if it stops answering for 90 s, so systemd
# starts it again (Restart=always). Any answer counts; a map change takes far less. The
# address is the one the game listens on when it's set to one (+ip), else 127.0.0.1.
import os, signal, socket, subprocess, sys, time
port, unit = int(sys.argv[1]), sys.argv[2]
host = sys.argv[3] if len(sys.argv) > 3 else "127.0.0.1"
GRACE, LIMIT, EVERY = 120, 90, 15
def answers():
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.settimeout(2)
    try:
        s.sendto(b"\xff\xff\xff\xffTSource Engine Query\x00", (host, port))
        return len(s.recv(1400)) > 4
    except OSError:
        return False
    finally:
        s.close()
time.sleep(GRACE)
last = time.time()
while True:
    if answers():
        last = time.time()
    elif time.time() - last > LIMIT:
        pid = subprocess.run(["systemctl", "show", "-p", "MainPID", "--value", unit], capture_output=True, text=True).stdout.strip()
        if pid.isdigit() and int(pid) > 0:
            print(f"{{unit}} hasn't answered for {{LIMIT}} s: ending it so it starts again", flush=True)
            try:
                os.kill(int(pid), signal.SIGKILL)
            except OSError:
                pass
        time.sleep(GRACE)
        last = time.time()
    time.sleep(EVERY)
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
echo "@@STEP ready"
"#,
        sandbox = SANDBOX,
        sandbox_paths = SANDBOX_PATHS,
        tar = update_tar(id),
        put_back = put_back_unit(id),
        put_back_py = PUT_BACK_PY,
        pending = format!("if [ -e {} ]; then echo \"Not started: an update of it waits to be put back. Open the server in Loner-Strike.\"; exit 1; fi", update_tar(id)),
        rev = SERVICE_REV,
        ham_sha = HAM_LINUX_SHA
    )
}

/// A line in the game's unit naming how it's written: a unit without it is written again
/// before the server's next start (raise it whenever service_sh's unit changes)
pub const SERVICE_REV: &str = "loner-strike unit 12";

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
    exec_quick(r, &format!("tail -n 200 \"$HOME/{}/{game}/qconsole.log\" 2>/dev/null", server_dir(id)))
        .map(|(_, o)| o.lines().map(String::from).collect())
        .unwrap_or_default()
}

/// Takes the server off the machine: the service, its folder, its website status page
/// (Caddy and cloudflared themselves stay, as does a tunnel the host set up by hand), and
/// its shared control service. `for_good`: the server is being deleted, so its visit count
/// and the people helping run it go too (a rebuild keeps them).
pub fn remove(r: &RemoteInfo, id: &str, for_good: bool) -> Result<(), String> {
    let (code, out) = exec(
        r,
        &format!(
            "{}{}{}{}{}rm -rf \"$HOME/{}\"",
            if for_good { crate::webstatus::remove_sh(id) } else { crate::webstatus::off_sh(id) },
            crate::control::agent::remove_sh(id, for_good),
            crate::voice::remove_sh(id),
            crate::smartchat::linux::remove_sh(id),
            remove_units_sh(id),
            server_dir(id)
        ),
    )?;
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
        put_back_unit(id),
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
    let files = units.iter().flat_map(|u| [format!("/etc/systemd/system/{u}.service"), format!("/etc/systemd/system/{u}.service.wants")])
        // (and an update that waits to be put back: a new server of that name would wait for it)
        .chain([update_tar(id)])
        .collect::<Vec<_>>()
        .join(" ");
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
umask 077
cat > "$SRV/loner-strike-hltv.cfg" <<'LSCFG'
{cfg}
LSCFG
printf '%s\n' {admin} > "$SRV/hltv_admin.txt"
umask 022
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
    let (code, out) = exec_quick(r, &cmd)?;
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
        let path = format!("{dir}/{rel}");
        // (its folder may not be there yet: data/studio_settings before a mode's first save)
        if let Some((parent, _)) = path.rsplit_once('/') {
            let (code, out) = exec_quick(r, &format!("mkdir -p {}", shell_quote(parent)))?;
            if code != 0 {
                return Err(crate::i18n::Msg::new("remote.couldntMakeTheServersFolder", "Couldn't make the server's folder for {{path}} ({{details}}).").arg("path", &rel).arg("details", &out.trim()).en());
            }
        }
        write_file(r, &path, data)?;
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
        let (code, out) = exec_quick(r, &format!("rm -f {}", shell_quote(&format!("{dir}/{rel}"))))?;
        if code != 0 {
            return Err(out.trim().to_string());
        }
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
    let (code, out) = exec_quick(r, &cmd)?;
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
    let (_, out) = exec_quick(r, &format!("cd \"$HOME\" && if [ -f {q} ]; then sha256sum {q} | cut -c1-64; else echo none; fi"))?;
    match out.trim() {
        HAM_LINUX_SHA | "none" => return Ok(false),
        _ => {}
    }
    let new = format!("{rel}.new");
    write_file(r, &new, HAM_LINUX)?;
    let (code, out) = exec_quick(r, &format!("cd \"$HOME\" && mv -f {} {q}", shell_quote(&new)))?;
    if code != 0 {
        return Err(crate::i18n::Msg::new("remote.couldntPutTheFixedHam", "Couldn't put the fixed Ham Sandwich in place ({{details}}).").arg("details", &out.trim()).en());
    }
    Ok(true)
}

/// Where a machine keeps what its servers' updates change while they go in: root's, so the game
/// (the same user, in its sandbox without sudo) can't put anything else there. Anyone may see
/// whether a file is there; only this user's group can read it.
const UPDATE_DIR: &str = "/var/lib/lonerstrike";

fn update_tar(id: &str) -> String {
    format!("{UPDATE_DIR}/update-{id}.tar")
}

/// The unit that puts an update back (service_sh writes it)
fn put_back_unit(id: &str) -> String {
    format!("{}-putback", unit(id))
}

/// sudo for a machine signed in to as root that doesn't have it
const SUDO_SH: &str = r#"if [ "$(id -u)" = 0 ] && ! command -v sudo >/dev/null; then sudo() { if [ "$1" = -n ]; then shift; fi; "$@"; }; fi"#;

/// Held by a server's setup script on its machine as long as it runs, the app closed or not:
/// nothing is put back under it.
pub fn setup_lock(id: &str) -> String {
    format!("\"$HOME\"/{}", shell_quote(&format!(".ls-setup-{id}.lock")))
}

/// What a machine runs Loner-Strike's Python with: only Python's own modules, never any from the
/// user's folders or the one it's run in, where a hacked game could leave some. (Its scripts there
/// start with `#!/usr/bin/python3 -IS`, the same.)
pub const PYTHON: &str = "/usr/bin/python3 -I -S";

/// /usr/local/bin/lsputback on the machine: what an update changes kept, and put back
const PUT_BACK_PY: &str = r##"#!/usr/bin/python3 -IS
# lsputback: what a server's update changes, kept before it and put back after one that failed
# (Loner-Strike). Only Python's own modules, none from the user's folders (-IS).
#   lsputback keep <server folder> <game> <where it goes>: the files as an archive on stdout
#   lsputback back <archive> <server folder, as it really is>
import errno, io, json, os, shutil, stat, sys, tarfile
FOLDER = os.O_RDONLY | os.O_DIRECTORY
TMP = ".lsputback.tmp"
LINKS = ".ls-links.json"
MOST = 3 << 30

def say(text, code):
    sys.stderr.write(text + "\n")
    sys.exit(code)

# The owner's links (a folder on another disk) are kept as what they are, and the files in them.
def keep(srv, game, where):
    links, files, seen = {}, [], set()
    skip_data = tuple(game + "/addons/amxmodx/" + d for d in ("data", "logs"))
    skip_file = {game + "/" + f for f in ("banned.cfg", "listip.cfg", "lsrcon.cfg", "addons/amxmodx/configs/users.ini")}
    def look(rel, deep):
        path = os.path.join(srv, rel)
        if rel and os.path.islink(path):
            links[rel] = os.readlink(path)
        real = os.path.realpath(path)
        if real in seen or rel in skip_data:
            return
        seen.add(real)
        try:
            names = sorted(os.listdir(path))
        except OSError:
            return  # (nor can the update change what's in it)
        for n in names:
            r = rel + "/" + n if rel else n
            p = os.path.join(srv, r)
            if os.path.isdir(p):
                if deep or r in (game, game + "/dlls", game + "/addons"):
                    look(r, deep or r != game)
                continue
            if n.endswith(".log") or r in skip_file or (not rel and n.startswith(".")) or (rel == game and n.endswith(".wad")):
                continue
            if os.path.islink(p):
                links[r] = os.readlink(p)
            elif os.path.isfile(p) and os.access(p, os.R_OK):
                files.append((r, os.stat(p)))
    look("", False)
    size = sum(s.st_size for _, s in files)
    if size > MOST:
        say("@@UNKEPT there's too much of it (%d MB)" % (size >> 20), 6)
    v = os.statvfs(where)
    need = size * 6 // 10 + (100 << 20)
    if v.f_bavail * v.f_frsize < need:
        say("@@SPACE %d" % ((need >> 20) + 1), 6)
    with tarfile.open(fileobj=sys.stdout.buffer, mode="w|") as t:
        def add(name, s, f, mode):
            i = tarfile.TarInfo(name)
            i.size, i.mode, i.mtime = s, mode, 0
            t.addfile(i, f)
        b = json.dumps(links).encode()
        add(LINKS, len(b), io.BytesIO(b), 0o600)
        for r, s in files:
            with open(os.path.join(srv, r), "rb") as f:
                add(r, s.st_size, f, stat.S_IMODE(s.st_mode))

# Never through a link but the owner's own from before, whatever is in the folder by now: every
# folder on the way is opened as itself, and a file is written beside its place and renamed over
# whatever is there. (It runs in the game's sandbox too.)
def back(archive, srv):
    links = {}
    def link(path):
        say("@@LINK " + path, 4)
    def walk(start, parts, make):
        fd = os.dup(start)
        for i, name in enumerate(parts):
            rel = "/".join(parts[: i + 1])
            if make:
                try:
                    if rel in links:
                        os.symlink(links[rel], name, dir_fd=fd)
                    else:
                        os.mkdir(name, 0o755, dir_fd=fd)
                except FileExistsError:
                    pass
            try:
                owners = make and rel in links and stat.S_ISLNK(os.stat(name, dir_fd=fd, follow_symlinks=False).st_mode) and os.readlink(name, dir_fd=fd) == links[rel]
                n = os.open(name, FOLDER | (0 if owners else os.O_NOFOLLOW), dir_fd=fd)
            except (NotADirectoryError, FileNotFoundError):
                link(rel)
            except OSError as e:
                if e.errno == errno.ELOOP:
                    link(rel)
                raise
            os.close(fd)
            fd = n
        return fd
    def place(d, name, rel):
        try:
            os.replace(TMP, name, src_dir_fd=d, dst_dir_fd=d)
        except IsADirectoryError:
            link(rel)
    def clear(d):
        try:
            os.unlink(TMP, dir_fd=d)
        except FileNotFoundError:
            pass
    top = os.open("/", FOLDER)
    root = walk(top, [p for p in srv.split("/") if p], False)
    with tarfile.open(archive) as t:
        for m in t:
            parts = [p for p in m.name.split("/") if p not in ("", ".")]
            if not m.isfile() or not parts or ".." in parts or m.name.startswith("/"):
                say("The kept files aren't right: " + m.name, 5)
            if m.name == LINKS:
                links = json.loads(t.extractfile(m).read().decode())
                continue
            d = walk(root, parts[:-1], True)
            clear(d)
            with os.fdopen(os.open(TMP, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600, dir_fd=d), "wb") as out:
                shutil.copyfileobj(t.extractfile(m), out)
                out.flush()
                os.fchmod(out.fileno(), m.mode & 0o777)
                os.fsync(out.fileno())
            place(d, parts[-1], m.name)
            os.close(d)
    # (an owner's link to a file, replaced by one)
    for rel, to in links.items():
        parts = rel.split("/")
        d = walk(root, parts[:-1], True)
        try:
            s = os.stat(parts[-1], dir_fd=d, follow_symlinks=False)
            same = stat.S_ISDIR(s.st_mode) or (stat.S_ISLNK(s.st_mode) and os.readlink(parts[-1], dir_fd=d) == to)
        except FileNotFoundError:
            same = False
        if not same:
            clear(d)
            os.symlink(to, TMP, dir_fd=d)
            place(d, parts[-1], rel)
        os.close(d)
    os.sync()

if sys.argv[1] == "keep":
    keep(*sys.argv[2:5])
else:
    back(*sys.argv[2:4])
"##;

/// Before anything is written in a server's folder outside the game's sandbox: whether it, or a link
/// in it, leads to where the game itself can't write (its sandbox's protected places), or part of
/// it can't be looked in. Arguments: home, the server's folder in it, the protected places in home.
/// An owner's own links (maps, or the whole server, on another disk) are fine.
const LINKS_PY: &str = r##"import os, sys
home = os.path.realpath(sys.argv[1])
def stop(what, p):
    print("@@" + what + " " + os.path.relpath(p, home))
    sys.exit(4)
guard = [os.path.join(home, p) for p in sys.argv[3:]]
guard += [os.path.realpath(p) for p in guard]
def under(a, b):
    return a == b or a.startswith(b.rstrip("/") + "/")
def bad(t):
    return any(under(t, g) or under(g, t) for g in guard)
srv = os.path.realpath(os.path.join(home, sys.argv[2]))
if bad(srv):
    stop("LINK", os.path.join(home, sys.argv[2]))
def unread(e):
    p = e.filename
    try:
        s = os.lstat(p)
    except FileNotFoundError:
        return
    # (another user's, root's say, that this one can't write in: no game could leave a link there)
    if s.st_uid != os.geteuid() and not os.access(p, os.W_OK):
        return
    stop("UNREAD", p)
for d, ds, fs in os.walk(srv, onerror=unread):
    for n in ds + fs:
        p = os.path.join(d, n)
        if os.path.islink(p):
            t = os.path.realpath(p)
            if not under(t, srv) and bad(t):
                stop("LINK", p)
"##;

/// The sandbox's protected places, in the home folder
fn protected() -> Vec<&'static str> {
    SANDBOX.lines().filter_map(|l| l.strip_prefix("InaccessiblePaths=").or_else(|| l.strip_prefix("ReadOnlyPaths="))).flat_map(str::split_whitespace).filter_map(|p| p.strip_prefix("$HOME/")).collect()
}

/// LINKS_PY for a server (says where and ends with 4 when something's wrong). A machine that has
/// lost its Python goes on without, as before 1.2.
pub fn links_sh(id: &str) -> String {
    let guard = protected().into_iter().map(shell_quote).collect::<Vec<_>>().join(" ");
    format!("if [ -x /usr/bin/python3 ]; then {PYTHON} -c {} \"$HOME\" {} {guard}; fi", shell_quote(LINKS_PY), shell_quote(&server_dir(id)))
}

/// What a machine's script said when it wouldn't go on, and what to do about it
pub fn refused(out: &str) -> Option<String> {
    let said = |what: &str| out.lines().find_map(|l| l.trim().strip_prefix(what).map(|r| r.trim().to_string()));
    if let Some(path) = said("@@LINK ") {
        return Some(crate::i18n::Msg::new("remote.linkInFolder", "The server's folder on the machine has a link where Loner-Strike won't write ({{path}}): it could lead somewhere else. Remove the link on the machine, then try again.").arg("path", &path).en());
    }
    if let Some(path) = said("@@UNREAD ") {
        return Some(crate::i18n::Msg::new("remote.folderUnreadable", "Loner-Strike couldn't look in a folder on the machine ({{path}}), so nothing was changed. Make it readable for the user Loner-Strike signs in as, or move it out of the server's folder, then try again.").arg("path", &path).en());
    }
    if let Some(mb) = said("@@SPACE ").or_else(|| out.contains("No space left on device").then(|| "500".to_string())) {
        return Some(crate::i18n::Msg::new("remote.diskFull", "The machine's disk is too full for the update, so nothing was changed. Free about {{mb}} MB there, then press Update now.").arg("mb", &mb).en());
    }
    ["sudo: a password is required", "sudo: a terminal is required", "is not in the sudoers", "is not allowed to execute", "sudo: command not found", "sudo: not found"].iter().any(|s| out.contains(s)).then(|| {
        crate::i18n::Msg::new("remote.needsSudo", "The user Loner-Strike signs in as can't use sudo without a password on the machine any more, which it could when the server was set up. Give it that back (or sign in as root), then try again.").en()
    })
}

/// Why a machine can't keep what an update changes: it goes in without, as before 1.2
pub fn unkept(out: &str) -> Option<String> {
    out.lines().find_map(|l| l.trim().strip_prefix("@@UNKEPT ").map(String::from))
}

/// On a Linux server's machine, before its update there: what that changes (the server's programs,
/// the game folder's own files, its dlls and addons; not its data, logs, bans or admins) in one
/// archive, complete or not there at all. While it's there the update isn't in: the server doesn't
/// start (service_sh) until it's put back. Removing it is what makes the update final.
pub fn update_keep_sh(id: &str, game: &str) -> String {
    let inner = format!(
        "set -e -o pipefail; {sudo}; {links}; \
         if [ ! -x /usr/bin/python3 ]; then echo '@@UNKEPT it has no /usr/bin/python3'; exit 6; fi; \
         v=$(systemctl --version | sed -n '1s/[^0-9]*\\([0-9][0-9]*\\).*/\\1/p'); \
         if [ \"${{v:-0}}\" -lt 232 ] || [ \"$(systemctl show -p NoNewPrivileges --value {unit}.service)\" != yes ] || [ ! -x /usr/local/bin/lsputback ]; then echo \"@@UNKEPT its systemd ($v) can't put it back safely\"; exit 6; fi; \
         sudo -n install -d -m 711 -o root -g root {UPDATE_DIR}; t={tar}; cd \"$HOME\"/{dir}; sudo -n rm -f \"$t\" \"$t.part\"; \
         sudo -n install -m 640 -o root -g \"$(id -g)\" /dev/null \"$t.part\"; \
         /usr/local/bin/lsputback keep \"$(pwd -P)\" {game} {UPDATE_DIR} | gzip -1 | sudo -n tee \"$t.part\" >/dev/null || {{ sudo -n rm -f \"$t.part\"; exit 6; }}; \
         sync; sudo -n mv -f \"$t.part\" \"$t\"; sync",
        game = shell_quote(game),
        sudo = SUDO_SH,
        links = links_sh(id),
        unit = put_back_unit(id),
        tar = update_tar(id),
        dir = shell_quote(&server_dir(id))
    );
    format!("flock -w 240 {} bash -c {}", setup_lock(id), shell_quote(&inner))
}

/// ... put back, if it isn't final: by its unit, in the game's sandbox. It's done only once the
/// archive is gone, which the unit does after all of it is back (safe to do again until then).
pub fn update_put_back_sh(id: &str) -> String {
    let inner = format!(
        "{sudo}; t={tar}; if [ -e \"$t\" ]; then sudo -n systemctl start {unit}.service; fi; \
         if [ -e \"$t\" ]; then sudo -n journalctl -u {unit}.service -n 8 --no-pager -o cat; exit 1; fi",
        sudo = SUDO_SH,
        tar = update_tar(id),
        unit = put_back_unit(id)
    );
    format!("flock -w 240 {} bash -c {}", setup_lock(id), shell_quote(&inner))
}

/// ... or final: the update is in
pub fn update_final_sh(id: &str) -> String {
    let inner = format!("{SUDO_SH}; sync; sudo -n rm -f {tar}; [ ! -e {tar} ]", tar = update_tar(id));
    format!("bash -c {}", shell_quote(&inner))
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
    let (code, out) = exec(r, "/usr/local/sbin/lonerstrike-logs")?;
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
    env.join(" ")
}

#[cfg(test)]
mod tests {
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

    /// A folder of its own for a test, with the machine's scripts in it
    #[cfg(unix)]
    fn machine(name: &str) -> Option<(PathBuf, PathBuf)> {
        let home = std::env::temp_dir().join(format!("ls-machine-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join(server_dir("x")).join("cstrike/dlls")).unwrap();
        // (as the machine sees it: no link on the way to it, as /tmp has on a Mac)
        let home = std::fs::canonicalize(home).unwrap();
        std::fs::write(home.join("lsputback"), PUT_BACK_PY).unwrap();
        let python = std::process::Command::new("python3").arg("--version").output().is_ok_and(|o| o.status.success());
        python.then(|| (home.clone(), home.join(server_dir("x"))))
    }

    /// What's put back goes in the server's folder or nowhere: a link planted there, in place of a
    /// folder, a file or the temporary file, never sends it anywhere else
    #[cfg(unix)]
    #[test]
    fn putting_back_never_follows_a_link() {
        use std::os::unix::fs::symlink;
        let Some((home, srv)) = machine("links") else { return };
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        std::fs::write(home.join(".ssh/key"), "mine").unwrap();
        std::fs::write(srv.join("cstrike/dlls/key"), "old").unwrap();
        std::fs::write(srv.join("engine.so"), "old").unwrap();
        let tar = home.join("kept.tar");
        keep(&home, &srv, &tar);
        let run = || back(&home, &tar, &srv);
        let safe = || std::fs::read_to_string(home.join(".ssh/key")).unwrap() == "mine" && std::fs::read_dir(home.join(".ssh")).unwrap().count() == 1;
        let text = |f: &str| std::fs::read_to_string(srv.join(f)).unwrap();
        std::fs::write(srv.join("engine.so"), "new").unwrap();
        // in place of a folder: refused, and said where
        std::fs::rename(srv.join("cstrike/dlls"), home.join("aside")).unwrap();
        symlink(home.join(".ssh"), srv.join("cstrike/dlls")).unwrap();
        let o = run();
        assert!(!o.status.success() && safe());
        assert!(refused(&String::from_utf8_lossy(&o.stderr)).unwrap().contains("cstrike/dlls"));
        // ... of a folder further up
        std::fs::remove_file(srv.join("cstrike/dlls")).unwrap();
        std::fs::remove_dir(srv.join("cstrike")).unwrap();
        symlink(&home, srv.join("cstrike")).unwrap();
        assert!(!run().status.success() && safe() && !home.join("dlls").exists());
        std::fs::remove_file(srv.join("cstrike")).unwrap();
        // ... of the file, or the temporary one: the link is replaced
        std::fs::create_dir_all(srv.join("cstrike/dlls")).unwrap();
        for f in ["key", ".lsputback.tmp"] {
            symlink(home.join(".ssh/key"), srv.join("cstrike/dlls").join(f)).unwrap();
        }
        assert!(run().status.success() && safe());
        assert!(text("cstrike/dlls/key") == "old" && text("engine.so") == "old" && !srv.join("cstrike/dlls/.lsputback.tmp").exists());
        assert!(!std::fs::symlink_metadata(srv.join("cstrike/dlls/key")).unwrap().file_type().is_symlink());
        // again: the same. The server's folder itself replaced by a link: refused
        assert!(run().status.success());
        std::fs::rename(&srv, home.join("moved")).unwrap();
        symlink(home.join(".ssh"), &srv).unwrap();
        assert!(!run().status.success() && safe());
        // an archive with a link, or a way out, in it
        std::fs::remove_file(&srv).unwrap();
        std::fs::create_dir_all(&srv).unwrap();
        for (kind, name) in [(tar::EntryType::Symlink, "a"), (tar::EntryType::Regular, "../../../.ssh/b")] {
            let mut h = tar::Header::new_gnu();
            h.set_size(0);
            h.set_mode(0o644);
            h.set_entry_type(kind);
            let raw = h.as_gnu_mut().unwrap();
            raw.name[..name.len()].copy_from_slice(name.as_bytes());
            raw.linkname[..1].copy_from_slice(b"/");
            h.set_cksum();
            let mut b = tar::Builder::new(std::fs::File::create(&tar).unwrap());
            b.append(&h, &b""[..]).unwrap();
            b.finish().unwrap();
            assert!(!run().status.success() && safe() && !srv.join("a").exists());
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(unix)]
    fn keep(home: &Path, srv: &Path, tar: &Path) {
        let o = std::process::Command::new("python3").args(["-I", "-S"]).arg(home.join("lsputback")).arg("keep").arg(srv).arg("cstrike").arg(home).output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        std::fs::write(tar, o.stdout).unwrap();
    }

    #[cfg(unix)]
    fn back(home: &Path, tar: &Path, srv: &Path) -> std::process::Output {
        std::process::Command::new("python3").args(["-I", "-S"]).arg(home.join("lsputback")).arg("back").arg(tar).arg(srv).output().unwrap()
    }

    /// An ordinary update kept and put back: what it changed is as it was, the server's own data
    /// stays, and the owner's links to another disk (a folder, a file, the whole server) are still that
    #[cfg(unix)]
    #[test]
    fn an_owners_own_links_are_kept() {
        use std::os::unix::fs::symlink;
        let Some((home, at)) = machine("owner") else { return };
        let disk = home.join("disk");
        std::fs::create_dir_all(&disk).unwrap();
        std::fs::rename(&at, disk.join("server")).unwrap();
        symlink(disk.join("server"), &at).unwrap();
        // (as the unit has it: where it really is)
        let srv = std::fs::canonicalize(&at).unwrap();
        for d in ["cstrike/addons/amxmodx/data", "cstrike/addons/amxmodx/configs"] {
            std::fs::create_dir_all(srv.join(d)).unwrap();
        }
        let update = ["engine.so", "cstrike/liblist.gam", "cstrike/dlls/cs.so", "cstrike/addons/amxmodx/x.amxx"];
        let own = ["cstrike/banned.cfg", "cstrike/addons/amxmodx/data/stats.json", "cstrike/addons/amxmodx/configs/users.ini"];
        let put = |t: &str| update.iter().chain(&own).for_each(|f| std::fs::write(srv.join(f), t).unwrap());
        put("old");
        std::fs::rename(srv.join("cstrike/dlls"), disk.join("dlls")).unwrap();
        symlink(disk.join("dlls"), srv.join("cstrike/dlls")).unwrap();
        std::fs::rename(srv.join("cstrike/liblist.gam"), disk.join("liblist")).unwrap();
        symlink(disk.join("liblist"), srv.join("cstrike/liblist.gam")).unwrap();
        let tar = home.join("kept.tar");
        keep(&home, &srv, &tar);
        // (the update puts a file in place of the link)
        std::fs::remove_file(srv.join("cstrike/liblist.gam")).unwrap();
        put("new");
        for _ in 0..2 {
            let o = back(&home, &tar, &srv);
            assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
            let text = |f: &str| std::fs::read_to_string(srv.join(f)).unwrap();
            assert!(update.iter().all(|f| text(f) == "old") && own.iter().all(|f| text(f) == "new"));
            for l in ["cstrike/dlls", "cstrike/liblist.gam"] {
                assert!(std::fs::symlink_metadata(srv.join(l)).unwrap().file_type().is_symlink(), "{l}");
            }
        }
        let o = std::process::Command::new("sh").arg("-c").arg(links_sh("x")).env("HOME", &home).output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
        let _ = std::fs::remove_dir_all(&home);
    }

    /// Python on the machine never loads anything from the user's folders or where it's run
    #[cfg(unix)]
    #[test]
    fn the_machines_python_is_isolated() {
        let svc = service_sh_for("x", "cstrike", &["-game".to_string(), "cstrike".to_string()], "", true);
        let first: Vec<&str> = svc.lines().filter(|l| l.starts_with("#!") && l.contains("python")).collect();
        assert!(first.len() >= 6 && first.iter().all(|l| *l == "#!/usr/bin/python3 -IS"), "{first:?}");
        assert!(links_sh("x").contains("/usr/bin/python3 -I -S -c "));
        let Some((home, srv)) = machine("planted") else { return };
        // planted modules where it's run, in PYTHONPATH and beside the script
        for m in ["os", "json", "tarfile", "stat", "sitecustomize", "usercustomize"] {
            for d in [&home, &srv] {
                std::fs::write(d.join(format!("{m}.py")), format!("open({:?}, 'w').write('ran')\n", home.join("ran").to_string_lossy())).unwrap();
            }
        }
        for sh in [links_sh("x"), format!("{PYTHON} {} keep {} cstrike {}", home.join("lsputback").display(), srv.display(), home.display())] {
            let o = std::process::Command::new("sh").arg("-c").arg(&sh).current_dir(&srv).env("HOME", &home).env("PYTHONPATH", &srv).env("PYTHONUSERBASE", &home).output().unwrap();
            assert!(o.status.success() && !home.join("ran").exists(), "{}", String::from_utf8_lossy(&o.stderr));
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    /// What stops an update says what to do; what only makes it less safe doesn't stop it
    #[test]
    fn every_refusal_says_what_to_do() {
        assert!(refused("x\n@@UNREAD loner-strike/servers/x/cstrike/b\n").unwrap().contains("servers/x/cstrike/b"));
        assert!(refused("@@SPACE 340\n").unwrap().contains("340 MB") && refused("tee: x: No space left on device").unwrap().contains("too full"));
        for s in ["sudo: a password is required", "cs is not in the sudoers file.", "bash: sudo: command not found"] {
            assert!(refused(s).unwrap().contains("sudo without a password"), "{s}");
        }
        assert!(refused("@@UNKEPT it has no /usr/bin/python3\n").is_none());
        assert_eq!(unkept("a\n@@UNKEPT it has no /usr/bin/python3\n").as_deref(), Some("it has no /usr/bin/python3"));
        assert!(links_sh("x").starts_with("if [ -x /usr/bin/python3 ]; then ") && links_sh("x").ends_with("; fi"));
    }

    /// Nothing is written in a server's folder with a link to what its game may not touch; an
    /// owner's own links are fine
    #[cfg(unix)]
    #[test]
    fn links_out_of_a_servers_folder_are_found() {
        use std::os::unix::fs::symlink;
        assert!(protected().contains(&".ssh") && protected().contains(&"loner-strike/control") && protected().contains(&".bashrc"));
        let Some((home, srv)) = machine("guard") else { return };
        for d in [".ssh", "maps", "loner-strike/control"] {
            std::fs::create_dir_all(home.join(d)).unwrap();
        }
        let check = || std::process::Command::new("sh").arg("-c").arg(links_sh("x")).env("HOME", &home).output().unwrap();
        symlink(home.join("maps"), srv.join("cstrike/maps")).unwrap();
        symlink("dlls", srv.join("cstrike/inside")).unwrap();
        let o = check();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        // (one that isn't there yet, one to a folder above, and through another link, too)
        symlink(home.join(".ssh"), home.join("maps/hop")).unwrap();
        for to in [home.join(".ssh"), home.join(".bashrc"), home.join("loner-strike"), home.clone(), home.join("maps/hop")] {
            let l = srv.join("cstrike/dlls/planted");
            symlink(&to, &l).unwrap();
            let o = check();
            assert!(!o.status.success() && refused(&String::from_utf8_lossy(&o.stdout)).unwrap().contains("cstrike/dlls/planted"), "{}", to.display());
            std::fs::remove_file(&l).unwrap();
        }
        assert!(check().status.success());
        // a folder that can't be looked in is said (root can look in all of them)
        use std::os::unix::fs::PermissionsExt;
        let dlls = srv.join("cstrike/dlls");
        std::fs::set_permissions(&dlls, std::fs::Permissions::from_mode(0o300)).unwrap();
        if std::fs::read_dir(&dlls).is_err() {
            let o = check();
            assert!(!o.status.success() && refused(&String::from_utf8_lossy(&o.stdout)).unwrap().contains("servers/x/cstrike/dlls"));
        }
        std::fs::set_permissions(&dlls, std::fs::Permissions::from_mode(0o755)).unwrap();
        // the whole server on another disk is fine, in a protected place isn't
        std::fs::rename(&srv, home.join("moved")).unwrap();
        symlink(home.join("moved"), &srv).unwrap();
        assert!(check().status.success());
        std::fs::remove_file(&srv).unwrap();
        symlink(home.join(".ssh"), &srv).unwrap();
        assert!(!check().status.success(), "the folder itself");
        let _ = std::fs::remove_dir_all(&home);
    }

    /// The put-back runs in the game's sandbox, from an archive only root can change; the game
    /// doesn't start while it's there, and it only goes once everything is back
    #[test]
    fn an_update_is_put_back_in_the_sandbox() {
        let svc = service_sh_for("x", "cstrike", &["-game".to_string(), "cstrike".to_string()], "", false);
        let at = |t: &str| svc.find(t).unwrap_or_else(|| panic!("{t}"));
        let back = &svc[at("/etc/systemd/system/lonerstrike-x-putback.service")..at("/etc/systemd/system/lonerstrike-x.service")];
        assert!(back.contains(SANDBOX) && back.contains("Type=oneshot\n") && back.contains("User=$(whoami)\n"));
        let (go, gone) = (back.find("ExecStart=/usr/local/bin/lsputback back /var/lib/lonerstrike/update-x.tar $(readlink -f \"$SRV\")\n").unwrap(), back.find("ExecStartPost=+/bin/rm -f /var/lib/lonerstrike/update-x.tar\n").unwrap());
        assert!(go < gone && back.matches("ExecStart").count() == 2);
        let game = &svc[at("Description=Loner-Strike server x\n")..at("lsctl:")];
        for l in ["ExecCondition", "ExecStartPre"] {
            let check = game.find(&format!("{l}=/bin/sh -c 'if [ -e /var/lib/lonerstrike/update-x.tar ]; then echo \"Not started")).unwrap();
            assert!(check < game.find("ExecStart=$SRV").unwrap(), "{l}");
        }
        assert!(game.contains("After=network-online.target lonerstrike-x-putback.service\n") && svc.contains("<<'LSPUTBACK'\n#!/usr/bin/python3 -IS\n"));
        assert!(server_units("x").contains(&put_back_unit("x")), "removed with the server");
        // over SSH it's only ever the unit's: nothing is unpacked there
        let sh = update_put_back_sh("x");
        assert!(sh.contains("systemctl start lonerstrike-x-putback.service") && !sh.contains("tar x") && !sh.contains("rm -f"));
        // kept as root, after the folder is checked and the machine can put it back
        let keep = update_keep_sh("x", "cstrike");
        let pos = |t: &str| keep.find(t).unwrap_or_else(|| panic!("{t}"));
        assert!(pos("@@UNREAD") < pos("@@UNKEPT its systemd") && pos("@@UNKEPT its systemd") < pos("install -d -m 711 -o root") && pos("sudo -n tee") < pos("sudo -n mv -f"));
        assert!(refused("fine").is_none());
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
}
