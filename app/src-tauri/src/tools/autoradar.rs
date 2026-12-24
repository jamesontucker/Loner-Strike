//! Auto radar (Settings › Game, "Make radars for maps that don't have one", on by default): a map
//! with no overview gets one made in the background, the Radar maker's picture with its first
//! choices (overview.rs `auto_picture`), so spectators and the overview map have it from the
//! map's next load.
//!
//! When a map is wanted (`want`):
//! - Get maps, the catalog and GameBanana installs (gamebanana.rs, once an install is done);
//! - Play with a map and a server here starting (app_api.rs, servers.rs): the game starts at
//!   once, the radar is made while it loads, for the next load;
//! - a map seen running in a game or server here (game.rs state: map votes, rotations);
//! - after the app starts (`start`), a pass over the maps of your game and your servers here that
//!   have none, one map at a time with a pause between, never while the game is open.
//!
//! The rules:
//! - **Only missing ones.** A map whose overview file (or picture) is anywhere the game looks
//!   (cstrike, czero, their downloads, valve) is left alone: one that came with the map or that
//!   someone made is never replaced. Ours say so (`overview::AUTO_MARK`): the Radar maker shows
//!   "Made automatically" and replaces it without a .bak; Remove takes it off with the map.
//! - **Players get it.** A map that isn't one of the games' own gets its overview listed in its
//!   .res (added to the map's own, or a new one saying it's ours): a joining player downloads it
//!   from the server like the map's other files (and over FastDL: fastdl.rs offers overviews).
//! - **One at a time, gently.** One thread, lowered to background priority (CPU and disk), takes
//!   the queue in order; the start-up pass's maps go after anything asked for.
//! - **Never half written.** The picture is written first and the overview file (what the game and
//!   this check read) last, each to a temporary file renamed over; a map started before the app
//!   closed is finished next time (`writing` in the state file), not taken for someone's picture.
//! - **No endless retries.** A map the renderer can't read is skipped and logged once, and not
//!   tried again until its .bsp changes (`failed` in the state file). Too little disk space
//!   (`SPARE`) skips it for this run only.

use super::mapinfo::MapFile;
use super::overview;
use crate::mapcopy::Finder;
use serde_json::{json, Map, Value};
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

/// A game's cached map list (game.rs `maps_cache`): emptied after a radar is made, so the map
/// list's picture (`thumb: "radar"`) shows it
pub type MapsCache = Arc<Mutex<Option<Vec<Value>>>>;

/// The state file in the app's folder: maps that failed (not tried again until they change) and
/// the one being written when the app closed
const STATE_FILE: &str = "auto_radar.json";
/// At least this much free where the overview goes (a picture is 0.8 MB; the rest is the
/// player's, never filled up by this)
const SPARE: u64 = 256 << 20;
/// The start-up pass begins this long after the app opens (the app's own start, the game's)
const FIRST_PASS_AFTER: Duration = Duration::from_secs(4 * 60);
/// The pass's pause after each map it made
const PASS_GAP: Duration = Duration::from_secs(20);
/// While the game is open the pass waits, looking again this often
const GAME_OPEN_WAIT: Duration = Duration::from_secs(60);
/// Notes kept for the page ("Made a radar for ..."), newest last
const KEEP_NOTES: usize = 40;

/// One map to look at: the Half-Life (or server) folder, the game it's for, the map's name.
#[derive(Clone, Debug)]
pub struct Want {
    pub hl: PathBuf,
    pub game: String,
    pub map: String,
    pub cache: Option<MapsCache>,
    /// the start-up pass's (after the asked-for ones, never while the game is open)
    pub pass: bool,
}

#[derive(Default)]
struct Queue {
    jobs: VecDeque<Want>,
    /// the keys looked at (or queued) this run: each map once
    seen: HashSet<String>,
    working: Option<String>,
    notes: VecDeque<Value>,
    seq: u64,
    worker: bool,
}

static QUEUE: OnceLock<(Mutex<Queue>, Condvar)> = OnceLock::new();
fn queue() -> &'static (Mutex<Queue>, Condvar) {
    QUEUE.get_or_init(|| (Mutex::new(Queue::default()), Condvar::new()))
}
fn lock() -> std::sync::MutexGuard<'static, Queue> {
    queue().0.lock().unwrap_or_else(|e| e.into_inner())
}

// ---- the setting -------------------------------------------------------------------------

/// 0: not read yet, 1: on, 2: off
static ON: AtomicU8 = AtomicU8::new(0);

/// Whether radars are made (Settings › Game). Tests: off unless a test turns it on.
pub fn enabled() -> bool {
    match ON.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let on = !cfg!(test) && !crate::app_api::load_settings().no_auto_radar;
            ON.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on
        }
    }
}

/// The setting changed (prefs.rs): off drops what's queued; on lets maps already looked at this
/// run be looked at again.
pub fn set_enabled(on: bool) {
    ON.store(if on { 1 } else { 2 }, Ordering::Relaxed);
    let mut q = lock();
    if !on {
        q.jobs.clear();
    }
    q.seen.clear();
}

fn key(hl: &Path, map: &str) -> String {
    format!("{}|{}", hl.display(), map.to_lowercase())
}

// ---- asking -------------------------------------------------------------------------------

/// A map that should have a radar: queued if it might need one (each map once a run). Cheap:
/// what's on disk is looked at on the worker thread.
pub fn want(w: Want) {
    if !enabled() || !crate::archive::safe_map(&w.map) {
        return;
    }
    let k = key(&w.hl, &w.map);
    let mut q = lock();
    if !q.seen.insert(k) {
        return;
    }
    // asked-for maps before the start-up pass's
    if w.pass {
        q.jobs.push_back(w);
    } else {
        let at = q.jobs.iter().position(|j| j.pass).unwrap_or(q.jobs.len());
        q.jobs.insert(at, w);
    }
    if !q.worker {
        q.worker = true;
        if std::thread::Builder::new().name("auto-radar".into()).spawn(worker).is_err() {
            q.worker = false;
        }
    }
    drop(q);
    queue().1.notify_all();
}

/// `want` for a map of a game (your game or a server's): its folder, game and map list.
pub fn want_in(g: &crate::game::Game, map: &str) {
    want(Want { hl: g.hl.clone(), game: g.name.clone(), map: map.to_string(), cache: Some(g.maps_cache.clone()), pass: false });
}

/// Whether one is being made or waits (the page's busy state), and the notes.
pub fn status() -> Value {
    let q = lock();
    json!({"on": enabled(), "working": q.working, "queued": q.jobs.len(), "seq": q.seq, "made": q.notes})
}

// ---- the worker -----------------------------------------------------------------------------

/// The worker thread: background priority, one map at a time, waits when there's nothing.
fn worker() {
    lower_priority();
    loop {
        let job = {
            let (m, cv) = queue();
            let mut q = m.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(j) = q.jobs.pop_front() {
                    break j;
                }
                q = cv.wait_timeout(q, Duration::from_secs(600)).unwrap_or_else(|e| e.into_inner()).0;
            }
        };
        if !enabled() {
            continue;
        }
        // the pass waits while the game is open (asked-for maps don't: they're made gently)
        if job.pass && crate::sys::game_running() {
            std::thread::sleep(GAME_OPEN_WAIT);
            lock().jobs.push_back(job);
            continue;
        }
        lock().working = Some(job.map.clone());
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make(&job))).unwrap_or_else(|_| Outcome::Failed("the Radar maker stopped on it".into()));
        let made = matches!(got, Outcome::Made { .. });
        note(&job, got);
        lock().working = None;
        if made && job.pass {
            std::thread::sleep(PASS_GAP);
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Made { secs: f32, res: bool },
    /// it has one (shipped with the map, made by someone, or ours from before)
    Had,
    /// not made this time: not here, a game that can't load it, the setting off, low disk
    Skipped(String),
    /// the renderer couldn't make it: not tried again until the map changes
    Failed(String),
}

fn note(job: &Want, got: Outcome) {
    match got {
        Outcome::Made { secs, res } => {
            eprintln!("auto radar: made {} in {secs:.1} s ({}){}", job.map, job.hl.display(), if res { ", listed in its .res" } else { "" });
            let mut q = lock();
            q.seq += 1;
            let seq = q.seq;
            q.notes.push_back(json!({"seq": seq, "map": job.map, "at": crate::sys::now() as i64}));
            while q.notes.len() > KEEP_NOTES {
                q.notes.pop_front();
            }
        }
        Outcome::Failed(why) => {
            // (said once: the map is in the state file now, and isn't tried again)
            crate::diagnostics::log_error("autoradar", &format!("{}: {why}", job.map));
            eprintln!("auto radar: couldn't make one for {}: {why}", job.map);
        }
        Outcome::Skipped(why) if !why.is_empty() => eprintln!("auto radar: {} skipped: {why}", job.map),
        _ => {}
    }
}

// ---- one map ------------------------------------------------------------------------------

fn state_path() -> PathBuf {
    crate::sys::app_dir().join(STATE_FILE)
}

fn edit_state(f: impl FnOnce(&mut Map<String, Value>)) {
    static FILE: Mutex<()> = Mutex::new(());
    let _g = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let p = state_path();
    let mut s = crate::sys::read_json_map(&p);
    f(&mut s);
    let _ = crate::sys::write_atomic(&p, serde_json::to_string_pretty(&s).unwrap_or_default().as_bytes());
}

fn stamp_of(p: &Path) -> String {
    super::cache::Stamp::of(p).map(|s| format!("{}:{}", s.size, s.mtime)).unwrap_or_default()
}

/// The game folders an overview of this map could be in, in any game that loads it.
fn overview_folders(hl: &Path) -> Vec<PathBuf> {
    ["cstrike", "cstrike_downloads", "czero", "czero_downloads", "valve"].iter().map(|d| hl.join(d)).filter(|d| d.is_dir()).collect()
}

/// An overview file or picture for the map anywhere the game looks.
fn has_any(f: &Finder, hl: &Path, map: &str) -> Option<PathBuf> {
    overview_folders(hl).iter().find_map(|d| ["txt", "bmp", "tga"].iter().find_map(|e| f.find(d, &format!("overviews/{map}.{e}"))))
}

/// Makes the radar for one map if it has none (on this thread; the worker's step).
pub fn make(job: &Want) -> Outcome {
    let f = Finder::default();
    let Some(lm) = crate::mapcopy::find_local(&f, &job.hl, &job.map, &job.game) else { return Outcome::Skipped(String::new()) };
    if lm.cz_only {
        return Outcome::Skipped(String::new());
    }
    let m = MapFile { name: lm.name, bsp: lm.bsp, game: lm.game, hl: job.hl.clone(), czero: job.game == "czero" };
    let k = key(&m.hl, &m.name);
    let state = crate::sys::read_json_map(&state_path());
    let ours_unfinished = state.get("writing").and_then(Value::as_str) == Some(k.as_str());
    if !ours_unfinished {
        if overview::installed_file(&m).is_some() || has_any(&f, &m.hl, &m.name).is_some() {
            return Outcome::Had;
        }
    }
    let stamp = stamp_of(&m.bsp);
    if state.get("failed").and_then(|v| v.get(&k)).and_then(|v| v["stamp"].as_str()) == Some(stamp.as_str()) {
        return Outcome::Skipped(String::new());
    }
    let dir = overview::overview_dir_of(&m);
    if crate::backup::free_space(&dir).is_some_and(|free| free < SPARE) {
        return Outcome::Skipped("not enough disk space".into());
    }
    // (under test, never the real game: a copy)
    if let Err(e) = super::studio::guard_real_game(&m.hl) {
        return Outcome::Skipped(e);
    }
    let t = std::time::Instant::now();
    let (bmp, txt) = match overview::auto_picture(&m) {
        Ok(x) => x,
        Err(why) => {
            edit_state(|s| {
                let failed = s.entry("failed").or_insert_with(|| json!({}));
                if let Some(o) = failed.as_object_mut() {
                    o.insert(k.clone(), json!({"stamp": stamp, "why": why, "at": crate::sys::now() as i64}));
                }
            });
            return Outcome::Failed(why);
        }
    };
    // the setting turned off while it was drawn: nothing written
    if !enabled() {
        return Outcome::Skipped(String::new());
    }
    edit_state(|s| {
        s.insert("writing".into(), json!(k));
    });
    let written = put(&m, &dir, &bmp, &txt);
    if let Err(e) = written {
        // (a picture without its file isn't left behind)
        let _ = std::fs::remove_file(dir.join(format!("{}.bmp", m.name)));
        edit_state(|s| {
            s.remove("writing");
        });
        return Outcome::Skipped(format!("couldn't write it ({e})"));
    }
    edit_state(|s| {
        s.remove("writing");
    });
    let res = list_in_res(&m).unwrap_or_else(|e| {
        eprintln!("auto radar: {}.res: {e}", m.name);
        false
    });
    if let Some(c) = &job.cache {
        *c.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    // a server on another machine whose copy this is: it goes up with the next upload
    crate::servers::mark_changed_dir(&m.hl.join(&m.game));
    Outcome::Made { secs: t.elapsed().as_secs_f32(), res }
}

/// Writes a radar made into the game's overviews folder (the picture, then the overview file that
/// names it), each noted in the game's install record as it's written: a full removal of Loner-Strike
/// takes them away (r63d Windows bench: they stayed).
fn put(m: &MapFile, dir: &Path, bmp: &[u8], txt: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let game_dir = m.hl.join(&m.game);
    for (ext, bytes) in [("bmp", bmp), ("txt", txt.as_bytes())] {
        crate::setup::record::note_owned(&game_dir, &format!("overviews/{}.{ext}", m.name));
        crate::sys::write_atomic(&dir.join(format!("{}.{ext}", m.name)), bytes)?;
    }
    Ok(())
}

/// What a .res made only to send the overview says first (Remove takes it off with the map)
pub const RES_MARK: &str = "// Made by Loner-Strike's auto radar";

/// Lists the map's overview in its .res, so joining players download it (not for the games' own
/// maps, which every player has with their overviews). Returns whether the .res changed.
fn list_in_res(m: &MapFile) -> Result<bool, String> {
    if super::doctor::stock_map(&m.name, &m.game) {
        return Ok(false);
    }
    let dest = m.sibling("res").unwrap_or_else(|| m.bsp.with_file_name(format!("{}.res", m.name)));
    let old = crate::sys::read_latin1(&dest).ok();
    let listed = old.as_deref().map(crate::mapcopy::res_files).unwrap_or_default();
    let missing: Vec<String> = ["txt", "bmp"].iter().map(|e| format!("overviews/{}.{e}", m.name)).filter(|r| !listed.iter().any(|l| l.eq_ignore_ascii_case(r))).collect();
    if missing.is_empty() {
        return Ok(false);
    }
    let text = match &old {
        Some(t) => {
            // (the map's own file: kept in the app's history first, and as it was in the install
            // record of the folder it's in, so a full removal puts it back (linuxfix2-120: the
            // Ubuntu bench's Remove everything left 30 maps' .res naming radars that were gone);
            // then two lines added)
            crate::safety::before("Radar maker", &crate::i18n::Msg::new("tools.autoradar.history.listed", "Listed the overview in {{map}}.res").arg("map", &m.name).en(), &dest);
            if let (Some(game_dir), Some(name)) = (dest.parent().and_then(Path::parent), dest.file_name()) {
                crate::setup::record::note_original(game_dir, &format!("maps/{}", name.to_string_lossy()));
            }
            format!("{}\r\n{}\r\n", t.trim_end(), missing.join("\r\n"))
        }
        None => format!("{RES_MARK} so players get the map's overview\r\n\r\n{}\r\n", missing.join("\r\n")),
    };
    crate::sys::write_atomic(&dest, text.as_bytes()).map_err(|e| e.to_string())?;
    // (one made only for the overview is Loner-Strike's: in the install record of the folder it's in)
    if old.is_none() {
        if let (Some(game_dir), Some(name)) = (dest.parent().and_then(Path::parent), dest.file_name()) {
            crate::setup::record::note_owned(game_dir, &format!("maps/{}", name.to_string_lossy()));
        }
    }
    Ok(true)
}

/// A map being removed (gamebanana.rs uninstall): the radar we made for it goes too, and a .res
/// we made only for that. One someone made or that came with it stays.
pub fn forget(game_dir: &Path, map: &str) {
    if !crate::archive::safe_map(map) {
        return;
    }
    let f = Finder::default();
    let maps = game_dir.join("maps");
    // (another download still has the map: it keeps its radar)
    if f.find(&maps, &format!("{map}.bsp")).is_some() {
        return;
    }
    let dir = game_dir.join("overviews");
    if let Some(txt) = f.find(&dir, &format!("{map}.txt")) {
        if crate::sys::read_latin1(&txt).is_ok_and(|t| overview::is_auto(&t)) {
            let _ = std::fs::remove_file(&txt);
            if let Some(bmp) = f.find(&dir, &format!("{map}.bmp")) {
                let _ = std::fs::remove_file(bmp);
            }
        }
    }
    if let Some(res) = f.find(&maps, &format!("{map}.res")) {
        if crate::sys::read_latin1(&res).is_ok_and(|t| t.starts_with(RES_MARK)) {
            let _ = std::fs::remove_file(res);
        }
    }
}

/// Loner-Strike removed from a game (a full removal): every radar the auto radar made there (its
/// overview file says so: overview::is_auto) with its picture, and each .res it made only to send
/// one (RES_MARK). The install record notes the ones made since (make); this also finds the ones made
/// before it did (r63d Windows bench: 6 files stayed). A radar the player made stays. How many went.
pub fn remove_all(game_dir: &Path) -> usize {
    let f = Finder::default();
    let mut gone = 0;
    let dir = game_dir.join("overviews");
    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let p = e.path();
        if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("txt")) || !crate::sys::read_latin1(&p).is_ok_and(|t| overview::is_auto(&t)) {
            continue;
        }
        let Some(stem) = p.file_stem().map(|s| s.to_string_lossy().to_string()) else { continue };
        if std::fs::remove_file(&p).is_ok() {
            gone += 1;
        }
        for ext in ["bmp", "tga"] {
            if let Some(img) = f.find(&dir, &format!("{stem}.{ext}")) {
                gone += usize::from(std::fs::remove_file(img).is_ok());
            }
        }
    }
    let _ = std::fs::remove_dir(&dir);
    for e in std::fs::read_dir(game_dir.join("maps")).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("res")) && crate::sys::read_latin1(&p).is_ok_and(|t| t.starts_with(RES_MARK)) {
            gone += usize::from(std::fs::remove_file(&p).is_ok());
        }
    }
    gone
}

/// After a full removal: maps' own .res files (the game's and <game>_downloads') that still end
/// with the overview lines list_in_res adds, for a map with no radar left: changed before the
/// record kept a map's .res as it was (note_original), or in <game>_downloads, which has no record.
/// Never changed here (the owner's rule: only what's recorded is undone); the removal's summary
/// names them as possibly the player's (record::maybe_yours). Paths from the game folder.
pub fn res_with_its_lines(game_dir: &Path) -> Vec<String> {
    let f = Finder::default();
    let downloads = game_dir.file_name().map(|n| (n.to_string_lossy().to_string(), game_dir.with_file_name(format!("{}_downloads", n.to_string_lossy()))));
    let radar_dirs: Vec<PathBuf> = std::iter::once(game_dir.join("overviews")).chain(downloads.as_ref().map(|(_, d)| d.join("overviews"))).collect();
    let mut out = vec![];
    let places = std::iter::once((String::new(), game_dir.join("maps"))).chain(downloads.as_ref().map(|(n, d)| (format!("../{n}_downloads/"), d.join("maps"))));
    for (pre, maps) in places {
        for e in std::fs::read_dir(&maps).into_iter().flatten().flatten() {
            let p = e.path();
            if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("res")) {
                continue;
            }
            let Ok(t) = crate::sys::read_latin1(&p) else { continue };
            let Some(stem) = p.file_stem().map(|s| s.to_string_lossy().to_string()) else { continue };
            let radar_left = radar_dirs.iter().any(|d| ["txt", "bmp", "tga"].iter().any(|x| f.find(d, &format!("{stem}.{x}")).is_some()));
            if !t.starts_with(RES_MARK) && !radar_left && ends_with_its_lines(&t, &stem) {
                out.push(format!("{pre}maps/{}", e.file_name().to_string_lossy()));
            }
        }
    }
    out.sort();
    out
}

/// Whether a map's own .res ends the way list_in_res leaves one: "\r\n" and overviews/<map>.txt,
/// overviews/<map>.bmp (or one of them), each "\r\n"-ended, after the map's own text.
fn ends_with_its_lines(text: &str, map: &str) -> bool {
    let Some(mut rest) = text.strip_suffix("\r\n") else { return false };
    let mut took = 0;
    for ext in ["bmp", "txt"] {
        let Some((head, last)) = rest.rsplit_once("\r\n") else { break };
        if last.eq_ignore_ascii_case(&format!("overviews/{map}.{ext}")) {
            rest = head;
            took += 1;
        }
    }
    took > 0 && !rest.trim().is_empty()
}

// ---- the start-up pass ----------------------------------------------------------------------

/// The maps in a game's folders (its own and its downloads; for Condition Zero, 1.6's too).
fn maps_in(hl: &Path, game: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for folder in crate::mapcopy::map_folders(game).iter().filter(|d| game == "czero" || !d.starts_with("czero")) {
        let Ok(rd) = std::fs::read_dir(hl.join(folder).join("maps")) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("bsp")) {
                if let Some(n) = p.file_stem().map(|s| s.to_string_lossy().to_string()) {
                    if !out.iter().any(|o| o.eq_ignore_ascii_case(&n)) {
                        out.push(n);
                    }
                }
            }
        }
    }
    out.sort();
    out
}

/// After the app starts: your game's maps and each server's here that have no radar, queued
/// behind anything asked for (one at a time, a pause after each, never while the game is open).
pub fn start(st: crate::server::Shared) {
    static STARTED: AtomicBool = AtomicBool::new(false);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_PASS_AFTER);
        pass(&st);
    });
}

fn pass(st: &crate::server::Shared) {
    if !enabled() {
        return;
    }
    let mut games: Vec<(PathBuf, String, Option<MapsCache>)> = Vec::new();
    if let Some(g) = st.local_game() {
        games.push((g.hl.clone(), g.name.clone(), Some(g.maps_cache.clone())));
    }
    for e in crate::servers::load().into_iter().filter(|e| e.ready) {
        let cache = crate::servers::game_for(&e.id, || None).map(|g| g.maps_cache.clone());
        games.push((e.dir.clone(), e.game.clone(), cache));
    }
    let f = Finder::default();
    for (hl, game, cache) in games {
        for map in maps_in(&hl, &game) {
            if has_any(&f, &hl, &map).is_none() {
                want(Want { hl: hl.clone(), game: game.clone(), map, cache: cache.clone(), pass: true });
            }
        }
    }
}

// ---- background priority -------------------------------------------------------------------

/// This thread's CPU (and on Windows and macOS, disk) priority lowered to background.
#[cfg(windows)]
fn lower_priority() {
    use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN};
    // SAFETY: changes only the calling thread's own scheduling
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
    }
}

#[cfg(target_os = "macos")]
fn lower_priority() {
    // SAFETY: PRIO_DARWIN_THREAD with 0 is the calling thread only
    unsafe {
        libc::setpriority(libc::PRIO_DARWIN_THREAD, 0, libc::PRIO_DARWIN_BG);
    }
}

#[cfg(target_os = "linux")]
fn lower_priority() {
    // SAFETY: a Linux thread's nice value, by its own thread id
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, libc::gettid() as libc::id_t, 15);
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn lower_priority() {}

// ---- the page's route -------------------------------------------------------------------------

async fn api_status() -> axum::Json<Value> {
    axum::Json(status())
}

/// The app window's listener only (merged into tools::local_routes)
pub fn routes() -> axum::Router<crate::server::Shared> {
    axum::Router::new().route("/api/tools/radar-auto", axum::routing::get(api_status))
}

#[cfg(test)]
pub(crate) fn test_on(on: bool) {
    set_enabled(on);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the queue here until it's empty (tests: no worker thread).
    fn drain() -> Vec<(String, Outcome)> {
        let mut out = Vec::new();
        loop {
            let Some(j) = lock().jobs.pop_front() else { return out };
            let got = make(&j);
            out.push((j.map.clone(), got));
        }
    }

    fn want_here(hl: &Path, map: &str) {
        // (queued without the worker: `want` would start it)
        let mut q = lock();
        if q.seen.insert(key(hl, map)) {
            q.jobs.push_back(Want { hl: hl.into(), game: "cstrike".into(), map: map.into(), cache: None, pass: false });
        }
    }

    static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn res_gets_the_overview_once_and_stock_maps_none() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let root = crate::sys::make_temp_dir(&std::env::temp_dir(), "autoradar-res-").unwrap();
        let maps = root.join("cstrike/maps");
        std::fs::create_dir_all(&maps).unwrap();
        std::fs::write(maps.join("ze_x.bsp"), b"x").unwrap();
        std::fs::write(maps.join("ze_x.res"), "// the maker's\nsound/ze/a.wav\n").unwrap();
        let m = MapFile { name: "ze_x".into(), bsp: maps.join("ze_x.bsp"), game: "cstrike".into(), hl: root.clone(), czero: false };
        assert!(list_in_res(&m).unwrap());
        let t = std::fs::read_to_string(maps.join("ze_x.res")).unwrap();
        assert!(t.starts_with("// the maker's") && t.contains("sound/ze/a.wav") && t.contains("overviews/ze_x.txt") && t.contains("overviews/ze_x.bmp"), "{t}");
        assert!(!list_in_res(&m).unwrap(), "listed twice");
        // no .res: a new one, ours, which Remove takes off once the map is gone
        std::fs::write(maps.join("zm_y.bsp"), b"x").unwrap();
        let y = MapFile { name: "zm_y".into(), bsp: maps.join("zm_y.bsp"), game: "cstrike".into(), hl: root.clone(), czero: false };
        assert!(list_in_res(&y).unwrap());
        assert!(std::fs::read_to_string(maps.join("zm_y.res")).unwrap().starts_with(RES_MARK));
        std::fs::remove_file(maps.join("zm_y.bsp")).unwrap();
        forget(&root.join("cstrike"), "zm_y");
        assert!(!maps.join("zm_y.res").exists());
        // the game's own maps: no .res
        std::fs::write(maps.join("de_dust2.bsp"), b"x").unwrap();
        let d = MapFile { name: "de_dust2".into(), bsp: maps.join("de_dust2.bsp"), game: "cstrike".into(), hl: root.clone(), czero: false };
        assert!(!list_in_res(&d).unwrap() && !maps.join("de_dust2.res").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// r63d Windows bench: the auto radar's files stayed after an uninstall. What it writes is noted in
    /// the install record as it's written (a full removal takes it), a radar the player makes over it
    /// in the Radar maker is theirs again, and a removal also finds the ones made before (by what
    /// their file says); the player's own radar and the game's stay.
    #[test]
    fn the_auto_radars_files_are_in_the_install_record_and_go_with_it() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let root = crate::sys::make_temp_dir(&std::env::temp_dir(), "autoradar-record-").unwrap();
        let game = root.join("cstrike");
        let maps = game.join("maps");
        let ov = game.join("overviews");
        std::fs::create_dir_all(&maps).unwrap();
        std::fs::create_dir_all(&ov).unwrap();
        std::fs::write(ov.join("de_dust2.txt"), "// Valve's").unwrap();
        std::fs::write(ov.join("de_dust2.bmp"), b"BM valve").unwrap();
        std::fs::write(ov.join("mine.txt"), "// the player's own").unwrap();
        let mut rec = crate::setup::record::Record::open(&game);
        rec.begin("foundation");
        rec.done("foundation", json!(1)).unwrap();
        let auto = format!("// {}\r\nglobal\r\n{{\r\n}}\r\n", overview::AUTO_MARK);
        for name in ["deathrace_a", "deathrace_b"] {
            std::fs::write(maps.join(format!("{name}.bsp")), b"x").unwrap();
            let m = MapFile { name: name.into(), bsp: maps.join(format!("{name}.bsp")), game: "cstrike".into(), hl: root.clone(), czero: false };
            put(&m, &ov, b"BM auto", &auto).unwrap();
            assert!(list_in_res(&m).unwrap());
        }
        let owned = crate::setup::record::Record::open(&game).owned();
        for rel in ["overviews/deathrace_a.bmp", "overviews/deathrace_a.txt", "maps/deathrace_a.res", "overviews/deathrace_b.txt"] {
            assert!(owned.iter().any(|o| o == rel), "{rel} noted: {owned:?}");
        }
        // the player made deathrace_b's radar their own in the Radar maker
        for e in ["txt", "bmp", "tga"] {
            crate::setup::record::forget_owned(&game, &format!("overviews/deathrace_b.{e}"));
        }
        std::fs::write(ov.join("deathrace_b.txt"), "// made in the Radar maker").unwrap();
        // one made before the record noted them (r63d)
        std::fs::write(ov.join("deathrace_c.txt"), &auto).unwrap();
        std::fs::write(ov.join("deathrace_c.bmp"), b"BM auto").unwrap();
        crate::setup::record::Record::open(&game).uninstall(None).unwrap();
        crate::setup::remove_leftovers(&game);
        for f in ["overviews/deathrace_a.txt", "overviews/deathrace_a.bmp", "maps/deathrace_a.res", "overviews/deathrace_c.txt", "overviews/deathrace_c.bmp"] {
            assert!(!game.join(f).exists(), "{f} taken away");
        }
        for f in ["overviews/deathrace_b.txt", "overviews/de_dust2.txt", "overviews/de_dust2.bmp", "overviews/mine.txt", "maps/deathrace_a.bsp"] {
            assert!(game.join(f).exists(), "{f} stays");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// linuxfix2-120 (the Ubuntu bench): Remove everything left 30 maps' own .res with the overview
    /// lines the auto radar added, naming radars that had gone. The map's own .res is kept as it was
    /// in the install record before the lines go in, and a full removal puts it back byte for byte.
    /// One changed before that (no copy kept), or in cstrike_downloads (no record), is left as it is
    /// (the owner's rule: only what's recorded is undone) and named as possibly the player's. The
    /// player's own .res and radar, and the maps, stay.
    #[test]
    fn a_maps_own_res_is_put_back_by_a_full_removal() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let root = crate::sys::make_temp_dir(&std::env::temp_dir(), "autoradar-ownres-").unwrap();
        let game = root.join("cstrike");
        let maps = game.join("maps");
        let ov = game.join("overviews");
        std::fs::create_dir_all(&maps).unwrap();
        std::fs::create_dir_all(&ov).unwrap();
        let mut rec = crate::setup::record::Record::open(&game);
        rec.begin("foundation");
        rec.done("foundation", json!(1)).unwrap();
        let auto = format!("// {}\r\nglobal\r\n{{\r\n}}\r\n", overview::AUTO_MARK);
        // RESGen's file (LF), the auto radar's lines added now: kept first in the record
        let resgen = "// gg_Star.res - created with RESGen v2.0.2.\n\n// .res entries:\ngg_Star.wad\nmaps/gg_Star_Credits.txt\n";
        std::fs::write(maps.join("gg_Star.bsp"), b"x").unwrap();
        std::fs::write(maps.join("gg_Star.res"), resgen).unwrap();
        let m = MapFile { name: "gg_Star".into(), bsp: maps.join("gg_Star.bsp"), game: "cstrike".into(), hl: root.clone(), czero: false };
        put(&m, &ov, b"BM auto", &auto).unwrap();
        assert!(list_in_res(&m).unwrap());
        assert!(std::fs::read_to_string(maps.join("gg_Star.res")).unwrap().contains("overviews/gg_Star.bmp"));
        // changed before the record kept .res files (no copy): left, and named
        let snow = "// fy_snow.res\nhalflife.wad\nsound/de_torn/tk_windStreet.wav\r\noverviews/fy_snow.txt\r\noverviews/fy_snow.bmp\r\n";
        std::fs::write(maps.join("fy_snow.bsp"), b"x").unwrap();
        std::fs::write(maps.join("fy_snow.res"), snow).unwrap();
        std::fs::write(ov.join("fy_snow.txt"), &auto).unwrap();
        // a .res the player listed their own radar in: stays, not named
        let mine = "// mine\r\nsound/x.wav\r\noverviews/kz_mine.txt\r\noverviews/kz_mine.bmp\r\n";
        std::fs::write(maps.join("kz_mine.bsp"), b"x").unwrap();
        std::fs::write(maps.join("kz_mine.res"), mine).unwrap();
        std::fs::write(ov.join("kz_mine.txt"), "// made in the Radar maker").unwrap();
        // a downloaded map's .res (cstrike_downloads: no record there): left, and named
        let dl = root.join("cstrike_downloads/maps");
        std::fs::create_dir_all(&dl).unwrap();
        let dl_res = "de_dl.wad\r\noverviews/de_dl.txt\r\noverviews/de_dl.bmp\r\n";
        std::fs::write(dl.join("de_dl.res"), dl_res).unwrap();
        // a stock-style .res with no lines of ours: stays, not named
        std::fs::write(maps.join("cs_x.res"), "cs_x.wad\r\n").unwrap();

        crate::setup::record::Record::open(&game).uninstall(None).unwrap();
        crate::setup::remove_leftovers(&game);
        assert_eq!(std::fs::read_to_string(maps.join("gg_Star.res")).unwrap(), resgen, "put back as it was");
        assert_eq!(std::fs::read_to_string(maps.join("fy_snow.res")).unwrap(), snow, "not recorded: left as it is");
        assert_eq!(std::fs::read_to_string(maps.join("kz_mine.res")).unwrap(), mine);
        assert_eq!(std::fs::read_to_string(dl.join("de_dl.res")).unwrap(), dl_res);
        assert_eq!(std::fs::read_to_string(maps.join("cs_x.res")).unwrap(), "cs_x.wad\r\n");
        assert_eq!(res_with_its_lines(&game), ["../cstrike_downloads/maps/de_dl.res", "maps/fy_snow.res"]);
        assert!(!ov.join("gg_Star.txt").exists() && !ov.join("fy_snow.txt").exists() && ov.join("kz_mine.txt").exists());
        for f in ["gg_Star.bsp", "fy_snow.bsp", "kz_mine.bsp"] {
            assert!(maps.join(f).is_file(), "{f} is the player's");
        }
        assert!(!ends_with_its_lines("a.wad\r\n", "x"));
        assert!(!ends_with_its_lines("overviews/x.txt\r\n", "x"), "a file that's only the lines");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn asked_for_maps_go_before_the_pass_and_each_map_once() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        test_on(true);
        {
            let mut q = lock();
            q.worker = true; // (no worker thread in this test)
            q.jobs.clear();
        }
        let hl = PathBuf::from("/nowhere-autoradar");
        want(Want { hl: hl.clone(), game: "cstrike".into(), map: "a_pass".into(), cache: None, pass: true });
        want(Want { hl: hl.clone(), game: "cstrike".into(), map: "b_pass".into(), cache: None, pass: true });
        want(Want { hl: hl.clone(), game: "cstrike".into(), map: "c_asked".into(), cache: None, pass: false });
        want(Want { hl: hl.clone(), game: "cstrike".into(), map: "C_ASKED".into(), cache: None, pass: false });
        want(Want { hl: hl.clone(), game: "cstrike".into(), map: "../bad".into(), cache: None, pass: false });
        let order: Vec<String> = lock().jobs.iter().map(|j| j.map.clone()).collect();
        assert_eq!(order, ["c_asked", "a_pass", "b_pass"]);
        // off: what's queued is dropped, and nothing more is taken
        test_on(false);
        assert!(lock().jobs.is_empty());
        want(Want { hl, game: "cstrike".into(), map: "d".into(), cache: None, pass: false });
        assert!(lock().jobs.is_empty());
        lock().worker = false;
    }

    /// The proof on real maps (ignored; the PC): LS_TEST_GAME=<a Half-Life folder copy> whose
    /// cstrike has the maps, LS_TEST_OV_MAPS=ze_a,ze_b (no overviews): each gets one, marked as ours,
    /// listed in its .res; a second look makes nothing; an overview that's there is never
    /// replaced; with the setting off none is made.
    #[test]
    #[ignore]
    fn real_maps_get_radars() {
        let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let (Ok(hl), Ok(names)) = (std::env::var("LS_TEST_GAME"), std::env::var("LS_TEST_OV_MAPS")) else { panic!("set LS_TEST_GAME and LS_TEST_OV_MAPS") };
        let hl = PathBuf::from(hl);
        let names: Vec<&str> = names.split(',').collect();
        let ov = hl.join("cstrike/overviews");
        // the setting off: nothing
        test_on(false);
        for n in &names {
            want(Want { hl: hl.clone(), game: "cstrike".into(), map: n.to_string(), cache: None, pass: false });
        }
        assert!(lock().jobs.is_empty());
        for n in &names {
            assert!(!ov.join(format!("{n}.txt")).exists() && !ov.join(format!("{n}.bmp")).exists(), "{n} has an overview with the setting off");
        }
        println!("setting off: no overview made for {names:?}");
        // on
        test_on(true);
        for n in &names {
            want_here(&hl, n);
        }
        for (map, got) in drain() {
            println!("{map}: {got:?}");
            assert!(matches!(got, Outcome::Made { .. }), "{map}: {got:?}");
            let txt = std::fs::read_to_string(ov.join(format!("{map}.txt"))).unwrap();
            let parsed = overview::parse_txt(&txt).expect("the game reads it");
            assert_eq!(parsed.image.as_deref(), Some(format!("overviews/{map}.bmp").as_str()));
            assert!(overview::is_auto(&txt));
            let bmp = std::fs::read(ov.join(format!("{map}.bmp"))).unwrap();
            assert!(bmp.starts_with(b"BM") && bmp.len() > 700_000);
            let res = std::fs::read_to_string(hl.join(format!("cstrike/maps/{map}.res"))).unwrap();
            assert!(res.to_lowercase().contains(&format!("overviews/{map}.txt")) && res.to_lowercase().contains(&format!("overviews/{map}.bmp")), "{res}");
            println!("{map}: {}", txt.lines().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join(" | "));
        }
        // looked at again: they have one now
        lock().seen.clear();
        for n in &names {
            want_here(&hl, n);
        }
        assert!(drain().iter().all(|(_, g)| *g == Outcome::Had));
        // someone's own overview: never replaced
        let first = names[0];
        let mine = "// mine\r\nglobal\r\n{\r\n\tZOOM\t1.00\r\n\tORIGIN\t0\t0\t0\r\n\tROTATED\t0\r\n}\r\n";
        let ours = std::fs::read(ov.join(format!("{first}.txt"))).unwrap();
        std::fs::write(ov.join(format!("{first}.txt")), mine).unwrap();
        lock().seen.clear();
        want_here(&hl, first);
        assert_eq!(drain()[0].1, Outcome::Had);
        assert_eq!(std::fs::read_to_string(ov.join(format!("{first}.txt"))).unwrap(), mine);
        std::fs::write(ov.join(format!("{first}.txt")), ours).unwrap();
        // an unreadable map: failed once, then not tried again
        std::fs::write(hl.join("cstrike/maps/zz_broken.bsp"), b"not a map at all").unwrap();
        lock().seen.clear();
        want_here(&hl, "zz_broken");
        assert!(matches!(drain()[0].1, Outcome::Failed(_)));
        lock().seen.clear();
        want_here(&hl, "zz_broken");
        assert_eq!(drain()[0].1, Outcome::Skipped(String::new()));
        let _ = std::fs::remove_file(hl.join("cstrike/maps/zz_broken.bsp"));
        test_on(false);
    }
}
