//! The map list (with favourites, hidden and recent), map titles and authors, and
//! map pictures.

use crate::game::Game;
use crate::sys;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Names people search for that the file names don't contain
const MAP_TITLES: &[(&str, &str)] = &[
    ("de_cbble", "Cobblestone"), ("de_cbble_cz", "Cobblestone"), ("cs_747", "Boeing 747 hijack"),
    ("as_oilrig", "Oil rig"), ("de_dust2", "Dust II"), ("de_dust2_cz", "Dust II"),
    ("cs_militia", "Militia"), ("de_chateau", "Chateau"),
];

/// The maps Counter-Strike 1.6 ships with (Valve's depot): stock in cstrike/maps.
/// Everything in czero/maps that no download brought is Condition Zero's own.
pub const STOCK_CS: &[&str] = &[
    "as_oilrig", "cs_747", "cs_assault", "cs_backalley", "cs_estate", "cs_havana", "cs_italy", "cs_militia",
    "cs_office", "cs_siege", "de_airstrip", "de_aztec", "de_cbble", "de_chateau", "de_dust", "de_dust2",
    "de_inferno", "de_nuke", "de_piranesi", "de_prodigy", "de_storm", "de_survivor", "de_torn", "de_train",
    "de_vertigo",
];

/// The maps Loner-Strike itself ships (plugins/game/maps, copied into every player's game by
/// setup): every player has them, as they have the stock ones (a test keeps this list in step
/// with the folder).
/// (Our own maps, and the three Death Race maps shipped unchanged with their authors' credit:
/// deathrace_seaside, deathrace_simple, deathrace_toronto; CREDITS.md)
// (br_port and ls_lab are held back for a later update: their sources are in maps-src - owner 2026-12-23)
pub const LONER_MAPS: &[&str] = &["br_valley", "deathrace_seaside", "deathrace_simple", "deathrace_toronto", "ls_aim_range", "ls_outpost"];

/// Is this one of the maps Loner-Strike ships?
pub fn ships_with_app(name: &str) -> bool {
    LONER_MAPS.iter().any(|m| m.eq_ignore_ascii_case(name))
}

/// maps/<stock map>.* (never removed by an uninstall).
pub fn is_stock_file(rel: &str) -> bool {
    let r = rel.replace('\\', "/").to_lowercase();
    let Some(file) = r.strip_prefix("maps/") else { return false };
    let stem = file.split('.').next().unwrap_or("");
    !file.contains('/') && STOCK_CS.contains(&stem)
}

/// Maps that crash the game while they load (CHANGELOG 1.0.0: the components that came with them
/// now bring others, but a game or server can still have the file). Never offered: hidden from every
/// list and picker (the plugin's too: hidden_maps.txt, Game::hide_broken), and refused where a map is
/// started, changed to or put in a rotation. Their files stay.
pub const BROKEN_MAPS: &[&str] = &["zm_halloween", "kz_urban"];

/// Why a map is never played (BROKEN_MAPS), as a host reads it where they'd pick it.
pub const BROKEN_MAP: &str = "That map crashes the game while it loads, so Loner-Strike doesn't play it.";

/// Whether a map is one of BROKEN_MAPS.
pub fn broken(name: &str) -> bool {
    BROKEN_MAPS.iter().any(|m| m.eq_ignore_ascii_case(name))
}

/// Starting or changing to a map only Condition Zero has, in Counter-Strike 1.6.
pub const CZ_ONLY_MAP: &str = "That map is for Condition Zero, so Counter-Strike 1.6 can't load it.";
/// BROKEN_MAP and CZ_ONLY_MAP as templates the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const TEXTS: [crate::i18n::Msg; 2] = [
    crate::i18n::Msg::new("maps.brokenMap", "That map crashes the game while it loads, so Loner-Strike doesn't play it."),
    crate::i18n::Msg::new("maps.czOnlyMap", "That map is for Condition Zero, so Counter-Strike 1.6 can't load it."),
];

const FUN_PREFIXES: &[&str] = &[
    "fy_", "aim_", "awp_", "ka_", "35hp", "scout", "he_", "gg_", "zm_", "dm_", "mg_", "fun_", "knife", "arena",
    "pool_", "deathrun", "jail", "bhop", "kz_",
];

pub fn map_category(name: &str) -> &'static str {
    let n = name.to_lowercase();
    if n.starts_with("de_") {
        "defuse"
    } else if n.starts_with("cs_") {
        "hostage"
    } else if n.starts_with("as_") || n.starts_with("es_") {
        "objective"
    } else if n.starts_with("surf") {
        "surf"
    // the modes their names pick (Play's MODE_PREFIXES): Jailbreak, the zombie modes, Racing
    } else if n.starts_with("jail") || n.starts_with("jb_") {
        "jailbreak"
    } else if ["zm_", "zp_", "ze_"].iter().any(|p| n.starts_with(p)) {
        "zombie"
    } else if ["race_", "kart_", "ka_kart", "he_kart", "deathrace_"].iter().any(|p| n.starts_with(p)) {
        "racing"
    } else if FUN_PREFIXES.iter().any(|p| n.starts_with(p)) {
        "arena"
    } else {
        "other"
    }
}

/// A command argument the panel may send: plain words only (the UI checks the same rule).
pub use crate::control::common::safe_arg;

fn list_file(which: &str) -> Option<&'static str> {
    match which {
        "fav" => Some("favorites.txt"),
        "hidden" => Some("hidden_maps.txt"),
        "recent" => Some("recent.txt"),
        _ => None,
    }
}

/// The map's own name for itself (worldspawn "message"), from the BSP's entity lump.
pub fn title_from_bsp(path: &Path, name: &str) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let mut header = [0u8; 12];
    if f.read_exact(&mut header).is_err() {
        return None; // too short: try the other game folder
    }
    let offset = i32::from_le_bytes(header[4..8].try_into().unwrap());
    let length = i32::from_le_bytes(header[8..12].try_into().unwrap());
    let mut head = vec![0u8; length.clamp(0, 4096) as usize];
    let n = if offset >= 0 && f.seek(SeekFrom::Start(offset as u64)).is_ok() { f.read(&mut head).unwrap_or(0) } else { 0 };
    let text: String = head[..n].iter().map(|&b| b as char).collect();
    static RES: OnceLock<(Regex, Regex)> = OnceLock::new();
    let (msg, junk) = RES.get_or_init(|| {
        (Regex::new(r#""message"\s+"([^"]*)""#).unwrap(), Regex::new(r"(?i)\\n.*|\s*\(press fire.*").unwrap())
    });
    let first = text.split('}').next().unwrap_or("");
    let Some(m) = msg.captures(first) else { return Some(String::new()) };
    let title = junk.replace_all(&m[1], "").to_string();
    let title = title.trim_matches(|c| c == ' ' || c == '-').to_string();
    if title.to_lowercase() == name.to_lowercase() {
        return Some(String::new());
    }
    Some(title.chars().take(60).collect())
}

fn find_in(dir: &Path, name: &str, exts: &[&str]) -> Option<PathBuf> {
    let want: HashSet<String> = exts.iter().map(|e| format!("{}{e}", name.to_lowercase())).collect();
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| want.contains(&e.file_name().to_string_lossy().to_lowercase()))
        .map(|e| e.path())
}

impl Game {
    fn game_dirs(&self) -> [PathBuf; 2] {
        [self.hl.join("czero"), self.hl.join("cstrike")]
    }

    /// Condition Zero (else Counter-Strike 1.6): the game folder's own name, for a game and
    /// for a dedicated server (whose folder has cstrike, and czero for a Condition Zero one).
    pub fn is_czero(&self) -> bool {
        self.dir.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case("czero")).unwrap_or(self.name == "czero")
    }

    /// The maps this game calls its own: maps() without those only in the other game's
    /// folder (what rotations, pickers and votes offer).
    pub fn own_maps(&self, refresh: bool) -> Vec<Value> {
        self.maps(refresh).into_iter().filter(|m| m["other"] != json!(true)).collect()
    }

    /// Why this game can't load `name`: Counter-Strike 1.6 doesn't look in Condition Zero's
    /// maps folder (Condition Zero does look in 1.6's, so the other way round loads).
    pub fn cant_load(&self, name: &str) -> Option<&'static str> {
        if broken(name) {
            return Some(BROKEN_MAP);
        }
        if self.is_czero() || find_in(&self.dir.join("maps"), name, &[".bsp"]).is_some() {
            return None;
        }
        if find_in(&self.hl.join("czero").join("maps"), name, &[".bsp"]).is_none() {
            return None; // not here at all: the game says so itself
        }
        // a server on another machine has its own maps there
        if self.remote_maps().iter().any(|m| m.eq_ignore_ascii_case(name)) {
            return None;
        }
        Some(CZ_ONLY_MAP)
    }

    pub fn maps(&self, refresh: bool) -> Vec<Value> {
        let list = {
            let mut cache = self.maps_cache.lock().unwrap();
            if cache.is_none() || refresh {
                *cache = Some(self.scan_maps());
            }
            cache.clone().unwrap()
        };
        let [fav, hidden, recent] = self.read_lists(["fav", "hidden", "recent"]);
        let fav: HashSet<String> = fav.iter().map(|m| m.to_lowercase()).collect();
        let hidden: HashSet<String> = hidden.iter().map(|m| m.to_lowercase()).collect();
        let recent: Vec<String> = recent.iter().map(|m| m.to_lowercase()).collect();
        list.into_iter()
            .map(|mut m| {
                let k = m["name"].as_str().unwrap_or("").to_lowercase();
                m["fav"] = json!(fav.contains(&k));
                m["hidden"] = json!(hidden.contains(&k) || broken(&k));
                if broken(&k) {
                    m["broken"] = json!(BROKEN_MAP);
                }
                m["recent"] = json!(recent.iter().position(|r| *r == k).map(|i| i as i64).unwrap_or(-1));
                m
            })
            .collect()
    }

    /// A map list (favourites, hidden, recently played) as the server has it: the plugin
    /// changes them too (the in-game menu, every map change), so for a server on another
    /// machine they're the machine's (this computer's copy if it can't be reached).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn read_list(&self, which: &str) -> Vec<String> {
        let [l] = self.read_lists([which]);
        l
    }

    /// Several lists at once (one SSH command for a server on another machine).
    fn read_lists<const N: usize>(&self, which: [&str; N]) -> [Vec<String>; N] {
        let parse = |t: &str| t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect::<Vec<_>>();
        let local = |w: &str| list_file(w).and_then(|f| sys::read_latin1(&self.data.join(f)).ok()).map(|t| parse(&t)).unwrap_or_default();
        if let Some((r, dir)) = &self.remote {
            let files: Vec<&str> = which.iter().map(|w| list_file(w).unwrap_or("-")).collect();
            if let Ok(got) = crate::remote::cat_files(r, &format!("{dir}/addons/amxmodx/data/gamemodes"), &files) {
                let mut got = got.into_iter();
                return which.map(|_| got.next().flatten().map(|b| parse(&crate::rcon::latin1(&b))).unwrap_or_default());
            }
        }
        which.map(local)
    }

    pub fn set_flag(&self, which: &str, name: &str, on: bool) -> Result<(), String> {
        if !(which == "fav" || which == "hidden") || !safe_arg(name) {
            return Err("invalid map".into());
        }
        let rel = format!("addons/amxmodx/data/gamemodes/{}", list_file(which).unwrap());
        // read and written where the server keeps it (on a Linux server, the machine: a
        // failed read is an error, never an empty list written back)
        let now = crate::remote::game_file(self, &rel)?.map(|b| crate::rcon::latin1(&b)).unwrap_or_default();
        let mut items: Vec<String> = now.lines().map(|l| l.trim().to_string()).filter(|m| !m.is_empty() && m.to_lowercase() != name.to_lowercase()).collect();
        if on {
            items.insert(0, name.to_string());
        }
        let text: String = items.iter().map(|m| format!("{m}\n")).collect();
        let bytes: Vec<u8> = text.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect();
        crate::remote::put_game_file(self, &rel, &bytes)
    }

    /// A game or server on this computer with a BROKEN_MAPS map in its folder gets it in its hidden
    /// list (hidden_maps.txt), so the plugin never offers it either (its menu, votes, a mode's own
    /// pick). Before a start. The names it added; a server on another machine is left as it is.
    pub fn hide_broken(&self) -> Vec<String> {
        if self.remote.is_some() {
            return Vec::new();
        }
        let have: Vec<String> = BROKEN_MAPS.iter().filter(|m| self.game_dirs().iter().any(|g| find_in(&g.join("maps"), m, &[".bsp"]).is_some())).map(|m| m.to_string()).collect();
        let hidden: Vec<String> = self.read_list("hidden").iter().map(|m| m.to_lowercase()).collect();
        have.into_iter().filter(|m| !hidden.contains(m) && self.set_flag("hidden", m, true).is_ok()).collect()
    }

    /// The map list, from the disk only: no network (pictures GameBanana might have
    /// are marked "lookup" and fetched when /thumb asks for them).
    fn scan_maps(&self) -> Vec<Value> {
        // name -> (file name, in czero/maps, in the game's own maps folder)
        let mut found: BTreeMap<String, (String, bool, bool)> = BTreeMap::new();
        let mut navs: HashSet<String> = HashSet::new();
        let own_cz = self.is_czero();
        for g in self.game_dirs() {
            let is_cz = g.file_name().map(|n| n == "czero").unwrap_or(false);
            for e in std::fs::read_dir(g.join("maps")).into_iter().flatten().flatten() {
                let f = e.file_name().to_string_lossy().to_string();
                let low = f.to_lowercase();
                if low.ends_with(".bsp") {
                    let entry = found.entry(low[..low.len() - 4].to_string()).or_insert_with(|| (f[..f.len() - 4].to_string(), false, false));
                    entry.1 |= is_cz;
                    entry.2 |= is_cz == own_cz;
                } else if low.ends_with(".nav") {
                    navs.insert(low[..low.len() - 4].to_string());
                }
            }
        }
        // a server on another machine: the maps that came with Valve's server download are
        // only there (this computer's copy has just what Loner-Strike adds). That's its
        // own game's maps folder.
        for name in self.remote_maps() {
            let low = name.to_lowercase();
            found.entry(low).or_insert_with(|| (name.clone(), false, false)).2 = true;
        }
        let mut by = self.map_sources();
        by.extend(self.store.authors());
        // where each downloaded map came from, and what else that download brought
        let mut from: HashMap<String, (Value, String, Vec<String>)> = HashMap::new();
        for (id, r) in self.store.records() {
            let maps: Vec<String> = r["maps"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(String::from)).collect();
            let mod_id = id.parse::<i64>().map(|n| json!(n)).unwrap_or(json!(id));
            for m in &maps {
                from.insert(m.to_lowercase(), (mod_id.clone(), r["name"].as_str().unwrap_or("").to_string(), maps.clone()));
            }
        }
        let pics = Pictures::index(self);
        let misses = self.store.misses();
        let mut lookups = Vec::new();
        let zm_cache = crate::localdata::join(&self.app, "cache").join("zm_escape.json");
        let list = found
            .into_iter()
            .map(|(key, (name, in_cz, own))| {
                let thumb = if pics.shots.contains_key(&key) || self.store.shot_for(&key).is_some() {
                    Some("shot")
                } else if !crate::gamebanana::MapStore::missed_recently(&misses, &key) {
                    lookups.push(key.clone());
                    Some("lookup")
                } else if pics.radars.contains_key(&key) {
                    Some("radar")
                } else {
                    None
                };
                let mut m = json!({"name": name, "cat": map_category(&name), "nav": navs.contains(&key), "thumb": thumb,
                                   "by": by.get(&key).cloned().unwrap_or_else(|| "Other".into()), "title": self.map_title(&name)});
                // an escape map from before ze_ (Zombie Escape lists it too)
                if key.starts_with("zm_") {
                    let bsp = self.game_dirs().into_iter().map(|g| g.join("maps").join(format!("{name}.bsp"))).find(|p| p.is_file());
                    if let Some(why) = crate::zm_escape::check(&name, bsp.as_deref(), &zm_cache) {
                        m["zmEscape"] = json!(why.as_str());
                    }
                }
                match from.get(&key) {
                    Some((id, mod_name, pack)) => {
                        m["source"] = json!("download");
                        m["mod"] = id.clone();
                        m["modName"] = json!(mod_name);
                        m["pack"] = json!(pack);
                    }
                    None if in_cz || STOCK_CS.contains(&key.as_str()) => m["source"] = json!("stock"),
                    None => m["source"] = json!("added"),
                }
                // a Condition Zero only map in a 1.6 game: left out of lists unless asked for.
                // (not the other way: Condition Zero's own folder holds only its _cz maps, and
                // it plays everything in 1.6's, the classics and every downloaded map included)
                if !own && !own_cz {
                    m["other"] = json!(true);
                    m["otherGame"] = json!(if own_cz { "Counter-Strike 1.6" } else { "Condition Zero" });
                }
                m
            })
            .collect();
        // a server's maps are mostly the player's own game's, which looks for them (and
        // tests never go to GameBanana)
        if !self.dedicated && !cfg!(test) {
            self.store.find_shots_soon(lookups);
        }
        list
    }

    pub fn map_title(&self, name: &str) -> String {
        if let Some((_, t)) = MAP_TITLES.iter().find(|(k, _)| *k == name.to_lowercase()) {
            return t.to_string();
        }
        for g in self.game_dirs() {
            if let Some(t) = title_from_bsp(&g.join("maps").join(format!("{name}.bsp")), name) {
                return t;
            }
        }
        String::new()
    }

    /// Who made each map, from map_sources.json in the app's folder.
    pub fn map_sources(&self) -> HashMap<String, String> {
        let Ok(text) = std::fs::read_to_string(self.app.join("map_sources.json")) else { return HashMap::new() };
        let Ok(v) = serde_json::from_str::<Value>(&text) else { return HashMap::new() };
        let mut out = HashMap::new();
        for g in v["groups"].as_array().into_iter().flatten() {
            let Some(name) = g["name"].as_str() else { continue };
            for m in g["maps"].as_array().into_iter().flatten().filter_map(|m| m.as_str()) {
                out.insert(m.to_lowercase(), name.to_string());
            }
        }
        out
    }

    /// ("shot" | "radar" | None, path, looking) for a map's picture. With no screenshot on
    /// disk GameBanana is asked in the background (once a week at most per map), and
    /// `looking` says one may still turn up: until then it's the radar or nothing.
    pub fn thumb_source(&self, name: &str) -> (Option<&'static str>, Option<PathBuf>, bool) {
        for g in self.game_dirs() {
            for sub in ["gfx/thumbnails/maps_wide", "gfx/thumbnails/maps"] {
                if let Some(p) = find_in(&g.join(sub), name, &[".tga", ".bmp"]) {
                    return (Some("shot"), Some(p), false);
                }
            }
        }
        // a GameBanana screenshot (saved or looked up) beats the radar overview
        if let Some(p) = self.store.shot_for(name) {
            return (Some("shot"), Some(p), false);
        }
        let looking = self.store.find_shot_later(name);
        for g in self.game_dirs() {
            if let Some(p) = find_in(&g.join("overviews"), name, &[".bmp", ".tga"]) {
                return (Some("radar"), Some(p), looking);
            }
        }
        // a dedicated server's files have no pictures (Valve's server download leaves them
        // out): this computer's game has them for the maps it has too
        if self.dedicated {
            for hl in local_games() {
                for g in [hl.join("czero"), hl.join("cstrike")] {
                    for (sub, kind) in [("gfx/thumbnails/maps_wide", "shot"), ("gfx/thumbnails/maps", "shot"), ("overviews", "radar")] {
                        if let Some(p) = find_in(&g.join(sub), name, &[".tga", ".bmp"]) {
                            return (Some(kind), Some(p), looking);
                        }
                    }
                }
            }
        }
        (None, None, looking)
    }

    /// The map's picture, converted once and then cached: screenshots as a small JPEG
    /// (shown at a fraction of GameBanana's 530 pixels), radars as PNG. Also its kind,
    /// and whether a better picture may still turn up (see thumb_source).
    /// `radar_now`: the radar even while a screenshot may still turn up (the top strip's
    /// small picture, which has no layout of its own for a radar: QA4-CORE F1).
    pub fn thumbnail(&self, name: &str, radar_now: bool) -> (Option<(PathBuf, &'static str)>, bool) {
        let (kind, src, looking) = self.thumb_source(name);
        let (Some(kind), Some(src)) = (kind, src) else { return (None, looking) };
        // while a screenshot may still turn up the card shows the map's name: the card
        // only lays a radar out as one once the map list says "radar"
        if kind == "radar" && looking && !radar_now {
            return (None, true);
        }
        let cache = crate::localdata::join(&self.app, "cache");
        let _ = std::fs::create_dir_all(&cache);
        let base = format!("{kind}-{}", name.to_lowercase());
        let mtime = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let fresh = |p: &Path| p.exists() && mtime(p) >= mtime(&src);
        if kind == "shot" {
            let jpg = cache.join(format!("{base}.jpg"));
            // a PNG made by an earlier version is still good
            let old = cache.join(format!("{base}.png"));
            if !fresh(&jpg) && fresh(&old) {
                return (Some((old, kind)), looking);
            }
            if !fresh(&jpg) {
                let _ = convert(&src, &jpg, Shrink::Width(SHOT_WIDTH));
            }
            return (jpg.exists().then_some((jpg, kind)), looking);
        }
        // (-clear: made since the green went, so older green ones are made again)
        let out = cache.join(format!("{base}-clear.png"));
        if !fresh(&out) {
            let _ = convert(&src, &out, Shrink::Fit(512));
        }
        (out.exists().then_some((out, kind)), looking)
    }
}

impl Game {
    /// The maps in a remote server's own maps folder, asked over SSH at most every 5 minutes
    /// per server (kept from the last answer if the machine doesn't reply).
    fn remote_maps(&self) -> Vec<String> {
        static CACHE: std::sync::Mutex<Option<HashMap<String, (std::time::Instant, Vec<String>)>>> = std::sync::Mutex::new(None);
        let Some((r, dir)) = &self.remote else { return Vec::new() };
        if let Some((at, list)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).get(dir) {
            if at.elapsed() < std::time::Duration::from_secs(300) {
                return list.clone();
            }
        }
        let cmd = format!("cd \"$HOME/{dir}/maps\" 2>/dev/null && ls -1 | grep -i '\\.bsp$'");
        let fresh: Option<Vec<String>> = crate::remote::exec_quick(r, &cmd).ok().map(|(_, out)| {
            out.lines()
                .filter_map(|l| l.trim().strip_suffix(".bsp").or_else(|| l.trim().strip_suffix(".BSP")).map(String::from))
                .filter(|n| safe_arg(n))
                .collect()
        });
        let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        let c = c.get_or_insert_with(HashMap::new);
        match fresh {
            Some(list) => {
                c.insert(dir.clone(), (std::time::Instant::now(), list.clone()));
                list
            }
            None => c.get(dir).map(|(_, l)| l.clone()).unwrap_or_default(),
        }
    }
}

static LOCAL_GAMES: std::sync::Mutex<Option<(std::time::Instant, Vec<PathBuf>)>> = std::sync::Mutex::new(None);

/// local_games looks again next time (a game folder added or taken off the list)
pub fn forget_local_games() {
    *LOCAL_GAMES.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// This computer's Half-Life folders, looked up at most every 5 minutes (it scans Steam's
/// folders).
fn local_games() -> Vec<PathBuf> {
    let mut c = LOCAL_GAMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, list)) = c.as_ref() {
        if at.elapsed() < std::time::Duration::from_secs(300) {
            return list.clone();
        }
    }
    let list: Vec<PathBuf> = crate::steam::find_installs().into_iter().map(|i| i.hl).collect();
    *c = Some((std::time::Instant::now(), list.clone()));
    list
}

/// Screenshots are shown about 170 pixels wide: twice that stays sharp on a phone
const SHOT_WIDTH: u32 = 340;

/// Screenshots and radar images on disk, read once per scan (not once per map).
struct Pictures {
    shots: HashMap<String, PathBuf>,
    radars: HashMap<String, PathBuf>,
}

impl Pictures {
    fn index(g: &Game) -> Pictures {
        let collect = |dirs: Vec<PathBuf>, exts: &[&str]| {
            let mut out = HashMap::new();
            for d in dirs {
                for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                    let f = e.file_name().to_string_lossy().to_lowercase();
                    if let Some(ext) = exts.iter().find(|x| f.ends_with(*x)) {
                        out.entry(f[..f.len() - ext.len()].to_string()).or_insert(e.path());
                    }
                }
            }
            out
        };
        let mut dirs = g.game_dirs().to_vec();
        // a dedicated server's files have no pictures: this computer's game has them (the
        // same fallback thumb_source uses, so the card and the picture agree)
        if g.dedicated {
            dirs.extend(local_games().into_iter().flat_map(|hl| [hl.join("czero"), hl.join("cstrike")]));
        }
        Pictures {
            shots: collect(
                dirs.iter().flat_map(|d| [d.join("gfx/thumbnails/maps_wide"), d.join("gfx/thumbnails/maps")]).collect(),
                &[".tga", ".bmp"],
            ),
            radars: collect(dirs.iter().map(|d| d.join("overviews")).collect(), &[".bmp", ".tga"]),
        }
    }
}

/// How convert sizes a picture down (never up).
pub enum Shrink {
    /// at most this wide (screenshots)
    Width(u32),
    /// at most this wide and high (radar overviews), with the overview's pure green
    /// background made see-through
    Fit(u32),
}

/// [Caps] Biggest picture file convert reads (the biggest overview in the game is 2.3 MB).
const MAX_PICTURE_FILE: u64 = 64 << 20;

/// TGA/BMP/JPEG -> PNG, or JPEG when `out` ends in .jpg.
pub fn convert(src: &Path, out: &Path, shrink: Shrink) -> Result<(), String> {
    // [Caps] the file and its pixels are capped before decoding (game pictures are 1024 or less)
    let data = crate::caps::read_file(src, "picture", MAX_PICTURE_FILE)?;
    let fmt = match src.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("tga") => Some(image::ImageFormat::Tga), // TGA has no magic number to guess from
        Some("bmp") => Some(image::ImageFormat::Bmp),
        _ => None,
    };
    let mut img = crate::caps::decode_picture(&data, fmt, crate::caps::MAX_PICTURE_SIDE)?;
    if let Shrink::Fit(_) = shrink {
        let mut rgba = img.to_rgba8();
        // the green, give or take what a saved picture does to it
        for p in rgba.pixels_mut().filter(|p| p.0[1] >= 240 && p.0[0] <= 16 && p.0[2] <= 16) {
            p.0 = [0, 0, 0, 0];
        }
        img = image::DynamicImage::ImageRgba8(rgba);
    }
    match shrink {
        Shrink::Width(w) if img.width() > w => img = img.resize(w, img.height(), image::imageops::FilterType::Triangle),
        Shrink::Fit(n) if img.width() > n || img.height() > n => img = img.resize(n, n, image::imageops::FilterType::Triangle),
        _ => {}
    }
    let jpeg = out.extension().is_some_and(|x| x == "jpg");
    let tmp = out.with_extension("tmp");
    if jpeg {
        let f = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let enc = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(f), 80);
        img.to_rgb8().write_with_encoder(enc).map_err(|e| e.to_string())?;
    } else {
        img.save_with_format(&tmp, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&tmp, out).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LONER_MAPS is the maps in plugins/game/maps (what setup copies into every game).
    #[test]
    fn loner_maps_are_the_shipped_ones() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/game/maps");
        let mut shipped: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".bsp")).map(String::from)).collect();
        shipped.sort();
        assert_eq!(shipped, LONER_MAPS.iter().map(|s| s.to_string()).collect::<Vec<_>>(), "update LONER_MAPS");
        assert!(ships_with_app("LS_OUTPOST") && !ships_with_app("de_dust2"));
    }

    #[test]
    fn categories() {
        assert_eq!(map_category("de_dust2"), "defuse");
        assert_eq!(map_category("CS_office"), "hostage");
        assert_eq!(map_category("es_trinity"), "objective");
        assert_eq!(map_category("surf_ski"), "surf");
        assert_eq!(map_category("awp_india"), "arena");
        assert_eq!(map_category("random"), "other");
        assert_eq!(map_category("jb_snow"), "jailbreak");
        assert_eq!(map_category("jail_xmf"), "jailbreak");
        assert_eq!(map_category("ze_glacial_facility_dp"), "zombie");
        assert_eq!(map_category("zm_dust_world"), "zombie");
        assert_eq!(map_category("ka_kart"), "racing");
        assert_eq!(map_category("deathrace_dustrun"), "racing");
        assert_eq!(map_category("ka_soccer"), "arena");
    }

    #[test]
    fn small_jpeg_shots() {
        let dir = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "shot-").unwrap();
        let src = dir.join("de_x.bmp");
        image::RgbImage::from_pixel(530, 300, image::Rgb([90, 120, 30])).save(&src).unwrap();
        let out = dir.join("shot-de_x.jpg");
        convert(&src, &out, Shrink::Width(SHOT_WIDTH)).unwrap();
        let data = std::fs::read(&out).unwrap();
        assert_eq!(image::guess_format(&data).unwrap(), image::ImageFormat::Jpeg);
        let img = image::load_from_memory(&data).unwrap();
        assert_eq!((img.width(), img.height()), (340, 192));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn radar_green_goes() {
        let dir = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "radar-").unwrap();
        let src = dir.join("de_x.bmp");
        let mut img = image::RgbImage::from_pixel(64, 64, image::Rgb([0, 255, 0]));
        img.put_pixel(10, 10, image::Rgb([90, 90, 90]));
        img.save(&src).unwrap();
        let out = dir.join("radar-de_x.png");
        convert(&src, &out, Shrink::Fit(512)).unwrap();
        let png = image::open(&out).unwrap().to_rgba8();
        assert_eq!(png.get_pixel(0, 0).0[3], 0, "the green background is see-through");
        assert_eq!(png.get_pixel(10, 10).0, [90, 90, 90, 255], "the map itself stays");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn other_games_maps() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "other-").unwrap();
        let hl = root.join("Half-Life");
        let app = root.join("app");
        for d in ["czero/maps", "cstrike/maps"] {
            std::fs::create_dir_all(hl.join(d)).unwrap();
        }
        std::fs::create_dir_all(app.join("cache/gbshots")).unwrap();
        std::fs::write(hl.join("czero/maps/de_dust2_cz.bsp"), b"").unwrap(); // Condition Zero's only
        std::fs::write(hl.join("cstrike/maps/fy_pool.bsp"), b"").unwrap(); // CS 1.6's only
        std::fs::write(hl.join("czero/maps/de_both.bsp"), b"").unwrap();
        std::fs::write(hl.join("cstrike/maps/DE_BOTH.bsp"), b"").unwrap();
        let get = |maps: &[Value], n: &str| maps.iter().find(|m| m["name"].as_str().unwrap().eq_ignore_ascii_case(n)).cloned().unwrap();

        let cs = Game::with_app_dir(&hl, "cstrike", &app);
        let maps = cs.maps(true);
        assert_eq!(get(&maps, "de_dust2_cz")["other"], true);
        assert_eq!(get(&maps, "de_dust2_cz")["otherGame"], "Condition Zero");
        assert!(get(&maps, "fy_pool").get("other").is_none());
        assert!(get(&maps, "de_both").get("other").is_none());
        let own: Vec<String> = cs.own_maps(false).iter().map(|m| m["name"].as_str().unwrap().to_lowercase()).collect();
        assert_eq!(own, vec!["de_both", "fy_pool"]);
        assert_eq!(cs.cant_load("de_dust2_cz"), Some(CZ_ONLY_MAP));
        assert_eq!(cs.cant_load("fy_pool"), None);
        assert_eq!(cs.cant_load("de_both"), None);
        assert_eq!(cs.cant_load("de_nowhere"), None, "not there at all is the game's to say");

        let cz = Game::with_app_dir(&hl, "czero", &app);
        let maps = cz.maps(true);
        assert!(get(&maps, "fy_pool").get("other").is_none(), "Condition Zero's maps include 1.6's");
        assert!(get(&maps, "de_dust2_cz").get("other").is_none());
        assert!(get(&maps, "de_both").get("other").is_none());
        assert_eq!(cz.cant_load("fy_pool"), None, "Condition Zero loads 1.6's maps too");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// zm_halloween crashes the game while it loads: still on disk (its files stay), but hidden in
    /// the list with why, refused as a map to start or change to, and put in the plugin's hidden list.
    #[test]
    fn broken_maps_are_never_offered() {
        let root = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "broken-").unwrap();
        let hl = root.join("Half-Life");
        let app = root.join("app");
        std::fs::create_dir_all(hl.join("cstrike/maps")).unwrap();
        std::fs::create_dir_all(app.join("cache/gbshots")).unwrap();
        std::fs::write(hl.join("cstrike/maps/zm_halloween.bsp"), b"").unwrap();
        std::fs::write(hl.join("cstrike/maps/zm_deko2.bsp"), b"").unwrap();
        let g = Game::with_app_dir(&hl, "cstrike", &app);
        let maps = g.maps(true);
        let get = |n: &str| maps.iter().find(|m| m["name"] == n).cloned().unwrap();
        assert_eq!((get("zm_halloween")["hidden"].clone(), get("zm_halloween")["broken"].clone()), (json!(true), json!(BROKEN_MAP)));
        assert_eq!(get("zm_deko2")["hidden"], false);
        assert!(get("zm_deko2").get("broken").is_none());
        assert_eq!(g.cant_load("ZM_Halloween"), Some(BROKEN_MAP));
        assert_eq!(g.cant_load("zm_deko2"), None);
        // the plugin's list: added once, the player's own hidden maps kept, the file untouched
        g.set_flag("hidden", "de_mine", true).unwrap();
        assert_eq!(g.hide_broken(), ["zm_halloween"]);
        assert!(g.hide_broken().is_empty(), "once");
        let mut list = g.read_list("hidden");
        list.sort();
        assert_eq!(list, ["de_mine", "zm_halloween"]);
        assert!(hl.join("cstrike/maps/zm_halloween.bsp").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn bsp_title() {
        let dir = sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "bsp-").unwrap();
        let ents = b"{\n\"classname\" \"worldspawn\"\n\"message\" \"Snow Fort\\n by someone\"\n}\n{\"classname\" \"x\"}";
        let mut bsp = Vec::new();
        bsp.extend_from_slice(&30i32.to_le_bytes());
        bsp.extend_from_slice(&12i32.to_le_bytes());
        bsp.extend_from_slice(&(ents.len() as i32).to_le_bytes());
        bsp.extend_from_slice(ents);
        let p = dir.join("de_snow.bsp");
        std::fs::write(&p, &bsp).unwrap();
        assert_eq!(title_from_bsp(&p, "de_snow").as_deref(), Some("Snow Fort"));
        assert_eq!(title_from_bsp(&dir.join("missing.bsp"), "x"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
