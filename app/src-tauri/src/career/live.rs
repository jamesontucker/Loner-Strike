//! The live match page's feed (mockup v5 11-match; 06-week's "Being played by bots" Watch live):
//! the players on the map, the kill feed and live K/D while a night or another clan's match is
//! played, read from what the game already writes.
//!
//! - Where everyone is and who killed whom: gm_simrec's recording (tools/health/gm_simrec.sma),
//!   which a Career night has in your game (career::recorder_in_game) and the hidden server has
//!   for every match it plays. It's read as it grows: each poll reads only the bytes added since
//!   the last one (about 10 KB a second at most), and keeps only the latest spot of each player,
//!   the kills and the round marks. Nothing is asked of the game: the game pays nothing for it.
//! - The score, the round and each player's kills and deaths up to the last round: gm_scrim's
//!   career_live.json (written after every round), exactly the numbers the result will have. The
//!   kills of the round being played are added from the recording as they happen.
//! - The map: the radar maker's picture (tools/overview.rs), drawn once per map version on a
//!   low-priority thread and kept on disk; the Match night page asks for it before the game starts.
//!
//! Routes (all for the app's own pages: X-Panel):
//! - `GET  /api/career/:id/live?night=<night id>` or `?match=<match id>` (a match on the hidden
//!   server: another clan's league match, or your skipped night), `&since=<kill seq>`
//! - `GET  /api/career/:id/live/map/:map`  the map's picture (PNG) once it's drawn (202 while it's
//!   being drawn: asking starts it)
//! - `POST /api/career/:id/live/watch` `{night | match, speed}`: a match on the hidden server
//!   plays at that speed (1x by default, as the approved design says) while someone watches;
//!   the page says so every few seconds, and the match goes back to 3x when nobody does
//! - `POST /api/career/:id/live/keep` `{night | fixture, keep}`: "Replay later": that match's
//!   recording is kept however many newer ones come (recordings.rs)

use super::save::{Career, Night, Player};
use super::{blocking, err, forbidden, load, load_open, night, ok, save, season, sim_dir, Reply, LOCK};
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{Path as UrlPath, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

/// At most this much of a recording is read in one poll (the first one, opened mid-match, reads
/// it all in steps of this; a whole night is ~10-30 MB)
const STEP: u64 = 8 << 20;
/// A line longer than this isn't one of gm_simrec's (chat is the longest, ~200 bytes)
const MAX_LINE: usize = 4096;
/// A player with no sample for this long (game seconds) is dead: gm_simrec samples the living
/// every 0.1 s
const GONE: f32 = 0.6;
/// The kills kept per match (a long night has ~400)
const MAX_KILLS: usize = 2000;
/// The kills the feed sends at most at once (the page shows the last few)
const FEED_KILLS: usize = 12;
/// How often a feed works out again which file and which clans it reads
const RESOLVE: Duration = Duration::from_secs(10);
/// Feeds nobody asked for this long go
const IDLE: Duration = Duration::from_secs(300);

// ---- the recording, read as it grows ----------------------------------------------------

/// A player's latest sample
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Spot {
    pub t: f32,
    /// 1 T, 2 CT
    pub team: u8,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub hp: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KillRow {
    /// the kill's number in this recording (1, 2, ...): the page asks for the ones after the last it has
    pub n: u64,
    pub t: f32,
    pub killer: u8,
    pub victim: u8,
    pub hs: bool,
    pub weapon: String,
    /// each one's team when it happened (from the last sample: 0 not known)
    pub killer_team: u8,
    pub victim_team: u8,
    /// where the victim fell
    pub at: [f32; 2],
}

/// What a recording has said so far
#[derive(Debug, Default)]
pub struct Tail {
    pub path: PathBuf,
    offset: u64,
    rest: Vec<u8>,
    /// id -> (name, bot)
    pub names: HashMap<u8, (String, bool)>,
    pub spots: HashMap<u8, Spot>,
    /// the latest game time in it
    pub now: f32,
    pub kills: Vec<KillRow>,
    kill_n: u64,
    /// the rounds' starts and ends (game time)
    pub starts: Vec<f32>,
    pub ends: Vec<f32>,
    /// the bomb planted this round: (when, where)
    pub bomb: Option<(f32, [f32; 2])>,
    /// when the file was last written (unix seconds; gm_simrec flushes it every second)
    pub mtime: u64,
}

fn num(s: Option<&str>) -> Option<f32> {
    s?.trim().parse::<f32>().ok().filter(|v| v.is_finite() && v.abs() < 1.0e6)
}
fn id_of(s: Option<&str>) -> Option<u8> {
    s?.trim().parse::<u8>().ok().filter(|v| (1..=64).contains(v))
}

impl Tail {
    pub fn new(path: &Path) -> Tail {
        Tail { path: path.to_path_buf(), ..Default::default() }
    }

    /// One of gm_simrec's lines (tools/replay.rs has them all; this reads what the page shows)
    pub fn line(&mut self, l: &str) {
        let mut f = l.split(',');
        match f.next() {
            Some("S") => {
                let (Some(t), Some(id)) = (num(f.next()), id_of(f.next())) else { return };
                let team = num(f.next()).unwrap_or(0.0) as u8;
                let (Some(x), Some(y), Some(z)) = (num(f.next()), num(f.next()), num(f.next())) else { return };
                // vx vy vz, then yaw
                let yaw = num(f.nth(3)).unwrap_or(0.0);
                // pitch duck ground weapon clip keys, then hp
                let hp = num(f.nth(6)).unwrap_or(100.0) as i32;
                self.spots.insert(id, Spot { t, team, x, y, z, yaw, hp });
                self.now = self.now.max(t);
            }
            Some("K") => {
                let (Some(t), killer, Some(victim)) = (num(f.next()), f.next().and_then(|s| s.trim().parse::<u8>().ok()), id_of(f.next())) else { return };
                let hs = f.next().is_some_and(|s| s.trim() == "1");
                let weapon: String = f.next().unwrap_or("").trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(32).collect();
                let killer = killer.unwrap_or(0);
                let team = |id: u8| self.spots.get(&id).map_or(0, |s| s.team);
                let at = self.spots.get(&victim).map_or([0.0, 0.0], |s| [s.x, s.y]);
                self.kill_n += 1;
                self.kills.push(KillRow { n: self.kill_n, t, killer, victim, hs, weapon, killer_team: team(killer), victim_team: team(victim), at });
                if self.kills.len() > MAX_KILLS {
                    self.kills.drain(..self.kills.len() - MAX_KILLS);
                }
                self.now = self.now.max(t);
            }
            Some("R") => {
                let Some(t) = num(f.next()) else { return };
                match f.next().map(str::trim) {
                    Some("start") => {
                        self.starts.push(t);
                        self.bomb = None;
                    }
                    Some("end") => self.ends.push(t),
                    _ => {}
                }
                self.now = self.now.max(t);
            }
            Some("P") => {
                let Some(id) = id_of(f.next()) else { return };
                let name: String = f.next().unwrap_or("").chars().take(32).collect();
                let bot = f.next().is_some_and(|s| s.trim() == "1");
                self.names.insert(id, (name, bot));
            }
            Some("E") => {
                let (Some(t), Some(id)) = (num(f.next()), id_of(f.next())) else { return };
                match f.next().map(str::trim) {
                    Some("planted") => self.bomb = self.spots.get(&id).map(|s| (t, [s.x, s.y])),
                    Some("defused") => self.bomb = None,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Bytes read from the file: whole lines are read, a part line waits for the rest
    pub fn bytes(&mut self, b: &[u8]) {
        let mut start = 0;
        for (i, &c) in b.iter().enumerate() {
            if c != b'\n' {
                continue;
            }
            let piece = &b[start..i];
            start = i + 1;
            if self.rest.len() + piece.len() > MAX_LINE {
                self.rest.clear();
                continue;
            }
            let line = if self.rest.is_empty() {
                piece.iter().map(|&c| c as char).collect::<String>()
            } else {
                let mut all = std::mem::take(&mut self.rest);
                all.extend_from_slice(piece);
                all.iter().map(|&c| c as char).collect::<String>()
            };
            self.line(line.trim_end_matches('\r'));
        }
        let left = &b[start..];
        if self.rest.len() + left.len() > MAX_LINE {
            self.rest.clear();
        } else {
            self.rest.extend_from_slice(left);
        }
    }

    /// Reads what was added to the file since the last time (all of it, a STEP at a time)
    pub fn read_more(&mut self) -> std::io::Result<()> {
        let mut f = std::fs::File::open(&self.path)?;
        let md = f.metadata()?;
        let len = md.len();
        if len < self.offset {
            // (not the same file any more: start over)
            *self = Tail::new(&self.path.clone());
        }
        self.mtime = md.modified().ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        f.seek(SeekFrom::Start(self.offset))?;
        let mut buf = Vec::new();
        while self.offset < len {
            buf.clear();
            let n = (&mut f).take(STEP.min(len - self.offset)).read_to_end(&mut buf)?;
            if n == 0 {
                break;
            }
            self.offset += n as u64;
            self.bytes(&buf);
        }
        Ok(())
    }

    /// Whether a player is alive now: sampled lately (gm_simrec writes the living only)
    pub fn alive(&self, id: u8) -> bool {
        self.spots.get(&id).is_some_and(|s| self.now - s.t <= GONE)
    }

    /// The start of the round being played, if one is (a start after the last end)
    pub fn round_on(&self) -> Option<f32> {
        let s = *self.starts.last()?;
        (self.ends.last().map_or(true, |e| *e < s)).then_some(s)
    }
}

// ---- kills and deaths -------------------------------------------------------------------

/// Each player's kills and deaths now (by in-game name): career_live.json's numbers up to the last
/// round it counted, and the kills of the round being played from the recording.
///
/// Which of the recording's round ends is the json's last round: gm_simrec also has the rounds
/// before the match went live (warm-up, knife), so the two counts differ by a fixed number. It's
/// worked out while a round is on (`off`, kept per match), once the recording was written at
/// least 2 s after the json (gm_simrec flushes once a second: by then it has every round the json
/// counted). Right at a round's end the recording may not have the end yet: then nothing is added
/// (the json has it all).
pub fn kd(tail: &Tail, live: &Value, off: &mut Option<i64>) -> HashMap<String, (u32, u32)> {
    let mut out: HashMap<String, (u32, u32)> = HashMap::new();
    if live["phase"].as_str() != Some("live") {
        return out;
    }
    for team in live["teams"].as_array().into_iter().flatten() {
        for p in team["players"].as_array().into_iter().flatten() {
            let Some(name) = p["name"].as_str() else { continue };
            let n = |k: &str| p[k].as_u64().unwrap_or(0).min(10_000) as u32;
            out.insert(name.to_string(), (n("k"), n("d")));
        }
    }
    let rounds = live["rounds"].as_i64().unwrap_or(0);
    let on = tail.round_on();
    let written = live["ts"].as_u64().unwrap_or(u64::MAX);
    if off.is_none() && on.is_some() && tail.mtime >= written.saturating_add(2) {
        *off = Some(tail.ends.len() as i64 - rounds);
    }
    let (Some(o), Some(start)) = (*off, on) else { return out };
    // the json's last round's end, in the recording (none yet: the first live round)
    let k = rounds + o;
    let base = if k >= 1 { tail.ends.get(k as usize - 1).copied() } else { Some(f32::MIN) };
    let Some(base) = base else { return out };
    if start <= base {
        return out;
    }
    let name = |id: u8| tail.names.get(&id).map(|(n, _)| n.clone());
    for kr in tail.kills.iter().filter(|kr| kr.t >= start) {
        if let Some(v) = name(kr.victim) {
            out.entry(v).or_default().1 += 1;
        }
        // (a kill of an enemy counts; killing yourself or a teammate doesn't)
        let enemy = kr.killer != kr.victim && kr.killer != 0 && (kr.killer_team == 0 || kr.victim_team == 0 || kr.killer_team != kr.victim_team);
        if enemy {
            if let Some(k) = name(kr.killer) {
                out.entry(k).or_default().0 += 1;
            }
        }
    }
    out
}

// ---- who's who ----------------------------------------------------------------------------

/// The two clans of a match: their ids, names as the game has them, and their players (by the
/// name each has in the game)
#[derive(Debug, Clone, Default)]
pub struct Sides {
    pub clans: [String; 2],
    pub names: [String; 2],
    /// in-game name -> (clan 0 or 1, career player id or "you", the name the page shows)
    pub people: HashMap<String, (usize, String, String)>,
}

impl Sides {
    fn of(c: &Career, clans: [&str; 2], fives: [Vec<&Player>; 2]) -> Sides {
        let mut s = Sides { clans: [clans[0].into(), clans[1].into()], names: [c.clan_name(clans[0]), c.clan_name(clans[1])], people: HashMap::new() };
        for (i, five) in fives.iter().enumerate() {
            // the whole clan (a ringer or a sub can be in); tonight's five first
            let all: Vec<&Player> = five.iter().copied().chain(c.players.iter().filter(|p| p.clan == clans[i] && !five.iter().any(|f| f.id == p.id))).collect();
            for p in all {
                s.people.entry(super::clan::game_name(c, p)).or_insert((i, p.id.clone(), p.name.clone()));
                s.people.entry(night::safe_name(&p.name)).or_insert((i, p.id.clone(), p.name.clone()));
            }
        }
        s
    }

    /// A player in the game by name: his clan, id and shown name
    fn who(&self, name: &str) -> Option<&(usize, String, String)> {
        self.people.get(name)
    }
}

/// Your night's clans: yours and theirs, tonight's fives
fn night_sides(c: &Career, n: &Night) -> Sides {
    let [home, away] = night::lineup(c, n);
    Sides::of(c, [&c.clan.id, &n.vs], [home, away])
}

/// A match between two clans on the hidden server (a league fixture): their fives
fn fixture_sides(c: &Career, a: &str, b: &str) -> Sides {
    Sides::of(c, [a, b], [season::five(c, a), season::five(c, b)])
}

/// The clans of a match from career_live.json's team names, when nothing else says (a cup's)
fn named_sides(c: &Career, live: &Value) -> Option<Sides> {
    let name = |i: usize| live["teams"][i]["name"].as_str().map(String::from);
    let (a, b) = (name(0)?, name(1)?);
    let find = |n: &str| std::iter::once(&c.clan).chain(c.others.iter()).find(|k| night::safe_name(&k.name) == n || k.name == n).map(|k| k.id.clone());
    let (a, b) = (find(&a)?, find(&b)?);
    Some(fixture_sides(c, &a, &b))
}

// ---- where a match's files are ------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Src {
    /// your own game: gm_simrec's folder, the recordings made since the night started, career_live.json
    Local { dir: PathBuf, since: u64, live: PathBuf },
    /// the hidden server: its gm_simrec folder, and the live json the app copies next to the result
    Hidden { dir: PathBuf, live: PathBuf },
}

/// What a feed reads, worked out from the career every RESOLVE
#[derive(Debug, Clone)]
struct Target {
    match_id: String,
    map: String,
    src: Src,
    sides: Option<Sides>,
    /// a match on the hidden server: the speed it plays at when nobody watches, and now
    speed: Option<(f32, f32)>,
    /// your night's try started (unix seconds): a recorder that never wrote is said after a while
    started: u64,
}

/// The newest recording in a folder (modified last; since `since` when given)
fn newest_csv(dir: &Path, since: u64) -> Option<PathBuf> {
    let since = SystemTime::UNIX_EPOCH + Duration::from_secs(since);
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("csv")))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .filter(|(t, _)| *t >= since)
        // (a map's first load can leave a short file: the one written last is the one going on)
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p)
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Ask {
    #[serde(default)]
    pub night: Option<String>,
    #[serde(rename = "match", default)]
    pub match_id: Option<String>,
    #[serde(default)]
    pub since: Option<u64>,
}

/// Why there's nothing to show (the page says it in words)
#[derive(Debug, Clone, Copy, PartialEq)]
enum Off {
    /// the night or match isn't on (over, not started)
    NotOn,
    /// your game has no recorder (gm_simrec couldn't be built), so no map
    NoRecorder,
    /// a remote or dedicated game: nothing of it is on this computer
    NotHere,
}

impl Off {
    fn key(self) -> &'static str {
        match self {
            Off::NotOn => "noton",
            Off::NoRecorder => "norecorder",
            Off::NotHere => "nothere",
        }
    }
}

fn target(st: &Shared, c: &Career, ask: &Ask) -> Result<Target, Off> {
    if let Some(nid) = &ask.night {
        let n = c.night(nid).ok_or(Off::NotOn)?;
        let mid = night::match_id(c, n);
        let sides = Some(night_sides(c, n));
        return match n.state.as_str() {
            "playing" => {
                let g = st.game().filter(|g| g.name == c.game).ok_or(Off::NotHere)?;
                if g.remote.is_some() || g.dedicated {
                    return Err(Off::NotHere);
                }
                Ok(Target { match_id: mid, map: n.map.clone(), src: Src::Local { dir: g.dir.join("addons/amxmodx/data/simrec"), since: n.started.saturating_sub(5), live: g.data.join(night::LIVE_FILE) }, sides, speed: None, started: n.started })
            }
            "simulating" => {
                let l = crate::tools::health::career_live().filter(|l| l.match_id == mid).ok_or(Off::NotOn)?;
                Ok(Target { match_id: mid.clone(), map: n.map.clone(), src: Src::Hidden { dir: l.simrec, live: sim_dir(c, &mid).join(night::LIVE_FILE) }, sides, speed: Some((l.speed, l.now)), started: n.started })
            }
            _ => Err(Off::NotOn),
        };
    }
    let mid = ask.match_id.as_deref().ok_or(Off::NotOn)?;
    let l = crate::tools::health::career_live().filter(|l| l.match_id == mid).ok_or(Off::NotOn)?;
    // (a league fixture: its clans; else the clans career_live.json names, once it's there)
    // (a league fixture, a regional cup's or the World Cyber Gathering's game: regions.rs)
    let fixture = c.league.as_ref().and_then(|s| s.running.as_ref().filter(|r| r.1 == mid)).and_then(|r| super::regions::fixture(c, r.0));
    let sides = fixture.as_ref().map(|f| fixture_sides(c, &f.a, &f.b));
    let map = fixture.as_ref().map(|f| f.map.clone()).unwrap_or_default();
    Ok(Target { match_id: mid.to_string(), map, src: Src::Hidden { dir: l.simrec, live: sim_dir(c, mid).join(night::LIVE_FILE) }, sides, speed: Some((l.speed, l.now)), started: 0 })
}

// ---- the feeds ------------------------------------------------------------------------------

struct Feed {
    key: String,
    target: Option<Result<Target, Off>>,
    resolved: Instant,
    tail: Option<Tail>,
    off: Option<i64>,
    used: Instant,
}

static FEEDS: Mutex<Vec<Feed>> = Mutex::new(Vec::new());

fn feed_key(id: &str, ask: &Ask) -> String {
    match (&ask.night, &ask.match_id) {
        (Some(n), _) => format!("{id}/n/{n}"),
        (_, Some(m)) => format!("{id}/m/{m}"),
        _ => format!("{id}/-"),
    }
}

/// The page's answer: the score, everyone on the map, the kills since `since`
pub fn answer(st: &Shared, id: &str, ask: &Ask) -> Result<Value, String> {
    let key = feed_key(id, ask);
    let mut feeds = FEEDS.lock().unwrap_or_else(|e| e.into_inner());
    feeds.retain(|f| f.used.elapsed() < IDLE);
    let i = match feeds.iter().position(|f| f.key == key) {
        Some(i) => i,
        None => {
            if feeds.len() >= 6 {
                feeds.sort_by_key(|f| std::cmp::Reverse(f.used));
                feeds.truncate(5);
            }
            // (no target yet: worked out at once whatever `resolved` says; an Instant set back by RESOLVE would
            // panic in a Windows computer's first seconds, where Instants start)
            feeds.push(Feed { key: key.clone(), target: None, resolved: Instant::now(), tail: None, off: None, used: Instant::now() });
            feeds.len() - 1
        }
    };
    let f = &mut feeds[i];
    f.used = Instant::now();
    // the career, the night and the files only every RESOLVE (not each poll): loading a career is
    // the costly part
    if f.target.is_none() || f.resolved.elapsed() >= RESOLVE {
        let c = load(id)?;
        let t = target(st, &c, ask);
        let t = match t {
            Ok(mut t) => {
                if t.sides.is_none() {
                    t.sides = read_live(&t.src, &t.match_id).and_then(|v| named_sides(&c, &v));
                }
                Ok(t)
            }
            Err(e) => Err(e),
        };
        // (another match now: start over)
        if f.target.as_ref().and_then(|x| x.as_ref().ok()).map(|x| &x.match_id) != t.as_ref().ok().map(|x| &x.match_id) {
            f.tail = None;
            f.off = None;
        }
        f.target = Some(t);
        f.resolved = Instant::now();
    }
    let t = match f.target.clone() {
        Some(Ok(t)) => t,
        Some(Err(off)) => return Ok(json!({"ok": true, "on": false, "why": off.key()})),
        None => return Ok(json!({"ok": true, "on": false, "why": Off::NotOn.key()})),
    };
    // the speed now (it changes between resolves when someone picks another)
    let speed = t.speed.map(|(own, _)| crate::tools::health::career_live().filter(|l| l.match_id == t.match_id).map_or((own, own), |l| (l.speed, l.now)));
    let (dir, since) = match &t.src {
        Src::Local { dir, since, .. } => (dir, *since),
        Src::Hidden { dir, .. } => (dir, 0),
    };
    let live = read_live(&t.src, &t.match_id);
    // the recording going on now (a new one when the map loads again)
    let file = newest_csv(dir, since);
    match (&file, &f.tail) {
        (Some(p), Some(tl)) if tl.path == *p => {}
        (Some(p), _) => {
            f.tail = Some(Tail::new(p));
            f.off = None;
        }
        (None, _) => f.tail = None,
    }
    if let Some(tl) = f.tail.as_mut() {
        if let Err(e) = tl.read_more() {
            crate::diagnostics::log_error("career: the live match recording", &e.to_string());
        }
    }
    let picture = picture_state(st, &t.map, live.as_ref());
    let mut v = feed_json(f.tail.as_ref(), live.as_ref(), t.sides.as_ref(), &mut f.off, ask.since.unwrap_or(0));
    v["match"] = json!(t.match_id);
    v["picture"] = picture;
    v["speed"] = speed.map_or(Value::Null, |(own, now)| json!({"own": own, "now": now}));
    // (your game started a while ago and the recorder never wrote: it isn't in the game)
    if f.tail.is_none() && matches!(t.src, Src::Local { .. }) && super::now().saturating_sub(t.started) > 120 && live.is_some() {
        v["why"] = json!(Off::NoRecorder.key());
    }
    Ok(v)
}

fn read_live(src: &Src, match_id: &str) -> Option<Value> {
    let p = match src {
        Src::Local { live, .. } | Src::Hidden { live, .. } => live,
    };
    // (it's small: written whole after every round)
    let text = crate::sys::read_latin1(p).ok()?;
    night::parse_live(&text, match_id)
}

/// The feed's JSON from what's been read (tested on its own)
pub fn feed_json(tail: Option<&Tail>, live: Option<&Value>, sides: Option<&Sides>, off: &mut Option<i64>, since: u64) -> Value {
    let none = Value::Null;
    let lv = live.unwrap_or(&none);
    let kd_now = match (tail, live) {
        (Some(t), Some(l)) => kd(t, l, off),
        (None, Some(l)) => kd(&Tail::default(), l, &mut None),
        _ => HashMap::new(),
    };
    let phase = lv["phase"].as_str().unwrap_or("");
    // which side each clan is on now: from its players on the map (most of them), else what the json says
    let mut side_votes = [[0u32; 3]; 2];
    if let (Some(tl), Some(s)) = (tail, sides) {
        for (id, (name, _)) in &tl.names {
            if let (Some((clan, _, _)), Some(sp)) = (s.who(name), tl.spots.get(id)) {
                if sp.team == 1 || sp.team == 2 {
                    side_votes[*clan][sp.team as usize] += 1;
                }
            }
        }
    }
    let json_side = match lv["side"].as_str() {
        Some("T") => Some([1u8, 2u8]),
        Some("CT") => Some([2u8, 1u8]),
        _ => None,
    };
    let side_of = |clan: usize| -> u8 {
        let v = side_votes[clan];
        if v[1] + v[2] > 0 {
            if v[1] >= v[2] {
                1
            } else {
                2
            }
        } else if let Some(j) = json_side {
            j[clan]
        } else {
            0
        }
    };
    let sides_now = [side_of(0), side_of(1)];
    // each player in the recording: his clan (by name; else by the side he's on), where he is
    let mut players: Vec<Value> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    if let Some(tl) = tail {
        let mut ids: Vec<&u8> = tl.names.keys().collect();
        ids.sort();
        for id in ids {
            let (name, bot) = &tl.names[id];
            let sp = tl.spots.get(id);
            let team = sp.map_or(0, |s| s.team);
            let found = sides.and_then(|s| s.who(name)).cloned();
            let clan = match &found {
                Some((c, _, _)) => Some(*c),
                None if team == 1 || team == 2 => sides_now.iter().position(|s| *s == team),
                None => None,
            };
            // (spectators and people with no side yet aren't drawn)
            let Some(clan) = clan else { continue };
            if team != 1 && team != 2 && sp.is_none() {
                continue;
            }
            let (pid, shown) = match found {
                Some((_, pid, shown)) => (pid, shown),
                None if !bot => ("you".to_string(), name.clone()),
                None => (String::new(), name.clone()),
            };
            let (k, d) = kd_now.get(name).copied().map_or((Value::Null, Value::Null), |(k, d)| (json!(k), json!(d)));
            let alive = tl.alive(*id);
            seen.push(name.clone());
            players.push(json!({
                "n": id, "id": pid, "name": shown, "clan": clan, "bot": bot, "side": match team { 1 => "T", 2 => "CT", _ => "" },
                "alive": alive, "hp": sp.map_or(0, |s| if alive { s.hp.clamp(0, 999) } else { 0 }),
                "x": sp.map(|s| s.x.round()), "y": sp.map(|s| s.y.round()), "z": sp.map(|s| s.z.round()), "yaw": sp.map(|s| s.yaw.round()),
                "k": k, "d": d, "t": sp.map(|s| s.t), "gameName": name,
            }));
        }
    }
    // the json's players the recording doesn't have yet (or no recording): their numbers
    for (ci, team) in lv["teams"].as_array().into_iter().flatten().enumerate().take(2) {
        for p in team["players"].as_array().into_iter().flatten() {
            let Some(name) = p["name"].as_str() else { continue };
            if seen.iter().any(|s| s == name) {
                continue;
            }
            let found = sides.and_then(|s| s.who(name)).cloned();
            let (clan, pid, shown) = found.unwrap_or((ci, if p["bot"].as_u64() == Some(0) && ci == 0 { "you".into() } else { String::new() }, name.to_string()));
            let (k, d) = kd_now.get(name).copied().map_or((Value::Null, Value::Null), |(k, d)| (json!(k), json!(d)));
            players.push(json!({"n": null, "id": pid, "name": shown, "clan": clan, "bot": p["bot"].as_u64() != Some(0), "side": "", "alive": false, "hp": 0, "x": null, "y": null, "z": null, "yaw": null, "k": k, "d": d, "t": null, "gameName": name}));
        }
    }
    let players = one_each(players);
    // the kill feed: the last few after `since`
    let shown = |id: u8| -> (String, String, Value) {
        let Some(tl) = tail else { return (String::new(), String::new(), Value::Null) };
        let Some((name, bot)) = tl.names.get(&id) else { return (String::new(), String::new(), Value::Null) };
        match sides.and_then(|s| s.who(name)) {
            Some((c, pid, shown)) => (pid.clone(), shown.clone(), json!(c)),
            None => (if *bot { String::new() } else { "you".into() }, name.clone(), Value::Null),
        }
    };
    let kills: Vec<Value> = tail
        .map(|tl| {
            let after: Vec<&KillRow> = tl.kills.iter().filter(|k| k.n > since).collect();
            after[after.len().saturating_sub(FEED_KILLS)..]
                .iter()
                .map(|k| {
                    let (bid, bname, bclan) = if k.killer == 0 || k.killer == k.victim { (String::new(), String::new(), Value::Null) } else { shown(k.killer) };
                    let (vid, vname, vclan) = shown(k.victim);
                    let side = |t: u8| match t {
                        1 => "T",
                        2 => "CT",
                        _ => "",
                    };
                    json!({"n": k.n, "t": k.t, "by": bname, "byId": bid, "byClan": bclan, "bySide": side(k.killer_team), "of": vname, "ofId": vid, "ofClan": vclan, "ofSide": side(k.victim_team), "hs": k.hs, "weapon": k.weapon, "at": k.at, "round": tl.round_on().is_some_and(|s| k.t >= s)})
                })
                .collect()
        })
        .unwrap_or_default();
    let score = match (lv["score"][0].as_u64(), lv["score"][1].as_u64()) {
        (Some(a), Some(b)) => json!([a, b]),
        _ => Value::Null,
    };
    // the dead this round, where they fell (the page marks the spot)
    let fallen: Vec<Value> = tail.and_then(|tl| tl.round_on().map(|s| (tl, s))).map(|(tl, s)| tl.kills.iter().filter(|k| k.t >= s).map(|k| json!({"at": k.at, "side": match k.victim_team { 1 => "T", 2 => "CT", _ => "" }})).collect()).unwrap_or_default();
    json!({
        "ok": true,
        "on": tail.is_some() || live.is_some(),
        "map": lv["map"].as_str(),
        "phase": phase,
        "round": lv["round"].as_u64().map(|r| r + 1),
        "maxrounds": lv["maxrounds"].as_u64(),
        "half": lv["half"].as_u64(),
        "score": score,
        "sides": [match sides_now[0] { 1 => "T", 2 => "CT", _ => "" }, match sides_now[1] { 1 => "T", 2 => "CT", _ => "" }],
        "clans": sides.map(|s| json!(s.clans)).unwrap_or(Value::Null),
        "players": players,
        "kills": kills,
        "last": tail.and_then(|t| t.kills.last()).map_or(0, |k| k.n),
        "fallen": fallen,
        "bomb": tail.and_then(|t| t.bomb).map(|(_, at)| json!(at)),
        "recording": tail.is_some(),
        "t": tail.map(|t| t.now),
    })
}

/// One entry per person: a reconnect (the game then names him "(1)Tester") or a slot used again
/// leaves two. The one sampled last stays, with the kills and deaths of each in-game name he had.
fn one_each(players: Vec<Value>) -> Vec<Value> {
    let mut out: Vec<(Value, Vec<String>)> = Vec::new();
    for p in players {
        let pid = p["id"].as_str().unwrap_or("").to_string();
        let name = p["gameName"].as_str().unwrap_or("").to_string();
        let same = |q: &Value| !pid.is_empty() && q["id"] == pid.as_str() && q["clan"] == p["clan"];
        match out.iter_mut().find(|(q, _)| same(q)) {
            None => out.push((p, vec![name])),
            Some((q, names)) => {
                let add = !names.contains(&name);
                let sum = |k: &str| match (q[k].as_u64(), p[k].as_u64()) {
                    (None, None) => Value::Null,
                    (a, b) if add => json!(a.unwrap_or(0) + b.unwrap_or(0)),
                    (a, b) => json!(a.max(b).unwrap_or(0)),
                };
                let (k, d) = (sum("k"), sum("d"));
                if p["t"].as_f64().unwrap_or(f64::MIN) > q["t"].as_f64().unwrap_or(f64::MIN) {
                    *q = p;
                }
                q["k"] = k;
                q["d"] = d;
                names.push(name);
            }
        }
    }
    out.into_iter()
        .map(|(mut p, _)| {
            if let Some(o) = p.as_object_mut() {
                o.remove("t");
                o.remove("gameName");
            }
            p
        })
        .collect()
}

// ---- the map's picture ------------------------------------------------------------------------

/// Maps being drawn now, and ones that couldn't be (with when: tried again after a while)
static MAKING: Mutex<Vec<(String, Option<Instant>)>> = Mutex::new(Vec::new());

/// The picture's look (overview.rs live_picture): part of its file name
// (n2: bomb sites lettered as people call them, not by entity order: dust2 had A on B)
const PICTURE_LOOK: &str = "n2";

fn pictures_dir() -> PathBuf {
    crate::localdata::dir("career/live-maps")
}

/// The picture's file names for this version of the map (its .bsp's size and time, and its nav's)
fn picture_files(m: &crate::tools::mapinfo::MapFile) -> Option<(PathBuf, PathBuf)> {
    let stamp = |p: &Path| std::fs::metadata(p).ok().map(|md| (md.len(), md.modified().ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())));
    let (size, time) = stamp(&m.bsp)?;
    let nav = m.sibling("nav").as_deref().and_then(stamp).map_or(0, |(s, t)| s ^ t);
    if !crate::maps::safe_arg(&m.name) {
        return None;
    }
    // (PICTURE_LOOK: a new look of the picture draws it again)
    let base = format!("{}-{PICTURE_LOOK}-{size}-{time}-{nav}", m.name.to_ascii_lowercase());
    let d = pictures_dir();
    Some((d.join(format!("{base}.png")), d.join(format!("{base}.json"))))
}

/// The map's picture: ready (with its framing), being drawn, or none (no map here); asking starts
/// the drawing when it isn't there
fn picture_state(st: &Shared, map: &str, live: Option<&Value>) -> Value {
    let map = if map.is_empty() { live.and_then(|v| v["map"].as_str()).unwrap_or("") } else { map };
    if map.is_empty() || !crate::maps::safe_arg(map) {
        return json!({"state": "none"});
    }
    let Some(g) = st.game() else { return json!({"state": "none"}) };
    let Some(m) = crate::tools::mapinfo::locate(&g, map) else { return json!({"state": "none", "map": map}) };
    let Some((png, js)) = picture_files(&m) else { return json!({"state": "none", "map": map}) };
    if let (true, Some(frame)) = (png.is_file(), std::fs::read(&js).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok())) {
        return json!({"state": "ready", "map": map, "frame": frame});
    }
    start_picture(m, png, js);
    json!({"state": "making", "map": map})
}

/// Draws a map's picture on a thread of its own at the lowest priority (the game may be running),
/// once at a time per map; kept on disk (a few dozen maps at most)
fn start_picture(m: crate::tools::mapinfo::MapFile, png: PathBuf, js: PathBuf) {
    {
        let mut making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
        making.retain(|(_, failed)| failed.map_or(true, |t| t.elapsed() < Duration::from_secs(300)));
        if making.iter().any(|(k, _)| *k == m.name) {
            return;
        }
        making.push((m.name.clone(), None));
    }
    std::thread::spawn(move || {
        lowest_priority();
        let r = crate::tools::overview::live_picture(&m).and_then(|(bytes, f)| {
            std::fs::create_dir_all(pictures_dir()).map_err(|e| e.to_string())?;
            crate::sys::write_atomic(&png, &bytes).map_err(|e| e.to_string())?;
            let frame = json!({"zoom": f.zoom, "origin": f.origin, "rotated": f.rotated});
            crate::sys::write_atomic(&js, frame.to_string().as_bytes()).map_err(|e| e.to_string())
        });
        let mut making = MAKING.lock().unwrap_or_else(|e| e.into_inner());
        match r {
            Ok(()) => {
                making.retain(|(k, _)| *k != m.name);
                tidy_pictures(&pictures_dir(), 40);
            }
            Err(e) => {
                crate::diagnostics::log_error("career: the live map's picture", &e);
                if let Some(x) = making.iter_mut().find(|(k, _)| *k == m.name) {
                    x.1 = Some(Instant::now());
                }
            }
        }
    });
}

/// The oldest pictures go past `keep` (each is ~0.3 MB)
fn tidy_pictures(dir: &Path, keep: usize) {
    let mut all: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "png")).filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    all.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, p) in all.into_iter().skip(keep) {
        let _ = std::fs::remove_file(&p);
        let _ = std::fs::remove_file(p.with_extension("json"));
    }
}

/// This thread at the lowest priority: drawing a map never takes time from the game
fn lowest_priority() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST};
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST);
    }
    #[cfg(target_os = "linux")]
    unsafe {
        // (on Linux a thread's own nice value: setpriority with its thread id)
        libc::setpriority(libc::PRIO_PROCESS, libc::gettid() as libc::id_t, 19);
    }
    #[cfg(target_os = "macos")]
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_BACKGROUND, 0);
    }
}

// ---- routes -----------------------------------------------------------------------------------

async fn api_live(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Query(ask): Query<Ask>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if !save::valid_id(&id) {
        return err(crate::i18n::Msg::new("career.notFound", "That career isn't on this computer.").en());
    }
    blocking(move || match answer(&st, &id, &ask) {
        Ok(v) => ok(v),
        Err(e) => err(e),
    })
    .await
}

async fn api_map(State(st): State<Shared>, UrlPath((id, map)): UrlPath<(String, String)>, headers: HeaderMap) -> Response {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response();
    }
    let none = || (StatusCode::NOT_FOUND, Json(json!({"error": "That map isn't on this computer."}))).into_response();
    if !save::valid_id(&id) || !crate::maps::safe_arg(&map) {
        return none();
    }
    // (not drawn yet: drawing starts, and the page asks again; the Match night page asks before the game starts)
    let bytes = blocking(move || {
        let g = st.game()?;
        let m = crate::tools::mapinfo::locate(&g, &map)?;
        let (png, js) = picture_files(&m)?;
        match crate::goldsrc::read_capped(&png, "picture", 16 << 20) {
            Ok(b) if js.is_file() => Some(Ok(b)),
            _ => {
                start_picture(m, png, js);
                Some(Err(()))
            }
        }
    })
    .await;
    match bytes {
        Some(Ok(b)) => ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "private, max-age=3600")], b).into_response(),
        Some(Err(())) => (StatusCode::ACCEPTED, Json(json!({"state": "making"}))).into_response(),
        None => none(),
    }
}

#[derive(Deserialize)]
struct WatchReq {
    #[serde(default)]
    night: Option<String>,
    #[serde(rename = "match", default)]
    match_id: Option<String>,
    speed: f32,
}

/// Watching a match on the hidden server at a speed (said again every few seconds by the page)
async fn api_watch(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<WatchReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let mid = match (&req.night, &req.match_id) {
            (Some(n), _) => {
                let c = match load(&id) {
                    Ok(c) => c,
                    Err(e) => return err(e),
                };
                match c.night(n) {
                    Some(n) => night::match_id(&c, n),
                    None => return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en()),
                }
            }
            (_, Some(m)) if save::valid_id(&id) => m.clone(),
            _ => return err(crate::i18n::Msg::new("career.liveNotOn", "That match isn't being played on the hidden server now.").en()),
        };
        if !crate::tools::health::career_watch(&mid, req.speed) {
            return err(crate::i18n::Msg::new("career.liveNotOn", "That match isn't being played on the hidden server now.").en());
        }
        let l = crate::tools::health::career_live();
        ok(json!({"ok": true, "speed": req.speed.clamp(1.0, l.as_ref().map_or(1.0, |l| l.speed.max(1.0))), "own": l.map(|l| l.speed)}))
    })
    .await
}

#[derive(Deserialize)]
struct KeepReq {
    #[serde(default)]
    night: Option<String>,
    #[serde(default)]
    fixture: Option<usize>,
    keep: bool,
}

/// "Replay later": a match's recording is kept past the career's "keep the last N" (or not any more)
async fn api_keep(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<KeepReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let done = match (&req.night, req.fixture) {
            (Some(n), _) => c.night_mut(n).map(|n| {
                if req.keep {
                    n.extra.insert(super::recordings::KEEP_MARK.into(), json!(true));
                } else {
                    n.extra.remove(super::recordings::KEEP_MARK);
                }
            }),
            // (a league fixture, a regional cup's or the World Cyber Gathering's game: its queue entry, regions.rs)
            // (its recording's name kept at the career's level too, so it outlives the season: U-015;
            // one still being played gets its name when it's in, recordings::note_kept)
            (_, Some(i)) => super::regions::fixture(&c, i).map(|f| {
                super::regions::edit(&mut c, i, |f| f.keep = req.keep);
                if let Some(name) = f.recording {
                    super::recordings::keep_other(&mut c, &name, req.keep);
                }
            }),
            _ => None,
        };
        if done.is_none() {
            return err(crate::i18n::Msg::new("career.noSuchMatch", "That match isn't in the career.").en());
        }
        save::journal(&save::dir(&c.id), json!({"at": super::now(), "what": "keep_recording", "night": req.night, "fixture": req.fixture, "keep": req.keep}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(json!({"ok": true, "keep": req.keep})),
            Err(e) => err(e),
        }
    })
    .await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/career/:id/live", get(api_live))
        .route("/api/career/:id/live/map/:map", get(api_map))
        .route("/api/career/:id/live/watch", post(api_watch))
        .route("/api/career/:id/live/keep", post(api_keep))
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
