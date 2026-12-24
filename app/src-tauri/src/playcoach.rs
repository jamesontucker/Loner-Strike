//! The coach for Play (2.0): Career's coach (career/coach.rs) after a Quick play game. Turned on
//! in Play (off by default), a Classic game in the person's own game is recorded by gm_simrec
//! (tools/health/gm_simrec.sma) for that start only: +localinfo ls_coach <id>, the file
//! coach_<map>_<time>.csv in the game's simrec folder. Nothing records when it's off, and the
//! recorder takes no line-of-sight traces in the person's own game (no cost on the game's frame).
//!
//! When a map ends (the file ends with gm_simrec's mapend line, or the game is closed), the app
//! turns the recording into a match review: the rounds as Career's Outcome (career/save.rs) so
//! the same coach writes the same three notes and answers "why did we lose round N" the same
//! way, plus what Play adds: each round's deaths (where, by what, traded or not), trades,
//! grenades, each side's buy, the biggest swing rounds and a few tips for the person. The
//! recording goes to the app's recordings folder (Replay: tools/overlays.rs) as
//! coach-<review id>_<map>_<time>.csv; the review is a small JSON file in coach/reviews.
//!
//! Disk: the last `keep` recordings (15) under a size cap (300 MB), the oldest trimmed first
//! (career/recordings.rs to_trim); a trimmed review keeps everything but its Replay links. At
//! most MAX_REVIEWS reviews are kept.

use crate::career::coach;
use crate::career::save::{Kill, Line, Outcome, Round};
use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::tools::replay::Recording;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The modes the coach reviews (round based, with an economy): Classic for now
pub const MODES: &[&str] = &["classic"];
pub const KEEP: u32 = 15;
pub const CAP_MB: u64 = 300;
pub const MAX_REVIEWS: usize = 40;
/// Fewer complete rounds than this: nothing to review (the file goes)
pub const MIN_ROUNDS: usize = 3;
/// The recordings' prefix in the app's recordings folder, and the game's own file's
const PREFIX: &str = "coach-";
const GAME_PREFIX: &str = "coach_";
/// A trade: the killer dies to the victim's side within this many seconds (as career/coach.rs)
const TRADE_SECS: f32 = 3.0;

static LOCK: Mutex<()> = Mutex::new(());

type Reply = (StatusCode, Json<Value>);

fn ok(v: Value) -> Reply {
    (StatusCode::OK, Json(v))
}

fn err(e: impl Into<String>) -> Reply {
    (StatusCode::OK, Json(json!({"ok": false, "error": e.into()})))
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.expect("coach task")
}

// ---- settings ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub on: bool,
    pub keep: u32,
    pub cap_mb: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { on: false, keep: KEEP, cap_mb: CAP_MB }
    }
}

fn root() -> PathBuf {
    crate::sys::app_dir().join("coach")
}

fn reviews_dir() -> PathBuf {
    root().join("reviews")
}

fn recordings_dir() -> PathBuf {
    crate::localdata::dir("tools/recordings")
}

pub fn settings() -> Settings {
    std::fs::read(root().join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).map(|s: Settings| Settings { keep: s.keep.clamp(1, 100), cap_mb: s.cap_mb.clamp(50, 5000), ..s }).unwrap_or_default()
}

pub(crate) fn save_settings(s: &Settings) -> Result<(), String> {
    std::fs::create_dir_all(root()).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&root().join("settings.json"), serde_json::to_string_pretty(s).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())
}

// ---- before a Play start ------------------------------------------------------------------

/// What a Play start adds for the coach: (command line, plugins for this start), or None when
/// it's off, the mode isn't one it reviews, or the recorder can't be had (the game starts
/// without it; the reason is logged)
pub(crate) fn for_start(st: &Shared, mode: &str, has_map: bool) -> Option<(Vec<String>, Vec<String>)> {
    if !settings().on || !has_map || !MODES.contains(&mode) {
        return None;
    }
    if !crate::career::recorder_in_game(st) {
        return None;
    }
    let id = format!("p{}", now());
    Some((vec!["+localinfo".into(), "ls_coach".into(), id], vec!["gm_simrec.amxx".into()]))
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---- after a game: recordings into reviews ------------------------------------------------

fn game_simrec(g: &crate::game::Game) -> PathBuf {
    g.dir.join("addons/amxmodx/data/simrec")
}

/// Whether a file of the game's is whole: gm_simrec's last line says the map ended, or the game
/// is closed and the file hasn't changed for a minute (a crash or a hard quit)
fn whole(p: &Path, game_open: bool) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(p) else { return false };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mut tail = vec![0u8; 200.min(len as usize)];
    if f.seek(SeekFrom::Start(len.saturating_sub(tail.len() as u64))).is_ok() && f.read_exact(&mut tail).is_ok() && String::from_utf8_lossy(&tail).contains(",mapend,") {
        return true;
    }
    let quiet = std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() >= 60);
    !game_open && quiet
}

/// The coach's files in the game: whole ones become reviews (or go, when too short to review);
/// returns the reviews made, and whether a game is being recorded now
pub fn collect(st: &Shared) -> (Vec<String>, bool) {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(g) = st.game().filter(|g| g.remote.is_none() && !g.dedicated) else { return (vec![], false) };
    let dir = game_simrec(&g);
    let open = crate::sys::game_running();
    let mut made = Vec::new();
    let mut live = false;
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(GAME_PREFIX) && n.to_ascii_lowercase().ends_with(".csv")))
        .collect();
    files.sort();
    for p in files {
        if std::fs::symlink_metadata(&p).map(|m| m.file_type().is_symlink()).unwrap_or(true) {
            continue;
        }
        if !whole(&p, open) {
            live = true;
            continue;
        }
        // (the game's recording goes once it's a review, or when it can never be one; a review
        // that couldn't be written (a full disk) keeps it for the next look)
        let r = review_file(&g, &p);
        match &r {
            Ok(Some(id)) => made.push(id.clone()),
            Ok(None) => {}
            Err(Fail::Bad(e)) => crate::diagnostics::log_error("coach: a recording", e),
            Err(Fail::Write(e)) => crate::diagnostics::log_error("coach: a review couldn't be saved; the recording is kept to try again", e),
        }
        if source_goes(&r) {
            let _ = std::fs::remove_file(&p);
        }
    }
    if !made.is_empty() {
        trim();
    }
    (made, live)
}

/// Why a recording didn't become a review
#[derive(Debug, PartialEq)]
enum Fail {
    /// the recording itself: gone, too big, not a recording (it never will be one)
    Bad(String),
    /// the review couldn't be written here (a full disk, a folder that can't be written)
    Write(String),
}

/// Whether the game's recording goes after a try: once it's a review (or too short for one), or
/// when it can never be one; kept when only the writing failed
fn source_goes(r: &Result<Option<String>, Fail>) -> bool {
    !matches!(r, Err(Fail::Write(_)))
}

/// One whole recording into a review (None: too short to review)
fn review_file(g: &crate::game::Game, p: &Path) -> Result<Option<String>, Fail> {
    let size = std::fs::metadata(p).map_err(|e| Fail::Bad(e.to_string()))?.len();
    if size > crate::tools::replay::MAX_FILE {
        return Err(Fail::Bad(crate::tools::replay::too_big(size)));
    }
    let rec = crate::tools::replay::parse_recording(std::io::BufReader::new(std::fs::File::open(p).map_err(|e| Fail::Bad(e.to_string()))?)).map_err(Fail::Bad)?;
    let file = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let stem = file.trim_end_matches(".csv").trim_end_matches(".CSV");
    let rest = stem.strip_prefix(GAME_PREFIX).unwrap_or(stem);
    let map = crate::tools::overlays::map_of(rest, |m| crate::maps::safe_arg(m) && crate::tools::mapinfo::locate(g, m).is_some());
    let at = rest.rsplit('_').next().and_then(|t| t.parse::<u64>().ok()).filter(|t| *t > 1_000_000_000).unwrap_or_else(now);
    let id = format!("m{at}");
    let name = format!("{PREFIX}{id}_{rest}.csv");
    let nav = crate::career::coach_nav(g, &map);
    let places = |q: [i32; 3]| crate::tools::health::place_at(nav.as_ref(), [q[0] as f32, q[1] as f32, q[2] as f32]);
    let Some(mut review) = build(&rec, &map, &places, Some(&name)) else { return Ok(None) };
    review.id = id.clone();
    review.at = at;
    review.places = nav.is_some();
    keep_review(review, p, &name, &recordings_dir(), &reviews_dir()).map_err(Fail::Write)?;
    Ok(Some(id))
}

/// A review written, with its copy of the game's recording (for Replay) when that can be made.
/// When the review can't be written the copy goes too: the game's recording is still there to try
/// again from (collect keeps it).
fn keep_review(mut review: Review, src: &Path, name: &str, recordings: &Path, reviews: &Path) -> Result<(), String> {
    let copy = recordings.join(name);
    let copied = std::fs::create_dir_all(recordings).is_ok() && std::fs::copy(src, &copy).is_ok();
    if !copied {
        let _ = std::fs::remove_file(&copy);
        review.recording = None;
        strip_replay(&mut review);
    }
    let written = std::fs::create_dir_all(reviews).map_err(|e| e.to_string()).and_then(|_| crate::sys::write_atomic(&reviews.join(format!("{}.json", review.id)), serde_json::to_string(&review).unwrap_or_default().as_bytes()).map_err(|e| e.to_string()));
    if written.is_err() && copied {
        let _ = std::fs::remove_file(&copy);
    }
    written
}

fn strip_replay(r: &mut Review) {
    for n in r.outcome.coach.iter_mut() {
        n.replay = None;
    }
    r.outcome.recording = None;
}

/// A review id as the app writes them (m<unix time>)
fn plain_id(id: &str) -> bool {
    id.len() > 1 && id.len() <= 24 && id.starts_with('m') && id[1..].bytes().all(|c| c.is_ascii_digit())
}

fn load(id: &str) -> Option<Review> {
    if !plain_id(id) {
        return None;
    }
    let b = std::fs::read(reviews_dir().join(format!("{id}.json"))).ok()?;
    serde_json::from_slice(&b).ok()
}

/// Every review, newest first
fn all() -> Vec<Review> {
    let mut v: Vec<Review> = std::fs::read_dir(reviews_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            load(n.strip_suffix(".json")?)
        })
        .collect();
    v.sort_by(|a, b| b.at.cmp(&a.at).then(b.id.cmp(&a.id)));
    v
}

/// Keeps reviews and recordings to the settings: the oldest reviews beyond MAX_REVIEWS go, and
/// recordings beyond the last `keep` or over the size cap (the review stays, without Replay)
pub fn trim() {
    let s = settings();
    let mut list = all();
    for old in list.split_off(MAX_REVIEWS.min(list.len())) {
        if let Some(f) = old.recording.as_deref().and_then(|n| crate::career::recordings::file_in_of(&recordings_dir(), n, PREFIX)) {
            let _ = std::fs::remove_file(f);
        }
        let _ = std::fs::remove_file(reviews_dir().join(format!("{}.json", old.id)));
    }
    // (oldest first)
    let with: Vec<(String, u64, bool)> = list
        .iter()
        .rev()
        .filter_map(|r| {
            let f = crate::career::recordings::file_in_of(&recordings_dir(), r.recording.as_deref()?, PREFIX)?;
            Some((r.id.clone(), std::fs::metadata(f).map(|m| m.len()).unwrap_or(0), false))
        })
        .collect();
    for id in crate::career::recordings::to_trim(&with, s.keep, s.cap_mb) {
        let Some(mut r) = load(&id) else { continue };
        if let Some(f) = r.recording.as_deref().and_then(|n| crate::career::recordings::file_in_of(&recordings_dir(), n, PREFIX)) {
            let _ = std::fs::remove_file(f);
        }
        r.recording = None;
        strip_replay(&mut r);
        let _ = crate::sys::write_atomic(&reviews_dir().join(format!("{id}.json")), serde_json::to_string(&r).unwrap_or_default().as_bytes());
    }
}

fn disk_mb() -> f64 {
    let bytes: u64 = all().iter().filter_map(|r| crate::career::recordings::file_in_of(&recordings_dir(), r.recording.as_deref()?, PREFIX)).filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum();
    (bytes as f64 / 1048576.0 * 10.0).round() / 10.0
}

// ---- the review -----------------------------------------------------------------------------

/// A Play game's review: Career's Outcome (so career/coach.rs reads it as a night) and Play's extras
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Review {
    pub id: String,
    /// when it was played (unix seconds)
    pub at: u64,
    pub map: String,
    pub mode: String,
    /// the person's name in the game, and their team most rounds (1 T, 2 CT)
    pub you: String,
    pub team: u8,
    pub bots: u32,
    pub people: u32,
    /// minutes of play
    pub minutes: u32,
    /// the recording in the app's recordings folder (Replay), while it's kept
    pub recording: Option<String>,
    /// place names from the map's nav
    pub places: bool,
    pub outcome: Outcome,
    pub more: Vec<RoundMore>,
    pub swings: Vec<Swing>,
    pub tips: Vec<Tip>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Death {
    /// seconds into the round
    pub t: f32,
    /// ids as in the Outcome: "you", else the name ("" the world)
    pub of: String,
    pub by: String,
    pub gun: String,
    pub hs: bool,
    pub place: String,
    /// the victim was on your side
    pub ours: bool,
    /// the killer died to the victim's side within 3 s
    pub traded: bool,
    /// a teamkill, a fall or own grenade
    pub odd: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Side {
    /// grenades thrown: HE, flash, smoke
    pub he: u32,
    pub flash: u32,
    pub smoke: u32,
    /// damage done with HE grenades
    pub he_dmg: u32,
    /// the average gear value and money a player had when the round started
    pub value: u32,
    pub money: u32,
    /// 0 full, 1 save, 2 force (career/save.rs Round.buy)
    pub buy: u8,
    pub alive: u32,
    pub traded: u32,
    pub plan: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct RoundMore {
    /// the round's start in the recording (game time), for Replay
    pub start: f32,
    pub secs: f32,
    /// your side that round ("T"/"CT")
    pub side: String,
    pub deaths: Vec<Death>,
    /// [yours, theirs]
    pub sides: [Side; 2],
    /// your round: kills, damage, died (and where)
    pub k: u32,
    pub dmg: u32,
    pub died: bool,
    pub died_at: String,
    /// how far you went that round (units), and for how many seconds you were alive in it
    pub moved: u32,
    pub alive_secs: f32,
    /// the coach's why (career/coach.rs why): {key, args}
    pub why: Vec<Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Swing {
    /// 1-based
    pub round: u32,
    pub key: String,
    pub args: serde_json::Map<String, Value>,
    pub score: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Tip {
    pub key: String,
    pub args: serde_json::Map<String, Value>,
    /// 1-based
    pub rounds: Vec<u32>,
}

fn args(v: Value) -> serde_json::Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

/// A gun's price by CS weapon id (the spawn pistols free: everyone has one)
fn price(csw: u32) -> u32 {
    match csw {
        1 => 600,
        3 => 2750,
        5 => 3000,
        7 => 1400,
        8 => 3500,
        10 => 800,
        11 => 750,
        12 => 1700,
        13 => 4200,
        14 => 2000,
        15 => 2250,
        18 => 4750,
        19 => 1500,
        20 => 5750,
        21 => 1700,
        22 => 3100,
        23 => 1250,
        24 => 5000,
        26 => 650,
        27 => 3500,
        28 => 2500,
        30 => 2350,
        _ => 0,
    }
}

/// gm_simrec's loadout detail (bits;armor;helmet;kit;money;he;flash;smoke) as (gear value, money)
fn gear(detail: &str) -> Option<(u32, u32)> {
    let v: Vec<i64> = detail.split(';').map(|x| x.trim().parse::<i64>().unwrap_or(0)).collect();
    if v.len() < 8 {
        return None;
    }
    let bits = v[0].max(0) as u64;
    let guns: u32 = (1..=30).filter(|i| bits & (1u64 << i) != 0).map(price).sum();
    let armor = if v[1] > 0 { if v[2] > 0 { 1000 } else { 650 } } else { 0 };
    let kit = if v[3] > 0 { 200 } else { 0 };
    let nades = (v[5].clamp(0, 1) * 300 + v[6].clamp(0, 2) * 200 + v[7].clamp(0, 1) * 300) as u32;
    Some((guns + armor + kit + nades, v[4].max(0) as u32))
}

/// A side's buy from its average gear value: a full buy (rifles and armor), a save or a force
fn buy_of(value: u32, team: u8) -> u8 {
    let full = if team == 1 { 3000 } else { 3400 };
    if value >= full {
        0
    } else if value <= 1200 {
        1
    } else {
        2
    }
}

fn side_word(team: u8) -> &'static str {
    if team == 1 {
        "T"
    } else {
        "CT"
    }
}

/// A recording of a Classic game into its review (None: no person in it, or too few rounds)
pub fn build(rec: &Recording, map: &str, places: coach::Places, rec_name: Option<&str>) -> Option<Review> {
    build_for(rec, map, places, rec_name, None)
}

/// build, from one player's side: the person (the human seen most: a friend who joined is
/// another human), or `who` by name (tests read a game from a bot's seat, one that played)
pub fn build_for(rec: &Recording, map: &str, places: coach::Places, rec_name: Option<&str>, who: Option<&str>) -> Option<Review> {
    let me = match who {
        Some(n) => rec.players.iter().find(|p| p.name == n)?,
        None => rec.players.iter().filter(|p| !p.bot).max_by_key(|p| (p.count, std::cmp::Reverse(p.id)))?,
    };
    let ids: HashMap<u8, String> = {
        let mut seen: HashMap<String, u32> = HashMap::new();
        rec.players
            .iter()
            .map(|p| {
                if p.id == me.id {
                    return (p.id, "you".to_string());
                }
                let n = seen.entry(p.name.clone()).or_default();
                *n += 1;
                (p.id, if *n > 1 { format!("{} ({})", p.name, p.id) } else { p.name.clone() })
            })
            .collect()
    };
    let id_of = |n: u8| ids.get(&n).cloned().unwrap_or_default();
    let team_at = |who: u8, from: f32, to: f32| -> u8 {
        let Some(p) = rec.players.iter().find(|p| p.id == who) else { return 0 };
        let ts = &rec.cols.t[p.start..p.start + p.count];
        let a = ts.partition_point(|&t| t < from);
        if a < ts.len() && ts[a] <= to && rec.cols.team[p.start + a] != 0 {
            return rec.cols.team[p.start + a];
        }
        // (dead the whole round: the nearest sample)
        rec.sample_at(who, (from + to) / 2.0).map(|i| rec.cols.team[i]).unwrap_or(0)
    };
    // the rounds that ended with a winner
    let rounds: Vec<(f32, f32, u8)> = rec.rounds.iter().filter_map(|r| Some((r.start, r.end?, r.winner?))).filter(|(s, e, _)| e - s >= 3.0).collect();
    let mut log: Vec<Round> = Vec::new();
    let mut kills: Vec<Kill> = Vec::new();
    let mut more: Vec<RoundMore> = Vec::new();
    let mut lines: BTreeMap<u8, Line> = BTreeMap::new();
    let mut ours_rounds: HashMap<u8, (u32, u32)> = HashMap::new();
    let mut my_team_count: HashMap<u8, u32> = HashMap::new();
    let mut my_throws = 0u32;
    // (each round's most players up and down, for the swings)
    let mut advantage: Vec<(i32, i32)> = Vec::new();
    for (i, &(start, end, winner)) in rounds.iter().enumerate() {
        let my = team_at(me.id, start, end);
        if my != 1 && my != 2 {
            continue;
        }
        *my_team_count.entry(my).or_default() += 1;
        let next = rounds.get(i + 1).map(|r| r.0).unwrap_or(end + 8.0);
        // who played the round, and on which side
        let mut teams: HashMap<u8, u8> = HashMap::new();
        for p in &rec.players {
            let t = team_at(p.id, start, end);
            if (t == 1 || t == 2) && p.count > 0 {
                let ts = &rec.cols.t[p.start..p.start + p.count];
                let a = ts.partition_point(|&x| x < start);
                if a < ts.len() && ts[a] <= end {
                    teams.insert(p.id, t);
                }
            }
        }
        for (&p, &t) in &teams {
            let e = ours_rounds.entry(p).or_default();
            if t == my {
                e.0 += 1;
            } else {
                e.1 += 1;
            }
            let l = lines.entry(p).or_insert_with(|| Line { name: rec.players.iter().find(|x| x.id == p).map(|x| x.name.clone()).unwrap_or_default(), id: id_of(p), bot: rec.players.iter().find(|x| x.id == p).map(|x| x.bot as u8).unwrap_or(1), ..Default::default() });
            l.rounds += 1;
        }
        let on = |p: u8| teams.get(&p).copied().unwrap_or(0);
        let r_idx = log.len() as u32;
        // the deaths, in order
        let mut ks: Vec<&crate::tools::replay::Kill> = rec.kills.iter().filter(|k| k.t >= start && k.t < next).collect();
        ks.sort_by(|a, b| a.t.total_cmp(&b.t));
        let mut deaths: Vec<Death> = Vec::new();
        let mut per_kills: HashMap<u8, u32> = HashMap::new();
        // (everyone seen alive in the round was there from its start: no respawns in Classic)
        let mut alive: [i32; 3] = [0, 0, 0];
        for &t in teams.values() {
            alive[t as usize] += 1;
        }
        let mut lone: [Option<(u8, i32)>; 3] = [None, None, None];
        let mut most_ahead = 0i32;
        let mut most_behind = 0i32;
        let enemy = if my == 1 { 2 } else { 1 };
        for k in &ks {
            let vt = on(k.victim);
            let kt = on(k.killer);
            let before_end = k.t <= end;
            if let Some(l) = lines.get_mut(&k.victim) {
                l.d += 1;
            }
            let odd = if k.cause != "enemy" {
                if k.fall.is_some() { "fall" } else if k.cause == "suicide" { "self" } else { "world" }
            } else if k.team_kill || (vt != 0 && vt == kt) {
                "tk"
            } else {
                ""
            };
            if odd.is_empty() {
                if let Some(l) = lines.get_mut(&k.killer) {
                    l.k += 1;
                    if k.headshot {
                        l.hs += 1;
                    }
                }
                *per_kills.entry(k.killer).or_default() += 1;
                let at = rec.sample_at(k.killer, k.t).map(|j| [rec.cols.x[j] as i32, rec.cols.y[j] as i32, rec.cols.z[j] as i32]).unwrap_or_default();
                let fell = k.at.map(|a| [a[0] as i32, a[1] as i32, a[2] as i32]).unwrap_or(at);
                kills.push(Kill { round: r_idx, t: ((k.t - start) * 10.0).round() / 10.0, by: id_of(k.killer), of: id_of(k.victim), at, fell, hs: k.headshot, gun: k.weapon.clone() });
            } else if odd == "tk" {
                if let Some(l) = lines.get_mut(&k.killer) {
                    l.tk += 1;
                }
            }
            let fell = k.at.map(|a| [a[0] as i32, a[1] as i32, a[2] as i32]).unwrap_or_default();
            deaths.push(Death {
                t: ((k.t - start) * 10.0).round() / 10.0,
                of: id_of(k.victim),
                by: if k.cause == "enemy" { id_of(k.killer) } else { String::new() },
                gun: k.weapon.clone(),
                hs: k.headshot,
                place: if k.at.is_some() { coach::place_words(&places(fell)) } else { String::new() },
                ours: vt == my,
                traded: odd.is_empty() && ks.iter().any(|x| x.t > k.t && x.t - k.t <= TRADE_SECS && x.victim == k.killer && x.cause == "enemy" && on(x.killer) == vt),
                odd: odd.into(),
            });
            if before_end && (vt == 1 || vt == 2) {
                alive[vt as usize] = (alive[vt as usize] - 1).max(0);
                for s in [1usize, 2] {
                    let o = 3 - s;
                    if alive[s] == 1 && alive[o] >= 1 {
                        let last = teams.iter().find(|(&p, &t)| t as usize == s && !ks.iter().any(|x| x.victim == p && x.t <= k.t)).map(|(&p, _)| p);
                        if let Some(p) = last {
                            let vs = lone[s].map(|(q, n)| if q == p { n.max(alive[o]) } else { alive[o] }).unwrap_or(alive[o]);
                            lone[s] = Some((p, vs));
                        }
                    }
                }
                most_ahead = most_ahead.max(alive[my as usize] - alive[enemy as usize]);
                most_behind = most_behind.max(alive[enemy as usize] - alive[my as usize]);
            }
        }
        // opening duel
        if let Some(first) = ks.iter().find(|k| k.cause == "enemy" && on(k.killer) != on(k.victim) && k.t <= end) {
            if let Some(l) = lines.get_mut(&first.killer) {
                l.ok += 1;
            }
            if let Some(l) = lines.get_mut(&first.victim) {
                l.od += 1;
            }
        }
        for (p, n) in per_kills {
            if let Some(l) = lines.get_mut(&p) {
                match n {
                    3 => l.k3 += 1,
                    4 => l.k4 += 1,
                    5.. => l.k5 += 1,
                    _ => {}
                }
            }
        }
        // the clutch: the last one standing who won it against two or more
        let (clutch, vs) = match lone[winner as usize] {
            Some((p, n)) if n >= 2 => {
                if let Some(l) = lines.get_mut(&p) {
                    l.clutch += 1;
                }
                (id_of(p), n as u32)
            }
            _ => (String::new(), 0),
        };
        // damage, and HE damage per side
        let mut sides: [Side; 2] = [Side::default(), Side::default()];
        let si = |t: u8| if t == my { 0usize } else { 1 };
        let mut my_dmg = 0u32;
        for h in rec.hits.iter().filter(|h| h.t >= start && h.t <= end) {
            let (a, v) = (on(h.attacker), on(h.victim));
            if a == 0 || a == v {
                continue;
            }
            let d = h.damage.clamp(0.0, 100.0) as u32;
            if let Some(l) = lines.get_mut(&h.attacker) {
                l.dmg += d;
            }
            if h.attacker == me.id {
                my_dmg += d;
            }
            if h.nade {
                sides[si(a)].he_dmg += d;
            }
        }
        // what happened: plants, defuses, rescues, grenades, plans, gear
        let evs: Vec<&crate::tools::replay::Event> = rec.events.iter().filter(|e| e.t >= start - 1.0 && e.t <= end).collect();
        let mut planted = false;
        let mut defused = false;
        let mut rescued = false;
        let mut gear_of: [Vec<(u32, u32)>; 2] = [vec![], vec![]];
        for e in &evs {
            let t = on(e.id);
            match e.event.as_str() {
                "planted" => {
                    planted = true;
                    if let Some(l) = lines.get_mut(&e.id) {
                        l.plant += 1;
                    }
                }
                "defused" => {
                    defused = true;
                    if let Some(l) = lines.get_mut(&e.id) {
                        l.defuse += 1;
                    }
                }
                "hostage_rescue" => rescued = true,
                "throw" if t != 0 => {
                    let s = &mut sides[si(t)];
                    match e.detail.trim() {
                        "4" => s.he += 1,
                        "25" => s.flash += 1,
                        "9" => s.smoke += 1,
                        _ => {}
                    }
                    if e.id == me.id {
                        my_throws += 1;
                    }
                }
                "loadout" if t != 0 && e.t <= start + 15.0 => {
                    if let Some(g) = gear(&e.detail) {
                        gear_of[si(t)].push(g);
                    }
                }
                "plan" => {
                    if let Some((s, name)) = e.detail.split_once(';') {
                        let t = if s == "T" { 1 } else { 2 };
                        let side = &mut sides[si(t)];
                        if side.plan.is_empty() && !name.trim().is_empty() {
                            side.plan = name.trim().to_string();
                        }
                    }
                }
                _ => {}
            }
        }
        for (k, g) in gear_of.iter().enumerate() {
            if !g.is_empty() {
                sides[k].value = g.iter().map(|x| x.0).sum::<u32>() / g.len() as u32;
                sides[k].money = g.iter().map(|x| x.1).sum::<u32>() / g.len() as u32;
            }
            sides[k].buy = buy_of(sides[k].value, if k == 0 { my } else { enemy });
            sides[k].alive = alive[if k == 0 { my } else { enemy } as usize].max(0) as u32;
        }
        for d in &deaths {
            if d.traded {
                sides[if d.ours { 0 } else { 1 }].traded += 1;
            }
        }
        let losers_alive = alive[if winner == 1 { 2 } else { 1 }];
        let why = if defused {
            "defuse"
        } else if planted && winner == 1 && losers_alive > 0 {
            "bomb"
        } else if rescued && winner == 2 && losers_alive > 0 {
            "rescue"
        } else if losers_alive > 0 {
            "time"
        } else {
            "elim"
        };
        // (buy and plans as Career keeps them: [T, CT])
        let (t_side, ct_side) = if my == 1 { (&sides[0], &sides[1]) } else { (&sides[1], &sides[0]) };
        let plans = if t_side.plan.is_empty() && ct_side.plan.is_empty() { vec![] } else { vec![t_side.plan.clone(), ct_side.plan.clone()] };
        log.push(Round { w: if winner == my { 0 } else { 1 }, side: side_word(winner).into(), why: why.into(), clutch, vs, buy: [t_side.buy, ct_side.buy], plans, you: None, rec: vec![], mixed: false });
        let mine_died = deaths.iter().find(|d| d.of == "you");
        // (how far you went: a new player who stays at spawn hears about it)
        let (mut moved, mut alive_secs) = (0f32, 0f32);
        if me.count > 0 {
            let ts = &rec.cols.t[me.start..me.start + me.count];
            let a = ts.partition_point(|&x| x < start);
            let b = ts.partition_point(|&x| x <= end);
            for j in me.start + a..me.start + b {
                if j > me.start + a {
                    moved += (rec.cols.x[j] - rec.cols.x[j - 1]).hypot(rec.cols.y[j] - rec.cols.y[j - 1]);
                }
            }
            if b > a {
                alive_secs = ts[b - 1] - ts[a];
            }
        }
        more.push(RoundMore {
            start,
            secs: ((end - start) * 10.0).round() / 10.0,
            side: side_word(my).into(),
            k: kills.iter().filter(|k| k.round == r_idx && k.by == "you").count() as u32,
            dmg: my_dmg,
            died: mine_died.is_some(),
            died_at: mine_died.map(|d| d.place.clone()).unwrap_or_default(),
            moved: moved as u32,
            alive_secs: (alive_secs * 10.0).round() / 10.0,
            deaths,
            sides,
            why: vec![],
        });
        advantage.push((most_ahead, most_behind));
    }
    if log.len() < MIN_ROUNDS {
        return None;
    }
    let my_team = my_team_count.iter().max_by_key(|(_, n)| **n).map(|(t, _)| *t).unwrap_or(0);
    // your side: those on your team most rounds
    let ours_ids: Vec<String> = ours_rounds.iter().filter(|(p, (a, b))| **p == me.id || a > b).map(|(p, _)| id_of(*p)).collect();
    let (mut us, mut them): (Vec<Line>, Vec<Line>) = (vec![], vec![]);
    for (p, l) in lines {
        if ours_ids.contains(&id_of(p)) {
            us.push(l);
        } else {
            them.push(l);
        }
    }
    let sort = |v: &mut Vec<Line>| v.sort_by(|a, b| (b.k as i64 * 2 - b.d as i64).cmp(&(a.k as i64 * 2 - a.d as i64)).then(b.k.cmp(&a.k)));
    sort(&mut us);
    sort(&mut them);
    let score = [log.iter().filter(|r| r.w == 0).count() as u32, log.iter().filter(|r| r.w == 1).count() as u32];
    let mut o = Outcome { score, rounds: log.len() as u32, map: map.to_string(), teams: [us, them], log, kills, how: "play".into(), recording: rec_name.map(String::from), ..Default::default() };
    let starts: Vec<f32> = more.iter().map(|m| m.start).collect();
    // (Play's voice: your team, never a bot held up as the one to build around)
    let marks = rec_name.map(|n| coach::one_recording(n, &starts));
    o.coach = coach::notes_in(&o, &ours_ids, places, marks.as_deref(), coach::Voice::Play);
    // each round's why, the swings, the tips
    for (i, m) in more.iter_mut().enumerate() {
        m.why = coach::why(&o, i, &ours_ids).into_iter().map(|(k, a, _)| json!({"key": k, "args": a})).collect();
    }
    if let Some(n) = keep_you(&o, &more, rec_name) {
        o.coach.insert(0, n);
    }
    let swings = swings(&o, &more, &advantage);
    let tips = tips(&o, &more, my_throws);
    let seconds = rec.seconds();
    Some(Review {
        map: map.to_string(),
        mode: "classic".into(),
        you: me.name.clone(),
        team: my_team,
        bots: rec.players.iter().filter(|p| p.bot).count() as u32,
        people: rec.players.iter().filter(|p| !p.bot).count() as u32,
        minutes: (seconds / 60.0).round() as u32,
        recording: rec_name.map(String::from),
        outcome: o,
        more,
        swings,
        tips,
        ..Default::default()
    })
}

/// Keep doing this, about the person (Play): trades they made, opening duels they won, a clutch,
/// plants, the best numbers on the team. None when nothing they did stands out.
fn keep_you(o: &Outcome, more: &[RoundMore], rec_name: Option<&str>) -> Option<crate::career::save::Note> {
    let me = o.teams[0].iter().find(|l| l.id == "you")?;
    let moment = |round: usize, t: f32| rec_name.zip(more.get(round)).map(|(n, m)| (n.to_string(), (m.start + t - 3.0).max(0.0)));
    let note = |key: &str, a: Value, rounds: Vec<u32>, replay: Option<(String, f32)>| Some(crate::career::save::Note { kind: "keep".into(), key: key.into(), args: args(a), rounds, replay, ..Default::default() });
    // your kills of someone who had just killed a teammate
    let mut trades: Vec<(usize, f32)> = Vec::new();
    for (i, m) in more.iter().enumerate() {
        for d in m.deaths.iter().filter(|d| !d.ours && d.by == "you" && d.odd.is_empty()) {
            if m.deaths.iter().any(|e| e.ours && e.by == d.of && e.t <= d.t && d.t - e.t <= TRADE_SECS) {
                trades.push((i, d.t));
            }
        }
    }
    if trades.len() >= 2 {
        let mut rounds: Vec<u32> = trades.iter().map(|(i, _)| *i as u32 + 1).collect();
        rounds.dedup();
        return note("coach.play.keepTrades", json!({"count": trades.len()}), rounds, moment(trades[0].0, trades[0].1));
    }
    if me.ok >= 2 && me.ok > me.od {
        return note("coach.play.keepOpenings", json!({"won": me.ok, "of": me.ok + me.od}), vec![], None);
    }
    if let Some(i) = o.log.iter().position(|r| r.clutch == "you") {
        return note("coach.play.keepClutch", json!({"vs": o.log[i].vs, "round": i + 1}), vec![i as u32 + 1], moment(i, 0.0));
    }
    if me.plant >= 2 {
        return note("coach.play.keepPlants", json!({"count": me.plant}), vec![], None);
    }
    let rounds = o.log.len().max(1) as u32;
    let best = o.teams[0].iter().all(|l| l.id == "you" || (l.k as i64 * 2 - l.d as i64) <= (me.k as i64 * 2 - me.d as i64));
    if best && me.k >= 5 && me.k > me.d {
        return note("coach.play.keepKd", json!({"k": me.k, "d": me.d, "adr": me.dmg / rounds}), vec![], None);
    }
    None
}

/// The rounds that turned the game: an upset of the buys, a man advantage thrown or a comeback,
/// a clutch, a streak ended, the first round. The three that weighed most, in round order.
fn swings(o: &Outcome, more: &[RoundMore], adv: &[(i32, i32)]) -> Vec<Swing> {
    let mut out: Vec<Swing> = Vec::new();
    let mut streak: (i8, u32) = (-1, 0);
    for (i, r) in o.log.iter().enumerate() {
        let m = &more[i];
        let won = r.w == 0;
        let (ours, theirs) = (m.sides[0].value as i64, m.sides[1].value as i64);
        let mut best: Option<Swing> = None;
        let mut offer = |key: &str, a: Value, score: f32| {
            if best.as_ref().map_or(true, |b| score > b.score) {
                best = Some(Swing { round: i as u32 + 1, key: key.into(), args: args(a), score });
            }
        };
        if !won && ours - theirs >= 1500 {
            offer("swing.upsetLost", json!({"ours": ours, "theirs": theirs}), 3.0 + (ours - theirs) as f32 / 2000.0);
        }
        if won && theirs - ours >= 1500 {
            offer("swing.upsetWon", json!({"ours": ours, "theirs": theirs}), 3.0 + (theirs - ours) as f32 / 2000.0);
        }
        let (ahead, behind) = adv.get(i).copied().unwrap_or_default();
        if !won && ahead >= 2 {
            offer("swing.thrown", json!({"up": ahead}), 2.5 + ahead as f32 * 0.5);
        }
        if won && behind >= 2 {
            offer("swing.comeback", json!({"down": behind}), 2.5 + behind as f32 * 0.5);
        }
        if !r.clutch.is_empty() {
            let key = if won { "swing.clutchOurs" } else { "swing.clutchTheirs" };
            offer(key, json!({"who": r.clutch, "vs": r.vs}), 2.0 + r.vs as f32 * 0.5);
        }
        if streak.1 >= 3 && streak.0 != r.w && (r.w == 0 || r.w == 1) {
            let key = if won { "swing.streakBroken" } else { "swing.streakEnded" };
            offer(key, json!({"count": streak.1}), 1.5 + streak.1 as f32 * 0.25);
        }
        if i == 0 {
            offer(if won { "swing.firstWon" } else { "swing.firstLost" }, json!({}), 1.0);
        }
        if streak.0 == r.w {
            streak.1 += 1;
        } else {
            streak = (r.w, 1);
        }
        if let Some(s) = best {
            out.push(s);
        }
    }
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    out.retain(|s| s.score >= 1.5);
    out.truncate(3);
    out.sort_by_key(|s| s.round);
    out
}

/// A few things for the person to try, from their own rounds: deaths nobody traded, the place
/// they died most, early deaths, opening duels, grenades, headshots; one "keep doing this" when
/// nothing stands out
fn tips(o: &Outcome, more: &[RoundMore], throws: u32) -> Vec<Tip> {
    let mut out: Vec<(f32, Tip)> = Vec::new();
    let mine: Vec<(usize, &Death)> = more.iter().enumerate().flat_map(|(i, m)| m.deaths.iter().filter(|d| d.of == "you").map(move |d| (i, d))).collect();
    let rounds_of = |v: &[(usize, &Death)]| -> Vec<u32> {
        let mut r: Vec<u32> = v.iter().map(|(i, _)| *i as u32 + 1).collect();
        r.dedup();
        r
    };
    let n = mine.len();
    let untraded: Vec<(usize, &Death)> = mine.iter().filter(|(_, d)| !d.traded && d.odd.is_empty()).copied().collect();
    if untraded.len() >= 3 && untraded.len() * 2 >= n {
        out.push((untraded.len() as f32 / n.max(1) as f32 * 3.0, Tip { key: "tip.untraded".into(), args: args(json!({"count": untraded.len(), "deaths": n})), rounds: rounds_of(&untraded) }));
    }
    let mut at: BTreeMap<&str, Vec<(usize, &Death)>> = BTreeMap::new();
    for (i, d) in &mine {
        if !d.place.is_empty() {
            at.entry(d.place.as_str()).or_default().push((*i, *d));
        }
    }
    if let Some((place, v)) = at.iter().max_by_key(|(_, v)| v.len()) {
        if v.len() >= 3 && v.len() * 10 >= n * 3 {
            out.push((v.len() as f32 / n.max(1) as f32 * 3.5, Tip { key: "tip.place".into(), args: args(json!({"place": place, "count": v.len(), "deaths": n})), rounds: rounds_of(v) }));
        }
    }
    let early: Vec<(usize, &Death)> = mine.iter().filter(|(_, d)| d.t <= 20.0 && d.odd.is_empty()).copied().collect();
    if early.len() >= 3 && early.len() * 4 >= n {
        out.push((early.len() as f32 / n.max(1) as f32 * 3.0, Tip { key: "tip.early".into(), args: args(json!({"count": early.len()})), rounds: rounds_of(&early) }));
    }
    // rounds you stayed near where you started while alive for a while
    let idle: Vec<u32> = more.iter().enumerate().filter(|(_, m)| m.alive_secs >= 30.0 && m.moved < 400).map(|(i, _)| i as u32 + 1).collect();
    if idle.len() >= 2 {
        out.push((2.0 + idle.len() as f32 * 0.4, Tip { key: "tip.idle".into(), args: args(json!({"count": idle.len()})), rounds: idle }));
    }
    if let Some(me) = o.teams[0].iter().find(|l| l.id == "you") {
        if me.od >= 3 && me.od > me.ok {
            out.push((1.5 + (me.od - me.ok) as f32 * 0.3, Tip { key: "tip.openings".into(), args: args(json!({"lost": me.od, "of": me.od + me.ok})), rounds: vec![] }));
        }
        let rounds = o.log.len() as u32;
        let money_rounds = more.iter().filter(|m| m.sides[0].money + m.sides[0].value >= 1500).count() as u32;
        if money_rounds >= 6 && (throws as f32) < money_rounds as f32 * 0.3 {
            out.push((1.8, Tip { key: if throws == 0 { "tip.noNades" } else { "tip.fewNades" }.into(), args: args(json!({"count": throws, "rounds": money_rounds})), rounds: vec![] }));
        }
        if me.k >= 8 && me.hs * 4 < me.k {
            out.push((1.2, Tip { key: "tip.headshots".into(), args: args(json!({"pct": (me.hs * 100 / me.k.max(1)), "k": me.k})), rounds: vec![] }));
        }
        // nothing else stood out: a good game is said, a quiet one gets the trading advice
        let adr = me.dmg / rounds.max(1);
        if rounds > 0 && me.k >= me.d && adr >= 60 && out.is_empty() {
            out.push((0.5, Tip { key: "tip.keep".into(), args: args(json!({"k": me.k, "d": me.d, "adr": adr})), rounds: vec![] }));
        } else if rounds > 0 && adr < 40 {
            out.push((1.0, Tip { key: "tip.impact".into(), args: args(json!({"k": me.k, "adr": adr})), rounds: vec![] }));
        }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.into_iter().take(4).map(|x| x.1).collect()
}

// ---- the page's and agents' routes ----------------------------------------------------------

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/coach", get(api_overview))
        .route("/api/coach/settings", post(api_settings))
        .route("/api/coach/reviews", get(api_reviews))
        .route("/api/coach/reviews/:id", get(api_review))
        .route("/api/coach/reviews/:id/why/:round", get(api_why))
        .route("/api/coach/reviews/:id/delete", post(api_delete))
}

/// A review in the list: when, where, the score and the first note
fn brief(r: &Review) -> Value {
    let o = &r.outcome;
    json!({"id": r.id, "at": r.at, "map": r.map, "mode": r.mode, "score": o.score, "rounds": o.rounds, "minutes": r.minutes, "bots": r.bots, "team": r.team,
           "you": o.teams[0].iter().find(|l| l.id == "you").map(|l| json!({"k": l.k, "d": l.d})), "replay": r.recording.is_some(),
           "note": o.coach.first().map(|n| json!({"kind": n.kind, "key": n.key, "args": n.args}))})
}

fn overview(st: &Shared) -> Value {
    let (made, live) = collect(st);
    let s = settings();
    let reviews: Vec<Value> = all().iter().map(brief).collect();
    json!({"on": s.on, "keep": s.keep, "cap_mb": s.cap_mb, "modes": MODES, "recording": live, "made": made, "disk_mb": disk_mb(), "reviews": reviews})
}

async fn api_overview(State(st): State<Shared>) -> Reply {
    ok(blocking(move || overview(&st)).await)
}

async fn api_reviews(State(st): State<Shared>) -> Reply {
    ok(blocking(move || {
        let (_, live) = collect(&st);
        json!({"recording": live, "reviews": all().iter().map(brief).collect::<Vec<_>>()})
    })
    .await)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SettingsReq {
    on: Option<bool>,
    keep: Option<u32>,
    cap_mb: Option<u64>,
}

async fn api_settings(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<SettingsReq>) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    blocking(move || {
        let mut s = settings();
        if let Some(on) = req.on {
            s.on = on;
        }
        if let Some(k) = req.keep {
            s.keep = k.clamp(1, 100);
        }
        if let Some(c) = req.cap_mb {
            s.cap_mb = c.clamp(50, 5000);
        }
        if let Err(e) = save_settings(&s) {
            return err(crate::i18n::Msg::new("coach.couldntSave", "Couldn't save the coach's settings ({{reason}}).").arg("reason", &e).en());
        }
        if req.keep.is_some() || req.cap_mb.is_some() {
            trim();
        }
        ok(overview(&st))
    })
    .await
}

/// What coach settings as sent (keep, cap_mb) would keep, as api_settings clamps them: None for
/// a value that isn't a whole number (that counts as lowering).
fn kept_as_sent(v: Option<&Value>, now: u64, lo: u64, hi: u64) -> Option<u64> {
    match v.filter(|v| !v.is_null()) {
        None => Some(now),
        Some(v) => v.as_u64().map(|n| n.clamp(lo, hi)),
    }
}

/// Whether coach settings as sent would keep fewer recordings or less disk than now, so
/// recordings past it are deleted (what agents are asked about, R-038).
pub fn lowers_kept(keep: Option<&Value>, cap_mb: Option<&Value>) -> bool {
    let s = settings();
    let lower = |v: Option<&Value>, now: u64, lo: u64, hi: u64| kept_as_sent(v, now, lo, hi).is_none_or(|n| n < now);
    lower(keep, u64::from(s.keep), 1, 100) || lower(cap_mb, s.cap_mb, 50, 5000)
}

/// The question for lowering what the coach keeps (R-038).
pub fn lower_question(keep: Option<&Value>, cap_mb: Option<&Value>) -> String {
    let s = settings();
    let shown = |v: Option<&Value>, now: u64, lo: u64, hi: u64| kept_as_sent(v, now, lo, hi).map(|n| n.to_string()).unwrap_or_else(|| "?".into());
    format!(
        "keep fewer Play review recordings (the newest {} within {} MB; now {} within {} MB): older recordings past it are deleted for good, and their reviews stay without Replay",
        shown(keep, u64::from(s.keep), 1, 100),
        shown(cap_mb, s.cap_mb, 50, 5000),
        s.keep,
        s.cap_mb
    )
}

fn no_review() -> String {
    crate::i18n::Msg::new("coach.noReview", "That match review isn't here (it may have been removed).").en()
}

async fn api_review(UrlPath(id): UrlPath<String>) -> Reply {
    blocking(move || match load(&id) {
        Some(r) => ok(json!({"ok": true, "review": r})),
        None => err(no_review()),
    })
    .await
}

/// The coach's answer to "why did we lose round N?": the reasons, and AI Conversation's own
/// words for them when its model is up (from the same facts, nothing more), as in Career
async fn api_why(UrlPath((id, round)): UrlPath<(String, usize)>) -> Reply {
    blocking(move || {
        let Some(r) = load(&id) else { return err(no_review()) };
        let o = &r.outcome;
        let ours: Vec<String> = o.teams[0].iter().map(|l| l.id.clone()).collect();
        let reasons = coach::why(o, round, &ours);
        if reasons.is_empty() {
            return err(crate::i18n::Msg::new("coach.noRound", "That round isn't in the game.").en());
        }
        let won = o.log.get(round).is_some_and(|x| x.w == 0);
        // (the coach's own words when the model's up and writes the app's language; else just the
        // written reasons, which the page shows in its language)
        let said = crate::smartchat::coach_talks()
            .map(|lang| {
                let q = crate::smartchat::reply::ReplyReq {
                    bot: "Coach".into(),
                    persona: "f".into(),
                    mood: "normal".into(),
                    kind: "reply".into(),
                    message: format!("why did we {} round {}?", if won { "win" } else { "lose" }, round + 1),
                    human: "you".into(),
                    context: json!({"place": "the app's match review, after a game with bots", "map": o.map}).as_object().cloned().unwrap_or_default(),
                    traits: "a coach: plain, short, only what happened".into(),
                    relation: "teammate".into(),
                    events: reasons.iter().map(|x| crate::smartchat::reply::plain(&x.2, 120)).collect(),
                    rude: false,
                    lobby: "normal".into(),
                    // (the question is the app's, in English; the coach answers in the app's language)
                    lang,
                    ..Default::default()
                }
                .tidy();
                crate::smartchat::reply_now(&q)
            })
            .flatten();
        ok(json!({"ok": true, "round": round, "won": won, "reasons": reasons.iter().map(|x| json!({"key": x.0, "args": x.1})).collect::<Vec<_>>(), "said": said}))
    })
    .await
}

/// The question before an agent deletes a review: which game it is
pub fn delete_question(id: &str) -> String {
    match load(id) {
        Some(r) => format!("delete the match review of {} ({} : {}, {} rounds) and its recording, for good", r.map, r.outcome.score[0], r.outcome.score[1], r.outcome.rounds),
        None => "delete a match review and its recording, for good".into(),
    }
}

async fn api_delete(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let Some(r) = load(&id) else { return err(no_review()) };
        if let Some(f) = r.recording.as_deref().and_then(|n| crate::career::recordings::file_in_of(&recordings_dir(), n, PREFIX)) {
            let _ = std::fs::remove_file(f);
        }
        let _ = std::fs::remove_file(reviews_dir().join(format!("{}.json", r.id)));
        drop(_l);
        ok(overview(&st))
    })
    .await
}

#[cfg(test)]
mod tests;
