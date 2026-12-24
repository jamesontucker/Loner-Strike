//! "Copy to a server": maps from this computer's game (cstrike/maps and czero/maps, with
//! whatever each needs: textures, sky, models, sprites, sounds, overview, bot nav) into a
//! dedicated server's folder here. A server on another machine gets them uploaded right
//! after, like any change to its copy. Nothing the server already has is replaced: a file
//! it has that differs from ours is kept and said so. Each copied map is recorded in the
//! server's own map record (.installed_maps.json), so Remove takes it off again.

use crate::gamebanana::MapStore;
use crate::panel_api::from_panel;
use crate::server::Shared;
use crate::servers::{self, Entry};
use crate::setup::{self, Progress};
use crate::sys;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get as route_get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// The setup job's kind while maps are copied
pub const JOB_KIND: &str = "mapcopy";
/// Half-Life's and CS 1.6's own texture files: every server has them (Condition Zero's
/// aren't here on purpose: a CS 1.6 server doesn't have those).
const STOCK_WADS: &[&str] = &[
    // valve
    "cached.wad", "decals.wad", "fonts.wad", "gfx.wad", "halflife.wad", "liquids.wad", "pldecal.wad", "spraypaint.wad", "tempdecal.wad", "xeno.wad",
    // cstrike
    "cs_747.wad", "cs_assault.wad", "cs_bdog.wad", "cs_cbble.wad", "cs_dust.wad", "cs_havana.wad", "cs_office.wad", "cstraining.wad", "cstrike.wad",
    "de_airstrip.wad", "de_aztec.wad", "de_piranesi.wad", "de_storm.wad", "de_vertigo.wad", "itsitaly.wad", "n0th1ng.wad", "prodigy.wad", "torntextures.wad",
];
const SKY_SIDES: [&str; 6] = ["up", "dn", "lf", "rt", "ft", "bk"];
/// GoldSrc's map format (Condition Zero's maps use it too, so most play on CS 1.6)
const BSP_VERSION: u32 = 30;
/// Maps in one request at most
const MAX_MAPS: usize = 3000;

// ---- finding files whatever their case ---------------------------------------------------

/// Finds files by a game path whatever the case of its folders and name (a map names
/// "Models/Props/Barrel.mdl", the file is models/props/barrel.mdl). Folder listings are
/// kept for the finder's life.
#[derive(Default)]
pub struct Finder {
    dirs: RefCell<HashMap<PathBuf, Option<HashMap<String, String>>>>,
}

impl Finder {
    /// The file as it's named on disk (so a copy keeps its real name).
    pub fn find(&self, base: &Path, rel: &str) -> Option<PathBuf> {
        let mut cur = base.to_path_buf();
        for part in rel.split('/').filter(|p| !p.is_empty()) {
            match self.entry(&cur, part) {
                Some(name) => cur.push(name),
                None => {
                    let exact = base.join(rel);
                    return exact.is_file().then_some(exact);
                }
            }
        }
        cur.is_file().then_some(cur)
    }

    fn entry(&self, dir: &Path, part: &str) -> Option<String> {
        let mut dirs = self.dirs.borrow_mut();
        let list = dirs.entry(dir.to_path_buf()).or_insert_with(|| {
            std::fs::read_dir(dir).ok().map(|rd| {
                rd.flatten()
                    .map(|e| {
                        let n = e.file_name().to_string_lossy().to_string();
                        (n.to_lowercase(), n)
                    })
                    .collect()
            })
        });
        list.as_ref()?.get(&part.to_lowercase()).cloned()
    }
}

// ---- what a map needs ------------------------------------------------------------------------

/// A game path a map may bring along: under the folders map content lives in (or a
/// texture file at the top), without .. or drive letters. Back slashes become slashes.
pub fn clean_rel(rel: &str) -> Option<String> {
    let r = rel.trim().trim_matches('"').replace('\\', "/");
    let r = r.trim_start_matches('/');
    let parts: Vec<&str> = r.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
    if parts.is_empty() || r.len() > 160 || parts.iter().any(|p| *p == ".." || p.contains(':')) {
        return None;
    }
    if !r.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.-/ ()+!#~".contains(&c)) {
        return None;
    }
    let first = parts[0].to_lowercase();
    let ok = if parts.len() == 1 {
        first.ends_with(".wad")
    } else {
        matches!(first.as_str(), "maps" | "models" | "sound" | "sprites" | "gfx" | "overviews" | "resource")
    };
    ok.then(|| parts.join("/"))
}

/// The game paths in a map's .res file (one per line, // comments).
pub fn res_files(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(r) = clean_rel(line) {
            if !out.contains(&r) {
                out.push(r);
            }
        }
    }
    out
}

/// What a map's entities name: its texture files (worldspawn "wad", just the file names),
/// its sky (gfx/env/<sky><side>.tga), and the models, sprites and sounds entities use.
pub fn entity_files(entities: &str) -> Vec<String> {
    use regex::Regex;
    use std::sync::OnceLock;
    static RES: OnceLock<(Regex, Regex, Regex)> = OnceLock::new();
    let (wad, sky, sound) = RES.get_or_init(|| {
        (
            Regex::new(r#"(?i)"wad"\s+"([^"]*)""#).unwrap(),
            Regex::new(r#"(?i)"skyname"\s+"([^"]*)""#).unwrap(),
            Regex::new(r#"(?i)"[*!#]?([A-Za-z0-9_./\\ -]{1,100}\.(?:wav|mp3))""#).unwrap(),
        )
    });
    let mut out: Vec<String> = Vec::new();
    let mut add = |r: Option<String>| {
        if let Some(r) = r {
            if !out.iter().any(|o| o.eq_ignore_ascii_case(&r)) {
                out.push(r);
            }
        }
    };
    let world = entities.split('}').next().unwrap_or("");
    if let Some(c) = wad.captures(world) {
        for w in c[1].split(';') {
            let name = w.replace('\\', "/").rsplit('/').next().unwrap_or("").trim().to_string();
            if name.to_lowercase().ends_with(".wad") {
                add(clean_rel(&name));
            }
        }
    }
    if let Some(c) = sky.captures(world) {
        let s = c[1].trim();
        if !s.is_empty() && s.len() <= 40 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b)) {
            for side in SKY_SIDES {
                add(clean_rel(&format!("gfx/env/{s}{side}.tga")));
            }
        }
    }
    for m in crate::navs::referenced_files(entities) {
        add(clean_rel(&m));
    }
    for c in sound.captures_iter(entities) {
        let p = c[1].replace('\\', "/");
        let p = if p.to_lowercase().starts_with("sound/") { p } else { format!("sound/{p}") };
        add(clean_rel(&p));
    }
    out
}

/// A texture file every server has (Half-Life's and CS 1.6's own).
/// The game's own WADs, by name (P5: a map's source ships none of their textures).
pub fn stock_wads() -> &'static [&'static str] {
    STOCK_WADS
}

pub fn stock_wad(rel: &str) -> bool {
    !rel.contains('/') && STOCK_WADS.contains(&rel.to_lowercase().as_str())
}

/// A map in this computer's game.
#[derive(Debug, Clone)]
pub struct LocalMap {
    /// as its .bsp is named
    pub name: String,
    pub bsp: PathBuf,
    /// "cstrike" or "czero": the game whose folders the .bsp is in
    pub game: String,
    /// only in czero/maps (going to a CS 1.6 server)
    pub cz_only: bool,
}

/// Where to look for a map, in the order the game does for `target_game`: its own folder,
/// then its _downloads folder, then the other game's (Condition Zero plays 1.6's maps; a
/// 1.6 server can be sent a Condition Zero one).
pub fn map_folders(target_game: &str) -> [&'static str; 4] {
    if target_game == "czero" {
        ["czero", "czero_downloads", "cstrike", "cstrike_downloads"]
    } else {
        ["cstrike", "cstrike_downloads", "czero", "czero_downloads"]
    }
}

/// The map in this computer's game for a server of `target_game`: its own game's version
/// first (a CS 1.6 server takes the cstrike one, Condition Zero the czero one), and a
/// game's own folder before what it downloaded.
pub fn find_local(f: &Finder, hl: &Path, map: &str, target_game: &str) -> Option<LocalMap> {
    for folder in map_folders(target_game) {
        if let Some(p) = f.find(&hl.join(folder), &format!("maps/{map}.bsp")) {
            let name = p.file_stem()?.to_string_lossy().to_string();
            let g = folder.trim_end_matches("_downloads");
            let cz_only = target_game == "cstrike" && g == "czero";
            return Some(LocalMap { name, bsp: p, game: g.into(), cz_only });
        }
    }
    None
}

fn bsp_version(p: &Path) -> Option<u32> {
    let mut b = [0u8; 4];
    std::fs::File::open(p).ok()?.read_exact(&mut b).ok()?;
    Some(u32::from_le_bytes(b))
}

/// The bots' nav for a map: next to its .bsp, else the other game's when it was learned on
/// this same map file (the size inside it matches).
fn find_nav(f: &Finder, hl: &Path, m: &LocalMap) -> Option<PathBuf> {
    let size = std::fs::metadata(&m.bsp).ok()?.len();
    let fit = |p: &Path, any_version: bool| {
        let mut b = Vec::with_capacity(12);
        std::fs::File::open(p).ok()?.take(12).read_to_end(&mut b).ok()?;
        let head = crate::navs::parse_head(&b)?;
        let big = crate::navs::learned_nav(p, std::fs::metadata(p).ok()?.len());
        (big && (any_version || head.bsp_size.is_some_and(|b| b as u64 == size))).then_some(())
    };
    let own = m.bsp.with_extension("nav");
    if let Some(p) = f.find(m.bsp.parent()?, &format!("{}.nav", m.name)).or_else(|| own.is_file().then_some(own)) {
        if fit(&p, true).is_some() {
            return Some(p);
        }
    }
    ["cstrike", "czero"]
        .iter()
        .filter(|g| **g != m.game)
        .filter_map(|g| f.find(&hl.join(g), &format!("maps/{}.nav", m.name)))
        .find(|p| fit(p, false).is_some())
}

/// Every file `m` needs that this computer has, as (game path, file): the map and its
/// own files in maps/, its overview, and what its .res file lists and its entities name.
/// Valve's texture files and files only in Half-Life's own folder (valve/, which every
/// server has) are left out. Also the game paths it names that aren't on this computer.
pub fn needed_files(f: &Finder, hl: &Path, m: &LocalMap) -> (Vec<(String, PathBuf)>, Vec<String>) {
    let mut have: Vec<(String, PathBuf)> = vec![(format!("maps/{}.bsp", m.name), m.bsp.clone())];
    let mut missing = Vec::new();
    let maps_dir = m.bsp.parent().map(Path::to_path_buf).unwrap_or_default();
    for ext in ["txt", "res"] {
        if let Some(p) = f.find(&maps_dir, &format!("{}.{ext}", m.name)) {
            have.push((format!("maps/{}.{ext}", m.name), p));
        }
    }
    if let Some(p) = find_nav(f, hl, m) {
        have.push((format!("maps/{}.nav", m.name), p));
    }
    // hand-placed map hints for the bot brain (tools/hints.rs: next to the .bsp, or in the
    // game's own maps folder for a map that isn't compiled there)
    let rel = format!("{}.lsh", m.name);
    if let Some(p) = f.find(&maps_dir, &rel).or_else(|| f.find(&hl.join(&m.game).join("maps"), &rel)) {
        have.push((format!("maps/{}.lsh", m.name), p));
    }
    // and the plans made for it (tools/tactics.rs): the game's own maps folder first, as there
    let rel = format!("{}.lsp", m.name);
    if let Some(p) = f.find(&hl.join(&m.game).join("maps"), &rel).or_else(|| f.find(&maps_dir, &rel)) {
        have.push((format!("maps/{}.lsp", m.name), p));
    }
    // the game's folder and what it downloaded (a downloaded map's files are there)
    let mut dirs: Vec<PathBuf> = vec![hl.join(&m.game), hl.join(format!("{}_downloads", m.game))];
    if m.game != "cstrike" {
        dirs.push(hl.join("cstrike"));
        dirs.push(hl.join("cstrike_downloads"));
    }
    let valve = hl.join("valve");
    for ext in ["bmp", "tga", "txt"] {
        let rel = format!("overviews/{}.{ext}", m.name);
        if let Some(p) = dirs.iter().find_map(|d| f.find(d, &rel)) {
            have.push((rel, p));
        }
    }
    let mut wanted: Vec<String> = Vec::new();
    if let Some(p) = f.find(&maps_dir, &format!("{}.res", m.name)) {
        wanted.extend(std::fs::read(&p).map(|b| res_files(&crate::rcon::latin1(&b))).unwrap_or_default());
    }
    if let Some(text) = crate::navs::entity_text(&m.bsp) {
        wanted.extend(entity_files(&text));
    }
    for rel in wanted {
        if stock_wad(&rel) || have.iter().any(|(h, _)| h.eq_ignore_ascii_case(&rel)) {
            continue;
        }
        match dirs.iter().find_map(|d| f.find(d, &rel)) {
            Some(p) => have.push((rel, p)),
            // Half-Life's own files: every server has them
            None if f.find(&valve, &rel).is_some() => {}
            None => {
                if !missing.contains(&rel) {
                    missing.push(rel)
                }
            }
        }
    }
    (have.into_iter().filter_map(|(rel, p)| as_a_download_would(hl, rel, p)).collect(), missing)
}

/// SEC-L1: the bot brain's files for a map (.lsh hints, .lsp plans) that came from a game server
/// (what the game downloaded: cstrike_downloads, czero_downloads) are that server's, not the
/// player's: they go with the map only as a GameBanana download's would (archive::plan): hints
/// only when they're hints (hints::installable), plans only when they're plans that can be shared
/// (tacticsmap::shareable), and then as shared_name (one the bots don't read until the person adds
/// it in Tactics). Anything else is left out.
fn as_a_download_would(hl: &Path, rel: String, p: PathBuf) -> Option<(String, PathBuf)> {
    let low = rel.to_ascii_lowercase();
    let downloaded = p.strip_prefix(hl).ok().and_then(|r| r.components().next()).is_some_and(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase().ends_with("_downloads"));
    if !downloaded {
        return Some((rel, p));
    }
    if low.ends_with(".lsh") {
        return crate::tools::hints::installable(&p).then_some((rel, p));
    }
    if low.ends_with(".lsp") {
        let ok = std::fs::metadata(&p).is_ok_and(|m| m.len() <= crate::tools::tactics::format::MAX_FILE as u64) && std::fs::read(&p).is_ok_and(|b| crate::tools::tacticsmap::shareable(&b).is_some());
        return ok.then(|| (crate::tools::tacticsmap::shared_name(&rel), p));
    }
    Some((rel, p))
}

// ---- what the server has, and the plan for one map --------------------------------------------

/// A server as seen from here.
pub struct Target {
    pub name: String,
    pub game: String,
    /// this computer's copy of its folder (hlds and the game folders inside)
    pub dir: PathBuf,
    /// a server on another machine: every file there (lower case, from its folder:
    /// "cstrike/maps/de_dust2.bsp"). None for one on this computer, or when not asked.
    pub machine: Option<HashSet<String>>,
}

impl Target {
    pub fn of(e: &Entry) -> Target {
        Target { name: e.name.clone(), game: e.game.clone(), dir: e.dir.clone(), machine: None }
    }

    /// The game folders the server reads, its own first.
    fn folders(&self) -> Vec<&str> {
        let mut v = vec![self.game.as_str()];
        if self.game != "cstrike" {
            v.push("cstrike");
        }
        v.push("valve");
        v
    }
}

/// What the server has of one file.
#[derive(Debug, PartialEq)]
pub enum There {
    /// nothing: it's copied
    Nothing,
    /// the same file in its folder here
    Same,
    /// a different file in its folder here: the server's is kept
    Different,
    /// one in a folder it falls back on (cstrike, valve) or on its machine: left as it is
    Own,
}

pub fn on_server(f: &Finder, t: &Target, rel: &str, src: &Path) -> There {
    for (i, g) in t.folders().into_iter().enumerate() {
        if let Some(p) = f.find(&t.dir.join(g), rel) {
            return match (i, crate::archive::same_file(src, &p)) {
                (_, true) => There::Same,
                (0, false) => There::Different,
                _ => There::Own,
            };
        }
    }
    if let Some(m) = &t.machine {
        if t.folders().iter().any(|g| m.contains(&format!("{g}/{rel}").to_lowercase())) {
            return There::Own;
        }
    }
    There::Nothing
}

/// What copying one map to one server comes to.
#[derive(Debug, Default)]
pub struct Plan {
    pub map: String,
    /// to copy: (game path, file here)
    pub copy: Vec<(String, PathBuf)>,
    /// the server has these already, the same
    pub same: Vec<String>,
    /// the server has its own, different version: kept
    pub kept: Vec<String>,
    /// the map's own files going in over older ones (`plan_with` replace)
    pub replaced: Vec<String>,
    /// named by the map but not on this computer
    pub missing: Vec<String>,
    /// a Condition Zero map going to a CS 1.6 server
    pub cz_only: bool,
    pub bytes: u64,
}

/// Why a map isn't copied.
#[derive(Debug, PartialEq)]
pub enum Skip {
    /// the server has this very map already
    There,
    Why(String),
}

pub fn plan(f: &Finder, hl: &Path, map: &str, t: &Target) -> Result<Plan, Skip> {
    plan_with(f, hl, map, t, false)
}

/// `replace`: the map is your own and was copied there by Loner-Strike before, so its own files
/// (maps/<map>.*: the .bsp, the bots' .nav, .lsv and .lsh hints, its .res and .txt) go in over the server's
/// older ones (Parity A: "Teach bots and send to my servers" after a compile). Nothing else is.
pub fn plan_with(f: &Finder, hl: &Path, map: &str, t: &Target, replace: bool) -> Result<Plan, Skip> {
    if crate::maps::broken(map) {
        return Err(Skip::Why(crate::i18n::Msg::new("mapcopy.why.crashes", "it crashes the game while it loads").en()));
    }
    let m = find_local(f, hl, map, &t.game).ok_or_else(|| Skip::Why(crate::i18n::Msg::new("mapcopy.why.gone", "it isn't in your game any more").en()))?;
    if bsp_version(&m.bsp) != Some(BSP_VERSION) {
        return Err(Skip::Why(crate::i18n::Msg::new("mapcopy.why.badBsp", "its map file isn't one Counter-Strike servers can load").en()));
    }
    let (files, missing) = needed_files(f, hl, &m);
    let mut p = Plan { map: m.name.clone(), missing, cz_only: m.cz_only, ..Plan::default() };
    let own = format!("maps/{}.", m.name).to_lowercase();
    for (i, (rel, src)) in files.into_iter().enumerate() {
        let mut there = on_server(f, t, &rel, &src);
        if replace && there == There::Different && rel.to_lowercase().starts_with(&own) {
            there = There::Nothing;
            p.replaced.push(rel.clone());
        }
        // the map file itself decides: the server's own version stays, and nothing of
        // ours goes with it (its nav and textures belong to our version)
        if i == 0 {
            match there {
                There::Different => return Err(Skip::Why(crate::i18n::Msg::new("mapcopy.why.different", "the server has a different map by that name").en())),
                There::Own => return Err(Skip::There),
                _ => {}
            }
        }
        match there {
            There::Nothing => {
                p.bytes += std::fs::metadata(&src).map(|x| x.len()).unwrap_or(0);
                p.copy.push((rel, src));
            }
            There::Same => p.same.push(rel),
            There::Different => p.kept.push(rel),
            There::Own => {}
        }
    }
    if p.copy.is_empty() {
        return Err(Skip::There);
    }
    Ok(p)
}

/// Copies a plan's files into the server's game folder here (each whole, never half a
/// file). On a failure what this map had copied so far is taken out again.
pub fn apply(p: &Plan, t: &Target) -> Result<(), String> {
    let base = t.dir.join(&t.game);
    let mut done: Vec<PathBuf> = Vec::new();
    for (rel, src) in &p.copy {
        let dest = base.join(rel);
        let r = (|| {
            if let Some(d) = dest.parent() {
                std::fs::create_dir_all(d)?;
            }
            // (an older copy of your own map's file going: the safety net keeps it first)
            if dest.is_file() {
                crate::safety::before("Maps", &crate::i18n::Msg::new("mapcopy.history.replace", "Replace {{file}} with your newer one").arg("file", rel).en(), &dest);
            }
            crate::content::replace_with(src, &dest)
        })();
        if let Err(e) = r {
            for d in done {
                let _ = std::fs::remove_file(d);
            }
            return Err(crate::i18n::Msg::new("mapcopy.why.notCopied", "{{file}} couldn't be copied ({{reason}})").arg("file", rel).arg("reason", &e).en());
        }
        done.push(dest);
    }
    Ok(())
}

// ---- the job ---------------------------------------------------------------------------------

static STOP: AtomicBool = AtomicBool::new(false);
/// How the last run went (for the toast at its end)
static RESULT: Mutex<Option<Value>> = Mutex::new(None);
/// The running copy is an automatic one that gave its slot up to a job the host started (STAB L2):
/// it stops between maps and goes back in the queue
static GAVE_WAY: AtomicBool = AtomicBool::new(false);
/// Automatic copies waiting for setup's one job slot (server id, mode: "" the main rotation), the
/// latest for a server only: a switch seen while the slot was taken (an install, an update, another
/// copy) is copied once the slot is free, never dropped (watch_modes tries them every 10 s)
static WAITING: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// What stops an automatic copy for a job the host starts (setup begin_as)
fn give_way() {
    GAVE_WAY.store(true, Ordering::SeqCst);
    STOP.store(true, Ordering::SeqCst);
}

/// An automatic copy for `id` (its rotation for `mode`) waits for the slot; it replaces one waiting
/// for that server (the mode it plays now is the one whose maps it needs)
fn wait_for_slot(id: &str, mode: &str) {
    let mut w = WAITING.lock().unwrap_or_else(|e| e.into_inner());
    w.retain(|(s, _)| s != id);
    w.push((id.to_string(), mode.to_string()));
}

/// The automatic copies waiting, taken out (they're asked for again if the slot is still taken)
fn take_waiting() -> Vec<(String, String)> {
    std::mem::take(&mut *WAITING.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The last run's counts, for diagnostics ("copied 3, already there 1, ...").
pub fn last_summary() -> Option<String> {
    let r = RESULT.lock().unwrap_or_else(|e| e.into_inner()).clone()?;
    let n = |k: &str| r[k].as_u64().or_else(|| r[k].as_array().map(|a| a.len() as u64)).unwrap_or(0);
    Some(format!(
        "copied {}, already there {}, skipped {}, failed {}, files kept {}, not uploaded {}{}",
        n("copied"), n("already"), n("skipped"), n("failed"), n("kept"), n("not_uploaded"),
        if r["stopped"].as_bool() == Some(true) { ", stopped" } else { "" }
    ))
}

/// What a run did, by map and server.
#[derive(Default, Debug)]
pub struct Outcome {
    /// (map, server)
    pub copied: Vec<(String, String)>,
    pub already: Vec<(String, String)>,
    /// (map, server, why)
    pub skipped: Vec<(String, String, String)>,
    pub failed: Vec<(String, String, String)>,
    /// (file, server)
    pub kept: Vec<(String, String)>,
    /// Condition Zero maps sent to a CS 1.6 server
    pub cz: Vec<String>,
    /// (map, file) not on this computer
    pub missing: Vec<(String, String)>,
    /// servers whose machine didn't take the upload yet
    pub not_uploaded: Vec<String>,
    pub stopped: bool,
}

fn uniq(v: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for x in v {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// What a run did, in a few sentences.
pub fn summary(o: &Outcome, servers: usize) -> String {
    summary_lines(o, servers).iter().map(|s| s.msg.en()).collect::<Vec<_>>().join(" ")
}

/// summary's sentences, each a whole message (by how many maps or servers), with the lists of
/// names as messages of their own, for the panel to show translated (navs::put_said)
pub(crate) fn summary_lines(o: &Outcome, servers: usize) -> Vec<crate::navs::Said> {
    use crate::i18n::Msg;
    use crate::navs::Said;
    let mut parts = Vec::new();
    if o.stopped {
        parts.push(Said::new(Msg::new("mapcopy.stopped", "Stopped.")));
    }
    let maps = |v: &[(String, String)]| uniq(v.iter().map(|(m, _)| m.clone()));
    let on = |v: &[(String, String)]| uniq(v.iter().map(|(_, s)| s.clone()));
    if !o.copied.is_empty() {
        let (m, s) = (maps(&o.copied), on(&o.copied));
        parts.push(if m.len() <= 3 {
            Said::new(Msg::plural("mapcopy.copiedNames", "Copied {{maps}} to {{servers}}.", "Copied {{maps}} to {{servers}}.").count(m.len())).names("maps", &m).names("servers", &s)
        } else {
            Said::new(Msg::plural("mapcopy.copiedCount", "Copied {{count}} map to {{servers}}.", "Copied {{count}} maps to {{servers}}.").count(m.len())).names("servers", &s)
        });
    } else if !o.stopped && o.skipped.is_empty() && o.failed.is_empty() {
        parts.push(Said::new(Msg::new("mapcopy.nothingToCopy", "Nothing to copy.")));
    }
    if !o.already.is_empty() {
        let n = o.already.len();
        let m = maps(&o.already);
        parts.push(if servers == 1 && m.len() <= 3 {
            Said::new(Msg::plural("mapcopy.alreadyNames", "{{maps}} was already there.", "{{maps}} were already there.").count(m.len())).names("maps", &m)
        } else if servers == 1 {
            Said::new(Msg::plural("mapcopy.alreadyMaps", "{{count}} map was already there.", "{{count}} maps were already there.").count(n))
        } else {
            Said::new(Msg::plural("mapcopy.alreadyCopies", "{{count}} copy was already there.", "{{count}} copies were already there.").count(n))
        });
    }
    for (m, s, why) in o.skipped.iter().take(3) {
        parts.push(Said::new(if servers > 1 {
            Msg::new("mapcopy.skippedOn", "Skipped {{map}} on {{server}}: {{text}}.").arg("map", m).arg("server", s).arg("text", why)
        } else {
            Msg::new("mapcopy.skipped", "Skipped {{map}}: {{text}}.").arg("map", m).arg("text", why)
        }));
    }
    if o.skipped.len() > 3 {
        parts.push(Said::new(Msg::plural("mapcopy.skippedMore", "Skipped {{count}} more.", "Skipped {{count}} more.").count(o.skipped.len() - 3)));
    }
    for (m, s, why) in o.failed.iter().take(3) {
        parts.push(Said::new(if servers > 1 {
            Msg::new("mapcopy.failedTo", "Couldn't copy {{map}} to {{server}}: {{text}}.").arg("map", m).arg("server", s).arg("text", why)
        } else {
            Msg::new("mapcopy.failed", "Couldn't copy {{map}}: {{text}}.").arg("map", m).arg("text", why)
        }));
    }
    if o.failed.len() > 3 {
        parts.push(Said::new(Msg::plural("mapcopy.failedMore", "{{count}} more couldn't be copied.", "{{count}} more couldn't be copied.").count(o.failed.len() - 3)));
    }
    if !o.kept.is_empty() {
        let files = uniq(o.kept.iter().map(|(f, _)| f.rsplit('/').next().unwrap_or(f).to_string()));
        parts.push(if files.len() <= 3 {
            Said::new(Msg::plural("mapcopy.keptNames", "Kept the server's version of {{files}} (it differs from yours).", "Kept the server's version of {{files}} (it differs from yours).").count(files.len())).names("files", &files)
        } else {
            Said::new(Msg::plural("mapcopy.keptCount", "Kept the server's version of {{count}} file (it differs from yours).", "Kept the server's version of {{count}} files (it differs from yours).").count(files.len()))
        });
    }
    if !o.cz.is_empty() {
        let cz = uniq(o.cz.iter().cloned());
        parts.push(
            Said::new(
                Msg::plural("mapcopy.czMaps", "{{maps}} is a map from Condition Zero. It usually works on CS 1.6, but check it loads on the server.", "{{maps}} are maps from Condition Zero. They usually work on CS 1.6, but check they load on the server.")
                    .count(cz.len()),
            )
            .names("maps", &cz),
        );
    }
    if !o.missing.is_empty() {
        let m = uniq(o.missing.iter().map(|(m, _)| m.clone()));
        parts.push(
            Said::new(
                Msg::plural("mapcopy.missingFiles", "{{maps}} names files your game doesn't have either, so players may see missing textures or hear nothing there.", "{{maps}} name files your game doesn't have either, so players may see missing textures or hear nothing there.")
                    .count(m.len()),
            )
            .names("maps", &m),
        );
    }
    if !o.not_uploaded.is_empty() {
        parts.push(Said::new(Msg::plural("mapcopy.notUploaded", "Couldn't reach {{servers}} to upload. The maps go up with the next sync.", "Couldn't reach {{servers}} to upload. The maps go up with the next sync.").count(o.not_uploaded.len())).names("servers", &o.not_uploaded));
    }
    parts
}

impl Outcome {
    fn to_json(&self, servers: usize) -> Value {
        let mut v = self.to_json_en(servers);
        crate::navs::put_said(&mut v, "lines", &summary_lines(self, servers));
        v
    }

    fn to_json_en(&self, servers: usize) -> Value {
        json!({
            "message": summary(self, servers),
            "copied": self.copied.len(), "already": self.already.len(),
            "skipped": self.skipped.iter().map(|(m, s, w)| json!({"map": m, "server": s, "why": w})).collect::<Vec<_>>(),
            "failed": self.failed.iter().map(|(m, s, w)| json!({"map": m, "server": s, "why": w})).collect::<Vec<_>>(),
            "kept": self.kept.len(), "not_uploaded": self.not_uploaded.len(), "stopped": self.stopped,
        })
    }
}

/// Every file on a server's machine (its folder there, lower case).
fn machine_files(r: &crate::remote::RemoteInfo, id: &str) -> Result<HashSet<String>, String> {
    crate::remote::list_files(r, &crate::remote::server_dir(id)).map(|s| s.into_iter().map(|f| f.replace('\\', "/").to_lowercase()).collect())
}

/// The server's map record (its Game's store when it has one, so its map list updates).
fn store_for(e: &Entry) -> Arc<MapStore> {
    match servers::game_for(&e.id, || None) {
        Some(g) => g.store.clone(),
        None => Arc::new(MapStore::new_server(&e.dir, &e.dir.join(&e.game), &sys::app_dir(), Arc::new(Mutex::new(None)))),
    }
}

/// The record a map goes under on a server: the GameBanana download it came with (so
/// its author and page carry over), else one of its own.
fn record_for(local: &Map<String, Value>, map: &str, fresh: &mut i64) -> (String, Value) {
    for (id, r) in local {
        let named = r["maps"].as_array().into_iter().flatten().any(|m| m.as_str().is_some_and(|m| m.eq_ignore_ascii_case(map)));
        if named && id.parse::<i64>().is_ok_and(|n| n > 0) {
            return (id.clone(), json!({"name": r["name"], "author": r["author"], "url": r["url"]}));
        }
    }
    *fresh -= 1;
    (fresh.to_string(), json!({"name": map, "author": "", "url": null}))
}

/// Whether the server's map record says this map was copied there from your game.
pub fn copied_before(rec: &Map<String, Value>, map: &str) -> bool {
    rec.values().any(|r| r["file"] == "copied from your game" && r["maps"].as_array().into_iter().flatten().any(|m| m.as_str().is_some_and(|m| m.eq_ignore_ascii_case(map))))
}

/// Copies one map to one server and records it. Where it went in `out`.
fn copy_one(f: &Finder, hl: &Path, map: &str, t: &Target, store: &MapStore, local: &Map<String, Value>, fresh: &mut i64, out: &mut Outcome, update: &[String]) -> bool {
    // (only a map this app copied there from your game before: never one the server got elsewhere)
    let replace = update.iter().any(|u| u.eq_ignore_ascii_case(map)) && copied_before(&store.records(), map);
    let p = match plan_with(f, hl, map, t, replace) {
        Ok(p) => p,
        Err(Skip::There) => {
            out.already.push((map.into(), t.name.clone()));
            return false;
        }
        Err(Skip::Why(w)) => {
            out.skipped.push((map.into(), t.name.clone(), w));
            return false;
        }
    };
    if let Err(e) = apply(&p, t) {
        out.failed.push((p.map.clone(), t.name.clone(), e));
        return false;
    }
    let (key, info) = record_for(local, &p.map, fresh);
    let files: Vec<String> = p.copy.iter().map(|(r, _)| r.clone()).collect();
    let shared: Vec<String> = p.same.iter().chain(p.kept.iter()).cloned().collect();
    if let Err(e) = store.record_copy(&key, &info, &p.map, &files, &shared) {
        // without a record it couldn't be removed the normal way: taken out again
        for (rel, _) in &p.copy {
            let _ = std::fs::remove_file(t.dir.join(&t.game).join(rel));
        }
        out.failed.push((p.map.clone(), t.name.clone(), crate::i18n::Msg::new("mapcopy.why.listNotSaved", "the server's map list couldn't be saved ({{reason}})").arg("reason", &e).en()));
        return false;
    }
    out.copied.push((p.map.clone(), t.name.clone()));
    // the custom creatures it uses go with it (its block in the server's creatures.ini)
    if let Some(m) = find_local(f, hl, &p.map, &t.game) {
        if let Some(local_game) = m.bsp.parent().and_then(Path::parent) {
            crate::tools::creaturesrv::after_map_copy(local_game, &t.game, &t.dir.join(&t.game), &p.map, &m.bsp);
        }
    }
    out.kept.extend(p.kept.iter().map(|k| (k.clone(), t.name.clone())));
    if p.cz_only {
        out.cz.push(p.map.clone());
    }
    out.missing.extend(p.missing.iter().map(|m| (p.map.clone(), m.clone())));
    true
}

/// Starts copying `maps` from the game at `hl` to the servers `ids`. Returns the job id.
pub fn start(hl: PathBuf, local: Map<String, Value>, maps: Vec<String>, ids: Vec<String>) -> Result<String, String> {
    start_with(hl, local, maps, ids, Vec::new())
}

/// `start`, with `update`: maps whose own files replace older copies this app put on the servers.
pub fn start_with(hl: PathBuf, local: Map<String, Value>, maps: Vec<String>, ids: Vec<String>, update: Vec<String>) -> Result<String, String> {
    start_titled(hl, local, maps, ids, update, None, None)
}

/// `start_with`, saying what the copy is for: `title` ("Copying 4 maps for Zombie Escape") is its
/// label while it runs, and the job goes with its one server (so that server's page shows it).
/// `auto`: an automatic copy (after_rotation_choice) for that mode, which gives its slot up to a
/// job the host starts and then waits for the slot again (wait_for_slot).
fn start_titled(hl: PathBuf, local: Map<String, Value>, maps: Vec<String>, ids: Vec<String>, update: Vec<String>, title: Option<String>, auto: Option<String>) -> Result<String, String> {
    let mut seen = HashSet::new();
    let maps: Vec<String> = maps.into_iter().filter(|m| servers::safe_map(m) && seen.insert(m.to_lowercase())).take(MAX_MAPS).collect();
    if maps.is_empty() {
        return Err(crate::i18n::Msg::new("mapcopy.pickTheMapsToCopy", "Pick the maps to copy.").en().into());
    }
    let list: Vec<Entry> = servers::load().into_iter().filter(|e| e.ready && ids.contains(&e.id)).collect();
    if list.is_empty() {
        return Err(crate::i18n::Msg::new("mapcopy.pickAServerThatsSet", "Pick a server that's set up.").en().into());
    }
    let n = maps.len();
    let steps: Vec<setup::Step> = list
        .iter()
        .enumerate()
        .map(|(i, e)| setup::server_step(&e.game, &format!("copy-{i}"), title.clone().unwrap_or_else(|| crate::i18n::Msg::new("mapcopy.step.copying", "Copying maps to {{server}}").arg("server", &e.name).en()), n as f64 + if e.remote.is_some() { (n as f64 / 4.0).max(2.0) } else { 0.0 }))
        .collect();
    // (with its one server, titled or not: only that server's pages show it, STAB UI-04)
    let server = (list.len() == 1).then(|| list[0].id.clone());
    start_copy(hl, local, maps, list, steps, update, title, server, auto)
}

/// The copy's job, for these servers (`list`, ready) and their steps
#[allow(clippy::too_many_arguments)]
fn start_copy(hl: PathBuf, local: Map<String, Value>, maps: Vec<String>, list: Vec<Entry>, steps: Vec<setup::Step>, update: Vec<String>, title: Option<String>, server: Option<String>, auto: Option<String>) -> Result<String, String> {
    let n = maps.len();
    let count = list.len();
    // (a Stop and the last result are this copy's only once it has the slot: one that couldn't
    // start never undoes a Stop pressed on the copy running, STAB L1)
    let started = || {
        STOP.store(false, Ordering::SeqCst);
        GAVE_WAY.store(false, Ordering::SeqCst);
        *RESULT.lock().unwrap_or_else(|e| e.into_inner()) = None;
    };
    let gives_way = auto.is_some().then_some(give_way as fn());
    let again = auto.zip(server.clone());
    setup::start_job_as(JOB_KIND, server.as_deref(), steps, gives_way, started, move |job| {
        let mut out = Outcome::default();
        let mut fresh = -(sys::now() * 1000.0) as i64;
        for (i, e) in list.iter().enumerate() {
            if STOP.load(Ordering::SeqCst) {
                out.stopped = true;
                break;
            }
            let id = format!("{}/copy-{i}", e.game);
            let weight = n as f64 + if e.remote.is_some() { (n as f64 / 4.0).max(2.0) } else { 0.0 };
            let _ = job.run(&id, || {
                let mut t = Target::of(e);
                if let Some(r) = &e.remote {
                    job.relabel(&id, crate::i18n::Msg::new("mapcopy.step.checking", "Checking what {{server}} has").arg("server", &e.name).en());
                    match machine_files(r, &e.id) {
                        Ok(files) => t.machine = Some(files),
                        Err(_) => {
                            for m in &maps {
                                out.failed.push((m.clone(), e.name.clone(), crate::i18n::Msg::new("mapcopy.why.unreachable", "couldn't reach {{server}}").arg("server", &e.name).en()));
                            }
                            return Ok(());
                        }
                    }
                }
                let store = store_for(e);
                let finder = Finder::default();
                let mut any = false;
                for (k, m) in maps.iter().enumerate() {
                    if STOP.load(Ordering::SeqCst) {
                        out.stopped = true;
                        break;
                    }
                    // (a titled copy keeps its title: "Copying 4 maps for Zombie Escape")
                    if title.is_none() {
                        job.relabel(&id, format!("Copying {m} to {} ({} of {n})", e.name, k + 1));
                    }
                    job.fraction(k as f64 / weight);
                    any |= copy_one(&finder, &hl, m, &t, &store, &local, &mut fresh, &mut out, &update);
                }
                if any {
                    servers::mark_changed(&e.id);
                    if e.remote.is_some() {
                        job.relabel(&id, crate::i18n::Msg::new("mapcopy.step.uploading", "Uploading maps to {{server}}").arg("server", &e.name).en());
                        job.fraction(n as f64 / weight);
                        let started = std::time::Instant::now();
                        let last = std::cell::Cell::new(None::<std::time::Instant>);
                        let report = |sent: u64, total: u64| {
                            // a few times a second is plenty
                            if last.get().is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(400)) && sent < total {
                                return;
                            }
                            last.set(Some(std::time::Instant::now()));
                            let (label, transfer) = upload_progress(sent, total, started.elapsed().as_secs_f64());
                            job.relabel(&id, format!("{label} to {}", e.name));
                            job.transfer(Some(transfer));
                            if total > 0 {
                                job.fraction((n as f64 + (weight - n as f64) * sent as f64 / total as f64) / weight);
                            }
                        };
                        let sent = servers::sync_with_progress(e, &report);
                        job.transfer(None);
                        if sent.is_err() {
                            out.not_uploaded.push(e.name.clone());
                        }
                    }
                }
                Ok::<(), String>(())
            });
            job.relabel(&id, crate::i18n::Msg::new("mapcopy.step.copied", "Copied maps to {{server}}").arg("server", &e.name).en());
            if out.stopped {
                break;
            }
        }
        // (an automatic copy stopped for the host's job: the rest when the slot is free again)
        if let Some((mode, id)) = &again {
            if out.stopped && GAVE_WAY.load(Ordering::SeqCst) {
                wait_for_slot(id, mode);
            }
        }
        let result = out.to_json(count);
        let text = result["message"].as_str().unwrap_or_default().to_string();
        *RESULT.lock().unwrap_or_else(|e| e.into_inner()) = Some(result);
        if !out.stopped && out.copied.is_empty() && !out.failed.is_empty() {
            return Err(text);
        }
        Ok(())
    })
}

/// The upload's label ("Uploading 280 MB of 970 MB (4 MB/s)") and the job step's
/// transfer: {sent, total, rate, left} (bytes, bytes, bytes a second, seconds; rate and
/// left are null until there's a measure).
pub fn upload_progress(sent: u64, total: u64, secs: f64) -> (String, Value) {
    let mb = |b: u64| (b as f64 / 1_000_000.0).round() as u64;
    let rate = (secs >= 1.0 && sent > 0).then(|| sent as f64 / secs);
    let left = rate.filter(|r| *r > 0.0).map(|r| ((total.saturating_sub(sent)) as f64 / r).ceil() as u64);
    let speed = match rate {
        Some(r) if r >= 1_000_000.0 => format!(" ({:.0} MB/s)", r / 1_000_000.0),
        Some(r) => format!(" ({:.0} KB/s)", (r / 1000.0).max(1.0)),
        None => String::new(),
    };
    (format!("Uploading {} MB of {} MB{speed}", mb(sent), mb(total)), json!({"sent": sent, "total": total, "rate": rate.map(|r| r.round() as u64), "left": left}))
}

// ---- what the pickers show ----------------------------------------------------------------

/// Your game's maps a server doesn't have, with the files each would bring (for the
/// size: a texture file two maps share counts once, so the page adds them up itself).
fn local_for_server(local: &crate::game::Game, e: &Entry) -> Value {
    let server_maps = server_maps(e);
    let t = Target::of(e);
    let f = Finder::default();
    let mut out = Vec::new();
    for mut m in local.maps(false) {
        let name = m["name"].as_str().unwrap_or_default().to_string();
        let low = name.to_lowercase();
        // every server has CS 1.6's own maps
        if server_maps.contains(&low) || m["hidden"] == json!(true) || crate::maps::STOCK_CS.contains(&low.as_str()) || !servers::safe_map(&name) {
            continue;
        }
        // a Condition Zero only map isn't offered to a 1.6 server, which can't load it (a
        // Condition Zero server takes 1.6's maps too: it plays them)
        let Some(lm) = find_local(&f, &local.hl, &name, &e.game) else { continue };
        if e.game == "cstrike" && lm.game != "cstrike" {
            continue;
        }
        let Ok(p) = plan(&f, &local.hl, &name, &t) else { continue };
        let files: Vec<Value> = p.copy.iter().map(|(rel, src)| json!([rel.to_lowercase(), std::fs::metadata(src).map(|x| x.len()).unwrap_or(0)])).collect();
        m["files"] = json!(files);
        m["czOnly"] = json!(p.cz_only);
        out.push(m);
    }
    json!({"maps": out, "game": e.game, "remote": e.remote.is_some()})
}

/// The servers a map could go to, and which have it already.
fn servers_for_map(local: &crate::game::Game, map: &str) -> Value {
    let f = Finder::default();
    let list: Vec<Value> = servers::load()
        .into_iter()
        .filter(|e| e.ready)
        .map(|e| {
            let has = servers::game_for(&e.id, || None).is_some_and(|g| g.own_maps(false).iter().any(|m| m["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(map))));
            let found = find_local(&f, &local.hl, map, &e.game);
            json!({"id": e.id, "name": e.name, "game": e.game, "remote": e.remote.is_some(), "has": has,
                   "czOnly": found.as_ref().is_some_and(|m| m.cz_only), "missing": found.is_none()})
        })
        .collect();
    json!({"servers": list})
}

/// The GameBanana page of each map Loner-Strike's catalog gets from there (map, lower case -> mod
/// id): the fun and popular maps (funmaps.json) and the maps each mode comes with (its "maps").
pub fn gamebanana_pages(lists: &[Value]) -> HashMap<String, i64> {
    let mut out = HashMap::new();
    for l in lists {
        for entry in l["maps"].as_array().into_iter().flatten() {
            let Some(id) = entry["mod"].as_i64().filter(|n| *n > 0) else { continue };
            for m in entry["maps"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                out.entry(m.to_lowercase()).or_insert(id);
            }
        }
    }
    out
}

/// The maps of a rotation (a mode's own list, or one set on Rotation & extras) that the server
/// doesn't have, each with how to get it: `copy` when this computer's game has it (it goes the
/// way "Copy to a server" sends it: plan and apply, with its files and its record), else `mod`,
/// its GameBanana page where the catalog knows it. `hl`: this computer's game, if it has one.
/// A setup dedicated server gets no maps by itself (setup's core-funmaps skips it), so this is
/// how its owner finds out a mode's rotation is shorter there.
pub fn missing_from_rotation(f: &Finder, hl: Option<&Path>, t: &Target, listed: &[String], server_has: &HashSet<String>, pages: &HashMap<String, i64>) -> Vec<Value> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for name in listed {
        let low = name.to_lowercase();
        // every server has CS 1.6's own maps; one that crashes the game while it loads is never played
        if !servers::safe_map(name) || server_has.contains(&low) || crate::maps::STOCK_CS.contains(&low.as_str()) || crate::maps::broken(name) || !seen.insert(low.clone()) {
            continue;
        }
        let page = pages.get(&low).copied();
        let Some(hl) = hl.filter(|hl| find_local(f, hl, name, &t.game).is_some()) else {
            out.push(json!({"name": name, "copy": false, "mod": page}));
            continue;
        };
        match plan(f, hl, name, t) {
            Ok(p) => out.push(json!({"name": p.map, "copy": true, "czOnly": p.cz_only, "mod": page})),
            // (in a folder the server falls back on: it has it after all)
            Err(Skip::There) => {}
            Err(Skip::Why(why)) => out.push(json!({"name": name, "copy": false, "why": why, "mod": page})),
        }
    }
    out
}

/// After the host turns a mode on for a server (gm_mode from the app) or saves one of its
/// rotations: a server on this computer gets that rotation's maps it lacks and this computer's game
/// has, copied in the background the way "Copy to a server" does (start_titled: plan and apply,
/// each map recorded, so Remove takes it off). The job, the maps and its label, or None: nothing
/// to copy, no game here, a job already running, or a server on another machine (nothing goes up
/// to a machine by itself: its Rotation & extras lists the maps with Copy them).
/// Only the rotation the host chose: setup still gives a dedicated server none of the fun maps.
pub fn after_rotation_choice(g: &crate::game::Game, mode: &str, local: Option<&crate::game::Game>) -> Option<Value> {
    if !g.dedicated {
        return None;
    }
    let e = servers::load().into_iter().find(|e| e.ready && e.dir.join(&e.game) == g.dir)?;
    let local = local?;
    let listed = crate::extras::rotation_in_use(g, mode);
    let title = |n: usize| {
        if mode.is_empty() {
            crate::i18n::Msg::plural("mapcopy.title.copyingMain", "Copying {{count}} map for the main rotation", "Copying {{count}} maps for the main rotation").count(n).en()
        } else {
            crate::i18n::Msg::plural("mapcopy.title.copyingMode", "Copying {{count}} map for {{mode}}", "Copying {{count}} maps for {{mode}}").count(n).arg("mode", crate::extras::mode_name(g, mode)).en()
        }
    };
    let pages = HashMap::new();
    rotation_copy(&e, Some(local.hl.as_path()), &listed, &server_maps(&e), &pages, &title, &|maps, label| {
        let r = start_titled(local.hl.clone(), local.store.records(), maps, vec![e.id.clone()], Vec::new(), Some(label), Some(mode.to_string()));
        // setup's slot taken (an install, an update, a copy): this one waits for it (STAB L2)
        if r.is_err() && setup::current().state == "running" {
            wait_for_slot(&e.id, mode);
        }
        r
    })
}

/// The mode each server on this computer was last seen playing (by id), for watch_modes
static SEEN_MODES: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
/// The app (for the player's own game), once watch_modes is on
static APP: std::sync::OnceLock<Shared> = std::sync::OnceLock::new();

/// A server's status (Game::state, from its status.json): the mode it switched to since it was last
/// seen, or None. The first sight only notes the mode (the app opened, or the server started: no
/// switch seen), and so does a status that doesn't answer; the same mode again is no switch.
pub fn switched_mode(seen: &mut HashMap<String, String>, id: &str, status: &Value) -> Option<String> {
    if status["online"] != json!(true) {
        return None;
    }
    let mode = status["state"]["mode"].as_str().filter(|m| !m.is_empty())?;
    match seen.insert(id.to_string(), mode.to_string()) {
        Some(old) if old != mode => Some(mode.to_string()),
        _ => None,
    }
}

/// Notes the mode a server plays now (a switch the app made itself, so the watch doesn't take it
/// for one made in game).
pub fn note_mode(id: &str, mode: &str) {
    SEEN_MODES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(id.to_string(), mode.to_string());
}

/// A mode switched in game (the Game Mode Menu, a vote) on a server on this computer gets the same
/// copy as one the app switches (after_rotation_choice): each running server's status is looked at
/// every 10 seconds, and a switch starts the copy once. Servers on other machines are left alone
/// (their Rotation & extras lists the maps, with Copy them).
pub fn watch_modes(st: Shared) {
    if APP.set(st).is_err() {
        return;
    }
    std::thread::spawn(|| loop {
        std::thread::sleep(std::time::Duration::from_secs(10));
        // the automatic copies that waited for setup's slot, once it's free (STAB L2)
        if setup::current().state != "running" {
            for (id, mode) in take_waiting() {
                if let Some(g) = servers::game_for(&id, || None) {
                    if let Some(c) = mode_turned_on(&g, &mode) {
                        eprintln!("map copy: {id} ({mode}), after waiting for setup: {}", c["label"].as_str().unwrap_or_default());
                    }
                }
            }
        }
        for e in servers::load().into_iter().filter(|e| e.ready && e.remote.is_none() && servers::running(&e.id)) {
            let Some(g) = servers::game_for(&e.id, || None) else { continue };
            let status = g.state();
            let switched = switched_mode(SEEN_MODES.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new), &e.id, &status);
            if let Some(mode) = switched {
                if let Some(c) = mode_turned_on(&g, &mode) {
                    eprintln!("map copy: {} switched to {mode} in game: {}", e.name, c["label"].as_str().unwrap_or_default());
                }
            }
        }
    });
}

/// after_rotation_choice for a mode turned on outside a request (a server started in a mode, a
/// switch made in game): the player's own game from the app.
pub fn mode_turned_on(g: &crate::game::Game, mode: &str) -> Option<Value> {
    let local = APP.get()?.local_game();
    after_rotation_choice(g, mode, local.as_deref())
}

/// after_rotation_choice's choice, with `start` starting the copy (maps, label -> job id).
pub fn rotation_copy(
    e: &Entry,
    hl: Option<&Path>,
    listed: &[String],
    server_has: &HashSet<String>,
    pages: &HashMap<String, i64>,
    title: &dyn Fn(usize) -> String,
    start: &dyn Fn(Vec<String>, String) -> Result<String, String>,
) -> Option<Value> {
    if e.remote.is_some() {
        return None;
    }
    let missing = missing_from_rotation(&Finder::default(), hl, &Target::of(e), listed, server_has, pages);
    let maps: Vec<String> = missing.iter().filter(|m| m["copy"] == true).filter_map(|m| m["name"].as_str().map(String::from)).collect();
    if maps.is_empty() {
        return None;
    }
    let label = title(maps.len());
    let job = start(maps.clone(), label.clone()).ok()?;
    Some(json!({"job": job, "maps": maps, "label": label}))
}

/// What the server calls its own maps, lower case.
fn server_maps(e: &Entry) -> HashSet<String> {
    servers::game_for(&e.id, || None)
        .map(|g| g.own_maps(false).iter().filter_map(|m| m["name"].as_str().map(|n| n.to_lowercase())).collect())
        .unwrap_or_default()
}

/// The catalog's map lists, for their GameBanana pages (none when the app's files can't be read).
fn catalog_lists(res: Option<PathBuf>) -> Vec<Value> {
    let Some(res) = res else { return Vec::new() };
    let mut lists = crate::setup::components::load_catalog(&res).unwrap_or_default();
    if let Some(fun) = std::fs::read_to_string(res.join("catalog").join("funmaps.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
        lists.insert(0, fun);
    }
    lists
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
const NO_GAME: &str = "Set up the game on this computer first.";

#[derive(Deserialize)]
struct CopyReq {
    maps: Vec<String>,
    servers: Vec<String>,
    /// maps of yours to bring up to date where this app copied them before (their .bsp, .nav, .lsv)
    #[serde(default)]
    update: Vec<String>,
}

async fn api_copy(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<CopyReq>) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let Some(game) = st.local_game() else { return answer(Err(NO_GAME.into())) };
    let r = tokio::task::spawn_blocking(move || start_with(game.hl.clone(), game.store.records(), req.maps, req.servers, req.update).map(|job| json!({"ok": true, "job": job})))
        .await
        .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

async fn api_stop(headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !from_panel(&headers) {
        return forbidden();
    }
    let job = setup::current();
    if job.kind != JOB_KIND || job.state != "running" {
        return answer(Err(crate::i18n::Msg::new("mapcopy.noMapsAreBeingCopied", "No maps are being copied right now.").en().into()));
    }
    STOP.store(true, Ordering::SeqCst);
    answer(Ok(json!({"ok": true})))
}

async fn api_result() -> Json<Value> {
    Json(json!({"result": RESULT.lock().unwrap_or_else(|e| e.into_inner()).clone()}))
}

async fn api_local(State(st): State<Shared>, Query(q): Query<HashMap<String, String>>) -> (StatusCode, Json<Value>) {
    let Some(game) = st.local_game() else { return answer(Err(NO_GAME.into())) };
    let id = q.get("server").cloned().unwrap_or_default();
    let r = tokio::task::spawn_blocking(move || {
        let e = servers::get(&id).filter(|e| e.ready).ok_or_else(|| crate::i18n::Msg::new("server.serverIsntMoreIsnt", "That server isn't there any more, or isn't set up yet.").en())?;
        Ok(local_for_server(&game, &e))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

async fn api_servers(State(st): State<Shared>, Query(q): Query<HashMap<String, String>>) -> (StatusCode, Json<Value>) {
    let Some(game) = st.local_game() else { return answer(Err(NO_GAME.into())) };
    let map = q.get("map").cloned().unwrap_or_default();
    if !servers::safe_map(&map) {
        return answer(Err(crate::i18n::Msg::new("extras.thatIsntAMapName", "That isn't a map name.").en().into()));
    }
    let r = tokio::task::spawn_blocking(move || Ok(servers_for_map(&game, &map))).await.unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

/// A rotation's maps the server doesn't have (missing_from_rotation): `server`, and `maps`, the
/// rotation's maps it lacks as the page sees them, comma separated.
async fn api_missing(State(st): State<Shared>, Query(q): Query<HashMap<String, String>>) -> (StatusCode, Json<Value>) {
    let id = q.get("server").cloned().unwrap_or_default();
    let listed: Vec<String> = q.get("maps").map(|m| m.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).take(MAX_MAPS).collect()).unwrap_or_default();
    let hl = st.local_game().map(|g| g.hl.clone());
    let res = crate::setup_api::resources_for(&st).ok();
    let r = tokio::task::spawn_blocking(move || {
        let e = servers::get(&id).filter(|e| e.ready).ok_or_else(|| crate::i18n::Msg::new("server.serverIsntMoreIsnt", "That server isn't there any more, or isn't set up yet.").en())?;
        let pages = gamebanana_pages(&catalog_lists(res));
        let missing = missing_from_rotation(&Finder::default(), hl.as_deref(), &Target::of(&e), &listed, &server_maps(&e), &pages);
        Ok(json!({"missing": missing, "game": e.game, "local": hl.is_some()}))
    })
    .await
    .unwrap_or_else(|_| Err(INTERNAL.into()));
    answer(r)
}

/// The app window's listener only (merged with the other computer-only routes).
pub fn local_routes() -> Router<Shared> {
    Router::new()
        .route("/api/mapcopy", route_get(api_result).post(api_copy))
        .route("/api/mapcopy/stop", post(api_stop))
        .route("/api/mapcopy/local", route_get(api_local))
        .route("/api/mapcopy/servers", route_get(api_servers))
        .route("/api/mapcopy/missing", route_get(api_missing))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str) -> Entry {
        serde_json::from_value(json!({"id": id, "name": id, "game": "cstrike", "port": 27016, "dir": std::env::temp_dir().join("ls-mapcopy-none"), "kind": "windows", "bottle": null, "ready": true})).unwrap()
    }

    /// STAB L1: an automatic copy that can't start (setup's slot is taken: here the copy being
    /// stopped) never undoes the Stop pressed on it; and (L2) it waits for the slot, the latest
    /// switch per server, instead of being dropped
    #[test]
    fn a_copy_that_cant_start_leaves_a_stop_alone_and_waits() {
        let _turn = setup::SLOT_TEST.lock().unwrap_or_else(|e| e.into_inner());
        setup::wait_idle_for_test();
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        setup::start_job_for(JOB_KIND, None, vec![], move |_| {
            let _ = rx.recv_timeout(std::time::Duration::from_secs(10));
            Ok(())
        })
        .unwrap();
        // the host pressed Stop on the copy running; a mode switch then tries its own copy
        STOP.store(true, Ordering::SeqCst);
        let r = start_copy(std::env::temp_dir(), Map::new(), vec!["ze_x".into()], vec![entry("s1")], vec![], vec![], Some("Copying 1 map for Zombie Escape".into()), Some("s1".into()), Some("ze".into()));
        assert!(r.is_err());
        assert!(STOP.load(Ordering::SeqCst), "the Stop pressed stays");
        drop(tx);
        setup::wait_idle_for_test();
        // waiting: one per server, the latest switch
        take_waiting();
        wait_for_slot("s1", "ze");
        wait_for_slot("s2", "");
        wait_for_slot("s1", "zp5");
        assert_eq!(take_waiting(), vec![("s2".to_string(), String::new()), ("s1".to_string(), "zp5".to_string())]);
        assert!(take_waiting().is_empty());
    }

    fn temp(tag: &str) -> PathBuf {
        sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), tag).unwrap()
    }

    fn put(root: &Path, rel: &str, data: &[u8]) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    }

    /// A tiny map file: version 30, the entity lump right after the 15-lump header.
    fn bsp(entities: &str) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&BSP_VERSION.to_le_bytes());
        b.extend_from_slice(&124u32.to_le_bytes());
        b.extend_from_slice(&(entities.len() as u32).to_le_bytes());
        b.resize(124, 0);
        b.extend_from_slice(entities.as_bytes());
        b
    }

    fn nav(bsp_size: u32) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&0xFEED_FACEu32.to_le_bytes());
        b.extend_from_slice(&5u32.to_le_bytes());
        b.extend_from_slice(&bsp_size.to_le_bytes());
        b.resize(2048, 7);
        b
    }

    const ENTS: &str = r#"{
"classname" "worldspawn"
"wad" "\half-life\valve\halflife.wad;\half-life\cstrike\cs_dust.wad;C:\maps\wads\MyTextures.wad;\x\..\evil.wad"
"skyname" "mysky"
}
{ "classname" "ambient_generic" "message" "ambience/myloop.wav" }
{ "classname" "ambient_generic" "message" "*sound/music/track.mp3" }
{ "classname" "env_sprite" "model" "sprites/myglow.spr" }
{ "classname" "cycler" "model" "models/props/barrel.mdl" }
{ "classname" "func_door" "noise1" "doors/doormove1.wav" }
{ "classname" "trigger_once" "target" "!HG_ALERT" }"#;

    #[test]
    fn entity_lump_names_what_the_map_needs() {
        let f = entity_files(ENTS);
        assert!(f.contains(&"halflife.wad".to_string()) && f.contains(&"cs_dust.wad".to_string()) && f.contains(&"MyTextures.wad".to_string()));
        assert!(f.contains(&"evil.wad".to_string()), "just the file name, at the top of the game folder");
        for side in SKY_SIDES {
            assert!(f.contains(&format!("gfx/env/mysky{side}.tga")));
        }
        for want in ["sound/ambience/myloop.wav", "sound/music/track.mp3", "sprites/myglow.spr", "models/props/barrel.mdl", "sound/doors/doormove1.wav"] {
            assert!(f.contains(&want.to_string()), "{want} in {f:?}");
        }
        assert!(stock_wad("halflife.wad") && stock_wad("CS_DUST.WAD") && !stock_wad("MyTextures.wad") && !stock_wad("maps/halflife.wad"));
        assert_eq!(res_files("// made by\n\"maps/x.txt\"\nsound\\a\\b.wav // loop\n../../etc/passwd\nC:/x.wad\nfoo.exe\n\nmy.wad"), ["maps/x.txt", "sound/a/b.wav", "my.wad"]);
        assert_eq!(clean_rel("dlls/mp.dll"), None);
        assert_eq!(clean_rel("models/../../x.mdl"), None);
    }

    /// A game with one custom map: everything it needs is found, Valve's stuff is left out.
    fn game_with_map(root: &Path) -> PathBuf {
        let hl = root.join("hl");
        let map = bsp(ENTS);
        put(&hl, "cstrike/maps/de_test.bsp", &map);
        put(&hl, "cstrike/maps/de_test.txt", b"about");
        put(&hl, "cstrike/maps/de_test.nav", &nav(map.len() as u32));
        put(&hl, "cstrike/overviews/de_test.bmp", b"radar");
        put(&hl, "cstrike/mytextures.wad", b"WAD3 mine");
        put(&hl, "cstrike/cs_dust.wad", b"WAD3 valve");
        put(&hl, "valve/halflife.wad", b"WAD3 hl");
        put(&hl, "valve/sound/doors/doormove1.wav", b"RIFF door");
        put(&hl, "cstrike/gfx/env/myskyup.tga", b"tga");
        put(&hl, "cstrike/sound/ambience/myloop.wav", b"RIFF loop");
        put(&hl, "cstrike/sprites/myglow.spr", b"IDSP");
        put(&hl, "cstrike/models/props/barrel.mdl", b"IDST");
        hl
    }

    #[test]
    fn finds_every_file_a_map_needs() {
        let root = temp("mapcopy-find-");
        let hl = game_with_map(&root);
        let f = Finder::default();
        let m = find_local(&f, &hl, "DE_TEST", "cstrike").unwrap();
        assert_eq!(m.name, "de_test");
        let (files, missing) = needed_files(&f, &hl, &m);
        let rels: Vec<&str> = files.iter().map(|(r, _)| r.as_str()).collect();
        assert_eq!(rels[0], "maps/de_test.bsp", "the map first");
        for want in ["maps/de_test.txt", "maps/de_test.nav", "overviews/de_test.bmp", "MyTextures.wad", "gfx/env/myskyup.tga", "sound/ambience/myloop.wav", "sprites/myglow.spr", "models/props/barrel.mdl"] {
            assert!(rels.contains(&want), "{want} in {rels:?}");
        }
        assert!(files.iter().any(|(r, p)| r == "MyTextures.wad" && p.ends_with("mytextures.wad")), "found whatever its case");
        for not in ["halflife.wad", "cs_dust.wad", "sound/doors/doormove1.wav"] {
            assert!(!rels.contains(&not), "{not}: every server has it");
        }
        assert!(missing.contains(&"gfx/env/myskydn.tga".to_string()) && missing.contains(&"evil.wad".to_string()));
        assert!(!missing.contains(&"sound/doors/doormove1.wav".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Hand-placed map hints (maps/<map>.lsh) go with the map, so bots on the server use them.
    #[test]
    fn map_hints_go_with_the_map() {
        let root = temp("mapcopy-hints-");
        let hl = game_with_map(&root);
        let f = Finder::default();
        let m = find_local(&f, &hl, "de_test", "cstrike").unwrap();
        assert!(!needed_files(&f, &hl, &m).0.iter().any(|(r, _)| r.ends_with(".lsh")), "none yet");
        put(&hl, "cstrike/maps/de_test.lsh", b"lsh 1\ncamp 1 2 3\n");
        let f = Finder::default();
        let (files, _) = needed_files(&f, &hl, &m);
        assert!(files.iter().any(|(r, p)| r == "maps/de_test.lsh" && p.ends_with("de_test.lsh")), "{files:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// SEC-L1: a downloaded map's bot brain files (.lsh, .lsp) came from the server it was downloaded
    /// from: they go to the player's servers only as a GameBanana download's would (real hints;
    /// plans that can be shared, as maps/<map>.shared.lsp), never unchecked
    #[test]
    fn a_downloaded_maps_brain_files_go_only_as_a_download_would() {
        let root = temp("mapcopy-dlbrain-");
        let hl = root.join("hl");
        let rels = |hl: &Path| {
            let f = Finder::default();
            let m = find_local(&f, hl, "kz_zen", "cstrike").unwrap();
            needed_files(&f, hl, &m).0.into_iter().map(|(r, _)| r).collect::<Vec<_>>()
        };
        let plans: &[u8] = b"lsp 1\nplan t name=Rush\ngroup 1\nstop 1 2 3\n";
        put(&hl, "cstrike_downloads/maps/kz_zen.bsp", &bsp(ENTS));
        put(&hl, "cstrike_downloads/maps/kz_zen.lsh", b"lsh 1\n\0\x01 not hints");
        put(&hl, "cstrike_downloads/maps/kz_zen.lsp", b"lsp 1\nplan t name=A\"; quit\ngroup 1\nstop 1 2 3\n");
        let got = rels(&hl);
        assert!(!got.iter().any(|r| r.ends_with(".lsh") || r.ends_with(".lsp")), "unchecked: {got:?}");
        put(&hl, "cstrike_downloads/maps/kz_zen.lsh", b"lsh 1\ncamp 1 2 3\n");
        put(&hl, "cstrike_downloads/maps/kz_zen.lsp", plans);
        let got = rels(&hl);
        assert!(got.contains(&"maps/kz_zen.lsh".to_string()) && got.contains(&"maps/kz_zen.shared.lsp".to_string()) && !got.contains(&"maps/kz_zen.lsp".to_string()), "{got:?}");
        // the player's own plans for it (made in Tactics, in the game's own maps folder) go as they are
        put(&hl, "cstrike/maps/kz_zen.lsp", plans);
        assert!(rels(&hl).contains(&"maps/kz_zen.lsp".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// QA4-T2 F2: maps the game downloaded from a server (cstrike_downloads, czero_downloads)
    /// are found, after the game's own folder, and their files with them.
    #[test]
    fn finds_maps_the_game_downloaded() {
        let root = temp("mapcopy-dl-");
        let hl = root.join("hl");
        let f = Finder::default();
        put(&hl, "cstrike_downloads/maps/kz_zen.bsp", &bsp(ENTS));
        put(&hl, "cstrike_downloads/sprites/myglow.spr", b"IDSP");
        let m = find_local(&f, &hl, "kz_zen", "cstrike").unwrap();
        assert_eq!((m.game.as_str(), m.bsp.parent().and_then(|x| x.parent()).and_then(|d| d.file_name()).unwrap().to_string_lossy().as_ref(), m.cz_only), ("cstrike", "cstrike_downloads", false));
        let (files, _) = needed_files(&f, &hl, &m);
        assert!(files.iter().any(|(r, p)| r == "sprites/myglow.spr" && p.starts_with(hl.join("cstrike_downloads"))), "{files:?}");
        // a Condition Zero game plays it too
        assert_eq!(find_local(&f, &hl, "kz_zen", "czero").unwrap().bsp.parent().and_then(|m| m.parent()).and_then(|d| d.file_name()).unwrap().to_string_lossy(), "cstrike_downloads");
        // the game's own folder wins over what it downloaded
        put(&hl, "cstrike/maps/kz_zen.bsp", &bsp(ENTS));
        assert_eq!(find_local(&f, &hl, "kz_zen", "cstrike").unwrap().bsp.parent().and_then(|m| m.parent()).and_then(|d| d.file_name()).unwrap().to_string_lossy(), "cstrike");
        // Condition Zero: its own downloads before 1.6's folders; for 1.6 it's Condition Zero only
        put(&hl, "czero_downloads/maps/cz_dl.bsp", &bsp(ENTS));
        put(&hl, "cstrike_downloads/maps/cz_dl.bsp", &bsp(ENTS));
        let cz = find_local(&f, &hl, "cz_dl", "czero").unwrap();
        assert_eq!((cz.game.as_str(), cz.bsp.parent().and_then(|x| x.parent()).and_then(|d| d.file_name()).unwrap().to_string_lossy().as_ref()), ("czero", "czero_downloads"));
        assert_eq!(find_local(&f, &hl, "cz_dl", "cstrike").unwrap().bsp.parent().and_then(|m| m.parent()).and_then(|d| d.file_name()).unwrap().to_string_lossy(), "cstrike_downloads");
        put(&hl, "czero_downloads/maps/cz_only.bsp", &bsp(ENTS));
        let only = find_local(&f, &hl, "cz_only", "cstrike").unwrap();
        assert!(only.cz_only && only.game == "czero");
        assert!(find_local(&f, &hl, "nowhere", "cstrike").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn your_own_map_updates_its_own_files_only_where_this_app_put_it() {
        let root = temp("mapcopy-update-");
        let hl = game_with_map(&root);
        let srv = root.join("srv");
        // an older de_test (map, nav) and someone's own sprite on the server
        put(&srv, "cstrike/maps/de_test.bsp", &bsp("{\n\"classname\" \"worldspawn\"\n}\n"));
        put(&srv, "cstrike/maps/de_test.nav", b"old nav");
        put(&srv, "cstrike/sprites/myglow.spr", b"IDSP theirs");
        let t = Target { name: "Alone Together".into(), game: "cstrike".into(), dir: srv.clone(), machine: None };
        let f = Finder::default();
        // without the update: the server's own map stays
        assert!(matches!(plan(&f, &hl, "de_test", &t), Err(Skip::Why(_))));
        // with it: the map's own files go in, the sprite stays the server's
        let p = plan_with(&f, &hl, "de_test", &t, true).unwrap();
        assert_eq!(p.replaced, ["maps/de_test.bsp", "maps/de_test.nav"]);
        assert_eq!(p.kept, ["sprites/myglow.spr"]);
        apply(&p, &t).unwrap();
        assert_eq!(std::fs::read(srv.join("cstrike/maps/de_test.bsp")).unwrap(), std::fs::read(hl.join("cstrike/maps/de_test.bsp")).unwrap());
        assert_eq!(std::fs::read(srv.join("cstrike/sprites/myglow.spr")).unwrap(), b"IDSP theirs");
        // only where the server's record says this app copied it from your game
        let mut rec = Map::new();
        rec.insert("-1".into(), json!({"file": "copied from your game", "maps": ["DE_Test"]}));
        rec.insert("77".into(), json!({"file": "de_other.zip", "maps": ["de_other"]}));
        assert!(copied_before(&rec, "de_test"));
        assert!(!copied_before(&rec, "de_other"), "a map the server got from GameBanana isn't replaced");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn skips_what_the_server_has_and_keeps_its_own() {
        let root = temp("mapcopy-plan-");
        let hl = game_with_map(&root);
        let srv = root.join("srv");
        // the server has the same model, and its own (different) sprite
        put(&srv, "cstrike/models/props/barrel.mdl", b"IDST");
        put(&srv, "cstrike/sprites/myglow.spr", b"IDSP theirs");
        let mut t = Target { name: "Alone Together".into(), game: "cstrike".into(), dir: srv.clone(), machine: None };
        let f = Finder::default();
        let p = plan(&f, &hl, "de_test", &t).unwrap();
        let copy: Vec<&str> = p.copy.iter().map(|(r, _)| r.as_str()).collect();
        assert!(copy.contains(&"maps/de_test.bsp") && copy.contains(&"MyTextures.wad"));
        assert!(!copy.contains(&"models/props/barrel.mdl") && !copy.contains(&"sprites/myglow.spr"));
        assert_eq!(p.same, ["models/props/barrel.mdl"]);
        assert_eq!(p.kept, ["sprites/myglow.spr"]);
        assert!(!p.cz_only);
        apply(&p, &t).unwrap();
        assert!(srv.join("cstrike/maps/de_test.bsp").is_file() && srv.join("cstrike/MyTextures.wad").is_file());
        assert_eq!(std::fs::read(srv.join("cstrike/sprites/myglow.spr")).unwrap(), b"IDSP theirs", "never replaced");

        // a second time: all there
        let f = Finder::default();
        assert_eq!(plan(&f, &hl, "de_test", &t).unwrap_err(), Skip::There);

        // a different map by the same name on the server: left alone
        let other = root.join("other");
        put(&other, "cstrike/maps/de_test.bsp", &bsp("{ \"classname\" \"worldspawn\" }"));
        let t2 = Target { name: "B".into(), game: "cstrike".into(), dir: other, machine: None };
        assert!(matches!(plan(&Finder::default(), &hl, "de_test", &t2), Err(Skip::Why(_))));

        // on another machine: what's there (not in this computer's copy) isn't sent
        let empty = root.join("remote");
        std::fs::create_dir_all(&empty).unwrap();
        t.dir = empty;
        t.machine = Some(["cstrike/mytextures.wad".to_string()].into_iter().collect());
        let p = plan(&Finder::default(), &hl, "de_test", &t).unwrap();
        assert!(!p.copy.iter().any(|(r, _)| r == "MyTextures.wad"));
        t.machine = Some(["cstrike/maps/de_test.bsp".to_string()].into_iter().collect());
        assert_eq!(plan(&Finder::default(), &hl, "de_test", &t).unwrap_err(), Skip::There);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn condition_zero_maps_and_records() {
        let root = temp("mapcopy-cz-");
        let hl = root.join("hl");
        put(&hl, "czero/maps/de_czonly.bsp", &bsp("{ \"classname\" \"worldspawn\" \"wad\" \"cz_special.wad\" }"));
        put(&hl, "czero/cz_special.wad", b"WAD3 cz");
        put(&hl, "cstrike/maps/de_bad.bsp", b"VBSP not goldsrc");
        let srv = root.join("srv");
        std::fs::create_dir_all(srv.join("cstrike")).unwrap();
        let t = Target { name: "S".into(), game: "cstrike".into(), dir: srv.clone(), machine: None };
        let p = plan(&Finder::default(), &hl, "de_czonly", &t).unwrap();
        assert!(p.cz_only);
        assert!(p.copy.iter().any(|(r, _)| r == "cz_special.wad"), "CZ's textures go with it to a CS 1.6 server");
        assert!(matches!(plan(&Finder::default(), &hl, "de_bad", &t), Err(Skip::Why(_))));
        assert!(matches!(plan(&Finder::default(), &hl, "de_none", &t), Err(Skip::Why(_))));

        // copied and recorded: listed as the server's, and removable
        let store = MapStore::new_server(&srv, &srv.join("cstrike"), &root.join("app"), Arc::new(Mutex::new(None)));
        let mut out = Outcome::default();
        let mut fresh = -1000;
        let local: Map<String, Value> = serde_json::from_value(json!({"77": {"name": "Pack", "author": "Someone", "url": "u", "maps": ["de_czonly", "de_x"]}})).unwrap();
        assert!(copy_one(&Finder::default(), &hl, "de_czonly", &t, &store, &local, &mut fresh, &mut out, &[]));
        let rec = store.records();
        assert_eq!(rec["77"]["author"], "Someone");
        assert_eq!(rec["77"]["maps"], json!(["de_czonly"]));
        assert!(rec["77"]["files"].as_array().unwrap().contains(&json!("cz_special.wad")));
        assert_eq!(out.cz, ["de_czonly"]);
        assert!(!copy_one(&Finder::default(), &hl, "de_czonly", &t, &store, &local, &mut fresh, &mut out, &[]));
        assert_eq!(out.already.len(), 1);
        store.uninstall_section("maps", 77).unwrap();
        assert!(!srv.join("cstrike/maps/de_czonly.bsp").exists() && !srv.join("cstrike/cz_special.wad").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The catalog's GameBanana pages, by map: funmaps.json's and a mode's own maps ("files"
    /// entries, which name no map, add nothing).
    #[test]
    fn gamebanana_pages_by_map() {
        let fun = json!({"maps": [
            {"mod": 98191, "file": 292479, "maps": ["ze_jurassicpark4"]},
            {"mod": 98366, "file": 294573, "maps": [], "files": ["sound/rescate_jairo.wav"], "for": "ze_jurassicpark4"},
            {"mod": 98226, "file": 301904, "maps": ["ZE_Mario_Tower_LG"]},
        ]});
        let zp5 = json!({"id": "mode-zp5", "maps": [{"mod": 88934, "file": 321121, "maps": ["zm_silent_hill"]}, {"mod": 0, "maps": ["zm_nothing"]}]});
        let pages = gamebanana_pages(&[fun, zp5, json!({"id": "foundation"})]);
        assert_eq!(pages.get("ze_jurassicpark4"), Some(&98191), "its map's page, not the one its sounds come from");
        assert_eq!(pages.get("ze_mario_tower_lg"), Some(&98226));
        assert_eq!(pages.get("zm_silent_hill"), Some(&88934));
        assert_eq!(pages.len(), 3);
    }

    /// A mode's rotation on a dedicated server set up by the app (which gets no maps by itself):
    /// what it lacks, which of those this computer's game can copy over, and how to get the rest.
    /// The copy goes the way "Copy to a server" does: the .res's sounds come too, a nav the nav
    /// sync already put there stays (the same file), and the map is recorded, so Remove works.
    #[test]
    fn rotation_maps_the_server_lacks() {
        let root = temp("mapcopy-rotation-");
        let hl = root.join("hl");
        let map = bsp("{ \"classname\" \"worldspawn\" }");
        put(&hl, "cstrike/maps/ze_jurassicpark4.bsp", &map);
        put(&hl, "cstrike/maps/ze_jurassicpark4.res", b"sound/rescate_jairo.wav\nsound/bigexplosion_jairo.wav\n");
        put(&hl, "cstrike/maps/ze_jurassicpark4.nav", &nav(map.len() as u32));
        put(&hl, "cstrike/sound/rescate_jairo.wav", b"RIFF ride");
        put(&hl, "cstrike/sound/bigexplosion_jairo.wav", b"RIFF boom");
        put(&hl, "cstrike/maps/ze_glacial_facility_dp.bsp", &map);
        let srv = root.join("srv");
        // the nav sync's work: navs for maps the server doesn't have
        put(&srv, "cstrike/maps/ze_jurassicpark4.nav", &nav(map.len() as u32));
        put(&srv, "cstrike/maps/ze_mario_tower_lg.nav", &nav(1));
        let t = Target { name: "Tester".into(), game: "cstrike".into(), dir: srv.clone(), machine: None };
        put(&hl, "cstrike/maps/zm_halloween.bsp", &map);
        let listed: Vec<String> = ["ze_glacial_facility_dp", "ze_jurassicpark4", "ze_mario_tower_lg", "de_dust2", "ze_dustwood_lb", "ZE_JURASSICPARK4", "bad name;", "zm_halloween"].iter().map(|s| s.to_string()).collect();
        let has: HashSet<String> = ["ze_glacial_facility_dp".to_string()].into();
        let pages: HashMap<String, i64> = [("ze_jurassicpark4".to_string(), 98191), ("ze_mario_tower_lg".to_string(), 98226)].into();
        let f = Finder::default();
        let missing = missing_from_rotation(&f, Some(&hl), &t, &listed, &has, &pages);
        assert_eq!(
            missing,
            vec![
                json!({"name": "ze_jurassicpark4", "copy": true, "czOnly": false, "mod": 98191}),
                json!({"name": "ze_mario_tower_lg", "copy": false, "mod": 98226}),
                json!({"name": "ze_dustwood_lb", "copy": false, "mod": null}),
            ],
            "the server's own and CS 1.6's maps aren't listed, nor a name twice, nor one that crashes while it loads"
        );
        assert!(matches!(plan(&f, &hl, "zm_halloween", &t), Err(Skip::Why(_))), "never copied");
        // with no game on this computer, nothing can be copied
        let none = missing_from_rotation(&f, None, &t, &listed, &has, &pages);
        assert!(none.iter().all(|m| m["copy"] == false) && none.len() == 3, "{none:?}");

        // the copy: the map, its .res and the sounds it lists; the nav is the one already there
        let p = plan(&f, &hl, "ze_jurassicpark4", &t).unwrap();
        let copy: Vec<&str> = p.copy.iter().map(|(r, _)| r.as_str()).collect();
        for want in ["maps/ze_jurassicpark4.bsp", "maps/ze_jurassicpark4.res", "sound/rescate_jairo.wav", "sound/bigexplosion_jairo.wav"] {
            assert!(copy.contains(&want), "{want} in {copy:?}");
        }
        assert_eq!(p.same, ["maps/ze_jurassicpark4.nav"]);
        let store = MapStore::new_server(&srv, &srv.join("cstrike"), &root.join("app"), Arc::new(Mutex::new(None)));
        let (mut out, mut fresh) = (Outcome::default(), -1000);
        assert!(copy_one(&Finder::default(), &hl, "ze_jurassicpark4", &t, &store, &Map::new(), &mut fresh, &mut out, &[]));
        assert!(srv.join("cstrike/sound/rescate_jairo.wav").is_file() && srv.join("cstrike/maps/ze_jurassicpark4.bsp").is_file());
        assert!(store.records().values().any(|r| r["maps"].as_array().is_some_and(|m| m.iter().any(|m| m == "ze_jurassicpark4"))), "recorded, so Remove takes it off");
        // now there: no longer missing
        let has: HashSet<String> = ["ze_glacial_facility_dp".to_string(), "ze_jurassicpark4".to_string()].into();
        let missing = missing_from_rotation(&Finder::default(), Some(&hl), &t, &listed, &has, &pages);
        assert!(!missing.iter().any(|m| m["name"] == "ze_jurassicpark4"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Turning a mode on (or saving a rotation) starts the copy for a server on this computer,
    /// labeled for the mode; one on another machine gets nothing by itself (its page offers it).
    #[test]
    fn a_chosen_rotation_copies_to_a_server_here_only() {
        let root = temp("mapcopy-auto-");
        let hl = root.join("hl");
        let map = bsp("{ \"classname\" \"worldspawn\" }");
        put(&hl, "cstrike/maps/ze_jurassicpark4.bsp", &map);
        put(&hl, "cstrike/maps/ze_glacial_facility_dp.bsp", &map);
        let srv = root.join("srv");
        std::fs::create_dir_all(srv.join("cstrike/maps")).unwrap();
        let here: Entry = serde_json::from_value(json!({"id": "t", "name": "Tester", "game": "cstrike", "port": 27016, "dir": srv, "kind": "windows", "bottle": null, "ready": true})).unwrap();
        let mut away = here.clone();
        away.remote = Some(serde_json::from_value(json!({"host": "203.0.113.7", "key": "/k"})).unwrap());
        let listed: Vec<String> = ["ze_glacial_facility_dp", "ze_jurassicpark4", "ze_dustwood_lb"].iter().map(|s| s.to_string()).collect();
        let has: HashSet<String> = ["ze_glacial_facility_dp".to_string()].into();
        let title = |n: usize| format!("Copying {n} {} for Zombie Escape", if n == 1 { "map" } else { "maps" });
        let asked: RefCell<Vec<(Vec<String>, String)>> = RefCell::new(Vec::new());
        let start = |maps: Vec<String>, label: String| {
            asked.borrow_mut().push((maps, label));
            Ok("job-1".to_string())
        };
        let got = rotation_copy(&here, Some(&hl), &listed, &has, &HashMap::new(), &title, &start).unwrap();
        assert_eq!(got, json!({"job": "job-1", "maps": ["ze_jurassicpark4"], "label": "Copying 1 map for Zombie Escape"}));
        assert_eq!(asked.borrow().as_slice(), [(vec!["ze_jurassicpark4".to_string()], "Copying 1 map for Zombie Escape".to_string())]);
        // on another machine: offered, never started by itself
        assert_eq!(rotation_copy(&away, Some(&hl), &listed, &has, &HashMap::new(), &title, &start), None);
        // nothing this computer has: nothing to start
        assert_eq!(rotation_copy(&here, None, &listed, &has, &HashMap::new(), &title, &start), None);
        // a job already running: no copy (the page still lists the maps, with Copy them)
        assert_eq!(rotation_copy(&here, Some(&hl), &listed, &has, &HashMap::new(), &title, &|_, _| Err("busy".into())), None);
        assert_eq!(asked.borrow().len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A mode switched in game shows in the server's status: the copy starts once for it, not on
    /// every status poll, and not for the first status seen or one that doesn't answer.
    #[test]
    fn a_mode_switched_in_game_starts_the_copy_once() {
        let st = |mode: &str| json!({"online": true, "state": {"mode": mode, "map": "de_dust2"}});
        let mut seen = HashMap::new();
        let polls = [st("classic"), st("classic"), json!({"online": false}), st("ze"), st("ze"), st("ze"), json!({"online": true, "state": {"mode": ""}}), st("ze"), st("classic")];
        let starts: Vec<Option<String>> = polls.iter().map(|p| switched_mode(&mut seen, "t", p)).collect();
        assert_eq!(starts, [None, None, None, Some("ze".to_string()), None, None, None, None, Some("classic".to_string())]);
        // each server on its own; a switch the app made itself is noted, so it isn't one again
        assert_eq!(switched_mode(&mut seen, "other", &st("ze")), None, "first sight");
        seen.insert("t".into(), "zp5".into());
        assert_eq!(switched_mode(&mut seen, "t", &st("zp5")), None);
    }

    #[test]
    fn upload_progress_label() {
        let (l, t) = upload_progress(280_000_000, 970_000_000, 70.0);
        assert_eq!(l, "Uploading 280 MB of 970 MB (4 MB/s)");
        assert_eq!(t["sent"], 280_000_000u64);
        assert_eq!(t["rate"], 4_000_000u64);
        assert_eq!(t["left"], 173u64);
        let (l, t) = upload_progress(0, 10_000_000, 0.2);
        assert_eq!(l, "Uploading 0 MB of 10 MB");
        assert!(t["rate"].is_null() && t["left"].is_null());
    }

    #[test]
    fn summaries() {
        let s = |a: &str, b: &str| (a.to_string(), b.to_string());
        let mut o = Outcome { copied: vec![s("de_a", "Alone Together")], ..Outcome::default() };
        assert_eq!(summary(&o, 1), "Copied de_a to Alone Together.");
        o.already.push(s("de_b", "Alone Together"));
        o.kept.push(s("sprites/x.spr", "Alone Together"));
        o.skipped.push(("de_c".into(), "Alone Together".into(), "the server has a different map by that name".into()));
        assert_eq!(
            summary(&o, 1),
            "Copied de_a to Alone Together. de_b was already there. Skipped de_c: the server has a different map by that name. Kept the server's version of x.spr (it differs from yours)."
        );
        let o = Outcome { stopped: true, ..Outcome::default() };
        assert_eq!(summary(&o, 2), "Stopped.");
        let o = Outcome { already: vec![s("de_a", "A"), s("de_a", "B")], ..Outcome::default() };
        assert_eq!(summary(&o, 2), "Nothing to copy. 2 copies were already there.");
        for t in [summary(&o, 2)] {
            assert!(!t.contains('!') && !t.contains('—'));
        }
    }
}
