//! Get maps: browse GameBanana's Counter-Strike 1.6 maps and install them.
//!
//! Only map content is copied into the game (the map, its textures, models, sounds,
//! sprites, sky and radar images). Anything that could run code or change settings
//! is skipped, and files you already have are never replaced. Each install is
//! recorded in installed_maps.json so it can be uninstalled cleanly.

use crate::archive::{self, MAX_UNPACKED};
use crate::content::{self, Section};
use crate::sys;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

const API: &str = "https://gamebanana.com/apiv11";
pub const MAPS_CATEGORY: i64 = 5474; // Counter-Strike 1.6 > Maps
/// Maps nobody had a picture for (the name changes when the search gets better, so
/// earlier misses get another try)
pub const MISS_FILE: &str = "not_found_v3.json";
/// Marks that pictures found by older, looser searches were cleared (see forget_old_lookups)
const LOOKUPS_CLEARED: &str = "lookups_v3";
const MISS_DAYS: f64 = 7.0;
/// Words a map page's title may have around the map's name ("aim_map (CS 1.6)")
const TITLE_TAGS: &[&str] = &["cs", "16", "cs16", "cz", "czero", "condition", "zero", "counterstrike", "map", "final", "fixed", "remake"];
/// Result pages read when looking for a map's picture (50 a page)
const SHOT_PAGES: i64 = 4;
const PER_PAGE: i64 = 24;
const MAX_DOWNLOAD: u64 = 1536 * 1024 * 1024;
const USER_AGENT: &str = "LonerStrike/1.0 (local map browser)";
const DOWNLOAD_HOSTS: &[&str] = &["gamebanana.com", "files.gamebanana.com"];
/// Loner-Strike's own download server, where the era and surf maps' backup copies are (`Mirrored`)
const MIRROR_HOSTS: &[&str] = &["dl.lonerstrike.com"];

/// Where the store downloads from: GameBanana's API and file downloads, the hosts a GameBanana
/// download may end up on, the hosts a backup copy may come from, and the waits before asking
/// again. Always GameBanana and dl.lonerstrike.com in the app; tests point it at a stand-in server.
#[derive(Debug, Clone)]
pub(crate) struct Sources {
    pub api: String,
    pub dl: String,
    pub gb_hosts: Vec<String>,
    pub mirror_hosts: Vec<String>,
    pub waits: Vec<Duration>,
}

impl Default for Sources {
    fn default() -> Self {
        Sources {
            api: API.into(),
            dl: "https://gamebanana.com/dl".into(),
            gb_hosts: DOWNLOAD_HOSTS.iter().map(|h| h.to_string()).collect(),
            mirror_hosts: MIRROR_HOSTS.iter().map(|h| h.to_string()).collect(),
            waits: RETRY_WAITS.to_vec(),
        }
    }
}

/// A GameBanana file Loner-Strike keeps a backup copy of: the era and surf maps (catalog/funmaps.json, an
/// entry with "mirror"). The copy is GameBanana's file unchanged, on Loner-Strike's download
/// server, with a README crediting its authors. GameBanana comes first; the copy is used only
/// when GameBanana can't send that file (down, unreachable, the file removed, or a different file
/// now). Either way the file has to be this one: its SHA-256 (and size) must match.
#[derive(Debug, Clone, PartialEq)]
pub struct Mirrored {
    pub mod_id: i64,
    pub file_id: i64,
    pub maps: Vec<String>,
    /// the backup copy's address and GameBanana's file name for it
    pub url: String,
    pub file: String,
    pub size: u64,
    pub sha256: String,
    /// who made the map (shown as the download's author) and the full credits (shown as its
    /// credits, whichever way it came): the catalog's, which name every author even where the
    /// GameBanana page doesn't
    pub by: String,
    pub uploader: String,
    pub credits: Value,
    pub license: String,
}

impl Mirrored {
    /// The GameBanana page this file is from
    pub fn page(&self) -> String {
        format!("https://gamebanana.com/mods/{}", self.mod_id)
    }

    /// What the install keeps when GameBanana's page couldn't be read (only the copy came): the
    /// page's name, address and terms, from the catalog
    fn page_info(&self, kind: &str) -> Value {
        let name = self.maps.first().cloned().unwrap_or_else(|| self.file.clone());
        let page = json!({"_sName": name, "_aSubmitter": {"_sName": self.uploader}, "_sLicense": self.license});
        json!({"name": name, "author": self.uploader, "url": self.page(), "images": [], "licence": crate::tools::credits::rights_of(&page, kind, self.mod_id)})
    }

    /// The install's info with the catalog's credit: the map's author, and every author in its credits
    fn credited(&self, mut info: Value) -> Value {
        let (mut author, mut terms) = (info["author"].take(), info["licence"].take());
        self.credit(&mut author, &mut terms, || json!({}));
        info["author"] = author;
        info["licence"] = terms;
        info
    }

    /// The one rule for the catalog's credit, at install (`credited`) and on a map installed
    /// before the catalog named every author (`credit_records`): `author` becomes the map's
    /// author and `terms` (made by `fresh` when there are none) get the catalog's credits. True
    /// when that changed something. (A catalog entry without them changes nothing.)
    fn credit(&self, author: &mut Value, terms: &mut Value, fresh: impl FnOnce() -> Value) -> bool {
        let mut changed = false;
        if !self.by.is_empty() && author.as_str() != Some(self.by.as_str()) {
            *author = json!(self.by);
            changed = true;
        }
        if self.credits.is_array() {
            if !terms.is_object() {
                *terms = fresh();
                changed = true;
            }
            if terms["credits"] != self.credits {
                terms["credits"] = self.credits.clone();
                changed = true;
            }
        }
        changed
    }
}

/// Install records (installed_maps.json: GameBanana id -> record) with the catalog's credit on
/// every era map (`mirrors`). Maps installed before the catalog named every author (1.1.0, or
/// before this build) were recorded with GameBanana's uploader as the author and without the
/// full credits; this puts the map's real author and every credit on them, the same rule as a
/// fresh install (`Mirrored::credit`). True when a record changed.
pub(crate) fn credit_records(mirrors: &[Mirrored], rec: &mut Map<String, Value>) -> bool {
    let mut changed = false;
    for m in mirrors {
        let Some(r) = rec.get_mut(&m.mod_id.to_string()).filter(|r| r.is_object()) else { continue };
        let (mut author, mut terms) = (r["author"].clone(), r["rights"].clone());
        // (an install from before the terms were kept: the page's name, address and terms from the catalog)
        if m.credit(&mut author, &mut terms, || m.page_info(content::section("maps").map_or("Mod", |s| s.kind))["licence"].clone()) {
            r["author"] = author;
            r["rights"] = terms;
            changed = true;
        }
    }
    changed
}

/// The backup copies a catalog lists (an entry with "mirror"; one that's incomplete is left out)
pub fn mirrors_in(catalog: &Value) -> Vec<Mirrored> {
    let s = |v: &Value| v.as_str().unwrap_or_default().to_string();
    catalog["maps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let m = &e["mirror"];
            let sha = s(&m["sha256"]).to_lowercase();
            let ok = sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()) && m["url"].as_str().is_some_and(|u| u.starts_with("https://") || cfg!(test));
            ok.then(|| Mirrored {
                mod_id: e["mod"].as_i64().unwrap_or(0),
                file_id: e["file"].as_i64().unwrap_or(0),
                maps: e["maps"].as_array().into_iter().flatten().map(s).collect(),
                url: s(&m["url"]),
                file: s(&m["file"]),
                size: m["size"].as_u64().unwrap_or(0),
                sha256: sha,
                by: s(&e["by"]),
                uploader: s(&e["uploader"]),
                credits: e["credits"].clone(),
                license: s(&m["license"]),
            })
        })
        .filter(|m| m.mod_id > 0 && m.file_id > 0 && m.size > 0 && !m.file.is_empty())
        .collect()
}

/// The backup copies this app knows: the funmaps catalog it's built with (the same one setup reads)
pub fn mirrored_files() -> &'static [Mirrored] {
    static M: OnceLock<Vec<Mirrored>> = OnceLock::new();
    M.get_or_init(|| serde_json::from_str(include_str!("../../../catalog/funmaps.json")).map(|c| mirrors_in(&c)).unwrap_or_default())
}

/// GameBanana map types, in the order the panel shows them
pub const CATEGORIES: &[(i64, &str)] = &[
    (5474, "All maps"), (5484, "Bomb defusal"), (5493, "Hostage rescue"), (5483, "Deathmatch"),
    (5488, "Zombie"), (5510, "Zombie escape"), (5503, "Gun Game"), (5501, "Surf"), (5521, "Scout"),
    (5486, "AWP"), (5497, "Aim"), (5485, "Fight yard"), (5502, "Knife"), (5507, "Bunny hop"),
    (5504, "Climb"), (5492, "Deathrun"), (5517, "Death Race"), (5489, "Jailbreak"), (5491, "Soccer Jam"),
    (5495, "Hide and seek"), (5513, "Vehicles"), (5496, "Fun"), (5506, "Map packs"),
];

fn sort_key(sort: &str) -> &'static str {
    match sort {
        "new" => "Generic_Newest",
        "liked" => "Generic_MostLiked",
        _ => "Generic_MostDownloaded",
    }
}

#[derive(Debug)]
pub enum StoreError {
    /// Something about the request or the download (HTTP 400 / job message)
    Bad(String),
    /// GameBanana couldn't be reached (HTTP 502)
    Net,
}

impl StoreError {
    pub fn message(&self) -> String {
        match self {
            StoreError::Bad(m) => m.clone(),
            StoreError::Net => crate::i18n::Msg::new("tools.community.couldntReachGamebananaCheck", "Couldn't reach GameBanana. Check your internet connection.").en(),
        }
    }
}

/// Waits before asking GameBanana again after a reply that was empty, cut off or "slow
/// down": it sends those when it's asked for a lot at once (setup getting a mode's maps,
/// a restore downloading everything again). No reply at all fails straight away.
const RETRY_WAITS: &[Duration] = &[Duration::from_secs(2), Duration::from_secs(6), Duration::from_secs(15)];

const BUSY: &str = "GameBanana is busy and didn't send it properly. Try again in a minute.";
/// BUSY as a template the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const BUSY_MSG: crate::i18n::Msg = crate::i18n::Msg::new("gamebanana.busy", "GameBanana is busy and didn't send it properly. Try again in a minute.");

fn get_json(path: &str, params: &[(&str, String)]) -> Result<Value, StoreError> {
    get_json_waiting(path, params, RETRY_WAITS)
}

/// `get_json` asking again after each of `waits` (none: one try, for lookups that hold a
/// slot others are queued for, like a map's picture).
fn get_json_waiting(path: &str, params: &[(&str, String)], waits: &[Duration]) -> Result<Value, StoreError> {
    get_json_from(API, path, params, waits)
}

/// `get_json_waiting` from another API base (the store's `Sources`: a stand-in server in tests)
fn get_json_from(api: &str, path: &str, params: &[(&str, String)], waits: &[Duration]) -> Result<Value, StoreError> {
    let mut waits = waits.iter();
    loop {
        let r = sys::http()
            .get(format!("{api}{path}"))
            .query(params)
            .header("User-Agent", USER_AGENT)
            .header("Accept", "application/json")
            .timeout(Duration::from_secs(20))
            .send()
            .map_err(|_| StoreError::Net)?;
        let status = r.status();
        // too many requests, or GameBanana's own trouble: worth another go
        let busy = status.as_u16() == 429 || status.is_server_error();
        if !status.is_success() && !busy {
            return Err(StoreError::Net);
        }
        // [Caps] an API page is tens of KB (the community service caps the same answers at 4 MB)
        let parsed = if busy { None } else { crate::caps::read_up_to(r, "answer", 4 << 20).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) };
        if let Some(v) = parsed {
            return Ok(v);
        }
        match waits.next() {
            Some(w) => std::thread::sleep(*w),
            None => return Err(StoreError::Bad(BUSY.into())),
        }
    }
}

fn get_bytes(url: &str, limit: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    let r = sys::http().get(url).header("User-Agent", USER_AGENT).timeout(Duration::from_secs(20)).send().ok()?;
    if !r.status().is_success() {
        return None;
    }
    let mut out = Vec::new();
    r.take(limit).read_to_end(&mut out).ok()?;
    Some(out)
}

fn s(v: &Value) -> String {
    v.as_str().map(String::from).unwrap_or_default()
}

fn image(media: &Value, size: &str) -> Option<String> {
    let i = media.get("_aImages")?.as_array()?.first()?;
    let file = i.get(size).and_then(|v| v.as_str()).or_else(|| i.get("_sFile").and_then(|v| v.as_str()))?;
    Some(format!("{}/{}", s(&i["_sBaseUrl"]), file))
}

fn html_unescape(t: &str) -> String {
    static ENT: OnceLock<Regex> = OnceLock::new();
    let re = ENT.get_or_init(|| Regex::new(r"&(#x[0-9a-fA-F]+|#[0-9]+|[a-zA-Z]+);").unwrap());
    re.replace_all(t, |c: &regex::Captures| {
        let e = &c[1];
        let ch = if let Some(h) = e.strip_prefix("#x").or_else(|| e.strip_prefix("#X")) {
            u32::from_str_radix(h, 16).ok().and_then(char::from_u32)
        } else if let Some(d) = e.strip_prefix('#') {
            d.parse().ok().and_then(char::from_u32)
        } else {
            match e {
                "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''),
                "nbsp" => Some('\u{a0}'), "hellip" => Some('…'), "mdash" => Some('—'), "ndash" => Some('–'),
                "rsquo" => Some('’'), "lsquo" => Some('‘'), "rdquo" => Some('”'), "ldquo" => Some('“'), "copy" => Some('©'),
                _ => None,
            }
        };
        ch.map(String::from).unwrap_or_else(|| c[0].to_string())
    })
    .to_string()
}

/// GameBanana descriptions are HTML; the panel only shows text.
pub fn plain(text: &str, limit: usize) -> String {
    static RES: OnceLock<[Regex; 4]> = OnceLock::new();
    let [br, tag, sp, nl] = RES.get_or_init(|| {
        [
            Regex::new(r"(?i)<br\s*/?>|</p>|</li>|</h\d>").unwrap(),
            Regex::new(r"<[^>]+>").unwrap(),
            Regex::new(r"[ \t]+").unwrap(),
            Regex::new(r"\n{3,}").unwrap(),
        ]
    });
    let t = br.replace_all(text, "\n");
    let t = html_unescape(&tag.replace_all(&t, ""));
    let t = nl.replace_all(&sp.replace_all(&t, " "), "\n\n").trim().to_string();
    let n = t.chars().count();
    let mut out: String = t.chars().take(limit).collect();
    if n > limit {
        out.push('…');
    }
    out
}

/// A few at a time: the map grid asks for many pictures at once.
struct Semaphore {
    left: Mutex<usize>,
    cv: Condvar,
}

impl Semaphore {
    fn acquire(&self) -> impl Drop + '_ {
        let mut n = self.left.lock().unwrap();
        while *n == 0 {
            n = self.cv.wait(n).unwrap();
        }
        *n -= 1;
        struct G<'a>(&'a Semaphore);
        impl Drop for G<'_> {
            fn drop(&mut self) {
                *self.0.left.lock().unwrap() += 1;
                self.0.cv.notify_one();
            }
        }
        G(self)
    }
}

#[derive(Clone, Serialize)]
pub struct Job {
    pub id: String,
    #[serde(rename = "mod")]
    pub mod_id: i64,
    pub file: i64,
    /// maps, skins, sounds... (see content::SECTIONS)
    pub section: String,
    pub state: String,
    pub got: u64,
    pub size: u64,
    pub message: String,
    pub maps: Vec<String>,
    pub kept: Vec<String>,
    pub skipped: Vec<String>,
    /// Game files this download replaced (backed up; put back when it's removed)
    pub replaced: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended: Option<f64>,
    /// a file the player picked on their computer, instead of a GameBanana download
    #[serde(skip)]
    pub local: Option<PathBuf>,
    /// a Community creation (started from Community's Try it, an update or Go back): only a zip,
    /// plain ASCII names, every file new (`archive::extract_strict`)
    #[serde(skip)]
    pub strict: bool,
    /// only these maps out of the download (a map pack setup takes a few maps from, see
    /// `pick_maps`); None: everything in it
    #[serde(skip)]
    pub pick: Option<Vec<String>>,
}

/// Single files a section takes as they are (anything else has to be an archive).
pub fn local_single(section: &str) -> &'static [&'static str] {
    if section == "maps" {
        &[".bsp"]
    } else {
        &[".mdl", ".wav", ".spr", ".wad", ".bmp", ".tga"]
    }
}

/// Maps waiting for a picture lookup, and how many threads are working through them.
#[derive(Default)]
struct Later {
    queue: VecDeque<String>,
    /// queued or being looked up (each map once)
    wanted: HashSet<String>,
    workers: usize,
}

/// Picture lookups at once in the background
const LOOKUP_WORKERS: usize = 3;

/// installed_maps.json and content/record.json are app-wide: every game, server and
/// temporary store writes them under this one lock.
pub static RECORDS: Mutex<()> = Mutex::new(());

pub struct MapStore {
    /// A dedicated server's store: its weapon skins and player models go in under their own
    /// names for gm_content.amxx (servercontent.rs) instead of replacing the game's files
    pub server: bool,
    cstrike: PathBuf,
    game_dir: PathBuf,
    record_path: PathBuf,
    pub shots: PathBuf,
    work: PathBuf,
    /// Guards installed_maps.json and the misses file
    lookups: Semaphore,
    /// Picture lookups waiting or under way in the background (see find_shot_later)
    later: Mutex<Later>,
    jobs: Mutex<HashMap<String, Job>>,
    /// The game's cached map list: emptied after an install so the next list is fresh
    maps_cache: Arc<Mutex<Option<Vec<Value>>>>,
    /// Skins, sounds... installed into the game folder
    pub content: content::Records,
    /// Where downloads come from (GameBanana; a stand-in in tests)
    pub(crate) sources: Sources,
    /// The files with a backup copy on Loner-Strike's download server (`mirrored_files`)
    pub(crate) mirrors: Vec<Mirrored>,
}

impl MapStore {
    pub fn new(hl: &Path, game_dir: &Path, app_dir: &Path, maps_cache: Arc<Mutex<Option<Vec<Value>>>>) -> MapStore {
        let shots = crate::localdata::join(app_dir, "cache").join("gbshots");
        let _ = std::fs::create_dir_all(&shots);
        let store = MapStore {
            server: false,
            cstrike: hl.join("cstrike"),
            game_dir: game_dir.to_path_buf(),
            record_path: app_dir.join("installed_maps.json"),
            shots,
            work: crate::localdata::join(app_dir, "cache").join("downloads"),
            lookups: Semaphore { left: Mutex::new(3), cv: Condvar::new() },
            later: Mutex::new(Later::default()),
            jobs: Mutex::new(HashMap::new()),
            maps_cache,
            content: content::Records::new(app_dir),
            sources: Sources::default(),
            mirrors: mirrored_files().to_vec(),
        };
        store.forget_old_lookups();
        store.credit_old_installs();
        store
    }

    /// The store for a dedicated server: its maps go in its own game folder (the one
    /// that's uploaded to a server on another machine, Condition Zero's included), with a
    /// record of its own, so your game and each server list and remove only their own.
    pub fn new_server(hl: &Path, game_dir: &Path, app_dir: &Path, maps_cache: Arc<Mutex<Option<Vec<Value>>>>) -> MapStore {
        let mut store = MapStore::new(hl, game_dir, app_dir, maps_cache);
        store.cstrike = game_dir.to_path_buf();
        store.record_path = hl.join(".installed_maps.json");
        store.server = true;
        store.credit_old_installs();
        store
    }

        // ---- install record -------------------------------------------------
    /// The install record, the era maps credited as the catalog says (`credit_records`)
    pub fn records(&self) -> Map<String, Value> {
        let mut rec = sys::read_json_map(&self.record_path);
        credit_records(&self.mirrors, &mut rec);
        rec
    }

    /// Once per record file a run (at start for the game's store, and for each dedicated
    /// server's the first time it's opened): era maps installed before the catalog named every
    /// author get the catalog's credit written into the record, so the file itself (backups,
    /// the Credits page's checks, a copy of the record) says it too. `records` already reads them
    /// that way; this only saves it.
    fn credit_old_installs(&self) {
        static DONE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
        {
            let mut done = DONE.lock().unwrap_or_else(|e| e.into_inner());
            if done.contains(&self.record_path) {
                return;
            }
            done.push(self.record_path.clone());
        }
        let changed = {
            let _g = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
            let mut rec = sys::read_json_map(&self.record_path);
            if !credit_records(&self.mirrors, &mut rec) {
                return;
            }
            self.save_records(&rec).is_ok()
        };
        if changed {
            *self.maps_cache.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }

    fn save_records(&self, rec: &Map<String, Value>) -> std::io::Result<()> {
        sys::write_atomic(&self.record_path, serde_json::to_string_pretty(rec).unwrap_or_default().as_bytes())
    }

    /// Records a map copied in from this computer's game (mapcopy.rs) under `key`, merged
    /// with what that key already has, so it lists as downloaded and Remove takes away
    /// `files` (the ones copied in) but never `shared` (ones the server already had).
    pub fn record_copy(&self, key: &str, info: &Value, map: &str, files: &[String], shared: &[String]) -> std::io::Result<()> {
        {
            let _g = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
            let mut rec = self.records();
            let old = rec.get(key).cloned().unwrap_or(json!({}));
            let merge = |k: &str, new: &[String]| {
                let mut set: Vec<String> = old[k].as_array().into_iter().flatten().map(s).chain(new.iter().cloned()).collect();
                set.sort();
                set.dedup();
                set
            };
            let pick = |k: &str| if old[k].is_null() { info[k].clone() } else { old[k].clone() };
            rec.insert(
                key.to_string(),
                json!({
                    "name": pick("name"), "author": pick("author"), "url": pick("url"), "file": "copied from your game",
                    "date": sys::now() as i64, "maps": merge("maps", &[map.to_string()]), "files": merge("files", files),
                    "shared": merge("shared", shared),
                }),
            );
            self.save_records(&rec)?;
        }
        *self.maps_cache.lock().unwrap() = None;
        Ok(())
    }

    /// map name -> author, for maps installed from here.
    pub fn authors(&self) -> HashMap<String, String> {
        let mut out = HashMap::new();
        for r in self.records().values() {
            let author = s(&r["author"]);
            for m in r["maps"].as_array().into_iter().flatten() {
                out.insert(s(m).to_lowercase(), author.clone());
            }
        }
        out
    }

    /// Once: drops pictures earlier versions found by searching, which sometimes took a
    /// similarly named map's page. Pictures that came with installed maps stay; the
    /// rest are looked up again with the stricter search.
    pub fn forget_old_lookups(&self) {
        let marker = self.shots.join(LOOKUPS_CLEARED);
        if marker.exists() || !self.shots.is_dir() {
            return;
        }
        let installed: std::collections::HashSet<String> = self
            .records()
            .values()
            .flat_map(|r| r["maps"].as_array().cloned().unwrap_or_default())
            .filter_map(|m| m.as_str().map(|m| m.to_lowercase()))
            .collect();
        for e in std::fs::read_dir(&self.shots).into_iter().flatten().flatten() {
            let p = e.path();
            let stem = p.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
            if p.extension().map(|x| x == "jpg").unwrap_or(false) && !installed.contains(&stem) {
                let _ = std::fs::remove_file(&p);
            }
        }
        let _ = std::fs::write(marker, "");
    }

    pub fn shot_for(&self, name: &str) -> Option<PathBuf> {
        let p = self.shots.join(format!("{}.jpg", name.to_lowercase()));
        p.is_file().then_some(p)
    }

    /// Everything installed from GameBanana (or from a file) into this game: maps and
    /// the rest, newest first, with what's needed to remove each.
    pub fn installed_list(&self) -> Vec<Value> {
        let mut out: Vec<Value> = self
            .records()
            .into_iter()
            .filter_map(|(id, r)| {
                let maps = r["maps"].as_array().cloned().unwrap_or_default();
                (!maps.is_empty()).then(|| {
                    let m = id.parse::<i64>().unwrap_or(0);
                    json!({"mod": m, "section": "maps", "name": r["name"], "author": if m < 0 { Value::Null } else { r["author"].clone() },
                           "url": r["url"], "date": r["date"], "maps": maps, "local": m < 0,
                           // (copied from your game: Copy to a server, or a rotation's missing maps)
                           "copied": r["file"] == "copied from your game"})
                })
            })
            .collect();
        for (key, r) in self.content.for_game(&self.game_dir) {
            let id = content::key_id(&key);
            out.push(json!({"mod": id, "section": r["section"], "name": r["name"], "author": if id < 0 { Value::Null } else { r["author"].clone() },
                            "url": r["url"], "date": r["date"], "local": id < 0, "files": r["files"].as_array().map(|f| f.len()).unwrap_or(0)}));
        }
        if self.server {
            for it in crate::servercontent::load(&self.game_dir) {
                out.push(json!({"mod": it["mod"], "section": it["section"], "name": it["name"], "author": it["author"], "url": it["url"],
                                "date": it["date"], "local": false, "files": it["files"].as_array().map(|f| f.len()).unwrap_or(0),
                                "who": it["who"], "on": it["on"], "server": true, "class": it["class"],
                                // a player model can be for one class (the ones this server's game has)
                                "classes": if it["player"].is_string() { json!(crate::servercontent::classes_for(&self.game_dir)) } else { Value::Null }}));
            }
        }
        out.sort_by_key(|v| std::cmp::Reverse(v["date"].as_i64().unwrap_or(0)));
        out
    }

    // ---- pictures for maps that came without one ------------------------
    pub fn misses(&self) -> Map<String, Value> {
        std::fs::read_to_string(self.shots.join(MISS_FILE))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default()
    }

    /// True if GameBanana had no picture for this map in the last week.
    pub fn missed_recently(misses: &Map<String, Value>, name: &str) -> bool {
        sys::now() - misses.get(&name.to_lowercase()).and_then(|v| v.as_f64()).unwrap_or(0.0) < MISS_DAYS * 86400.0
    }

    /// Asks GameBanana for a map's picture in the background, so a picture request never
    /// waits on its searches (a grid of them would take every connection the page has).
    /// Each map once, a few at a time; when one is found the map list says so. True while
    /// a lookup for it is waiting or under way.
    pub fn find_shot_later(self: &Arc<Self>, name: &str) -> bool {
        let name = name.to_lowercase();
        if self.shot_for(&name).is_some() || MapStore::missed_recently(&self.misses(), &name) {
            return false;
        }
        let mut later = self.later.lock().unwrap_or_else(|e| e.into_inner());
        if !later.wanted.insert(name.clone()) {
            return true;
        }
        // newest first: the pictures on screen now are the ones asked for last
        later.queue.push_front(name);
        self.start_workers(&mut later);
        true
    }

    /// Tests: a map's lookup counts as under way (without asking GameBanana).
    #[cfg(test)]
    pub fn pretend_looking(&self, name: &str) {
        self.later.lock().unwrap_or_else(|e| e.into_inner()).wanted.insert(name.to_lowercase());
    }

    /// Queues the lookups for a whole map list behind the ones asked for on screen, so
    /// the pictures fill in without scrolling to every map first. `names` are the maps
    /// the list marked "lookup".
    pub fn find_shots_soon(self: &Arc<Self>, names: Vec<String>) {
        let mut later = self.later.lock().unwrap_or_else(|e| e.into_inner());
        for name in names {
            if later.wanted.insert(name.clone()) {
                later.queue.push_back(name);
            }
        }
        self.start_workers(&mut later);
    }

    fn start_workers(self: &Arc<Self>, later: &mut Later) {
        while later.workers < LOOKUP_WORKERS.min(later.queue.len()) {
            later.workers += 1;
            let store = self.clone();
            std::thread::spawn(move || store.lookup_worker());
        }
    }

    fn lookup_worker(&self) {
        loop {
            let name = {
                let mut later = self.later.lock().unwrap_or_else(|e| e.into_inner());
                match later.queue.pop_front() {
                    Some(n) => n,
                    None => {
                        later.workers -= 1;
                        return;
                    }
                }
            };
            // the cached map list said "lookup": now it's the screenshot, or the radar
            // overview (a card shows the map's name when there's no radar either)
            let kind = if self.find_shot(&name).is_some() { "shot" } else { "radar" };
            if let Some(list) = self.maps_cache.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                for m in list.iter_mut().filter(|m| m["name"].as_str().is_some_and(|n| n.to_lowercase() == name)) {
                    m["thumb"] = json!(kind);
                }
            }
            self.later.lock().unwrap_or_else(|e| e.into_inner()).wanted.remove(&name);
        }
    }

    /// Looks for the map on GameBanana and saves its first screenshot.
    ///
    /// Only takes a page whose title is the map's own name, so a search for "aim_map"
    /// doesn't pick up "aim_map_usp". Common names match hundreds of uploads, so it
    /// reads a few pages of results. Misses are remembered for a week so GameBanana
    /// isn't asked again on every visit.
    pub fn find_shot(&self, name: &str) -> Option<PathBuf> {
        let name = name.to_lowercase();
        if let Some(p) = self.shot_for(&name) {
            return Some(p);
        }
        let missed_at = {
            let _g = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
            self.misses().get(&name).and_then(|v| v.as_f64()).unwrap_or(0.0)
        };
        if sys::now() - missed_at < MISS_DAYS * 86400.0 {
            return None;
        }
        {
            let _slot = self.lookups.acquire();
            let alnum = |t: &str| t.chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect::<String>();
            let mut found: Option<String> = None;
            let mut close: Option<String> = None;
            // CZ remakes (de_dust_cz) share the original map's page
            let mut wants = vec![name.clone()];
            if let Some(base) = name.strip_suffix("_cz") {
                wants.push(base.to_string());
            }
            for want in wants {
                let key = alnum(&want);
                for page in 1..=SHOT_PAGES {
                    // (one try: the grid's other pictures are waiting on this slot)
                    let d = match get_json_waiting(
                        "/Mod/Index",
                        &[
                            ("_nPage", page.to_string()),
                            ("_nPerpage", "50".into()),
                            ("_aFilters[Generic_Category]", MAPS_CATEGORY.to_string()),
                            ("_aFilters[Generic_Name]", format!("contains,{want}")),
                        ],
                        &[],
                    ) {
                        Ok(d) => d,
                        Err(_) => return None, // offline or GameBanana busy: try again next time
                    };
                    let records = d["_aRecords"].as_array().cloned().unwrap_or_default();
                    for r in &records {
                        let title = s(&r["_sName"]).trim().to_lowercase();
                        // "aim_map" itself beats "Aim_Map Night Version", which only counts if nothing better turns up
                        if alnum(&title) == key {
                            if let Some(url) = image(&r["_aPreviewMedia"], "_sFile530") {
                                found = Some(url);
                                break;
                            }
                        }
                        // "aim_map (CS 1.6)" or "[CZ] de_dust2_cz" also count, but not "Aim_Map Night Version"
                        let words: Vec<String> = title
                            .split(|c: char| c.is_whitespace() || "[](),|".contains(c))
                            .map(alnum)
                            .filter(|w| !w.is_empty())
                            .collect();
                        let only_tags = words.iter().all(|w| *w == key || TITLE_TAGS.contains(&w.as_str()));
                        if only_tags && words.iter().any(|w| *w == key) && close.is_none() {
                            close = image(&r["_aPreviewMedia"], "_sFile530");
                        }
                    }
                    if found.is_some() || records.len() < 50 {
                        break;
                    }
                }
                if found.is_some() {
                    break;
                }
            }
            let found = found.or(close);
            if let Some(url) = found {
                let data = get_bytes(&url, 4 * 1024 * 1024)?;
                // (atomic: a thumbnail request meanwhile never gets half a picture)
                sys::write_atomic(&self.shots.join(format!("{name}.jpg")), &data).ok()?;
                return self.shot_for(&name);
            }
        }
        let _g = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        let mut m = self.misses();
        m.insert(name, json!(sys::now()));
        let _ = std::fs::write(self.shots.join(MISS_FILE), serde_json::to_string(&m).unwrap_or_default());
        None
    }

    // ---- browsing -------------------------------------------------------
    /// One page of a section (maps, skins, sounds...). `category` None means the section's first.
    pub fn browse(&self, section: &str, category: Option<i64>, sort: &str, query: &str, page: i64) -> Result<Value, StoreError> {
        let sec = content::section(section).ok_or_else(|| StoreError::Bad("unknown section".into()))?;
        let category = category.unwrap_or(sec.cats[0].0);
        if !sec.cats.iter().any(|(c, _)| *c == category) {
            return Err(StoreError::Bad("unknown category".into()));
        }
        let page = page.clamp(1, 500);
        let mut params = vec![
            ("_nPage", page.to_string()),
            ("_nPerpage", PER_PAGE.to_string()),
            ("_sSort", sort_key(sort).to_string()),
        ];
        if category == 0 {
            params.push(("_aFilters[Generic_Game]", content::CS16_GAME.to_string()));
        } else {
            params.push(("_aFilters[Generic_Category]", category.to_string()));
        }
        let query: String = query.trim().chars().take(60).collect();
        if !query.is_empty() {
            params.push(("_aFilters[Generic_Name]", format!("contains,{query}")));
        }
        let d = get_json(&format!("/{}/Index", sec.kind), &params)?;
        let is_maps = sec.key == "maps";
        let installed = if is_maps { self.records() } else { self.content.for_game(&self.game_dir) };
        let have: HashSet<String> = if is_maps { self.installed_map_names().iter().map(|m| m.to_lowercase()).collect() } else { HashSet::new() };
        let mut items = Vec::new();
        for r in d["_aRecords"].as_array().into_iter().flatten() {
            let id = r["_idRow"].clone();
            let Some(n) = id.as_i64() else { continue };
            let key = if is_maps { n.to_string() } else { content::record_key(sec, n, &self.game_dir) };
            let name = s(&r["_sName"]);
            let guess = name.trim().split(|c: char| c.is_whitespace() || c == '[' || c == '(').next().unwrap_or("").to_lowercase();
            let kind = r["_aSubCategory"]["_sName"].as_str().or(r["_aRootCategory"]["_sName"].as_str()).unwrap_or("");
            items.push(json!({
                "id": id,
                "name": name,
                "author": s(&r["_aSubmitter"]["_sName"]),
                "type": kind,
                "image": image(&r["_aPreviewMedia"], "_sFile220"),
                "audio": r["_aPreviewMedia"]["_aMetadata"]["_sAudioUrl"].as_str(),
                "likes": r.get("_nLikeCount").cloned().unwrap_or(json!(0)),
                "views": r.get("_nViewCount").cloned().unwrap_or(json!(0)),
                "added": r.get("_tsDateAdded").cloned().unwrap_or(json!(0)),
                "installed": installed.contains_key(&key) || have.contains(&guess),
            }));
        }
        let meta = &d["_aMetadata"];
        let cats = |sec: &Section| sec.cats.iter().map(|(i, n)| json!([i, n])).collect::<Vec<_>>();
        Ok(json!({
            "items": items,
            "total": meta.get("_nRecordCount").cloned().unwrap_or(json!(0)),
            "done": meta.get("_bIsComplete").cloned().unwrap_or(json!(true)),
            "page": page,
            "section": sec.key,
            "category": category,
            "categories": cats(sec),
            "sections": content::SECTIONS.iter().map(|x| json!([x.key, x.label, cats(x)])).collect::<Vec<_>>(),
        }))
    }

    /// GameBanana's own listing of what's inside an uploaded archive.
    fn archive_listing(file_id: i64) -> Option<Vec<String>> {
        let r = sys::http()
            .get("https://api.gamebanana.com/Core/Item/Data")
            .query(&[("itemtype", "File".to_string()), ("itemid", file_id.to_string()), ("fields", "aFlattenedFileList()".to_string())])
            .header("User-Agent", USER_AGENT)
            .timeout(Duration::from_secs(10))
            .send()
            .ok()?;
        let v: Value = serde_json::from_slice(&crate::caps::read_up_to(r, "answer", 4 << 20).ok()?).ok()?; // [Caps]
        Some(v.get(0)?.as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect())
    }

    /// The game folders whose files a download can replace: the game, then CZ's fallback (cstrike).
    fn game_dirs(&self) -> Vec<PathBuf> {
        let mut v = vec![self.game_dir.clone()];
        if self.cstrike != self.game_dir {
            v.push(self.cstrike.clone());
        }
        v
    }

    pub fn details(&self, section: &str, mod_id: i64) -> Result<Value, StoreError> {
        let sec = content::section(section).ok_or_else(|| StoreError::Bad("unknown section".into()))?;
        let d = get_json_from(&self.sources.api, &format!("/{}/{mod_id}/ProfilePage", sec.kind), &[], &self.sources.waits)?;
        let is_maps = sec.key == "maps";
        let rec = if is_maps {
            self.records().get(&mod_id.to_string()).cloned()
        } else if self.server && (sec.key == "skins" || sec.key == "players") {
            crate::servercontent::load(&self.game_dir).into_iter().find(|i| i["mod"].as_i64() == Some(mod_id) && i["section"] == sec.key)
        } else {
            self.content.for_game(&self.game_dir).get(&content::record_key(sec, mod_id, &self.game_dir)).cloned()
        };
        let images: Vec<String> = d["_aPreviewMedia"]["_aImages"]
            .as_array()
            .into_iter()
            .flatten()
            .take(6)
            .map(|i| {
                let f = i.get("_sFile530").and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| s(&i["_sFile"]));
                format!("{}/{}", s(&i["_sBaseUrl"]), f)
            })
            .collect();
        // for skins and the like: what each file would put in the game, and what it would replace
        let existing = if is_maps { None } else { Some(content::Existing::scan(&self.game_dirs())) };
        let owners = if is_maps { HashMap::new() } else { self.content.owners(&self.game_dir) };
        let mut all_replaces: Vec<String> = Vec::new();
        let files: Vec<Value> = d["_aFiles"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(n, f)| {
                let name = s(&f["_sFile"]);
                let low = name.to_lowercase();
                let av = s(&f["_sAvResult"]).to_lowercase();
                let single = [".mdl", ".wav", ".spr", ".wad", ".bmp", ".tga"].iter().any(|e| low.ends_with(e));
                let supported = archive::is_archive(&low) || if is_maps { low.ends_with(".bsp") } else { single };
                let mut v = json!({
                    "id": f["_idRow"], "file": name, "size": f.get("_nFilesize").cloned().unwrap_or(json!(0)),
                    "downloads": f.get("_nDownloadCount").cloned().unwrap_or(json!(0)),
                    "added": f.get("_tsDateAdded").cloned().unwrap_or(json!(0)),
                    "supported": supported,
                    "virus": !(av.is_empty() || av == "clean"),
                });
                if let (Some(ex), true, Some(fid)) = (&existing, supported && n < 6, f["_idRow"].as_i64()) {
                    let listing = if single { Some(vec![name.clone()]) } else { Self::archive_listing(fid) };
                    match listing {
                        Some(list) => {
                            let rels: Vec<Vec<String>> = list.iter().map(|r| archive::listed_parts(r)).collect();
                            let (plan, _) = content::plan(sec.key, &rels, ex);
                            let dests: Vec<String> = plan.into_iter().map(|(_, d)| d).collect();
                            let dirs = self.game_dirs();
                            let replaces: Vec<String> = dests
                                .iter()
                                .filter_map(|d| dirs.iter().map(|g| content::resolve(g, d)).find(|r| r.2).map(|r| r.1))
                                .collect();
                            let conflicts: Vec<Value> = replaces
                                .iter()
                                .filter_map(|r| owners.get(&r.to_lowercase()).map(|(k, n)| json!({"path": r, "mod": k, "name": n})))
                                .collect();
                            for r in &replaces {
                                if !all_replaces.contains(r) {
                                    all_replaces.push(r.clone());
                                }
                            }
                            v["contents"] = json!(dests);
                            v["replaces"] = json!(replaces);
                            v["conflicts"] = json!(conflicts);
                            // nested archives can't be looked into before downloading
                            v["listed"] = json!(!list.iter().any(|r| archive::is_archive(r)));
                        }
                        None => v["listed"] = json!(false),
                    }
                }
                v
            })
            .collect();
        let out = json!({
            "id": mod_id, "section": sec.key, "name": s(&d["_sName"]), "author": s(&d["_aSubmitter"]["_sName"]),
            "type": s(&d["_aCategory"]["_sName"]), "text": plain(&s(&d["_sText"]), 1200),
            "images": images, "audio": d["_aPreviewMedia"]["_aMetadata"]["_sAudioUrl"].as_str(),
            "files": files, "replaces": all_replaces, "downloads": d.get("_nDownloadCount").cloned().unwrap_or(json!(0)),
            "likes": d.get("_nLikeCount").cloned().unwrap_or(json!(0)), "url": s(&d["_sProfileUrl"]),
            "installed": rec,
            // (credits: the page's terms and Credits module, shown before download and kept at install)
            "licence": crate::tools::credits::rights_of(&d, sec.kind, mod_id),
        });
        // (an era map: by its real author, with every credit, before download as after)
        Ok(match self.mirrors.iter().find(|m| is_maps && m.mod_id == mod_id) {
            Some(m) => m.credited(out),
            None => out,
        })
    }

    fn installed_map_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for d in [self.cstrike.join("maps"), self.game_dir.join("maps")] {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                let f = e.file_name().to_string_lossy().to_string();
                if f.to_lowercase().ends_with(".bsp") {
                    names.push(f[..f.len() - 4].to_string());
                }
            }
        }
        names
    }

    // ---- installing -----------------------------------------------------
    /// Installs a map download (kept for setup: same as start_section_install("maps", ...)).
    pub fn start_install(self: &Arc<Self>, mod_id: i64, file_id: i64) -> String {
        self.start_section_install("maps", mod_id, file_id).unwrap_or_default()
    }

    /// Only the named maps out of a map pack (and the files they name), as `pick_maps` chooses.
    pub fn start_install_picked(self: &Arc<Self>, mod_id: i64, file_id: i64, maps: Vec<String>) -> String {
        self.start_job("maps", mod_id, file_id, false, Some(maps)).unwrap_or_default()
    }

    pub fn start_section_install(self: &Arc<Self>, section: &str, mod_id: i64, file_id: i64) -> Result<String, StoreError> {
        self.start_job(section, mod_id, file_id, false, None)
    }

    /// A Community creation's download (Try it, an update, Go back): installed strictly.
    pub fn start_community_install(self: &Arc<Self>, section: &str, mod_id: i64, file_id: i64) -> Result<String, StoreError> {
        self.start_job(section, mod_id, file_id, true, None)
    }

    fn start_job(self: &Arc<Self>, section: &str, mod_id: i64, file_id: i64, strict: bool, pick: Option<Vec<String>>) -> Result<String, StoreError> {
        let sec = content::section(section).ok_or_else(|| StoreError::Bad("unknown section".into()))?;
        let job_id = {
            let mut jobs = self.jobs.lock().unwrap();
            if let Some(j) = jobs.values().find(|j| {
                j.mod_id == mod_id && j.section == sec.key && ["queued", "downloading", "unpacking"].contains(&j.state.as_str())
            }) {
                return Ok(j.id.clone());
            }
            let id = format!("{}-{mod_id}-{file_id}-{}", sec.key, sys::now() as i64);
            jobs.insert(
                id.clone(),
                Job {
                    id: id.clone(), mod_id, file: file_id, section: sec.key.into(), state: "queued".into(), got: 0, size: 0,
                    message: "Waiting".into(), maps: vec![], kept: vec![], skipped: vec![], replaced: vec![], ended: None, local: None, strict, pick,
                },
            );
            id
        };
        let me = self.clone();
        let id = job_id.clone();
        me.spawn_install(id);
        Ok(job_id)
    }

    /// Installs a file from the player's computer (a .bsp, a sound, a model, or an
    /// archive of them) the same way as a GameBanana download: checked, recorded, and
    /// removable later. It gets a negative id so it can't clash with GameBanana's.
    pub fn start_local_install(self: &Arc<Self>, section: &str, path: &Path) -> Result<String, StoreError> {
        let sec = content::section(section).ok_or_else(|| StoreError::Bad("unknown section".into()))?;
        let meta = std::fs::metadata(path).map_err(|_| StoreError::Bad("That file isn't there.".into()))?;
        if !meta.is_file() || meta.len() > MAX_DOWNLOAD {
            return Err(StoreError::Bad("That isn't a file the app can add (or it's over 1.5 GB).".into()));
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let ext = archive::ext_of(&name).to_lowercase();
        if !(archive::is_archive(&name) || local_single(sec.key).contains(&ext.as_str())) {
            return Err(StoreError::Bad(format!("Loner-Strike can't add a {ext} file here. Pick a {} or an archive (zip, rar, 7z).", local_single(sec.key).join(", "))));
        }
        let mod_id = -(sys::now() * 1000.0) as i64;
        let id = format!("{}-local-{}", sec.key, -mod_id);
        self.jobs.lock().unwrap().insert(
            id.clone(),
            Job {
                id: id.clone(), mod_id, file: 0, section: sec.key.into(), state: "queued".into(), got: 0, size: meta.len(),
                message: format!("Adding {name}"), maps: vec![], kept: vec![], skipped: vec![], replaced: vec![], ended: None, local: Some(path.to_path_buf()), strict: false, pick: None,
            },
        );
        let me = self.clone();
        let job = id.clone();
        me.spawn_install(job);
        Ok(id)
    }

    /// The page info and the unpacked files for a job: from GameBanana, or the player's own file.
    fn source(&self, id: &str, section: &str, mod_id: i64, file_id: i64, tmp: &Path, single: &[&str]) -> Result<(Value, PathBuf, String), StoreError> {
        let local = self.jobs.lock().unwrap().get(id).and_then(|j| j.local.clone());
        let Some(path) = local else {
            if let Some(m) = self.mirrors.iter().find(|m| m.mod_id == mod_id && m.file_id == file_id).cloned() {
                return self.source_mirrored(id, section, &m, tmp, single);
            }
            let info = self.details(section, mod_id)?;
            let (src, fname) = self.fetch(id, &info, file_id, tmp, single, None)?;
            return Ok((info, src, fname));
        };
        let fname = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
        let ext = archive::ext_of(&fname).to_lowercase();
        self.update(id, |j| {
            j.state = "unpacking".into();
            j.message = "Unpacking".into();
        });
        let src = tmp.join("x");
        std::fs::create_dir_all(&src).map_err(|e| StoreError::Bad(e.to_string()))?;
        if archive::is_archive(&fname) {
            let copy = tmp.join(format!("download{ext}"));
            std::fs::copy(&path, &copy).map_err(|e| StoreError::Bad(format!("Couldn't read the file ({e}).")))?;
            archive::extract(&copy, &src, MAX_UNPACKED).map_err(StoreError::Bad)?;
            archive::extract_nested(&src).map_err(StoreError::Bad)?;
        } else {
            std::fs::copy(&path, src.join(&fname)).map_err(|e| StoreError::Bad(format!("Couldn't read the file ({e}).")))?;
        }
        let stem = fname.rsplit_once('.').map(|(a, _)| a.to_string()).unwrap_or_else(|| fname.clone());
        Ok((json!({"name": stem, "author": "", "url": null}), src, fname))
    }

    /// A file with a backup copy (`Mirrored`): GameBanana first, its file checked against the
    /// copy's SHA-256; when GameBanana can't send that file (down, unreachable, the file removed,
    /// or a different file now), the backup copy from Loner-Strike's download server, checked the
    /// same way. Either way the credit is the catalog's (every author named).
    fn source_mirrored(&self, id: &str, section: &str, m: &Mirrored, tmp: &Path, single: &[&str]) -> Result<(Value, PathBuf, String), StoreError> {
        let kind = content::section(section).map_or("Mod", |s| s.kind);
        let page = self.details(section, m.mod_id);
        let from_gb = match &page {
            Ok(info) => self.fetch(id, info, m.file_id, tmp, single, Some(m)),
            Err(e) => Err(StoreError::Bad(e.message())),
        };
        let (info, src, fname) = match from_gb {
            Ok((src, fname)) => (page.unwrap_or_else(|_| m.page_info(kind)), src, fname),
            Err(why) => {
                eprintln!("[maps] {} from GameBanana: {}; using Loner-Strike's backup copy", m.file, why.message());
                let (src, fname) = self.fetch_mirror(id, m, tmp, single).map_err(|e| StoreError::Bad(format!("{} Loner-Strike's backup copy couldn't be used either: {}", why.message(), e.message())))?;
                (page.unwrap_or_else(|_| m.page_info(kind)), src, fname)
            }
        };
        Ok((m.credited(info), src, fname))
    }

    /// Downloads a file's backup copy from Loner-Strike's download server and unpacks it like
    /// GameBanana's: only the whole file with the right SHA-256 is used.
    fn fetch_mirror(&self, id: &str, m: &Mirrored, tmp: &Path, single: &[&str]) -> Result<(PathBuf, String), StoreError> {
        self.update(id, |j| {
            j.got = 0;
            j.message = "GameBanana couldn't send it: downloading Loner-Strike's backup copy".into();
        });
        let ext = archive::ext_of(&m.file).to_lowercase();
        let download = tmp.join(format!("download{ext}"));
        let mut waits = self.sources.waits.iter();
        loop {
            let why = match self.download_from(id, &m.url, &self.sources.mirror_hosts, &download, m.size, Some("Loner-Strike's download server")) {
                Ok((got, true)) if got == m.size => match crate::setup::fetch::sha256(&download) {
                    Ok(h) if h == m.sha256 => break,
                    Ok(_) => "the copy didn't match its SHA-256".to_string(),
                    Err(e) => e.to_string(),
                },
                Ok((got, _)) => format!("only {got} of its {} bytes came", m.size),
                Err(e) => e.message(),
            };
            let Some(w) = waits.next() else {
                return Err(StoreError::Bad(format!("{}.", why.trim_end_matches('.'))));
            };
            self.update(id, |j| j.message = "Loner-Strike's download server didn't send it properly: trying again".into());
            std::thread::sleep(*w);
        }
        self.unpack(id, &download, &m.file, tmp, single)
    }

    /// Where this store puts maps (cstrike's, or a dedicated server's own game folder).
    pub fn maps_dir(&self) -> PathBuf {
        self.cstrike.join("maps")
    }

    pub fn job_list(&self) -> Vec<Job> {
        let mut jobs = self.jobs.lock().unwrap();
        // finished jobs are kept for ten minutes so the panel can show the result
        let now = sys::now();
        jobs.retain(|_, j| j.ended.map(|e| now - e <= 600.0).unwrap_or(true));
        let mut v: Vec<Job> = jobs.values().cloned().collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }

/// Runs an install on its own thread. A panic fails the job instead of leaving it
    /// "unpacking" forever (and blocking that mod's installs until a restart).
    fn spawn_install(self: Arc<Self>, id: String) {
        std::thread::spawn(move || {
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.install(&id))).is_err() {
                self.update(&id, |j| {
                    j.state = "error".into();
                    j.message = "Something went wrong installing it. Try again.".into();
                    j.ended = Some(sys::now());
                });
            }
        });
    }

        fn update(&self, id: &str, f: impl FnOnce(&mut Job)) {
        if let Some(j) = self.jobs.lock().unwrap().get_mut(id) {
            f(j);
        }
    }

    fn install(&self, id: &str) {
        let (mod_id, file_id, section) = {
            let jobs = self.jobs.lock().unwrap();
            let j = &jobs[id];
            (j.mod_id, j.file, j.section.clone())
        };
        let _ = std::fs::create_dir_all(&self.work);
        let tmp = sys::make_temp_dir(&self.work, "gb-");
        let res = match &tmp {
            Ok(tmp) if section == "maps" => self.install_into(id, mod_id, file_id, tmp).map(|(m, a, b, c)| (m, a, b, c, vec![])),
            Ok(tmp) if self.server && (section == "skins" || section == "players") => self.install_for_server(id, &section, mod_id, file_id, tmp),
            Ok(tmp) => self.install_content(id, &section, mod_id, file_id, tmp),
            Err(e) => Err(StoreError::Bad(e.to_string())),
        };
        if let Ok(tmp) = &tmp {
            let _ = std::fs::remove_dir_all(tmp);
        }
        // a server on another machine whose copy this is: what came goes up soon
        crate::servers::mark_changed_dir(&self.game_dir);
        let now = sys::now();
        // maps that came with no radar get one in the background (tools/autoradar.rs)
        if let (Ok((_, maps, ..)), Some(hl), Some(game)) = (&res, self.game_dir.parent(), self.game_dir.file_name().map(|n| n.to_string_lossy().to_string())) {
            for m in maps {
                crate::tools::autoradar::want(crate::tools::autoradar::Want { hl: hl.to_path_buf(), game: game.clone(), map: m.clone(), cache: Some(self.maps_cache.clone()), pass: false });
            }
        }
        match res {
            Ok((msg, maps, kept, skipped, replaced)) => self.update(id, |j| {
                j.replaced = replaced;
                j.state = "done".into();
                j.message = msg;
                j.maps = maps;
                j.kept = kept;
                j.skipped = skipped;
                j.ended = Some(now);
            }),
            Err(e) => self.update(id, |j| {
                j.state = "error".into();
                j.message = e.message();
                j.ended = Some(now);
            }),
        }
    }

    #[allow(clippy::type_complexity)]
    fn install_into(&self, id: &str, mod_id: i64, file_id: i64, tmp: &Path) -> Result<(String, Vec<String>, Vec<String>, Vec<String>), StoreError> {
        let bad = |m: &str| StoreError::Bad(m.to_string());
        let (info, src, fname) = self.source(id, "maps", mod_id, file_id, tmp, &[".bsp"])?;

        self.update(id, |j| j.message = "Copying map files".into());
        let (plan, skipped) = archive::plan(&src);
        let pick = self.jobs.lock().unwrap().get(id).and_then(|j| j.pick.clone());
        // (a pick of single files only - a map's sounds out of another download, setup's funmaps "files" - has no map)
        let files_only = pick.as_ref().is_some_and(|n| !n.is_empty() && n.iter().all(|x| x.contains('/')));
        let plan = match pick {
            Some(names) => pick_maps(plan, &names),
            None => plan,
        };
        if files_only && plan.is_empty() {
            return Err(bad("The files setup asked for aren't in that download."));
        }
        if !files_only && !plan.iter().any(|(_, d)| d.to_lowercase().ends_with(".bsp")) {
            return Err(bad("No map (.bsp) found in that download."));
        }
        // a Loner-Strike map that brings its creatures (creatures/creatures.ini): checked before
        // anything goes in, added to creatures.ini as its own block once the map is in
        let pack = if src.join("loner-strike.json").is_file() { crate::tools::creaturepack::find_pack(&src).map(|(_, t)| t) } else { None };
        // (and its custom weapons, weapons/weapons.ini: checked the same way, added as its block)
        let weapons = src.join("loner-strike.json").is_file() && src.join(crate::tools::weaponkind::BUNDLE_INI).is_file();
        // (named under the uploader's namespace: the community list's entry, else their name)
        let ns = if pack.is_some() || weapons {
            let idx = crate::tools::community::index_cached();
            crate::tools::community::install_namespace(idx.items.iter().find(|i| i.model == crate::tools::community::Model::Mod && i.gb == mod_id)).map_err(|e| bad(&e))?
        } else {
            String::new()
        };
        if let Some(t) = &pack {
            crate::tools::creaturepack::check_pack(&self.cstrike, t, &ns).map_err(|e| bad(&format!("{e} The map wasn't installed.")))?;
        }
        if weapons {
            crate::tools::weaponkind::read_pack(&src, &ns).map_err(|e| bad(&format!("{e} The map wasn't installed.")))?;
        }
        // (a map that names a model or sprite neither the download nor the game has crashes the
        // game or server the moment it loads: refused, with what's missing named)
        let provided: HashSet<String> = plan.iter().map(|(_, d)| d.to_lowercase().replace('\\', "/")).collect();
        let game_dirs: Vec<PathBuf> = ["cstrike", "valve", "czero", "cstrike_downloads", "valve_downloads"].iter().filter_map(|g| self.cstrike.parent().map(|hl| hl.join(g))).collect();
        for (path, dest) in &plan {
            if !dest.to_lowercase().ends_with(".bsp") {
                continue;
            }
            let missing = missing_map_files(path, &provided, &game_dirs);
            if !missing.is_empty() {
                let shown: Vec<String> = missing.iter().take(3).cloned().collect();
                let more = if missing.len() > 3 { format!(" and {} more", missing.len() - 3) } else { String::new() };
                return Err(bad(&format!(
                    "This download is missing files its map needs ({}{more}), so loading it would crash the game. It wasn't installed.",
                    shown.join(", ")
                )));
            }
        }
        let stem = |d: &str| {
            let b = d.rsplit('/').next().unwrap_or(d);
            b[..b.len() - 4].to_string()
        };
        let (mut installed, mut kept, mut maps, mut already, mut shared) = (vec![], vec![], vec![], vec![], vec![]);
        let valve = self.cstrike.parent().map(|hl| hl.join("valve"));
        for (path, dest) in &plan {
            // (a file named like one of Half-Life's own (valve/) isn't put in cstrike, where it would
            // replace that sound or sprite on every other map too: the map uses the game's.
            // some maps bring Condition Zero's cricket.wav and computalk2.wav under stock names)
            if !dest.to_lowercase().ends_with(".bsp") && !self.cstrike.join(dest).exists() && valve.as_ref().is_some_and(|v| exists_ci(v, dest)) {
                kept.push(dest.clone());
                continue;
            }
            let full = self.cstrike.join(dest);
            // map hints that are here already (someone's own, or restored from a backup) stay,
            // whichever game folder they're in: the download's are for a map with none
            if hints_file(dest) && !full.exists() && game_dirs.iter().any(|d| exists_ci(d, dest)) {
                kept.push(dest.clone());
                continue;
            }
            if full.exists() {
                if dest.to_lowercase().ends_with(".bsp") {
                    already.push(stem(dest));
                }
                if archive::same_file(path, &full) {
                    shared.push(dest.clone());
                } else {
                    kept.push(dest.clone());
                }
                continue;
            }
            if let Some(d) = full.parent() {
                std::fs::create_dir_all(d).map_err(|e| StoreError::Bad(e.to_string()))?;
            }
            content::replace_with(path, &full).map_err(|e| StoreError::Bad(e.to_string()))?;
            installed.push(dest.clone());
            if dest.to_lowercase().ends_with(".bsp") {
                maps.push(stem(dest));
            }
        }

        if let Some(t) = &pack {
            let key = crate::tools::communitylib::dir_name(crate::tools::community::Model::Mod, mod_id);
            crate::tools::creaturepack::install_pack(&self.cstrike, &key, t, Some(&src), &ns).map_err(|e| bad(&e))?;
        }
        if weapons {
            let key = crate::tools::communitylib::dir_name(crate::tools::community::Model::Mod, mod_id);
            crate::tools::weaponkind::install_bundle(&self.cstrike, &src, &key, &ns).map_err(|e| bad(&e))?;
        }
        if !maps.is_empty() || !installed.is_empty() {
            self.save_shot(&info, &maps);
            let _g = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
            let mut rec = self.records();
            let old = rec.get(&mod_id.to_string()).cloned().unwrap_or(json!({}));
            let merge = |key: &str, new: &[String]| {
                let mut set: Vec<String> = old[key].as_array().into_iter().flatten().map(s).chain(new.iter().cloned()).collect();
                set.sort();
                set.dedup();
                set
            };
            let author = s(&info["author"]);
            // (credits: the terms downloaded under, and each installed file's SHA-256, so the file is
            // traced back here wherever it's copied later)
            let mut hashes = old["hashes"].as_object().cloned().unwrap_or_default();
            if let Value::Object(h) = crate::tools::credits::hashes(&installed.iter().map(|d| (d.clone(), self.cstrike.join(d))).collect::<Vec<_>>()) {
                hashes.extend(h);
            }
            rec.insert(
                mod_id.to_string(),
                json!({
                    "name": info["name"], "author": if author.is_empty() { "GameBanana".into() } else { author },
                    "url": info["url"], "file": fname, "date": sys::now() as i64,
                    "maps": merge("maps", &maps), "files": merge("files", &installed), "shared": merge("shared", &shared),
                    "rights": if info["licence"].is_object() { info["licence"].clone() } else { old["rights"].clone() }, "hashes": hashes,
                }),
            );
            self.save_records(&rec).map_err(|e| StoreError::Bad(e.to_string()))?;
            *self.maps_cache.lock().unwrap() = None;
        }
        let msg = if !maps.is_empty() {
            let mut m = format!("Installed {}", maps.join(", "));
            if !already.is_empty() {
                m += &format!(". You already had {}.", already.join(", "));
            }
            m
        } else if !already.is_empty() {
            format!("You already have {}. Nothing was replaced.", already.join(", "))
        } else {
            "Nothing new to install.".into()
        };
        Ok((msg, maps, kept, skipped))
    }

    /// Downloads a file to `out`: the bytes that came, and whether it ended properly (false:
    /// cut off part way).
    fn download(&self, id: &str, file_id: i64, out: &Path, size: u64) -> Result<(u64, bool), StoreError> {
        self.update(id, |j| j.message = "Downloading".into());
        self.download_from(id, &format!("{}/{file_id}", self.sources.dl), &self.sources.gb_hosts, out, size, None)
    }

    /// `download` from any address, ending up only on `hosts` (`from`: the server's name for an
    /// error; None: GameBanana's, "couldn't reach GameBanana")
    fn download_from(&self, id: &str, url: &str, hosts: &[String], out: &Path, size: u64, from: Option<&str>) -> Result<(u64, bool), StoreError> {
        use std::io::{Read, Write};
        self.update(id, |j| {
            j.state = "downloading".into();
            j.size = size;
        });
        let mut r = sys::http()
            .get(url)
            .header("User-Agent", USER_AGENT)
            .timeout(Duration::from_secs(60 * 60))
            .send()
            .map_err(|_| from.map_or(StoreError::Net, |f| StoreError::Bad(format!("couldn't reach {f}"))))?;
        let host = r.url().host_str().unwrap_or("").to_lowercase();
        if !hosts.iter().any(|h| host == *h || host.ends_with(&format!(".{h}"))) {
            return Err(StoreError::Bad(format!("The download was redirected somewhere unexpected ({host}).")));
        }
        if !r.status().is_success() {
            return Err(from.map_or(StoreError::Net, |f| StoreError::Bad(format!("{f} answered {}", r.status().as_u16()))));
        }
        let mut f = std::fs::File::create(out).map_err(|e| StoreError::Bad(e.to_string()))?;
        let mut buf = vec![0u8; 256 * 1024];
        let mut got: u64 = 0;
        loop {
            let n = match r.read(&mut buf) {
                Ok(n) => n,
                // cut off part way: fetch asks again
                Err(_) if got > 0 => return Ok((got, false)),
                Err(_) => return Err(StoreError::Net),
            };
            if n == 0 {
                break;
            }
            got += n as u64;
            if got > MAX_DOWNLOAD {
                return Err(StoreError::Bad("That download is over 1.5 GB.".into()));
            }
            f.write_all(&buf[..n]).map_err(|e| StoreError::Bad(e.to_string()))?;
            self.update(id, |j| j.got = got);
        }
        Ok((got, true))
    }

    fn save_shot(&self, info: &Value, maps: &[String]) {
        let Some(url) = info["images"].as_array().and_then(|a| a.first()).and_then(|v| v.as_str()) else { return };
        // a missing picture isn't worth failing the install over
        if let Some(data) = get_bytes(url, 4 * 1024 * 1024) {
            for m in maps {
                let _ = sys::write_atomic(&self.shots.join(format!("{}.jpg", m.to_lowercase())), &data);
            }
        }
    }

    /// Downloads and unpacks a file into tmp/x (shared by maps and the rest).
    /// `expect`: a file with a backup copy, whose SHA-256 GameBanana's file must have.
    fn fetch(&self, id: &str, info: &Value, file_id: i64, tmp: &Path, single: &[&str], expect: Option<&Mirrored>) -> Result<(PathBuf, String), StoreError> {
        let f = info["files"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|x| x["id"].as_i64() == Some(file_id))
            .cloned()
            .ok_or_else(|| StoreError::Bad("That file is no longer on GameBanana.".into()))?;
        let fname = s(&f["file"]);
        if f["supported"] != json!(true) {
            return Err(StoreError::Bad(format!("{fname} isn't an archive the app can open.")));
        }
        let size = f["size"].as_u64().unwrap_or(0);
        if size > MAX_DOWNLOAD {
            return Err(StoreError::Bad("That download is over 1.5 GB.".into()));
        }
        let ext = archive::ext_of(&fname).to_lowercase();
        let download = tmp.join(format!("download{ext}"));
        // an empty or cut-off file (GameBanana busy) is downloaded again, not unpacked into
        // nothing ("No map found"). GameBanana's size can be a little off, so one that ended
        // properly and is nearly all there counts, and a cut-off or clearly short one is asked
        // for again.
        let mut waits = self.sources.waits.iter();
        loop {
            let (got, ended) = self.download(id, file_id, &download, size)?;
            if ended && got > 0 && got >= size - size / 10 {
                break;
            }
            let Some(w) = waits.next() else {
                return Err(StoreError::Bad(BUSY.into()));
            };
            self.update(id, |j| j.message = "GameBanana is busy: trying again".into());
            std::thread::sleep(*w);
        }
        if let Some(m) = expect {
            let h = crate::setup::fetch::sha256(&download).map_err(|e| StoreError::Bad(e.to_string()))?;
            if h != m.sha256 {
                return Err(StoreError::Bad(format!("GameBanana's {fname} isn't the file Loner-Strike checked (it changed).")));
            }
        }
        self.unpack(id, &download, &fname, tmp, single)
    }

    /// Unpacks a downloaded file (`fname`: its name on GameBanana) into tmp/x.
    fn unpack(&self, id: &str, download: &Path, fname: &str, tmp: &Path, single: &[&str]) -> Result<(PathBuf, String), StoreError> {
        let ext = archive::ext_of(fname).to_lowercase();
        self.update(id, |j| {
            j.state = "unpacking".into();
            j.message = "Unpacking".into();
        });
        let src = tmp.join("x");
        let _ = std::fs::remove_dir_all(&src);
        std::fs::create_dir_all(&src).map_err(|e| StoreError::Bad(e.to_string()))?;
        if single.contains(&ext.as_str()) {
            // only the file name from GameBanana, never a path
            let base = Path::new(&fname.replace('\\', "/")).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| format!("file{ext}"));
            std::fs::rename(download, src.join(base)).map_err(|e| StoreError::Bad(e.to_string()))?;
        } else if self.jobs.lock().unwrap().get(id).is_some_and(|j| j.strict) {
            // a Community creation: only a zip, every name checked, nothing nested unpacked
            archive::extract_strict(download, &src, MAX_UNPACKED).map_err(StoreError::Bad)?;
        } else {
            archive::extract(download, &src, MAX_UNPACKED).map_err(StoreError::Bad)?;
            archive::extract_nested(&src).map_err(StoreError::Bad)?;
        }
        Ok((src, fname.to_string()))
    }

    /// A weapon skin or player model for a dedicated server: under its own names, for
    /// gm_content.amxx to swap in (see servercontent.rs).
    #[allow(clippy::type_complexity)]
    fn install_for_server(&self, id: &str, section: &str, mod_id: i64, file_id: i64, tmp: &Path) -> Result<(String, Vec<String>, Vec<String>, Vec<String>, Vec<String>), StoreError> {
        let (info, src, _) = self.source(id, section, mod_id, file_id, tmp, &[".mdl"])?;
        self.update(id, |j| j.message = "Adding it to the server".into());
        let files = archive::walk(&src);
        let info = json!({"name": info["name"], "author": info["author"], "url": info["url"]});
        let placed = crate::servercontent::add(&self.game_dir, section, mod_id, &info, &files).map_err(StoreError::Bad)?;
        let what = if section == "skins" { "Skin" } else { "Player model" };
        Ok((format!("{what} added to this server. Players download it when they join, from the next map."), vec![], placed, vec![], vec![]))
    }

    #[allow(clippy::type_complexity)]
    fn install_content(&self, id: &str, section: &str, mod_id: i64, file_id: i64, tmp: &Path) -> Result<(String, Vec<String>, Vec<String>, Vec<String>, Vec<String>), StoreError> {
        let sec = content::section(section).ok_or_else(|| StoreError::Bad("unknown section".into()))?;
        let key = content::record_key(sec, mod_id, &self.game_dir);
        if self.content.for_game(&self.game_dir).contains_key(&key) {
            return Err(StoreError::Bad("That's already installed. Remove it first to install another version.".into()));
        }
        let (info, src, fname) = self.source(id, section, mod_id, file_id, tmp, &[".mdl", ".wav", ".spr", ".wad", ".bmp", ".tga"])?;

        self.update(id, |j| j.message = "Copying files".into());
        let files = archive::walk(&src);
        let rels: Vec<Vec<String>> = files.iter().map(|p| archive::rel_parts(&src, p)).collect();
        let existing = content::Existing::scan(&self.game_dirs());
        let (plan, mut skipped) = content::plan(sec.key, &rels, &existing);
        // (a creature, weapon or class maker's own folder, models/gb<id>/ and the like, only through
        // that maker's own list: never planted by another download)
        let (plan, kept_out): (Vec<_>, Vec<_>) = plan.into_iter().partition(|(_, d)| !archive::creature_folder(d));
        skipped.extend(kept_out.into_iter().map(|(_, d)| format!("{d} (a creature maker's own folder)")));
        // never replace what the installer or a map download put there
        let theirs = content::installer_files(&self.game_dir);
        let maps_files: HashSet<String> = if self.game_dir == self.cstrike {
            self.records()
                .values()
                .flat_map(|r| r["files"].as_array().cloned().unwrap_or_default())
                .map(|f| s(&f).to_lowercase())
                .collect()
        } else {
            HashSet::new()
        };
        let mut chosen = Vec::new();
        for (i, dest) in plan {
            let actual = content::resolve(&self.game_dir, &dest).1.to_lowercase();
            if theirs.contains(&actual) || maps_files.contains(&actual) {
                skipped.push(format!("{dest} (part of Loner-Strike or a map, so it wasn't replaced)"));
                continue;
            }
            chosen.push((files[i].clone(), dest));
        }
        if chosen.is_empty() {
            return Err(StoreError::Bad(format!("Nothing in that download fits {}.", sec.label.to_lowercase())));
        }
        let _g = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        let (entries, replaced) = self.content.install(&self.game_dir, &key, &chosen).map_err(StoreError::Bad)?;
        let mut rec = self.content.load();
        let seq = rec.values().filter_map(|r| r["seq"].as_i64()).max().unwrap_or(0) + 1;
        let author = s(&info["author"]);
        let count = entries.len();
        // (credits: the terms downloaded under, and each installed file's SHA-256)
        let hashes = crate::tools::credits::hashes(&chosen.iter().map(|(src, dest)| (dest.clone(), src.clone())).collect::<Vec<_>>());
        rec.insert(
            key,
            json!({
                "section": sec.key, "name": info["name"], "author": if author.is_empty() { "GameBanana".into() } else { author },
                "url": info["url"], "file": fname, "date": sys::now() as i64, "seq": seq,
                "game": self.game_dir.to_string_lossy(), "files": entries,
                "rights": info["licence"], "hashes": hashes,
            }),
        );
        if let Err(e) = self.content.save(&rec) {
            // without a record it couldn't be undone later, so undo it now
            let _ = self.content.uninstall_entry(&self.game_dir, &rec[&content::record_key(sec, mod_id, &self.game_dir)]);
            return Err(StoreError::Bad(e.to_string()));
        }
        let msg = match (count, replaced.len()) {
            (0, _) => "Nothing new to install: you already have exactly these files.".to_string(),
            (n, 0) => crate::i18n::Msg::plural("gamebanana.installedFiles", "Installed {{name}} ({{count}} file).", "Installed {{name}} ({{count}} files).").count(n).arg("name", &s(&info["name"])).en(),
            (n, r) => crate::i18n::Msg::plural("gamebanana.installedFilesReplacingOriginalsCome", "Installed {{name}} ({{count}} file, replacing {{replaced}}; the originals come back if you remove it).", "Installed {{name}} ({{count}} files, replacing {{replaced}}; the originals come back if you remove it).").count(n).arg("name", &s(&info["name"])).arg("replaced", &r).en(),
        };
        skipped.truncate(40);
        Ok((msg, vec![], vec![], skipped, replaced))
    }

    // ---- uninstalling ---------------------------------------------------
    /// Removes a map download (kept for setup): the maps it removed.
    pub fn uninstall(&self, mod_id: i64) -> Result<Vec<String>, StoreError> {
        self.uninstall_maps(mod_id).map(|(gone, _)| gone)
    }

    /// Removes a download: {"maps": [...]} for a map download, {"maps": [], "files": [...]} for the rest.
    pub fn uninstall_section(&self, section: &str, mod_id: i64) -> Result<Value, StoreError> {
        let sec = content::section(section).ok_or_else(|| StoreError::Bad("unknown section".into()))?;
        if sec.key == "maps" {
            let key = crate::tools::communitylib::dir_name(crate::tools::community::Model::Mod, mod_id);
            // the custom weapons it brought stay while something else here uses one (its own maps don't count)
            let own_maps: Vec<String> = self.records().get(&mod_id.to_string()).map(|r| r["maps"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(String::from)).collect()).unwrap_or_default();
            crate::tools::weaponkind::guard(&self.cstrike, &key, &crate::tools::weaponkind::Except { maps: own_maps, mode: String::new(), creatures: true }).map_err(StoreError::Bad)?;
            let (maps, kept) = self.uninstall_maps(mod_id)?;
            // the shared creatures it brought (its block in creatures.ini; types another item brings stay)
            let files = crate::tools::creaturepack::uninstall_pack(&self.cstrike, &key).map_err(StoreError::Bad)?;
            // and its custom weapons (their block in weapons.ini, the files only they wrote)
            crate::tools::weaponsend::drop_block(&self.cstrike, &key).map_err(StoreError::Bad)?;
            let mut v = if files.is_empty() { json!({"maps": maps}) } else { json!({"maps": maps, "files": files}) };
            // maps that come with Loner-Strike: their files stay (the app's own), only the download is forgotten
            if !kept.is_empty() {
                v["kept"] = json!(kept);
            }
            return Ok(v);
        }
        if self.server && (sec.key == "skins" || sec.key == "players") {
            let files = crate::servercontent::remove(&self.game_dir, sec.key, mod_id).map_err(StoreError::Bad)?;
            return Ok(json!({"maps": [], "files": files}));
        }
        let key = content::record_key(sec, mod_id, &self.game_dir);
        if !self.content.for_game(&self.game_dir).contains_key(&key) {
            return Err(StoreError::Bad("That download isn't installed from the app.".into()));
        }
        let _g = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
        let r = self.content.uninstall(&key).map_err(StoreError::Bad)?;
        let files: Vec<String> = r["files"].as_array().into_iter().flatten().map(|f| s(&f["path"])).collect();
        Ok(json!({"maps": [], "files": files}))
    }

    /// (the maps it took out, the maps that come with Loner-Strike and stayed)
    fn uninstall_maps(&self, mod_id: i64) -> Result<(Vec<String>, Vec<String>), StoreError> {
        let builtin = AppFiles::open(&self.game_dir, &self.cstrike);
        let maps = {
            let _g = RECORDS.lock().unwrap_or_else(|e| e.into_inner());
            let mut rec = self.records();
            let r = rec.remove(&mod_id.to_string()).ok_or_else(|| StoreError::Bad("That download isn't installed from the app.".into()))?;
            // files another download also needs stay; one it only shared (it was here already when
            // that one came in) becomes its own now, so it goes when that one does (U3, c13 Arch
            // bench: two kart maps' sounds, a skybox and a wad stayed after both were removed)
            hand_over_shared(&mut rec, &r);
            let needed: HashSet<String> = rec
                .values()
                .flat_map(|o| o["files"].as_array().into_iter().flatten().chain(o["shared"].as_array().into_iter().flatten()))
                .map(|f| s(f).to_lowercase())
                .collect();
            for dest in r["files"].as_array().into_iter().flatten().map(s) {
                // (and never a file Loner-Strike itself put there: br_valley tried from Community, then
                // removed, keeps the built-in map)
                if needed.contains(&dest.to_lowercase()) || crate::maps::is_stock_file(&dest) || builtin.has(&dest) {
                    continue;
                }
                if let Some(full) = inside(&self.cstrike, &dest) {
                    // map hints someone changed since are theirs: they outlive the download (and
                    // an update, which takes the old version out first)
                    if hints_file(&dest) && r["hashes"][dest.as_str()].as_str().is_none_or(|h| h != crate::tools::credits::sha256_file(&full)) {
                        continue;
                    }
                    if full.is_file() {
                        let _ = std::fs::remove_file(full);
                    }
                }
            }
            let maps: Vec<String> = r["maps"].as_array().into_iter().flatten().map(s).collect();
            for m in &maps {
                // (a built-in map's bot navigation and knowledge are the app's: they stay)
                if !archive::safe_map(m) || crate::maps::ships_with_app(m) {
                    continue;
                }
                // the radar auto radar made for it (and a .res made only for that)
                crate::tools::autoradar::forget(&self.cstrike, m);
                // navigation the bots learned for it, and the cached picture
                for p in [
                    self.cstrike.join("maps").join(format!("{m}.nav")),
                    self.game_dir.join("maps").join(format!("{m}.nav")),
                    self.cstrike.join("maps").join(format!("{m}.lsv")),
                    self.game_dir.join("maps").join(format!("{m}.lsv")),
                    self.shots.join(format!("{}.jpg", m.to_lowercase())),
                ] {
                    if p.is_file() {
                        let _ = std::fs::remove_file(p);
                    }
                }
            }
            self.save_records(&rec).map_err(|e| StoreError::Bad(e.to_string()))?;
            maps
        };
        *self.maps_cache.lock().unwrap() = None;
        let (kept, gone): (Vec<String>, Vec<String>) = maps.into_iter().partition(|m| crate::maps::ships_with_app(m));
        Ok((gone, kept))
    }
}

/// A download being removed (`gone`): each file it put in that another download only shared becomes
/// that one's own (out of its "shared", into its "files", with the file's hash), the first such one.
fn hand_over_shared(rec: &mut serde_json::Map<String, Value>, gone: &Value) {
    let low = |v: &Value| s(v).to_lowercase();
    for dest in gone["files"].as_array().into_iter().flatten() {
        let key = low(dest);
        // (another download owns it as well: nothing to hand over)
        if rec.values().any(|o| o["files"].as_array().is_some_and(|f| f.iter().any(|x| low(x) == key))) {
            continue;
        }
        let Some(other) = rec.values_mut().find(|o| o["shared"].as_array().is_some_and(|f| f.iter().any(|x| low(x) == key))) else { continue };
        let name = other["shared"].as_array().and_then(|f| f.iter().find(|x| low(x) == key)).cloned().unwrap_or_else(|| dest.clone());
        if let Some(shared) = other["shared"].as_array_mut() {
            shared.retain(|x| low(x) != key);
        }
        match other["files"].as_array_mut() {
            Some(files) => files.push(name.clone()),
            None => other["files"] = Value::from(vec![name.clone()]),
        }
        if let Some(h) = gone["hashes"].get(s(dest)) {
            if !other["hashes"].is_object() {
                other["hashes"] = json!({});
            }
            other["hashes"][s(&name)] = h.clone();
        }
    }
}

/// The files Loner-Strike itself put in a game: its own maps (maps/ and overviews/ files named
/// for maps::LONER_MAPS) and everything setup's install record lists. A community download's
/// Remove never takes them (W2).
struct AppFiles(HashSet<String>);

impl AppFiles {
    fn open(game_dir: &Path, cstrike: &Path) -> AppFiles {
        let mut set = HashSet::new();
        for d in [game_dir, cstrike] {
            set.extend(crate::setup::record::Record::open(d).data.files.keys().map(|k| k.replace('\\', "/").to_lowercase()));
        }
        AppFiles(set)
    }

    fn has(&self, rel: &str) -> bool {
        let r = rel.replace('\\', "/").to_lowercase();
        let named_for_ours = ["maps/", "overviews/"].iter().any(|d| {
            r.strip_prefix(d).is_some_and(|f| !f.contains('/') && crate::maps::ships_with_app(f.split('.').next().unwrap_or("")))
        });
        named_for_ours || self.0.contains(&r)
    }
}

/// A map's hints or tactics for the bots (tools/hints.rs, tools/tactics.rs).
fn hints_file(rel: &str) -> bool {
    let low = rel.to_ascii_lowercase();
    low.ends_with(".lsh") || low.ends_with(".lsp")
}

/// base/rel, only if rel stays inside base (no .., no absolute paths).
fn inside(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut out = base.to_path_buf();
    for part in rel.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => return None,
            p if p.contains(':') => return None,
            p => out.push(p),
        }
    }
    (out != base).then_some(out)
}


/// Whether `rel` (a/b/c) is under `base`, whatever the case of each part (Windows and the
/// Mac don't care; a server on Linux would, but the game asks with the case it was given).
fn exists_ci(base: &Path, rel: &str) -> bool {
    let mut dir = base.to_path_buf();
    for part in rel.split('/').filter(|p| !p.is_empty()) {
        let exact = dir.join(part);
        if exact.exists() {
            dir = exact;
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&dir) else { return false };
        match rd.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(part)) {
            Some(e) => dir = e.path(),
            None => return false,
        }
    }
    dir.exists()
}

/// A map's entity lump as text (None: not a Half-Life map).
fn entity_text(bsp: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(bsp).ok()?;
    let mut head = [0u8; 12];
    if f.read_exact(&mut head).is_err() || i32::from_le_bytes(head[0..4].try_into().unwrap()) != 30 {
        return None;
    }
    let ofs = u32::from_le_bytes(head[4..8].try_into().unwrap()) as u64;
    let len = (u32::from_le_bytes(head[8..12].try_into().unwrap()) as usize).min(8 * 1024 * 1024);
    let mut ents = vec![0u8; len];
    f.seek(SeekFrom::Start(ofs)).ok()?;
    f.read_exact(&mut ents).ok()?;
    Some(String::from_utf8_lossy(&ents).into_owned())
}

/// The files outside the map a map names (paths under cstrike, lower case): its entities'
/// models, sprites and sounds, the sky's six sides, and its wads (by file name).
fn map_needs(bsp: &Path) -> HashSet<String> {
    let mut out = HashSet::new();
    let Some(text) = entity_text(bsp) else { return out };
    static PAIR: OnceLock<Regex> = OnceLock::new();
    let re = PAIR.get_or_init(|| Regex::new(r#""([^"]*)"\s*"([^"]*)""#).unwrap());
    for c in re.captures_iter(&text) {
        let key = c[1].to_lowercase();
        let value = c[2].trim().replace('\\', "/").to_lowercase().split('/').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/");
        if key == "skyname" && !value.is_empty() {
            out.extend(["bk", "dn", "ft", "lf", "rt", "up"].iter().map(|s| format!("gfx/env/{value}{s}.tga")));
        } else if key == "wad" {
            out.extend(value.split(';').filter_map(|w| w.rsplit('/').next()).filter(|w| !w.is_empty()).map(String::from));
        } else if value.ends_with(".mdl") || value.ends_with(".spr") {
            out.insert(value);
        } else if value.ends_with(".wav") || value.ends_with(".mp3") {
            out.insert(if value.starts_with("sound/") { value } else { format!("sound/{value}") });
        }
    }
    out
}

/// A plan cut down to the named maps (a map pack setup takes a few maps from): each map's own
/// files in maps/ and overviews/, and the other files those maps name (`map_needs`, and the
/// lines of their .res lists). The pack's other maps and their files stay out.
pub fn pick_maps(plan: Vec<(PathBuf, String)>, names: &[String]) -> Vec<(PathBuf, String)> {
    // (a name with a "/" is a file's own path under cstrike, taken as it is - a funmaps entry's "files")
    let files: HashSet<String> = names.iter().filter(|n| n.contains('/')).map(|n| n.replace('\\', "/").to_lowercase()).collect();
    let want: HashSet<String> = names.iter().filter(|n| !n.contains('/')).map(|n| n.to_lowercase()).collect();
    // maps/x.bsp, maps/x.res, overviews/x.txt...: whether x is one of the maps
    let own = |d: &str| {
        let file = d.strip_prefix("maps/").or_else(|| d.strip_prefix("overviews/"));
        file.map(|f| f.rsplit_once('.').map(|(s, _)| s).unwrap_or(f)).is_some_and(|s| want.contains(s))
    };
    let mut needs = HashSet::new();
    for (path, dest) in &plan {
        let d = dest.to_lowercase();
        if !own(&d) {
            continue;
        }
        if d.ends_with(".bsp") {
            needs.extend(map_needs(path));
        } else if d.ends_with(".res") {
            let text = std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
            for line in text.lines() {
                let line = line.split("//").next().unwrap_or_default().trim().replace('\\', "/").to_lowercase();
                if !line.is_empty() {
                    needs.insert(line.trim_start_matches('/').to_string());
                }
            }
        }
    }
    plan.into_iter()
        .filter(|(_, dest)| {
            let d = dest.to_lowercase();
            if files.contains(&d) {
                return true;
            }
            if d.starts_with("maps/") || d.starts_with("overviews/") {
                own(&d)
            } else {
                needs.contains(&d) || (d.ends_with(".wad") && d.rsplit('/').next().is_some_and(|w| needs.contains(w)))
            }
        })
        .collect()
}

/// The models and sprites a map's entities name (its entity lump) that neither the download
/// (`provided`, paths under cstrike, lower case) nor the game's folders have. Brush models
/// ("*12") are inside the map. A file that can't be read as a map names nothing.
pub fn missing_map_files(bsp: &Path, provided: &HashSet<String>, game_dirs: &[PathBuf]) -> Vec<String> {
    let Some(text) = entity_text(bsp) else { return vec![] };
    static NAMED: OnceLock<Regex> = OnceLock::new();
    let re = NAMED.get_or_init(|| Regex::new(r#"(?i)"([^"*][^"]*\.(?:mdl|spr))""#).unwrap());
    let mut out: Vec<String> = re
        .captures_iter(&text)
        .map(|c| {
            let p = c[1].replace('\\', "/").to_lowercase();
            p.split('/').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("/")
        })
        .filter(|rel| !provided.contains(rel) && !game_dirs.iter().any(|g| exists_ci(g, rel)))
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn finds_missing_map_files() {
        let d = std::env::temp_dir().join(format!("ls-gbmiss-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("game/models")).unwrap();
        std::fs::write(d.join("game/models/Chick.mdl"), b"x").unwrap();
        let ents = b"{\n\"classname\" \"worldspawn\"\n}\n{\n\"model\" \"models/chick.mdl\"\n}\n{\n\"model\" \"models\\dt_plant1.mdl\"\n}\n{\n\"model\" \"*3\"\n}\n{\n\"model\" \"sprites/glow.spr\"\n}\n";
        let mut bsp = Vec::new();
        bsp.extend_from_slice(&30i32.to_le_bytes());
        bsp.extend_from_slice(&12u32.to_le_bytes());
        bsp.extend_from_slice(&(ents.len() as u32).to_le_bytes());
        bsp.extend_from_slice(ents);
        let p = d.join("m.bsp");
        std::fs::write(&p, &bsp).unwrap();
        let provided: HashSet<String> = ["sprites/glow.spr".to_string()].into_iter().collect();
        assert_eq!(missing_map_files(&p, &provided, &[d.join("game")]), vec!["models/dt_plant1.mdl".to_string()]);
        assert!(missing_map_files(&d.join("nope.bsp"), &provided, &[]).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    use super::*;

    #[test]
    fn html_to_text() {
        assert_eq!(plain("<p>Hello&nbsp;<b>world</b></p><br/>A &amp; B", 1200), "Hello\u{a0}world\n\nA & B");
        assert_eq!(plain("abcdef", 3), "abc…");
    }

    #[test]
    fn uninstall_stays_inside_cstrike() {
        let base = Path::new("/game/cstrike");
        assert_eq!(inside(base, "maps/a.bsp"), Some(base.join("maps").join("a.bsp")));
        assert_eq!(inside(base, "../liblist.gam"), None);
        assert_eq!(inside(base, "maps/../../x"), None);
        assert_eq!(inside(base, "C:/Windows/x"), None);
        assert_eq!(inside(base, ""), None);
    }

    #[test]
    fn uninstall_keeps_files_that_come_with_loner_strike() {
        // br_valley installed by Community's Try it over the built-in one, then removed: the
        // download is forgotten, the map's files, nav and knowledge stay; what only it added goes
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "store-builtin-").unwrap();
        let hl = root.join("hl");
        let app = root.join("app");
        let cs = hl.join("cstrike");
        for d in ["maps", "overviews", "models/gb1", "sound/loner", "addons/loner-strike"] {
            std::fs::create_dir_all(cs.join(d)).unwrap();
        }
        std::fs::create_dir_all(&app).unwrap();
        for f in ["maps/br_valley.bsp", "maps/br_valley.res", "maps/br_valley.nav", "maps/br_valley.lsv", "overviews/br_valley.bmp", "models/gb1/crate.mdl", "sound/loner/hi.wav"] {
            std::fs::write(cs.join(f), b"x").unwrap();
        }
        // a file setup put in (the app's own), listed in its install record
        std::fs::write(cs.join("addons/loner-strike/record.json"), r#"{"files": {"sound/loner/hi.wav": {}}}"#).unwrap();
        let rec = json!({"741494": {"name": "br_valley", "author": "jamGB", "maps": ["br_valley"],
            "files": ["maps/br_valley.bsp", "maps/br_valley.res", "overviews/br_valley.bmp", "models/gb1/crate.mdl", "sound/loner/hi.wav"], "shared": []}});
        std::fs::write(app.join("installed_maps.json"), rec.to_string()).unwrap();
        let store = MapStore::new(&hl, &cs, &app, Arc::new(Mutex::new(None)));
        let v = store.uninstall_section("maps", 741494).unwrap();
        assert_eq!(v, json!({"maps": [], "kept": ["br_valley"]}), "{v}");
        for kept in ["maps/br_valley.bsp", "maps/br_valley.res", "maps/br_valley.nav", "maps/br_valley.lsv", "overviews/br_valley.bmp", "sound/loner/hi.wav"] {
            assert!(cs.join(kept).exists(), "{kept} comes with Loner-Strike: it stays");
        }
        assert!(!cs.join("models/gb1/crate.mdl").exists(), "what only the download added goes");
        assert!(!store.records().contains_key("741494"), "the download is forgotten");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn uninstall_keeps_shared_files() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "store-").unwrap();
        let hl = root.join("hl");
        let app = root.join("app");
        std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        for f in ["maps/de_a.bsp", "maps/de_a.nav", "shared.wad", "maps/de_b.bsp"] {
            std::fs::write(hl.join("cstrike").join(f), b"x").unwrap();
        }
        std::fs::write(hl.join("liblist.gam"), b"keep").unwrap();
        let rec = json!({
            "1": {"name": "A", "author": "x", "maps": ["de_a"], "files": ["maps/de_a.bsp", "shared.wad", "../liblist.gam"], "shared": []},
            "2": {"name": "B", "author": "y", "maps": ["de_b"], "files": ["maps/de_b.bsp"], "shared": ["shared.wad"]},
        });
        std::fs::write(app.join("installed_maps.json"), rec.to_string()).unwrap();
        let store = MapStore::new(&hl, &hl.join("czero"), &app, Arc::new(Mutex::new(None)));
        assert_eq!(store.authors().get("de_b").map(String::as_str), Some("y"));
        assert_eq!(store.uninstall_section("maps", 1).unwrap(), json!({"maps": ["de_a"]}));
        assert!(!hl.join("cstrike/maps/de_a.bsp").exists());
        assert!(!hl.join("cstrike/maps/de_a.nav").exists());
        assert!(hl.join("cstrike/shared.wad").exists());
        assert!(hl.join("liblist.gam").exists());
        assert!(store.uninstall_section("maps", 1).is_err());
        assert!(store.records().contains_key("2"));
        // U3: B only shared the wad, but with A gone it's B's own, so it goes with B
        assert!(store.records()["2"]["files"].as_array().unwrap().iter().any(|f| f == "shared.wad"));
        assert!(store.records()["2"]["shared"].as_array().unwrap().is_empty());
        assert_eq!(store.uninstall_section("maps", 2).unwrap(), json!({"maps": ["de_b"]}));
        assert!(!hl.join("cstrike/shared.wad").exists() && !hl.join("cstrike/maps/de_b.bsp").exists());
        assert!(hl.join("liblist.gam").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Map hints someone made or changed aren't removed with the map; the map's own are.
    #[test]
    fn uninstall_keeps_peoples_hints() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "storehints-").unwrap();
        let (hl, app) = (root.join("hl"), root.join("app"));
        let cs = hl.join("cstrike");
        std::fs::create_dir_all(cs.join("maps")).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        for m in ["de_same", "de_edited", "de_old"] {
            std::fs::write(cs.join(format!("maps/{m}.bsp")), b"x").unwrap();
            std::fs::write(cs.join(format!("maps/{m}.lsh")), b"lsh 1\ncamp 1 2 3\n").unwrap();
        }
        let sum = crate::tools::credits::sha256_file(&cs.join("maps/de_same.lsh"));
        std::fs::write(cs.join("maps/de_edited.lsh"), b"lsh 1\ncamp 9 9 9\n").unwrap();
        // (de_old: from before installs noted what's in their files)
        let rec = json!({
            "1": {"name": "A", "maps": ["de_same"], "files": ["maps/de_same.bsp", "maps/de_same.lsh"], "hashes": {"maps/de_same.lsh": sum.clone()}},
            "2": {"name": "B", "maps": ["de_edited"], "files": ["maps/de_edited.bsp", "maps/de_edited.lsh"], "hashes": {"maps/de_edited.lsh": sum}},
            "3": {"name": "C", "maps": ["de_old"], "files": ["maps/de_old.bsp", "maps/de_old.lsh"]},
        });
        std::fs::write(app.join("installed_maps.json"), rec.to_string()).unwrap();
        let store = MapStore::new(&hl, &cs, &app, Arc::new(Mutex::new(None)));
        for id in 1..=3 {
            store.uninstall_section("maps", id).unwrap();
        }
        let has = |f: &str| cs.join("maps").join(f).exists();
        assert!(!has("de_same.bsp") && !has("de_edited.bsp") && !has("de_old.bsp"));
        assert!(!has("de_same.lsh") && has("de_edited.lsh") && has("de_old.lsh"));
        assert_eq!(std::fs::read(cs.join("maps/de_edited.lsh")).unwrap(), b"lsh 1\ncamp 9 9 9\n");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A map file from the player's computer: placed, recorded with a local id, listed, and removable.
    #[test]
    fn add_map_from_a_file() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "local-").unwrap();
        let hl = root.join("hl");
        std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
        std::fs::create_dir_all(hl.join("czero/maps")).unwrap();
        let file = root.join("de_mytest.bsp");
        std::fs::write(&file, b"BSP30 not really a map").unwrap();
        let store = Arc::new(MapStore::new(&hl, &hl.join("czero"), &root.join("app"), Arc::new(Mutex::new(None))));
        assert!(store.start_local_install("maps", &root.join("nope.exe")).is_err(), "only maps and archives");
        let job = store.start_local_install("maps", &file).unwrap();
        let j = loop {
            std::thread::sleep(Duration::from_millis(100));
            let j = store.job_list().into_iter().find(|j| j.id == job).unwrap();
            if j.ended.is_some() {
                break j;
            }
        };
        assert_eq!(j.state, "done", "{}", j.message);
        assert!(hl.join("cstrike/maps/de_mytest.bsp").is_file());
        let listed = store.installed_list();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0]["local"], true);
        let m = listed[0]["mod"].as_i64().unwrap();
        assert!(m < 0);
        store.uninstall_section("maps", m).unwrap();
        assert!(!hl.join("cstrike/maps/de_mytest.bsp").exists());
        assert!(store.installed_list().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A download that brings a file under one of Half-Life's own names (valve/) leaves it out:
    /// the game's stays the one every map uses (a map's own cricket.wav, say).
    #[test]
    fn map_files_named_like_half_life_ones_are_left_out() {
        use std::io::Write;
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "valveskip-").unwrap();
        let hl = root.join("hl");
        std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
        std::fs::create_dir_all(hl.join("czero/maps")).unwrap();
        std::fs::create_dir_all(hl.join("valve/sound/ambience")).unwrap();
        std::fs::write(hl.join("valve/sound/ambience/cricket.wav"), b"stock").unwrap();
        let archive = root.join("ze_test.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
            for (name, body) in [("maps/ze_test.bsp", &b"BSP30 not really a map"[..]), ("sound/ambience/Cricket.wav", b"cz"), ("sound/ambience/new.wav", b"new")] {
                z.start_file(name, o).unwrap();
                z.write_all(body).unwrap();
            }
            z.finish().unwrap();
        }
        let store = Arc::new(MapStore::new(&hl, &hl.join("czero"), &root.join("app"), Arc::new(Mutex::new(None))));
        let job = store.start_local_install("maps", &archive).unwrap();
        let j = loop {
            std::thread::sleep(Duration::from_millis(100));
            let j = store.job_list().into_iter().find(|j| j.id == job).unwrap();
            if j.ended.is_some() {
                break j;
            }
        };
        assert_eq!(j.state, "done", "{}", j.message);
        assert!(hl.join("cstrike/maps/ze_test.bsp").is_file());
        assert!(hl.join("cstrike/sound/ambience/new.wav").is_file(), "a new file goes in");
        assert!(!hl.join("cstrike/sound/ambience/Cricket.wav").exists() && !hl.join("cstrike/sound/ambience/cricket.wav").exists(), "Half-Life's cricket.wav stays the one used");
        assert_eq!(std::fs::read(hl.join("valve/sound/ambience/cricket.wav")).unwrap(), b"stock");
        assert!(j.kept.iter().any(|k| k.eq_ignore_ascii_case("sound/ambience/cricket.wav")), "{:?}", j.kept);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Talks to GameBanana for real: `cargo test -- --ignored gamebanana_live`
    #[test]
    #[ignore]
    fn gamebanana_live() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "live-").unwrap();
        let hl = root.join("hl");
        std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
        let store = Arc::new(MapStore::new(&hl, &hl.join("czero"), &root.join("app"), Arc::new(Mutex::new(None))));
        let page = store.browse("maps", Some(5497), "popular", "", 1).unwrap();
        let items = page["items"].as_array().unwrap();
        assert!(!items.is_empty());
        // the smallest supported file among the first few maps, one zip and one rar/7z if we can
        let mut tried = 0;
        for it in items.iter().take(12) {
            let d = store.details("maps", it["id"].as_i64().unwrap()).unwrap();
            let Some(f) = d["files"].as_array().unwrap().iter().filter(|f| f["supported"] == true && f["size"].as_u64().unwrap_or(0) < 8_000_000).next() else { continue };
            let job = store.start_section_install("maps", d["id"].as_i64().unwrap(), f["id"].as_i64().unwrap()).unwrap();
            let j = loop {
                std::thread::sleep(Duration::from_millis(300));
                let j = store.job_list().into_iter().find(|j| j.id == job).unwrap();
                if j.ended.is_some() {
                    break j;
                }
            };
            eprintln!("{} [{}]: {} {} maps={:?} skipped={:?}", d["name"], f["file"], j.state, j.message, j.maps, j.skipped.len());
            if j.state == "done" && !j.maps.is_empty() {
                assert!(hl.join("cstrike/maps").join(format!("{}.bsp", j.maps[0])).exists());
                assert!(store.shot_for(&j.maps[0]).is_some());
                let removed = store.uninstall_section("maps", d["id"].as_i64().unwrap()).unwrap();
                assert_eq!(removed["maps"], json!(j.maps));
                assert!(!hl.join("cstrike/maps").join(format!("{}.bsp", j.maps[0])).exists());
            }
            tried += 1;
            if tried == 3 {
                break;
            }
        }
        assert!(tried > 0);
        assert!(store.find_shot("de_dust2").is_some() || store.find_shot("de_inferno").is_some());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Skins, sounds, sprays, HUDs for real, into a throwaway game folder:
    /// `cargo test -- --ignored content_live --nocapture`
    #[test]
    #[ignore]
    fn content_live() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "clive-").unwrap();
        let hl = root.join("hl");
        let cz = hl.join("czero");
        for (p, d) in [("czero/models/v_awp.mdl", "cz awp"), ("cstrike/models/v_m4a1.mdl", "cs m4"), ("czero/tempdecal.wad", "my spray"),
                       ("cstrike/sound/weapons/awp1.wav", "awp shot"), ("czero/resource/background/800_1_a_loading.tga", "bg")] {
            std::fs::create_dir_all(hl.join(p).parent().unwrap()).unwrap();
            std::fs::write(hl.join(p), d).unwrap();
        }
        let store = Arc::new(MapStore::new(&hl, &cz, &root.join("app"), Arc::new(Mutex::new(None))));
        let wait = |job: String| loop {
            std::thread::sleep(Duration::from_millis(300));
            let j = store.job_list().into_iter().find(|j| j.id == job).unwrap();
            if j.ended.is_some() {
                break j;
            }
        };
        for sec in ["skins", "players", "sounds", "sprays", "sprites", "gui"] {
            let page = store.browse(sec, None, "popular", "", 1).unwrap();
            eprintln!("{sec}: {} items, first {:?}", page["total"], page["items"][0]["name"]);
            assert!(page["items"].as_array().unwrap().len() > 0);
        }
        // two AWP skins on top of each other, then removed in the "wrong" order
        let d = store.details("skins", 223124).unwrap();
        eprintln!("replaces {:?}, contents {:?}", d["replaces"], d["files"][0]["contents"]);
        assert!(d["replaces"].as_array().unwrap().iter().any(|r| r == "models/v_awp.mdl"));
        let fid = d["files"][0]["id"].as_i64().unwrap();
        let j = wait(store.start_section_install("skins", 223124, fid).unwrap());
        eprintln!("{} {} replaced={:?} skipped={:?}", j.state, j.message, j.replaced, j.skipped);
        assert_eq!(j.state, "done");
        assert!(j.replaced.contains(&"models/v_awp.mdl".to_string()));
        let first = std::fs::read(cz.join("models/v_awp.mdl")).unwrap();
        let other = store.browse("skins", Some(8320), "popular", "awp", 1).unwrap();
        let second = other["items"].as_array().unwrap().iter().map(|i| i["id"].as_i64().unwrap()).find(|&i| i != 223124).unwrap();
        let d2 = store.details("skins", second).unwrap();
        eprintln!("second {} conflicts {:?}", d2["name"], d2["files"][0]["conflicts"]);
        let j2 = wait(store.start_section_install("skins", second, d2["files"][0]["id"].as_i64().unwrap()).unwrap());
        eprintln!("{} {} replaced={:?}", j2.state, j2.message, j2.replaced);
        store.uninstall_section("skins", 223124).unwrap();
        if j2.replaced.iter().any(|r| r == "models/v_awp.mdl") {
            assert_ne!(std::fs::read(cz.join("models/v_awp.mdl")).unwrap(), first, "the later skin stays");
        }
        store.uninstall_section("skins", second).unwrap();
        assert_eq!(std::fs::read_to_string(cz.join("models/v_awp.mdl")).unwrap(), "cz awp");
        assert!(store.content.load().is_empty());

        // a spray, a sound pack, a menu background: install, then remove
        for (sec, id) in [("sprays", 82585), ("sounds", 31434), ("gui", 28432)] {
            let d = store.details(sec, id).unwrap();
            let j = wait(store.start_section_install(sec, id, d["files"][0]["id"].as_i64().unwrap()).unwrap());
            eprintln!("{sec} {}: {} {} replaced={} skipped={}", d["name"], j.state, j.message, j.replaced.len(), j.skipped.len());
            assert_eq!(j.state, "done", "{}", j.message);
            store.uninstall_section(sec, id).unwrap();
        }
        assert_eq!(std::fs::read_to_string(cz.join("tempdecal.wad")).unwrap(), "my spray");
        assert_eq!(std::fs::read_to_string(cz.join("resource/background/800_1_a_loading.tga")).unwrap(), "bg");
        let left: Vec<_> = archive::walk(&cz).into_iter().map(|p| p.strip_prefix(&cz).unwrap().to_string_lossy().to_string()).collect();
        eprintln!("left in czero: {left:?}");
        assert_eq!(left.len(), 3, "only the original files are left");
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// The era maps' backup copies (`Mirrored`): GameBanana first, the copy on Loner-Strike's download
/// server when GameBanana can't send that file, the SHA-256 checked either way. A stand-in server
/// plays GameBanana's API, its downloads and the download server.
#[cfg(test)]
mod mirror_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    const MOD: i64 = 9000;
    const FILE: i64 = 9001;

    /// A whole map file (GoldSrc version 30, its entities after the header); `salt` makes another
    /// one of the same size
    fn map_zip(salt: u8) -> Vec<u8> {
        let ents = b"{\n\"classname\" \"worldspawn\"\n}\n";
        let mut bsp = 30i32.to_le_bytes().to_vec();
        bsp.extend_from_slice(&124u32.to_le_bytes());
        bsp.extend_from_slice(&(ents.len() as u32).to_le_bytes());
        bsp.resize(124, 0);
        bsp.extend_from_slice(ents);
        bsp.resize(4096, salt);
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        w.start_file("maps/de_era.bsp", zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)).unwrap();
        w.write_all(&bsp).unwrap();
        w.finish().unwrap().into_inner()
    }

    fn sha(b: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
    }

    /// GameBanana's page for the map: its file listed (or not), its own credits naming no author
    fn page(listed: bool, size: usize) -> Vec<u8> {
        let files = if listed { json!([{"_idRow": FILE, "_sFile": "de_era.zip", "_nFilesize": size, "_sAvResult": "clean"}]) } else { json!([]) };
        serde_json::to_vec(&json!({
            "_sName": "de_era", "_aSubmitter": {"_sName": "uploader1"}, "_sProfileUrl": format!("https://gamebanana.com/mods/{MOD}"),
            "_aFiles": files, "_aCredits": [{"_sGroupName": "Original Authors", "_aAuthors": [{"_sName": "Unknown"}]}],
        }))
        .unwrap()
    }

    /// Answers each path with its (status, body); counts the requests for each
    fn serve(routes: HashMap<String, (u16, Vec<u8>)>) -> (String, Arc<Mutex<HashMap<String, usize>>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let hits = Arc::new(Mutex::new(HashMap::new()));
        let h = hits.clone();
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let mut req = [0u8; 4096];
                let got = s.read(&mut req).unwrap_or(0);
                let line = String::from_utf8_lossy(&req[..got]).lines().next().unwrap_or("").to_string();
                let path = line.split(' ').nth(1).unwrap_or("").split('?').next().unwrap_or("").to_string();
                *h.lock().unwrap().entry(path.clone()).or_insert(0) += 1;
                let (status, body) = routes.get(&path).cloned().unwrap_or((404, b"not here".to_vec()));
                let _ = s.write_all(format!("HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).as_bytes());
                let _ = s.write_all(&body);
            }
        });
        (base, hits)
    }

    /// A port nothing answers on (GameBanana down, or this computer offline to it)
    fn nobody() -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        drop(l);
        base
    }

    struct Bench {
        root: PathBuf,
        store: Arc<MapStore>,
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    /// A store whose GameBanana is `gb` (API under /api, downloads under /dl) and whose map file has
    /// its backup copy at `mirror`/mirror/de_era.zip with the SHA-256 of `good`
    fn bench(gb: &str, mirror: &str, good: &[u8]) -> Bench {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "store-mirror-").unwrap();
        let hl = root.join("hl");
        for d in ["cstrike/maps", "valve", "app"] {
            std::fs::create_dir_all(hl.join(d)).unwrap();
        }
        let mut store = MapStore::new(&hl, &hl.join("cstrike"), &hl.join("app"), Arc::new(Mutex::new(None)));
        store.sources = Sources { api: format!("{gb}/api"), dl: format!("{gb}/dl"), gb_hosts: vec!["127.0.0.1".into()], mirror_hosts: vec!["127.0.0.1".into()], waits: vec![] };
        let catalog = json!({"maps": [{"mod": MOD, "file": FILE, "maps": ["de_era"], "by": "Real Author", "uploader": "uploader1",
            "credits": [{"group": "Map", "authors": [{"name": "Real Author", "role": "Map creator"}]}],
            "mirror": {"url": format!("{mirror}/mirror/de_era.zip"), "file": "de_era.zip", "size": good.len(), "sha256": sha(good), "license": "CC BY-NC-ND 4.0"}}]});
        store.mirrors = mirrors_in(&catalog);
        assert_eq!(store.mirrors.len(), 1);
        Bench { root, store: Arc::new(store) }
    }

    /// Installs the map; the finished job
    fn install(b: &Bench) -> Job {
        let id = b.store.start_install(MOD, FILE);
        let until = std::time::Instant::now() + Duration::from_secs(60);
        loop {
            let j = b.store.job_list().into_iter().find(|j| j.id == id).expect("the job");
            if j.state == "done" || j.state == "error" {
                return j;
            }
            assert!(std::time::Instant::now() < until, "the install didn't finish: {} {}", j.state, j.message);
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn installed_bsp(b: &Bench) -> Option<Vec<u8>> {
        std::fs::read(b.root.join("hl/cstrike/maps/de_era.bsp")).ok()
    }

    /// The map in the game is the one inside `zip`
    fn bsp_of(zip: &[u8]) -> Vec<u8> {
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip.to_vec())).unwrap();
        let mut out = Vec::new();
        z.by_name("maps/de_era.bsp").unwrap().read_to_end(&mut out).unwrap();
        out
    }

    /// The install record names the real author and every credit, whichever way the map came
    fn assert_credited(b: &Bench) {
        let rec = b.store.records()[&MOD.to_string()].clone();
        assert_eq!(rec["author"], "Real Author");
        assert_eq!(rec["url"], format!("https://gamebanana.com/mods/{MOD}"));
        assert_eq!(rec["rights"]["credits"][0]["authors"][0]["name"], "Real Author");
        assert_eq!(rec["maps"], json!(["de_era"]));
    }

    fn routes(list: &[(&str, u16, Vec<u8>)]) -> HashMap<String, (u16, Vec<u8>)> {
        list.iter().map(|(p, s, b)| (p.to_string(), (*s, b.clone()))).collect()
    }

    #[test]
    fn gamebananas_file_is_used_when_it_matches() {
        let good = map_zip(0);
        let (base, hits) = serve(routes(&[(&format!("/api/Mod/{MOD}/ProfilePage"), 200, page(true, good.len())), (&format!("/dl/{FILE}"), 200, good.clone()), ("/mirror/de_era.zip", 200, good.clone())]));
        let b = bench(&base, &base, &good);
        let j = install(&b);
        assert_eq!(j.state, "done", "{}", j.message);
        assert_eq!(installed_bsp(&b), Some(bsp_of(&good)));
        assert_eq!(hits.lock().unwrap().get("/mirror/de_era.zip"), None, "the backup copy isn't touched");
        assert_credited(&b);
    }

    #[test]
    fn gamebanana_down_uses_the_backup_copy() {
        let good = map_zip(0);
        let (mirror, hits) = serve(routes(&[("/mirror/de_era.zip", 200, good.clone())]));
        let b = bench(&nobody(), &mirror, &good);
        let j = install(&b);
        assert_eq!(j.state, "done", "{}", j.message);
        assert_eq!(installed_bsp(&b), Some(bsp_of(&good)));
        assert_eq!(hits.lock().unwrap().get("/mirror/de_era.zip"), Some(&1));
        assert_credited(&b);
        let rec = b.store.records()[&MOD.to_string()].clone();
        assert_eq!(rec["rights"]["licence"], "CC BY-NC-ND 4.0", "the terms from the catalog");
    }

    #[test]
    fn a_missing_download_uses_the_backup_copy() {
        // (GameBanana's page is there, its download answers 404)
        let good = map_zip(0);
        let (base, hits) = serve(routes(&[(&format!("/api/Mod/{MOD}/ProfilePage"), 200, page(true, good.len())), ("/mirror/de_era.zip", 200, good.clone())]));
        let b = bench(&base, &base, &good);
        let j = install(&b);
        assert_eq!(j.state, "done", "{}", j.message);
        assert_eq!(hits.lock().unwrap().get(&format!("/dl/{FILE}")), Some(&1));
        assert_eq!(installed_bsp(&b), Some(bsp_of(&good)));
        assert_credited(&b);
    }

    #[test]
    fn a_file_removed_from_gamebanana_uses_the_backup_copy() {
        let good = map_zip(0);
        let (base, hits) = serve(routes(&[(&format!("/api/Mod/{MOD}/ProfilePage"), 200, page(false, 0)), ("/mirror/de_era.zip", 200, good.clone())]));
        let b = bench(&base, &base, &good);
        let j = install(&b);
        assert_eq!(j.state, "done", "{}", j.message);
        assert_eq!(hits.lock().unwrap().get(&format!("/dl/{FILE}")), None, "nothing to ask GameBanana for");
        assert_eq!(installed_bsp(&b), Some(bsp_of(&good)));
        assert_credited(&b);
    }

    #[test]
    fn a_changed_file_on_gamebanana_uses_the_backup_copy() {
        // (the same size, other bytes: only the SHA-256 tells)
        let (good, changed) = (map_zip(0), map_zip(7));
        assert_eq!(good.len(), changed.len());
        let (base, hits) = serve(routes(&[(&format!("/api/Mod/{MOD}/ProfilePage"), 200, page(true, changed.len())), (&format!("/dl/{FILE}"), 200, changed.clone()), ("/mirror/de_era.zip", 200, good.clone())]));
        let b = bench(&base, &base, &good);
        let j = install(&b);
        assert_eq!(j.state, "done", "{}", j.message);
        assert_eq!(hits.lock().unwrap().get("/mirror/de_era.zip"), Some(&1));
        assert_eq!(installed_bsp(&b), Some(bsp_of(&good)), "the checked file, not GameBanana's changed one");
        assert_credited(&b);
    }

    #[test]
    fn a_backup_copy_with_the_wrong_hash_is_refused() {
        let (good, other) = (map_zip(0), map_zip(7));
        let (base, hits) = serve(routes(&[(&format!("/api/Mod/{MOD}/ProfilePage"), 200, page(true, good.len())), ("/mirror/de_era.zip", 200, other.clone())]));
        let b = bench(&base, &base, &good);
        let j = install(&b);
        assert_eq!(j.state, "error");
        assert!(j.message.contains("backup copy couldn't be used either") && j.message.contains("SHA-256"), "{}", j.message);
        assert_eq!(hits.lock().unwrap().get("/mirror/de_era.zip"), Some(&1));
        assert_eq!(installed_bsp(&b), None, "nothing went in");
        assert!(b.store.records().get(&MOD.to_string()).is_none());
    }

    #[test]
    fn both_down_says_so_and_installs_nothing() {
        let good = map_zip(0);
        let b = bench(&nobody(), &nobody(), &good);
        let j = install(&b);
        assert_eq!(j.state, "error");
        assert!(j.message.contains("Couldn't reach GameBanana") && j.message.contains("couldn't reach Loner-Strike's download server"), "{}", j.message);
        assert_eq!(installed_bsp(&b), None);
    }

    #[test]
    fn a_backup_copy_only_comes_from_the_download_server() {
        // (a copy's address that ends up anywhere else isn't used)
        let good = map_zip(0);
        let (mirror, _) = serve(routes(&[("/mirror/de_era.zip", 200, good.clone())]));
        let mut b = bench(&nobody(), &mirror, &good);
        Arc::get_mut(&mut b.store).unwrap().sources.mirror_hosts = vec!["dl.lonerstrike.com".into()];
        let j = install(&b);
        assert_eq!(j.state, "error");
        assert!(j.message.contains("redirected somewhere unexpected"), "{}", j.message);
        assert_eq!(installed_bsp(&b), None);
    }

    #[test]
    fn a_file_without_a_backup_copy_has_no_fallback() {
        let good = map_zip(0);
        let (base, hits) = serve(routes(&[(&format!("/api/Mod/{MOD}/ProfilePage"), 200, page(true, good.len())), ("/mirror/de_era.zip", 200, good.clone())]));
        let mut b = bench(&base, &base, &good);
        Arc::get_mut(&mut b.store).unwrap().mirrors.clear();
        let j = install(&b);
        assert_eq!((j.state.as_str(), j.message.as_str()), ("error", "Couldn't reach GameBanana. Check your internet connection."));
        assert_eq!(hits.lock().unwrap().get("/mirror/de_era.zip"), None);
    }

    /// U-032: an era map installed before the catalog named every author (1.1.0: the uploader as
    /// the author, no terms kept) gets the map's real author and every credit, in the game's
    /// record and a dedicated server's, on disk and in the Credits page's checks; other maps and
    /// what else the record says stay as they were.
    #[test]
    fn era_maps_installed_before_get_the_catalogs_credit() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "store-credit-").unwrap();
        let (hl, app) = (root.join("hl"), root.join("app"));
        std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        let mirage = mirrored_files().iter().find(|m| m.maps == ["de_mirage"]).expect("de_mirage in the catalog").clone();
        let tuscan = mirrored_files().iter().find(|m| m.maps == ["de_tuscan"]).expect("de_tuscan in the catalog").clone();
        assert_eq!((mirage.mod_id, mirage.by.as_str(), mirage.uploader.as_str()), (84487, "BubkeZ", "Deuxbag"));
        let old = json!({
            // 1.1.0: no terms kept
            "84487": {"name": "de_mirage", "author": "Deuxbag", "url": "https://gamebanana.com/mods/84487", "file": "de_mirage.zip", "date": 1,
                "maps": ["de_mirage"], "files": ["maps/de_mirage.bsp"], "shared": []},
            // terms from GameBanana's page, without the catalog's credits
            tuscan.mod_id.to_string(): {"name": "de_tuscan", "author": tuscan.uploader, "url": tuscan.page(), "file": "de_tuscan.zip", "date": 2,
                "maps": ["de_tuscan"], "files": ["maps/de_tuscan.bsp"], "shared": [], "hashes": {"maps/de_tuscan.bsp": "ab12"},
                "rights": {"page": tuscan.page(), "name": "de_tuscan", "submitter": {"name": tuscan.uploader}, "credits": [], "licence": "page terms", "checklist": {"sell": "no"}}},
            "42": {"name": "Beta", "author": "Someone", "maps": ["aim_beta"], "files": ["maps/aim_beta.bsp"], "shared": []},
        });
        std::fs::write(app.join("installed_maps.json"), old.to_string()).unwrap();
        std::fs::write(hl.join(".installed_maps.json"), json!({"84487": old["84487"].clone()}).to_string()).unwrap();
        let check = |rec: &Map<String, Value>, why: &str| {
            assert_eq!(rec["84487"]["author"], "BubkeZ", "{why}");
            assert_eq!(rec["84487"]["rights"]["credits"], mirage.credits, "{why}");
            assert_eq!(rec["84487"]["rights"]["page"], "https://gamebanana.com/mods/84487", "{why}: the page, from the catalog");
            assert_eq!(rec["84487"]["rights"]["submitter"]["name"], "Deuxbag", "{why}: the uploader stays the uploader");
            assert_eq!(rec["84487"]["maps"], json!(["de_mirage"]), "{why}");
        };
        let cache: Arc<Mutex<Option<Vec<Value>>>> = Arc::new(Mutex::new(Some(vec![])));
        let store = MapStore::new(&hl, &hl.join("cstrike"), &app, cache.clone());
        // written into the file once
        let on_disk = sys::read_json_map(&app.join("installed_maps.json"));
        check(&on_disk, "the game's record file");
        assert_eq!(on_disk[&tuscan.mod_id.to_string()]["author"], json!(tuscan.by));
        let t = &on_disk[&tuscan.mod_id.to_string()]["rights"];
        assert_eq!(t["credits"], tuscan.credits, "Tuscan's full credits (CEVO's thanks)");
        assert_eq!((t["licence"].as_str(), t["checklist"]["sell"].as_str()), (Some("page terms"), Some("no")), "the page's terms stay");
        assert_eq!(on_disk[&tuscan.mod_id.to_string()]["hashes"], json!({"maps/de_tuscan.bsp": "ab12"}));
        assert_eq!(on_disk["42"], old["42"], "a map without a backup copy is left alone");
        assert!(cache.lock().unwrap().is_none(), "the map list is read again");
        check(&store.records(), "records()");
        assert_eq!(store.authors().get("de_mirage").map(String::as_str), Some("BubkeZ"));
        // the Credits page's checks
        let ctx = crate::tools::credits::Ctx::load(&app);
        assert_eq!(ctx.by_path["maps/de_tuscan.bsp"]["credits"], tuscan.credits);
        assert_eq!(ctx.by_sha["ab12"]["credits"], tuscan.credits);
        // a dedicated server's record
        let server = MapStore::new_server(&hl, &hl.join("cstrike"), &app, Arc::new(Mutex::new(None)));
        check(&sys::read_json_map(&hl.join(".installed_maps.json")), "a server's record file");
        check(&server.records(), "a server's records()");
        // a record from before (a backup put back) still reads right, and Ctx sees it too
        std::fs::write(app.join("installed_maps.json"), old.to_string()).unwrap();
        check(&store.records(), "an old record put back");
        assert_eq!(crate::tools::credits::Ctx::load(&app).by_path["maps/de_mirage.bsp"]["credits"], mirage.credits);
        // and a credited record isn't written again
        let mut fixed = store.records();
        assert!(!credit_records(mirrored_files(), &mut fixed), "nothing more to change");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A map's page before download: an era map is by its real author, with every credit
    #[test]
    fn an_era_maps_page_names_its_author() {
        let good = map_zip(0);
        let (base, _hits) = serve(routes(&[(&format!("/api/Mod/{MOD}/ProfilePage"), 200, page(true, good.len()))]));
        let b = bench(&base, &base, &good);
        let d = b.store.details("maps", MOD).unwrap();
        assert_eq!(d["author"], "Real Author");
        assert_eq!(d["licence"]["credits"][0]["authors"][0]["name"], "Real Author");
    }

    /// The real backup copies (network): each era map's copy comes from dl.lonerstrike.com whole,
    /// the catalog's size and SHA-256, and unpacks to its map. `cargo test -- --ignored live_backup_copies`
    #[test]
    #[ignore]
    fn live_backup_copies_download_and_unpack() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "store-mirror-live-").unwrap();
        std::fs::create_dir_all(root.join("hl/cstrike/maps")).unwrap();
        let store = MapStore::new(&root.join("hl"), &root.join("hl/cstrike"), &root.join("app"), Arc::new(Mutex::new(None)));
        for m in mirrored_files() {
            let tmp = root.join(&m.maps[0]);
            std::fs::create_dir_all(&tmp).unwrap();
            let (src, fname) = store.fetch_mirror("live", m, &tmp, &[".bsp"]).unwrap_or_else(|e| panic!("{}: {}", m.maps[0], e.message()));
            assert_eq!(fname, m.file);
            let bsp = archive::walk(&src).into_iter().any(|p| p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&format!("{}.bsp", m.maps[0]))));
            assert!(bsp, "{}: its map is in the copy", m.maps[0]);
            eprintln!("{}: {} ({} bytes) ok", m.maps[0], m.url, m.size);
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The catalog the app is built with: every era map and both surf maps have their backup copy
    /// on dl.lonerstrike.com, with a credit naming its author
    #[test]
    fn the_catalogs_backup_copies() {
        let m = mirrored_files();
        let mut names: Vec<&str> = m.iter().flat_map(|m| m.maps.iter().map(|s| s.as_str())).collect();
        names.sort();
        assert_eq!(names, ["de_clan1_mill", "de_contra", "de_cpl_fire", "de_cpl_mill", "de_cpl_strike", "de_forge", "de_mirage", "de_russka", "de_tuscan", "surf_ski_2", "surf_water-run"]);
        for c in m {
            let kind = if c.maps[0].starts_with("surf_") { "surf" } else { "era" };
            assert_eq!(c.url, format!("https://dl.lonerstrike.com/maps/{kind}/{}/{}", c.maps[0], c.file));
            assert!(c.size > 500_000 && !c.by.is_empty() && !c.uploader.is_empty() && !c.license.is_empty(), "{c:?}");
            assert!(!c.by.to_lowercase().contains("unknown"), "{}: every author named", c.maps[0]);
            let authors: Vec<&str> = c.credits.as_array().unwrap().iter().flat_map(|g| g["authors"].as_array().unwrap().iter().filter_map(|a| a["name"].as_str())).collect();
            for who in c.by.split(" and ") {
                assert!(authors.contains(&who), "{}: {who} in the credits", c.maps[0]);
            }
        }
    }
}
