//! The app's model downloads in one place: the download icon in the top bar, its panel and
//! Settings › Downloads & features (2.0 onboarding).
//!
//! Every big download for this computer (AI Conversation's models and llama.cpp, the order model,
//! the speech model, the bot voice pack and the live lines voice model, ffmpeg) goes through `fetch`:
//!
//! - **Resumable.** What's downloaded so far stays in `<file>.part`; a dropped connection, a pause
//!   or the app closing carries on from there (an HTTP Range request; a server that won't resume
//!   starts it over). The checksum is worked out as it goes and checked at the end.
//! - **Never stuck.** A connection that sends nothing for `STALL` (a stalled server, a network that
//!   went away without a word) is dropped and the download carries on from what it has, with the same
//!   tries as a dropped one. There's no limit on the whole: a slow line that keeps sending finishes.
//! - **Pause.** The panel's Pause (one, or all) closes the connection and waits; Resume reconnects.
//! - **Cancel.** Removing a model cancels its download (`cancel`): the transfer stops at its next
//!   step, its `.part` is deleted and it never puts the file back afterwards. A download that's
//!   part of a feature's whole (`fetch_part`: the live lines voice model's two files) can also be
//!   cancelled from the panel, by the feature's own cancel (`cancel_whole`).
//! - **One name, one size.** The files of one feature's download show as that one download: its
//!   name, its whole size and how far the whole is (`Part`), paused and resumed as one.
//! - **Disk space.** Before it starts, the space it needs plus `SPARE` has to be free where it goes;
//!   while it runs, less than what's left plus `SPARE_RUNNING` pauses it. Either way it waits with
//!   the reason shown ("low on space") and carries on by itself once there's room.
//!
//! What each feature wants downloaded is kept in settings (`downloads_wanted`): a download that
//! didn't finish (the app closed, the connection dropped) is started again by `watch` while the app
//! is open, and never at login: the app has no background part.

use crate::app_api::{edit_settings, load_settings};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Free space a download leaves before it starts.
pub const SPARE: u64 = 1024 * 1024 * 1024;
/// Free space below which a running download pauses (what's left to download plus this).
pub const SPARE_RUNNING: u64 = 256 * 1024 * 1024;
/// Nothing we download comes close; this only stops a runaway download.
const MAX_BYTES: u64 = 5 * 1024 * 1024 * 1024;
/// A dropped connection is tried again this many times in a row (a little apart) before it stops.
const WAITS: [u64; 5] = [2, 5, 10, 20, 40];
/// No bytes for this long (or no answer to the request): the connection is dropped and tried again from
/// where it was. (Short in tests.)
pub const STALL: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 90 });

/// The downloads' client. Its timeout is reqwest's blocking one at the client's level: the most each
/// wait may take (for the answer, then for each read, which returns whatever has come), so it's a
/// no-progress limit, not a deadline for the whole file. (A request's own .timeout() would also be a
/// deadline for the whole body.)
fn client() -> &'static reqwest::blocking::Client {
    static CLIENT: std::sync::OnceLock<reqwest::blocking::Client> = std::sync::OnceLock::new();
    CLIENT.get_or_init(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
        reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .tcp_keepalive(Duration::from_secs(30))
            .timeout(STALL)
            // (SEC-L2: redirects as every app client takes them, never down to http:// nor to this
            // computer or the local network, by address or by name)
            .redirect(crate::sys::redirect_policy())
            .dns_resolver(crate::sys::redirect_dns())
            .build()
            .expect("https client")
    })
}
/// How often a running download looks at the free space (bytes written between checks).
const SPACE_EVERY: u64 = 32 * 1024 * 1024;

/// Why a download is waiting
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Wait {
    /// paused from the panel
    Paused,
    /// not enough free space: it needs `need` bytes free where it goes, there are `free`
    Space { need: u64, free: u64, place: String },
    /// the connection dropped: trying again
    Retrying,
}

#[derive(Clone, Debug, Serialize)]
pub struct Item {
    /// the file's name (one download per file)
    pub id: String,
    /// what it is, for people ("the order model")
    pub label: String,
    pub got: u64,
    /// 0 until the server says
    pub total: u64,
    pub wait: Option<Wait>,
    /// one file of a feature's whole download (fetch_part): the feature's key ("live"), what the
    /// whole's earlier files came to, and the whole's size
    pub whole: Option<(String, u64, u64)>,
}

/// A file that's one part of a feature's download (the live lines voice model's talker and
/// codec): shown, paused and cancelled as that one download
pub struct Part<'a> {
    /// the feature's key, as `want` has it ("live"): the panel's id for the whole
    pub key: &'a str,
    /// the whole's name for people ("the live lines voice model")
    pub label: &'a str,
    /// what the files before this one came to
    pub before: u64,
    /// the whole's size
    pub whole: u64,
    /// the feature's own cancel (it stops every part, deletes them, and turns the feature off)
    pub cancel: Option<fn() -> Result<(), String>>,
}

struct Registry {
    items: Vec<Item>,
    /// paused from the panel (by id), or all of them
    paused: Vec<String>,
    all_paused: bool,
    /// cancelled (by id): the download going stops and deletes its part, and a fetch of the same
    /// file that was waiting behind it gives up too. Cleared when a new fetch of that file starts.
    cancelled: Vec<String>,
    /// each whole's own cancel (Part::cancel), by its key
    cancels: Vec<(String, fn() -> Result<(), String>)>,
}

static REG: Mutex<Registry> = Mutex::new(Registry { items: Vec::new(), paused: Vec::new(), all_paused: false, cancelled: Vec::new(), cancels: Vec::new() });

/// What a cancelled download returns (`is_cancelled` tells it apart).
pub const CANCELLED: &str = "cancelled";

/// The error is a cancel (the model was removed), not a failure to report.
pub fn is_cancelled(e: &str) -> bool {
    e == CANCELLED
}

fn with<T>(f: impl FnOnce(&mut Registry) -> T) -> T {
    f(&mut REG.lock().unwrap_or_else(|e| e.into_inner()))
}

fn set(id: &str, f: impl FnOnce(&mut Item)) {
    with(|r| {
        if let Some(i) = r.items.iter_mut().find(|i| i.id == id) {
            f(i);
        }
    });
}

/// Paused: all of them, this file, or the whole it's part of (which stays paused from one of its
/// files to the next)
fn paused(id: &str) -> bool {
    with(|r| {
        let key = r.items.iter().find(|i| i.id == id).and_then(|i| i.whole.as_ref().map(|w| w.0.clone()));
        r.all_paused || r.paused.iter().any(|p| p == id || Some(p) == key.as_ref())
    })
}

/// Why a feature's whole download (its key) waits now: paused, short of space or reconnecting.
/// None while it goes (or between its files).
pub fn whole_wait(key: &str) -> Option<Wait> {
    with(|r| {
        let item = r.items.iter().find(|i| i.whole.as_ref().is_some_and(|w| w.0 == key));
        match item {
            Some(i) => i.wait.clone().or_else(|| (r.all_paused || r.paused.iter().any(|p| p == key)).then_some(Wait::Paused)),
            None => None,
        }
    })
}

/// A feature's whole download is over (here, failed or cancelled): a pause of it isn't kept for
/// the next one, and the panel offers no cancel for it any more.
pub fn whole_ended(key: &str) {
    with(|r| {
        r.paused.retain(|p| p != key);
        r.cancels.retain(|(k, _)| k != key);
    });
}

/// Cancels a feature's whole download (the panel's Cancel) with the feature's own cancel. Err:
/// nothing by that id can be cancelled here, or the feature's cancel failed.
pub fn cancel_whole(key: &str) -> Result<(), String> {
    let Some(f) = with(|r| r.cancels.iter().find(|(k, _)| k == key).map(|(_, f)| *f)) else {
        return Err(crate::i18n::Msg::new("downloads.cantCancel", "That download can't be canceled here.").en());
    };
    f()?;
    whole_ended(key);
    Ok(())
}

fn cancelled(id: &str) -> bool {
    with(|r| r.cancelled.iter().any(|c| c == id))
}

/// The id a download of `dest` goes by (its file's name).
fn id_of(dest: &Path) -> Option<String> {
    dest.file_name().map(|n| n.to_string_lossy().to_string())
}

/// Where the download of `dest` keeps what it has so far ("<file>.part").
pub fn part_path(dest: &Path) -> PathBuf {
    dest.with_extension(format!("{}.part", dest.extension().and_then(|e| e.to_str()).unwrap_or("dl")))
}

/// Cancels the download of `dest`, if one is going (or waiting to start), waits up to `within` for
/// it to stop, then deletes its part (also one an earlier run left). Err when it's still going
/// after that (a connection that sends nothing ends within `STALL`), or the part can't be deleted.
pub fn cancel(dest: &Path, within: Duration) -> Result<(), String> {
    let Some(id) = id_of(dest) else { return Ok(()) };
    with(|r| {
        if r.items.iter().any(|i| i.id == id) && !r.cancelled.contains(&id) {
            r.cancelled.push(id.clone());
        }
    });
    let until = Instant::now() + within;
    while with(|r| r.items.iter().any(|i| i.id == id)) {
        if Instant::now() >= until {
            return Err(crate::i18n::Msg::new("downloads.stillStopping", "The download of {{what}} is still stopping. Try again in a minute.").arg("what", &id).en());
        }
        std::thread::sleep(Duration::from_millis(if cfg!(test) { 20 } else { 200 }));
    }
    match std::fs::remove_file(part_path(dest)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", part_path(dest).display())),
        _ => Ok(()),
    }
}
/// Takes the item off the list when the download ends, however it ends.
struct Listed(String);
impl Drop for Listed {
    fn drop(&mut self) {
        let id = self.0.clone();
        with(|r| {
            r.items.retain(|i| i.id != id);
            r.paused.retain(|p| *p != id);
            if r.items.is_empty() {
                r.all_paused = false;
            }
        });
    }
}

/// The downloads going now.
pub fn list() -> Vec<Item> {
    with(|r| r.items.clone())
}

/// Pauses one download (`id`), or every one (None).
pub fn pause(id: Option<&str>) {
    with(|r| match id {
        Some(id) => {
            if !r.paused.iter().any(|p| p == id) {
                r.paused.push(id.to_string());
            }
        }
        None => r.all_paused = true,
    });
}

/// Resumes one download (`id`), or every one (None).
pub fn resume(id: Option<&str>) {
    with(|r| match id {
        Some(id) => {
            r.paused.retain(|p| p != id);
        }
        None => {
            r.all_paused = false;
            r.paused.clear();
        }
    });
}

/// What the panel shows: each download, how far, and why one waits. A file that's part of a
/// feature's whole shows as the whole: its key as the id (Pause and Cancel act on the whole), its
/// name, the whole's size and how far the whole is.
pub fn status() -> Value {
    let items: Vec<Item> = list()
        .into_iter()
        .map(|mut i| {
            if let Some((key, before, whole)) = i.whole.clone() {
                i.id = key;
                i.got += before;
                if whole > 0 {
                    i.total = whole;
                }
            }
            i
        })
        .collect();
    let (got, total) = items.iter().fold((0u64, 0u64), |(g, t), i| (g + i.got, t + i.total.max(i.got)));
    let (all_paused, cancels) = with(|r| (r.all_paused, r.cancels.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>()));
    json!({
        "items": items.iter().map(|i| json!({
            "id": i.id, "label": i.label, "got": i.got, "total": i.total,
            "percent": if i.total > 0 { Some((i.got * 100 / i.total).min(100)) } else { None },
            "wait": i.wait,
            // the feature it's part of ("live"), and whether the panel can cancel it
            "key": i.whole.as_ref().map(|w| w.0.clone()),
            "cancel": i.whole.as_ref().is_some_and(|w| cancels.contains(&w.0)),
        })).collect::<Vec<_>>(),
        "percent": if total > 0 { Some((got * 100 / total).min(100)) } else { None },
        "all_paused": all_paused,
        // (what's still wanted, going or waiting to try again: the icon shows while there's any)
        "wanted": load_settings().downloads_wanted.iter().map(|w| w.key.clone()).collect::<Vec<_>>(),
    })
}

fn hex(h: Sha256) -> String {
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Where `p` is, for people: its drive or volume ("C:", "/").
pub fn place_of(p: &Path) -> String {
    #[cfg(windows)]
    {
        if let Some(std::path::Component::Prefix(x)) = p.components().next() {
            return x.as_os_str().to_string_lossy().to_string();
        }
    }
    let _ = p;
    "this computer".to_string()
}

/// Free space where `dir` is (None: unknown, and nothing is held up for it).
pub fn free_at(dir: &Path) -> Option<u64> {
    if let Some(v) = std::env::var_os("LONER_STRIKE_FAKE_FREE") {
        // (tests and screenshots: a disk with this many bytes free)
        return v.to_str().and_then(|s| s.parse().ok());
    }
    crate::backup::free_space(dir)
}

/// The space check: Some(the wait) when `left` bytes and `spare` don't fit where `dir` is.
pub fn short_of_space(dir: &Path, left: u64, spare: u64) -> Option<Wait> {
    let free = free_at(dir)?;
    let need = left.saturating_add(spare);
    (free < need).then(|| Wait::Space { need, free, place: place_of(dir) })
}

/// The reason, for people ("Needs 3.3 GB free on C:, there's 1.1 GB").
pub fn space_text(w: &Wait) -> String {
    match w {
        Wait::Space { need, free, place } => crate::i18n::Msg::new("downloads.lowOnSpace", "Low on space: this needs {{need}} free on {{place}}, there's {{free}}. Free some space and it carries on by itself.")
            .arg("need", gb(*need))
            .arg("free", gb(*free))
            .arg("place", place)
            .en(),
        Wait::Paused => "Paused".into(),
        Wait::Retrying => crate::i18n::Msg::new("downloads.tryingAgain", "Trying again").en(),
    }
}

pub fn gb(b: u64) -> String {
    if b >= 1_000_000_000 {
        format!("{:.1} GB", b as f64 / 1e9)
    } else {
        format!("{} MB", (b as f64 / 1e6).round() as u64)
    }
}

/// Waits while it's paused or short of space (`left`: bytes still to come). Err(CANCELLED): it was
/// cancelled meanwhile.
fn hold(id: &str, dir: &Path, left: u64, spare: u64) -> Result<(), String> {
    let mut waited = false;
    loop {
        if cancelled(id) {
            return Err(CANCELLED.into());
        }
        let w = if paused(id) { Some(Wait::Paused) } else { short_of_space(dir, left, spare) };
        match w {
            None => break,
            Some(w) => {
                set(id, |i| i.wait = Some(w));
                waited = true;
                std::thread::sleep(Duration::from_millis(if cfg!(test) { 50 } else { 700 }));
            }
        }
    }
    if waited {
        set(id, |i| i.wait = None);
    }
    Ok(())
}

/// Downloads `url` to `dest`, checked against `sha` (sha256, hex), resumable, pausable and held
/// while the disk is short. `what` names it for people; `progress(bytes so far)`.
pub fn fetch(url: &str, sha: &str, dest: &Path, what: &str, progress: &dyn Fn(u64)) -> Result<(), String> {
    fetch_in(url, sha, dest, what, None, progress)
}

/// `fetch` for one file of a feature's whole download (`part`): shown, paused and cancelled as the
/// whole. `progress` is this file's own bytes so far.
pub fn fetch_part(url: &str, sha: &str, dest: &Path, part: &Part, progress: &dyn Fn(u64)) -> Result<(), String> {
    if let Some(f) = part.cancel {
        with(|r| {
            if !r.cancels.iter().any(|(k, _)| k == part.key) {
                r.cancels.push((part.key.to_string(), f));
            }
        });
    }
    fetch_in(url, sha, dest, part.label, Some(part), progress)
}

fn fetch_in(url: &str, sha: &str, dest: &Path, what: &str, part: Option<&Part>, progress: &dyn Fn(u64)) -> Result<(), String> {
    let dir = dest.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&dir).map_err(|e| crate::i18n::Msg::new("smartchat.runtime.couldntMakeFolderWhy", "Couldn't make the folder for {{what}} ({{reason}}).").arg("what", &what).arg("reason", &e).en())?;
    let id = id_of(dest).unwrap_or_else(|| what.to_string());
    // (the same file asked twice at once: the second waits for the first, then finds it there; a
    // first one that was cancelled takes the waiting one with it)
    let mut waited = false;
    loop {
        let fresh = with(|r| {
            let gone = r.cancelled.contains(&id);
            if r.items.iter().any(|i| i.id == id) {
                if gone { Some(false) } else { None }
            } else if waited && gone {
                Some(false)
            } else {
                r.cancelled.retain(|c| *c != id);
                r.items.push(Item { id: id.clone(), label: what.to_string(), got: 0, total: 0, wait: None, whole: part.map(|p| (p.key.to_string(), p.before, p.whole)) });
                Some(true)
            }
        });
        match fresh {
            Some(true) => break,
            Some(false) => return Err(CANCELLED.into()),
            None => {}
        }
        waited = true;
        std::thread::sleep(Duration::from_millis(500));
    }
    let _listed = Listed(id.clone());
    if dest.is_file() && crate::setup::fetch::sha256(dest).map(|h| h.eq_ignore_ascii_case(sha)).unwrap_or(false) {
        return Ok(());
    }
    let part = part_path(dest);
    // (cancelled: what it has is deleted, and the file never goes in place)
    fn gone(part: &Path) -> Result<(), String> {
        let _ = std::fs::remove_file(part);
        Err(CANCELLED.into())
    }
    let fail = |e: String| crate::i18n::Msg::new("downloads.couldntDownload", "Couldn't download {{what}} ({{reason}}). It tries again by itself while Loner-Strike is open.").arg("what", &what).arg("reason", &e).en();
    // what an earlier try left: hashed again so the checksum carries on from there
    let mut h = Sha256::new();
    let mut have: u64 = 0;
    if let Ok(mut f) = std::fs::File::open(&part) {
        let mut buf = vec![0u8; 1 << 20];
        loop {
            match f.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    h.update(&buf[..n]);
                    have += n as u64;
                }
                Err(_) => {
                    h = Sha256::new();
                    have = 0;
                    break;
                }
            }
        }
    }
    let mut total: u64 = 0;
    let mut tries = 0usize;
    // (a full disk that the space check doesn't see: tried again a little apart, like a dropped connection)
    let mut full_tries = 0usize;
    'connect: loop {
        if hold(&id, &dir, total.saturating_sub(have), SPARE_RUNNING).is_err() {
            return gone(&part);
        }
        set(&id, |i| i.got = have);
        // (no request timeout: STALL, the client's, is the limit, client())
        let mut req = client().get(url).header("User-Agent", "Loner-Strike/0.1");
        if have > 0 {
            req = req.header("Range", format!("bytes={have}-"));
        }
        let mut resp = match req.send() {
            Ok(r) if r.status().is_server_error() || r.status().as_u16() == 429 => {
                if tries < WAITS.len() {
                    if retry(&id, tries).is_err() {
                        return gone(&part);
                    }
                    tries += 1;
                    continue 'connect;
                }
                return Err(fail(format!("the server answered {}", r.status())));
            }
            Ok(r) => r,
            Err(e) => {
                if tries < WAITS.len() {
                    if retry(&id, tries).is_err() {
                        return gone(&part);
                    }
                    tries += 1;
                    continue 'connect;
                }
                return Err(fail(if e.is_connect() { "couldn't connect".into() } else { e.to_string() }));
            }
        };
        // (all of it was already here)
        if have > 0 && resp.status().as_u16() == 416 {
            break 'connect;
        }
        if !resp.status().is_success() {
            return Err(fail(format!("the server answered {}", resp.status())));
        }
        let resumed = have > 0 && resp.status().as_u16() == 206;
        if !resumed {
            have = 0;
            h = Sha256::new();
        }
        total = resp.content_length().map(|n| n + have).unwrap_or(total);
        set(&id, |i| {
            i.total = total;
            i.got = have;
        });
        // the space it needs, before it writes anything (the first time with the whole spare)
        if hold(&id, &dir, total.saturating_sub(have), if have == 0 { SPARE } else { SPARE_RUNNING }).is_err() {
            return gone(&part);
        }
        if paused(&id) {
            continue 'connect;
        }
        let mut out = if resumed { std::fs::OpenOptions::new().append(true).open(&part) } else { std::fs::File::create(&part) }.map_err(|e| fail(e.to_string()))?;
        let mut buf = vec![0u8; 512 * 1024];
        let mut since_check = 0u64;
        loop {
            let n = match resp.read(&mut buf) {
                Ok(0) => break 'connect,
                Ok(n) => n,
                Err(e) => {
                    drop(out);
                    if tries < WAITS.len() {
                        if retry(&id, tries).is_err() {
                            return gone(&part);
                        }
                        tries += 1;
                        continue 'connect;
                    }
                    return Err(fail(e.to_string()));
                }
            };
            if have + n as u64 > MAX_BYTES {
                drop(out);
                let _ = std::fs::remove_file(&part);
                return Err(fail("it's far bigger than expected".into()));
            }
            if let Err(e) = write_chunk(&mut out, &buf[..n]) {
                drop(out);
                // (a full disk: held until there's room, then on from what's saved)
                let _ = std::fs::OpenOptions::new().write(true).open(&part).and_then(|f| f.set_len(have));
                // (the space check sees it: held in hold() until there's room, as long as it takes)
                if short_of_space(&dir, total.saturating_sub(have), SPARE_RUNNING).is_some() {
                    continue 'connect;
                }
                // (out of space the check doesn't see: no inodes left, or a disk it can't measure.
                // Tried again a little apart, then it stops; never a reconnect on every write)
                if is_full(&e) && full_tries < WAITS.len() {
                    if retry(&id, full_tries).is_err() {
                        return gone(&part);
                    }
                    full_tries += 1;
                    continue 'connect;
                }
                return Err(fail(format!("couldn't save it: {e}")));
            }
            h.update(&buf[..n]);
            have += n as u64;
            tries = 0;
            full_tries = 0;
            since_check += n as u64;
            set(&id, |i| i.got = have);
            progress(have);
            if cancelled(&id) {
                drop(out);
                return gone(&part);
            }
            if paused(&id) {
                continue 'connect;
            }
            if since_check >= SPACE_EVERY {
                since_check = 0;
                if short_of_space(&dir, total.saturating_sub(have), SPARE_RUNNING).is_some() {
                    continue 'connect;
                }
            }
        }
    }
    if cancelled(&id) {
        return gone(&part);
    }
    let sum = hex(h);
    if !sum.eq_ignore_ascii_case(sha) {
        let _ = std::fs::remove_file(&part);
        return Err(crate::i18n::Msg::new("smartchat.runtime.downloadIsntFileLoner", "The download of {{what}} isn't the file Loner-Strike expects (it changed upstream), so it wasn't kept.").arg("what", &what).en());
    }
    std::fs::rename(&part, dest).map_err(|e| fail(e.to_string()))
}

/// The wait before another try (Err(CANCELLED): cancelled meanwhile).
fn retry(id: &str, tries: usize) -> Result<(), String> {
    set(id, |i| i.wait = Some(Wait::Retrying));
    let until = Instant::now() + Duration::from_millis(if cfg!(test) { 20 } else { WAITS[tries] * 1000 });
    while Instant::now() < until {
        if cancelled(id) {
            return Err(CANCELLED.into());
        }
        std::thread::sleep(Duration::from_millis(20).min(until.saturating_duration_since(Instant::now())));
    }
    set(id, |i| i.wait = None);
    Ok(())
}

#[cfg(test)]
thread_local! {
    /// (tests) this many of this thread's next writes fail as a full disk would
    static FULL_WRITES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn write_chunk(out: &mut std::fs::File, b: &[u8]) -> std::io::Result<()> {
    #[cfg(test)]
    if FULL_WRITES.with(|n| n.get() > 0 && { n.set(n.get() - 1); true }) {
        return Err(std::io::Error::from_raw_os_error(28));
    }
    out.write_all(b)
}

/// A write that failed because the disk is full (ENOSPC 28 on Unix, ERROR_DISK_FULL 112 on Windows).
fn is_full(e: &std::io::Error) -> bool {
    matches!(e.raw_os_error(), Some(28) | Some(112))
}

// ---- on a Linux server ----------------------------------------------------------------------

/// A Linux machine's shared model files that no server's unit there names any more (another tier's,
/// an older model's, another language's): deleted, so switching doesn't leave gigabytes behind on a
/// small disk. `dir`: the folder as shell words ("$HOME/loner-strike/voice"), `files`: globs in it.
/// Every Loner-Strike unit on the machine is read (servers there can differ), with sudo (units can be
/// root's alone). One downloaded in the last hour stays: another server's setup there may be about to
/// name it.
pub fn prune_unnamed_sh(dir: &str, files: &[&str]) -> String {
    prune_in_sh(dir, files, "/etc/systemd/system")
}

fn prune_in_sh(dir: &str, files: &[&str], units: &str) -> String {
    let globs: Vec<String> = files.iter().map(|g| format!("\"{dir}\"/{g}")).collect();
    format!(
        "# (model files no server's unit names any more)\n\
         for f in {}; do\n  \
           [ -f \"$f\" ] || continue\n  \
           sudo -n grep -qsF -- \"$f\" {units}/lonerstrike-*.service && continue\n  \
           [ -n \"$(find \"$f\" -maxdepth 0 -mmin +60 2>/dev/null)\" ] && rm -f -- \"$f\" || true\n\
         done\n",
        globs.join(" ")
    )
}

// ---- what's wanted, kept between runs --------------------------------------------------

/// A download a feature wants, kept until it's done: what (`key`: "ai:<model id>", "orders",
/// "speech", "live", "pack") and what to switch on when it's here ("play", or a local server's id).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Wanted {
    pub key: String,
    pub turn_on: Vec<String>,
}

/// Remembers that `key` is wanted (and adds `turn_on` to what it switches on).
pub fn want(key: &str, turn_on: &[String]) {
    edit_settings(|s| match s.downloads_wanted.iter_mut().find(|w| w.key == key) {
        Some(w) => {
            for t in turn_on {
                if !w.turn_on.contains(t) {
                    w.turn_on.push(t.clone());
                }
            }
        }
        None => s.downloads_wanted.push(Wanted { key: key.to_string(), turn_on: turn_on.to_vec() }),
    });
}

/// `key` is here, removed, or given up on: not wanted any more.
pub fn done(key: &str) {
    if load_settings().downloads_wanted.iter().any(|w| w.key == key) {
        edit_settings(|s| s.downloads_wanted.retain(|w| w.key != key));
    }
}

/// What each wanted download needs to start it again, and whether it's here already: the features'
/// own (features.rs).
pub type Starter = fn(&Wanted) -> Starting;

pub enum Starting {
    /// it's here: not wanted any more
    Here,
    /// started (or already going)
    Started,
    /// can't be had on this computer (not offered, not built): dropped
    Never,
}

/// While the app is open: the wanted downloads that aren't going are started again, the first time
/// a few seconds after the app opens, then a minute or more apart (longer after each that fails).
pub fn watch(start: Starter) {
    std::thread::spawn(move || {
        let mut tried: BTreeMap<String, (Instant, u32)> = BTreeMap::new();
        std::thread::sleep(Duration::from_secs(8));
        loop {
            for w in load_settings().downloads_wanted {
                let due = tried.get(&w.key).map_or(true, |(at, n)| at.elapsed() >= Duration::from_secs(60 * (1u64 << (*n).min(5))));
                if !due {
                    continue;
                }
                match start(&w) {
                    Starting::Here | Starting::Never => {
                        done(&w.key);
                        tried.remove(&w.key);
                    }
                    Starting::Started => {
                        let n = tried.get(&w.key).map_or(0, |(_, n)| n + 1);
                        tried.insert(w.key.clone(), (Instant::now(), n));
                    }
                }
            }
            std::thread::sleep(Duration::from_secs(20));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    /// A small file server: answers Range, and (if `drop_after`) cuts the first answer off after
    /// that many bytes. Counts the requests.
    fn serve(body: Vec<u8>, drop_after: Option<usize>, slow: bool) -> (String, Arc<AtomicUsize>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file.bin", l.local_addr().unwrap());
        let count = Arc::new(AtomicUsize::new(0));
        let c = count.clone();
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let n = c.fetch_add(1, Ordering::SeqCst);
                let body = body.clone();
                std::thread::spawn(move || {
                    let mut s = s;
                    let mut req = [0u8; 4096];
                    let got = s.read(&mut req).unwrap_or(0);
                    let req = String::from_utf8_lossy(&req[..got]).to_string();
                    let from = req.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("range: bytes=").map(str::to_string)).and_then(|r| r.trim().trim_end_matches('-').parse::<usize>().ok()).unwrap_or(0);
                    let part = &body[from.min(body.len())..];
                    let head = if from > 0 {
                        format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nConnection: close\r\n\r\n", part.len(), from, body.len() - 1, body.len())
                    } else {
                        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", part.len())
                    };
                    let _ = s.write_all(head.as_bytes());
                    let cut = if n == 0 { drop_after.unwrap_or(usize::MAX) } else { usize::MAX };
                    for chunk in part[..part.len().min(cut)].chunks(64 * 1024) {
                        if s.write_all(chunk).is_err() {
                            return;
                        }
                        if slow {
                            std::thread::sleep(Duration::from_millis(15));
                        }
                    }
                });
            }
        });
        (url, count)
    }

    /// A fresh folder for one test (under the system's temp folder)
    pub(crate) fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-downloads-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn body(n: usize) -> (Vec<u8>, String) {
        let b: Vec<u8> = (0..n).map(|i| (i * 7 % 251) as u8).collect();
        let mut h = Sha256::new();
        h.update(&b);
        (b, hex(h))
    }

    /// A server whose first answer stops sending after `stall_after` bytes and keeps the connection open
    /// (a stalled server); later ones answer Range in full. Also stalls before answering at all on the
    /// first request when `stall_after` is 0. Counts the requests.
    fn serve_stalling(body: Vec<u8>, stall_after: usize) -> (String, Arc<AtomicUsize>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/file.bin", l.local_addr().unwrap());
        let count = Arc::new(AtomicUsize::new(0));
        let c = count.clone();
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let n = c.fetch_add(1, Ordering::SeqCst);
                let body = body.clone();
                std::thread::spawn(move || {
                    let mut s = s;
                    let mut req = [0u8; 4096];
                    let got = s.read(&mut req).unwrap_or(0);
                    let req = String::from_utf8_lossy(&req[..got]).to_string();
                    if n == 0 && stall_after == 0 {
                        std::thread::sleep(Duration::from_secs(30));
                        return;
                    }
                    let from = req.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("range: bytes=").map(str::to_string)).and_then(|r| r.trim().trim_end_matches('-').parse::<usize>().ok()).unwrap_or(0);
                    let part = &body[from.min(body.len())..];
                    let head = if from > 0 {
                        format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nConnection: close\r\n\r\n", part.len(), from, body.len() - 1, body.len())
                    } else {
                        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", part.len())
                    };
                    let _ = s.write_all(head.as_bytes());
                    if n == 0 {
                        let _ = s.write_all(&part[..stall_after.min(part.len())]);
                        let _ = s.flush();
                        // (nothing more, and the connection stays open)
                        std::thread::sleep(Duration::from_secs(30));
                        return;
                    }
                    let _ = s.write_all(part);
                });
            }
        });
        (url, count)
    }

    #[test]
    fn a_stalled_connection_is_dropped_and_carries_on() {
        let (b, sha) = body(2 * 1024 * 1024);
        let (url, count) = serve_stalling(b.clone(), 700 * 1024 + 3);
        let dir = scratch("stalled");
        let dest = dir.join("stalled.gguf");
        let at = Instant::now();
        fetch(&url, &sha, &dest, "a test file", &|_| {}).unwrap();
        let took = at.elapsed();
        assert_eq!(std::fs::read(&dest).unwrap(), b);
        assert_eq!(count.load(Ordering::SeqCst), 2, "one try that stalled, then the rest of it");
        assert!(took >= STALL && took < STALL + Duration::from_secs(8), "dropped after STALL without bytes, not left hanging: {took:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_server_that_never_answers_is_tried_again() {
        let (b, sha) = body(256 * 1024);
        let (url, count) = serve_stalling(b.clone(), 0);
        let dir = scratch("silent");
        let dest = dir.join("silent.gguf");
        let at = Instant::now();
        fetch(&url, &sha, &dest, "a test file", &|_| {}).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b);
        assert_eq!(count.load(Ordering::SeqCst), 2);
        assert!(at.elapsed() < STALL + Duration::from_secs(8), "{:?}", at.elapsed());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_slow_download_that_keeps_sending_isnt_cut_off() {
        // (15 ms a piece, longer in all than STALL: only a gap of STALL counts)
        let (b, sha) = body(16 * 1024 * 1024);
        let (url, count) = serve(b.clone(), None, true);
        let dir = scratch("slowsteady");
        let dest = dir.join("slowsteady.gguf");
        let at = Instant::now();
        fetch(&url, &sha, &dest, "a test file", &|_| {}).unwrap();
        assert!(at.elapsed() > STALL, "the test needs a download longer than STALL: {:?}", at.elapsed());
        assert_eq!(std::fs::read(&dest).unwrap(), b);
        assert_eq!(count.load(Ordering::SeqCst), 1, "one connection, never dropped");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_dropped_connection_carries_on_from_where_it_was() {
        let (b, sha) = body(3 * 1024 * 1024);
        let (url, count) = serve(b.clone(), Some(1024 * 1024 + 17), false);
        let dir = scratch("dropped");
        let dest = dir.join("dropped.gguf");
        fetch(&url, &sha, &dest, "a test file", &|_| {}).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b);
        assert_eq!(count.load(Ordering::SeqCst), 2, "one try that dropped, then the rest of it");
        assert!(!dest.with_extension("gguf.part").exists());
        assert!(list().iter().all(|i| i.id != "dropped.gguf"), "off the list when it's done");
    }

    #[test]
    fn what_an_earlier_run_left_is_kept_and_finished() {
        let (b, sha) = body(2 * 1024 * 1024 + 5);
        let (url, _) = serve(b.clone(), None, false);
        let dir = scratch("left");
        let dest = dir.join("left.gguf");
        std::fs::write(dest.with_extension("gguf.part"), &b[..700_000]).unwrap();
        let first = std::sync::Mutex::new(None);
        fetch(&url, &sha, &dest, "a test file", &|n| {
            first.lock().unwrap().get_or_insert(n);
        })
        .unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b);
        assert!(first.lock().unwrap().unwrap() > 700_000, "it asked for the rest, not all of it");
    }

    #[test]
    fn a_file_that_isnt_the_one_expected_isnt_kept() {
        let (b, _) = body(300_000);
        let (url, _) = serve(b, None, false);
        let dir = scratch("wrong");
        let dest = dir.join("wrong.gguf");
        let e = fetch(&url, &"0".repeat(64), &dest, "a test file", &|_| {}).unwrap_err();
        assert!(e.contains("isn't the file"), "{e}");
        assert!(!dest.exists() && !dest.with_extension("gguf.part").exists());
    }

    #[test]
    fn pause_holds_it_and_resume_finishes_it() {
        let (b, sha) = body(4 * 1024 * 1024);
        let (url, _) = serve(b.clone(), None, true);
        let dir = scratch("paused");
        let dest = dir.join("paused.gguf");
        let d2 = dest.clone();
        let t = std::thread::spawn(move || fetch(&url, &sha, &d2, "a test file", &|_| {}));
        // (going)
        let until = Instant::now() + Duration::from_secs(10);
        while !list().iter().any(|i| i.id == "paused.gguf" && i.got > 0) {
            assert!(Instant::now() < until, "it never started");
            std::thread::sleep(Duration::from_millis(10));
        }
        pause(Some("paused.gguf"));
        let until = Instant::now() + Duration::from_secs(10);
        while !list().iter().any(|i| i.id == "paused.gguf" && i.wait == Some(Wait::Paused)) {
            assert!(Instant::now() < until, "it never said paused");
            std::thread::sleep(Duration::from_millis(10));
        }
        let at = list().iter().find(|i| i.id == "paused.gguf").unwrap().got;
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(list().iter().find(|i| i.id == "paused.gguf").unwrap().got, at, "nothing comes while it's paused");
        assert!(status()["items"].as_array().unwrap().iter().any(|i| i["wait"]["kind"] == "paused"));
        resume(Some("paused.gguf"));
        t.join().unwrap().unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b);
    }

    fn wait_for(what: &str, f: impl Fn() -> bool) {
        let until = Instant::now() + Duration::from_secs(10);
        while !f() {
            assert!(Instant::now() < until, "{what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// R-018: Remove cancels a download going: it stops, its part is deleted, and it never puts the
    /// file in place afterwards. The same file asked for again later downloads as usual.
    #[test]
    fn a_cancelled_download_stops_and_leaves_nothing() {
        let (b, sha) = body(4 * 1024 * 1024);
        let (url, _) = serve(b.clone(), None, true);
        let dir = scratch("cancelled");
        let dest = dir.join("cancelled.gguf");
        let (u2, s2, d2) = (url.clone(), sha.clone(), dest.clone());
        let t = std::thread::spawn(move || fetch(&u2, &s2, &d2, "a test file", &|_| {}));
        wait_for("it never started", || list().iter().any(|i| i.id == "cancelled.gguf" && i.got > 0));
        assert!(part_path(&dest).exists());
        cancel(&dest, Duration::from_secs(10)).unwrap();
        let e = t.join().unwrap().unwrap_err();
        assert!(is_cancelled(&e), "{e}");
        assert!(!dest.exists() && !part_path(&dest).exists(), "nothing left behind");
        assert!(list().iter().all(|i| i.id != "cancelled.gguf"));
        // (asked for again: a fresh download, not cancelled)
        fetch(&url, &sha, &dest, "a test file", &|_| {}).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b);
    }

    /// A paused download is cancelled too (it was waiting in hold), and one waiting behind it for the
    /// same file gives up with it instead of starting over.
    #[test]
    fn a_paused_download_and_one_waiting_behind_it_are_cancelled() {
        let (b, sha) = body(4 * 1024 * 1024);
        let (url, _) = serve(b, None, true);
        let dir = scratch("cancelpaused");
        let dest = dir.join("cancelpaused.gguf");
        let (u2, s2, d2) = (url.clone(), sha.clone(), dest.clone());
        let first = std::thread::spawn(move || fetch(&u2, &s2, &d2, "a test file", &|_| {}));
        wait_for("it never started", || list().iter().any(|i| i.id == "cancelpaused.gguf" && i.got > 0));
        pause(Some("cancelpaused.gguf"));
        wait_for("it never said paused", || list().iter().any(|i| i.id == "cancelpaused.gguf" && i.wait == Some(Wait::Paused)));
        let d3 = dest.clone();
        let second = std::thread::spawn(move || fetch(&url, &sha, &d3, "a test file", &|_| {}));
        std::thread::sleep(Duration::from_millis(100));
        cancel(&dest, Duration::from_secs(10)).unwrap();
        assert!(is_cancelled(&first.join().unwrap().unwrap_err()));
        assert!(is_cancelled(&second.join().unwrap().unwrap_err()), "the one waiting behind it doesn't start it again");
        assert!(!dest.exists() && !part_path(&dest).exists());
    }

    /// The files that make one feature's download fail it so far.
    static WHOLE_DESTS: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());
    fn cancel_test_whole() -> Result<(), String> {
        for d in WHOLE_DESTS.lock().unwrap().iter() {
            cancel(d, Duration::from_secs(10))?;
        }
        Ok(())
    }

    /// B4 (c12 Linux build): the live lines voice model's two files showed in the panel as "Bot
    /// voice model 2.0 GB" (one file's size) under another name than the pages', a pause didn't
    /// carry over to the next file, and the panel couldn't cancel it. A feature's files now show as
    /// one download (its key, its name, the whole's size and how far the whole is), a pause holds
    /// the whole, the feature can tell it's paused, and the panel's Cancel runs the feature's cancel.
    #[test]
    fn a_features_files_are_one_download_paused_and_cancelled_as_one() {
        let (b, sha) = body(4 * 1024 * 1024);
        let (url, _) = serve(b.clone(), None, true);
        let dir = scratch("whole");
        let (first, second) = (dir.join("whole-a.gguf"), dir.join("whole-b.gguf"));
        *WHOLE_DESTS.lock().unwrap() = vec![first.clone(), second.clone()];
        let whole = 10 * 1024 * 1024u64;
        let before = whole - b.len() as u64;
        let (u, s2, d) = (url.clone(), sha.clone(), second.clone());
        let going = std::thread::spawn(move || {
            let part = Part { key: "wholetest", label: "the test model", before, whole, cancel: Some(cancel_test_whole) };
            fetch_part(&u, &s2, &d, &part, &|_| {})
        });
        let shown = || status()["items"].as_array().unwrap().iter().find(|i| i["id"] == "wholetest").cloned();
        wait_for("it never showed as the whole", || shown().is_some_and(|i| i["got"].as_u64().unwrap() > before));
        let i = shown().unwrap();
        assert_eq!((i["label"].as_str(), i["total"].as_u64(), i["key"].as_str(), i["cancel"].as_bool()), (Some("the test model"), Some(whole), Some("wholetest"), Some(true)));
        assert!(i["percent"].as_u64().unwrap() >= before * 100 / whole, "how far the whole is: {i}");
        assert!(!status()["items"].as_array().unwrap().iter().any(|i| i["id"] == "whole-b.gguf"), "one download, not a file of it");
        // Pause on the panel's id (the key) pauses it, and the feature can tell
        assert_eq!(whole_wait("wholetest"), None);
        pause(Some("wholetest"));
        wait_for("it never said paused", || whole_wait("wholetest") == Some(Wait::Paused));
        // (the panel says so once the transfer has stopped, at its next step)
        wait_for("the panel never said paused", || shown().is_some_and(|i| i["wait"]["kind"] == "paused"));
        // the panel's Cancel: the feature's cancel stops it and deletes what it had
        cancel_whole("wholetest").unwrap();
        assert!(is_cancelled(&going.join().unwrap().unwrap_err()));
        assert!(!second.exists() && !part_path(&second).exists());
        assert!(shown().is_none());
        assert!(cancel_whole("wholetest").is_err(), "nothing left to cancel");
        assert!(!with(|r| r.paused.iter().any(|p| p == "wholetest")), "the pause isn't kept for the next download");
        // a pause of the whole holds its next file too (a file's own id pause ended with it)
        pause(Some("wholetest2"));
        let (u, s3, d) = (url.clone(), sha.clone(), first.clone());
        let next = std::thread::spawn(move || fetch_part(&u, &s3, &d, &Part { key: "wholetest2", label: "the test model", before: 0, whole, cancel: None }, &|_| {}));
        wait_for("the next file never held", || whole_wait("wholetest2") == Some(Wait::Paused));
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(list().iter().find(|i| i.id == "whole-a.gguf").map(|i| i.got), Some(0), "nothing downloaded while paused");
        assert_eq!(status()["items"].as_array().unwrap().iter().find(|i| i["id"] == "wholetest2").map(|i| i["cancel"].clone()), Some(json!(false)));
        resume(Some("wholetest2"));
        next.join().unwrap().unwrap();
        whole_ended("wholetest2");
        assert!(first.is_file());
    }

    /// Cancel with nothing going deletes what an earlier run left; part_path is fetch's own name for it.
    #[test]
    fn cancel_with_nothing_going_deletes_a_leftover_part() {
        let dir = scratch("leftover");
        let dest = dir.join("leftover.gguf");
        assert_eq!(part_path(&dest), dir.join("leftover.gguf.part"));
        std::fs::write(part_path(&dest), b"half").unwrap();
        cancel(&dest, Duration::ZERO).unwrap();
        assert!(!part_path(&dest).exists());
        cancel(&dest, Duration::ZERO).unwrap();
    }

    /// R-047: a full disk the space check doesn't see (no inodes left, a disk it can't measure) is
    /// tried again a little apart, then the download stops with the reason. It used to reconnect on
    /// every failed write, with no pause and no end.
    #[test]
    fn a_full_disk_the_check_doesnt_see_is_tried_a_few_times_then_stops() {
        assert!(is_full(&std::io::Error::from_raw_os_error(28)) && is_full(&std::io::Error::from_raw_os_error(112)));
        assert!(!is_full(&std::io::Error::from_raw_os_error(5)));
        let (b, sha) = body(1024 * 1024);
        let (url, count) = serve(b.clone(), None, false);
        let dir = scratch("fulldisk");
        let dest = dir.join("fulldisk.gguf");
        let run = |full: usize| {
            let (u, s, d) = (url.clone(), sha.clone(), dest.clone());
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                FULL_WRITES.with(|n| n.set(full));
                let _ = tx.send(fetch(&u, &s, &d, "a test file", &|_| {}));
            });
            rx.recv_timeout(Duration::from_secs(30)).expect("it never ended: a reconnect loop")
        };
        // (full twice, then room: it carries on and finishes)
        run(2).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b);
        assert_eq!(count.swap(0, Ordering::SeqCst), 3);
        std::fs::remove_file(&dest).unwrap();
        // (always full: a few tries, then it stops and says why)
        let e = run(usize::MAX).unwrap_err();
        assert!(e.contains("couldn't save it"), "{e}");
        assert_eq!(count.load(Ordering::SeqCst), 1 + WAITS.len(), "one try and WAITS more, no more");
    }

    /// R-052: on a Linux machine, the model files no server's unit names any more go (another tier's,
    /// another language's); the ones a unit names stay, whichever server's, and so does one that just
    /// came (another server's setup may be about to name it)
    #[test]
    fn a_linux_machine_keeps_only_the_models_its_units_name() {
        let Ok(probe) = crate::sys::host_command(if cfg!(windows) { r"C:\Program Files\Git\bin\bash.exe" } else { "bash" }).arg("-c").arg("true").status() else { return };
        assert!(probe.success());
        let dir = scratch("prune");
        let (models, units) = (dir.join("models"), dir.join("units"));
        std::fs::create_dir_all(&models).unwrap();
        std::fs::create_dir_all(&units).unwrap();
        let unix = |p: &Path| p.to_string_lossy().replace('\\', "/");
        for f in ["light.gguf", "full.gguf", "ggml-base.en.bin", "ggml-base.bin", "new.gguf", "going.gguf.part", "notes.txt"] {
            std::fs::write(models.join(f), b"x").unwrap();
        }
        let m = unix(&models);
        std::fs::write(units.join("lonerstrike-a-chatty.service"), format!("ExecStart=/x/llama-server -m {m}/full.gguf --port 1\n")).unwrap();
        std::fs::write(units.join("lonerstrike-b-voice.service"), format!("ExecStart=/x/ls-voice --model {m}/ggml-base.bin\n")).unwrap();
        let sh = format!(
            "set -eu\nsudo() {{ [ \"$1\" = -n ] && shift; \"$@\"; }}\ncd \"{m}\" && touch -t 202001010000 light.gguf full.gguf ggml-base.en.bin ggml-base.bin going.gguf.part notes.txt\n{}",
            prune_in_sh(&m, &["*.gguf", "ggml-*.bin"], &unix(&units))
        );
        let out = crate::sys::host_command(if cfg!(windows) { r"C:\Program Files\Git\bin\bash.exe" } else { "bash" }).arg("-c").arg(&sh).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let left = |f: &str| models.join(f).exists();
        assert!(!left("light.gguf") && !left("ggml-base.en.bin"), "the ones no unit names go");
        assert!(left("full.gguf") && left("ggml-base.bin"), "the ones a unit names stay");
        assert!(left("new.gguf"), "one that just came stays");
        assert!(left("going.gguf.part") && left("notes.txt"), "only the models");
        assert!(prune_unnamed_sh("$HOME/loner-strike/chatty", &["*.gguf"]).contains("\"$HOME/loner-strike/chatty\"/*.gguf; do") && prune_unnamed_sh("$HOME/x", &["*.gguf"]).contains("/etc/systemd/system/lonerstrike-*.service"));
    }

    #[test]
    fn the_space_check_says_what_it_needs() {
        let dir = scratch("space");
        let free = crate::backup::free_space(&dir).unwrap();
        assert!(short_of_space(&dir, 1, 0).is_none());
        let w = short_of_space(&dir, free + 1, SPARE).unwrap();
        assert!(matches!(&w, Wait::Space { need, .. } if *need == free + 1 + SPARE));
        assert!(space_text(&w).starts_with("Low on space: this needs "), "{}", space_text(&w));
        assert_eq!(gb(2_334_000_000), "2.3 GB");
        assert_eq!(gb(47_000_000), "47 MB");
    }
}
