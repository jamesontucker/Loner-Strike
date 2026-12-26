//! A plugin download added whole (Mods > Your own plugins): its plugins and the models, sounds,
//! sprites, maps and settings that come with them, from a .zip (or .rar/.7z) or a folder.
//!
//! A pack is untrusted. In order:
//! - [`stage`]: unpacked by archive.rs (or read from the folder, links never followed) into a
//!   folder of the app's own, its layout worked out ([`layout`]), and only files [`dest_ok`] lets
//!   through kept, with their SHA-256. Nothing is written to the game.
//! - [`summary`]: what installing would do, for the person to look at.
//! - [`install`]: exactly those staged files, through a [`Txn`] that puts everything back unless
//!   all of it worked. A file already in the game is never written over unless this pack put it
//!   there and it hasn't changed since.
//! - [`remove`]: the files the pack put there that are still as it left them.
//!
//! Sources (.sma, .inc) are only used to compile, outside the game: an include of a pack's in the
//! game's own folder could change how Loner-Strike's plugins build.
//!
//! The list is data/gamemodes/plugin_packs.json. The plugins' names are also in my_plugins.json
//! (plugins.rs), which is what makes them load. A backup or a hand edit can change the list, so
//! every path in it is checked again by [`dest_ok`], and nothing is deleted unless its content
//! matches.

use crate::game::Game;
use crate::i18n::Msg;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const LIST: &str = "plugin_packs.json";
/// All of a pack unpacked, its files, one file, one settings or source file, and folders deep
const MAX_TOTAL: u64 = 1 << 30;
const MAX_FILES: usize = 10_000;
const MAX_FILE: u64 = 200 << 20;
const MAX_TEXT: u64 = 4 << 20;
const MAX_DEPTH: usize = 16;
/// Rows of one list in the summary
const SHOWN: usize = 300;

const PLUGINS: &str = "addons/amxmodx/plugins/";
const SCRIPTING: &str = "addons/amxmodx/scripting/";
const CONFIGS: &str = "addons/amxmodx/configs/";

// ---- what may go where ------------------------------------------------------------------

/// Programs, scripts and libraries: never installed.
const PROGRAMS: &[&str] = &[
    ".dll", ".so", ".dylib", ".exe", ".bat", ".cmd", ".sh", ".com", ".scr", ".ps1", ".vbs", ".js", ".jar", ".msi", ".asi", ".sys", ".drv", ".ocx", ".cpl", ".lnk", ".app", ".py", ".pl", ".php", ".command", ".desktop", ".amx",
];

/// Files that control the server, AMX Mod X or the app, wherever a pack puts them.
const CONTROL: &[&str] = &[
    "modules.ini", "core.ini", "users.ini", "server.cfg", "listenserver.cfg", "autoexec.cfg", "config.cfg", "userconfig.cfg", "game.cfg", "skill.cfg", "banned.cfg", "listip.cfg", "liblist.gam", "amxx.cfg", "sql.cfg", "cmds.ini",
    "clcmds.ini", "cvars.ini", "maps.ini", "configs.ini", "speech.ini", "stats.ini", "hamdata.ini", "custommenuitems.cfg", "cmdaccess.ini", "vault.ini", "mapcycle.txt", "motd.txt", "reunion.cfg", "panel_rcon.txt", "friends.json", "friends.cfg",
];

/// The stock texture files (valve's are in another folder, so "is it there" doesn't see all of them)
const STOCK_WADS: &[&str] = &["halflife.wad", "cstrike.wad", "czero.wad", "decals.wad", "tempdecal.wad", "pldecal.wad", "gfx.wad", "fonts.wad", "cached.wad", "liquids.wad", "xeno.wad", "spraypaint.wad"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Plugin,
    Config,
    Map,
    Model,
    Sound,
    Sprite,
    /// pictures and textures
    Other,
}

/// Where a file of a pack may go in the game folder (`rel`, "/"-separated): its kind, or why it
/// may not (a code the page has the words for).
pub fn dest_ok(rel: &str) -> Result<Kind, &'static str> {
    let parts: Vec<&str> = rel.split('/').collect();
    if rel.len() > 200 || parts.len() > 10 || !parts.iter().all(|p| crate::content::safe_part(p) && crate::archive::alias_part(p).is_none()) {
        return Err("name");
    }
    let low = rel.to_ascii_lowercase();
    let lp: Vec<&str> = low.split('/').collect();
    let name = *lp.last().unwrap_or(&"");
    let ext = crate::archive::ext_of(name);
    if PROGRAMS.contains(&ext) || name.contains(".so.") || low.starts_with("addons/metamod/") || low.starts_with("addons/amxmodx/modules/") || low.starts_with("addons/amxmodx/dlls/") {
        return Err("program");
    }
    if CONTROL.contains(&name) || (name.starts_with("plugins") && ext == ".ini") {
        return Err("control");
    }
    if low.starts_with("addons/loner-strike/") || low.starts_with("addons/amxmodx/data/gamemodes/") || crate::archive::creature_folder(&low) {
        return Err("reserved");
    }
    if lp[0] == "addons" {
        if lp.len() < 4 || lp[1] != "amxmodx" {
            return Err("place");
        }
        // Loner-Strike's own names
        if lp[3..].iter().any(|p| {
            let p = p.strip_prefix("plugin-").unwrap_or(p);
            ["gm_", "ls_", "loner", "gamemodes", "studio_"].iter().any(|x| p.starts_with(x))
        }) {
            return Err("reserved");
        }
        let text = matches!(ext, ".ini" | ".cfg" | ".txt" | ".json");
        return match lp[2] {
            "plugins" if lp.len() == 4 && ext == ".amxx" && crate::plugins::safe_name(&name[..name.len() - ext.len()]) => Ok(Kind::Plugin),
            "plugins" if lp.len() == 4 && ext == ".amxx" => Err("name"),
            // (per-map settings run by themselves, whatever plugin they came with)
            "configs" if lp[3] == "maps" && lp.len() > 4 => Err("control"),
            "configs" if text => Ok(Kind::Config),
            "data" if lp[3] == "lang" && lp.len() == 5 && ext == ".txt" => Ok(Kind::Config),
            // (gamedata says which addresses of the game's code modules patch)
            "data" if lp.len() >= 5 && !matches!(lp[3], "lang" | "gamedata" | "vault" | "file_vault" | "sqlite3" | "amxmodx") && (text || ext == ".dat") => Ok(Kind::Config),
            _ => Err("place"),
        };
    }
    let picture = ext == ".tga" || ext == ".bmp";
    match lp[0] {
        "maps" if lp.len() == 2 && matches!(ext, ".bsp" | ".nav" | ".res" | ".txt") => {
            if crate::archive::safe_map(&name[..name.len() - ext.len()]) {
                Ok(Kind::Map)
            } else {
                Err("name")
            }
        }
        "models" if lp.len() >= 2 && ext == ".mdl" => Ok(Kind::Model),
        "sound" if lp.len() >= 2 && matches!(ext, ".wav" | ".mp3") => Ok(Kind::Sound),
        "sprites" if lp.len() >= 2 && matches!(ext, ".spr" | ".txt") => Ok(Kind::Sprite),
        "gfx" if lp.len() >= 2 && picture => Ok(Kind::Other),
        "overviews" if lp.len() == 2 && (picture || ext == ".txt") => Ok(Kind::Other),
        _ if lp.len() == 1 && ext == ".wad" => {
            if STOCK_WADS.contains(&name) {
                Err("control")
            } else {
                Ok(Kind::Other)
            }
        }
        _ => Err("place"),
    }
}

// ---- the layout -------------------------------------------------------------------------

/// What one file of a download is.
#[derive(Debug, Clone, PartialEq)]
enum Slot {
    /// goes to this path in the game folder
    File(String, Kind),
    /// a plugin's source, and its path under scripting/
    Source(String),
    /// an include file, and its path under scripting/
    Include(String),
    /// a plugins.ini: read for the order, never installed
    List,
    /// left out, and why
    Out(&'static str),
}

const TOPS: &[&str] = &["addons", "maps", "models", "sound", "sprites", "gfx", "overviews"];

struct Anchor {
    /// wrapper folders before the game folder's own
    depth: usize,
    /// "cstrike" or "czero" when the download names one
    game: Option<String>,
    /// the path in the game folder
    rest: Vec<String>,
}

/// Where in a path the game folder starts: after cstrike/ or czero/, at addons/, or at a folder
/// the game or AMX Mod X has.
fn anchor(parts: &[String]) -> Option<Anchor> {
    let low: Vec<String> = parts.iter().map(|p| p.to_ascii_lowercase()).collect();
    let dirs = &low[..low.len().saturating_sub(1)];
    let (depth, game, mut rest): (usize, Option<String>, Vec<String>) = if let Some(i) = dirs.iter().position(|d| d == "cstrike" || d == "czero") {
        (i, Some(low[i].clone()), parts[i + 1..].to_vec())
    } else if let Some(i) = dirs.iter().position(|d| d == "addons") {
        (i, None, parts[i..].to_vec())
    } else {
        let i = (0..dirs.len()).find(|&i| TOPS.contains(&dirs[i].as_str()) || matches!(dirs[i].as_str(), "amxmodx" | "plugins" | "scripting" | "configs") || (dirs[i] == "data" && low[i + 1] == "lang"))?;
        (i, None, parts[i..].to_vec())
    };
    // AMX Mod X's folders without addons/ in front
    let first = rest.first().map(|p| p.to_ascii_lowercase()).unwrap_or_default();
    if rest.len() > 1 {
        let before: &[&str] = match first.as_str() {
            "amxmodx" => &["addons"],
            "plugins" | "scripting" | "configs" | "data" => &["addons", "amxmodx"],
            _ => &[],
        };
        rest.splice(0..0, before.iter().map(|s| s.to_string()));
        // the game's own folder names are lower case (a Linux server tells the difference)
        let own = if rest[0].eq_ignore_ascii_case("addons") { (rest.len() - 1).min(3) } else { 1 };
        rest.iter_mut().take(own).for_each(|p| *p = p.to_ascii_lowercase());
    }
    Some(Anchor { depth, game, rest })
}

fn lower_ext(name: &str) -> String {
    crate::archive::ext_of(name).to_ascii_lowercase()
}

/// Why a file outside any game folder is left out.
fn loose(name: &str) -> &'static str {
    let low = name.to_ascii_lowercase();
    let ext = crate::archive::ext_of(&low);
    if PROGRAMS.contains(&ext) || low.contains(".so.") {
        "program"
    } else if crate::archive::is_archive(&low) {
        "archive"
    } else if CONTROL.contains(&low.as_str()) || (low.starts_with("plugins") && ext == ".ini") {
        "control"
    } else if matches!(ext, "" | ".txt" | ".md" | ".pdf" | ".url" | ".htm" | ".html" | ".jpg" | ".jpeg" | ".png" | ".gif" | ".nfo" | ".doc" | ".docx" | ".rtf" | ".log") {
        "doc"
    } else {
        "loose"
    }
}

/// What every file of a download is, from the paths alone.
fn layout(rels: &[Vec<String>], game: &str) -> Vec<Slot> {
    let anchors: Vec<Option<Anchor>> = rels.iter().map(|p| anchor(p)).collect();
    let is_plugin = |rest: &[String]| {
        let j = rest.join("/").to_ascii_lowercase();
        let one = |dir: &str, ext: &str| j.strip_prefix(dir).is_some_and(|n| n.ends_with(ext) && !n.contains('/'));
        one(PLUGINS, ".amxx") || one(SCRIPTING, ".sma")
    };
    let plugin_file = |p: &Vec<String>| p.last().is_some_and(|n| matches!(lower_ext(n).as_str(), ".amxx" | ".sma"));
    // how deep the download's own folders go: where its plugins are. A game folder further in
    // ("optional/cstrike/...", "old version/...") is something else of the author's
    let anchored = anchors.iter().flatten().filter(|a| is_plugin(&a.rest)).map(|a| a.depth).min();
    let flat = rels.iter().zip(&anchors).filter(|(p, a)| a.is_none() && plugin_file(p)).map(|(p, _)| p.len() - 1).min();
    let deepest = anchored.or(flat).unwrap_or(0);
    let names = |g: &str| anchors.iter().flatten().any(|a| a.depth <= deepest && a.game.as_deref() == Some(g));
    let both = names("cstrike") && names("czero");
    rels.iter()
        .zip(&anchors)
        .map(|(parts, a)| {
            let name = parts.last().map(String::as_str).unwrap_or("");
            let ext = lower_ext(name);
            let plain = |p: &str| p.split('/').all(|x| crate::content::safe_part(x) && crate::archive::alias_part(x).is_none());
            let Some(a) = a else {
                return match ext.as_str() {
                    // plugins beside their readme, in no folder: where they go is plain from the type
                    ".amxx" | ".sma" if anchored.is_none() && flat == Some(parts.len() - 1) => {
                        let stem = &name[..name.len() - ext.len()];
                        match dest_ok(&format!("{PLUGINS}{stem}.amxx")) {
                            Err(why) => Slot::Out(why),
                            Ok(k) if ext == ".amxx" => Slot::File(format!("{PLUGINS}{stem}.amxx"), k),
                            Ok(_) => Slot::Source(name.to_string()),
                        }
                    }
                    ".inc" if plain(name) => Slot::Include(name.to_string()),
                    ".ini" if anchored.is_none() && flat == Some(parts.len() - 1) && name.eq_ignore_ascii_case("plugins.ini") => Slot::List,
                    _ => Slot::Out(loose(name)),
                };
            };
            if a.depth > deepest {
                return Slot::Out("deeper");
            }
            if both && a.game.as_deref().is_some_and(|g| g != game) {
                return Slot::Out("game");
            }
            let dest = a.rest.join("/");
            let low = dest.to_ascii_lowercase();
            if low.starts_with(SCRIPTING) {
                let under = &dest[SCRIPTING.len()..];
                return match ext.as_str() {
                    ".inc" if plain(under) => Slot::Include(under.to_string()),
                    ".sma" if !under.contains('/') => {
                        let stem = &under[..under.len() - ext.len()];
                        dest_ok(&format!("{PLUGINS}{stem}.amxx")).map_or_else(Slot::Out, |_| Slot::Source(under.to_string()))
                    }
                    _ if PROGRAMS.contains(&ext.as_str()) => Slot::Out("program"),
                    _ => Slot::Out("source"),
                };
            }
            if low.strip_prefix(CONFIGS).is_some_and(|n| !n.contains('/') && n.starts_with("plugins") && n.ends_with(".ini")) {
                return Slot::List;
            }
            match dest_ok(&dest) {
                // (the name as the pack has it, the ending the way the game looks for it)
                Ok(Kind::Plugin) => Slot::File(format!("{}.amxx", &dest[..dest.len() - 5]), Kind::Plugin),
                Ok(k) => Slot::File(dest, k),
                // a readme in the game folder's top isn't worth a warning
                Err("place") if a.rest.len() == 1 => Slot::Out(loose(name)),
                Err(why) => Slot::Out(why),
            }
        })
        .collect()
}

/// The plugins a plugins.ini names, in order: (name, on). A line switched off with ; is off.
fn read_list(text: &str) -> Vec<(String, bool)> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim().trim_start_matches('\u{feff}').trim();
            let on = !l.starts_with(';') && !l.starts_with("//");
            let first = l.trim_start_matches([';', '/', ' ', '\t']).split_whitespace().next()?;
            let ext = first.len().checked_sub(5)?;
            let stem = first.get(..ext).filter(|_| first.to_ascii_lowercase().ends_with(".amxx"))?;
            crate::plugins::safe_name(stem).then(|| (stem.to_string(), on))
        })
        .collect()
}

// ---- staging ------------------------------------------------------------------------------

struct Staged {
    dest: String,
    kind: Kind,
    path: PathBuf,
    size: u64,
    sha: String,
}

/// One plugin of a pack.
struct Plug {
    name: String,
    /// its compiled file in `Stage::files`; None: compiled from `source`
    file: Option<usize>,
    source: Option<PathBuf>,
    /// ticked to begin with
    on: bool,
}

/// A download, checked and ready to install. Its folder goes when it's dropped.
pub struct Stage {
    dir: PathBuf,
    name: String,
    files: Vec<Staged>,
    plugs: Vec<Plug>,
    /// the order is the pack's own plugins.ini's
    ordered: bool,
    left: Vec<(String, &'static str)>,
    /// modules it seems to need
    modules: Vec<String>,
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Removes the folder unless told it's been handed on.
struct Scratch(Option<PathBuf>);

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Some(d) = &self.0 {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}

/// Text from a pack as it's shown: no control or text-direction characters, not too long.
fn shown(s: &str) -> String {
    s.chars().filter(|c| !c.is_control() && !matches!(*c as u32, 0x200B..=0x200F | 0x2028..=0x202E | 0x2060..=0x206F | 0xFEFF | 0xE0000..=0xE007F)).take(160).collect()
}

fn pack_name(path: &Path, archive: bool) -> String {
    let n = if archive { path.file_stem() } else { path.file_name() }.map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let n: String = shown(&n).chars().take(60).collect();
    let n = n.trim().to_string();
    if n.is_empty() {
        "Plugins".into()
    } else {
        n
    }
}

fn too_big() -> String {
    Msg::new("pluginpack.tooBig", "That's more than a plugin pack can be: at most {{size}} and {{files}} files. Pick the plugin's own folder or download.").arg("size", crate::caps::size(MAX_TOTAL)).arg("files", MAX_FILES).en()
}

/// Every regular file under `root` with its path's parts, and the links found (never followed).
/// Stops with an error rather than walk somebody's whole disk.
fn walk(root: &Path) -> Result<(Vec<(PathBuf, Vec<String>)>, Vec<String>), String> {
    let (mut out, mut links, mut seen, mut total) = (Vec::new(), Vec::new(), 0usize, 0u64);
    let mut stack: Vec<(PathBuf, Vec<String>)> = vec![(root.to_path_buf(), vec![])];
    while let Some((dir, parts)) = stack.pop() {
        let rd = std::fs::read_dir(&dir).map_err(|e| Msg::new("pluginpack.couldntRead", "Couldn't read {{name}} ({{reason}}).").arg("name", shown(&parts.join("/"))).arg("reason", e).en())?;
        for e in rd.flatten() {
            seen += 1;
            if seen > MAX_FILES * 2 || out.len() > MAX_FILES {
                return Err(too_big());
            }
            let raw = e.file_name();
            let name = raw.to_string_lossy().to_string();
            // what the Mac and Windows leave behind
            if matches!(name.as_str(), "__MACOSX" | ".DS_Store" | "Thumbs.db" | "desktop.ini" | ".git" | ".svn") {
                continue;
            }
            let Ok(m) = std::fs::symlink_metadata(e.path()) else { continue };
            let mut p = parts.clone();
            p.push(name);
            if m.file_type().is_symlink() {
                links.push(p.join("/"));
            } else if m.is_dir() {
                if p.len() > MAX_DEPTH {
                    return Err(too_big());
                }
                stack.push((e.path(), p));
            } else if m.is_file() {
                total = total.saturating_add(m.len());
                if total > MAX_TOTAL {
                    return Err(too_big());
                }
                out.push((e.path(), p));
            }
        }
    }
    out.sort_by(|a, b| a.1.cmp(&b.1));
    links.sort();
    Ok((out, links))
}

/// Copies a file, at most `max` bytes: (size, SHA-256, its first bytes). None: bigger than that.
fn take(src: &Path, dst: &Path, max: u64) -> Result<Option<(u64, String, Vec<u8>)>, String> {
    let fail = |e: std::io::Error| Msg::new("pluginpack.couldntRead", "Couldn't read {{name}} ({{reason}}).").arg("name", shown(&src.file_name().unwrap_or_default().to_string_lossy())).arg("reason", e).en();
    let mut r = std::fs::File::open(src).map_err(fail)?.take(max + 1);
    let mut w = std::fs::OpenOptions::new().write(true).create_new(true).open(dst).map_err(fail)?;
    let (mut h, mut size, mut head) = (Sha256::new(), 0u64, Vec::new());
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = r.read(&mut buf).map_err(fail)?;
        if n == 0 {
            break;
        }
        if head.len() < 4 {
            head.extend_from_slice(&buf[..n.min(4)]);
        }
        h.update(&buf[..n]);
        w.write_all(&buf[..n]).map_err(fail)?;
        size += n as u64;
    }
    drop(w);
    if size > max {
        let _ = std::fs::remove_file(dst);
        return Ok(None);
    }
    Ok(Some((size, format!("{:x}", h.finalize()), head)))
}

fn hash_file(p: &Path) -> Option<String> {
    let mut f = std::fs::File::open(p).ok()?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        match f.read(&mut buf).ok()? {
            0 => return Some(format!("{:x}", h.finalize())),
            n => h.update(&buf[..n]),
        }
    }
}

/// The start of a program, whatever the file is called.
fn program_bytes(head: &[u8]) -> bool {
    head.starts_with(b"MZ") || head.starts_with(b"\x7fELF") || head.starts_with(b"#!") || matches!(head, [0xCF | 0xCE, 0xFA, 0xED, 0xFE, ..] | [0xCA, 0xFE, 0xBA, 0xBE, ..] | [0xFE, 0xED, 0xFA, 0xCE | 0xCF, ..])
}

/// Third-party modules by the include their plugins use.
const MODULE_INCLUDES: &[&str] = &["orpheu", "okapi", "reapi", "curl", "grip", "json_parser", "bass", "whblocker", "voicetranscoder", "reunion", "rechecker", "easy_http"];

fn modules_in(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines().filter_map(|l| {
        let inc = l.trim().strip_prefix("#include")?.trim().trim_start_matches(['<', '"']);
        let inc = inc.split(['>', '"', ' ']).next()?.trim_end_matches(".inc").to_ascii_lowercase();
        MODULE_INCLUDES.contains(&inc.as_str()).then_some(inc)
    })
}

/// Only one download is unpacked at a time (and the last one's leavings cleared first).
static STAGING: Mutex<()> = Mutex::new(());

/// The staging folders installs are reading now (accept took them off PENDING): the leavings
/// cleared in `stage` never include them (R-055).
static INSTALLING: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Marks a staging folder in use by an install for as long as it lives.
struct Installing(PathBuf);

impl Installing {
    fn new(dir: &Path) -> Installing {
        INSTALLING.lock().unwrap_or_else(|e| e.into_inner()).push(dir.to_path_buf());
        Installing(dir.to_path_buf())
    }
}

impl Drop for Installing {
    fn drop(&mut self) {
        let mut v = INSTALLING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = v.iter().position(|d| *d == self.0) {
            v.remove(i);
        }
    }
}

/// Whether a staging folder is still wanted: the pack on screen, or one being installed.
fn staging_in_use(dir: &Path) -> bool {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|p| p.stage.dir == dir) || INSTALLING.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|d| d == dir)
}

fn packs_dir(g: &Game) -> PathBuf {
    g.app.join("plugin-packs")
}

/// Unpacks and checks a download the person picked. Writes only in the app's own folder.
pub fn stage(g: &Game, picked: &Path) -> Result<Stage, String> {
    let _one = STAGING.lock().unwrap_or_else(|e| e.into_inner());
    if !g.dir.join("addons/amxmodx/configs").is_dir() {
        return Err(Msg::new("plugins.amxModXIsntInstalled", "AMX Mod X isn't installed here yet. Install the basics first.").en());
    }
    let home = packs_dir(g);
    // a download picked earlier and never installed (the app closed while it was on screen)
    for e in std::fs::read_dir(&home).into_iter().flatten().flatten() {
        let held = staging_in_use(&e.path());
        if !held && e.file_name().to_string_lossy().starts_with("pick-") && e.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
    let dir = crate::sys::make_temp_dir(&home, "pick-").map_err(|e| e.to_string())?;
    let mut scratch = Scratch(Some(dir.clone()));
    let folder = picked.is_dir();
    let name = pack_name(picked, !folder);
    let (files, links) = if folder {
        let (Ok(p), Ok(hl)) = (crate::sys::canonical(picked), crate::sys::canonical(&g.hl)) else {
            return Err(Msg::new("pluginpack.folderGone", "That folder can't be opened.").en());
        };
        if p.starts_with(&hl) || hl.starts_with(&p) {
            return Err(Msg::new("pluginpack.gameFolder", "That's the game's own folder. Pick the plugin's download or the folder you unpacked it to.").en());
        }
        walk(&p)?
    } else {
        let out = dir.join("unpacked");
        std::fs::create_dir(&out).map_err(|e| e.to_string())?;
        crate::archive::extract(picked, &out, MAX_TOTAL).map_err(|e| if e == crate::archive::TOO_BIG { too_big() } else { e })?;
        let (files, mut links) = walk(&out)?;
        links.extend(crate::archive::take_dropped());
        (files, links)
    };
    let mut s = read_tree(&dir, &g.name, name, files)?;
    s.left.extend(links.iter().map(|l| (shown(l), "link")));
    scratch.0 = None; // (the stage's own now)
    let _ = std::fs::remove_dir_all(dir.join("unpacked"));
    if s.plugs.is_empty() {
        return Err(if !s.modules.is_empty() {
            Msg::new("pluginpack.onlyModule", "There's no plugin in {{name}} that can be added. It has an AMX Mod X module or Metamod plugin ({{modules}}), and those aren't supported.").arg("name", &s.name).arg("modules", s.modules.join(", ")).en()
        } else {
            Msg::new("pluginpack.noPlugins", "There's no plugin in {{name}} that can be added. Maps, models and sounds on their own go in with Get maps & more, Add from a file.").arg("name", &s.name).en()
        });
    }
    Ok(s)
}

/// The files of a download sorted out, and the ones worth keeping copied into `dir`.
fn read_tree(dir: &Path, game: &str, name: String, files: Vec<(PathBuf, Vec<String>)>) -> Result<Stage, String> {
    let err = |e: std::io::Error| e.to_string();
    let rels: Vec<Vec<String>> = files.iter().map(|(_, r)| r.clone()).collect();
    let slots = layout(&rels, game);
    let keep = dir.join("files");
    let src = dir.join("src");
    std::fs::create_dir_all(&keep).map_err(err)?;
    std::fs::create_dir_all(src.join("include")).map_err(err)?;
    let mut s = Stage { dir: dir.to_path_buf(), name, files: vec![], plugs: vec![], ordered: false, left: vec![], modules: vec![] };
    let mut paths: HashMap<String, (usize, String)> = HashMap::new(); // dest in lower case -> (staged file, its path in the pack)
    let mut twice: HashSet<String> = HashSet::new();
    let mut sources: Vec<(String, PathBuf)> = vec![];
    let mut list: Vec<(String, bool)> = vec![];
    for (n, ((path, rel), slot)) in files.iter().zip(slots).enumerate() {
        let show = shown(&rel.join("/"));
        let low_name = rel.last().map(|n| n.to_ascii_lowercase()).unwrap_or_default();
        match slot {
            Slot::Out(why) => {
                if why == "program" && matches!(crate::archive::ext_of(&low_name), ".dll" | ".so") {
                    s.modules.push(shown(&low_name));
                }
                s.left.push((show, why));
            }
            Slot::List => {
                if let Ok(b) = crate::caps::read_file(path, "file", 256 << 10) {
                    list.extend(read_list(&crate::rcon::latin1(&b)));
                }
                s.left.push((show, "list"));
            }
            Slot::Source(under) | Slot::Include(under) => {
                let dst = crate::setup::record::inside(&src, &under).ok_or("name");
                let Ok(dst) = dst else {
                    s.left.push((show, "name"));
                    continue;
                };
                std::fs::create_dir_all(dst.parent().unwrap_or(&src)).map_err(err)?;
                if dst.exists() {
                    s.left.push((show, "twice"));
                    continue;
                }
                match take(path, &dst, MAX_TEXT)? {
                    None => s.left.push((show, "big")),
                    Some(_) => {
                        if low_name.ends_with(".sma") {
                            if let Ok(b) = std::fs::read(&dst) {
                                s.modules.extend(modules_in(&crate::rcon::latin1(&b)));
                            }
                            sources.push((under[..under.len() - 4].to_string(), dst));
                        }
                    }
                }
            }
            Slot::File(dest, kind) => {
                let dst = keep.join(format!("{n}"));
                let Some((size, sha, head)) = take(path, &dst, if kind == Kind::Config { MAX_TEXT } else { MAX_FILE })? else {
                    s.left.push((show, "big"));
                    continue;
                };
                if program_bytes(&head) {
                    s.left.push((show, "program"));
                    continue;
                }
                if kind == Kind::Plugin && !head.starts_with(b"XXMA") {
                    s.left.push((show, "broken"));
                    continue;
                }
                let low = dest.to_ascii_lowercase();
                match paths.get(&low) {
                    Some((i, _)) if s.files[*i].sha == sha => {}
                    Some((_, other)) => {
                        // two different files for one place: neither is a guess worth making
                        if twice.insert(low) {
                            s.left.push((other.clone(), "twice"));
                        }
                        s.left.push((show, "twice"));
                    }
                    None => {
                        paths.insert(low, (s.files.len(), show));
                        s.files.push(Staged { dest, kind, path: dst, size, sha });
                    }
                }
            }
        }
    }
    s.files.retain(|f| !twice.contains(&f.dest.to_ascii_lowercase()));
    s.files.sort_by(|a, b| a.dest.cmp(&b.dest));
    s.modules.sort();
    s.modules.dedup();
    for (i, f) in s.files.iter().enumerate().filter(|(_, f)| f.kind == Kind::Plugin) {
        s.plugs.push(Plug { name: f.dest[PLUGINS.len()..f.dest.len() - 5].to_string(), file: Some(i), source: None, on: true });
    }
    for (stem, path) in sources {
        // (one with two different compiled files isn't compiled in their place)
        let has = s.plugs.iter().any(|p| p.name.eq_ignore_ascii_case(&stem)) || twice.contains(&format!("{PLUGINS}{stem}.amxx").to_ascii_lowercase());
        if !has {
            s.plugs.push(Plug { name: stem, file: None, source: Some(path), on: true });
        }
    }
    // the pack's own order
    let place = |name: &str| list.iter().position(|(l, _)| l.eq_ignore_ascii_case(name));
    s.ordered = s.plugs.iter().any(|p| place(&p.name).is_some_and(|i| list[i].1));
    if s.ordered {
        for p in &mut s.plugs {
            p.on = list.iter().any(|(l, on)| *on && l.eq_ignore_ascii_case(&p.name));
        }
        s.plugs.sort_by_key(|p| place(&p.name).unwrap_or(usize::MAX));
    } else {
        s.plugs.sort_by_key(|p| p.name.to_ascii_lowercase());
    }
    Ok(s)
}

// ---- the list of packs ------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pack {
    pub id: String,
    pub name: String,
    /// the plugins that load, in order
    #[serde(default)]
    pub plugins: Vec<String>,
    /// the files it put in the game, as it put them: path -> SHA-256
    #[serde(default)]
    pub files: BTreeMap<String, String>,
    /// files it has that were there already, just the same
    #[serde(default)]
    pub uses: BTreeMap<String, String>,
}

fn find_key(m: &BTreeMap<String, String>, rel: &str) -> Option<(String, String)> {
    m.get_key_value(rel).or_else(|| m.iter().find(|(k, _)| k.eq_ignore_ascii_case(rel))).map(|(k, v)| (k.clone(), v.clone()))
}

/// The list as read: only plain names, and only files a pack may have.
fn parse(text: &str) -> Option<Vec<Pack>> {
    let mut packs: Vec<Pack> = serde_json::from_str(text).ok()?;
    packs.retain(|p| !p.id.is_empty() && p.id.len() <= 32 && p.id.bytes().all(|c| c.is_ascii_hexdigit()));
    for p in &mut packs {
        p.name = shown(&p.name).chars().take(60).collect();
        p.plugins.retain(|n| dest_ok(&format!("{PLUGINS}{n}.amxx")).is_ok());
        p.files.retain(|k, _| dest_ok(k).is_ok());
        p.uses.retain(|k, _| dest_ok(k).is_ok());
    }
    Some(packs)
}

pub fn load(data: &Path) -> Vec<Pack> {
    std::fs::read_to_string(data.join(LIST)).ok().and_then(|t| parse(&t)).unwrap_or_default()
}

/// `load` before changing it: a list that can't be read is never written over.
fn load_sure(data: &Path) -> Result<Vec<Pack>, String> {
    match std::fs::read_to_string(data.join(LIST)) {
        Ok(t) => parse(&t).ok_or_else(|| Msg::new("pluginpack.listDamaged", "The list of your plugin packs ({{file}}) is damaged, so nothing was changed.").arg("file", LIST).en()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(Msg::new("pluginpack.couldntRead", "Couldn't read {{name}} ({{reason}}).").arg("name", LIST).arg("reason", e).en()),
    }
}

fn save(data: &Path, packs: &[Pack]) -> Result<(), String> {
    crate::sys::write_atomic(&data.join(LIST), serde_json::to_string_pretty(packs).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())
}

/// The packs for the Mods page.
pub fn view(data: &Path) -> Vec<Value> {
    load(data).iter().map(|p| json!({"id": p.id, "name": p.name, "plugins": p.plugins, "files": p.files.len()})).collect()
}

/// The pack a plugin came with.
pub fn pack_of(data: &Path, plugin: &str) -> Option<String> {
    load(data).into_iter().find(|p| p.plugins.iter().any(|n| n.eq_ignore_ascii_case(plugin))).map(|p| p.name)
}

/// Every file a list says its packs put in the game (lower case), for backups.
pub fn files_listed(text: &str) -> HashSet<String> {
    parse(text).unwrap_or_default().iter().flat_map(|p| p.files.keys().map(|k| k.to_ascii_lowercase())).collect()
}

pub fn files_here(data: &Path) -> HashSet<String> {
    std::fs::read_to_string(data.join(LIST)).map(|t| files_listed(&t)).unwrap_or_default()
}

/// A copy of a game (servers.rs, through plugins::carry) gets the packs the game's own plugins came
/// with. `place` puts one of the game's files in the copy, true when it's there now as the game has
/// it. The copy's list says a pack put a file there only when that file is there as the pack left
/// it (so removing the pack there never deletes another file), names only the pack's plugins that
/// came (`plugins`), and keeps the files it uses that are there the same.
pub(crate) fn carry(packs: &[Pack], dst: &Path, plugins: &[String], place: &dyn Fn(&str) -> Result<bool, String>) -> Result<(), String> {
    let mut out = vec![];
    for p in packs {
        let mut q = Pack { id: p.id.clone(), name: p.name.clone(), ..Default::default() };
        q.plugins = p.plugins.iter().filter(|n| plugins.iter().any(|c| c.eq_ignore_ascii_case(n))).cloned().collect();
        for (rel, sum) in &p.files {
            if place(rel)? && hash_file(&dst.join(rel)).is_some_and(|h| h.eq_ignore_ascii_case(sum)) {
                q.files.insert(rel.clone(), sum.clone());
            }
        }
        for (rel, sum) in &p.uses {
            // (one setup put in the copy too counts: what matters is that it's there, the same)
            place(rel)?;
            if hash_file(&dst.join(rel)).is_some_and(|h| h.eq_ignore_ascii_case(sum)) {
                q.uses.insert(rel.clone(), sum.clone());
            }
        }
        if !q.plugins.is_empty() || !q.files.is_empty() {
            out.push(q);
        }
    }
    if out.is_empty() {
        return Ok(());
    }
    let data = dst.join("addons/amxmodx/data/gamemodes");
    std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    save(&data, &out)
}

/// After a restore: the list came from the backup, which anyone could have made, so it only says
/// a pack put a file here when the restore just did, or the list that was here already said so
/// (`known`, lower case). Removing a pack never deletes another file.
pub fn trust_only(data: &Path, known: &HashSet<String>) -> Result<(), String> {
    let mut packs = load(data);
    if packs.is_empty() {
        return Ok(());
    }
    packs.iter_mut().for_each(|p| p.files.retain(|k, _| known.contains(&k.to_ascii_lowercase())));
    save(data, &packs)
}

// ---- what's in the game -----------------------------------------------------------------

/// Finds files whatever the case of their names (the game doesn't tell the difference on Windows
/// and the Mac).
#[derive(Default)]
struct Dirs(HashMap<PathBuf, HashMap<String, String>>);

impl Dirs {
    fn find(&mut self, root: &Path, rel: &str) -> Option<PathBuf> {
        let mut at = root.to_path_buf();
        for part in rel.split('/') {
            let names = self.0.entry(at.clone()).or_insert_with(|| {
                let mut m: HashMap<String, String> = HashMap::new();
                for e in std::fs::read_dir(&at).into_iter().flatten().flatten() {
                    let n = e.file_name().to_string_lossy().to_string();
                    m.insert(n.to_lowercase(), n);
                }
                m
            });
            let found = names.get(&part.to_lowercase())?.clone();
            at = if at.join(part).exists() { at.join(part) } else { at.join(found) };
        }
        Some(at)
    }
}

/// A path in the game folder with no link anywhere along it.
fn place(gdir: &Path, rel: &str) -> Option<PathBuf> {
    let full = crate::setup::record::inside(gdir, rel)?;
    let mut at = gdir.to_path_buf();
    for part in full.strip_prefix(gdir).ok()?.components() {
        at.push(part);
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return None;
        }
    }
    Some(full)
}

#[derive(Debug, Clone, PartialEq)]
enum State {
    /// not there
    New,
    /// there already, the same, and not this pack's
    Same,
    /// this pack's own, the same
    Own(String),
    /// this pack's own from the version before: written over
    Replace(String),
    /// this pack's own, changed by the person since: theirs stays (and the sum the pack left)
    Changed(String, String),
    /// there already and different: the game's stays
    Theirs,
}

/// The game a pack would go into.
struct Look {
    gdir: PathBuf,
    /// folders the game also looks in
    falls: Vec<PathBuf>,
    dirs: Dirs,
    mine: Vec<String>,
    /// every pack but the one being updated
    others: Vec<Pack>,
    /// the pack this one is a newer version of
    target: Option<Pack>,
    /// what setup put in the game (lower case) and for which components
    setups: HashMap<String, Vec<String>>,
}

fn setup_files(gdir: &Path) -> HashMap<String, Vec<String>> {
    crate::setup::record::Record::open(gdir).data.files.iter().map(|(k, v)| (k.replace('\\', "/").to_ascii_lowercase(), v.owners())).collect()
}

impl Look {
    fn new(g: &Game, s: &Stage) -> Result<Look, String> {
        let packs = load_sure(&g.data)?;
        // the same pack again: it has plugins of exactly one pack that's here
        let shares = |p: &Pack| s.plugs.iter().any(|x| find_key(&p.files, &format!("{PLUGINS}{}.amxx", x.name)).is_some());
        let mut same = packs.iter().filter(|p| shares(p));
        let target = match (same.next(), same.next()) {
            (Some(p), None) => Some(p.clone()),
            _ => None,
        };
        let others = packs.into_iter().filter(|p| target.as_ref().is_none_or(|t| t.id != p.id)).collect();
        let mut falls = vec![g.hl.join("valve")];
        if g.name != "cstrike" {
            falls.insert(0, g.hl.join("cstrike"));
        }
        Ok(Look { gdir: g.dir.clone(), falls, dirs: Dirs::default(), mine: crate::plugins::load(g), others, target, setups: setup_files(&g.dir) })
    }

    fn state(&mut self, dest: &str, sha: &str) -> State {
        if place(&self.gdir, dest).is_none() {
            return State::Theirs;
        }
        let Some(p) = self.dirs.find(&self.gdir, dest) else {
            for f in &self.falls {
                if let Some(p) = self.dirs.find(f, dest) {
                    return if hash_file(&p).as_deref() == Some(sha) { State::Same } else { State::Theirs };
                }
            }
            return State::New;
        };
        let Some(now) = hash_file(&p) else { return State::Theirs };
        let ours = self.target.as_ref().and_then(|t| find_key(&t.files, dest)).filter(|(k, _)| !self.setups.contains_key(&k.to_ascii_lowercase()));
        match ours {
            None if now == sha => State::Same,
            None => State::Theirs,
            Some((k, _)) if now == sha => State::Own(k),
            Some((k, was)) if now != was => State::Changed(k, was),
            Some((k, _)) if used_by(&self.others, &k).is_some() => State::Theirs,
            Some((k, _)) => State::Replace(k),
        }
    }

    /// Why a plugin of the pack can't be added (None: it can). `sha`: its compiled file's.
    fn taken(&mut self, name: &str, sha: Option<&str>) -> Option<String> {
        use crate::tools::plugins::Owner;
        match crate::tools::plugins::owner_of(name) {
            Some(Owner::Ours | Owner::GameModeStudio) => return Some(Msg::new("pluginpack.lonersOwn", "{{name}}.amxx is the name of one of Loner-Strike's own plugins.").arg("name", name).en()),
            Some(Owner::AmxModX) => return Some(Msg::new("pluginpack.amxxOwn", "{{name}}.amxx comes with AMX Mod X, so the game's own is used.").arg("name", name).en()),
            _ => {}
        }
        let dest = format!("{PLUGINS}{name}.amxx");
        let there = self.dirs.find(&self.gdir, &dest)?;
        if let Some(owners) = self.setups.get(&dest.to_ascii_lowercase()) {
            return Some(match owners.iter().find(|o| !matches!(o.as_str(), "foundation" | "core" | "")) {
                Some(o) => Msg::new("pluginpack.modesOwn", "{{name}}.amxx is already part of {{mode}}. To use this one instead, remove {{mode}} in Mods first, then add the pack again.").arg("name", name).arg("mode", component_name(o)).en(),
                None => Msg::new("pluginpack.lonersOwn", "{{name}}.amxx is the name of one of Loner-Strike's own plugins.").arg("name", name).en(),
            });
        }
        if self.target.as_ref().is_some_and(|t| find_key(&t.files, &dest).is_some()) {
            return None;
        }
        if let Some(p) = self.others.iter().find(|p| find_key(&p.files, &dest).is_some()) {
            return Some(Msg::new("pluginpack.packsOwn", "{{name}}.amxx is already there from {{pack}}. Remove {{pack}} first to use this one.").arg("name", name).arg("pack", &p.name).en());
        }
        let kept = self.target.as_ref().is_some_and(|t| t.plugins.iter().any(|n| n.eq_ignore_ascii_case(name)));
        if !kept && self.mine.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            return Some(Msg::new("pluginpack.yourOwn", "You already added {{name}}.amxx. Remove it under Your own plugins first to use this one.").arg("name", name).en());
        }
        // the very same file, put there by hand: it only needs to load
        if sha.is_some() && hash_file(&there).as_deref() == sha {
            return None;
        }
        Some(Msg::new("pluginpack.already", "There's already a {{name}}.amxx in the game that wasn't added here.").arg("name", name).en())
    }
}

/// A pack that has or uses a file.
fn used_by(packs: &[Pack], rel: &str) -> Option<usize> {
    packs.iter().position(|p| find_key(&p.files, rel).is_some() || find_key(&p.uses, rel).is_some())
}

/// "mode-basebuilder" as the Mods page calls it.
fn component_name(id: &str) -> String {
    crate::tools::plugins::resources()
        .and_then(|r| crate::setup::components::load_catalog(&r).ok())
        .and_then(|c| c.iter().find(|c| c["id"] == id).and_then(|c| c["name"].as_str().map(String::from)))
        .unwrap_or_else(|| id.trim_start_matches("mode-").trim_start_matches("addon-").to_string())
}

/// What installing a staged pack would do.
pub fn summary(g: &Game, s: &Stage) -> Result<Value, String> {
    let mut look = Look::new(g, s)?;
    let plugins: Vec<Value> = s
        .plugs
        .iter()
        .map(|p| {
            let why = look.taken(&p.name, p.file.map(|i| s.files[i].sha.as_str()));
            json!({"name": p.name, "compile": p.file.is_none(), "on": p.on && why.is_none(), "can": why.is_none(), "reason": why})
        })
        .collect();
    let (mut counts, mut bytes, mut same): (BTreeMap<&str, usize>, u64, usize) = (BTreeMap::new(), 0, 0);
    let (mut conflicts, mut changed) = (vec![], vec![]);
    for f in &s.files {
        let key = match f.kind {
            Kind::Plugin => {
                bytes += f.size;
                continue;
            }
            Kind::Config => "configs",
            Kind::Map => "maps",
            Kind::Model => "models",
            Kind::Sound => "sounds",
            Kind::Sprite => "sprites",
            Kind::Other => "other",
        };
        match look.state(&f.dest, &f.sha) {
            State::New | State::Own(_) | State::Replace(_) => {
                *counts.entry(key).or_default() += 1;
                bytes += f.size;
            }
            State::Same => same += 1,
            State::Theirs => conflicts.push(f.dest.clone()),
            State::Changed(k, _) => changed.push(k),
        }
    }
    let left: Vec<Value> = s.left.iter().take(SHOWN).map(|(p, why)| json!({"path": p, "why": why})).collect();
    let cut = |mut v: Vec<String>| {
        v.truncate(SHOWN);
        v
    };
    Ok(json!({
        "name": s.name, "updates": look.target.as_ref().map(|t| t.name.clone()), "plugins": plugins, "ordered": s.ordered, "counts": counts, "bytes": bytes, "same": same,
        "conflicts_total": conflicts.len(), "conflicts": cut(conflicts), "changed": cut(changed), "left_total": s.left.len(), "left": left, "modules": s.modules,
    }))
}

// ---- changing the game ------------------------------------------------------------------

/// Changes to the game's files that are all put back unless `done` is called: on an error, and
/// on a panic. And if the app is closed or killed part way: each change is noted in the undo
/// folder's journal before it's made (JOURNAL), and `recover` puts back what a journal it finds
/// says before the next change to packs (and when the game is opened).
struct Txn {
    undo: PathBuf,
    /// (the file, its copy as it was; None: it wasn't there)
    old: Vec<(PathBuf, Option<PathBuf>)>,
    dirs: Vec<PathBuf>,
    done: bool,
}

fn couldnt(p: &Path, e: std::io::Error) -> String {
    Msg::new("pluginpack.couldntWrite", "Couldn't change {{name}} in the game ({{reason}}). If the game or server is running, stop it and try again.").arg("name", p.file_name().unwrap_or_default().to_string_lossy()).arg("reason", e).en()
}

/// In an undo folder: what to put back if the change never finished (see Txn)
const JOURNAL: &str = "journal.txt";

/// A journal's text: `file<TAB>path<TAB>copy` (copy "-": it wasn't there) and `dir<TAB>path`,
/// in the order they happened
fn journal_text(old: &[(PathBuf, Option<PathBuf>)], dirs: &[PathBuf]) -> String {
    let mut t = String::new();
    for d in dirs {
        t.push_str(&format!("dir\t{}\n", d.display()));
    }
    for (p, c) in old {
        t.push_str(&format!("file\t{}\t{}\n", p.display(), c.as_ref().map(|c| c.display().to_string()).unwrap_or_else(|| "-".into())));
    }
    t
}

fn read_journal(t: &str) -> (Vec<(PathBuf, Option<PathBuf>)>, Vec<PathBuf>) {
    let (mut old, mut dirs) = (vec![], vec![]);
    for l in t.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        match f.as_slice() {
            ["dir", d] if !d.is_empty() => dirs.push(PathBuf::from(d)),
            ["file", p, c] if !p.is_empty() => old.push((PathBuf::from(p), (*c != "-").then(|| PathBuf::from(c)))),
            _ => {}
        }
    }
    (old, dirs)
}

/// Puts back what a change left half done (newest first); true when all of it went back
fn undo(old: &[(PathBuf, Option<PathBuf>)], dirs: &[PathBuf]) -> bool {
    let mut whole = true;
    for (p, copy) in old.iter().rev() {
        let r = match copy {
            Some(c) => std::fs::read(c).and_then(|b| crate::sys::write_atomic(p, &b)),
            None => match std::fs::remove_file(p) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            },
        };
        if let Err(e) = r {
            whole = false;
            crate::diagnostics::log_error("plugin pack: undo", &format!("{}: {e}", p.display()));
        }
    }
    for d in dirs.iter().rev() {
        let _ = std::fs::remove_dir(d);
    }
    whole
}

/// A pack install or removal the app was closed (or killed) in the middle of: put back as it was
/// before it began. How many were put back.
pub fn recover(g: &Game) -> usize {
    recover_in(&packs_dir(g))
}

/// recover, waiting for any pack change going on (opening a game)
pub fn recover_now(g: &Game) -> usize {
    let _one = crate::plugins::lock();
    recover(g)
}

fn recover_in(dir: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    let mut n = 0;
    for e in rd.flatten() {
        let d = e.path();
        if !e.file_name().to_string_lossy().starts_with("undo-") || !d.is_dir() {
            continue;
        }
        let Ok(t) = std::fs::read_to_string(d.join(JOURNAL)) else {
            // (nothing was changed yet, or it finished: only the folder's left)
            let _ = std::fs::remove_dir_all(&d);
            continue;
        };
        let (old, dirs) = read_journal(&t);
        // (the copies it names are in this folder: one elsewhere is never read)
        if old.iter().any(|(_, c)| c.as_ref().is_some_and(|c| c.parent() != Some(d.as_path()))) {
            continue;
        }
        if undo(&old, &dirs) {
            let _ = std::fs::remove_dir_all(&d);
        }
        crate::diagnostics::log_error("plugin pack", "a pack change the app was closed in the middle of was put back");
        n += 1;
    }
    n
}

impl Txn {
    fn new(undo: PathBuf) -> Result<Txn, String> {
        std::fs::create_dir_all(&undo).map_err(|e| e.to_string())?;
        Ok(Txn { undo, old: vec![], dirs: vec![], done: false })
    }

    /// The journal as it is now, on disk before the change it notes is made
    fn note(&self) -> Result<(), String> {
        let p = self.undo.join(JOURNAL);
        crate::sys::write_atomic(&p, journal_text(&self.old, &self.dirs).as_bytes()).map_err(|e| couldnt(&p, e))
    }

    /// Notes a file as it is now, before it's changed.
    fn keep(&mut self, p: &Path) -> Result<(), String> {
        let copy = if p.is_file() {
            let c = self.undo.join(format!("{}", self.old.len()));
            std::fs::copy(p, &c).map_err(|e| couldnt(p, e))?;
            Some(c)
        } else {
            None
        };
        self.old.push((p.to_path_buf(), copy));
        self.note()
    }

    /// A new file: an error if one is there.
    fn create(&mut self, src: &Path, dest: &Path) -> Result<(), String> {
        let mut missing: Vec<PathBuf> = dest.ancestors().skip(1).take_while(|d| !d.exists()).map(Path::to_path_buf).collect();
        missing.reverse();
        for d in missing {
            std::fs::create_dir(&d).map_err(|e| couldnt(dest, e))?;
            self.dirs.push(d);
            self.note()?;
        }
        let mut r = std::fs::File::open(src).map_err(|e| couldnt(dest, e))?;
        let mut w = std::fs::OpenOptions::new().write(true).create_new(true).open(dest).map_err(|e| couldnt(dest, e))?;
        // (ours from here on: removed if the rest fails)
        self.old.push((dest.to_path_buf(), None));
        self.note()?;
        std::io::copy(&mut r, &mut w).map_err(|e| couldnt(dest, e))?;
        Ok(())
    }

    fn replace(&mut self, src: &Path, dest: &Path) -> Result<(), String> {
        self.keep(dest)?;
        let bytes = std::fs::read(src).map_err(|e| couldnt(dest, e))?;
        crate::sys::write_atomic(dest, &bytes).map_err(|e| couldnt(dest, e))
    }

    fn remove(&mut self, p: &Path) -> Result<(), String> {
        self.keep(p)?;
        std::fs::remove_file(p).map_err(|e| couldnt(p, e))
    }

    fn done(mut self) {
        self.done = true;
        // (the journal first: once it's gone the change stands, whatever's left of the folder)
        let _ = std::fs::remove_file(self.undo.join(JOURNAL));
        let _ = std::fs::remove_dir_all(&self.undo);
    }
}

impl Drop for Txn {
    fn drop(&mut self) {
        if self.done {
            return;
        }
        let whole = undo(&self.old, &self.dirs);
        // (a file that couldn't be put back: its copy stays in the app's folder, with the
        // journal, and recover tries again)
        if whole {
            let _ = std::fs::remove_dir_all(&self.undo);
        }
    }
}

/// Takes out one file of a pack (`rel`, as the pack left it: `sha`). Err(rel) inside: it stays.
fn take_out(txn: &mut Txn, gdir: &Path, others: &mut [Pack], setups: &HashMap<String, Vec<String>>, who: &str, rel: &str, sha: &str) -> Result<Result<Option<PathBuf>, String>, String> {
    let Some(p) = place(gdir, rel) else { return Ok(Err(rel.to_string())) };
    if !p.is_file() {
        return Ok(Ok(None));
    }
    // a mode installed since has it now
    if setups.contains_key(&rel.to_ascii_lowercase()) || hash_file(&p).as_deref() != Some(sha) {
        return Ok(Err(rel.to_string()));
    }
    // another pack has the same file: it's that one's from now on
    if let Some(i) = used_by(others, rel) {
        others[i].uses.retain(|k, _| !k.eq_ignore_ascii_case(rel));
        if find_key(&others[i].files, rel).is_none() {
            others[i].files.insert(rel.to_string(), sha.to_string());
        }
        return Ok(Ok(None));
    }
    if rel.to_ascii_lowercase().starts_with("addons/") {
        crate::safety::before("Mods", &crate::i18n::Msg::new("pluginpack.history.removed", "Removed the plugin pack {{name}}").arg("name", &who).en(), &p);
    }
    txn.remove(&p)?;
    Ok(Ok(Some(p)))
}

/// Folders left empty, up to (never including) the game's own ones.
fn prune(gdir: &Path, removed: &[PathBuf]) {
    for p in removed {
        for d in p.ancestors().skip(1) {
            let Ok(rel) = d.strip_prefix(gdir) else { break };
            let own = if rel.starts_with("addons") { 3 } else { 1 };
            if rel.components().count() <= own || rel == Path::new("addons/amxmodx/data/lang") || std::fs::remove_dir(d).is_err() {
                break;
            }
        }
    }
}

fn named(list: &[String], name: &str) -> bool {
    list.iter().any(|n| n.eq_ignore_ascii_case(name))
}

/// Compiles a pack's source: (the source, the compiled file to make).
type Compile<'a> = &'a dyn Fn(&Path, &Path) -> Result<(), String>;

/// Installs a staged pack with the plugins the person chose, in their order.
pub fn install(g: &Game, s: &Stage, chosen: &[String]) -> Result<Value, String> {
    install_with(g, s, chosen, &|src, out| {
        let (exe, install) = crate::tools::plugins::compiler(g)?;
        let c = crate::tools::plugins::run_compiler(&exe, &install, src, out, &s.dir.join("src").join("include"))?;
        if c.ok {
            return Ok(());
        }
        let name = src.file_name().unwrap_or_default().to_string_lossy().to_string();
        let errors: Vec<String> = c.output.lines().filter(|l| l.to_lowercase().contains("error")).take(3).map(shown).collect();
        Err(Msg::new("pluginpack.didntCompile", "{{name}} didn't compile, so nothing was installed: {{errors}}").arg("name", name).arg("errors", errors.join(" / ")).en())
    })
}

fn install_with(g: &Game, s: &Stage, chosen: &[String], compile: Compile) -> Result<Value, String> {
    let _one = crate::plugins::lock();
    recover(g);
    let mut look = Look::new(g, s)?;
    let mut picks: Vec<&Plug> = vec![];
    for c in chosen {
        let p = s.plugs.iter().find(|p| p.name == *c).ok_or_else(|| Msg::new("pluginpack.notInPack", "{{name}} isn't in this pack.").arg("name", shown(c)).en())?;
        if let Some(why) = look.taken(&p.name, p.file.map(|i| s.files[i].sha.as_str())) {
            return Err(why);
        }
        if !picks.iter().any(|x| x.name == p.name) {
            picks.push(p);
        }
    }
    if picks.is_empty() {
        return Err(Msg::new("pluginpack.pickOne", "Pick at least one plugin to load.").en());
    }
    // what to write: the plugins chosen (compiled first, so a mistake in one changes nothing)
    // and everything that isn't a plugin
    let mut todo: Vec<(String, PathBuf, String, bool)> = vec![];
    for p in &picks {
        let dest = format!("{PLUGINS}{}.amxx", p.name);
        match (p.file, &p.source) {
            (Some(i), _) => todo.push((dest, s.files[i].path.clone(), s.files[i].sha.clone(), true)),
            (None, Some(src)) => {
                let out = s.dir.join("build").join(format!("{}.amxx", p.name));
                std::fs::create_dir_all(s.dir.join("build")).map_err(|e| e.to_string())?;
                compile(src, &out)?;
                let sha = hash_file(&out).ok_or_else(|| Msg::new("plugins.compilerDidntRun", "The compiler didn't run.").en())?;
                todo.push((dest, out, sha, true));
            }
            (None, None) => {}
        }
    }
    todo.extend(s.files.iter().filter(|f| f.kind != Kind::Plugin).map(|f| (f.dest.clone(), f.path.clone(), f.sha.clone(), false)));

    let old = look.target.clone().unwrap_or_default();
    let mut pack = Pack { id: if old.id.is_empty() { new_id() } else { old.id.clone() }, name: s.name.clone(), plugins: picks.iter().map(|p| p.name.clone()).collect(), ..Default::default() };
    let mut txn = Txn::new(crate::sys::make_temp_dir(&packs_dir(g), "undo-").map_err(|e| e.to_string())?)?;
    let (mut conflicts, mut kept, mut added) = (0usize, vec![], 0usize);
    for (dest, src, sha, plugin) in todo {
        match look.state(&dest, &sha) {
            State::New => {
                let p = place(&g.dir, &dest).ok_or_else(|| Msg::new("pluginpack.gameChanged", "The game's files changed meanwhile. Add the pack again.").en())?;
                txn.create(&src, &p)?;
                pack.files.insert(dest, sha);
                added += 1;
            }
            State::Own(k) => {
                pack.files.insert(k, sha);
            }
            State::Replace(k) => {
                let p = place(&g.dir, &k).ok_or_else(|| Msg::new("pluginpack.gameChanged", "The game's files changed meanwhile. Add the pack again.").en())?;
                if k.starts_with("addons/") {
                    crate::safety::before("Mods", &crate::i18n::Msg::new("pluginpack.history.updated", "Updated the plugin pack {{name}}").arg("name", &s.name).en(), &p);
                }
                txn.replace(&src, &p)?;
                pack.files.insert(k, sha);
                added += 1;
            }
            State::Changed(k, was) => {
                kept.push(k.clone());
                pack.files.insert(k, was);
            }
            State::Same => {
                pack.uses.insert(dest, sha);
            }
            State::Theirs if plugin => return Err(Msg::new("pluginpack.gameChanged", "The game's files changed meanwhile. Add the pack again.").en()),
            State::Theirs => conflicts += 1,
        }
    }
    // the version before's files this one doesn't have
    let mut removed = vec![];
    let mut gone_kept = vec![];
    for (rel, sha) in &old.files {
        if find_key(&pack.files, rel).is_some() {
            continue;
        }
        match take_out(&mut txn, &g.dir, &mut look.others, &look.setups, &s.name, rel, sha)? {
            Ok(p) => removed.extend(p),
            Err(rel) => gone_kept.push(rel),
        }
    }
    // the plugins that load: the new ones where the old ones were
    let at = look.mine.iter().position(|n| named(&old.plugins, n) || named(&pack.plugins, n));
    let stays = |n: &String| !named(&pack.plugins, n) && (!named(&old.plugins, n) || stays_loaded(n, &gone_kept, &look.others, &look.setups));
    let before = look.mine.iter().take(at.unwrap_or(look.mine.len())).filter(|n| stays(n)).count();
    let mut names: Vec<String> = look.mine.iter().filter(|n| stays(n)).cloned().collect();
    names.splice(before..before, pack.plugins.iter().cloned());

    let mut packs = look.others.clone();
    let done = json!({"ok": true, "name": pack.name, "plugins": names, "added": added, "conflicts": conflicts, "kept": kept.len() + gone_kept.len()});
    packs.push(pack);
    write_lists(g, &mut txn, &packs, &names)?;
    txn.done();
    prune(&g.dir, &removed);
    Ok(done)
}

/// A plugin of a pack that's going, whose file stays: the person's own version of it goes on
/// loading, and so does one another pack loads.
fn stays_loaded(name: &str, kept: &[String], others: &[Pack], setups: &HashMap<String, Vec<String>>) -> bool {
    let rel = format!("{PLUGINS}{name}.amxx");
    others.iter().any(|p| named(&p.plugins, name)) || (named(kept, &rel) && !setups.contains_key(&rel.to_ascii_lowercase()))
}

/// The three files that say what loads, each put back with the rest if one can't be written.
fn write_lists(g: &Game, txn: &mut Txn, packs: &[Pack], names: &[String]) -> Result<(), String> {
    for p in [g.data.join(LIST), crate::plugins::list_path(g), g.dir.join("addons/amxmodx/configs/plugins.ini")] {
        txn.keep(&p)?;
    }
    save(&g.data, packs)?;
    crate::plugins::save(g, names)
}

/// Removes a pack. Answers the files that stayed (changed since, or a mode's now).
pub fn remove(g: &Game, id: &str) -> Result<Vec<String>, String> {
    let _one = crate::plugins::lock();
    recover(g);
    let mut packs = load_sure(&g.data)?;
    let at = packs.iter().position(|p| p.id == id).ok_or_else(|| Msg::new("pluginpack.gone", "That pack isn't there any more.").en())?;
    let pack = packs.remove(at);
    let setups = setup_files(&g.dir);
    let mut txn = Txn::new(crate::sys::make_temp_dir(&packs_dir(g), "undo-").map_err(|e| e.to_string())?)?;
    let (mut kept, mut removed) = (vec![], vec![]);
    for (rel, sha) in &pack.files {
        match take_out(&mut txn, &g.dir, &mut packs, &setups, &pack.name, rel, sha)? {
            Ok(p) => removed.extend(p),
            Err(rel) => kept.push(rel),
        }
    }
    let names: Vec<String> = crate::plugins::load(g).into_iter().filter(|n| !named(&pack.plugins, n) || stays_loaded(n, &kept, &packs, &setups)).collect();
    write_lists(g, &mut txn, &packs, &names)?;
    txn.done();
    prune(&g.dir, &removed);
    Ok(kept)
}

fn new_id() -> String {
    use rand::Rng;
    format!("{:016x}", rand::thread_rng().gen::<u64>())
}

// ---- the one on screen --------------------------------------------------------------------

/// The pack whose summary the person is looking at. Only a file picked in the app window's own
/// dialog gets here, and installing names it by its token: no request carries a path.
pub struct Pending {
    token: String,
    /// the game it was picked for
    gdir: PathBuf,
    pub stage: Stage,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

fn pending() -> std::sync::MutexGuard<'static, Option<Pending>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Stages a picked download and holds it for the person's answer.
pub fn offer(g: &Game, picked: &Path) -> Result<Value, String> {
    let stage = stage(g, picked)?;
    let mut v = summary(g, &stage)?;
    let token = format!("{}{}", new_id(), new_id());
    v["token"] = json!(token);
    *pending() = Some(Pending { token, gdir: g.dir.clone(), stage });
    Ok(v)
}

/// Install, from the summary. The pack is held on to when it fails, to try again.
pub fn accept(g: &Game, token: &str, chosen: &[String]) -> Result<Value, String> {
    let gone = || Msg::new("pluginpack.pickAgain", "That pack isn't waiting any more. Add it again.").en();
    let held = {
        let mut p = pending();
        if !p.as_ref().is_some_and(|p| p.token == token && p.gdir == g.dir) {
            return Err(gone());
        }
        let held = p.take().ok_or_else(gone)?;
        // (marked before PENDING lets go of it, so a pack picked meanwhile can't clear it away)
        (Installing::new(&held.stage.dir), held)
    };
    let (installing, held) = held;
    let r = install(g, &held.stage, chosen);
    drop(installing);
    match r {
        Ok(v) => Ok(v),
        Err(e) => {
            let mut p = pending();
            if p.is_none() {
                *p = Some(held);
                return Err(e);
            }
            // (another pack was picked while this one installed: that one is on screen now)
            Err(Msg::new("pluginpack.otherPicked", "{{error}} Another pack was picked meanwhile, so add this one again to try again.").arg("error", e).en())
        }
    }
}

pub fn cancel(token: &str) {
    let mut p = pending();
    if p.as_ref().is_some_and(|p| p.token == token) {
        *p = None;
    }
}

#[cfg(test)]
#[path = "pluginpack_tests.rs"]
mod tests;
