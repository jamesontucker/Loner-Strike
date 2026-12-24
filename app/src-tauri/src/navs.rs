//! Bot navigation files (<map>.nav): what zBot knows about a map (CS 1.6 with ReGameDLL
//! and Condition Zero use the same format). Two things here:
//! - sending the navs this computer's games have to servers (every sync, a local server's
//!   start, and "Send to servers" on the Maps page)
//! - "Teach bots these maps": a hidden dedicated server on this computer loads each map,
//!   a bot learns it, and the .nav it saves goes into the game's maps folder (from where
//!   the first part sends it on)

use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::servers::{self, Entry};
use crate::setup::{self, Job, Progress};
use crate::steam::Install;
use crate::sys;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get as route_get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

/// The setup job's kind while bots learn maps (server syncs carry on meanwhile)
pub const JOB_KIND: &str = "navlearn";
/// zBot's nav files start with this, then the format version, then (version 4 and up)
/// the size of the .bsp they were made from (ReGameDLL game_shared/bot/nav_file.cpp)
const NAV_MAGIC: u32 = 0xFEED_FACE;
/// Smaller than this, a nav is a partial or broken file: never sent
pub const MIN_NAV: u64 = 1024;

/// A learn that saved a nav with no walkable areas
pub const EMPTY_NAV: &str = "the bot couldn't find any floor to walk on from its spawn. Check the spawns stand on a floor (not in it or above a gap), with room around them, and try again.";
/// Why a map wasn't learned, as templates the reply middleware recognizes inside "Couldn't
/// learn {{map}}: {{text}}" (i18n::annotate): EMPTY_NAV, stopped_answering's and closed_why's
#[allow(dead_code)]
const WHY_TEXTS: [crate::i18n::Msg; 4] = [
    crate::i18n::Msg::new("navs.why.emptyNav", "the bot couldn't find any floor to walk on from its spawn. Check the spawns stand on a floor (not in it or above a gap), with room around them, and try again."),
    crate::i18n::Msg::new("navs.why.neverAnswered", "the hidden server never answered (it may have stopped with an error)."),
    crate::i18n::Msg::new("navs.why.stoppedAnswering", "the hidden server stopped answering."),
    crate::i18n::Msg::new("navs.why.closedLoading", "the hidden server closed while loading it."),
];

/// Messages as a list in a reply: `field` (the English, one sentence each), `field_keys` and
/// `field_args` (each message's key and values, with a message inside {{text}} given its own
/// key too), so the panel shows each one translated. 2.0.1
pub(crate) fn put_list(reply: &mut Value, field: &str, msgs: &[crate::i18n::Msg]) {
    put_said(reply, field, &msgs.iter().cloned().map(Said::new).collect::<Vec<_>>());
}

/// A sentence for put_list with lists of names in it: each list's join ("a and b", "a, b and
/// 3 more") is a message of its own beside the value (`<name>_key` / `<name>_args`), so the
/// panel joins them in its language too. 2.0.1
pub(crate) struct Said {
    pub msg: crate::i18n::Msg,
    lists: Vec<(&'static str, Vec<String>)>,
}

impl Said {
    pub fn new(msg: crate::i18n::Msg) -> Said {
        Said { msg, lists: Vec::new() }
    }
    /// {{name}}: these names joined (names())
    pub fn names(mut self, name: &'static str, list: &[String]) -> Said {
        self.msg = self.msg.arg(name, names(list));
        self.lists.push((name, list.to_vec()));
        self
    }
}

/// put_list for sentences with lists of names
pub(crate) fn put_said(reply: &mut Value, field: &str, said: &[Said]) {
    let (mut en, mut keys, mut args) = (Vec::new(), Vec::new(), Vec::new());
    for s in said {
        let mut o = json!({});
        s.msg.put(&mut o, "m");
        let mut a = o["m_args"].take();
        if let Some((k, ta)) = a["text"].as_str().and_then(crate::i18n::key_of) {
            a["text_key"] = json!(k);
            a["text_args"] = ta;
        }
        for (name, list) in &s.lists {
            if let Some(m) = names_msg(list) {
                let mut l = json!({});
                m.put(&mut l, "m");
                a[format!("{name}_key")] = l["m_key"].take();
                a[format!("{name}_args")] = l["m_args"].take();
            }
        }
        en.push(o["m"].take());
        keys.push(o["m_key"].take());
        args.push(a);
    }
    reply[field] = json!(en);
    reply[format!("{field}_keys")] = json!(keys);
    reply[format!("{field}_args")] = json!(args);
}
/// A nav changed this recently may still be being written by the game: left for later
pub const SETTLE: Duration = Duration::from_secs(60);
const GAMES: [&str; 2] = ["cstrike", "czero"];

// ---- reading nav files ------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavHead {
    pub version: u32,
    /// the size of the map file it was learned on (None before version 4)
    pub bsp_size: Option<u32>,
}

pub fn parse_head(b: &[u8]) -> Option<NavHead> {
    let word = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    if word(0)? != NAV_MAGIC {
        return None;
    }
    let version = word(4)?;
    if version == 0 || version > 64 {
        return None;
    }
    let bsp_size = if version >= 4 { Some(word(8)?) } else { None };
    Some(NavHead { version, bsp_size })
}

/// How many areas a nav holds: after the header (magic, version, the map file's size from
/// version 4) comes the place directory (version 5 on: a u16 count, then each name as a u16
/// length and its bytes), then the area count (u32). None: not a nav, or cut short.
pub fn area_count(b: &[u8]) -> Option<u32> {
    let head = parse_head(b)?;
    let mut at = if head.version >= 4 { 12 } else { 8 };
    if head.version >= 5 {
        let places = u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?);
        at += 2;
        for _ in 0..places {
            let len = u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?) as usize;
            at += 2 + len;
        }
    }
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// The area count of a nav file (its start is enough: the place names are short)
pub fn file_area_count(path: &Path) -> Option<u32> {
    let mut b = Vec::with_capacity(4096);
    std::fs::File::open(path).ok()?.take(1 << 16).read_to_end(&mut b).ok()?;
    area_count(&b)
}

/// Whether a nav file is a learned nav: 1 KB or more, or with at least one area (a single
/// open room is learned as one area: a file under 100 bytes, which a size rule alone took
/// for an empty one and never counted as learned)
pub fn learned_nav(path: &Path, len: u64) -> bool {
    len >= MIN_NAV || file_area_count(path).is_some_and(|n| n > 0)
}

fn read_head(path: &Path) -> Option<NavHead> {
    let mut b = Vec::with_capacity(12);
    std::fs::File::open(path).ok()?.take(12).read_to_end(&mut b).ok()?;
    parse_head(&b)
}

/// A nav file on this computer that's fit to send.
#[derive(Debug, Clone)]
pub struct Nav {
    pub path: PathBuf,
    /// the file's own name ("de_Cbble.nav")
    pub file: String,
    /// the game folder it's in ("cstrike" or "czero")
    pub game: String,
    pub modified: SystemTime,
    pub bsp_size: Option<u32>,
}

/// This computer's navs, by map (lower case): the ones fit to send, and maps whose nav
/// changed under a minute ago (maybe still being written).
#[derive(Default, Debug)]
pub struct LocalNavs {
    pub usable: HashMap<String, Vec<Nav>>,
    pub fresh: HashSet<String>,
}

/// The navs in <hl>/cstrike/maps and <hl>/czero/maps: whole files (the right kind, 1 KB
/// or more) not changed in the last minute.
pub fn local_navs(hl: &Path, now: SystemTime) -> LocalNavs {
    let mut out = LocalNavs::default();
    for g in GAMES {
        for f in std::fs::read_dir(hl.join(g).join("maps")).into_iter().flatten().flatten() {
            let file = f.file_name().to_string_lossy().to_string();
            let Some(stem) = file.to_lowercase().strip_suffix(".nav").map(String::from) else { continue };
            let Ok(meta) = f.metadata() else { continue };
            let Ok(modified) = meta.modified() else { continue };
            if !meta.is_file() || !learned_nav(&f.path(), meta.len()) {
                continue;
            }
            // (a time in the future is a clock that was off, not a file being written)
            if now.duration_since(modified).is_ok_and(|age| age < SETTLE) {
                out.fresh.insert(stem);
                continue;
            }
            let Some(head) = read_head(&f.path()) else { continue };
            out.usable.entry(stem).or_default().push(Nav { path: f.path(), file, game: g.into(), modified, bsp_size: head.bsp_size });
        }
    }
    out
}

/// Which of a map's navs suits a server: one learned on the same version of the map (the
/// map size inside it matches), or, when the map can't be checked, one from the server's
/// own game. The newest of those.
pub fn pick<'a>(navs: &'a [Nav], server_game: &str, map_size: Option<u64>) -> Option<&'a Nav> {
    navs.iter()
        .filter(|n| match (map_size, n.bsp_size) {
            (Some(size), Some(b)) => b as u64 == size,
            _ => n.game == server_game,
        })
        .max_by_key(|n| n.modified)
}

/// A file in `dir` named <stem>.<ext>, whatever its case.
fn find_file(dir: &Path, stem: &str, ext: &str) -> Option<PathBuf> {
    let want = format!("{}.{ext}", stem.to_lowercase());
    std::fs::read_dir(dir).ok()?.flatten().find(|e| e.file_name().to_string_lossy().to_lowercase() == want).map(|e| e.path())
}

/// The size of the first <dir>/maps/<map>.bsp there is.
fn bsp_size(dirs: &[PathBuf], stem: &str) -> Option<u64> {
    dirs.iter().find_map(|d| find_file(&d.join("maps"), stem, "bsp")).and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len())
}

/// Where a game looks for maps: its own folder, and CS 1.6's for Condition Zero.
fn game_dirs(base: &Path, game: &str) -> Vec<PathBuf> {
    let mut v = vec![base.join(game)];
    if game == "czero" {
        v.push(base.join("cstrike"));
    }
    v
}

/// The navs in a folder: map (lower case) -> (file name, modified).
fn navs_in(dir: &Path) -> HashMap<String, (String, SystemTime)> {
    let mut m = HashMap::new();
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().to_string();
        if let Some(stem) = name.to_lowercase().strip_suffix(".nav") {
            if let Some(t) = f.metadata().ok().and_then(|m| m.modified().ok()) {
                m.insert(stem.to_string(), (name, t));
            }
        }
    }
    m
}

/// Copies `src` over `dest` in one step (a running server never reads half a file),
/// with the source's time, so it only counts as newer when it is.
fn place(src: &Path, dest: &Path, modified: SystemTime) -> std::io::Result<()> {
    let name = dest.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let tmp = dest.with_file_name(format!(".{name}.part"));
    let r = (|| {
        if let Some(d) = dest.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::copy(src, &tmp)?;
        std::fs::File::options().write(true).open(&tmp)?.set_modified(modified)?;
        std::fs::rename(&tmp, dest)
    })();
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r
}

/// This computer's game: the one picked in the app, else the first one found.
pub fn local_hl() -> Option<PathBuf> {
    if let Some(hl) = crate::app_api::load_settings().game_hl.map(PathBuf::from).filter(|p| p.is_dir()) {
        return Some(hl);
    }
    crate::steam::find_installs().into_iter().find(|i| !i.dedicated && !i.games.is_empty()).map(|i| i.hl)
}

// ---- sending navs to servers --------------------------------------------------------------

/// What happened for one server (maps, lower case).
#[derive(Default, Debug)]
pub struct Sent {
    /// put in the server's folder (this computer's copy, for one on another machine)
    pub sent: Vec<String>,
    /// the server's own is the same or newer
    pub had: Vec<String>,
    /// none of ours was learned on the server's version of the map
    pub other_version: Vec<String>,
    /// the server is playing the map right now, on a nav of its own: ours waits for its next map
    /// change or start (S-035)
    pub waiting: Vec<String>,
}

/// What a server has loaded right now, for sending navs (S-035). The bot brain works out map
/// knowledge for the nav it loaded and saves it to <map>.lsv as it goes: a nav and knowledge put
/// in under it would be overwritten by its next save (knowledge for the old nav), and nothing
/// would send the pack's again. So a map a running server is playing on a nav it has waits.
#[derive(Debug, Clone, PartialEq)]
pub enum Loaded {
    /// not running: anything can go in (it loads the files at its start)
    Stopped,
    /// running this map
    Map(String),
    /// running, but it doesn't say which map (starting, changing map, or not answering)
    Unknown,
}

impl Loaded {
    /// Whether `stem`'s files have to wait: the server has a nav for it and may be playing it.
    /// (A map it plays with no nav has its bots learning one, with no map knowledge being
    /// saved: the pack's pair goes straight in, and the plugin loads the map again for it.)
    pub fn holds(&self, stem: &str, server_has_nav: bool) -> bool {
        server_has_nav
            && match self {
                Loaded::Stopped => false,
                Loaded::Map(m) => m.eq_ignore_ascii_case(stem),
                Loaded::Unknown => true,
            }
    }
}

/// Maps a server on another machine has a newer nav for than ours (its bots learned
/// them), by "<server>/<map>" -> our file's time: not asked again until ours changes.
static MACHINE_NEWER: Mutex<Option<HashMap<String, SystemTime>>> = Mutex::new(None);
/// One copy into a server's folder at a time (a sync and Send to servers at once)
pub(crate) static PLACING: Mutex<()> = Mutex::new(());

/// Puts this computer's navs (newer than the server's) into the server's maps folder:
/// all of them, or just `only`. Nothing there is ever deleted. `quiet`: from a sync,
/// where a machine that already said it has a newer one isn't asked again.
/// A map the server doesn't have gets its nav too, on purpose: a nav and its knowledge are small,
/// and a map copied there later ("Copy to a server", or a rotation's missing maps on Rotation &
/// extras) finds them already in place (the same file, so mapcopy leaves it) and is bot-ready at once.
pub fn copy_to_server(e: &Entry, only: Option<&str>, quiet: bool) -> Sent {
    let Some(hl) = local_hl() else { return Sent::default() };
    let local = local_navs(&hl, SystemTime::now());
    copy_with(e, &hl, &local, only, quiet, &|| servers::loaded_map(e))
}

/// `loaded`: what the server is playing (asked only when a map it has a nav for would change).
pub fn copy_with(e: &Entry, hl: &Path, local: &LocalNavs, only: Option<&str>, quiet: bool, loaded: &dyn Fn() -> Loaded) -> Sent {
    copy_listing(e, hl, local, only, quiet, loaded, &|r| machine_navs(r, &e.id, &e.game))
}

/// copy_with, with `machine` listing the navs on a server's machine (machine_navs).
fn copy_listing(
    e: &Entry,
    hl: &Path,
    local: &LocalNavs,
    only: Option<&str>,
    quiet: bool,
    loaded: &dyn Fn() -> Loaded,
    machine: &dyn Fn(&crate::remote::RemoteInfo) -> Result<HashMap<String, f64>, String>,
) -> Sent {
    let _g = PLACING.lock().unwrap_or_else(|e| e.into_inner());
    let dest_dir = e.dir.join(&e.game).join("maps");
    let there = navs_in(&dest_dir);
    // maps a server on another machine has a nav of its own for (older than ours, so ours would
    // go up): its bots may be playing on it, the same as a nav in this computer's copy (T-012)
    let mut machine_has: HashSet<String> = HashSet::new();
    let asked = std::cell::OnceCell::new();
    let holds = |stem: &str, machine_has: &HashSet<String>| asked.get_or_init(loaded).holds(stem, there.contains_key(stem) || machine_has.contains(stem));
    let mut out = Sent::default();
    let mut copy: Vec<(&String, &Nav)> = Vec::new();
    let mut ask: Vec<(&String, &Nav)> = Vec::new();
    for (stem, navs) in &local.usable {
        if only.is_some_and(|m| !m.eq_ignore_ascii_case(stem)) {
            continue;
        }
        // the server's map, or (not in its folder: a server on another machine has Valve's
        // own maps there) this computer's map for the server's game
        let size = bsp_size(&game_dirs(&e.dir, &e.game), stem).or_else(|| bsp_size(&game_dirs(hl, &e.game), stem));
        let Some(nav) = pick(navs, &e.game, size) else {
            out.other_version.push(stem.clone());
            continue;
        };
        match there.get(stem) {
            Some((_, t)) if nav.modified <= *t => out.had.push(stem.clone()),
            // a server on another machine may have learned the map itself (or learned it
            // again since this computer's copy was sent): that file isn't in this
            // computer's copy, so ask the machine before sending ours over it
            _ if e.remote.is_some() => ask.push((stem, nav)),
            _ => copy.push((stem, nav)),
        }
    }
    if let (false, Some(r)) = (ask.is_empty(), &e.remote) {
        let mut newer = MACHINE_NEWER.lock().unwrap_or_else(|e| e.into_inner());
        let newer = newer.get_or_insert_with(HashMap::new);
        let key = |stem: &str| format!("{}/{stem}", e.id);
        if quiet {
            ask.retain(|(stem, nav)| {
                let known = newer.get(&key(stem)) == Some(&nav.modified);
                if known {
                    out.had.push((*stem).clone());
                }
                !known
            });
        }
        if !ask.is_empty() {
            // (can't tell: nothing sent now, asked again next time)
            if let Ok(on_machine) = machine(r) {
                for (stem, nav) in ask {
                    let ours = nav.modified.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
                    match on_machine.get(stem.as_str()) {
                        Some(t) if *t >= ours => {
                            newer.insert(key(stem), nav.modified);
                            out.had.push(stem.clone());
                        }
                        Some(_) => {
                            machine_has.insert(stem.clone());
                            copy.push((stem, nav));
                        }
                        None => copy.push((stem, nav)),
                    }
                }
            }
        }
    }
    for (stem, nav) in copy {
        // (for a server on another machine, nothing reaches it until the next upload: a map held
        // here isn't put in the copy, so the sync after it plays another map, or stops, sends it)
        if holds(stem, &machine_has) {
            out.waiting.push(stem.clone());
            continue;
        }
        let name = there.get(stem).map(|(n, _)| n.clone()).unwrap_or_else(|| nav.file.clone());
        if place(&nav.path, &dest_dir.join(name), nav.modified).is_ok() {
            out.sent.push(stem.clone());
            // what the bot brain worked out from that nav goes with it, always: whatever
            // knowledge the server had was for the nav just replaced
            send_knowledge(nav, &dest_dir);
            send_lines(nav, &dest_dir);
            // and its place names into the server's BotChatter.db, or the game drops any it doesn't list
            crate::tools::callouts::teach_server(&e.dir, &e.game, &nav.path);
        }
    }
    // a server on this computer that already has a nav: its knowledge too, when that nav is ours
    // (the same file) and our knowledge is better (knowledge only counts for the nav it was made
    // from; a nav of the server's own has knowledge of its own). A machine's isn't looked at: its
    // own nav may be one it learned itself, which this computer's copy can't tell.
    if e.remote.is_none() {
        for (stem, navs) in &local.usable {
            if only.is_some_and(|m| !m.eq_ignore_ascii_case(stem)) || !out.had.contains(stem) {
                continue;
            }
            let size = bsp_size(&game_dirs(&e.dir, &e.game), stem).or_else(|| bsp_size(&game_dirs(hl, &e.game), stem));
            let Some(nav) = pick(navs, &e.game, size) else { continue };
            // (a surf map's lines: for the map, not the nav - whichever nav the server has)
            send_lines(nav, &dest_dir);
            let Some((name, _)) = there.get(stem.as_str()) else { continue };
            // (the cheap check first: comparing navs reads both files, for every map; T-013)
            if !knowledge_due(nav, &dest_dir) || !same_file(&nav.path, &dest_dir.join(name)) {
                continue;
            }
            if holds(stem, &machine_has) {
                out.waiting.push(stem.clone());
            } else {
                send_knowledge(nav, &dest_dir);
            }
        }
    }
    out
}

/// Whether two files hold the same bytes. One this app placed keeps its source's time (place), so
/// the same length and the same modified time count as the same file without reading either;
/// otherwise they're compared a block at a time, stopping at the first difference (T-013).
fn same_file(a: &Path, b: &Path) -> bool {
    let (Ok(x), Ok(y)) = (std::fs::metadata(a), std::fs::metadata(b)) else { return false };
    if x.len() != y.len() {
        return false;
    }
    if matches!((x.modified(), y.modified()), (Ok(p), Ok(q)) if p == q) {
        return true;
    }
    let (Ok(mut fa), Ok(mut fb)) = (std::fs::File::open(a), std::fs::File::open(b)) else { return false };
    let (mut ba, mut bb) = (vec![0u8; 64 * 1024], vec![0u8; 64 * 1024]);
    loop {
        let n = match fa.read(&mut ba) {
            Ok(n) => n,
            Err(_) => return false,
        };
        if n == 0 {
            // (the other one must end here too)
            return matches!(fb.read(&mut bb[..1]), Ok(0));
        }
        if fb.read_exact(&mut bb[..n]).is_err() || ba[..n] != bb[..n] {
            return false;
        }
    }
}

/// Whether the bot brain finished a map knowledge file (navpack::lsv_done; None: none there).
fn knowledge_done(path: &Path) -> Option<bool> {
    let mut b = Vec::with_capacity(20);
    std::fs::File::open(path).ok()?.take(20).read_to_end(&mut b).ok()?;
    Some(crate::navpack::lsv_done(&b))
}

/// The bot brain's map knowledge (<map>.lsv: sightlines, cover, angles, worked out from a
/// nav) next to that nav, whatever is there. It only counts for the nav it was made from (the bot
/// brain checks), so it only goes with this computer's own nav: one just put there, or one the
/// server has already (knowledge_due).
fn send_knowledge(nav: &Nav, dest_dir: &Path) {
    let src = nav.path.with_extension("lsv");
    let Ok(modified) = std::fs::metadata(&src).and_then(|m| m.modified()) else { return };
    let _ = place(&src, &dest_dir.join(Path::new(&nav.file).with_extension("lsv")), modified);
}

/// A surf map's lines (<map>.lss, from the nav pack or worked out here by the bot brain) to the
/// server: where it has none, or ours are newer. The brain reads them when the map starts and never
/// writes over a file that's there, so they can go in whatever the server's playing (no wait).
fn send_lines(nav: &Nav, dest_dir: &Path) {
    let src = nav.path.with_extension("lss");
    let Ok(modified) = std::fs::metadata(&src).and_then(|m| m.modified()) else { return };
    let dest = dest_dir.join(Path::new(&nav.file).with_extension("lss"));
    if std::fs::metadata(&dest).and_then(|m| m.modified()).is_ok_and(|theirs| theirs >= modified) {
        return;
    }
    let _ = place(&src, &dest, modified);
}

/// Whether our knowledge should go next to our nav the server already has: where it has none,
/// where ours is finished and its isn't, or where ours is newer; but a finished one is never
/// replaced by an unfinished one.
fn knowledge_due(nav: &Nav, dest_dir: &Path) -> bool {
    let src = nav.path.with_extension("lsv");
    let Ok(modified) = std::fs::metadata(&src).and_then(|m| m.modified()) else { return false };
    let dest = dest_dir.join(Path::new(&nav.file).with_extension("lsv"));
    let Ok(theirs) = std::fs::metadata(&dest).and_then(|m| m.modified()) else { return true };
    match (knowledge_done(&src).unwrap_or(false), knowledge_done(&dest).unwrap_or(false)) {
        (true, false) => true,
        (false, true) => false,
        _ => modified > theirs,
    }
}

/// The navs on a server's machine: map (lower case) -> modified (seconds since 1970).
fn machine_navs(r: &crate::remote::RemoteInfo, id: &str, game: &str) -> Result<HashMap<String, f64>, String> {
    let dir = format!("{}/{game}/maps", crate::remote::server_dir(id));
    let (_, out) = crate::remote::exec(r, &format!("cd {} 2>/dev/null && find . -maxdepth 1 -type f -iname '*.nav' -printf '%f %T@\\n'; true", crate::remote::shell_quote(&dir)))?;
    Ok(parse_machine_navs(&out))
}

fn parse_machine_navs(out: &str) -> HashMap<String, f64> {
    out.lines()
        .filter_map(|l| {
            let (name, t) = l.trim().rsplit_once(' ')?;
            Some((name.to_lowercase().strip_suffix(".nav")?.to_string(), t.parse().ok()?))
        })
        .collect()
}

/// "de_a", "de_a and de_b", "de_a, de_b and 3 more"
pub(crate) fn names(list: &[String]) -> String {
    match names_msg(list) {
        Some(m) => m.en(),
        None => list.first().cloned().unwrap_or_default(),
    }
}

/// names() as a message for two or more ("{{first}} and {{last}}", "{{first}} and {{count}}
/// more"), so the panel joins them in its language (put_said)
pub(crate) fn names_msg(list: &[String]) -> Option<crate::i18n::Msg> {
    match list.len() {
        0 | 1 => None,
        n @ 2..=3 => Some(crate::i18n::Msg::new("navs.list.and", "{{first}} and {{last}}").arg("first", list[..n - 1].join(", ")).arg("last", &list[n - 1])),
        n => Some(crate::i18n::Msg::plural("navs.list.more", "{{first}} and {{count}} more", "{{first}} and {{count}} more").count(n - 2).arg("first", list[..2].join(", "))),
    }
}

/// Sends one map's nav to every server now (the ones on other machines get it uploaded).
fn send_map(hl: &Path, map: &str) -> Result<Value, String> {
    let local = local_navs(hl, SystemTime::now());
    let stem = map.to_lowercase();
    if !local.usable.contains_key(&stem) {
        return Err(if local.fresh.contains(&stem) {
            crate::i18n::Msg::new("navs.sendTooFresh", "The bots saved what they know about {{map}} less than a minute ago. Send it again in a minute.").arg("map", map).en()
        } else {
            crate::i18n::Msg::new("navs.sendNotLearned", "Bots haven't learned {{map}} on this computer yet.").arg("map", map).en()
        });
    }
    let list: Vec<Entry> = servers::load().into_iter().filter(|e| e.ready).collect();
    if list.is_empty() {
        return Err(crate::i18n::Msg::new("navs.noServers", "You have no servers yet.").en().into());
    }
    let (mut sent, mut had, mut other, mut failed, mut waiting) = (vec![], vec![], vec![], vec![], vec![]);
    for e in list {
        let s = copy_with(&e, hl, &local, Some(map), false, &|| servers::loaded_map(&e));
        if !s.waiting.is_empty() {
            // it goes in at the server's next map change: one on this computer is tried again
            // every few seconds (servers::navs_wait); one on another machine isn't in the copy
            // yet, and the background upload (servers::sync_loop, once a minute) asks again (T-012)
            if e.remote.is_none() {
                servers::navs_wait(&e.id, &s.waiting);
            }
            waiting.push(e.name);
        } else if !s.sent.is_empty() {
            match e.remote.is_some().then(|| servers::sync(&e, false)) {
                Some(Err(_)) => failed.push(e.name),
                _ => sent.push(e.name),
            }
        } else if !s.had.is_empty() {
            had.push(e.name);
        } else {
            other.push(e.name);
        }
    }
    // one whole sentence each (by how many servers), in `lines` for the panel; `message` has
    // them joined in English (MCP)
    let mut parts = Vec::new();
    if !sent.is_empty() {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.sentTo", "Sent the bots' file for {{map}} to {{names}}.", "Sent the bots' file for {{map}} to {{names}}.").count(sent.len()).arg("map", map)).names("names", &sent));
    }
    if !had.is_empty() {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.serversHadIt", "{{names}} already has it or a newer one.", "{{names}} already have it or a newer one.").count(had.len())).names("names", &had));
    }
    if !other.is_empty() {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.serversOtherMap", "{{names}} has a different version of the map, so the bots' file there was left as it was.", "{{names}} have a different version of the map, so the bots' files there were left as they were.").count(other.len())).names("names", &other));
    }
    if !failed.is_empty() {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.serversUnreachable", "Couldn't reach {{names}}. It goes up with the next sync.", "Couldn't reach {{names}}. It goes up with the next sync.").count(failed.len())).names("names", &failed));
    }
    if !waiting.is_empty() {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.serversPlaying", "{{names}} is playing {{map}} right now, so it gets it at the next map change.", "{{names}} are playing {{map}} right now, so they get it at the next map change.").count(waiting.len()).arg("map", map)).names("names", &waiting));
    }
    let mut v = json!({"ok": true, "sent": sent.len(), "message": parts.iter().map(|s| s.msg.en()).collect::<Vec<_>>().join(" ")});
    put_said(&mut v, "lines", &parts);
    Ok(v)
}

// ---- teaching bots maps -------------------------------------------------------------------

/// A map on this computer to learn.
#[derive(Debug, Clone)]
pub struct LocalMap {
    /// as the .bsp is named
    pub name: String,
    /// the game folder the .bsp is in
    pub game: String,
    pub bsp: PathBuf,
}

pub enum Missed {
    Stopped,
    Failed(String),
}

/// Where bots learn maps. This computer's hidden server (LocalLearner) for now; a server
/// on another machine can do the same later: get ready, learn each map, hand back the
/// .nav it saved. Everything around it (the job, where results go) stays the same.
pub trait Learner: Send {
    /// Gets a server ready to run (downloaded or copied). Once, before the first map.
    fn prepare(&mut self, job: &Job, games: &[String]) -> Result<(), String>;
    /// Learns one map: the .nav file on this computer when it's done.
    fn learn(&mut self, job: &Job, map: &LocalMap, stop: &AtomicBool) -> Result<PathBuf, Missed>;
    /// After the last map (or a stop).
    fn finish(&mut self) {}
}

static STOP: AtomicBool = AtomicBool::new(false);
/// How the last run went (for the toast at its end)
static RESULT: Mutex<Option<Value>> = Mutex::new(None);
/// The longest a map may take (the biggest maps take 20 minutes or so on a slow computer)
const LEARN_LIMIT: Duration = Duration::from_secs(45 * 60);

fn find_map(hl: &Path, name: &str) -> Option<LocalMap> {
    // Condition Zero's own version of a map first: what CZ plays when both are there
    for g in ["czero", "cstrike"] {
        if let Some(p) = find_file(&hl.join(g).join("maps"), name, "bsp") {
            let stem = p.file_stem()?.to_string_lossy().to_string();
            return Some(LocalMap { name: stem, game: g.into(), bsp: p });
        }
    }
    None
}

fn has_nav(hl: &Path, name: &str) -> bool {
    GAMES.iter().any(|g| find_file(&hl.join(g).join("maps"), name, "nav").is_some())
}

/// What a run did, in a sentence or two.
pub fn summary(learned: &[String], failed: &[(String, String)], skipped: &[(String, String)], stopped: bool, asked: usize) -> String {
    summary_lines(learned, failed, skipped, stopped, asked).iter().map(|s| s.msg.en()).collect::<Vec<_>>().join(" ")
}

/// summary's sentences, each a whole message (the panel shows them translated: put_list)
pub(crate) fn summary_lines(learned: &[String], failed: &[(String, String)], skipped: &[(String, String)], stopped: bool, asked: usize) -> Vec<Said> {
    let mut parts = Vec::new();
    if stopped {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.stoppedBotsLearnedMaps", "Stopped. Bots learned {{learned}} of {{count}} map.", "Stopped. Bots learned {{learned}} of {{count}} maps.").count(asked).arg("learned", &learned.len())));
    } else if !learned.is_empty() {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.learned", "Bots learned {{names}}. Servers get it with the next sync.", "Bots learned {{names}}. Servers get them with the next sync.").count(learned.len())).names("names", learned));
    }
    for (m, why) in failed.iter().take(3) {
        parts.push(Said::new(crate::i18n::Msg::new("navs.couldntLearn", "Couldn't learn {{map}}: {{text}}").arg("map", m).arg("text", why)));
    }
    if failed.len() > 3 {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.moreNotLearned", "{{count}} more couldn't be learned.", "{{count}} more couldn't be learned.").count(failed.len() - 3)));
    }
    let known: Vec<String> = skipped.iter().filter(|(_, w)| w == KNOWN).map(|(m, _)| m.clone()).collect();
    if !known.is_empty() {
        parts.push(Said::new(crate::i18n::Msg::plural("navs.skippedKnown", "Skipped {{names}}: bots know it already.", "Skipped {{names}}: bots know them already.").count(known.len())).names("names", &known));
    }
    parts
}

const KNOWN: &str = "known";

/// Starts teaching bots `maps` (the ones they already know only with `relearn`). Returns
/// the job id.
pub fn start_learning(client: Install, maps: Vec<String>, relearn: bool) -> Result<String, String> {
    if client.kind == "crossover" && !Path::new(servers::CROSSOVER_WINE).is_file() {
        return Err(crate::i18n::Msg::new("navs.crossoverIsntInstalledInApplications", "CrossOver isn't installed in Applications. The hidden server runs through it, like the game.").en().into());
    }
    let hl = client.hl.clone();
    let mut todo: Vec<LocalMap> = Vec::new();
    let mut skipped: Vec<(String, String)> = Vec::new();
    let mut seen = HashSet::new();
    for m in maps.into_iter().take(500) {
        if !servers::safe_map(&m) || !seen.insert(m.to_lowercase()) {
            continue;
        }
        match find_map(&hl, &m) {
            None => skipped.push((m, "missing".into())),
            Some(_) if !relearn && has_nav(&hl, &m) => skipped.push((m, KNOWN.into())),
            Some(lm) => todo.push(lm),
        }
    }
    if todo.is_empty() {
        return Err(if skipped.iter().any(|(_, w)| w == KNOWN) {
            crate::i18n::Msg::new("navs.allKnown", "Bots know these maps already. Turn on Re-learn to teach them again.").en()
        } else {
            crate::i18n::Msg::new("navs.pickLocalMaps", "Pick maps that are on this computer.").en()
        });
    }
    let n = todo.len();
    let mut steps = vec![setup::server_step(&todo[0].game, "nav-prep", crate::i18n::Msg::new("navs.step.prep", "Getting a hidden server ready").en(), 1.0)];
    for (i, m) in todo.iter().enumerate() {
        steps.push(setup::server_step(&m.game, &format!("nav-{i}"), crate::i18n::Msg::new("navs.step.learning", "Learning {{map}} ({{n}} of {{total}})").arg("map", &m.name).arg("n", i + 1).arg("total", n).en(), 4.0));
    }
    let mut learner = LocalLearner::new(client)?;
    STOP.store(false, Ordering::SeqCst);
    *RESULT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    let mut games: Vec<String> = todo.iter().map(|m| m.game.clone()).collect();
    games.dedup();
    games.sort();
    games.dedup();
    setup::start_job(JOB_KIND, steps, move |job| {
        let first = todo[0].game.clone();
        let prepared = job.run(&format!("{first}/nav-prep"), || learner.prepare(job, &games));
        if let Err(e) = prepared {
            learner.finish();
            return Err(e);
        }
        let (mut learned, mut failed, mut stopped) = (Vec::new(), Vec::new(), false);
        for (i, m) in todo.iter().enumerate() {
            if STOP.load(Ordering::SeqCst) {
                stopped = true;
                break;
            }
            let _ = job.run(&format!("{}/nav-{i}", m.game), || {
                match learner.learn(job, m, &STOP) {
                    Ok(nav) => match install_nav(&hl, m, &nav, relearn) {
                        Ok(()) => {
                            // 1.0.1: which compile of the map bots know (a playtest offers to teach them again after a change)
                            if let Some(n) = crate::tools::buildlog::nav_beside(&m.bsp, &m.name) {
                                crate::tools::buildlog::note_learned(&crate::tools::buildlog::nav_book(), &m.name, &m.bsp, &n);
                            }
                            learned.push(m.name.clone())
                        }
                        Err(e) => failed.push((m.name.clone(), e)),
                    },
                    Err(Missed::Stopped) => stopped = true,
                    Err(Missed::Failed(why)) => failed.push((m.name.clone(), why)),
                }
                // (a map that failed doesn't stop the others)
                Ok::<(), String>(())
            });
            if stopped {
                break;
            }
        }
        learner.finish();
        let lines = summary_lines(&learned, &failed, &skipped, stopped, n);
        let text = lines.iter().map(|s| s.msg.en()).collect::<Vec<_>>().join(" ");
        let mut result = json!({"learned": learned, "failed": failed.len(), "stopped": stopped, "message": text});
        put_said(&mut result, "lines", &lines);
        *RESULT.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
        if !learned.is_empty() {
            // servers on other machines look for the new files soon (once they've settled)
            for e in servers::load().into_iter().filter(|e| e.remote.is_some()) {
                servers::mark_changed(&e.id);
            }
        }
        if !stopped && learned.is_empty() {
            return Err(text);
        }
        Ok(())
    })
}

/// Stops teaching bots (the map editor's Try it with bots, as the Stop button does).
pub fn stop_learning() {
    if setup::current().kind == JOB_KIND {
        STOP.store(true, Ordering::SeqCst);
    }
}

/// How the last teaching went ({learned, failed, stopped, message}), once it's over.
pub fn learn_result() -> Option<Value> {
    RESULT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The learned nav into this computer's game: next to the map's .bsp, and over the one in
/// the other game folder too when that one is being learned again (the game would find
/// that one first otherwise). Nothing is deleted.
pub(crate) fn install_nav(hl: &Path, m: &LocalMap, nav: &Path, relearn: bool) -> Result<(), String> {
    let modified = std::fs::metadata(nav).and_then(|x| x.modified()).map_err(|e| crate::i18n::Msg::new("navs.why.savedUnreadable", "the saved file couldn't be read ({{reason}}).").arg("reason", &e).en())?;
    let mut dests = vec![m.bsp.with_file_name(format!("{}.nav", m.name))];
    if relearn {
        for g in GAMES.iter().filter(|g| **g != m.game) {
            if let Some(p) = find_file(&hl.join(g).join("maps"), &m.name, "nav") {
                dests.push(p);
            }
        }
    }
    // a differently written name of the same file is written over, not added next to it
    if let Some(p) = find_file(&hl.join(&m.game).join("maps"), &m.name, "nav") {
        dests[0] = p;
    }
    for d in dests {
        // (a nav there already, Valve's own on a Condition Zero map or the player's: kept in the
        // install record first, and put back by a full removal)
        if let (Some(game_dir), Some(name)) = (d.parent().and_then(Path::parent), d.file_name()) {
            crate::setup::record::note_original(game_dir, &format!("maps/{}", name.to_string_lossy()));
        }
        place(nav, &d, modified).map_err(|e| crate::i18n::Msg::new("navs.why.notSaved", "the file couldn't be saved in the game's maps folder ({{reason}}).").arg("reason", &e).en())?;
    }
    Ok(())
}

/// What the hidden server's console says about the learning.
#[derive(Debug, PartialEq)]
pub enum LogSays {
    Nothing,
    Saved,
    Failed(String),
}

/// ReGameDLL prints "Navigation file 'cstrike\maps\<map>.nav' saved." when the bot has
/// learned and analysed the map (cs_bot_learn.cpp UpdateSaveProcess).
pub fn read_log(text: &str, map: &str) -> LogSays {
    let lower = text.to_lowercase();
    let map = map.to_lowercase();
    if lower.lines().any(|l| l.contains("navigation file") && l.contains(&format!("{map}.nav")) && l.contains("saved")) {
        return LogSays::Saved;
    }
    if lower.contains("start position invalid") {
        return LogSays::Failed(crate::i18n::Msg::new("navs.why.noStart", "bots couldn't find a place to start on it.").en());
    }
    // Parity A (QA4-F F8): a fatal error ("FATAL ERROR (shutting down): Unable to initialize
    // Steam."): under CrossOver the server then sits there with its error and never ends
    if let Some(l) = text.lines().find(|l| l.contains("FATAL ERROR")) {
        return LogSays::Failed(crate::i18n::Msg::new("navs.why.fatal", "the hidden server stopped with an error ({{line}}).").arg("line", l.trim().chars().take(120).collect::<String>()).en());
    }
    if let Some(l) = text.lines().find(|l| l.contains("Host_Error") || l.to_lowercase().contains("couldn't spawn server")) {
        return LogSays::Failed(crate::i18n::Msg::new("navs.why.hostError", "the server couldn't load it ({{line}}).").arg("line", l.trim().chars().take(120).collect::<String>()).en());
    }
    LogSays::Nothing
}

/// The nav analysis that follows the walk, from the brain's console lines (cs_bot_learn.cpp): its step (1 hiding
/// spots, 2 encounter spots) and percent, the last one said; None before it starts. The analysis can run longer than
/// the walk on a big map (5700 areas: 9 minutes to its first 10%, 45+ in all on a slow computer).
pub fn analysis_progress(text: &str) -> Option<(u8, u32)> {
    const STEPS: [(&str, u8); 2] = [("Analyzing approach areas and hiding spots: ", 1), ("Analyzing encounter and sniper spots: ", 2)];
    let mut last = None;
    for l in text.lines() {
        // (the brain's line as it starts, since 2.0: "Analyzing the nav: N areas, in 2 steps ...")
        if l.contains("Analyzing the nav: ") {
            last = Some((1, 0));
            continue;
        }
        for (said, step) in STEPS {
            let Some(i) = l.find(said) else { continue };
            // "570 of 5701 areas"
            let mut w = l[i + said.len()..].split_whitespace();
            if let (Some(Ok(a)), Some("of"), Some(Ok(n))) = (w.next().map(str::parse::<u64>), w.next(), w.next().map(str::parse::<u64>)) {
                if n > 0 {
                    last = Some((step, ((a.min(n) * 100 + n / 2) / n) as u32));
                }
            }
        }
    }
    last
}

/// Once the analysis has started, the run goes on while it moves: given up only after this long with no new line
/// (its lines come every 10% of a step, unevenly: br_port walked anew (7170 areas) on a busy PC took 9 minutes a step
/// to 30%, then over 20 minutes for the next one with the server at a full core the whole time)
const ANALYSIS_QUIET_AT_MOST: Duration = Duration::from_secs(60 * 60);

/// Parity A (QA4-F F8): how long the hidden server may go without answering RCON: before its
/// first answer (starting, loading the map), and after one (a bot walking keeps it answering).
const FIRST_ANSWER: Duration = Duration::from_secs(300);
const QUIET_AT_MOST: Duration = Duration::from_secs(180);

/// Why the hidden server counts as gone (it ran `since` start, last answered `answered` ago),
/// or None while it's fine. While the analysis moves (`analyzing`: a new line within ANALYSIS_QUIET_AT_MOST) its
/// lines are the sign of life: it holds the engine for minutes between them, so RCON goes unanswered meanwhile
/// (br_port on a busy PC: 10% steps over 3 minutes apart, and the run was cut off at 30% as "stopped answering").
pub fn stopped_answering(since: Duration, answered: Option<Duration>, analyzing: bool) -> Option<&'static str> {
    if analyzing {
        return None;
    }
    match answered {
        None if since > FIRST_ANSWER => Some("the hidden server never answered (it may have stopped with an error)."),
        Some(a) if a > QUIET_AT_MOST => Some("the hidden server stopped answering."),
        _ => None,
    }
}

/// The models and sprites a map's entities name ("models/props/barrel.mdl"): the server
/// loads those with the map, and stops if one is missing.
pub fn referenced_files(entities: &str) -> Vec<String> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r#"(?i)"((?:models|sprites)[/\\][A-Za-z0-9_./\\ -]{1,100}\.(?:mdl|spr))""#).unwrap());
    let mut out: Vec<String> = Vec::new();
    for c in re.captures_iter(entities) {
        let p = c[1].replace('\\', "/");
        if !p.contains("..") && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// The entity text of a .bsp (lump 0).
pub(crate) fn entity_text(bsp: &Path) -> Option<String> {
    let mut f = std::fs::File::open(bsp).ok()?;
    let mut head = [0u8; 12];
    f.read_exact(&mut head).ok()?;
    let offset = u32::from_le_bytes(head[4..8].try_into().unwrap()) as u64;
    let len = (u32::from_le_bytes(head[8..12].try_into().unwrap()) as u64).min(8 << 20);
    f.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = Vec::new();
    f.take(len).read_to_end(&mut buf).ok()?;
    Some(crate::rcon::latin1(&buf))
}

/// The hidden server's start options: this computer only, never listed, and a password
/// for asking it to quit.
pub fn learn_args(game: &str, port: u16, password: &str) -> Vec<String> {
    [
        "-console", "-game", game, "-port", &port.to_string(), "+ip", "127.0.0.1", "-nomaster", "-insecure", "-condebug", "+sv_lan", "1", "+maxplayers", "4",
        "+bot_join_after_player", "0", "+bot_quota", "1", "+rcon_password", password, "+exec", LEARN_MAP_CFG,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

/// The file the hidden server loads its map from (learn_args runs it last): Valve's Linux
/// engine cuts a map name on its command line at a '-' ("+map aim_ak-colt" loads "aim_ak"),
/// and a map command in a file is read whole, as the game's own start file is (app_api.rs).
pub const LEARN_MAP_CFG: &str = "ls_learn_map.cfg";

/// Writes LEARN_MAP_CFG into the hidden server's game folder, naming `map`.
pub fn write_learn_map(game_dir: &Path, map: &str) -> Result<(), String> {
    std::fs::write(game_dir.join(LEARN_MAP_CFG), format!("// Written by Loner-Strike: the map the hidden server learns\nmap \"{map}\"\n")).map_err(|e| crate::i18n::Msg::new("navs.theHiddenServersStartFile", "The hidden server's start file couldn't be written ({{reason}}).").arg("reason", &e).en())
}

/// server.cfg of the hidden server (run at every map start): one bot, joining with nobody
/// on, and nothing that changes the map while it learns.
const LEARN_CFG: &str = "// Written by Loner-Strike: the hidden server that teaches bots maps\n\
hostname \"Loner-Strike bot teacher\"\nsv_lan 1\nmp_timelimit 0\nmp_maxrounds 0\nmp_winlimit 0\n\
bot_enable 1\nbot_quota 1\nbot_quota_mode normal\nbot_join_after_player 0\nbot_join_delay 0\nbot_join_team any\n";

/// game_init.cfg of the hidden server (run once as its game starts)
const LEARN_INIT_CFG: &str = "// Written by Loner-Strike: bots on the hidden server that teaches bots maps\nbot_enable \"1\"\n";

/// The hidden server on this computer: a copy of Valve's server (the one servers are made
/// from, downloaded first if there isn't one) in <servers folder>/.nav-learner, with no
/// plugins. It runs one map at a time, without a window and at low priority.
pub struct LocalLearner {
    client: Install,
    base: PathBuf,
    dir: PathBuf,
    /// maps copied in for one run (not Valve's own), and their navs: cleared at the end
    leftovers: Vec<PathBuf>,
}

impl LocalLearner {
    pub fn new(client: Install) -> Result<LocalLearner, String> {
        let root = servers::root_for(&client)?;
        Ok(LocalLearner { client, base: root.join(".base"), dir: root.join(".nav-learner"), leftovers: Vec::new() })
    }

    /// Parity A (QA4-F F6): ends the hidden server's Windows-side process on a Mac (by its own
    /// path, .nav-learner's hlds.exe), which ending wine's launcher leaves running.
    fn end_wine_side(&self) {
        #[cfg(target_os = "macos")]
        if self.client.kind == "crossover" {
            if let Some(win) = servers::windows_path(&self.dir.join("hlds.exe")) {
                crate::procmatch::end_wine_side(&win, Duration::from_secs(3));
            }
        }
    }

    fn spawn(&self, args: &[String], log: std::fs::File) -> Result<Child, String> {
        let hlds = servers::hlds_in(&self.dir);
        if !hlds.is_file() {
            return Err(crate::i18n::Msg::new("navs.hiddenServersFilesMissing", "The hidden server's files are missing.").en().into());
        }
        let mut cmd = servers::hlds_command(&self.client.kind, self.client.bottle.as_deref(), &self.dir, servers::game_in_args(args), true)
            .map_err(|_| crate::i18n::Msg::new("navs.hiddenServerInsideGames", "The hidden server has to be inside the game's CrossOver bottle.").en())?;
        low_priority(&mut cmd);
        cmd.args(args)
            .current_dir(&self.dir)
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(|e| e.to_string())?)
            .stderr(log);
        cmd.spawn().map_err(|e| crate::i18n::Msg::new("navs.theHiddenServerDidntStart", "The hidden server didn't start ({{reason}}).").arg("reason", &e).en())
    }

    /// The models and sprites the map names that the hidden server doesn't have, from
    /// this computer's game.
    fn copy_resources(&self, m: &LocalMap) {
        let Some(hl) = m.bsp.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) else { return };
        let Some(text) = entity_text(&m.bsp) else { return };
        let have = [self.dir.join(&m.game), self.dir.join("cstrike"), self.dir.join("valve")];
        for rel in referenced_files(&text) {
            if have.iter().any(|d| d.join(&rel).is_file()) {
                continue;
            }
            if let Some(src) = [hl.join(&m.game), hl.join("cstrike"), hl.join("valve")].iter().map(|d| d.join(&rel)).find(|p| p.is_file()) {
                let dest = self.dir.join(&m.game).join(&rel);
                if let Some(d) = dest.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                let _ = std::fs::copy(src, dest);
            }
        }
    }
}

fn has_bot_profile(gdir: &Path) -> bool {
    find_file(gdir, "botprofile", "db").is_some()
}

/// The marker Loner-Strike's bot brain (its ReGameDLL) carries.
const BRAIN: &[u8] = b"lonerstrike_mapknow";

/// Whether a game folder's server DLL is Loner-Strike's bot brain.
fn has_brain(gdir: &Path) -> bool {
    std::fs::read(gdir.join(crate::gamebin::MP)).is_ok_and(|b| b.windows(BRAIN.len()).any(|w| w == BRAIN))
}

/// Copies the game's bot brain into a hidden server's game folder: its server DLL (only when
/// it is Loner-Strike's ReGameDLL, which has the bots) and the bot profile and chatter files.
pub(crate) fn bring_bots(game: &Path, gdir: &Path) -> Result<(), String> {
    let dll_rel = crate::gamebin::MP;
    // Parity A: the brain from the game being learned, else from the other game in the same
    // Half-Life folder: setup puts the same ReGameDLL build in both, and a Condition Zero that
    // hasn't been updated since (CZ updates when it's the game picked) still learns with ours
    let siblings = game.parent().map(|hl| crate::setup::GAMES.iter().map(|(g, _)| hl.join(g)).filter(|d| d.as_path() != game).collect::<Vec<_>>()).unwrap_or_default();
    let found = std::iter::once(game.to_path_buf()).chain(siblings).find(|d| has_brain(d));
    let Some(src_game) = found else {
        return Err(if game.join(dll_rel).is_file() {
            crate::i18n::Msg::new("navs.otherBrain", "Your game has a different server DLL than Loner-Strike's bot brain, so bots can't learn maps with it. Open Mods and click Repair, then try again.").en()
        } else {
            crate::i18n::Msg::new("navs.noBrain", "Your game's bot brain isn't installed. Open Mods and click Repair, then try again.").en()
        });
    };
    let bytes = std::fs::read(src_game.join(dll_rel)).map_err(|e| crate::i18n::Msg::new("navs.botBrainCouldntRead", "The bot brain couldn't be read ({{reason}}).").arg("reason", &e).en())?;
    let dest = gdir.join(dll_rel);
    if let Some(d) = dest.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&dest, &bytes).map_err(|e| crate::i18n::Msg::new("navs.botBrainCouldntCopied", "The bot brain couldn't be copied ({{reason}}).").arg("reason", &e).en())?;
    for name in ["botprofile", "botchatter"] {
        if let Some(p) = find_file(game, name, "db") {
            let file = p.file_name().map(|f| f.to_owned()).unwrap_or_default();
            std::fs::copy(&p, gdir.join(file)).map_err(|e| crate::i18n::Msg::new("navs.botFilesCouldntCopied", "The bot files couldn't be copied ({{reason}}).").arg("reason", &e).en())?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn low_priority(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    // SAFETY: setpriority only changes the new process's own scheduling, between fork and exec
    unsafe {
        cmd.pre_exec(|| {
            libc::setpriority(libc::PRIO_PROCESS, 0, 15);
            Ok(())
        });
    }
}

#[cfg(windows)]
fn low_priority(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    // CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS
    cmd.creation_flags(0x0800_0000 | 0x0000_4000);
}

/// A UDP port nothing on this computer is using (the servers' own ports aside).
fn free_port() -> Result<u16, String> {
    let taken: HashSet<u16> = servers::load().iter().filter(|e| e.remote.is_none()).map(|e| e.port).collect();
    (27090..27140)
        // (the hidden server binds 127.0.0.1: nothing else is bound to look, so Windows' firewall never asks)
        .find(|p| !taken.contains(p) && crate::sys::udp_port_free(Some("127.0.0.1"), *p))
        .ok_or_else(|| crate::i18n::Msg::new("navs.noFreePortHidden", "No free port for the hidden server.").en())
}

/// New text in a log since `from` (moved on to its end).
fn read_new(path: &Path, from: &mut u64) -> String {
    let Ok(mut f) = std::fs::File::open(path) else { return String::new() };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    if len < *from {
        *from = 0;
    }
    if f.seek(SeekFrom::Start(*from)).is_err() {
        return String::new();
    }
    let mut buf = Vec::new();
    let _ = f.take(1 << 20).read_to_end(&mut buf);
    *from += buf.len() as u64;
    crate::rcon::latin1(&buf)
}

impl Learner for LocalLearner {
    fn prepare(&mut self, job: &Job, games: &[String]) -> Result<(), String> {
        for g in games {
            if !(servers::hlds_in(&self.base).is_file() && self.base.join(g).join("liblist.gam").is_file()) {
                job.detail(&crate::i18n::Msg::new("navs.detail.download", "Downloading the server from Valve (the first time only, about 1 GB)").en());
                servers::ensure_steamcmd(job)?;
                servers::download_hlds(job, &self.base, g)?;
            }
        }
        job.detail(&crate::i18n::Msg::new("navs.detail.copying", "Copying the server's files").en());
        std::fs::create_dir_all(&self.dir).map_err(|e| crate::i18n::Msg::new("navs.couldntMakeTheHiddenServers", "Couldn't make the hidden server's folder ({{reason}}).").arg("reason", &e).en())?;
        let _ = std::fs::write(self.dir.join(".loner-strike-learner"), "bots learn maps here");
        servers::copy_tree(&self.base, &self.dir, false, &|rel: &Path| rel.components().next().is_some_and(|c| c.as_os_str() != "steamapps"))?;
        for g in games {
            let gdir = self.dir.join(g);
            // Valve's servers run Valve's bots (CS 1.6's has none; Condition Zero's has its own):
            // the bots learn with Loner-Strike's brain on both (its ReGameDLL and bot files), so
            // what they learn is what our bots use (Parity A: CZ was learned by Valve's bots)
            if !has_brain(&gdir) {
                job.detail(&crate::i18n::Msg::new("navs.detail.bots", "Bringing the bots in from your game").en());
                bring_bots(&self.client.hl.join(g), &gdir)?;
            }
            if !has_bot_profile(&gdir) {
                return Err(crate::i18n::Msg::new("navs.valvesServerForCameWithout", "Valve's server for {{game}} came without bots and your game has none to lend it. Open Mods and click Repair, then try again.").arg("game", &(setup::game_name(g))).en());
            }
            std::fs::write(gdir.join("server.cfg"), LEARN_CFG).map_err(|e| e.to_string())?;
            // ReGameDLL lets bots into a CS 1.6 dedicated server only with bot_enable 1 when the
            // game starts (game_init.cfg; server.cfg runs too late, and without it no bot cvar or
            // command exists): as setup does for the game (setup::core::enable_bots)
            std::fs::write(gdir.join("game_init.cfg"), LEARN_INIT_CFG).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn learn(&mut self, job: &Job, m: &LocalMap, stop: &AtomicBool) -> Result<PathBuf, Missed> {
        let fail = |e: String| Missed::Failed(e);
        let maps = self.dir.join(&m.game).join("maps");
        std::fs::create_dir_all(&maps).map_err(|e| fail(e.to_string()))?;
        job.detail(&crate::i18n::Msg::new("navs.detail.loading", "Loading the map").en());
        let bsp = maps.join(format!("{}.bsp", m.name));
        let stock = self.base.join(&m.game).join("maps").join(format!("{}.bsp", m.name)).is_file();
        // this computer's own version, so the nav matches the map players have
        std::fs::copy(&m.bsp, &bsp).map_err(|e| fail(crate::i18n::Msg::new("navs.why.mapNotCopied", "the map couldn't be copied ({{reason}}).").arg("reason", &e).en()))?;
        self.copy_resources(m);
        // the hidden server's own folder: an old nav there (Condition Zero ships some) goes
        let nav = maps.join(format!("{}.nav", m.name));
        while let Some(p) = find_file(&maps, &m.name, "nav") {
            if std::fs::remove_file(&p).is_err() {
                return Err(fail(crate::i18n::Msg::new("navs.why.oldFile", "an old file in the hidden server's folder couldn't be cleared.").en()));
            }
        }
        let port = free_port().map_err(fail)?;
        let password: String = {
            use rand::Rng;
            let mut rng = rand::thread_rng();
            (0..20).map(|_| rng.sample(rand::distributions::Alphanumeric) as char).collect()
        };
        let logs = [self.dir.join("qconsole.log"), self.dir.join(&m.game).join("qconsole.log"), self.dir.join("learn-server.log")];
        let mut from: Vec<u64> = logs.iter().map(|p| std::fs::metadata(p).map(|x| x.len()).unwrap_or(0)).collect();
        let out = std::fs::File::create(&logs[2]).map_err(|e| fail(e.to_string()))?;
        from[2] = 0;
        // (one left from an earlier run that never ended: it would hold the files and a port)
        self.end_wine_side();
        write_learn_map(&self.dir.join(&m.game), &m.name).map_err(fail)?;
        let args = learn_args(&m.game, port, &password);
        let mut child = self.spawn(&args, out).map_err(fail)?;
        sys::tie_to_app(&child);
        let mut started = Instant::now();
        // (the hidden servers' retry rules: crate::tools::health::retry_reason)
        let (mut steam, mut hang) = (0u32, 0u32);
        let rcon = crate::rcon::Rcon::at(password.clone(), "127.0.0.1", port);
        let mut answered: Option<Instant> = None;
        let mut asked = Instant::now();
        let mut text = String::new();
        let mut last: Option<(u64, SystemTime)> = None;
        // the analysis's progress and when it last moved
        let mut analysis: Option<((u8, u32), Instant)> = None;
        let result = loop {
            for _ in 0..10 {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
            if stop.load(Ordering::SeqCst) {
                break Err(Missed::Stopped);
            }
            for (p, f) in logs.iter().zip(from.iter_mut()) {
                text.push_str(&read_new(p, f));
            }
            // (from the last restart on: a start tried again isn't this map's failure)
            let says = read_log(crate::tools::health::after_restart(&text), &m.name);
            // done: the file is there and whole (said so, or the same on two looks)
            // saved, but with no areas in it: the bot found nothing it could walk on from where
            // it started, and waiting won't change that
            if says == LogSays::Saved && file_area_count(&nav) == Some(0) {
                break Err(fail(EMPTY_NAV.into()));
            }
            let now = std::fs::metadata(&nav).ok().filter(|x| learned_nav(&nav, x.len())).and_then(|x| Some((x.len(), x.modified().ok()?)));
            if let Some(now) = now.filter(|_| read_head(&nav).is_some()) {
                if says == LogSays::Saved || last == Some(now) {
                    break Ok(nav.clone());
                }
                last = Some(now);
            }
            let closed = matches!(child.try_wait(), Ok(Some(_)));
            let waited = if answered.is_none() { started.elapsed() } else { Duration::ZERO };
            if let Some(why) = crate::tools::health::retry_reason(&text, closed, waited, steam, hang) {
                if why == "steam" {
                    steam += 1;
                } else {
                    hang += 1;
                }
                job.detail(&crate::tools::health::retry_detail(why));
                let r = crate::tools::health::restart_hidden(&mut child, &self.dir, &logs[2], why, |out| self.spawn(&args, out));
                if let Err(e) = r {
                    break Err(fail(e));
                }
                started = Instant::now();
                answered = None;
                analysis = None;
                continue;
            }
            if let LogSays::Failed(why) = &says {
                break Err(fail(crate::tools::health::closed_why(&text, why)));
            }
            if closed {
                break Err(fail(crate::tools::health::closed_why(&text, "the hidden server closed while loading it.")));
            }
            if let Some(p) = analysis_progress(crate::tools::health::after_restart(&text)) {
                if analysis.map(|(was, _)| was) != Some(p) {
                    analysis = Some((p, Instant::now()));
                }
            }
            // (the walk has its limit; an analysis that keeps moving is never cut off - it only shows how far it is)
            match analysis {
                Some((_, moved)) if moved.elapsed() > ANALYSIS_QUIET_AT_MOST => {
                    break Err(fail(crate::i18n::Msg::new("navs.why.analysisStuck", "the nav analysis stopped moving (no progress in an hour).").en()));
                }
                None if started.elapsed() > LEARN_LIMIT => {
                    break Err(fail(crate::i18n::Msg::new("navs.why.tooLong", "it took longer than 45 minutes.").en()));
                }
                _ => {}
            }
            // still there? (a server that hit an error can sit with it, its process alive)
            if asked.elapsed() >= Duration::from_secs(20) {
                asked = Instant::now();
                if rcon.send("status").is_ok() {
                    answered = Some(Instant::now());
                }
                let analyzing = analysis.is_some_and(|(_, moved)| moved.elapsed() <= ANALYSIS_QUIET_AT_MOST);
                if let Some(why) = stopped_answering(started.elapsed(), answered.map(|a| a.elapsed()), analyzing) {
                    break Err(fail(why.into()));
                }
            }
            let mins = started.elapsed().as_secs() / 60;
            job.detail(&match analysis {
                Some(((step, pct), _)) => crate::i18n::Msg::new("navs.detail.analyzing", "Analyzing the nav: step {{step}} of 2, {{pct}}% ({{mins}} min so far)").arg("step", step).arg("pct", pct).arg("mins", mins).en(),
                None if mins == 0 => crate::i18n::Msg::new("navs.detail.walking", "A bot is walking the map").en(),
                None => crate::i18n::Msg::new("navs.detail.walkingFor", "A bot is walking the map ({{mins}} min so far)").arg("mins", mins).en(),
            });
        };
        // asked to quit, then ended if it hasn't
        let _ = rcon.send("quit");
        for _ in 0..25 {
            if matches!(child.try_wait(), Ok(Some(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        sys::stop_child(child, Duration::from_secs(3));
        // Parity A (QA4-F F6): under CrossOver the server itself outlives wine's launcher
        self.end_wine_side();
        // a map that isn't Valve's goes again at the end (no second copy kept)
        if !stock {
            self.leftovers.extend([bsp, nav]);
        }
        result
    }

    fn finish(&mut self) {
        for p in self.leftovers.drain(..) {
            let _ = std::fs::remove_file(p);
        }
    }
}

// ---- API (the app window only) ------------------------------------------------------------

fn forbidden() -> (StatusCode, Json<Value>) {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

fn answer(r: Result<Value, String>) -> (StatusCode, Json<Value>) {
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => (StatusCode::OK, Json(json!({"error": e}))),
    }
}

const INTERNAL: &str = "Loner-Strike hit an internal error. Try again, and copy the diagnostics from Settings if it keeps happening.";

#[derive(Deserialize)]
struct SendReq {
    map: String,
}

async fn api_send(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<SendReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    let Some(game) = st.local_game() else { return answer(Err(crate::i18n::Msg::new("navs.setUpTheGameFirst", "Set up the game first.").en().into())) };
    let r = tokio::task::spawn_blocking(move || {
        if !servers::safe_map(&req.map) {
            return Err(crate::i18n::Msg::new("extras.thatIsntAMapName", "That isn't a map name.").en());
        }
        send_map(&game.hl, &req.map)
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

#[derive(Deserialize)]
struct LearnReq {
    maps: Vec<String>,
    #[serde(default)]
    relearn: bool,
}

async fn api_learn(State(st): State<Shared>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>, Json(req): Json<LearnReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    let r = tokio::task::spawn_blocking(move || {
        let client = servers::client(&st).ok_or_else(|| crate::i18n::Msg::new("tools.studio.settings.setGameComputerFirst", "Set up the game on this computer first.").en())?;
        start_learning(client, req.maps, req.relearn).map(|job| json!({"ok": true, "job": job}))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

async fn api_learn_stop(headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, phone: Option<axum::Extension<crate::server::OnPhone>>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) || !crate::server::owner(&on, &phone) {
        return forbidden();
    }
    let job = setup::current();
    if job.kind != JOB_KIND || job.state != "running" {
        return answer(Err(crate::i18n::Msg::new("navs.botsArentLearningMapsRight", "Bots aren't learning maps right now.").en().into()));
    }
    STOP.store(true, Ordering::SeqCst);
    answer(Ok(json!({"ok": true})))
}

async fn api_learn_result() -> Json<Value> {
    Json(json!({"result": RESULT.lock().unwrap_or_else(|e| e.into_inner()).clone()}))
}

/// The app window and the owner's phone (never the sharing listener).
pub fn owner_routes() -> Router<Shared> {
    Router::new()
        .route("/api/navs/send", post(api_send))
        .route("/api/navs/learn", route_get(api_learn_result).post(api_learn))
        .route("/api/navs/learn/stop", post(api_learn_stop))
}

// Terrain: the app's own learner on a terrain map (opt-in)
#[cfg(test)]
mod terrain_learn {
    use super::*;

    /// The app's own nav learner (the hidden server, this computer's bot brain) on a map with
    /// terrain: `LS_APP_DIR=<scratch> LS_SERVERS_DIR=<servers folder with .base> LS_LEARN_HL=<a
    /// Half-Life folder with cstrike/maps/<map>.bsp and the brain> LS_LEARN_MAP=de_ls_hills
    /// cargo test learns_a_terrain_map -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn learns_a_terrain_map() {
        let (Ok(hl), Ok(map)) = (std::env::var("LS_LEARN_HL"), std::env::var("LS_LEARN_MAP")) else {
            println!("set LS_LEARN_HL and LS_LEARN_MAP to run this");
            return;
        };
        let hl = PathBuf::from(hl);
        let client = Install { hl: hl.clone(), kind: if cfg!(windows) { "windows".into() } else { "linux".into() }, bottle: None, games: vec!["cstrike".into()], dedicated: false };
        let t0 = Instant::now();
        start_learning(client, vec![map.clone()], true).unwrap();
        // (30 minutes at most)
        while t0.elapsed() < Duration::from_secs(30 * 60) {
            std::thread::sleep(Duration::from_secs(5));
            if setup::current().state != "running" {
                break;
            }
        }
        let v = setup::current();
        println!("LEARN state {} error {:?} in {:.0} s; {:?}", v.state, v.error, t0.elapsed().as_secs_f64(), RESULT.lock().unwrap().clone());
        let nav = hl.join("cstrike").join("maps").join(format!("{map}.nav"));
        let areas = file_area_count(&nav);
        println!("NAV {} areas {:?}", nav.display(), areas);
        assert!(areas.unwrap_or(0) > 0, "learned a nav with areas");
    }
}

#[cfg(test)]
mod tests {

    /// A nav is judged by its areas, not its size: the editor's starter room (one open 1024 x
    /// 1024 floor) learns to a single area, 79 bytes, which the 1 KB rule took for empty
    #[test]
    fn small_navs_with_areas_count_as_learned() {
        let hex = "cefaedfe050000003096000000000100000001000000000000fac30000fac39304003d0000fa430000fa439304003d9304003d9304003d000000000000000000000000000000000000000000000000";
        let room: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
        assert_eq!(room.len(), 79);
        assert_eq!(parse_head(&room).unwrap().bsp_size, Some(38448));
        assert_eq!(area_count(&room), Some(1));
        // places before the count are skipped: two named places, then 3 areas
        let mut named = room[..12].to_vec();
        named.extend(2u16.to_le_bytes());
        for p in ["BombsiteA", "CTSpawn"] {
            named.extend(((p.len() + 1) as u16).to_le_bytes());
            named.extend(p.as_bytes());
            named.push(0);
        }
        named.extend(3u32.to_le_bytes());
        assert_eq!(area_count(&named), Some(3));
        // none at all, and a file cut short
        let mut none = room[..14].to_vec();
        none.extend(0u32.to_le_bytes());
        assert_eq!(area_count(&none), Some(0));
        assert_eq!(area_count(&room[..13]), None);
        let dir = std::env::temp_dir().join(format!("ls-navareas-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("room.nav"), dir.join("none.nav"));
        std::fs::write(&a, &room).unwrap();
        std::fs::write(&b, &none).unwrap();
        assert!(learned_nav(&a, 79));
        assert!(!learned_nav(&b, 18));
        std::fs::remove_dir_all(&dir).ok();
    }
    use super::*;

    // a learn that was started again after Steam didn't answer: only the new attempt is read
    #[test]
    fn a_retried_learn_reads_only_the_new_attempt() {
        let log = format!("FATAL ERROR (shutting down): Unable to initialize Steam\n{}\nL 11/16/2026 - 10:00:00: Navigation file 'maps/de_x.nav' saved.\n", crate::tools::health::RESTART_MARK);
        assert!(matches!(read_log(&log, "de_x"), LogSays::Saved));
        assert!(matches!(read_log(crate::tools::health::after_restart(&log), "de_x"), LogSays::Saved));
        let only_old = format!("FATAL ERROR (shutting down): Unable to initialize Steam\n{}\nloading\n", crate::tools::health::RESTART_MARK);
        assert!(matches!(read_log(crate::tools::health::after_restart(&only_old), "de_x"), LogSays::Nothing));
        assert!(matches!(read_log(&only_old, "de_x"), LogSays::Failed(_)), "without the mark the old error would end it");
    }

    #[test]
    fn bring_bots_takes_only_our_brain() {
        let game = temp("bots-game");
        let server = temp("bots-server");
        std::fs::create_dir_all(game.join("dlls")).unwrap();
        // Valve's DLL (no bots): refused, nothing copied
        std::fs::write(game.join(crate::gamebin::MP), b"valve server code").unwrap();
        std::fs::write(game.join("BotProfile.db"), b"profiles").unwrap();
        assert!(bring_bots(&game, &server).is_err());
        assert!(!has_bot_profile(&server));
        // ours: the DLL and the bot files come over
        std::fs::write(game.join(crate::gamebin::MP), b"...lonerstrike_mapknow...").unwrap();
        std::fs::write(game.join("BotChatter.db"), b"chatter").unwrap();
        bring_bots(&game, &server).unwrap();
        assert!(has_bot_profile(&server) && server.join("BotChatter.db").is_file());
        assert_eq!(std::fs::read(server.join(crate::gamebin::MP)).unwrap(), b"...lonerstrike_mapknow...");
        assert!(LEARN_CFG.contains("bot_enable 1"));
        assert!(crate::setup::core::enable_bots(LEARN_INIT_CFG).is_none(), "game_init.cfg already turns bots on");
    }

    #[test]
    fn condition_zero_learns_with_our_brain() {
        // Parity A: Valve's CZ server ships a bot profile, which used to mean "keep Valve's bots";
        // and a CZ install not updated since keeps an older ReGameDLL: the brain comes from CS 1.6
        let hl = temp("bots-hl-cz");
        let (cs, cz) = (hl.join("cstrike"), hl.join("czero"));
        for g in [&cs, &cz] {
            std::fs::create_dir_all(g.join("dlls")).unwrap();
        }
        std::fs::write(cs.join(crate::gamebin::MP), b"...lonerstrike_mapknow v2...").unwrap();
        std::fs::write(cz.join(crate::gamebin::MP), b"ReGameDLL 5.30.0.814-dev (older)").unwrap();
        std::fs::write(cz.join("BotProfile.db"), b"cz profiles").unwrap();
        let server = temp("bots-server-cz");
        std::fs::create_dir_all(server.join("dlls")).unwrap();
        std::fs::write(server.join(crate::gamebin::MP), b"valve cz server code").unwrap();
        std::fs::write(server.join("BotProfile.db"), b"valve cz profiles").unwrap();
        assert!(has_bot_profile(&server) && !has_brain(&server));
        bring_bots(&cz, &server).unwrap();
        assert!(has_brain(&server));
        assert_eq!(std::fs::read(server.join(crate::gamebin::MP)).unwrap(), b"...lonerstrike_mapknow v2...");
        // CZ's own bot profile (the game's) is what the brain reads there
        assert_eq!(std::fs::read(server.join("BotProfile.db")).unwrap(), b"cz profiles");
        // no brain in either game: refused, with the repair hint
        std::fs::write(cs.join(crate::gamebin::MP), b"valve").unwrap();
        assert!(bring_bots(&cz, &server).unwrap_err().contains("Repair"));
    }

    fn nav_bytes(version: u32, bsp: u32, len: usize) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend(NAV_MAGIC.to_le_bytes());
        b.extend(version.to_le_bytes());
        b.extend(bsp.to_le_bytes());
        b.resize(len, 7);
        b
    }

    fn write_at(path: &Path, bytes: &[u8], age: Duration) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
        std::fs::File::options().write(true).open(path).unwrap().set_modified(SystemTime::now() - age).unwrap();
    }

    fn temp(prefix: &str) -> PathBuf {
        sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), prefix).unwrap()
    }

    fn server(dir: &Path, game: &str) -> Entry {
        serde_json::from_value(json!({"id": "t", "name": "Test", "game": game, "port": 27016, "dir": dir, "kind": "windows", "bottle": null, "ready": true})).unwrap()
    }

    const HOUR: Duration = Duration::from_secs(3600);

    #[test]
    fn nav_heads() {
        assert_eq!(parse_head(&nav_bytes(5, 1234, 12)), Some(NavHead { version: 5, bsp_size: Some(1234) }));
        assert_eq!(parse_head(&nav_bytes(3, 1234, 12)), Some(NavHead { version: 3, bsp_size: None }));
        assert_eq!(parse_head(b"not a nav file"), None);
        assert_eq!(parse_head(&nav_bytes(5, 1, 12)[..6]), None, "cut short");
    }

    #[test]
    fn picks_the_right_version_newest_first() {
        let now = SystemTime::now();
        let n = |game: &str, size: Option<u32>, age: u64| Nav { path: PathBuf::new(), file: "x.nav".into(), game: game.into(), modified: now - Duration::from_secs(age), bsp_size: size };
        let navs = vec![n("cstrike", Some(100), 50), n("czero", Some(200), 10)];
        // the server's map decides, whichever game folder the nav is in
        assert_eq!(pick(&navs, "cstrike", Some(100)).unwrap().game, "cstrike");
        assert_eq!(pick(&navs, "cstrike", Some(200)).unwrap().game, "czero");
        assert!(pick(&navs, "cstrike", Some(300)).is_none(), "a different version of the map");
        // no map to check against: only the server's own game
        assert_eq!(pick(&navs, "czero", None).unwrap().game, "czero");
        let both = vec![n("cstrike", Some(100), 50), n("czero", Some(100), 10)];
        assert_eq!(pick(&both, "cstrike", Some(100)).unwrap().game, "czero", "the newest");
    }

    #[test]
    fn local_navs_leave_out_partial_and_fresh_files() {
        let hl = temp("navs-local-");
        write_at(&hl.join("cstrike/maps/de_ok.nav"), &nav_bytes(5, 10, 4000), HOUR);
        write_at(&hl.join("czero/maps/de_ok.nav"), &nav_bytes(5, 20, 4000), HOUR);
        write_at(&hl.join("cstrike/maps/de_small.nav"), &nav_bytes(5, 10, 200), HOUR);
        write_at(&hl.join("cstrike/maps/de_new.nav"), &nav_bytes(5, 10, 4000), Duration::from_secs(5));
        write_at(&hl.join("cstrike/maps/de_junk.nav"), &[0u8; 4000], HOUR);
        let l = local_navs(&hl, SystemTime::now());
        assert_eq!(l.usable.len(), 1);
        assert_eq!(l.usable["de_ok"].len(), 2, "from both games");
        assert!(l.fresh.contains("de_new"));
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn copies_only_newer_and_never_deletes() {
        let root = temp("navs-copy-");
        let (hl, srv) = (root.join("game"), root.join("srv"));
        write_at(&hl.join("cstrike/maps/de_a.bsp"), &[0u8; 10], HOUR);
        write_at(&hl.join("cstrike/maps/de_a.nav"), &nav_bytes(5, 10, 3000), 2 * HOUR);
        write_at(&hl.join("cstrike/maps/de_b.nav"), &nav_bytes(5, 10, 3000), 2 * HOUR);
        write_at(&hl.join("cstrike/maps/de_c.nav"), &nav_bytes(5, 10, 3000), 2 * HOUR);
        write_at(&hl.join("cstrike/maps/de_d.nav"), &nav_bytes(5, 99, 3000), 2 * HOUR);
        // the server: an older de_b, a newer de_c (its bots learned it), its own de_z,
        // and a de_d.bsp of another version
        write_at(&srv.join("cstrike/maps/de_b.nav"), &nav_bytes(5, 10, 2000), 3 * HOUR);
        write_at(&srv.join("cstrike/maps/de_c.nav"), &nav_bytes(5, 10, 2500), HOUR);
        write_at(&srv.join("cstrike/maps/de_z.nav"), &nav_bytes(5, 10, 2500), HOUR);
        write_at(&srv.join("cstrike/maps/de_d.bsp"), &[0u8; 50], HOUR);
        let e = server(&srv, "cstrike");
        let local = local_navs(&hl, SystemTime::now());
        let mut s = copy_with(&e, &hl, &local, None, true, &|| Loaded::Stopped);
        s.sent.sort();
        assert_eq!(s.sent, ["de_a", "de_b"]);
        assert_eq!(s.had, ["de_c"]);
        assert_eq!(s.other_version, ["de_d"]);
        let len = |m: &str| std::fs::metadata(srv.join("cstrike/maps").join(m)).unwrap().len();
        assert_eq!((len("de_a.nav"), len("de_b.nav"), len("de_c.nav"), len("de_z.nav")), (3000, 3000, 2500, 2500));
        assert!(!srv.join("cstrike/maps/de_d.nav").exists());
        // a second round has nothing to do
        let again = copy_with(&e, &hl, &local, None, true, &|| Loaded::Stopped);
        assert!(again.sent.is_empty() && again.had.len() == 3);
        // one map only
        write_at(&hl.join("cstrike/maps/de_a.nav"), &nav_bytes(5, 10, 3100), Duration::from_secs(120));
        write_at(&hl.join("cstrike/maps/de_b.nav"), &nav_bytes(5, 10, 3100), Duration::from_secs(120));
        let local = local_navs(&hl, SystemTime::now());
        assert_eq!(copy_with(&e, &hl, &local, Some("DE_A"), false, &|| Loaded::Stopped).sent, ["de_a"]);
        assert_eq!(len("de_b.nav"), 3000);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// map knowledge bytes: the brain's file head (navpack::lsv_done), finished or not
    fn lsv(done: bool, len: usize) -> Vec<u8> {
        let mut b = vec![0u8; len.max(64)];
        b[0..4].copy_from_slice(&0x3256_534Cu32.to_le_bytes());
        b[16..20].copy_from_slice(&(if done { 4u32 } else { 1 }).to_le_bytes());
        b
    }

    /// S-035: knowledge goes with a nav just placed whatever the server had (that was for the nav
    /// replaced); next to a nav already there only when that nav is ours, and then a finished one
    /// beats an unfinished one whatever the dates
    #[test]
    fn knowledge_follows_our_nav() {
        let root = temp("navs-lsv-");
        let (hl, srv) = (root.join("game"), root.join("srv"));
        let maps = hl.join("cstrike/maps");
        let smaps = srv.join("cstrike/maps");
        for m in ["de_new", "de_same", "de_part", "de_mine"] {
            write_at(&maps.join(format!("{m}.bsp")), &[0u8; 10], 3 * HOUR);
        }
        // placed: the server had an older nav, and newer knowledge (its brain's, for that nav)
        write_at(&maps.join("de_new.nav"), &nav_bytes(5, 10, 3000), 2 * HOUR);
        write_at(&maps.join("de_new.lsv"), &lsv(true, 100), 2 * HOUR);
        write_at(&smaps.join("de_new.nav"), &nav_bytes(5, 10, 2000), 3 * HOUR);
        write_at(&smaps.join("de_new.lsv"), &lsv(false, 80), HOUR / 2);
        // already ours, the server's knowledge unfinished and newer: ours (finished) goes
        let same = nav_bytes(5, 10, 3300);
        write_at(&maps.join("de_same.nav"), &same, 2 * HOUR);
        write_at(&maps.join("de_same.lsv"), &lsv(true, 110), 2 * HOUR);
        write_at(&smaps.join("de_same.nav"), &same, 2 * HOUR);
        write_at(&smaps.join("de_same.lsv"), &lsv(false, 90), HOUR / 2);
        // already ours, the server's finished and ours unfinished but newer: the server's stays
        let part = nav_bytes(5, 10, 3400);
        write_at(&maps.join("de_part.nav"), &part, 2 * HOUR);
        write_at(&maps.join("de_part.lsv"), &lsv(false, 120), HOUR / 2);
        write_at(&smaps.join("de_part.nav"), &part, 2 * HOUR);
        write_at(&smaps.join("de_part.lsv"), &lsv(true, 95), HOUR);
        // the server's own nav (newer, not ours): our knowledge never goes next to it
        write_at(&maps.join("de_mine.nav"), &nav_bytes(5, 10, 3500), 2 * HOUR);
        write_at(&maps.join("de_mine.lsv"), &lsv(true, 130), HOUR / 4);
        write_at(&smaps.join("de_mine.nav"), &nav_bytes(5, 10, 2600), HOUR);
        let e = server(&srv, "cstrike");
        let mut s = copy_with(&e, &hl, &local_navs(&hl, SystemTime::now()), None, true, &|| Loaded::Stopped);
        s.sent.sort();
        s.had.sort();
        assert_eq!(s.sent, ["de_new"]);
        assert_eq!(s.had, ["de_mine", "de_part", "de_same"]);
        let len = |f: &str| std::fs::metadata(smaps.join(f)).map(|m| m.len()).unwrap_or(0);
        assert_eq!(len("de_new.lsv"), 100, "placed with its nav, over the server's newer one");
        assert_eq!(len("de_same.lsv"), 110, "finished beats unfinished");
        assert_eq!(len("de_part.lsv"), 95, "a finished one is never replaced by an unfinished one");
        assert!(!smaps.join("de_mine.lsv").exists(), "not next to a nav that isn't ours");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// S-035: a map the server is playing on a nav of its own waits (nav and knowledge), and goes
    /// in once it plays another map; one it plays with no nav (its bots learning) goes in at once.
    /// What it's playing is only asked when something would change.
    #[test]
    fn a_map_being_played_waits_for_the_next_map() {
        let root = temp("navs-live-");
        let (hl, srv) = (root.join("game"), root.join("srv"));
        let maps = hl.join("cstrike/maps");
        let smaps = srv.join("cstrike/maps");
        for m in ["de_a", "de_b"] {
            write_at(&maps.join(format!("{m}.bsp")), &[0u8; 10], 3 * HOUR);
            write_at(&maps.join(format!("{m}.nav")), &nav_bytes(5, 10, 3000), 2 * HOUR);
            write_at(&maps.join(format!("{m}.lsv")), &lsv(true, 100), 2 * HOUR);
        }
        write_at(&smaps.join("de_a.nav"), &nav_bytes(5, 10, 2000), 3 * HOUR);
        write_at(&smaps.join("de_a.lsv"), &lsv(false, 70), HOUR / 2);
        let e = server(&srv, "cstrike");
        let local = local_navs(&hl, SystemTime::now());
        let s = copy_with(&e, &hl, &local, Some("de_a"), true, &|| Loaded::Map("DE_A".into()));
        assert_eq!((s.sent.len(), s.waiting.clone()), (0, vec!["de_a".to_string()]));
        assert_eq!(std::fs::metadata(smaps.join("de_a.nav")).unwrap().len(), 2000, "the nav the brain loaded stays");
        assert_eq!(std::fs::metadata(smaps.join("de_a.lsv")).unwrap().len(), 70);
        // not answering: can't tell which map, so the same
        assert_eq!(copy_with(&e, &hl, &local, Some("de_a"), true, &|| Loaded::Unknown).waiting, ["de_a"]);
        // playing de_a with no nav for de_b: de_b goes in at once
        assert_eq!(copy_with(&e, &hl, &local, Some("de_b"), true, &|| Loaded::Map("de_b".into())).sent, ["de_b"]);
        // the next map: de_a goes in, its knowledge with it
        let s = copy_with(&e, &hl, &local, None, true, &|| Loaded::Map("de_b".into()));
        assert_eq!((s.sent.clone(), s.waiting.len()), (vec!["de_a".to_string()], 0));
        assert_eq!(std::fs::metadata(smaps.join("de_a.nav")).unwrap().len(), 3000);
        assert_eq!(std::fs::metadata(smaps.join("de_a.lsv")).unwrap().len(), 100);
        // nothing left to change: what it's playing isn't asked
        let again = copy_with(&e, &hl, &local, None, true, &|| panic!("asked for nothing"));
        assert!(again.sent.is_empty() && again.waiting.is_empty());
        assert!(Loaded::Map("de_a".into()).holds("de_a", true) && !Loaded::Map("de_a".into()).holds("de_a", false));
        assert!(!Loaded::Stopped.holds("de_a", true) && Loaded::Unknown.holds("de_x", true));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// T-012: a server on another machine with a nav of its own (one this computer's copy doesn't
    /// have, older than ours) that's playing that map: ours waits (not put in the copy, so the
    /// upload doesn't send it) and goes in once it plays another map. A map it has no nav for goes
    /// at once, and one it has a newer nav for is left alone.
    #[test]
    fn a_machines_own_nav_waits_while_it_plays_the_map() {
        let root = temp("navs-remote-");
        let (hl, srv) = (root.join("game"), root.join("srv"));
        let maps = hl.join("cstrike/maps");
        for m in ["de_a", "de_b", "de_c"] {
            write_at(&maps.join(format!("{m}.bsp")), &[0u8; 10], 3 * HOUR);
            write_at(&maps.join(format!("{m}.nav")), &nav_bytes(5, 10, 3000), 2 * HOUR);
            write_at(&maps.join(format!("{m}.lsv")), &lsv(true, 100), 2 * HOUR);
        }
        let mut e = server(&srv, "cstrike");
        e.id = format!("t012-{}", std::process::id());
        e.remote = Some(serde_json::from_value(json!({"host": "203.0.113.9", "key": "k"})).unwrap());
        let ours = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs_f64() - 2.0 * 3600.0;
        // the machine learned de_a itself (older than ours) and de_c later than ours; no de_b
        let machine = |_: &crate::remote::RemoteInfo| -> Result<HashMap<String, f64>, String> { Ok(HashMap::from([("de_a".to_string(), ours - 3600.0), ("de_c".to_string(), ours + 60.0)])) };
        let local = local_navs(&hl, SystemTime::now());
        let smaps = srv.join("cstrike/maps");
        let s = copy_listing(&e, &hl, &local, Some("de_a"), true, &|| Loaded::Map("de_a".into()), &machine);
        assert_eq!((s.sent.len(), s.waiting.clone()), (0, vec!["de_a".to_string()]));
        assert!(!smaps.join("de_a.nav").exists() && !smaps.join("de_a.lsv").exists(), "nothing in the copy to upload");
        assert_eq!(copy_listing(&e, &hl, &local, Some("de_a"), true, &|| Loaded::Unknown, &machine).waiting, ["de_a"]);
        // playing de_b, which it has no nav for: de_b goes at once, de_a still not (another map now: it goes)
        let mut s = copy_listing(&e, &hl, &local, None, true, &|| Loaded::Map("de_b".into()), &machine);
        s.sent.sort();
        assert_eq!((s.sent, s.had, s.waiting.len()), (vec!["de_a".to_string(), "de_b".to_string()], vec!["de_c".to_string()], 0));
        assert_eq!(std::fs::metadata(smaps.join("de_a.lsv")).unwrap().len(), 100, "the knowledge goes with it");
        assert!(!smaps.join("de_c.nav").exists(), "the machine's newer one stays");
        // a machine that doesn't answer: nothing goes, nothing waits (asked again next time)
        std::fs::remove_dir_all(&srv).unwrap();
        let s = copy_listing(&e, &hl, &local, Some("de_a"), false, &|| Loaded::Stopped, &|_| Err("down".into()));
        assert!(s.sent.is_empty() && s.waiting.is_empty() && !smaps.join("de_a.nav").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// T-013: two navs are the same file by their bytes; a copy this app placed (same length and
    /// time) is known without reading it
    #[test]
    fn same_file_compares_bytes_and_trusts_a_placed_copy() {
        let root = temp("navs-same-");
        let big: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let mut late = big.clone();
        late[150_000] ^= 1;
        write_at(&root.join("a.nav"), &big, HOUR);
        write_at(&root.join("b.nav"), &big, 2 * HOUR);
        write_at(&root.join("c.nav"), &late, 2 * HOUR);
        write_at(&root.join("d.nav"), &big[..199_999], 2 * HOUR);
        assert!(same_file(&root.join("a.nav"), &root.join("b.nav")), "same bytes, other times");
        assert!(!same_file(&root.join("a.nav"), &root.join("c.nav")), "a difference past the first block");
        assert!(!same_file(&root.join("a.nav"), &root.join("d.nav")), "another length");
        assert!(!same_file(&root.join("a.nav"), &root.join("none.nav")));
        place(&root.join("a.nav"), &root.join("e.nav"), std::fs::metadata(root.join("a.nav")).unwrap().modified().unwrap()).unwrap();
        assert!(same_file(&root.join("a.nav"), &root.join("e.nav")), "placed with the source's time");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn condition_zero_servers_check_cs_maps_too() {
        let root = temp("navs-cz-");
        let (hl, srv) = (root.join("game"), root.join("srv"));
        write_at(&hl.join("cstrike/maps/de_x.nav"), &nav_bytes(5, 10, 3000), HOUR);
        write_at(&hl.join("czero/maps/de_x.nav"), &nav_bytes(5, 20, 3000), 2 * HOUR);
        write_at(&srv.join("cstrike/maps/de_x.bsp"), &[0u8; 10], HOUR);
        let e = server(&srv, "czero");
        let s = copy_with(&e, &hl, &local_navs(&hl, SystemTime::now()), None, true, &|| Loaded::Stopped);
        assert_eq!(s.sent, ["de_x"]);
        assert_eq!(read_head(&srv.join("czero/maps/de_x.nav")).unwrap().bsp_size, Some(10), "the one made on CS 1.6's de_x");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn machine_listing() {
        let m = parse_machine_navs("de_dust2.nav 1700000000.5\nDe_Cbble.NAV 1600000000\nbad line\n");
        assert_eq!(m.len(), 2);
        assert_eq!(m["de_cbble"], 1_600_000_000.0);
    }

    #[test]
    fn console_lines() {
        assert_eq!(read_log("Size of bsp file 'maps\\de_x.bsp' is 1 bytes.\nNavigation file 'cstrike\\maps\\de_x.nav' saved.\n", "DE_X"), LogSays::Saved);
        assert_eq!(read_log("Navigation file 'cstrike\\maps\\de_y.nav' saved.\n", "de_x"), LogSays::Nothing, "another map");
        assert!(matches!(read_log("ERROR: Start position invalid\n", "de_x"), LogSays::Failed(_)));
        assert!(matches!(read_log("Host_Error: PF_precache_model_I: Model 'models/x.mdl' failed to load\n", "de_x"), LogSays::Failed(_)));
        assert_eq!(read_log("Adding bot\n", "de_x"), LogSays::Nothing);
        // Parity A (QA4-F F8): a fatal error fails the job at once
        assert!(matches!(read_log("FATAL ERROR (shutting down): Unable to initialize Steam.\n", "de_x"), LogSays::Failed(w) if w.contains("Unable to initialize Steam")));
        // and a server that stops answering (or never does) is gone
        let m = |s| Duration::from_secs(s);
        assert_eq!(stopped_answering(m(60), None, false), None, "still starting");
        assert!(stopped_answering(m(301), None, false).is_some());
        assert_eq!(stopped_answering(m(1200), Some(m(30)), false), None, "a bot walking: it answers");
        assert!(stopped_answering(m(1200), Some(m(181)), false).is_some());
        // (the analysis holds the engine between its lines: while they keep coming, an unanswered RCON isn't a hang)
        assert_eq!(stopped_answering(m(2400), Some(m(600)), true), None, "analyzing: its lines show it's alive");
    }

    #[test]
    fn analysis_progress_reads_the_brains_lines() {
        assert_eq!(analysis_progress("Protocol version 48\nA bot walks\n"), None, "not started");
        assert_eq!(analysis_progress("Analyzing the nav: 5701 areas, in 2 steps. This can take several minutes on big maps; progress shows every 10%.\n"), Some((1, 0)));
        let c10 = "  Analyzing approach areas and hiding spots: 570 of 5701 areas\nL 12/12/2026 - 15:19:54: [gm_x.amxx] x\n  Analyzing approach areas and hiding spots: 1140 of 5701 areas\n";
        assert_eq!(analysis_progress(c10), Some((1, 20)), "the c10 brain's lines (no start line), the last one");
        let both = format!("{c10}  Analyzing encounter and sniper spots: 2850 of 5701 areas\n");
        assert_eq!(analysis_progress(&both), Some((2, 50)));
        assert_eq!(analysis_progress("  Analyzing approach areas and hiding spots: x of 0 areas\n"), None, "garbled");
    }

    #[test]
    fn map_resources() {
        let ents = r#"{ "classname" "worldspawn" "wad" "\half-life\cstrike.wad" }
{ "classname" "env_sprite" "model" "sprites/glow01.spr" }
{ "classname" "cycler" "model" "models\props\barrel.mdl" }
{ "classname" "func_wall" "model" "*3" }
{ "classname" "cycler" "model" "models/../../evil.mdl" }
{ "classname" "env_sprite" "model" "sprites/glow01.spr" }"#;
        assert_eq!(referenced_files(ents), ["sprites/glow01.spr", "models/props/barrel.mdl"]);
    }

    #[test]
    fn hidden_server_options() {
        let a = learn_args("czero", 27090, "pw").join(" ");
        assert!(a.contains("-game czero") && a.contains("+ip 127.0.0.1") && a.contains("-nomaster") && a.contains("+sv_lan 1") && a.contains("+bot_join_after_player 0"));
        assert!(a.ends_with("+exec ls_learn_map.cfg"), "the map last, after the settings, from its file");
        let dir = std::env::temp_dir().join(format!("ls-learnmap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        write_learn_map(&dir, "aim_ak-colt").unwrap();
        assert!(std::fs::read_to_string(dir.join(LEARN_MAP_CFG)).unwrap().contains("map \"aim_ak-colt\""), "a hyphen kept whole");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn summaries() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(summary(&s(&["de_a"]), &[], &[], false, 1), "Bots learned de_a. Servers get it with the next sync.");
        assert_eq!(summary(&s(&["de_a"]), &[], &[], true, 3), "Stopped. Bots learned 1 of 3 maps.");
        let t = summary(&[], &[("de_b".into(), "it took longer than 45 minutes.".into())], &[("de_c".into(), KNOWN.into())], false, 1);
        assert_eq!(t, "Couldn't learn de_b: it took longer than 45 minutes. Skipped de_c: bots know it already.");
        assert_eq!(names(&s(&["a", "b", "c", "d", "e"])), "a, b and 3 more");
    }

    /// A surf map's lines go to a server that has none or older ones, never over newer ones
    #[test]
    fn surf_lines_go_to_servers() {
        let root = temp("navs-lss-");
        let (maps, smaps) = (root.join("hl/cstrike/maps"), root.join("srv/cstrike/maps"));
        write_at(&maps.join("surf_a.nav"), &nav_bytes(5, 100, 50), 2 * HOUR);
        write_at(&maps.join("surf_a.lss"), b"pack lines", HOUR);
        std::fs::create_dir_all(&smaps).unwrap();
        let nav = Nav { path: maps.join("surf_a.nav"), file: "surf_a.nav".into(), game: "cstrike".into(), modified: SystemTime::now() - 2 * HOUR, bsp_size: Some(100) };
        send_lines(&nav, &smaps);
        assert_eq!(std::fs::read(smaps.join("surf_a.lss")).unwrap(), b"pack lines", "none there: ours go");
        write_at(&smaps.join("surf_a.lss"), b"older", 3 * HOUR);
        send_lines(&nav, &smaps);
        assert_eq!(std::fs::read(smaps.join("surf_a.lss")).unwrap(), b"pack lines", "older ones replaced");
        write_at(&smaps.join("surf_a.lss"), b"the server's own, newer", HOUR / 2);
        send_lines(&nav, &smaps);
        assert_eq!(std::fs::read(smaps.join("surf_a.lss")).unwrap(), b"the server's own, newer");
        std::fs::remove_file(maps.join("surf_a.lss")).unwrap();
        std::fs::remove_file(smaps.join("surf_a.lss")).unwrap();
        send_lines(&nav, &smaps);
        assert!(!smaps.join("surf_a.lss").exists(), "none here: nothing sent");
        let _ = std::fs::remove_dir_all(&root);
    }
}
