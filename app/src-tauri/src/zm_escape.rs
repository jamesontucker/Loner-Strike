//! Zombie Escape maps from before the ze_ prefix: early escape maps came out as zm_ maps
//! (Zombie Escape wasn't a mod of its own yet), so a name alone doesn't find them. A zm_ map
//! counts as an escape map when it's on the list of known ones, its name says so, or its
//! BSP's entities look like an escape: a long route with a chain of buttons, doors, trains
//! and countdown texts toward an end (helicopter, boat, train, rescue). Regular zm_ infection
//! maps are small arenas with none of that.
//!
//! What a map's file says is kept (cache/zm_escape.json) by the file's SHA-256, with its size
//! and time to skip hashing a file that hasn't changed.

use regex::Regex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

/// Well-known escape maps from the zm_ days (lowercase file names). Extend as players report them.
pub const KNOWN: &[&str] = &["zm_osprey_escape"];

/// Bump when the content check changes: older cached answers are checked again.
const VERSION: u64 = 1;

/// How sure the content check must be (see score()).
const THRESHOLD: i32 = 4;

/// Why a zm_ map counts as an escape map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Known,
    Name,
    Content,
}

impl Why {
    pub fn as_str(self) -> &'static str {
        match self {
            Why::Known => "known",
            Why::Name => "name",
            Why::Content => "content",
        }
    }
}

/// By the name only: a known escape map, or "escape" in it. None: the name doesn't say.
pub fn by_name(name: &str) -> Option<Why> {
    let n = name.to_lowercase();
    if !n.starts_with("zm_") {
        return None;
    }
    if KNOWN.contains(&n.as_str()) {
        Some(Why::Known)
    } else if n.contains("escape") {
        Some(Why::Name)
    } else {
        None
    }
}

/// The BSP's entity text and the world's widest side (units), or None when it isn't a BSP.
pub fn read_bsp(bytes: &[u8]) -> Option<(String, f32)> {
    let int = |at: usize| bytes.get(at..at + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()));
    let float = |at: usize| bytes.get(at..at + 4).map(|b| f32::from_le_bytes(b.try_into().unwrap()));
    let version = int(0)?;
    if version != 30 {
        return None;
    }
    let lump = |i: usize| -> Option<&[u8]> {
        let (off, len) = (int(4 + i * 8)?, int(8 + i * 8)?);
        if off < 0 || len < 0 {
            return None;
        }
        bytes.get(off as usize..(off as usize).checked_add(len as usize)?)
    };
    // entities are lump 0; a few compilers (Blue Shift's) swap 0 and 1
    let ents = [0, 1].into_iter().filter_map(lump).find(|l| l.iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{'))?;
    let text: String = ents.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect();
    // the world's bounds: the first model (lump 14, mins then maxs)
    let extent = match lump(14) {
        Some(m) if m.len() >= 24 => {
            let base = int(4 + 14 * 8)? as usize;
            let side = |i: usize| Some(float(base + 12 + i * 4)? - float(base + i * 4)?);
            side(0)?.max(side(1)?)
        }
        _ => 0.0,
    };
    Some((text, if extent.is_finite() { extent } else { 0.0 }))
}

/// How much a map's entities look like an escape map's (THRESHOLD and up: an escape map).
/// `extent` is the world's widest side, 0 when unknown.
pub fn score(ents: &str, extent: f32) -> i32 {
    static RES: OnceLock<[Regex; 4]> = OnceLock::new();
    let [class, named, strong, weak] = RES.get_or_init(|| {
        [
            Regex::new(r#""classname"\s+"([^"]+)""#).unwrap(),
            Regex::new(r#""(?:targetname|target|killtarget|message|netname)"\s+"([^"]*)""#).unwrap(),
            Regex::new(r"(?i)escape|heli|chopper|boat|rescue|extract|evac|airplane|plane").unwrap(),
            Regex::new(r"(?i)train|truck|nuke|elevator|defend|hold|\d+\s*sec|seconds").unwrap(),
        ]
    });
    let mut count: HashMap<&str, i32> = HashMap::new();
    for c in class.captures_iter(ents) {
        *count.entry(c.get(1).unwrap().as_str()).or_default() += 1;
    }
    let n = |names: &[&str]| names.iter().map(|k| count.get(k).copied().unwrap_or(0)).sum::<i32>();
    let mut strong_hit = false;
    let mut weak_hits: Vec<String> = Vec::new();
    for c in named.captures_iter(ents) {
        let v = c.get(1).unwrap().as_str();
        strong_hit |= strong.is_match(v);
        for m in weak.find_iter(v) {
            let w = m.as_str().to_lowercase();
            let w = if w.ends_with("sec") || w == "seconds" { "sec".to_string() } else { w };
            if !weak_hits.contains(&w) {
                weak_hits.push(w);
            }
        }
    }
    let mut s = 0;
    // names and texts: the end ("the helicopter is here", "escape_boat") and the countdowns
    if strong_hit {
        s += 3;
    }
    s += weak_hits.len().min(2) as i32;
    // texts on the screen: "the door opens in 20 seconds"
    if n(&["game_text", "env_message"]) > 0 {
        s += 2;
    }
    // a chain: a button that sets off doors or trains through a multi_manager
    if n(&["func_button", "func_rot_button"]) > 0 && n(&["multi_manager"]) >= 2 && n(&["func_door", "func_door_rotating", "func_train", "func_tracktrain"]) > 0 {
        s += 1;
    }
    // a long way: escape maps run to the edges of the map; infection arenas are small
    if extent >= 6000.0 {
        s += 1;
    } else if extent > 0.0 && extent < 4000.0 {
        s -= 2;
    }
    s
}

/// Is the content of this BSP an escape map's?
pub fn content_says(bytes: &[u8]) -> bool {
    read_bsp(bytes).map(|(e, x)| score(&e, x) >= THRESHOLD).unwrap_or(false)
}

static CACHE: OnceLock<Mutex<Option<(std::path::PathBuf, Value)>>> = OnceLock::new();

/// Why the zm_ map `name` (its file at `bsp`, if this computer has it) is an escape map, or
/// None. The content answer is kept in `cache_file` by the file's hash.
pub fn check(name: &str, bsp: Option<&Path>, cache_file: &Path) -> Option<Why> {
    if !name.to_lowercase().starts_with("zm_") {
        return None;
    }
    if let Some(w) = by_name(name) {
        return Some(w);
    }
    let path = bsp?;
    let meta = std::fs::metadata(path).ok()?;
    let size = meta.len();
    let mtime = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    let key = name.to_lowercase();
    let lock = CACHE.get_or_init(|| Mutex::new(None));
    // (R-054: a panic elsewhere while it was held leaves the cache as it was: still usable)
    let mut guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    if guard.as_ref().map(|(p, _)| p != cache_file).unwrap_or(true) {
        let v = std::fs::read_to_string(cache_file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
        // (only a cache of this version whose files and hashes are objects: anything else, a
        // damaged or hand-edited file, starts over rather than panicking on the writes below)
        let v = v.filter(|v| v["v"] == json!(VERSION) && v["files"].is_object() && v["hashes"].is_object()).unwrap_or_else(|| json!({"v": VERSION, "files": {}, "hashes": {}}));
        *guard = Some((cache_file.to_path_buf(), v));
    }
    let (_, cache) = guard.as_mut().unwrap();
    let f = &cache["files"][&key];
    let known_hash = (f["size"] == json!(size) && f["mtime"] == json!(mtime)).then(|| f["hash"].as_str().map(String::from)).flatten();
    if let Some(h) = &known_hash {
        if let Some(b) = cache["hashes"][h].as_bool() {
            return b.then_some(Why::Content);
        }
    }
    let bytes = std::fs::read(path).ok()?;
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let escape = match cache["hashes"][&hash].as_bool() {
        Some(b) => b,
        None => content_says(&bytes),
    };
    if let Some(files) = cache["files"].as_object_mut() {
        files.insert(key, json!({"size": size, "mtime": mtime, "hash": hash}));
    }
    if let Some(hashes) = cache["hashes"].as_object_mut() {
        hashes.insert(hash, json!(escape));
    }
    if let Some(dir) = cache_file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = crate::sys::write_atomic(cache_file, cache.to_string().as_bytes());
    escape.then_some(Why::Content)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A BSP with these entities and a world `w` x `h` units wide.
    fn bsp(ents: &str, w: f32, h: f32) -> Vec<u8> {
        let header = 4 + 15 * 8;
        let mut lumps = [(0i32, 0i32); 15];
        let mut body = Vec::new();
        lumps[0] = (header as i32, ents.len() as i32);
        body.extend_from_slice(ents.as_bytes());
        let model_at = header + body.len();
        let mut model = Vec::new();
        for v in [-w / 2.0, -h / 2.0, -500.0, w / 2.0, h / 2.0, 500.0] {
            model.extend_from_slice(&f32::to_le_bytes(v));
        }
        model.resize(64, 0);
        lumps[14] = (model_at as i32, 64);
        body.extend_from_slice(&model);
        let mut out = 30i32.to_le_bytes().to_vec();
        for (o, l) in lumps {
            out.extend_from_slice(&o.to_le_bytes());
            out.extend_from_slice(&l.to_le_bytes());
        }
        out.extend_from_slice(&body);
        out
    }

    fn ent(class: &str, kv: &[(&str, &str)]) -> String {
        let mut s = format!("{{\n\"classname\" \"{class}\"\n");
        for (k, v) in kv {
            s += &format!("\"{k}\" \"{v}\"\n");
        }
        s + "}\n"
    }

    /// Like an early escape map: buttons and doors through multi_managers, countdown texts,
    /// a helicopter at the end, a long way across.
    fn escape_ents() -> String {
        [
            ent("worldspawn", &[("message", "Osprey escape")]),
            ent("func_button", &[("target", "mm_gate1")]),
            ent("multi_manager", &[("targetname", "mm_gate1"), ("gate1", "20"), ("txt_gate1", "0")]),
            ent("game_text", &[("targetname", "txt_gate1"), ("message", "The gate opens in 20 seconds")]),
            ent("func_door", &[("targetname", "gate1")]),
            ent("func_button", &[("target", "mm_heli")]),
            ent("multi_manager", &[("targetname", "mm_heli"), ("heli_path", "30")]),
            ent("func_train", &[("targetname", "heli_path"), ("target", "heli_p1")]),
            ent("path_corner", &[("targetname", "heli_p1")]),
            ent("trigger_hurt", &[("targetname", "nuke_end")]),
        ]
        .concat()
    }

    /// Like a regular infection map: spawns, a couple of doors, small.
    fn infection_ents() -> String {
        [
            ent("worldspawn", &[("message", "Ice attack")]),
            ent("info_player_start", &[]),
            ent("info_player_deathmatch", &[]),
            ent("func_door", &[("targetname", "door1")]),
            ent("func_breakable", &[]),
            ent("trigger_teleport", &[("target", "dest1")]),
        ]
        .concat()
    }

    #[test]
    fn names() {
        assert_eq!(by_name("zm_osprey_escape"), Some(Why::Known));
        assert_eq!(by_name("ZM_Bunker_Escape_v2"), Some(Why::Name));
        assert_eq!(by_name("zm_ice_attack3"), None);
        assert_eq!(by_name("ze_jurassicpark4"), None, "ze_ maps are Zombie Escape's own already");
        assert_eq!(by_name("de_escape"), None);
    }

    #[test]
    fn content() {
        assert!(content_says(&bsp(&escape_ents(), 7800.0, 6000.0)), "an escape map's chain and texts");
        assert!(!content_says(&bsp(&infection_ents(), 3700.0, 1600.0)), "a small infection arena");
        // big but plain (zm_tehina: 7232 wide, no chain, no texts) stays a regular map
        assert!(!content_says(&bsp(&infection_ents(), 7232.0, 7232.0)));
        // a busy arena with doors and a multi_manager chain but no end or texts (zm_silent_hill)
        let busy = infection_ents() + &ent("func_button", &[("target", "mm1")]) + &ent("multi_manager", &[("targetname", "mm1")]) + &ent("multi_manager", &[("targetname", "mm2")]);
        assert!(!content_says(&bsp(&busy, 5700.0, 4800.0)));
        assert!(!content_says(b"not a bsp"));
        assert!(read_bsp(&bsp(&escape_ents(), 8000.0, 100.0)).map(|(_, x)| x) == Some(8000.0));
    }

    #[test]
    fn check_and_cache() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "zmesc-").unwrap();
        let cache = dir.join("cache/zm_escape.json");
        let esc = dir.join("zm_tower_run.bsp");
        let inf = dir.join("zm_ice_attack3.bsp");
        let ze = dir.join("ze_tower_run.bsp");
        std::fs::write(&esc, bsp(&escape_ents(), 7800.0, 6000.0)).unwrap();
        std::fs::write(&inf, bsp(&infection_ents(), 3700.0, 1600.0)).unwrap();
        std::fs::write(&ze, bsp(&escape_ents(), 7800.0, 6000.0)).unwrap();
        assert_eq!(check("zm_tower_run", Some(&esc), &cache), Some(Why::Content));
        assert_eq!(check("zm_ice_attack3", Some(&inf), &cache), None);
        assert_eq!(check("ze_tower_run", Some(&ze), &cache), None, "not a zm_ map: Zombie Escape lists it anyway");
        assert_eq!(check("zm_osprey_escape", None, &cache), Some(Why::Known), "known without the file (a server elsewhere)");
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(&cache).unwrap()).unwrap();
        let h = saved["files"]["zm_tower_run"]["hash"].as_str().unwrap().to_string();
        assert_eq!(saved["hashes"][&h], true);
        // the answer comes from the cache by hash: a copy under another name isn't read again
        std::fs::copy(&esc, dir.join("zm_tower_run_copy.bsp")).unwrap();
        assert_eq!(check("zm_tower_run_copy", Some(&dir.join("zm_tower_run_copy.bsp")), &cache), Some(Why::Content));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// R-054: a cache file of this version whose files or hashes aren't objects (damaged, or
    /// edited by hand) is started over, not panicked on; the check still answers and the cache
    /// is written whole again.
    #[test]
    fn a_malformed_cache_starts_over() {
        let dir = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "zmesc-bad-").unwrap();
        let esc = dir.join("zm_tower_run.bsp");
        std::fs::write(&esc, bsp(&escape_ents(), 7800.0, 6000.0)).unwrap();
        for (n, bad) in [json!({"v": VERSION, "files": [], "hashes": {}}), json!({"v": VERSION, "files": {}, "hashes": "x"}), json!({"v": VERSION, "files": 3})].into_iter().enumerate() {
            let cache = dir.join(format!("cache{n}/zm_escape.json"));
            std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
            std::fs::write(&cache, bad.to_string()).unwrap();
            assert_eq!(check("zm_tower_run", Some(&esc), &cache), Some(Why::Content), "{bad}");
            let saved: Value = serde_json::from_str(&std::fs::read_to_string(&cache).unwrap()).unwrap();
            assert!(saved["files"]["zm_tower_run"]["hash"].is_string() && saved["hashes"].is_object(), "{saved}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The content check against real maps: LS_ZE_MAPS=<folder with z*_ .bsp files>
    /// cargo test zm_escape::tests::real_maps -- --ignored --nocapture
    #[test]
    #[ignore]
    fn real_maps() {
        let Ok(dir) = std::env::var("LS_ZE_MAPS") else { return };
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "bsp").unwrap_or(false) {
                let b = std::fs::read(&p).unwrap();
                let (ents, x) = read_bsp(&b).unwrap_or_default();
                println!("{:40} score {:3} escape {}", p.file_name().unwrap().to_string_lossy(), score(&ents, x), content_says(&b));
            }
        }
    }
}
