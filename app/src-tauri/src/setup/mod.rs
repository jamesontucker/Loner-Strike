//! Setting up a game: Loner-Strike's foundation, plugins and mods in, and out again.
//!
//! - foundation: Metamod-P, AMX Mod X and ReGameDLL (pinned, sha256-checked)
//! - core: Loner-Strike's plugins, the Game Mode Menu settings, bot styles, F3/F4 keys
//! - components: community modes and add-ons from the catalog
//!
//! Everything written goes through record::Record, so it can all be undone, and the
//! record is the same file the Python installer keeps (either can undo the other).
//! Installs and uninstalls run as one background job at a time; the setup wizard
//! (setup_api.rs) polls it.

pub mod botprofile;
pub mod components;
pub mod core;
pub mod fetch;
pub mod foundation;
pub mod patch;
pub mod pyrandom;
pub mod record;

use crate::gamebanana::MapStore;
use crate::steam::Install;
use record::Record;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// CS 1.6 first, everywhere.
pub const GAMES: &[(&str, &str)] = &[("cstrike", "Counter-Strike 1.6"), ("czero", "Counter-Strike: Condition Zero")];

pub fn game_name(id: &str) -> &'static str {
    GAMES.iter().find(|(g, _)| *g == id).map(|(_, n)| *n).unwrap_or("the game")
}

// ---- small shared helpers ------------------------------------------------------

/// Python's str.splitlines(keepends): \r\n, \n, \r, \v, \f and \x1c-\x1e end lines. (Not \x85, which
/// in text read as Latin-1 is half of a letter: Cyrillic х is D1 85.)
pub fn splitlines(text: &str, keepends: bool) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = text.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let end_len = match c {
            '\r' => {
                if let Some(&(_, '\n')) = it.peek() {
                    it.next();
                    2
                } else {
                    1
                }
            }
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' => c.len_utf8(),
            _ => continue,
        };
        let next = if c == '\r' && end_len == 2 { i + 2 } else { i + c.len_utf8() };
        out.push(if keepends { &text[start..next] } else { &text[start..i] });
        start = next;
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// What the install steps report while they work.
pub trait Progress: Sync {
    /// What's happening now ("Downloading AMX Mod X (2.1 of 8.0 MB)")
    fn detail(&self, text: &str);
    /// How far the current step is (0..1)
    fn fraction(&self, f: f64);
    /// Something the player should know that didn't stop setup (a plugin that didn't compile)
    fn note(&self, text: &str);
    /// The game's ReGameDLL isn't Loner-Strike's and was kept (the done screen offers to replace it)
    fn kept_other_brain(&self) {}
}

#[cfg(test)]
pub struct Quiet;
#[cfg(test)]
impl Progress for Quiet {
    fn detail(&self, _: &str) {}
    fn fraction(&self, _: f64) {}
    fn note(&self, _: &str) {}
}

/// Everything an install step needs.
/// A fingerprint of what Loner-Strike ships for a part ("core" is our plugins, the rest
/// are catalog components): a hash of its files. Kept in the install record when it's
/// installed, so after an app update the parts whose files changed can be found and
/// put in again (`outdated`). Computed once per app run.
pub fn shipped_version(res: &Path, id: &str) -> String {
    use sha2::{Digest, Sha256};
    static CACHE: Mutex<Option<std::collections::HashMap<String, String>>> = Mutex::new(None);
    let key = format!("{}|{id}", res.display());
    if let Some(v) = CACHE.lock().unwrap().as_ref().and_then(|c| c.get(&key).cloned()) {
        return v;
    }
    let mut h = Sha256::new();
    let tree = |h: &mut Sha256, root: &Path| {
        let mut files = crate::archive::walk(root);
        files.sort();
        for f in files {
            h.update(f.strip_prefix(root).unwrap_or(&f).to_string_lossy().replace('\\', "/").as_bytes());
            h.update(std::fs::read(&f).unwrap_or_default());
        }
    };
    if id == "core" {
        tree(&mut h, &res.join("plugins"));
        // (and which modes and add-ons the core lays: one added to them is an update too, so a game
        // set up before gets it at its next update check; P1, c13 Arch bench)
        h.update(core::CORE_MODES.join(",").as_bytes());
        h.update(core::CORE_ADDONS.join(",").as_bytes());
        // (and the fun maps list: a change to it is an update too)
        h.update(std::fs::read(res.join("catalog").join("funmaps.json")).unwrap_or_default());
        // (and the era playbooks and the mode plan books the core puts beside the maps)
        for (map, text) in crate::tools::tactics::era::BOOKS.iter().chain(crate::tools::tactics::modebooks::BOOKS.iter()) {
            h.update(map.as_bytes());
            h.update(text.as_bytes());
        }
        // (and Condition Zero's own maps that play them: cz-pass)
        for c in crate::tools::tactics::era::CZ_MAPS {
            h.update(format!("{} {} {:?} {:?}", c.map, c.of, c.offset, c.moves).as_bytes());
        }
        // (and what its plugins are built with besides plugins/: the mods' include folders - gm_zpbots and
        // friends include a mode's own - and the compiler)
        for inc in compile_inputs(res).into_iter().skip(1) {
            h.update(inc.strip_prefix(res).unwrap_or(&inc).to_string_lossy().replace('\\', "/").as_bytes());
            tree(&mut h, &inc);
        }
        h.update(compiler_version().as_bytes());
    } else if let Some(c) = components::load_catalog(res).ok().and_then(|cat| cat.into_iter().find(|c| c["id"] == id)) {
        h.update(c.to_string().as_bytes());
        if let Some(v) = c["vendor"].as_str() {
            tree(&mut h, &res.join(v));
        }
        // a part that compiles its plugins in the game is built with more than its own folder: the
        // shared includes (plugins/scripting/include, which our bot fixes include: ls_cmd, ls_plans...),
        // every mod's include folder (they all land in the game's scripting/include) and the compiler.
        // A change to any of them is an update too, or its plugins stay built against the old ones
        // (install 4: Hide and Seek's built against an ls_cmd.inc from before 97d85998d)
        if c["compile"].as_array().is_some_and(|b| !b.is_empty()) {
            for inc in compile_inputs(res) {
                h.update(inc.strip_prefix(res).unwrap_or(&inc).to_string_lossy().replace('\\', "/").as_bytes());
                tree(&mut h, &inc);
            }
            h.update(compiler_version().as_bytes());
        }
        // our bot fixes for a downloaded mod: a change to them is an update too
        for p in c["patches"].as_array().into_iter().flatten().filter_map(|p| p.as_str()) {
            h.update(p.as_bytes());
            h.update(std::fs::read(res.join(p)).unwrap_or_default());
        }
    }
    let v = format!("{:x}", h.finalize())[..16].to_string();
    CACHE.lock().unwrap().get_or_insert_with(Default::default).insert(key, v.clone());
    v
}

/// The folders a compiled part's plugins are built against besides its own: our shared includes and
/// every mod's include folder (sorted, so the fingerprint doesn't depend on the folder listing's order)
pub fn compile_inputs(res: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![res.join("plugins").join("scripting").join("include")];
    let mut mods: Vec<PathBuf> = std::fs::read_dir(res.join("mods"))
        .map(|rd| rd.flatten().map(|e| e.path().join("addons").join("amxmodx").join("scripting").join("include")).filter(|p| p.is_dir()).collect())
        .unwrap_or_default();
    mods.sort();
    dirs.extend(mods);
    dirs
}

/// The plugin compiler (amxxpc and the stock includes come with AMX Mod X): a new pinned release
/// rebuilds every compiled part
pub fn compiler_version() -> String {
    format!("{}{}", &foundation::AMXX_BASE.sha256[..8], &foundation::AMXX_BASE_LINUX.sha256[..8])
}

/// The foundation's version: our ReGameDLL and (for servers) ReHLDS and Reunion, so a new
/// release of either fork (or Reunion) is an update. 0.1.2 and earlier noted it as the number 1, with the original
/// ReGameDLL in: outdated on purpose, so those games and servers get the fork once (after
/// that, this string is noted and nothing is flagged until a fork changes).
pub fn foundation_version() -> String {
    format!("{}{}{}", &foundation::REGAMEDLL.sha256[..8], &foundation::REHLDS.sha256[..8], &foundation::REUNION.sha256[..8])
}

/// Installed parts whose shipped files have changed since they were put in.
pub fn outdated(res: &Path, rec: &Record) -> Vec<String> {
    rec.data
        .components
        .iter()
        .filter(|(id, info)| {
            let want = if id.as_str() == "foundation" { foundation_version() } else { shipped_version(res, id) };
            info.get("version").and_then(|v| v.as_str()) != Some(want.as_str())
        })
        .map(|(id, _)| id.clone())
        .collect()
}

/// Catalog mods that are in the game already but weren't put there by Loner-Strike
/// (the player had them before): their plugin is there, without our bot fixes.
/// Installing ours backs theirs up first.
pub fn unmanaged(res: &Path, game_dir: &Path, rec: &Record) -> Vec<String> {
    let plugins = game_dir.join("addons/amxmodx/plugins");
    let Ok(cat) = components::load_catalog(res) else { return vec![] };
    cat.iter()
        // only what Loner-Strike can put in itself (not modes that come with another part)
        .filter(|c| components::installable(c) && matches!(c["kind"].as_str(), Some("mode") | Some("addon")))
        .filter(|c| !c["id"].as_str().is_some_and(|id| rec.data.components.contains_key(id)))
        .filter(|c| {
            let listed = c["plugins"].as_array().into_iter().flatten().filter_map(|p| p.as_str()).map(String::from);
            let built = c["compile"].as_array().into_iter().flatten().filter_map(|b| b["out"].as_str()).map(|o| format!("{o}.amxx"));
            // there, and not a file Loner-Strike put there for something else
            listed.chain(built).any(|p| plugins.join(&p).is_file() && !rec.data.files.contains_key(&format!("addons/amxmodx/plugins/{p}")))
        })
        .filter_map(|c| c["id"].as_str().map(String::from))
        .collect()
}

pub struct Ctx<'a> {
    pub install: &'a Install,
    /// Loner-Strike's files: plugins/, mods/, catalog/
    pub res: &'a Path,
    pub progress: &'a dyn Progress,
    /// GameBanana map store, for modes that come with maps (None: maps are skipped)
    pub store: Option<Arc<MapStore>>,
}

/// A scratch folder for unpacking, removed when dropped.
pub struct TempDir(pub PathBuf);
impl TempDir {
    pub fn new() -> Result<TempDir, String> {
        let parent = crate::sys::cache_root().join("work");
        crate::sys::make_temp_dir(&parent, "setup-").map(TempDir).map_err(|e| crate::i18n::Msg::new("setup.couldntMakeWorkFolder", "Couldn't make a work folder ({{reason}}).").arg("reason", &e).en())
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Where Loner-Strike's files are: the app's resources, or the repo checkout in dev.
pub fn resource_root(bundled: Option<PathBuf>) -> Result<PathBuf, String> {
    let ok = |p: &Path| p.join("catalog").join("components.json").is_file();
    let mut candidates: Vec<PathBuf> = Vec::new();
    candidates.extend(bundled);
    candidates.extend(std::env::var_os("LONER_STRIKE_RESOURCES").map(PathBuf::from));
    if cfg!(debug_assertions) {
        candidates.push(repo_root());
    }
    candidates
        .into_iter()
        .find(|p| ok(p))
        .ok_or_else(|| crate::i18n::Msg::new("servers.lonerStrikesModFiles", "Loner-Strike's mod files are missing from the app. Reinstalling the app should fix it.").en().into())
}

/// The repo checkout this was built from (dev and tests).
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

// ---- scanning ----------------------------------------------------------------------

fn game_status(install: &Install, game: &str) -> Value {
    let dir = install.hl.join(game);
    let rec = Record::open(&dir);
    let installed = rec.installed("foundation");
    let comps: Vec<&String> = rec.data.components.keys().filter(|c| !matches!(c.as_str(), "foundation" | "core")).collect();
    let amxx = crate::gamebin::AMXX_MM;
    let foreign = dir.join(amxx).exists() && !rec.ours(amxx);
    // installed, but a plugin of theirs didn't build (it won't load until it's tried again)
    let unbuilt: Vec<&String> = rec.data.components.iter().filter(|(_, v)| v["unbuilt"] == Value::Bool(true)).map(|(k, _)| k).collect();
    json!({"id": game, "name": game_name(game), "installed": installed, "components": comps, "foreign": foreign, "unbuilt": unbuilt})
}

/// How well bots play a component, from what the catalog says about it.
fn bots_rating(res: &Path, c: &Value) -> Option<&'static str> {
    let desc = c["description"].as_str().unwrap_or("").to_lowercase();
    if desc.contains("no bots") {
        return Some("none");
    }
    if ["bots roll", "bots press", "bots pick", "bots chase"].iter().any(|k| desc.contains(k)) {
        return Some("great");
    }
    let base = components::base_entry(res, c["id"].as_str().unwrap_or(""))?;
    match base["bot_patched"].as_bool() {
        Some(true) => Some("ok"),
        _ => None,
    }
}

fn ordered_games(list: Vec<String>) -> Vec<String> {
    GAMES.iter().map(|(g, _)| g.to_string()).filter(|g| list.contains(g)).collect()
}

pub fn catalog_summary(res: &Path) -> Result<Vec<Value>, String> {
    Ok(components::load_catalog(res)?
        .into_iter()
        .filter(components::installable)
        .map(|c| {
            let mut v = json!({
                "id": c["id"], "name": c["name"], "kind": c["kind"],
                "description": c["description"].as_str().unwrap_or(""),
                "games": ordered_games(components::games_of(&c)),
                "modes": components::strs(&c["modes"]), "addons": components::strs(&c["addons"]),
            });
            if let Some(b) = bots_rating(res, &c) {
                v["bots"] = json!(b);
            }
            v
        })
        .collect())
}

pub fn native_mac() -> bool {
    cfg!(target_os = "macos")
        && dirs::home_dir().map(|h| h.join("Library/Application Support/Steam/steamapps/common/Half-Life").is_dir()).unwrap_or(false)
}

pub fn scan(res: &Path) -> Value {
    let installs: Vec<Value> = crate::steam::find_installs()
        .into_iter()
        .map(|i| {
            let games: Vec<Value> = GAMES.iter().filter(|(g, _)| i.games.iter().any(|x| x == g)).map(|(g, _)| game_status(&i, g)).collect();
            json!({"hl": i.hl, "kind": i.kind, "bottle": i.bottle, "games": games, "steam": crate::steam::via_steam(&i.hl), "build": crate::steam::engine_build(&i.hl)})
        })
        .collect();
    let catalog = catalog_summary(res).unwrap_or_default();
    json!({"installs": installs, "catalog": catalog, "native_mac": native_mac()})
}

// ---- the job ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Step {
    pub id: String,
    pub label: String,
    /// "pending" | "running" | "done" | "error"
    pub state: String,
    pub detail: String,
    pub game: String,
    /// While files go up to a server's machine: {sent, total, rate, left} (bytes, bytes,
    /// bytes a second, seconds)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transfer: Option<serde_json::Value>,
    #[serde(skip)]
    weight: f64,
    #[serde(skip)]
    frac: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct JobView {
    pub id: String,
    /// "idle" | "running" | "done" | "error"
    pub state: String,
    pub kind: String,
    pub game: Option<String>,
    pub steps: Vec<Step>,
    pub progress: f64,
    pub error: Option<String>,
    pub failed_compiles: Vec<String>,
    /// Things worth knowing that didn't stop setup (why a plugin didn't compile...)
    pub notes: Vec<String>,
    /// Games whose ReGameDLL isn't Loner-Strike's and was kept ("cstrike", "czero")
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_brain: Vec<String>,
    /// The server a server job is setting up (None: not known, or not for one server)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    /// After a restore: the Game Mode Studio modes that have to be built again before they can be
    /// played ({id, name, how}: creations.rs ToBuild)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub to_build: Vec<crate::creations::ToBuild>,
}

impl JobView {
    pub fn idle() -> JobView {
        JobView { id: String::new(), state: "idle".into(), kind: String::new(), game: None, steps: vec![], progress: 0.0, error: None, failed_compiles: vec![], notes: vec![], other_brain: vec![], server: None, to_build: vec![] }
    }
}

pub struct Job {
    view: Mutex<JobView>,
    current: Mutex<Option<usize>>,
}

impl Job {
    fn new(kind: &str, steps: Vec<Step>) -> Arc<Job> {
        let mut v = JobView::idle();
        v.id = format!("{kind}-{}", (crate::sys::now() * 1000.0) as i64);
        v.state = "running".into();
        v.kind = kind.into();
        v.steps = steps;
        Arc::new(Job { view: Mutex::new(v), current: Mutex::new(None) })
    }

    /// The modes a restore brought back unbuilt.
    pub fn to_build(&self, modes: Vec<crate::creations::ToBuild>) {
        self.view.lock().unwrap_or_else(|e| e.into_inner()).to_build = modes;
    }

    pub fn view(&self) -> JobView {
        self.view.lock().unwrap().clone()
    }

    fn recompute(v: &mut JobView) {
        let total: f64 = v.steps.iter().map(|s| s.weight).sum();
        let done: f64 = v.steps.iter().map(|s| s.weight * if s.state == "done" { 1.0 } else if s.state == "running" { s.frac } else { 0.0 }).sum();
        v.progress = if total > 0.0 { (done / total).clamp(0.0, 1.0) } else { 1.0 };
    }

    fn start(&self, id: &str) {
        let mut v = self.view.lock().unwrap();
        if let Some(i) = v.steps.iter().position(|s| s.id == id) {
            v.steps[i].state = "running".into();
            v.steps[i].frac = 0.0;
            v.game = Some(v.steps[i].game.clone());
            *self.current.lock().unwrap() = Some(i);
        }
        Self::recompute(&mut v);
    }

    /// The running step's upload progress (None: not uploading).
    pub fn transfer(&self, t: Option<serde_json::Value>) {
        let cur = *self.current.lock().unwrap();
        if let Some(i) = cur {
            self.view.lock().unwrap().steps[i].transfer = t;
        }
    }

    fn finish(&self, id: &str, detail: Option<&str>) {
        let mut v = self.view.lock().unwrap();
        if let Some(s) = v.steps.iter_mut().find(|s| s.id == id) {
            s.transfer = None;
            s.state = "done".into();
            s.detail = detail.unwrap_or("").into();
        }
        *self.current.lock().unwrap() = None;
        Self::recompute(&mut v);
    }

    fn fail(&self, error: &str) {
        let cur = *self.current.lock().unwrap();
        let mut v = self.view.lock().unwrap();
        if v.state == "error" {
            return;
        }
        if let Some(i) = cur {
            v.steps[i].state = "error".into();
            v.steps[i].detail = error.into();
        }
        v.state = "error".into();
        v.error = Some(error.into());
        Self::recompute(&mut v);
    }

    fn complete(&self) {
        let mut v = self.view.lock().unwrap();
        v.state = "done".into();
        v.progress = 1.0;
        v.game = None;
        for s in v.steps.iter_mut().filter(|s| s.state == "pending") {
            s.state = "done".into();
        }
    }

    fn failed_compile(&self, name: &str) {
        let mut v = self.view.lock().unwrap();
        if !v.failed_compiles.iter().any(|n| n == name) {
            v.failed_compiles.push(name.into());
        }
    }
}

impl Progress for Job {
    fn detail(&self, text: &str) {
        let cur = *self.current.lock().unwrap();
        if let Some(i) = cur {
            self.view.lock().unwrap().steps[i].detail = text.into();
        }
    }
    fn fraction(&self, f: f64) {
        let cur = *self.current.lock().unwrap();
        if let Some(i) = cur {
            let mut v = self.view.lock().unwrap();
            v.steps[i].frac = f.clamp(0.0, 0.99);
            Self::recompute(&mut v);
        }
    }
    fn note(&self, text: &str) {
        let game = self.view.lock().unwrap().game.clone();
        let note = match game {
            Some(g) => crate::i18n::Msg::new("setup.noteForGame", "{{game}}: {{note}}").arg("game", game_name(&g)).arg("note", text).en(),
            None => text.to_string(),
        };
        self.view.lock().unwrap().notes.push(note);
        self.detail(text);
    }
    fn kept_other_brain(&self) {
        let mut v = self.view.lock().unwrap();
        if let Some(g) = v.game.clone() {
            if !v.other_brain.contains(&g) {
                v.other_brain.push(g);
            }
        }
    }
}

fn step(game: &str, id: &str, label: impl Into<String>, weight: f64) -> Step {
    Step { id: format!("{game}/{id}"), label: label.into(), state: "pending".into(), detail: String::new(), game: game.into(), transfer: None, weight, frac: 0.0 }
}

/// The Game Mode Menu's data folder in a game (record.rs OWNED)
pub const GAMEMODES_DATA: &str = "addons/amxmodx/data/gamemodes";

// ---- installing ------------------------------------------------------------------------

/// What an install request asks for, checked before anything changes.
pub struct InstallPlan {
    pub install: Install,
    pub games: Vec<String>,
    pub components: Vec<Value>,
    pub catalog: Vec<Value>,
    steps: Vec<Step>,
}

fn open_record(install: &Install, game: &str) -> Result<Record, String> {
    let rec = Record::open(&install.hl.join(game));
    if rec.broken {
        return Err(format!(
            "Loner-Strike's install record in {} is damaged, so setup won't change anything there.",
            game_name(game)
        ));
    }
    Ok(rec)
}

/// Checks a request and lists the steps it will take.
pub fn plan_install(install: Install, games: &[String], component_ids: &[String], res: &Path, repair: bool) -> Result<InstallPlan, String> {
    if games.is_empty() {
        return Err(crate::i18n::Msg::new("setup.pickGameSetUp", "Pick a game to set up.").en().into());
    }
    let games: Vec<String> = GAMES.iter().map(|(g, _)| g.to_string()).filter(|g| games.contains(g)).collect();
    if games.is_empty() {
        return Err(crate::i18n::Msg::new("servers.pickCounterStrike1", "Pick Counter-Strike 1.6 or Condition Zero.").en().into());
    }
    for g in &games {
        if !install.games.contains(g) {
            return Err(format!("{} isn't installed in {}.", game_name(g), install.hl.display()));
        }
    }
    if !install.dedicated && crate::steam::too_old(&install.hl) {
        return Err(crate::steam::TOO_OLD.into());
    }
    let catalog = components::load_catalog(res)?;
    let mut chosen = Vec::new();
    for id in component_ids {
        match catalog.iter().find(|c| c["id"].as_str() == Some(id.as_str())) {
            Some(c) if components::installable(c) => chosen.push(c.clone()),
            _ => return Err(format!("\"{id}\" isn't something Loner-Strike can install.")),
        }
    }
    let mut steps = Vec::new();
    for g in &games {
        let rec = open_record(&install, g)?;
        if !install.hl.join(g).join("liblist.gam").is_file() {
            return Err(foundation::no_liblist(&install.hl.join(g)));
        }
        if !rec.installed("foundation") || repair {
            steps.push(step(g, "metamod", "Installing Metamod-P", 1.0));
            steps.push(step(g, "amxmodx", "Installing AMX Mod X", 2.0));
            steps.push(step(g, "regamedll", "Installing ReGameDLL", 1.0));
            steps.push(step(g, "liblist", "Pointing the game at Metamod", 0.2));
        }
        for c in &chosen {
            let id = c["id"].as_str().unwrap_or_default();
            if components::games_of(c).contains(g) && (repair || !rec.installed(id)) {
                steps.push(step(g, id, format!("Installing {}", c["name"].as_str().unwrap_or(id)), 3.0));
            }
        }
        steps.push(step(g, "core-plugins", "Building Loner-Strike's plugins", 2.0));
        steps.push(step(g, "core-configs", "Setting up the game modes", 0.3));
        steps.push(step(g, "core-quake", "Adding the Quake sounds", 0.5));
        steps.push(step(g, "core-bots", "Making the bot styles", 0.3));
        steps.push(step(g, "core-keys", "Adding the F3 and F4 menu keys", 0.1));
        // (a dedicated server keeps to the maps its owner gives it)
        // (sized by the maps still to download: 24 of them took a third of a first install,
        // and with a share of 1 the bar sat at 99% all that time: QA4-CORE)
        if !install.dedicated {
            let funmaps = std::fs::read_to_string(res.join("catalog").join("funmaps.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
            let to_get = funmaps.map(|c| components::maps_to_get(&c, &install.hl.join("cstrike").join("maps"))).unwrap_or(0);
            steps.push(step(g, "core-funmaps", "Getting the fun and popular maps", FUNMAP_WEIGHT * to_get as f64 + 0.1));
        }
    }
    Ok(InstallPlan { install, games, components: chosen, catalog, steps })
}

impl InstallPlan {
    /// About how much room setup's files take where the game is (2.0 onboarding's space check):
    /// the mods and Loner-Strike's own for each game, each mode or add-on picked, and the fun and
    /// popular maps still to download (a download and what it unpacks to, about 25 MB a map).
    pub fn need_bytes(&self) -> u64 {
        const MB: u64 = 1024 * 1024;
        let maps = self.steps.iter().filter(|s| s.id.ends_with("/core-funmaps")).map(|s| ((s.weight - 0.1) / FUNMAP_WEIGHT).round().max(0.0) as u64).sum::<u64>();
        self.games.len() as u64 * 60 * MB + self.components.len() as u64 * 20 * MB + maps * 25 * MB
    }
}

/// A map's share of the install's progress bar (a mode's step is 3, the plugins' 2).
pub const FUNMAP_WEIGHT: f64 = 1.0;

/// Modes and add-ons the Game Mode Menu should offer: the built-in ones plus
/// those of every installed component.
fn menu_contents(rec: &Record, catalog: &[Value]) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut modes: BTreeSet<String> = core::CORE_MODES.iter().map(|s| s.to_string()).collect();
    let mut addons: BTreeSet<String> = core::CORE_ADDONS.iter().map(|s| s.to_string()).collect();
    for c in catalog {
        if rec.installed(c["id"].as_str().unwrap_or_default()) {
            modes.extend(components::strs(&c["modes"]));
            addons.extend(components::strs(&c["addons"]));
        }
    }
    (modes, addons)
}

/// Runs a step, marking it running then done (or failed: the error stops the job).
/// Setup is changing a game players start themselves (not a dedicated server): every step
/// checks first that the game isn't running (it can be started during the downloads).
static WATCH_GAME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What a step says while it waits for the game to close.
pub const WAIT_FOR_GAME: &str = "Close Counter-Strike to continue. Setup goes on by itself once it's closed.";
/// When it's still open after the wait.
pub const STILL_OPEN: &str = "Counter-Strike is still open. Close it, then click Retry: setup can't change the game's files while it's running.";

/// Waits (pausing, with a plain note) while the game runs: Ok once it's closed, Err after `tries` looks.
pub fn wait_for_closed_game(running: impl Fn() -> bool, note: impl Fn(&str), pause: impl Fn(), tries: usize) -> Result<(), String> {
    if !running() {
        return Ok(());
    }
    note(WAIT_FOR_GAME);
    for _ in 0..tries {
        pause();
        if !running() {
            note("");
            return Ok(());
        }
    }
    Err(STILL_OPEN.into())
}

fn run_step<T>(job: &Job, id: &str, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    job.start(id);
    if WATCH_GAME.load(std::sync::atomic::Ordering::Relaxed) {
        // (15 minutes at most, a look every 2 s)
        if let Err(e) = wait_for_closed_game(crate::sys::game_running, |t| job.detail(t), || std::thread::sleep(std::time::Duration::from_secs(2)), 450) {
            job.fail(&e);
            return Err(e);
        }
    }
    let r = f();
    match &r {
        Ok(_) => job.finish(id, None),
        Err(e) => job.fail(e),
    }
    r
}

/// Ok(true): all of Loner-Strike's always-on plugins are this version's (install_game_with)
fn install_game(job: &Job, plan: &InstallPlan, ctx: &Ctx, g: &str) -> Result<bool, String> {
    let mut rec = open_record(&plan.install, g)?;
    let r = install_game_with(job, plan, ctx, g, &mut rec);
    if r.is_err() {
        // keep track of what was written so far, so it can still be undone
        let _ = rec.save();
    }
    r
}

/// Core's plugin includes, then the planned components (mods, modes, add-ons). The includes go in
/// first: the modes' sources #include them, and one compiled against the last version's includes
/// didn't build and kept its old plugin (core.rs includes). A component that didn't build is a
/// failed compile on the job (shown, and an update error for a server: setup_api) and noted
/// unbuilt in the record; it stays outdated, so the next update tries again.
fn install_components(job: &Job, plan: &InstallPlan, ctx: &Ctx, g: &str, rec: &mut Record) -> Result<(), String> {
    let has = |id: &str| plan.steps.iter().any(|s| s.id == format!("{g}/{id}"));
    rec.begin("core");
    core::includes(rec, ctx)?;
    for c in &plan.components {
        let id = c["id"].as_str().unwrap_or_default();
        if !has(id) {
            continue;
        }
        let ok = run_step(job, &format!("{g}/{id}"), || components::install_component(rec, ctx, c))?;
        if !ok {
            job.failed_compile(c["name"].as_str().unwrap_or(id));
            // remembered, so the Mods page can say so and offer to try again
            if let Some(Value::Object(m)) = rec.data.components.get_mut(id) {
                m.insert("unbuilt".into(), Value::Bool(true));
            }
        }
    }
    Ok(())
}

fn install_game_with(job: &Job, plan: &InstallPlan, ctx: &Ctx, g: &str, rec: &mut Record) -> Result<bool, String> {
    let has = |id: &str| plan.steps.iter().any(|s| s.id == format!("{g}/{id}"));
    if has("metamod") {
        rec.begin("foundation");
        let tmp = TempDir::new()?;
        // every download first: one that fails leaves the game as it was
        run_step(job, &format!("{g}/metamod"), || {
            foundation::prefetch(rec, ctx)?;
            foundation::metamod(rec, ctx, &tmp)
        })?;
        run_step(job, &format!("{g}/amxmodx"), || foundation::amxmodx(rec, ctx, &tmp))?;
        run_step(job, &format!("{g}/regamedll"), || foundation::regamedll(rec, ctx, &tmp))?;
        drop(tmp);
        run_step(job, &format!("{g}/liblist"), || foundation::liblist(rec))?;
        rec.done("foundation", json!(foundation_version()))?;
    }
    install_components(job, plan, ctx, g, rec)?;
    let (mut modes, addons) = menu_contents(rec, &plan.catalog);
    rec.begin("core");
    let failed = run_step(job, &format!("{g}/core-plugins"), || core::plugins(rec, ctx))?;
    for name in &failed {
        job.failed_compile(&format!("{name}.amxx"));
    }
    // a mode whose plugin didn't build isn't offered (its line in modes.ini goes) until it does
    let unbuilt = core::unbuilt_modes(rec, ctx, &failed);
    for (id, _) in &unbuilt {
        modes.remove(id);
    }
    if !unbuilt.is_empty() {
        let names: Vec<&str> = unbuilt.iter().map(|(_, n)| n.as_str()).collect();
        ctx.progress.note(&crate::i18n::Msg::new("setup.leftOutOfModeList", "Left out of the mode list until their plugins build: {{modes}}.").arg("modes", &names.join(", ")).en());
    }
    run_step(job, &format!("{g}/core-configs"), || core::configs(rec, ctx, &modes, &addons))?;
    run_step(job, &format!("{g}/core-quake"), || core::quake_sounds(rec, ctx))?;
    // a first setup starts with every add-on off, Quake sounds included (installed, one click
    // away in Add-ons or Sounds); once the player has switched any add-on, addons.txt is
    // theirs and stays as it is
    if !rec.exists("addons/amxmodx/data/gamemodes/addons.txt") {
        if let Some(ini) = rec.read("addons/amxmodx/configs/gamemodes/addons.ini") {
            if let Ok((on, plugins)) = crate::sounds::write_addons_offline(&ini, "", "quakesounds", false) {
                rec.write("addons/amxmodx/data/gamemodes/addons.txt", &on)?;
                rec.write("addons/amxmodx/configs/plugins-gmaddons.ini", &plugins)?;
            }
        }
    }
    run_step(job, &format!("{g}/core-bots"), || core::bot_styles(rec, ctx, g))?;
    run_step(job, &format!("{g}/core-keys"), || core::binds(rec))?;
    // the fun maps and the most popular ones (only what isn't there yet is fetched)
    if has("core-funmaps") {
        run_step(job, &format!("{g}/core-funmaps"), || {
            if let Some(comp) = std::fs::read_to_string(ctx.res.join("catalog").join("funmaps.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
                components::maps(rec, ctx, &comp, 0.0, 1.0);
            }
            Ok(())
        })?;
    }
    // (the game keeps an always-on plugin's last build when the new one didn't build: not up to
    // date, so it's offered again)
    let old = core::always_on_failed(&failed);
    rec.done("core", core_version(ctx.res, &old))?;
    if !old.is_empty() {
        ctx.progress.note(&crate::i18n::Msg::new("setup.pluginsNotUpdated", "Loner-Strike's plugins aren't all up to date: these didn't build, so the game keeps the versions it had: {{plugins}}. Update again to retry.").arg("plugins", &old.join(", ")).en());
    }
    // the Admins page's people in users.ini again (as at app start)
    crate::admins::sync_users_file(&rec.game);
    Ok(old.is_empty())
}

/// What "core" is noted as: this version, or no version (so it counts as outdated) when always-on
/// plugins didn't build (`failed`).
fn core_version(res: &Path, failed: &[String]) -> Value {
    if failed.is_empty() {
        json!(shipped_version(res, "core"))
    } else {
        json!("")
    }
}

/// The maps some of a server's parts come with, once those are in (setup prepared them in a copy,
/// without its maps). A map that can't be had is only missing.
pub fn component_maps(install: &Install, res: &Path, game: &str, parts: &[String], store: Arc<MapStore>) {
    struct Silent;
    impl Progress for Silent {
        fn detail(&self, _: &str) {}
        fn fraction(&self, _: f64) {}
        fn note(&self, _: &str) {}
    }
    let Ok(catalog) = components::load_catalog(res) else { return };
    let Ok(mut rec) = open_record(install, game) else { return };
    let ctx = Ctx { install, res, progress: &Silent, store: Some(store) };
    let mut any = false;
    for c in catalog.iter().filter(|c| c["id"].as_str().is_some_and(|id| parts.iter().any(|p| p == id)) && c["maps"].is_array()) {
        components::maps(&mut rec, &ctx, c, 0.0, 1.0);
        any = true;
    }
    if any {
        let _ = rec.save();
    }
}

/// Runs an install plan on this thread, reporting to job.
pub fn run_install(job: &Job, plan: &InstallPlan, res: &Path, store: Option<Arc<MapStore>>) {
    let ctx = Ctx { install: &plan.install, res, progress: job, store };
    // (the player's own game opened meanwhile: each step waits for it to close)
    WATCH_GAME.store(!plan.install.dedicated && !cfg!(test), std::sync::atomic::Ordering::Relaxed);
    let r = plan.games.iter().try_for_each(|g| install_game(job, plan, &ctx, g).map(|_| ()));
    WATCH_GAME.store(false, std::sync::atomic::Ordering::Relaxed);
    // (the player's game set up: its bots' ready-made navs now, not at the next six-hourly run; H3)
    if !plan.install.dedicated {
        crate::navpack::kick();
    }
    match r {
        Ok(()) => job.complete(),
        Err(e) => job.fail(&e),
    }
}

// ---- uninstalling ---------------------------------------------------------------------

pub struct UninstallPlan {
    pub install: Install,
    pub games: Vec<String>,
    /// None: everything
    pub components: Option<Vec<String>>,
    pub catalog: Vec<Value>,
    steps: Vec<Step>,
}

pub fn plan_uninstall(install: Install, games: &[String], components: Option<Vec<String>>, res: &Path) -> Result<UninstallPlan, String> {
    let games: Vec<String> = GAMES.iter().map(|(g, _)| g.to_string()).filter(|g| games.contains(g) && install.games.contains(g)).collect();
    if games.is_empty() {
        return Err(crate::i18n::Msg::new("setup.pickGameRemoveLoner", "Pick a game to remove Loner-Strike from.").en().into());
    }
    let catalog = components::load_catalog(res)?;
    // removing the foundation or core means removing everything
    let components = components.filter(|c| !c.iter().any(|id| id == "foundation" || id == "core"));
    let name_of = |id: &str| {
        catalog.iter().find(|c| c["id"].as_str() == Some(id)).and_then(|c| c["name"].as_str()).unwrap_or(id).to_string()
    };
    let mut steps = Vec::new();
    for g in &games {
        let rec = open_record(&install, g)?;
        match &components {
            None => {
                if rec.data.files.is_empty() {
                    continue;
                }
                steps.push(step(g, "remove", "Removing Loner-Strike and putting back the original files", 2.0));
                if !rec.all_map_mods().is_empty() {
                    steps.push(step(g, "maps", "Removing the maps that came with the modes", 1.0));
                }
            }
            Some(ids) => {
                let mut any = false;
                for id in ids {
                    let owned = rec.installed(id) || rec.data.files.values().any(|f| f.owners().contains(id));
                    if owned {
                        any = true;
                        steps.push(step(g, &format!("remove-{id}"), format!("Removing {}", name_of(id)), 1.0));
                    }
                }
                if any && rec.installed("core") {
                    steps.push(step(g, "core-configs", "Updating the game modes", 0.3));
                }
            }
        }
    }
    Ok(UninstallPlan { install, games, components, catalog, steps })
}

fn remove_maps(store: &Option<Arc<MapStore>>, mods: &[i64]) -> usize {
    let Some(store) = store else { return 0 };
    mods.iter().filter(|m| store.uninstall(**m).is_ok()).count()
}

/// Files Loner-Strike writes in a game folder while it's in use, outside the record: the health
/// check's liblist.gam backups (liblist.gam.steam-<stamp>, made when Steam had reset it) and the
/// bot brain's crash and watchdog logs; and the auto radar's radars (autoradar::remove_all, also the
/// ones made before the record noted them). Removed on a full uninstall; returns how many.
pub(crate) fn remove_leftovers(game_dir: &Path) -> usize {
    let radars = crate::tools::autoradar::remove_all(game_dir);
    let Ok(rd) = std::fs::read_dir(game_dir) else { return radars };
    radars + rd.flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name == "ls_crash.log"
                || name == "ls_watchdog.log"
                || name.strip_prefix("liblist.gam.steam-").is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit() || c == '-'))
        })
        .filter(|e| std::fs::remove_file(e.path()).is_ok())
        .count()
}

fn uninstall_game(job: &Job, plan: &UninstallPlan, ctx: &Ctx, g: &str) -> Result<(), String> {
    let has = |id: &str| plan.steps.iter().any(|s| s.id == format!("{g}/{id}"));
    let mut rec = open_record(&plan.install, g)?;
    match &plan.components {
        None => {
            if !has("remove") {
                return Ok(());
            }
            let maps = rec.all_map_mods();
            // (asked before the record goes: whether AMX Mod X was put in fresh, so its folder is ours;
            // kept for Remove everything, which takes its run-time files then: record::remove_runtime)
            record::note_amxx_at_removal(&plan.install.hl.join(g), rec.amxx_ours());
            run_step(job, &format!("{g}/remove"), || {
                rec.uninstall(None)?;
                remove_leftovers(&plan.install.hl.join(g));
                // what can't be told apart from the player's own stays, and is named (the owner's rule;
                // AMX Mod X's stats and the plugins' data are kept on purpose by this removal)
                let left: Vec<String> = record::maybe_yours_res(&plan.install.hl.join(g)).into_iter().map(|rel| format!("{g}/{rel}")).collect();
                if let Some(text) = left_in_place_note(&left) {
                    job.view.lock().unwrap().notes.push(text);
                }
                // (the game's own files 1.1.0's nav pack wrote over without keeping them: Steam's to put back)
                if let Some(text) = verify_note(&plan.install.hl.join(g), g) {
                    job.view.lock().unwrap().notes.push(text);
                }
                // what the Game Mode Menu and the admin list write themselves, outside the
                // record (left in place only when AMX Mod X was the player's own)
                let configs = plan.install.hl.join(g).join("addons/amxmodx/configs");
                for f in ["plugins-gamemode.ini", "plugins-gmaddons.ini"] {
                    let _ = std::fs::remove_file(configs.join(f));
                }
                let users = configs.join("users.ini");
                if let Ok(text) = crate::sys::read_latin1(&users) {
                    let stripped = crate::admins::strip_users(&text);
                    if stripped != text {
                        let _ = crate::sys::write_latin1(&users, &stripped);
                    }
                }
                Ok(())
            })?;
            if has("maps") {
                job.start(&format!("{g}/maps"));
                let n = remove_maps(&ctx.store, &maps);
                job.finish(&format!("{g}/maps"), Some(&crate::i18n::Msg::plural("setup.removedMapDownloads", "Removed {{count}} map download", "Removed {{count}} map downloads").count(n).en()));
            }
            // (a record left behind because a file couldn't be put back forgets the removed
            // maps, or a later setup would take them as ones the player removed and skip them)
            if has("maps") {
                if let Ok(mut left) = open_record(&plan.install, g) {
                    if !left.data.maps.is_empty() || left.data.extra.contains_key("maps_checked") {
                        left.data.maps.clear();
                        left.data.extra.remove("maps_checked");
                        let _ = left.save();
                    }
                }
            }
        }
        Some(ids) => {
            for id in ids {
                if !has(&format!("remove-{id}")) {
                    continue;
                }
                run_step(job, &format!("{g}/remove-{id}"), || {
                    let maps = rec.map_mods(id);
                    rec.uninstall(Some(std::slice::from_ref(id)))?;
                    if !maps.is_empty() {
                        ctx.progress.detail("Removing the maps that came with it");
                        remove_maps(&ctx.store, &maps);
                        rec.data.maps.remove(id);
                        rec.save()?;
                    }
                    Ok(())
                })?;
            }
            if has("core-configs") {
                let (modes, addons) = menu_contents(&rec, &plan.catalog);
                let version = rec.data.components.get("core").and_then(|c| c.get("version").cloned()).unwrap_or(json!(1));
                rec.begin("core");
                run_step(job, &format!("{g}/core-configs"), || core::configs(&mut rec, ctx, &modes, &addons))?;
                rec.done("core", version)?;
            }
        }
    }
    Ok(())
}

/// After a full removal: what was left in place because it may be the player's (record::maybe_yours),
/// in a sentence for the removal's summary; None when there's nothing.
pub fn left_in_place_note(left: &[String]) -> Option<String> {
    (!left.is_empty()).then(|| {
        let shown: Vec<&str> = left.iter().take(8).map(String::as_str).collect();
        let more = if left.len() > shown.len() { format!(" (+{})", left.len() - shown.len()) } else { String::new() };
        crate::i18n::Msg::new("setup.leftInPlaceMaybeYours", "Left in place, may be yours: {{files}}{{more}}").arg("files", shown.join(", ")).arg("more", more).en().into()
    })
}

/// After a full removal: how many of the game's own files only Steam's Verify integrity of game
/// files can put back (the ones 1.1.0's nav pack wrote over without keeping a copy), in a sentence
/// for the player; None when there are none.
pub fn verify_note(game_dir: &Path, game: &str) -> Option<String> {
    let n = crate::navpack::unnoted(game_dir).stock.len();
    (n > 0).then(|| {
        crate::i18n::Msg::plural("setup.verifyPutsBack", "Steam's Verify integrity of game files will put back {{count}} of {{game}}'s own files.", "Steam's Verify integrity of game files will put back {{count}} of {{game}}'s own files.").count(n).arg("game", game_name(game)).en().into()
    })
}

pub fn run_uninstall(job: &Job, plan: &UninstallPlan, res: &Path, store: Option<Arc<MapStore>>) {
    let ctx = Ctx { install: &plan.install, res, progress: job, store };
    for g in &plan.games {
        if let Err(e) = uninstall_game(job, plan, &ctx, g) {
            job.fail(&e);
            return;
        }
    }
    job.complete();
}

// ---- the one job at a time ---------------------------------------------------------------

static CURRENT: Mutex<Option<Arc<Job>>> = Mutex::new(None);

pub fn current() -> JobView {
    CURRENT.lock().unwrap().as_ref().map(|j| j.view()).unwrap_or_else(JobView::idle)
}

/// The running job when it's one the app started by itself that gives the slot up to one the host
/// starts (an automatic map copy, mapcopy.rs: STAB L2): its id and what stops it
static GIVES_WAY: Mutex<Option<(String, fn())>> = Mutex::new(None);
/// How long a job the host starts waits for one that gives way to stop (it stops between maps)
const GIVE_WAY_WAIT: std::time::Duration = std::time::Duration::from_secs(15);

fn busy_message() -> String {
    crate::i18n::Msg::new("setup.setupAlreadyWorkingSomething", "Setup is already working on something. Wait for it to finish.").en().into()
}

fn begin(kind: &str, steps: Vec<Step>) -> Result<Arc<Job>, String> {
    begin_as(kind, steps, None, || {})
}

/// The slot for a new job. `gives_way`: it's one the app starts by itself, which a job the host
/// starts may stop (that one waits up to GIVE_WAY_WAIT for it to end); one that gives way never
/// stops another. `started` runs once it has the slot, still holding it (nothing sees the job before).
/// (The caller is on a blocking thread: setup's starts all are.)
fn begin_as(kind: &str, steps: Vec<Step>, gives_way: Option<fn()>, started: impl FnOnce()) -> Result<Arc<Job>, String> {
    let until = std::time::Instant::now() + GIVE_WAY_WAIT;
    let mut asked = false;
    let (mut steps, mut started) = (Some(steps), Some(started));
    loop {
        {
            let mut cur = CURRENT.lock().unwrap();
            let running = cur.as_ref().map(|j| j.view()).filter(|v| v.state == "running");
            let Some(now) = running else {
                let job = Job::new(kind, steps.take().unwrap_or_default());
                *GIVES_WAY.lock().unwrap_or_else(|e| e.into_inner()) = gives_way.map(|stop| (job.view().id, stop));
                if let Some(f) = started.take() {
                    f();
                }
                *cur = Some(job.clone());
                return Ok(job);
            };
            let stop = GIVES_WAY.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|(id, _)| *id == now.id).map(|(_, stop)| *stop);
            match stop {
                Some(stop) if gives_way.is_none() && std::time::Instant::now() < until => {
                    if !asked {
                        stop();
                        asked = true;
                    }
                }
                _ => return Err(busy_message()),
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// Runs a job on its own thread. A panic fails the job instead of leaving it
/// "running" forever (which would block every later install).
fn spawn_job(job: Arc<Job>, f: impl FnOnce(&Job) + Send + 'static) {
    std::thread::spawn(move || {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&job))).is_err() && job.view().state == "running" {
            job.fail("Something went wrong inside setup. Try again, and copy the diagnostics from Settings if it keeps happening.");
        }
    });
}

/// The setup done screen's "Use Loner-Strike's": Loner-Strike's ReGameDLL in place of another
/// one setup kept, the old one backed up (QA4-CORE F4). Waits for the download (cached by setup).
pub fn use_our_brain(install: &Install, res: &Path, game: &str) -> Result<String, String> {
    struct Silent;
    impl Progress for Silent {
        fn detail(&self, _: &str) {}
        fn fraction(&self, _: f64) {}
        fn note(&self, _: &str) {}
    }
    if !GAMES.iter().any(|(g, _)| *g == game) || !install.hl.join(game).join("liblist.gam").is_file() {
        return Err(crate::i18n::Msg::new("setup.gameIsntHalfLife", "That game isn't in this Half-Life folder.").en().into());
    }
    let mut rec = open_record(install, game)?;
    let ctx = Ctx { install, res, progress: &Silent, store: None };
    let tmp = TempDir::new()?;
    foundation::use_our_brain(&mut rec, &ctx, &tmp)?;
    Ok(format!("{} now has Loner-Strike's bot brain. The old ReGameDLL is backed up: Settings › Setup can put it back by removing Loner-Strike.", game_name(game)))
}

/// Puts Loner-Strike's own bot files (BotProfile.db, BotChatter.db) in place of a bot pack's in
/// CS 1.6 (foundation::foreign_bots): the pack's are backed up first.
pub fn use_our_bot_files(install: &Install, res: &Path, game: &str) -> Result<String, String> {
    struct Silent;
    impl Progress for Silent {
        fn detail(&self, _: &str) {}
        fn fraction(&self, _: f64) {}
        fn note(&self, _: &str) {}
    }
    if !GAMES.iter().any(|(g, _)| *g == game) || !install.hl.join(game).join("liblist.gam").is_file() {
        return Err(crate::i18n::Msg::new("setup.gameIsntHalfLife", "That game isn't in this Half-Life folder.").en().into());
    }
    let mut rec = open_record(install, game)?;
    if !rec.installed("core") {
        return Err(crate::i18n::Msg::new("setup.botFilesNotSetUp", "Loner-Strike isn't set up in this game yet.").en());
    }
    let ctx = Ctx { install, res, progress: &Silent, store: None };
    core::use_our_bot_files(&mut rec, &ctx, game)?;
    Ok(crate::i18n::Msg::new("setup.botFilesBack", "{{game}} has Loner-Strike's bot files again. The other ones are backed up: removing Loner-Strike puts them back.").arg("game", game_name(game)).en())
}

/// Starts an install in the background. Returns the job id.
pub fn start_install(plan: InstallPlan, res: PathBuf, store: Option<Arc<MapStore>>) -> Result<String, String> {
    let job = begin("install", plan.steps.clone())?;
    let id = job.view().id;
    // (the player's game: noted until the job ends, so a setup the app was closed or killed in the
    // middle of is said at the next start; a server's folder has its own update journal)
    let note = (!plan.install.dedicated).then(|| unfinished_note(&plan));
    if let Some(n) = &note {
        let _ = note_unfinished(n);
    }
    spawn_job(job, move |job| {
        run_install(job, &plan, &res, store);
        if note.is_some() {
            clear_unfinished();
        }
    });
    Ok(id)
}

// ---- a setup that didn't finish --------------------------------------------------------

/// What a setup of the player's game was doing when it started: written as it starts, removed as
/// it ends (done or failed: the player saw how it ended). Still there at the next start means the
/// app was closed or killed in the middle (r62 Windows bench, finding 8: killed at "Installing
/// Parachute", 32%, the next start said nothing). The game is left consistent (each part's files
/// go in before its record says so), so the app offers to finish it, or Repair.
fn unfinished_path() -> PathBuf {
    crate::sys::app_dir().join("setup-unfinished.json")
}

fn unfinished_note(plan: &InstallPlan) -> Value {
    json!({
        "hl": plan.install.hl.to_string_lossy(),
        "games": plan.games,
        "components": plan.components.iter().filter_map(|c| c["id"].as_str()).collect::<Vec<_>>(),
        "started": crate::sys::now() as i64,
    })
}

fn note_unfinished(note: &Value) -> Result<(), String> {
    let p = unfinished_path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, serde_json::to_string_pretty(note).unwrap_or_default()).map_err(|e| e.to_string())
}

pub fn clear_unfinished() {
    let _ = std::fs::remove_file(unfinished_path());
}

/// The setup of the player's game that didn't finish last time, while none is running now: {hl,
/// games, components, started}, the way to start it again with POST /api/setup/install.
pub fn unfinished() -> Option<Value> {
    if current().state == "running" {
        return None;
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(unfinished_path()).ok()?).ok()?;
    (v["hl"].is_string() && v["games"].is_array()).then_some(v)
}

pub fn start_uninstall(plan: UninstallPlan, res: PathBuf, store: Option<Arc<MapStore>>) -> Result<String, String> {
    let job = begin("uninstall", plan.steps.clone())?;
    let id = job.view().id;
    spawn_job(job, move |job| run_uninstall(job, &plan, &res, store));
    Ok(id)
}

/// A full removal run on the caller's thread, outside the one-job slot: the Windows uninstaller's
/// cleanup (uninstall.rs), a process of its own with nothing else running. Err: how it ended.
pub fn uninstall_now(plan: UninstallPlan, res: &Path, store: Option<Arc<MapStore>>) -> Result<(), String> {
    let job = Job::new("uninstall", plan.steps.clone());
    run_uninstall(&job, &plan, res, store);
    let v = job.view();
    match v.state.as_str() {
        "done" => Ok(()),
        _ => Err(v.error.unwrap_or_else(|| "it stopped".into())),
    }
}

/// A job that runs on the caller's thread (tests).
#[cfg(test)]
pub fn job_for_test(kind: &str, steps: &[Step]) -> Arc<Job> {
    Job::new(kind, steps.to_vec())
}

#[cfg(test)]
impl Job {
    pub fn set_game_for_test(&self, game: &str) {
        self.view.lock().unwrap().game = Some(game.into());
    }
}

#[cfg(test)]
impl InstallPlan {
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }
}
#[cfg(test)]
impl UninstallPlan {
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }
}

// ---- dedicated servers (servers.rs) ---------------------------------------------------------

pub fn server_step(game: &str, id: &str, label: impl Into<String>, weight: f64) -> Step {
    step(game, id, label, weight)
}

/// Runs f as the one setup job (its steps show in the same progress view).
pub fn start_job(kind: &str, steps: Vec<Step>, f: impl FnOnce(&Job) -> Result<(), String> + Send + 'static) -> Result<String, String> {
    start_job_for(kind, None, steps, f)
}

/// start_job for one server (its id goes with the job, so only that server shows it).
pub fn start_job_for(kind: &str, server: Option<&str>, steps: Vec<Step>, f: impl FnOnce(&Job) -> Result<(), String> + Send + 'static) -> Result<String, String> {
    start_job_as(kind, server, steps, None, || {}, f)
}

/// start_job_for with `gives_way` (begin_as: a job the app starts by itself, which a job the host
/// starts may stop), and `started`, run once the job has the slot, before it runs (never when
/// it didn't get it: STAB L1, a copy that couldn't start never undoes a Stop pressed on another).
pub fn start_job_as(kind: &str, server: Option<&str>, steps: Vec<Step>, gives_way: Option<fn()>, started: impl FnOnce(), f: impl FnOnce(&Job) -> Result<(), String> + Send + 'static) -> Result<String, String> {
    let job = begin_as(kind, steps, gives_way, started)?;
    job.view.lock().unwrap().server = server.map(String::from);
    let id = job.view().id;
    spawn_job(job, move |job| match f(job) {
        Ok(()) => job.complete(),
        Err(e) => job.fail(&e),
    });
    Ok(id)
}

impl Job {
    /// Runs one step of a custom job ("<game>/<id>").
    pub fn run<T>(&self, id: &str, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        run_step(self, id, f)
    }

    /// Renames a step while it runs ("Copying de_cbble to Alone Together (2 of 5)").
    pub fn relabel(&self, id: &str, label: impl Into<String>) {
        let mut v = self.view.lock().unwrap();
        if let Some(s) = v.steps.iter_mut().find(|s| s.id == id) {
            s.label = label.into();
        }
    }

    /// Adds steps before the step `id` once it's known what they'll be.
    pub fn insert_before(&self, id: &str, steps: Vec<Step>) {
        let mut v = self.view.lock().unwrap();
        let at = v.steps.iter().position(|s| s.id == id).unwrap_or(v.steps.len());
        v.steps.splice(at..at, steps);
        Self::recompute(&mut v);
    }
}

impl InstallPlan {
    pub fn step_list(&self) -> Vec<Step> {
        self.steps.clone()
    }
}

/// Runs an install plan as part of a bigger job (no complete() at the end).
pub fn install_into(job: &Job, plan: &InstallPlan, res: &Path, store: Option<Arc<MapStore>>) -> Result<(), String> {
    let ctx = Ctx { install: &plan.install, res, progress: job, store };
    WATCH_GAME.store(!plan.install.dedicated && !cfg!(test), std::sync::atomic::Ordering::Relaxed);
    let r = (|| {
        for g in &plan.games {
            // its plugins read the secret files' .ini names now: the old .txt/.json ones moved
            // (not while one of them is still an older build)
            if install_game(job, plan, &ctx, g)? {
                crate::gamesecrets::migrate(&plan.install.hl.join(g).join("addons/amxmodx/data/gamemodes"));
            }
        }
        Ok(())
    })();
    WATCH_GAME.store(false, std::sync::atomic::Ordering::Relaxed);
    r
}

#[cfg(test)]
mod wait_tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn setup_pauses_while_the_game_runs() {
        // closed: goes straight on
        assert!(wait_for_closed_game(|| false, |_| panic!("no note"), || panic!("no pause"), 5).is_ok());
        // closed after three looks: the note, then on
        let looks = Cell::new(0);
        let notes = RefCell::new(vec![]);
        let r = wait_for_closed_game(|| { looks.set(looks.get() + 1); looks.get() < 4 }, |t| notes.borrow_mut().push(t.to_string()), || {}, 10);
        assert!(r.is_ok());
        assert_eq!(notes.borrow().first().map(String::as_str), Some(WAIT_FOR_GAME));
        // never closed: the plain message with Retry
        assert_eq!(wait_for_closed_game(|| true, |_| {}, || {}, 3).unwrap_err(), STILL_OPEN);
    }
}

/// Tests that hold setup's one job slot take turns (setup's other tests never use it)
#[cfg(test)]
pub static SLOT_TEST: Mutex<()> = Mutex::new(());

/// Until the slot is free again (a test's job ended), 20 s at most; then no job at all, as the
/// other tests expect it (setup_api's sees "idle", not the test job's "done")
#[cfg(test)]
pub fn wait_idle_for_test() {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while current().state == "running" && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_ne!(current().state, "running", "a test's job didn't end");
    *CURRENT.lock().unwrap() = None;
    *GIVES_WAY.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[cfg(test)]
mod unfinished_tests {
    use super::*;

    /// r62 finding 8: a setup noted as it starts and never cleared (the app killed in the middle)
    /// is there at the next start, with what to run again; cleared, it's gone; and while a job runs
    /// it isn't said (it's this session's own).
    #[test]
    fn a_setup_the_app_was_killed_in_is_said_at_the_next_start() {
        let _ = std::fs::remove_file(unfinished_path());
        assert!(unfinished().is_none());
        let note = json!({"hl": "C:\\Games\\Half-Life", "games": ["cstrike"], "components": ["mode-zombie", "addon-parachute"], "started": 1});
        note_unfinished(&note).unwrap();
        // (the slot shared with other tests' jobs: none of ours runs)
        if current().state != "running" {
            let u = unfinished().unwrap();
            assert_eq!(u["games"], json!(["cstrike"]));
            assert_eq!(u["components"], json!(["mode-zombie", "addon-parachute"]));
        }
        clear_unfinished();
        assert!(unfinished().is_none());
        // a damaged note is no note
        std::fs::write(unfinished_path(), "{not json").unwrap();
        assert!(unfinished().is_none());
        clear_unfinished();
    }
}

#[cfg(test)]
mod slot_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    static STOPPED: AtomicBool = AtomicBool::new(false);
    fn stop_it() {
        STOPPED.store(true, Ordering::SeqCst);
    }

    /// STAB L2: a job the app starts by itself (an automatic map copy) gives the slot up to one the
    /// host starts: it's asked to stop, and the host's job goes once it has. One that gives way
    /// never takes the slot from the host's, and STAB L1: `started` runs only for the job that got it.
    #[test]
    fn a_background_job_gives_way_to_the_hosts() {
        let _turn = SLOT_TEST.lock().unwrap_or_else(|e| e.into_inner());
        wait_idle_for_test();
        STOPPED.store(false, Ordering::SeqCst);
        let ran = std::sync::Arc::new(AtomicUsize::new(0));
        let r2 = ran.clone();
        start_job_as("test-auto", None, vec![], Some(stop_it), move || { r2.fetch_add(1, Ordering::SeqCst); }, |_| {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while !STOPPED.load(Ordering::SeqCst) && std::time::Instant::now() < until {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(ran.load(Ordering::SeqCst), 1);
        // the host's install: waits for the background job to stop, then has the slot
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let host = start_job_for("test-host", None, vec![], move |_| {
            let _ = rx.recv_timeout(std::time::Duration::from_secs(10));
            Ok(())
        });
        assert!(host.is_ok(), "{host:?}");
        assert!(STOPPED.load(Ordering::SeqCst), "the background job was asked to stop");
        assert_eq!(current().kind, "test-host");
        // a background job while the host's runs: refused at once, and its `started` never runs
        let r3 = ran.clone();
        let t = std::time::Instant::now();
        let auto = start_job_as("test-auto", None, vec![], Some(stop_it), move || { r3.fetch_add(1, Ordering::SeqCst); }, |_| Ok(()));
        assert!(auto.is_err() && t.elapsed() < std::time::Duration::from_secs(2));
        assert_eq!(ran.load(Ordering::SeqCst), 1, "started ran only for the job that got the slot");
        // and another of the host's while the host's runs: refused as before (nothing to stop)
        assert!(start_job_for("test-host2", None, vec![], |_| Ok(())).is_err());
        drop(tx);
        wait_idle_for_test();
    }
}

// ---- test helpers ------------------------------------------------------------------------

/// Runs python3 -I -c script and returns its stdout, or None if Python isn't available
/// (comparison tests then skip). LS_PYTHON names the interpreter where python3 isn't it (Windows: the
/// Microsoft Store's python3 is a stub that only offers to install Python, and is taken as none)
#[cfg(test)]
pub fn test_python(script: &str) -> Option<String> {
    let exe = std::env::var("LS_PYTHON").ok().filter(|p| !p.is_empty()).unwrap_or_else(|| "python3".into());
    let out = crate::sys::host_command(&exe).arg("-c").arg(script).output().ok()?;
    if !out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Microsoft Store") {
        return None;
    }
    if !out.status.success() {
        panic!("python failed: {}", String::from_utf8_lossy(&out.stderr));
    }
    Some(out.stdout.iter().map(|&b| b as char).collect())
}

#[cfg(test)]
pub fn py_repr_float(f: f64) -> String {
    format!("{f:?}")
}

#[cfg(test)]
mod tests;
