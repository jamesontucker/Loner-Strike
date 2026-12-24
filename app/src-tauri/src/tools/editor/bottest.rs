//! The map editor's "Try it with bots": one action that compiles the open map (fast), teaches
//! bots its layout when it changed, plays a few quick bot rounds on a hidden server and draws
//! what happened on the map in the editor's views: where players died (by team), where fights
//! happened, the routes they used (traffic, by team) and where bots got stuck, with the rounds
//! played and how often each side won.
//!
//! Nothing new runs the bots: it's the Compile panel's compile into the game (tools/compile.rs),
//! the Teach bots job (navs.rs), and the map simulator's hidden server and recorder
//! (tools/health.rs, quick rounds), whose report and recording this reads. The run shows in the
//! map simulator's reports and in Replay like any other.
//!
//! The result is kept with the map (by its project's uid, else its map name) in
//! `<app dir>/editor/insights/`, with a fingerprint of the map it was made from: once the map is
//! edited the page shows it as out of date until the next run.
//!
//!   GET  /api/tools/editor/insights/bots          the run (steps, progress), the kept result
//!                                                  for the open map and whether it's out of date
//!   POST /api/tools/editor/insights/bots/start    {minutes, bots, mode}  (asks an agent's person)
//!   POST /api/tools/editor/insights/bots/cancel

use super::{blocking, forbidden, Ed, NO_DOC};
use crate::editor::doc::MapDocument;
use crate::server::Shared;
use crate::tools::health::Report;
use crate::tools::replay::Recording;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const MINUTES: (u32, u32, u32) = (2, 4, 10);
pub const BOTS: (u32, u32, u32) = (4, 10, 20);
/// Bots' skill for the run (Hard): steady enough that the picture is the map's, not the bots'.
const SKILL: u8 = 2;
const KEEP: usize = 40;
/// Grid cells of the layers (units): traffic, fights; heights are told apart in steps of HEIGHT.
const TRAFFIC_CELL: f32 = 64.0;
const FIGHT_CELL: f32 = 128.0;
const HEIGHT: f32 = 128.0;
const MAX_DEATHS: usize = 3000;
const MAX_CELLS: usize = 12_000;

/// One step as the page lists it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Step {
    id: &'static str,
    label: &'static str,
    /// waiting, running, done, skipped, failed, stopped
    state: &'static str,
    note: String,
    seconds: Option<u64>,
    #[serde(skip)]
    began: Option<Instant>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Run {
    map: String,
    key: String,
    minutes: u32,
    bots: u32,
    mode: String,
    /// "running", "done", "failed", "stopped"
    state: &'static str,
    detail: String,
    fraction: f64,
    steps: Vec<Step>,
    error: Option<String>,
    started: u64,
    #[serde(skip)]
    began: Option<Instant>,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);
static STOP: AtomicBool = AtomicBool::new(false);

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn update(f: impl FnOnce(&mut Run)) {
    if let Some(r) = RUN.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        f(r);
    }
}

fn running() -> bool {
    RUN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|r| r.state == "running")
}

/// Makes `new` the run, unless one is running: checked and stored under one hold of the lock, so
/// two starts at the same moment (a double click, the page and an agent) can't both pass the
/// check and the second overwrite the first while it keeps going (S-019). STOP is cleared before
/// the lock goes, so a Cancel for the new run is never lost.
fn claim(new: Run) -> Result<(), String> {
    let mut g = RUN.lock().unwrap_or_else(|e| e.into_inner());
    if g.as_ref().is_some_and(|r| r.state == "running") {
        return Err(ALREADY.into());
    }
    STOP.store(false, Ordering::SeqCst);
    *g = Some(new);
    Ok(())
}

const ALREADY: crate::i18n::Msg = crate::i18n::Msg::new("tools.botTest.already", "Bots are already trying the map. Wait for them, or stop them first.");

fn step(id: &str, state: &'static str, note: Option<String>) {
    update(|r| {
        if let Some(s) = r.steps.iter_mut().find(|s| s.id == id) {
            if state == "running" {
                s.began = Some(Instant::now());
            } else if let Some(b) = s.began {
                s.seconds = Some(b.elapsed().as_secs());
            }
            s.state = state;
            if let Some(n) = note {
                s.note = n;
            }
        }
    });
}

/// A game mode's id as a run takes it (letters, digits, _ and -, 32 at most).
pub fn mode_ok(m: &str) -> bool {
    (1..=32).contains(&m.len()) && m.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

/// Where results are kept, and a result's file for a map's key.
fn dir_of(ed: &Ed) -> PathBuf {
    ed.dir.join("insights")
}

/// The key a map's result is kept by: its project's uid, else its map name.
pub fn key_of(doc: &MapDocument, map: &str) -> String {
    match doc.editor.uid.as_deref().filter(|u| crate::editor::doc::valid_uid(u)) {
        Some(u) => format!("uid-{}", u.to_ascii_lowercase()),
        None => format!("map-{}", map.to_ascii_lowercase()),
    }
}

fn file_of(dir: &Path, key: &str) -> Option<PathBuf> {
    (key.len() <= 80 && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')).then(|| dir.join(format!("{key}.json")))
}

/// A fingerprint of everything in the map (brushes, their faces and textures, entities and their
/// keys): any edit changes it.
pub fn fingerprint(doc: &MapDocument) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    for (id, b) in &doc.brushes {
        h.update(id.0.to_le_bytes());
        h.update(b.entity.map(|e| e.0).unwrap_or(0).to_le_bytes());
        for f in &b.faces {
            for p in &f.points {
                for v in [p.x, p.y, p.z] {
                    h.update(v.to_le_bytes());
                }
            }
            h.update(f.texture.as_bytes());
            h.update([0]);
        }
    }
    for (id, e) in &doc.entities {
        h.update(id.0.to_le_bytes());
        for (k, v) in &e.keys {
            h.update(k.as_bytes());
            h.update([1]);
            h.update(v.as_bytes());
            h.update([2]);
        }
    }
    for (k, v) in &doc.world.keys {
        h.update(k.as_bytes());
        h.update(v.as_bytes());
    }
    h.finalize().iter().take(16).map(|b| format!("{b:02x}")).collect()
}

static PRINT: Mutex<Option<((u64, u64), String)>> = Mutex::new(None);

fn fingerprint_for(key: (u64, u64), doc: &MapDocument) -> String {
    if let Some((k, f)) = PRINT.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if *k == key {
            return f.clone();
        }
    }
    let f = fingerprint(doc);
    *PRINT.lock().unwrap_or_else(|e| e.into_inner()) = Some((key, f.clone()));
    f
}

// ---- the layers ------------------------------------------------------------------------------

fn in_play(rec: &Recording, t: f32) -> bool {
    // (between a round's start and its end; a recording without rounds is all play)
    if rec.rounds.is_empty() {
        return true;
    }
    rec.rounds.iter().any(|r| t >= r.start && r.end.map_or(true, |e| t <= e))
}

fn team_at(rec: &Recording, id: u8, t: f32) -> u8 {
    rec.sample_at(id, t).filter(|&i| (rec.cols.t[i] - t).abs() < 2.0).map(|i| rec.cols.team[i]).unwrap_or(0)
}

fn r0(v: f32) -> f32 {
    v.round()
}

/// Sparse cells: (cx, cy, height step) -> (sum of z, samples, by team [T, CT]).
type Cells = HashMap<(i32, i32, i32), (f32, u32, [f32; 2])>;

fn cell_add(cells: &mut Cells, size: f32, p: [f32; 3], team: u8, w: f32) {
    let k = ((p[0] / size).floor() as i32, (p[1] / size).floor() as i32, (p[2] / HEIGHT).floor() as i32);
    let e = cells.entry(k).or_insert((0.0, 0, [0.0; 2]));
    e.0 += p[2];
    e.1 += 1;
    if team == 1 || team == 2 {
        e.2[team as usize - 1] += w;
    }
}

/// [x, y, z, T, CT] per cell (x, y: the cell's middle; z: where they were), the busiest first.
fn cell_list(cells: Cells, size: f32, tenths: bool) -> Vec<[f32; 5]> {
    let mut v: Vec<[f32; 5]> = cells
        .into_iter()
        .filter(|(_, (_, n, s))| *n > 0 && s[0] + s[1] > 0.0)
        .map(|((cx, cy, _), (z, n, s))| {
            let r = |x: f32| if tenths { (x * 10.0).round() / 10.0 } else { x.round() };
            [(cx as f32 + 0.5) * size, (cy as f32 + 0.5) * size, r0(z / n as f32), r(s[0]), r(s[1])]
        })
        .collect();
    v.sort_by(|a, b| (b[3] + b[4]).total_cmp(&(a[3] + a[4])));
    v.truncate(MAX_CELLS);
    v
}

/// What the views draw, from the simulator's report and its recording.
pub fn layers(report: &Report, rec: Option<&Recording>) -> Value {
    let (mut t_wins, mut ct_wins, mut other) = (0, 0, 0);
    for r in &report.rounds {
        match r.winner {
            1 => t_wins += 1,
            2 => ct_wins += 1,
            _ => other += 1,
        }
    }
    let rounds = report.rounds.len();
    let avg = if rounds > 0 { report.rounds.iter().map(|r| r.seconds).sum::<f32>() / rounds as f32 } else { 0.0 };
    let mut deaths: Vec<Value> = Vec::new();
    let mut fights_list: Vec<Value> = Vec::new();
    let mut traffic: Cells = HashMap::new();
    let mut fights: Cells = HashMap::new();
    let mut stuck: Vec<Value> = Vec::new();
    if let Some(rec) = rec {
        let c = &rec.cols;
        let bots_only = rec.players.iter().any(|p| p.bot);
        for p in rec.players.iter().filter(|p| p.bot || !bots_only) {
            for i in p.start..p.start + p.count {
                if c.hp[i] == 0 || !in_play(rec, c.t[i]) || c.vx[i].hypot(c.vy[i]) < 30.0 {
                    continue;
                }
                cell_add(&mut traffic, TRAFFIC_CELL, [c.x[i], c.y[i], c.z[i]], c.team[i], 0.1);
            }
        }
        for k in &rec.kills {
            let Some(at) = k.at else { continue };
            let team = team_at(rec, k.victim, k.t);
            let cause = if k.cause == "enemy" && !k.team_kill { "enemy" } else if k.fall.is_some() { "fall" } else { "world" };
            if deaths.len() < MAX_DEATHS {
                deaths.push(json!({"at": [r0(at[0]), r0(at[1]), r0(at[2])], "team": team, "cause": cause}));
            }
            if cause == "enemy" {
                cell_add(&mut fights, FIGHT_CELL, at, team, 1.0);
                if let Some(i) = rec.sample_at(k.killer, k.t).filter(|&i| (c.t[i] - k.t).abs() < 1.0) {
                    let kp = [c.x[i], c.y[i], c.z[i]];
                    cell_add(&mut fights, FIGHT_CELL, kp, c.team[i], 1.0);
                    if fights_list.len() < MAX_DEATHS {
                        fights_list.push(json!({"from": [r0(kp[0]), r0(kp[1]), r0(kp[2])], "to": [r0(at[0]), r0(at[1]), r0(at[2])], "team": c.team[i]}));
                    }
                }
            }
        }
        for s in &rec.stuck {
            stuck.push(json!({"at": [r0(s.at[0]), r0(s.at[1]), r0(s.at[2])], "seconds": ((s.to - s.from) * 10.0).round() / 10.0, "team": team_at(rec, s.id, s.from)}));
        }
    }
    // the places worth a look, busiest first: where fights end, where bots got stuck or fell
    let mut hot: Vec<Value> = Vec::new();
    for f in report.fight_spots.iter().take(6) {
        use crate::i18n::Msg;
        let m = if f.place.is_empty() {
            Msg::plural("tools.botTest.diedHere", "{{count}} died here: Terrorists {{t}}, CTs {{ct}}", "{{count}} died here: Terrorists {{t}}, CTs {{ct}}")
        } else {
            Msg::plural("tools.botTest.diedHerePlace", "{{count}} died here ({{place}}): Terrorists {{t}}, CTs {{ct}}", "{{count}} died here ({{place}}): Terrorists {{t}}, CTs {{ct}}").arg("place", &f.place)
        };
        let text = m.count(f.deaths).arg("t", f.t_deaths).arg("ct", f.ct_deaths).en();
        hot.push(json!({"kind": "fight", "at": f.at, "text": text, "count": f.deaths}));
    }
    for s in report.stuck_spots.iter().take(5) {
        use crate::i18n::Msg;
        let m = if s.place.is_empty() {
            Msg::plural("tools.botTest.stuckHere", "Bots got stuck here: {{count}} time, {{seconds}} s in all", "Bots got stuck here: {{count}} times, {{seconds}} s in all")
        } else {
            Msg::plural("tools.botTest.stuckHerePlace", "Bots got stuck here ({{place}}): {{count}} time, {{seconds}} s in all", "Bots got stuck here ({{place}}): {{count}} times, {{seconds}} s in all").arg("place", &s.place)
        };
        let text = m.count(s.count).arg("seconds", format!("{:.0}", s.seconds)).en();
        hot.push(json!({"kind": "stuck", "at": s.at, "text": text, "count": s.count}));
    }
    for s in report.fall_spots.iter().take(4) {
        use crate::i18n::Msg;
        let m = if s.place.is_empty() {
            Msg::plural("tools.botTest.fellHere", "Bots fell to their death here: {{count}} time", "Bots fell to their death here: {{count}} times")
        } else {
            Msg::plural("tools.botTest.fellHerePlace", "Bots fell to their death here ({{place}}): {{count}} time", "Bots fell to their death here ({{place}}): {{count}} times").arg("place", &s.place)
        };
        hot.push(json!({"kind": "fall", "at": s.at, "text": m.count(s.count).en(), "count": s.count}));
    }
    json!({
        "rounds": rounds, "tWins": t_wins, "ctWins": ct_wins, "otherRounds": other, "roundSeconds": (avg * 10.0).round() / 10.0,
        "tKills": report.t_kills, "ctKills": report.ct_kills,
        "deaths": deaths, "fights": fights_list,
        "traffic": {"cell": TRAFFIC_CELL, "cells": cell_list(traffic, TRAFFIC_CELL, true)},
        "fightCells": {"cell": FIGHT_CELL, "cells": cell_list(fights, FIGHT_CELL, false)},
        "stuck": stuck, "hotspots": hot,
        "verdict": report.verdict, "findings": report.findings.iter().take(6).map(|f| json!({"level": f.level, "text": f.text})).collect::<Vec<_>>(),
        "seconds": report.seconds.round(), "botMinutes": report.bot_minutes, "bots": report.bots_seen, "coverage": report.coverage_pct,
        "modeName": report.mode_name, "mode": report.mode, "reportId": report.id, "recording": report.recording,
        "endedEarly": report.ended_early,
    })
}

// ---- the run -----------------------------------------------------------------------------------

#[derive(Deserialize, Default)]
struct BotTestReq {
    #[serde(default)]
    minutes: Option<u32>,
    #[serde(default)]
    bots: Option<u32>,
    #[serde(default)]
    mode: Option<String>,
}

/// What a run starts from (worked out before its thread).
struct Plan {
    map: String,
    key: String,
    fingerprint: String,
    minutes: u32,
    bots: u32,
    mode: Option<String>,
    /// the modes the map is made for (ls_modes), tried before the simulator's preset
    made_for: Vec<String>,
    dir: PathBuf,
}

fn stopped() -> bool {
    STOP.load(Ordering::SeqCst)
}

/// Waits for `done` to say Some, checking every half second; stops `stop` when asked, and gives
/// up at `limit`.
fn wait<T>(limit: Duration, stop: impl Fn(), mut done: impl FnMut() -> Option<T>) -> Result<T, String> {
    let began = Instant::now();
    let mut asked: Option<Instant> = None;
    loop {
        if let Some(v) = done() {
            return Ok(v);
        }
        if stopped() && asked.is_none() {
            stop();
            asked = Some(Instant::now());
        }
        // (stopped: a little time to wind down, then on)
        if asked.is_some_and(|a| a.elapsed() > Duration::from_secs(60)) {
            return Err("stopped".into());
        }
        if began.elapsed() > limit {
            stop();
            return Err(crate::i18n::Msg::new("tools.botTest.tookTooLongWas", "It took too long, so it was stopped.").en().into());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn compile_step(st: &Shared) -> Result<Value, String> {
    let r = crate::tools::compile::start_for_bots(st)?;
    if let Some(e) = r["error"].as_str() {
        return Err(e.to_string());
    }
    let job = r["job"].as_u64().unwrap_or(0);
    wait(
        Duration::from_secs(40 * 60),
        crate::tools::compile::stop_job,
        || {
            let (id, running, label, fraction, result, error, stopped) = crate::tools::compile::job_now()?;
            if id != job {
                return Some(Err(crate::i18n::Msg::new("tools.botTest.compilerWasStartedSomething", "The compiler was started by something else.").en()));
            }
            if running {
                update(|r| {
                    r.detail = label;
                    r.fraction = 0.02 + 0.18 * fraction;
                });
                return None;
            }
            Some(match (result, error) {
                _ if stopped => Err("stopped".into()),
                (_, Some(e)) => Err(e),
                (Some(v), None) => Ok(v),
                (None, None) => Err(crate::i18n::Msg::new("tools.botTest.compileDidntFinish", "The compile didn't finish.").en().into()),
            })
        },
    )?
}

fn teach_step(st: &Shared, map: &str) -> Result<(), String> {
    let client = crate::servers::client(st).ok_or_else(|| crate::i18n::Msg::new("tools.studio.settings.setGameComputerFirst", "Set up the game on this computer first.").en())?;
    crate::navs::start_learning(client, vec![map.to_string()], true)?;
    let mut seen = false;
    let mut idle = 0;
    let began = Instant::now();
    wait(Duration::from_secs(50 * 60), crate::navs::stop_learning, || {
        let j = crate::setup::current();
        if j.kind != crate::navs::JOB_KIND && j.state == "running" {
            return Some(Err(crate::i18n::Msg::new("tools.botTest.setupStartedSomethingElse", "Setup started something else while bots were learning the map.").en()));
        }
        match j.state.as_str() {
            "running" => {
                seen = true;
                // (its own "(3 min so far)": the step shows the time)
                if let Some(d) = j.steps.iter().find(|s| s.state == "running").map(|s| s.detail.clone()).filter(|d| !d.is_empty()) {
                    let d = d.split(" (").next().unwrap_or(&d).to_string();
                    update(|r| r.detail = d);
                }
                // (the job doesn't say how far a map's learning is: about 5 minutes for most maps)
                let guess = (began.elapsed().as_secs_f64() / 300.0).min(0.95);
                update(|r| r.fraction = 0.2 + 0.25 * j.progress.clamp(0.0, 1.0).max(guess));
                None
            }
            "done" if seen => Some(Ok(())),
            "error" if seen => {
                let said = crate::navs::learn_result().and_then(|v| v["message"].as_str().map(String::from));
                Some(Err(said.or(j.error.clone()).unwrap_or_else(|| crate::i18n::Msg::new("tools.botTest.stoppedNoReason", "the hidden server stopped without saying why.").en())))
            }
            _ => {
                idle += 1;
                (idle > 20).then(|| if seen { Ok(()) } else { Err(crate::i18n::Msg::new("tools.botTest.teachingBotsDidntStart", "Teaching bots didn't start.").en()) })
            }
        }
    })?
}

/// The mode a quick bot test plays (2.0, P8: the panel's mode picker sends one): the one asked for
/// when the simulator's server has it, else the first the map is made for that it has, else the
/// simulator's preset, else classic.
fn pick_mode(asked: Option<&str>, made_for: &[String], has: impl Fn(&str) -> bool, preset: Option<&str>) -> String {
    asked
        .filter(|m| has(m))
        .map(String::from)
        .or_else(|| made_for.iter().find(|m| has(m)).cloned())
        .or_else(|| preset.map(String::from))
        .unwrap_or_else(|| "classic".into())
}

fn sim_step(st: &Shared, p: &Plan) -> Result<String, String> {
    // the mode: asked for, else the first the map is made for that the server has, else its preset
    let o = crate::tools::health::options_for(st, &p.map)?;
    let has = |m: &str| o["modes"].as_array().is_some_and(|l| l.iter().any(|x| x["id"] == m));
    let mode = pick_mode(p.mode.as_deref(), &p.made_for, has, o["mode"].as_str());
    update(|r| r.mode = mode.clone());
    let v = crate::tools::health::start_quick(st, &p.map, &mode, p.bots, p.minutes, SKILL)?;
    let id = v["id"].as_str().unwrap_or_default().to_string();
    wait(Duration::from_secs(p.minutes as u64 * 60 + 25 * 60), crate::tools::health::stop_run, || {
        let v = crate::tools::health::run_now();
        let run = &v["run"];
        if run["id"].as_str() != Some(id.as_str()) {
            return Some(Err(crate::i18n::Msg::new("tools.botTest.mapSimulatorWasStarted", "The map simulator was started by something else.").en()));
        }
        if v["active"] == true {
            let d = run["detail"].as_str().unwrap_or("").to_string();
            let f = v["fraction"].as_f64().unwrap_or(0.0);
            update(|r| {
                if !d.is_empty() {
                    r.detail = d;
                }
                r.fraction = 0.45 + 0.5 * f.clamp(0.0, 1.0);
            });
            return None;
        }
        Some(match run["phase"].as_str() {
            Some("done") => run["report"].as_str().map(String::from).ok_or_else(|| crate::i18n::Msg::new("tools.botTest.simulationMadeNoReport", "The simulation made no report.").en()),
            Some("stopped") => Err(run["error"].as_str().map(String::from).unwrap_or_else(|| "stopped".into())),
            _ => Err(run["error"].as_str().map(String::from).unwrap_or_else(|| crate::i18n::Msg::new("tools.botTest.simDidntFinish", "The simulation didn't finish.").en())),
        })
    })?
}

fn save(dir: &Path, key: &str, v: &Value) -> Result<(), String> {
    let f = file_of(dir, key).ok_or_else(|| crate::i18n::Msg::new("tools.botTest.mapCantKeepResult", "That map can't keep a result.").en())?;
    std::fs::create_dir_all(dir).map_err(|e| crate::i18n::Msg::new("tools.botTest.couldntKeepResult", "Couldn't keep the result ({{reason}}).").arg("reason", &e).en())?;
    crate::sys::write_atomic(&f, serde_json::to_vec(v).unwrap_or_default().as_slice()).map_err(|e| crate::i18n::Msg::new("tools.botTest.couldntKeepResult", "Couldn't keep the result ({{reason}}).").arg("reason", &e).en())?;
    // the newest few maps' results stay
    let mut all: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    all.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, p) in all.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(p);
    }
    Ok(())
}

/// The whole run, on its own thread.
fn run(st: Shared, p: Plan) -> Result<(), String> {
    step("compile", "running", None);
    update(|r| r.detail = crate::i18n::Msg::new("tools.botTest.detail.compiling", "Compiling the map (fast)").en());
    let c = compile_step(&st).inspect_err(|e| step("compile", if e == "stopped" { "stopped" } else { "failed" }, Some(e.clone())))?;
    let map = c["map"].as_str().unwrap_or(&p.map).to_string();
    step("compile", "done", Some(crate::i18n::Msg::new("tools.botTest.inYourGame", "{{map}} is in your game").arg("map", &map).en()));
    if stopped() {
        return Err("stopped".into());
    }
    // bots' nav: taught unless they know this layout already
    match c["nav"]["state"].as_str() {
        Some("current") => step("teach", "skipped", Some(crate::i18n::Msg::new("tools.botTest.alreadyKnow", "Bots already know this version of the map.").en())),
        _ => {
            step("teach", "running", None);
            update(|r| r.detail = crate::i18n::Msg::new("tools.botTest.detail.teaching", "Teaching bots the map").en());
            teach_step(&st, &map).inspect_err(|e| step("teach", if e == "stopped" { "stopped" } else { "failed" }, Some(e.clone())))?;
            step("teach", "done", None);
        }
    }
    if stopped() {
        return Err("stopped".into());
    }
    step("play", "running", None);
    update(|r| {
        r.detail = crate::i18n::Msg::new("tools.botTest.detail.starting", "Starting the hidden server").en();
        r.fraction = 0.45;
    });
    let p = Plan { map: map.clone(), ..p };
    let id = sim_step(&st, &p).inspect_err(|e| step("play", if e == "stopped" { "stopped" } else { "failed" }, Some(e.clone())))?;
    step("play", "done", None);
    step("read", "running", None);
    update(|r| {
        r.detail = crate::i18n::Msg::new("tools.botTest.detail.drawing", "Drawing the results").en();
        r.fraction = 0.97;
    });
    let report = crate::tools::health::report_by_id(&id).ok_or_else(|| crate::i18n::Msg::new("tools.botTest.simulationsReportCouldntRead", "The simulation's report couldn't be read.").en())?;
    let rec = report.recording.as_deref().and_then(crate::tools::health::kept_recording);
    let mut v = layers(&report, rec.as_ref());
    v["map"] = json!(map);
    v["key"] = json!(p.key);
    v["fingerprint"] = json!(p.fingerprint);
    v["when"] = json!(now_secs());
    v["minutes"] = json!(p.minutes);
    v["botsAsked"] = json!(p.bots);
    save(&p.dir, &p.key, &v).inspect_err(|e| step("read", "failed", Some(e.clone())))?;
    step("read", "done", Some(crate::i18n::Msg::plural("tools.botTest.rounds", "{{count}} round", "{{count}} rounds").count(v["rounds"].as_u64().unwrap_or(0)).en()));
    Ok(())
}

fn start(st: &Shared, ed: &Ed, req: BotTestReq) -> Result<Value, String> {
    // (a quick answer before the checks; claim() below is what keeps two runs apart)
    if running() {
        return Err(ALREADY.into());
    }
    let (doc, name) = {
        let g = ed.lock();
        let s = g.as_ref().ok_or(NO_DOC)?;
        (s.doc.clone(), s.name.clone())
    };
    if doc.brushes.is_empty() {
        return Err(crate::i18n::Msg::new("tools.compile.mapHasNoBrushes", "The map has no brushes yet. Draw a room first.").en().into());
    }
    if let Some(why) = crate::tools::health::busy_now() {
        return Err(why);
    }
    // (the game before the compiler: it's what a player without it needs to hear first)
    if crate::servers::client(st).is_none() {
        return Err(crate::tools::compile::NO_GAME.into());
    }
    if !crate::tools::compile::is_installed(&crate::tools::compile::install_dir()) {
        return Err(crate::i18n::Msg::new("tools.botTest.tryingMapBotsCompiles", "Trying the map with bots compiles it first, and compiling needs SDHLT, a free GoldSrc map compiler. Download it in the Compile panel first.").en().into());
    }
    let has = |c: &str| doc.entities.values().any(|e| e.classname().eq_ignore_ascii_case(c));
    if !has("info_player_start") && !has("info_player_deathmatch") {
        return Err(crate::i18n::Msg::new("tools.botTest.addSpawnPointsFirst", "Add spawn points first: bots need somewhere to start (a Terrorist spawn, info_player_deathmatch, and a CT spawn, info_player_start).").en().into());
    }
    let map = crate::tools::compile::project_map_name(&doc, &name);
    let minutes = req.minutes.unwrap_or(MINUTES.1).clamp(MINUTES.0, MINUTES.2);
    let bots = req.bots.unwrap_or(BOTS.1).clamp(BOTS.0, BOTS.2);
    let mode = req.mode.map(|m| m.trim().to_string()).filter(|m| !m.is_empty());
    if mode.as_deref().is_some_and(|m| !mode_ok(m)) {
        return Err(crate::i18n::Msg::new("tools.botTest.isntGameModesId", "That isn't a game mode's id (letters, digits, _ and -, 32 at most).").en().into());
    }
    let key = key_of(&doc, &map);
    let plan = Plan { map: map.clone(), key: key.clone(), fingerprint: fingerprint(&doc), minutes, bots, mode: mode.clone(), made_for: super::kits::made_for(&doc).into_iter().map(|m| m.id).collect(), dir: dir_of(ed) };
    let steps = vec![
        Step { id: "compile", label: "Compile the map (fast)", state: "waiting", note: String::new(), seconds: None, began: None },
        Step { id: "teach", label: "Teach bots the map", state: "waiting", note: String::new(), seconds: None, began: None },
        Step { id: "play", label: "Bots play quick rounds on a hidden server", state: "waiting", note: String::new(), seconds: None, began: None },
        Step { id: "read", label: "Draw what happened on the map", state: "waiting", note: String::new(), seconds: None, began: None },
    ];
    claim(Run { map: map.clone(), key, minutes, bots, mode: mode.unwrap_or_default(), state: "running", detail: crate::i18n::Msg::new("studio.testrun.gettingReady", "Getting ready").en(), fraction: 0.01, steps, error: None, started: now_secs(), began: Some(Instant::now()) })?;
    let st = st.clone();
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(st, plan))).unwrap_or_else(|_| Err(crate::i18n::Msg::new("tools.botTest.lonerStrikeHitInternal", "Loner-Strike hit an internal error while bots tried the map. Try again, and copy the diagnostics from Settings if it keeps happening.").en().into()));
        update(|run| {
            match r {
                Ok(()) => {
                    run.state = "done";
                    run.detail = "Done".into();
                    run.fraction = 1.0;
                }
                Err(e) if e == "stopped" || STOP.load(Ordering::SeqCst) => {
                    run.state = "stopped";
                    run.detail = "Stopped".into();
                }
                Err(e) => {
                    run.state = "failed";
                    run.detail = String::new();
                    run.error = Some(e);
                }
            }
            for s in run.steps.iter_mut().filter(|s| s.state == "running") {
                s.state = if run.state == "stopped" { "stopped" } else { "failed" };
            }
        });
    });
    Ok(json!({"ok": true, "map": map, "minutes": minutes, "bots": bots}))
}

/// The run and the open map's kept result.
fn status(ed: &Ed) -> Result<Value, String> {
    let (key, doc, name) = {
        let g = ed.lock();
        let s = g.as_ref().ok_or(NO_DOC)?;
        ((s.id, s.doc.revision), s.doc.clone(), s.name.clone())
    };
    let map = crate::tools::compile::project_map_name(&doc, &name);
    let rkey = key_of(&doc, &map);
    let result: Option<Value> = file_of(&dir_of(ed), &rkey).and_then(|f| std::fs::read(f).ok()).and_then(|b| serde_json::from_slice(&b).ok());
    let stale = result.as_ref().map(|r| r["fingerprint"].as_str() != Some(fingerprint_for(key, &doc).as_str()));
    let mut run = RUN.lock().unwrap_or_else(|e| e.into_inner()).clone().map(|r| {
        let el = r.began.map_or(0, |b| b.elapsed().as_secs());
        let mut v = serde_json::to_value(&r).unwrap_or(Value::Null);
        v["elapsed"] = json!(el);
        v["mine"] = json!(r.key == rkey);
        v
    });
    if let Some(r) = run.as_mut() {
        if let Some(steps) = r["steps"].as_array_mut() {
            // (the running step's time so far)
            let began = RUN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|x| x.steps.iter().map(|s| s.began.map(|b| b.elapsed().as_secs())).collect::<Vec<_>>()).unwrap_or_default();
            for (s, b) in steps.iter_mut().zip(began) {
                if s["state"] == "running" {
                    s["seconds"] = json!(b);
                }
            }
        }
    }
    let mut v = json!({
        "map": map, "key": rkey, "result": result, "stale": stale, "run": run,
        "limits": {"minutes": [MINUTES.0, MINUTES.2], "bots": [BOTS.0, BOTS.2]}, "minutes": MINUTES.1, "bots": BOTS.1,
        "busy": if running() { None } else { crate::tools::health::busy_now() },
        "compiler": crate::tools::compile::is_installed(&crate::tools::compile::install_dir()),
    });
    // the messages' keys (the hot spots' text, the steps' notes, the findings): the result's
    // cells make this more than the panel's middleware reads (i18n.rs)
    crate::i18n::annotate(&mut v);
    Ok(v)
}

async fn api_status(Extension(ed): Extension<Ed>) -> Response {
    blocking(move || status(&ed)).await
}

async fn api_start(State(st): State<Shared>, Extension(ed): Extension<Ed>, h: HeaderMap, Json(b): Json<BotTestReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || start(&st, &ed, b)).await
}

async fn api_cancel(h: HeaderMap) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    blocking(move || {
        if !running() {
            return Err(crate::i18n::Msg::new("tools.botTest.botsArentTryingMap", "Bots aren't trying the map right now.").en().into());
        }
        STOP.store(true, Ordering::SeqCst);
        update(|r| r.detail = "Stopping".into());
        Ok(json!({"ok": true}))
    })
    .await
}

pub fn routes() -> Router<Shared> {
    let r = Router::new()
        .route("/api/tools/editor/insights/bots", get(api_status))
        .route("/api/tools/editor/insights/bots/start", post(api_start))
        .route("/api/tools/editor/insights/bots/cancel", post(api_cancel));
    // (test builds: the browser tests hand in a recording and a report instead of running bots)
    #[cfg(test)]
    let r = r.route("/api/tools/editor/insights/bots/fixture", post(api_fixture));
    r
}

/// Test builds only: a result made from a recording file (and a report around it), kept for the
/// open map as a run would keep it.
#[cfg(test)]
async fn api_fixture(Extension(ed): Extension<Ed>, Json(b): Json<Value>) -> Response {
    blocking(move || {
        let path = PathBuf::from(b["recording"].as_str().ok_or("recording")?);
        let rec = crate::tools::replay::parse_recording(std::io::BufReader::new(std::fs::File::open(&path).map_err(|e| e.to_string())?))?;
        let asked = crate::tools::health::Asked { map: "fixture".into(), mode: "classic".into(), bots: 10, minutes: 4, skill: None };
        let mut report = crate::tools::health::build_report(std::slice::from_ref(&rec), "", None, &asked);
        report.mode_name = "Classic".into();
        let (doc, name) = {
            let g = ed.lock();
            let s = g.as_ref().ok_or(NO_DOC)?;
            (s.doc.clone(), s.name.clone())
        };
        let map = crate::tools::compile::project_map_name(&doc, &name);
        let key = key_of(&doc, &map);
        let mut v = layers(&report, Some(&rec));
        v["map"] = json!(map);
        v["key"] = json!(key);
        v["fingerprint"] = json!(fingerprint(&doc));
        v["when"] = json!(now_secs());
        v["minutes"] = json!(4);
        v["botsAsked"] = json!(10);
        save(&dir_of(&ed), &key, &v)?;
        Ok(json!({"ok": true, "rounds": v["rounds"]}))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A recording: two bots on each side walking east and west along y 0, a round each side
    /// wins, a kill, a fall and one bot stuck against a wall.
    pub fn sample_recording() -> String {
        let mut s = String::from("P,1,T1,1\nP,2,T2,1\nP,3,CT1,1\nP,4,CT2,1\nR,0.0,start\n");
        for k in 0..300 {
            let t = k as f32 * 0.1;
            for (id, team, x0, dir) in [(1, 1, 0.0, 1.0), (2, 1, 0.0, 1.0), (3, 2, 2000.0, -1.0), (4, 2, 2000.0, -1.0)] {
                let (hp, x, vx) = if id == 3 && t > 20.0 { (0, 0.0, 0.0) } else if id == 4 { (100, 1500.0, -250.0) } else { (100, x0 + dir * 60.0 * t, dir * 60.0) };
                // the stuck one keeps pressing forward (keys 8) going nowhere
                s.push_str(&format!("S,{t:.1},{id},{team},{x},{},0,{vx},0,0,0,0,0,1,28,30,8,{hp},0,99999,99999\n", (id as f32) * 40.0));
            }
        }
        s.push_str("K,20.0,1,3,0,ak47\nR,30.0,end,1\nR,31.0,start\nR,40.0,end,2\n");
        s
    }

    fn a_run(map: &str) -> Run {
        Run { map: map.into(), key: String::new(), minutes: 1, bots: 2, mode: String::new(), state: "running", detail: String::new(), fraction: 0.0, steps: vec![], error: None, started: 0, began: None }
    }

    /// S-019: starts at the same moment make one run and refuse the rest (none overwrites the
    /// live run, which Cancel can then still stop); a run that has ended makes room for the next.
    #[test]
    fn only_one_bot_run_at_a_time() {
        *RUN.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let gate = std::sync::Arc::new(std::sync::Barrier::new(8));
        let won: Vec<bool> = (0..8)
            .map(|i| {
                let gate = gate.clone();
                std::thread::spawn(move || {
                    gate.wait();
                    claim(a_run(&format!("m{i}"))).is_ok()
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|t| t.join().unwrap())
            .collect();
        assert_eq!(won.iter().filter(|w| **w).count(), 1, "{won:?}");
        let live = RUN.lock().unwrap().as_ref().unwrap().map.clone();
        assert_eq!(live, format!("m{}", won.iter().position(|w| *w).unwrap()));
        // a Cancel for it, then a late start: refused, and the Cancel stands
        STOP.store(true, Ordering::SeqCst);
        assert_eq!(claim(a_run("late")), Err(ALREADY.to_string()));
        assert_eq!(RUN.lock().unwrap().as_ref().unwrap().map, live);
        assert!(STOP.load(Ordering::SeqCst));
        assert!(running());
        update(|r| r.state = "stopped");
        assert!(claim(a_run("next")).is_ok());
        assert!(!STOP.load(Ordering::SeqCst), "the new run starts un-cancelled");
        assert_eq!(RUN.lock().unwrap().as_ref().unwrap().map, "next");
        *RUN.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    #[test]
    fn layers_from_a_recording() {
        let rec = crate::tools::replay::parse_recording(std::io::BufReader::new(sample_recording().as_bytes())).unwrap();
        let asked = crate::tools::health::Asked { map: "x".into(), mode: "classic".into(), bots: 4, minutes: 1, skill: None };
        let report = crate::tools::health::build_report(std::slice::from_ref(&rec), "", None, &asked);
        let v = layers(&report, Some(&rec));
        assert_eq!(v["rounds"], 2, "{v}");
        assert_eq!((v["tWins"].as_u64(), v["ctWins"].as_u64()), (Some(1), Some(1)));
        let deaths = v["deaths"].as_array().unwrap();
        assert_eq!(deaths.len(), 1);
        assert_eq!(deaths[0]["team"], 2, "a CT died");
        assert_eq!(deaths[0]["cause"], "enemy");
        assert_eq!(v["fights"].as_array().unwrap().len(), 1);
        // traffic by team: Ts on the west half, the moving CT on the east
        let cells = v["traffic"]["cells"].as_array().unwrap();
        assert!(cells.iter().any(|c| c[3].as_f64().unwrap() > 0.0 && c[0].as_f64().unwrap() < 1000.0));
        assert!(cells.iter().any(|c| c[4].as_f64().unwrap() > 0.0 && c[0].as_f64().unwrap() > 1000.0));
        // the bot that went nowhere while moving is stuck
        assert!(!v["stuck"].as_array().unwrap().is_empty(), "{}", v["stuck"]);
    }

    /// The real thing on a real map, as the person's click does it: the map opened in the editor,
    /// compiled with SDHLT, bots taught, quick rounds on the hidden server, the result read back;
    /// and the Timings checked against a stopwatch: the bots' nav path (its length over the speed)
    /// and the bots' own first arrival in the recording.
    ///   LS_APP_DIR, LS_SERVERS_DIR  folders of their own
    ///   LS_INSIGHTS_GAME   a Half-Life copy with Loner-Strike (hl.exe and hlds.exe, cstrike)
    ///   LS_INSIGHTS_MAP    the .map (or .lsmap) to open, e.g. maps-src/ls_outpost/ls_outpost.map
    ///   LS_INSIGHTS_NAME   the name it's compiled as (default ls_outpost_bots)
    ///   LS_INSIGHTS_SDHLT  SDHLT's release zip (sdhlt-v1.3.1.zip), installed when it isn't yet
    ///   LS_INSIGHTS_OUT    where the result, the timings and the stopwatch numbers go
    ///   LS_INSIGHTS_MINUTES (4), LS_INSIGHTS_BOTS (10), LS_INSIGHTS_MODE (classic)
    ///   `cargo test bots_try_a_real_map -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn bots_try_a_real_map() {
        use std::sync::Arc;
        let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} is needed"));
        let num = |k: &str, d: u32| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let hl = PathBuf::from(env("LS_INSIGHTS_GAME"));
        let out = PathBuf::from(env("LS_INSIGHTS_OUT"));
        std::fs::create_dir_all(&out).unwrap();
        let install = crate::tools::compile::install_dir();
        if !crate::tools::compile::is_installed(&install) {
            crate::tools::compile::install_zip(Path::new(&env("LS_INSIGHTS_SDHLT")), &install).unwrap();
        }
        let st: Shared = Arc::new(crate::server::AppState {
            current: std::sync::RwLock::new(Some(Arc::new(crate::game::Game::new(&hl, "cstrike")))),
            hosts: std::sync::RwLock::new(vec!["127.0.0.1:1".into()]),
            lan_hosts: std::sync::RwLock::new(vec![]),
            token: std::sync::RwLock::new("testtoken0123456789".into()),
            app: std::sync::OnceLock::new(),
            phone: Mutex::new(crate::app_api::Phone::default()),
        });
        // the copy is this computer's game (a game folder outside Steam) and the hidden server's source
        let dir = hl.display().to_string();
        crate::app_api::edit_settings(|s| {
            if !s.game_folders.contains(&dir) {
                s.game_folders.push(dir.clone());
            }
        });
        assert!(crate::servers::client(&st).is_some(), "the copy is this computer's game");
        let kind = if cfg!(windows) { "windows" } else { "linux" };
        std::fs::write(crate::sys::app_dir().join("servers.json"), json!([{"id": "insrc", "name": "insights source", "game": "cstrike", "port": 27998, "dir": hl, "kind": kind, "ready": true}]).to_string()).unwrap();
        assert!(crate::tools::health::sources("cstrike").iter().any(|e| e.id == "insrc"));
        // the map in the editor, under a name of its own
        crate::tools::editor::open_project_path(&st, Path::new(&env("LS_INSIGHTS_MAP"))).unwrap();
        let name = std::env::var("LS_INSIGHTS_NAME").unwrap_or_else(|_| "ls_outpost_bots".into());
        let ed = super::super::global();
        let doc = {
            let mut g = ed.lock();
            let s = g.as_mut().unwrap();
            s.doc.editor.map_name = Some(name.clone());
            s.doc.clone()
        };
        // the timings (no compile): T to the CT spawns and mid
        let started = Instant::now();
        let graph = crate::editor::walk::WalkGraph::build(&doc).unwrap();
        let flood_ms = started.elapsed().as_millis();
        let ct_spawn = doc.entities.values().find(|e| e.classname() == "info_player_deathmatch").and_then(|e| e.origin()).map(|o| [o.x as f32, o.y as f32, o.z as f32 - 36.0]).unwrap();
        let tm = super::super::insights::timings(&doc, &name, graph.as_ref(), Some(ct_spawn));
        std::fs::write(out.join("timings.json"), serde_json::to_vec_pretty(&tm).unwrap()).unwrap();
        println!("TIMINGS flood {flood_ms} ms, {} places, grid {}", tm["places"], tm["grid"]);
        for r in tm["rows"].as_array().unwrap() {
            println!("  {}: T knife {} rifle {} | CT knife {} rifle {} | diff {} {}", r["label"], r["t"]["knife"], r["t"]["rifle"], r["ct"]["knife"], r["ct"]["rifle"], r["diff"], r["note"]);
        }
        // the run, as the button starts it
        let mode = std::env::var("LS_INSIGHTS_MODE").unwrap_or_else(|_| "classic".into());
        let v = start(&st, &ed, BotTestReq { minutes: Some(num("LS_INSIGHTS_MINUTES", 4)), bots: Some(num("LS_INSIGHTS_BOTS", 10)), mode: Some(mode) }).unwrap();
        println!("STARTED {v}");
        let began = Instant::now();
        let mut said = String::new();
        while running() {
            assert!(began.elapsed() < Duration::from_secs(120 * 60), "two hours: stopping");
            std::thread::sleep(Duration::from_secs(10));
            let r = RUN.lock().unwrap().clone().unwrap();
            let now = format!("{:.0}% {}", r.fraction * 100.0, r.detail);
            if now != said {
                println!("  [{:>4} s] {now}", began.elapsed().as_secs());
                said = now;
            }
        }
        let r = RUN.lock().unwrap().clone().unwrap();
        for s in &r.steps {
            println!("STEP {} {} {:?} {}", s.id, s.state, s.seconds, s.note);
        }
        assert_eq!(r.state, "done", "{:?}", r.error);
        let status = status(&ed).unwrap();
        let res = status["result"].clone();
        std::fs::write(out.join("result.json"), serde_json::to_vec_pretty(&res).unwrap()).unwrap();
        assert_eq!(status["stale"], false);
        println!(
            "RESULT {} rounds (T {} / CT {} / other {}), avg {} s; kills T {} CT {}; {} deaths, {} fights, {} traffic cells, {} stuck; {} hot spots; verdict {}",
            res["rounds"], res["tWins"], res["ctWins"], res["otherRounds"], res["roundSeconds"], res["tKills"], res["ctKills"],
            res["deaths"].as_array().map_or(0, Vec::len), res["fights"].as_array().map_or(0, Vec::len), res["traffic"]["cells"].as_array().map_or(0, Vec::len), res["stuck"].as_array().map_or(0, Vec::len), res["hotspots"].as_array().map_or(0, Vec::len), res["verdict"]
        );
        for h in res["hotspots"].as_array().into_iter().flatten() {
            println!("  HOT {} {} {}", h["kind"], h["at"], h["text"]);
        }
        assert!(res["rounds"].as_u64().unwrap() >= 1, "no round finished");
        assert!(!res["traffic"]["cells"].as_array().unwrap().is_empty());
        // the stopwatch: the nav the run taught, and the bots' own runs
        let nav_file = hl.join("cstrike").join("maps").join(format!("{name}.nav"));
        let nav = crate::goldsrc::nav::Nav::parse(&std::fs::read(&nav_file).unwrap()).unwrap();
        let rec = res["recording"].as_str().and_then(crate::tools::health::kept_recording);
        let mut lines = vec![];
        for row in tm["rows"].as_array().unwrap() {
            let goal = [row["at"][0].as_f64().unwrap() as f32, row["at"][1].as_f64().unwrap() as f32, row["at"][2].as_f64().unwrap() as f32];
            for (side, team, rifle) in [("t", 1u8, crate::editor::walk::AK47_SPEED), ("ct", 2, crate::editor::walk::M4A1_SPEED)] {
                let Some(knife) = row[side]["knife"].as_f64() else { continue };
                let sp = &row[side]["spawn"];
                let from = [sp[0].as_f64().unwrap() as f32, sp[1].as_f64().unwrap() as f32, sp[2].as_f64().unwrap() as f32];
                let nav_len = nav_path_length(&nav, from, goal);
                let bots = rec.as_ref().and_then(|rec| first_arrival(rec, team, goal));
                let line = format!(
                    "STOPWATCH {} {}: flood knife {knife} s / rifle {} s ({} u); nav path {} u = {} s knife, {} s rifle; fastest bot there {}",
                    row["label"], side, row[side]["rifle"], row[side]["length"],
                    nav_len.map_or("-".into(), |l| format!("{l:.0}")), nav_len.map_or("-".into(), |l| format!("{:.1}", l / 250.0)), nav_len.map_or("-".into(), |l| format!("{:.1}", l / rifle)),
                    bots.map_or("-".into(), |t| format!("{t:.1} s after the round began")),
                );
                println!("{line}");
                lines.push(line);
            }
        }
        std::fs::write(out.join("stopwatch.txt"), lines.join("\n")).unwrap();
    }

    /// The bots' own shortest way between two points over the nav (a straight line through each
    /// area's nearest point, as the bots walk it), in units.
    fn nav_path_length(nav: &crate::goldsrc::nav::Nav, from: [f32; 3], to: [f32; 3]) -> Option<f32> {
        let idx = nav.index_of();
        let (a, b) = (nav.area_at([from[0], from[1], from[2] + 20.0], 120.0)?, nav.area_at([to[0], to[1], to[2] + 20.0], 120.0)?);
        let n = nav.areas.len();
        let mut dist = vec![f32::INFINITY; n];
        let mut prev = vec![usize::MAX; n];
        dist[a] = 0.0;
        let mut heap = std::collections::BinaryHeap::new();
        heap.push((std::cmp::Reverse(0u32), a));
        while let Some((std::cmp::Reverse(d), u)) = heap.pop() {
            if d as f32 > dist[u] + 0.5 {
                continue;
            }
            if u == b {
                break;
            }
            let cu = nav.areas[u].center();
            for dir in &nav.areas[u].conns {
                for id in dir {
                    let Some(&v) = idx.get(id) else { continue };
                    let cv = nav.areas[v].center();
                    let nd = dist[u] + ((cu[0] - cv[0]).powi(2) + (cu[1] - cv[1]).powi(2) + (cu[2] - cv[2]).powi(2)).sqrt();
                    if nd < dist[v] {
                        dist[v] = nd;
                        prev[v] = u;
                        heap.push((std::cmp::Reverse(nd as u32), v));
                    }
                }
            }
        }
        if !dist[b].is_finite() {
            return None;
        }
        let mut chain = vec![b];
        while *chain.last().unwrap() != a {
            chain.push(prev[*chain.last().unwrap()]);
        }
        chain.reverse();
        let mut pos = from;
        let mut len = 0.0;
        for &i in &chain[1..] {
            let p = nav.areas[i].closest_point(pos);
            len += ((p[0] - pos[0]).powi(2) + (p[1] - pos[1]).powi(2) + (p[2] - pos[2]).powi(2)).sqrt();
            pos = p;
        }
        len += ((to[0] - pos[0]).powi(2) + (to[1] - pos[1]).powi(2)).sqrt();
        Some(len)
    }

    /// The soonest any bot of `team` got within 160 units of `at` after its round began (less the
    /// one second of freeze time), over every round; a bot that began the round near it (a team
    /// swap puts it at the other side's spawn) doesn't count.
    fn first_arrival(rec: &Recording, team: u8, at: [f32; 3]) -> Option<f32> {
        let c = &rec.cols;
        let mut best: Option<f32> = None;
        let near = |i: usize, r: f32| (c.x[i] - at[0]).hypot(c.y[i] - at[1]) < r && (c.z[i] - 36.0 - at[2]).abs() < 100.0;
        for r in &rec.rounds {
            let end = r.end.unwrap_or(f32::MAX);
            for p in rec.players.iter().filter(|p| p.bot) {
                let mut mine = (p.start..p.start + p.count).filter(|&i| c.t[i] >= r.start && c.t[i] <= end && c.team[i] == team && c.hp[i] > 0);
                let Some(first) = mine.next() else { continue };
                if near(first, 600.0) {
                    continue;
                }
                let hit = mine.find(|&i| near(i, 160.0));
                if let Some(i) = hit {
                    let t = c.t[i] - r.start - 1.0;
                    best = Some(best.map_or(t, |b| b.min(t)));
                }
            }
        }
        best
    }

    #[test]
    fn the_fingerprint_follows_every_edit_and_keys_are_safe() {
        let mut d = MapDocument::new();
        let a = fingerprint(&d);
        d.insert_brush(crate::editor::ops::make_box(crate::editor::math::v3(0.0, 0.0, 0.0), crate::editor::math::v3(64.0, 64.0, 64.0), "CRATE01"));
        let b = fingerprint(&d);
        assert_ne!(a, b);
        let mut e = crate::editor::doc::Entity::new("light");
        e.set("_light", "255 255 255 200");
        d.insert_entity(e);
        assert_ne!(b, fingerprint(&d));
        assert_eq!(key_of(&d, "de_Test"), "map-de_test");
        assert!(mode_ok("classic") && mode_ok("zp5") && mode_ok("last-stand_2"));
        // P8: the picker's mode wins when the server has it; else made-for, else the preset, else classic
        let has = |m: &str| ["classic", "csdm", "zombie"].contains(&m);
        let made = vec!["aim".to_string(), "csdm".to_string()];
        assert_eq!(pick_mode(Some("zombie"), &made, has, Some("classic")), "zombie");
        assert_eq!(pick_mode(Some("nope"), &made, has, Some("classic")), "csdm");
        assert_eq!(pick_mode(None, &[], has, Some("csdm")), "csdm");
        assert_eq!(pick_mode(None, &[], has, None), "classic");
        for bad in ["", "classic\" now. Allow", "a b", "x".repeat(33).as_str(), "deathrun;quit"] {
            assert!(!mode_ok(bad), "{bad}");
        }
        assert!(file_of(Path::new("/x"), "../evil").is_none());
        assert!(file_of(Path::new("/x"), "uid-abc").is_some());
    }
}
